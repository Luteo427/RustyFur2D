# Записи 1042001–1043000

[По модулям](README.md) · [Предыдущий том](symbols-1042.md) · [Следующий том](symbols-1044.md)

<a id="sym-1042001"></a>

## FBlueprintCompilationManagerImpl::GatherOutOfDateDependenciesRecursive

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 205 · prototype

```
void FBlueprintCompilationManagerImpl::GatherOutOfDateDependenciesRecursive(TObjectPtr<UBlueprint> Gather,TSet<TObjectPtr<UBlueprint>> & OutOfDateDeps)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042091)

<a id="sym-1042002"></a>

## FBlueprintCompilationManagerImpl::QueueOutOfDateDependencies

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 206 · prototype

```
void FBlueprintCompilationManagerImpl::QueueOutOfDateDependencies(const TArray<FBPCompileRequest> & QueuedRequests,TArray<UBlueprint * > & OutBlueprintsToRecompile,TArray<FCompilerData> & CurrentlyCompilingBPs)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042092)

<a id="sym-1042003"></a>

## FBlueprintCompilationManagerImpl::FFixupBytecodeReferences::FFixupBytecodeReferences

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 212 · prototype

```
FBlueprintCompilationManagerImpl::FFixupBytecodeReferences::FFixupBytecodeReferences(UObject * InObject)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042095)

<a id="sym-1042004"></a>

## FBlueprintCompilationManagerImpl::FFixupBytecodeReferences::operator <<

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 215 · prototype

```
FArchive & FBlueprintCompilationManagerImpl::FFixupBytecodeReferences::operator <<(UObject * & Obj)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042101)

<a id="sym-1042005"></a>

## FBlueprintCompilationManagerImpl::FFixupBytecodeReferences::operator <<

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 216 · prototype

```
FArchive & FBlueprintCompilationManagerImpl::FFixupBytecodeReferences::operator <<(FField * & Field)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042102)

<a id="sym-1042006"></a>

## FlushReinstancingQueueImplWrapper

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 250 · prototype

```
void FlushReinstancingQueueImplWrapper()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042103)

Комментарий исходника

```
free function that we use to cross a module boundary (from CoreUObject to here)
```

<a id="sym-1042007"></a>

## FlushCompilationQueueImplWrapper

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 251 · prototype

```
void FlushCompilationQueueImplWrapper(FUObjectSerializeContext * InLoadContext)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042104)

<a id="sym-1042008"></a>

## MoveSkelCDOAside

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 252 · prototype

```
void MoveSkelCDOAside(UClass * Class,TMap<UClass *,UClass * > & OldToNewMap)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042105)

<a id="sym-1042009"></a>

## ReparentHierarchiesWrapper

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 253 · function

```
void ReparentHierarchiesWrapper(const TMap<UClass *,UClass * > & OldToNewMap)
```

Передаёт управление FBlueprintCompilationManagerImpl::ReparentHierarchies с аргументами OldToNewMap, EReparentClassOptions::ReplaceReferencesToOldClasses. Сам вызов записан как отдельная инструкция.

AST · строки 253–256

```
255 Вызывает FBlueprintCompilationManagerImpl::ReparentHierarchies(OldToNewMap, EReparentClassOptions::ReplaceReferencesToOldClasses)
```

<a id="sym-1042010"></a>

## UE::Private::CreateBulkNewClassReinstancer

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 260 · function

```
TUniquePtr<IClassReinstancer> UE::Private::CreateBulkNewClassReinstancer(TArray<UClass * > & InOutClasses)
```

AST · строки 260–263

```
262 Возвращает MakeUnique<FBulkNewClassReinstancer>(InOutClasses)
```

<a id="sym-1042011"></a>

## FBlueprintCompilationManagerImpl::FBlueprintCompilationManagerImpl

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 266 · function

```
FBlueprintCompilationManagerImpl::FBlueprintCompilationManagerImpl()
```

AST · строки 266–273

```
268 Вызывает FBlueprintSupport::SetFlushReinstancingQueueFPtr(&FlushReinstancingQueueImplWrapper)
269 Вызывает FBlueprintSupport::SetFlushCompilationQueueFPtr(&FlushCompilationQueueImplWrapper)
270 Вызывает FBlueprintSupport::SetClassReparentingFPtr(&ReparentHierarchiesWrapper)
271 Записывает в bGeneratedClassLayoutReady значение true
272 Записывает в UE::Private::GCreateClassReinstancerFPtr значение &UE::Private::CreateBulkNewClassReinstancer
```

<a id="sym-1042012"></a>

## FBlueprintCompilationManagerImpl::~FBlueprintCompilationManagerImpl

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 275 · function

```
FBlueprintCompilationManagerImpl::~FBlueprintCompilationManagerImpl()
```

AST · строки 275–282

```
277 Вызывает FBlueprintSupport::SetFlushReinstancingQueueFPtr(nullptr)
278 Вызывает FBlueprintSupport::SetFlushCompilationQueueFPtr(nullptr)
279 Вызывает FBlueprintSupport::SetClassReparentingFPtr(nullptr)
281 Записывает в UE::Private::GCreateClassReinstancerFPtr значение nullptr
```

<a id="sym-1042013"></a>

## FBlueprintCompilationManagerImpl::AddReferencedObjects

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 284 · function

```
void FBlueprintCompilationManagerImpl::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 284–301

```
286 Перебор — for (auto& Extensions : CompilerExtensions)
288   Вызывает Collector.AddReferencedObject(Extensions.Key)
289   Вызывает Collector.AddReferencedObjects(Extensions.Value)
292 Перебор — for (FBPCompileRequest& Job : QueuedRequests)
294   Вызывает Collector.AddReferencedObject(Job.BPToCompile)
297 Вызывает Collector.AddReferencedObjects(ClassesToReinstance)
298 Вызывает Collector.AddReferencedObjects(ClassHashes)
299 Вызывает Collector.AddReferencedObjects(ObjectsWithCachedArchetypesForReinstancing)
300 Вызывает Collector.AddReferencedObjects(OldCDOs)
```

<a id="sym-1042014"></a>

## FBlueprintCompilationManagerImpl::GetReferencerName

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 303 · function

```
FString FBlueprintCompilationManagerImpl::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FBlueprintCompilationManagerImpl". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–306

```
305 Возвращает TEXT("FBlueprintCompilationManagerImpl")
```

<a id="sym-1042015"></a>

## FBlueprintCompilationManagerImpl::RegisterCompilerExtension

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 308 · function

```
void FBlueprintCompilationManagerImpl::RegisterCompilerExtension(TSubclassOf<UBlueprint> BlueprintType,UBlueprintCompilerExtension * Extension)
```

AST · строки 308–311

```
310 Вызывает CompilerExtensions.FindOrAdd(BlueprintType).Emplace(Extension)
```

<a id="sym-1042016"></a>

## FBlueprintCompilationManagerImpl::QueueForCompilation

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 313 · function

```
void FBlueprintCompilationManagerImpl::QueueForCompilation(const FBPCompileRequest & CompileJob)
```

AST · строки 313–340

```
315 Ветка препроцессора — #if WITH_EDITOR
316   Объявляет — FScopeLock ScopeLock(&Lock);
318 Если (!CompileJob.BPToCompile->bQueuedForCompilation)
320   Если (GCompilingBlueprint)
322     Объявляет — FString CurrentlyCompiling;
323     Перебор — for (const TPair<TObjectPtr<UClass>, TObjectPtr<UClass>>& CompilerData : ClassesToReinstance)
325       Если (!CompilerData.Value)
327         Переходит к следующей итерации — continue;
329       Обновляет CurrentlyCompiling операцией += с CompilerData.Value->GetName() + TEXT(" ")
331     Вызывает ensureMsgf(false, TEXT("Attempting to enqueue %s for compile while compiling: %s"), *CompileJob.BPToCompile->GetName(), *CurrentlyCompiling)
337   Записывает в CompileJob.BPToCompile->bQueuedForCompilation значение true
338   Вызывает QueuedRequests.Add(CompileJob)
```

<a id="sym-1042017"></a>

## FBlueprintCompilationManagerImpl::CompileSynchronouslyImpl

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 342 · function

```
void FBlueprintCompilationManagerImpl::CompileSynchronouslyImpl(const FBPCompileRequest & Request)
```

AST с фрагментами · строки 342–491

```
344 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CompileSynchronouslyImpl)
346 Ветка препроцессора — #if WITH_EDITOR
347   Объявляет — FScopeLock ScopeLock(&Lock);
349 Записывает в Request.BPToCompile->bQueuedForCompilation значение true
351 Объявляет — const bool bIsRegeneratingOnLoad = (Request.CompileOptions & EBlueprintCompileOptions::IsRegeneratingOnLoad ) != EBlueprintCompileOptions::None;
352 Объявляет — const bool bRegenerateSkeletonOnly = (Request.CompileOptions & EBlueprintCompileOptions::RegenerateSkeletonOnly ) != EBlueprintCompileOptions::None;
353 Объявляет — const bool bSkipGarbageCollection = (Request.CompileOptions & EBlueprintCompileOptions::SkipGarbageCollection ) != EBlueprintCompileOptions::None || bRegenerateSkeletonOnly;
355 Объявляет — const bool bBatchCompile = (Request.CompileOptions & EBlueprintCompileOptions::BatchCompile ) != EBlueprintCompileOptions::None;
356 Объявляет — const bool bSkipReinstancing = (Request.CompileOptions & EBlueprintCompileOptions::SkipReinstancing ) != EBlueprintCompileOptions::None;
357 Объявляет — const bool bSkipSaving = (Request.CompileOptions & EBlueprintCompileOptions::SkipSave ) != EBlueprintCompileOptions::None;
358 Объявляет — const bool bFindAndReplaceCDOReferences = (Request.CompileOptions & EBlueprintCompileOptions::IncludeCDOInReferenceReplacement ) != EBlueprintCompileOptions::None || // when fast reinstancing we want to always include CDO References as instances have a habit of caching object // references from the CDO. This works fine when they are reconstructed any time the CDO is regenerated // but fast reinstancing attempts to avoid expensive object recreation/reference replacment: (UE::Kismet::BlueprintCompilationManager::Private::ConsoleVariables::bAllowFastReinstancing);
364 Вызывает ensure(!bIsRegeneratingOnLoad)
365 Вызывает ensure(!bSkipReinstancing)
366 Вызывает ensure(QueuedRequests.Num() == 0)
369 Вызывает Request.BPToCompile->PreCompileLog.Reset()
372 Записывает в Request.BPToCompile->bDisplayCompilePIEWarning значение true
378 Если (GEditor && GIsEditor && !bIsRegeneratingOnLoad && !bRegenerateSkeletonOnly)
380   Вызывает FFindInBlueprintSearchManager::Get().AddOrUpdateBlueprintSearchMetadata(Request.BPToCompile)
383 Вызывает QueuedRequests.Add(Request)
387 Объявляет — const bool bSuppressBroadcastCompiled = true;
388 Объявляет — TMap<UClass*, TMap<UObject*, UObject*>> OldToNewTemplates;
389 Объявляет — TArray<UBlueprint*> CompiledBlueprints;
390 Объявляет — TArray<UBlueprint*> SkeletonCompiledBlueprints;
391 Вызывает FlushCompilationQueueImpl(bSuppressBroadcastCompiled, &CompiledBlueprints, &SkeletonCompiledBlueprints, nullptr, bFindAndReplaceCDOReferences ? &OldToNewTemplates : nullptr)
392 Вызывает FlushReinstancingQueueImpl(bFindAndReplaceCDOReferences, bFindAndReplaceCDOReferences ? &OldToNewTemplates : nullptr)
394 Если (FBlueprintEditorUtils::IsLevelScriptBlueprint(Request.BPToCompile) && !bRegenerateSkeletonOnly)
397   Объявляет — ULevelScriptBlueprint* LevelScriptBP = CastChecked<ULevelScriptBlueprint>(Request.BPToCompile);
401   Если (ULevel* BPLevel = LevelScriptBP->GetLevel())
404     Если (BPLevel->GetLevelScriptBlueprint(true))
406       Вызывает BPLevel->OnLevelScriptBlueprintChanged(LevelScriptBP)
411 Если (GEditor && !bRegenerateSkeletonOnly)
413   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BroadcastBlueprintReinstanced)
417   Объявляет — TGuardValue<bool> GuardTemplateNameFlag(GCompilingBlueprint, true);
418   Вызывает GEditor->BroadcastBlueprintReinstanced()
421 Вызывает ensure(Request.BPToCompile->bQueuedForCompilation == false)
423 Если (!bSkipGarbageCollection)
425   Объявляет — TGuardValue<bool> GuardTemplateNameFlag(GIsGCingAfterBlueprintCompile, true);
426   Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
429 Если (!bRegenerateSkeletonOnly)
431   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BroadcastChanged)
433   Перебор — for(UBlueprint* BP : SkeletonCompiledBlueprints)
435     Вызывает BP->BroadcastChanged()
438 Иначе
440   Вызывает ensure(SkeletonCompiledBlueprints.Num() == 1)
443 Если (!bBatchCompile && !bRegenerateSkeletonOnly)
445   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BroadCastCompiled)
447   Перебор — for (UBlueprint* BP : SkeletonCompiledBlueprints)
449     Вызывает BP->BroadcastCompiled()
452   Если (GEditor)
454     Вызывает GEditor->BroadcastBlueprintCompiled()
458 Объявляет — TArray<UPackage*> PackagesToSave;
459 Если (CompiledBlueprintsToSave.Num() > 0 && !bRegenerateSkeletonOnly)
461   Если (!bSkipSaving)
463     Объявляет — UBlueprintEditorSettings* Settings = GetMutableDefault<UBlueprintEditorSettings>();
464     Объявляет — const bool bSaveBlueprintsAfterCompile = Settings->SaveOnCompile == SoC_Always;
465     Объявляет — const bool bSaveBlueprintAfterCompileSucceeded = Settings->SaveOnCompile == SoC_SuccessOnly;
467     Перебор — for (UBlueprint* BP : CompiledBlueprintsToSave)
470       Если (bSaveBlueprintsAfterCompile || (bSaveBlueprintAfterCompileSucceeded && BP->Status == BS_UpToDate))
472         Вызывает PackagesToSave.Add(BP->GetOutermost())
477   Вызывает CompiledBlueprintsToSave.Empty()
481 Вызывает OldCDOs.Empty()
483 Ветка препроцессора — #if WITH_EDITOR
484   Вызывает ScopeLock.Unlock()
487 Если (PackagesToSave.Num())
489   Вызывает FEditorFileUtils::PromptForCheckoutAndSave(PackagesToSave, /*bCheckDirty =*/true, /*bPromptToSave =*/false)
```

<a id="sym-1042018"></a>

## FSkeletonFixupData::FixUpDelegateProperty

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 508 · function

```
void FSkeletonFixupData::FixUpDelegateProperty(T * DelegateProperty,const FSimpleMemberReference & MemberReference,UClass * SkeletonGeneratedClass)
```

AST · строки 508–521

```
510 Вызывает check(DelegateProperty)
512 Объявляет — UFunction* OldFunction = DelegateProperty->SignatureFunction;
513 Записывает в DelegateProperty->SignatureFunction значение FMemberReference::ResolveSimpleMemberReference<UFunction>(MemberReference, SkeletonGeneratedClass)
514 Объявляет — UStruct* Owner = DelegateProperty->template GetOwnerChecked<UStruct>();
516 Объявляет — int32 Index = Owner->ScriptAndPropertyObjectReferences.Find(OldFunction);
517 Если (Index != INDEX_NONE)
519   Записывает в Owner->ScriptAndPropertyObjectReferences[Index] значение DelegateProperty->SignatureFunction.Get()
```

<a id="sym-1042019"></a>

## FCompilerData::FCompilerData

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 526 · function

```
FCompilerData::FCompilerData(UBlueprint * InBP,ECompilationManagerJobType InJobType,FCompilerResultsLog * InResultsLogOverride,EBlueprintCompileOptions UserOptions,bool bBytecodeOnly)
```

AST · строки 526–562

```
533 Вызывает check(InBP)
534 Записывает в BP значение InBP
535 Записывает в JobType значение InJobType
536 Объявляет — UPackage* Package = BP->GetOutermost();
537 Записывает в bPackageWasDirty значение Package ? Package->IsDirty() : false
538 Записывает в OriginalBPStatus значение BP->Status
540 Записывает в ActiveResultsLog значение InResultsLogOverride
541 Если (InResultsLogOverride == nullptr)
543   Записывает в ResultsLog значение MakeUnique<FCompilerResultsLog>()
544   Вызывает ResultsLog->BeginEvent(TEXT("BlueprintCompilationManager Compile"))
545   Вызывает ResultsLog->SetSourcePath(InBP->GetPathName())
546   Записывает в ActiveResultsLog значение ResultsLog.Get()
549 Объявляет — static const FBoolConfigValueHelper IgnoreCompileOnLoadErrorsOnBuildMachine(TEXT("Kismet"), TEXT("bIgnoreCompileOnLoadErrorsOnBuildMachine"), GEngineIni);
550 Записывает в ActiveResultsLog->bLogInfoOnly значение !BP->bHasBeenRegenerated && GIsBuildMachine && IgnoreCompileOnLoadErrorsOnBuildMachine
552 Записывает в InternalOptions.bRegenerateSkelton значение false
553 Записывает в InternalOptions.bReinstanceAndStubOnFailure значение false
554 Записывает в InternalOptions.bSaveIntermediateProducts значение (UserOptions & EBlueprintCompileOptions::SaveIntermediateProducts) != EBlueprintCompileOptions::None
555 Записывает в InternalOptions.bSkipDefaultObjectValidation значение (UserOptions & EBlueprintCompileOptions::SkipDefaultObjectValidation) != EBlueprintCompileOptions::None
556 Записывает в InternalOptions.bSkipFiBSearchMetaUpdate значение (UserOptions & EBlueprintCompileOptions::SkipFiBSearchMetaUpdate) != EBlueprintCompileOptions::None
557 Записывает в InternalOptions.bUseDeltaSerializationDuringReinstancing значение (UserOptions & EBlueprintCompileOptions::UseDeltaSerializationDuringReinstancing) != EBlueprintCompileOptions::None
558 Записывает в InternalOptions.bSkipNewVariableDefaultsDetection значение (UserOptions & EBlueprintCompileOptions::SkipNewVariableDefaultsDetection) != EBlueprintCompileOptions::None
559 Записывает в InternalOptions.CompileType значение bBytecodeOnly ? EKismetCompileType::BytecodeOnly : EKismetCompileType::Full
561 Записывает в Compiler значение FKismetCompilerContext::GetCompilerForBP(BP, *ActiveResultsLog, InternalOptions)
```

<a id="sym-1042020"></a>

## FCompilerData::IsSkeletonOnly

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 564 · function

```
bool FCompilerData::IsSkeletonOnly() const
```

Результат определяет оператор == для левого операнда JobType и правого операнда ECompilationManagerJobType::SkeletonOnly.

AST · строки 564–564

```
564 Возвращает JobType == ECompilationManagerJobType::SkeletonOnly
```

<a id="sym-1042021"></a>

## FCompilerData::ShouldSetTemporaryBlueprintFlags

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 565 · function

```
bool FCompilerData::ShouldSetTemporaryBlueprintFlags() const
```

Результат определяет оператор != для левого операнда JobType и правого операнда ECompilationManagerJobType::RelinkOnly.

AST · строки 565–565

```
565 Возвращает JobType != ECompilationManagerJobType::RelinkOnly
```

<a id="sym-1042022"></a>

## FCompilerData::ShouldResetErrorState

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 566 · function

```
bool FCompilerData::ShouldResetErrorState() const
```

AST · строки 566–566

```
566 Возвращает JobType == ECompilationManagerJobType::Normal && InternalOptions.CompileType != EKismetCompileType::BytecodeOnly
```

<a id="sym-1042023"></a>

## FCompilerData::ShouldResetAndPopulateGeneratedVariables

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 567 · function

```
bool FCompilerData::ShouldResetAndPopulateGeneratedVariables() const
```

Результат определяет оператор != для левого операнда JobType и правого операнда ECompilationManagerJobType::RelinkOnly.

AST · строки 567–567

```
567 Возвращает JobType != ECompilationManagerJobType::RelinkOnly
```

<a id="sym-1042024"></a>

## FCompilerData::ShouldValidate

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 568 · function

```
bool FCompilerData::ShouldValidate() const
```

Результат определяет оператор == для левого операнда JobType и правого операнда ECompilationManagerJobType::Normal.

AST · строки 568–568

```
568 Возвращает JobType == ECompilationManagerJobType::Normal
```

<a id="sym-1042025"></a>

## FCompilerData::ShouldRegenerateSkeleton

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 569 · function

```
bool FCompilerData::ShouldRegenerateSkeleton() const
```

Результат определяет оператор != для левого операнда JobType и правого операнда ECompilationManagerJobType::RelinkOnly.

AST · строки 569–569

```
569 Возвращает JobType != ECompilationManagerJobType::RelinkOnly
```

<a id="sym-1042026"></a>

## FCompilerData::ShouldMarkUpToDateAfterSkeletonStage

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 570 · function

```
bool FCompilerData::ShouldMarkUpToDateAfterSkeletonStage() const
```

Возвращает результат IsSkeletonOnly без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 570–570

```
570 Возвращает IsSkeletonOnly()
```

<a id="sym-1042027"></a>

## FCompilerData::ShouldReconstructNodes

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 571 · function

```
bool FCompilerData::ShouldReconstructNodes() const
```

AST · строки 571–571

```
571 Возвращает JobType == ECompilationManagerJobType::Normal || (!IsSkeletonOnly() && BP->bIsRegeneratingOnLoad)
```

<a id="sym-1042028"></a>

## FCompilerData::ShouldSkipReinstancerCreation

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 572 · function

```
bool FCompilerData::ShouldSkipReinstancerCreation() const
```

AST · строки 572–572

```
572 Возвращает (IsSkeletonOnly() && (!BP->ParentClass || BP->ParentClass->IsNative()))
```

<a id="sym-1042029"></a>

## FCompilerData::ShouldInitiateReinstancing

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 573 · function

```
bool FCompilerData::ShouldInitiateReinstancing() const
```

AST · строки 573–573

```
573 Возвращает JobType == ECompilationManagerJobType::Normal || BP->bIsRegeneratingOnLoad
```

<a id="sym-1042030"></a>

## FCompilerData::ShouldCompileClassLayout

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 574 · function

```
bool FCompilerData::ShouldCompileClassLayout() const
```

Результат определяет оператор == для левого операнда JobType и правого операнда ECompilationManagerJobType::Normal.

AST · строки 574–574

```
574 Возвращает JobType == ECompilationManagerJobType::Normal
```

<a id="sym-1042031"></a>

## FCompilerData::ShouldCompileClassFunctions

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 575 · function

```
bool FCompilerData::ShouldCompileClassFunctions() const
```

Результат определяет оператор == для левого операнда JobType и правого операнда ECompilationManagerJobType::Normal.

AST · строки 575–575

```
575 Возвращает JobType == ECompilationManagerJobType::Normal
```

<a id="sym-1042032"></a>

## FCompilerData::ShouldRegisterCompilerResults

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 576 · function

```
bool FCompilerData::ShouldRegisterCompilerResults() const
```

Результат определяет оператор == для левого операнда JobType и правого операнда ECompilationManagerJobType::Normal.

AST · строки 576–576

```
576 Возвращает JobType == ECompilationManagerJobType::Normal
```

<a id="sym-1042033"></a>

## FCompilerData::ShouldSkipIfDependenciesAreUnchanged

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 577 · function

```
bool FCompilerData::ShouldSkipIfDependenciesAreUnchanged() const
```

AST · строки 577–577

```
577 Возвращает InternalOptions.CompileType == EKismetCompileType::BytecodeOnly || JobType == ECompilationManagerJobType::RelinkOnly
```

<a id="sym-1042034"></a>

## FCompilerData::ShouldValidateClassDefaultObject

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 578 · function

```
bool FCompilerData::ShouldValidateClassDefaultObject() const
```

AST · строки 578–578

```
578 Возвращает JobType == ECompilationManagerJobType::Normal && !InternalOptions.bSkipDefaultObjectValidation
```

<a id="sym-1042035"></a>

## FCompilerData::ShouldUpdateBlueprintSearchMetadata

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 579 · function

```
bool FCompilerData::ShouldUpdateBlueprintSearchMetadata() const
```

AST · строки 579–579

```
579 Возвращает JobType == ECompilationManagerJobType::Normal && !InternalOptions.bSkipFiBSearchMetaUpdate
```

<a id="sym-1042036"></a>

## FCompilerData::UseDeltaSerializationDuringReinstancing

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 580 · function

```
bool FCompilerData::UseDeltaSerializationDuringReinstancing() const
```

AST · строки 580–580

```
580 Возвращает InternalOptions.bUseDeltaSerializationDuringReinstancing
```

<a id="sym-1042037"></a>

## FCompilerData::ShouldSkipNewVariableDefaultsDetection

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 581 · function

```
bool FCompilerData::ShouldSkipNewVariableDefaultsDetection() const
```

AST · строки 581–581

```
581 Возвращает InternalOptions.bSkipNewVariableDefaultsDetection
```

<a id="sym-1042038"></a>

## FReinstancingJob::FReinstancingJob

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 600 · prototype

```
FReinstancingJob::FReinstancingJob(TSharedPtr<FBlueprintCompileReinstancer> InReinstancer)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042041)

<a id="sym-1042039"></a>

## FReinstancingJob::FReinstancingJob

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 601 · prototype

```
FReinstancingJob::FReinstancingJob(TSharedPtr<FBlueprintCompileReinstancer> InReinstancer,TSharedPtr<FKismetCompilerContext> InCompiler)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042042)

<a id="sym-1042040"></a>

## FReinstancingJob::FReinstancingJob

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 602 · prototype

```
FReinstancingJob::FReinstancingJob(TPair<UClass *,UClass * > InOldToNew)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042043)

<a id="sym-1042041"></a>

## FReinstancingJob::FReinstancingJob

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 618 · function

```
FReinstancingJob::FReinstancingJob(TSharedPtr<FBlueprintCompileReinstancer> InReinstancer)
```

AST · строки 618–626

```
619 Инициализирует — : Reinstancer(InReinstancer) , Compiler() , OldToNew(nullptr, nullptr)
623 Вызывает check(InReinstancer.IsValid())
624 Записывает в OldToNew.Key значение InReinstancer->DuplicatedClass
625 Записывает в OldToNew.Value значение InReinstancer->ClassToReinstance
```

<a id="sym-1042042"></a>

## FReinstancingJob::FReinstancingJob

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 628 · function

```
FReinstancingJob::FReinstancingJob(TSharedPtr<FBlueprintCompileReinstancer> InReinstancer,TSharedPtr<FKismetCompilerContext> InCompiler)
```

AST · строки 628–636

```
629 Инициализирует — : Reinstancer(InReinstancer) , Compiler(InCompiler) , OldToNew(nullptr, nullptr)
633 Вызывает check(InReinstancer.IsValid())
634 Записывает в OldToNew.Key значение InReinstancer->DuplicatedClass
635 Записывает в OldToNew.Value значение InReinstancer->ClassToReinstance
```

<a id="sym-1042043"></a>

## FReinstancingJob::FReinstancingJob

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 638 · function

```
FReinstancingJob::FReinstancingJob(TPair<UClass *,UClass * > InOldToNew)
```

AST · строки 638–643

```
639 Инициализирует — : Reinstancer() , Compiler() , OldToNew(InOldToNew)
642 Пустое тело функции.
```

<a id="sym-1042044"></a>

## FArchetypeInfo::FArchetypeInfo

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 647 · function

```
FArchetypeInfo::FArchetypeInfo(UObject * InArchetype,FReinstancingJob * InReinstancingJob=nullptr)
```

AST · строки 647–652

```
648 Инициализирует — : Archetype(InArchetype) , ArchetypeTemplate(InArchetype ? InArchetype->GetArchetype() : nullptr) , ReinstancingJob(InReinstancingJob)
652 Пустое тело функции.
```

<a id="sym-1042045"></a>

## FArchetypeInfo::operator ==

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 654 · function

```
bool FArchetypeInfo::operator ==(const FArchetypeInfo & Other) const
```

Результат определяет оператор == для левого операнда Archetype и правого операнда Other.Archetype.

AST · строки 654–657

```
656 Возвращает Archetype == Other.Archetype
```

<a id="sym-1042046"></a>

## GetTypeHash

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 659 · function

```
int32 GetTypeHash(const FArchetypeInfo & Info)
```

Возвращает результат GetTypeHash с аргументами Info.Archetype. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 659–662

```
661 Возвращает GetTypeHash(Info.Archetype)
```

<a id="sym-1042047"></a>

## UE_TRACE_EVENT_BEGIN

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 669 · function

```
UE_TRACE_EVENT_BEGIN(Cpu,FlushCompilationQueue,NoSync)
```

Границы Ctags · строки 669–1979

```
676 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FlushCompilationQueueImpl)
678 Ветка препроцессора — #if WITH_EDITOR
679   Объявляет — FScopeLock ScopeLock(&Lock);
682 Вызывает ensure(bGeneratedClassLayoutReady)
684 Если ( QueuedRequests.Num() == 0 )
686   Завершает вызов без значения
689 Вызывает EnsureArchetypesArePostLoaded()
691 Объявляет — TGuardValue<bool> GuardTemplateNameFlag(GCompilingBlueprint, true);
693 Объявляет — FScopedSlowTask SlowTask(17.f /* Number of steps */, LOCTEXT("FlushCompilationQueue", "Compiling blueprints..."));
694 Вызывает SlowTask.MakeDialogDelayed(1.0f)
696 Объявляет — TArray<FCompilerData> CurrentlyCompilingBPs;
697 Объявляет — double TimeCompiling = 0.0;
700 Объявляет — FScopedDurationTimer SetupTimer(TimeCompiling);
703 Объявляет — TArray<UBlueprint*> BlueprintsToRecompile;
707 Вызывает QueueOutOfDateDependencies(QueuedRequests, BlueprintsToRecompile, CurrentlyCompilingBPs)
709 Вызывает SlowTask.EnterProgressFrame()
712 Перебор — for (const FBPCompileRequest& CompileJob : QueuedRequests)
714   Если ((CompileJob.CompileOptions & EBlueprintCompileOptions::RegenerateSkeletonOnly) != EBlueprintCompileOptions::None)
716     Переходит к следующей итерации — continue;
723   Объявляет — TArray<UBlueprint*> DependentBlueprints;
724   Вызывает FBlueprintEditorUtils::GetDependentBlueprints(CompileJob.BPToCompile, DependentBlueprints)
725   Перебор — for (UBlueprint* DependentBlueprint : DependentBlueprints)
727     Если (!IsQueuedForCompilation(DependentBlueprint))
729       Записывает в DependentBlueprint->bQueuedForCompilation значение true
733       Вызывает CurrentlyCompilingBPs.Emplace( FCompilerData( DependentBlueprint, ECompilationManagerJobType::Normal, nullptr, EBlueprintCompileOptions::None, true ) )
742       Вызывает BlueprintsToRecompile.Add(DependentBlueprint)
747 Вызывает SlowTask.EnterProgressFrame()
750 Цикл — for (int32 I = 0; I < QueuedRequests.Num(); ++I)
752   Объявляет — FBPCompileRequest& QueuedJob = QueuedRequests[I];
753   Объявляет — UBlueprint* QueuedBP = QueuedJob.BPToCompile;
755   Вызывает ensure(!QueuedBP->GeneratedClass || !QueuedBP->GeneratedClass->GetDefaultObject(false) || !(QueuedBP->GeneratedClass->GetDefaultObject(false)->HasAnyFlags(RF_NeedLoad)))
758   Объявляет — bool bDefaultComponentMustBeAdded = false;
759   Объявляет — bool bHasPendingUberGraphFrame = false;
760   Объявляет — UBlueprintGeneratedClass* BPGC = Cast<UBlueprintGeneratedClass>(QueuedBP->GeneratedClass);
762   Если (BPGC)
764     Если ( BPGC->SimpleConstructionScript && BPGC->SimpleConstructionScript->GetSceneRootComponentTemplate(true) == nullptr)
767       Записывает в bDefaultComponentMustBeAdded значение FBlueprintEditorUtils::SupportsConstructionScript(QueuedBP)
770     Записывает в bHasPendingUberGraphFrame значение BPGC->UberGraphFramePointerProperty || BPGC->UberGraphFunction
773   Объявляет — bool bSkipCompile = false;
774   Объявляет — const UClass* ParentClass = QueuedBP->ParentClass;
775   Объявляет — const bool bHasClassAndMatchesParent = BPGC && BPGC->GetSuperClass() == ParentClass;
776   Если ( bHasClassAndMatchesParent && FBlueprintEditorUtils::IsDataOnlyBlueprint(QueuedBP) && !QueuedBP->bHasBeenRegenerated && QueuedBP->GetLinker() && !bDefaultComponentMustBeAdded && !bHasPendingUberGraphFrame )
781     Если (ParentClass && ParentClass->HasAllClassFlags(CLASS_Native))
783       Записывает в bSkipCompile значение true
785     Иначе
785       Если (const UClass* CurrentClass = QueuedBP->GeneratedClass)
787         Если (FStructUtils::TheSameLayout(CurrentClass, CurrentClass->GetSuperStruct()))
789           Записывает в bSkipCompile значение true
794   Если (bSkipCompile)
796     Вызывает CurrentlyCompilingBPs.Emplace( FCompilerData( QueuedBP, ECompilationManagerJobType::SkeletonOnly, QueuedJob.ClientResultsLog, QueuedJob.CompileOptions, false ) )
805     Если (QueuedBP->GeneratedClass != nullptr)
808       Записывает в QueuedBP->bIsRegeneratingOnLoad значение true
809       Вызывает FBlueprintEditorUtils::RemoveStaleFunctions(Cast<UBlueprintGeneratedClass>(QueuedBP->GeneratedClass), QueuedBP)
810       Записывает в QueuedBP->bIsRegeneratingOnLoad значение false
813     Вызывает QueuedRequests.RemoveAtSwap(I)
814     Операция — --I
816   Иначе
818     Объявляет — ECompilationManagerJobType JobType = ECompilationManagerJobType::Normal;
819     Если ((QueuedJob.CompileOptions & EBlueprintCompileOptions::RegenerateSkeletonOnly) != EBlueprintCompileOptions::None)
821       Записывает в JobType значение ECompilationManagerJobType::SkeletonOnly
824     Вызывает CurrentlyCompilingBPs.Emplace( FCompilerData( QueuedBP, JobType, QueuedJob.ClientResultsLog, QueuedJob.CompileOptions, false ) )
834     Вызывает BlueprintsToRecompile.Add(QueuedBP)
838 Вызывает SlowTask.EnterProgressFrame()
840 Перебор — for (UBlueprint* BP : BlueprintsToRecompile)
843   Если (UClass* OldSkeletonClass = BP->SkeletonGeneratedClass)
845     Объявляет — TArray<UClass*> SkeletonClassesToReparentList;
848     Вызывает GetDerivedClasses(OldSkeletonClass, SkeletonClassesToReparentList)
850     Перебор — for (UClass* ChildClass : SkeletonClassesToReparentList)
852       Если (UBlueprint* ChildBlueprint = UBlueprint::GetBlueprintFromClass(ChildClass))
854         Если (!IsQueuedForCompilation(ChildBlueprint))
856           Записывает в ChildBlueprint->bQueuedForCompilation значение true
857           Вызывает ensure(ChildBlueprint->bHasBeenRegenerated)
858           Вызывает CurrentlyCompilingBPs.Emplace( FCompilerData( ChildBlueprint, ECompilationManagerJobType::RelinkOnly, nullptr, EBlueprintCompileOptions::None, false ) )
874   Вызывает SlowTask.TickProgress()
891 Вызывает CurrentlyCompilingBPs.RemoveAll( [](FCompilerData& Data) { if(!IsValid(Data.BP)) { check(!Data.BP->bBeingCompiled); check(Data.BP->CurrentMessageLog == nullptr); if(UPackage* Package = Data.BP->GetOutermost()) { Package->SetDirtyFlag(Data.bPackageWasDirty); } if(Data.ResultsLog) { Data.ResultsLog->EndEvent(); } Data.BP->bQueuedForCompilation = false; return true; } return false; } )
913 Вызывает BlueprintsToRecompile.Empty()
914 Вызывает QueuedRequests.Empty()
916 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
917   Объявляет — const FString& FirstBlueprintName = (CurrentlyCompilingBPs.Num() > 0) ? CurrentlyCompilingBPs[0].BP->GetFullName() : TEXT("<No Blueprints to compile>");
920   Операция — UE_TRACE_LOG_SCOPED_T(Cpu, FlushCompilationQueue, CpuChannel) << FlushCompilationQueue.BlueprintPath(*FirstBlueprintName) << FlushCompilationQueue.TotalBlueprints(CurrentlyCompilingBPs.Num())
925 Вызывает SlowTask.EnterProgressFrame()
932 Объявляет — TMap<const UBlueprint*, int32> IntendedDepths;
933 Объявляет — const auto ComputeIntendedDepth = [&](const UBlueprint* BP, auto& Self) -> int32 { if (const int32* Cached = IntendedDepths.Find(BP)) { return *Cached; } IntendedDepths.Add(BP, 0); // cycle guard against malformed hierarchies int32 Depth = 0; for (UClass* Iter = BP->ParentClass; Iter; Iter = Iter->GetSuperClass()) { ++Depth; if (const UBlueprint* ParentBP = Cast<UBlueprint>(Iter->ClassGeneratedBy)) { Depth += Self(ParentBP, Self); break; } } IntendedDepths.Add(BP, Depth); return Depth; };
953 Перебор — for (FCompilerData& Data : CurrentlyCompilingBPs)
955   Вызывает ComputeIntendedDepth(Data.BP, ComputeIntendedDepth)
958 Объявляет — auto HierarchyDepthSortFn = [&IntendedDepths](const FCompilerData& CompilerDataA, const FCompilerData& CompilerDataB) { UBlueprint& A = *(CompilerDataA.BP); UBlueprint& B = *(CompilerDataB.BP); bool bAIsInterface = FBlueprintEditorUtils::IsInterfaceBlueprint(&A); bool bBIsInterface = FBlueprintEditorUtils::IsInterfaceBlueprint(&B); if(bAIsInterface && !bBIsInterface) { return true; } else if(bBIsInterface && !bAIsInterface) { return false; } // BPs that do not yet have classes should be compiled last, // so that we can guarantee their parent class is compiled // before them. We know they do not yet have child types // because they have no class themselves: if(A.GeneratedClass == nullptr && B.GeneratedClass == nullptr) { return A.GetFName().LexicalLess(B.GetFName()); } else if(A.GeneratedClass == nullptr) { return false; } else if(B.GeneratedClass == nullptr) { return true; } const int32 DepthA = IntendedDepths.FindRef(&A); const int32 DepthB = IntendedDepths.FindRef(&B); if (DepthA != DepthB) { return DepthA < DepthB; } return A.GetFName().LexicalLess(B.GetFName()); };
1000 Вызывает CurrentlyCompilingBPs.Sort( HierarchyDepthSortFn )
1002 Вызывает SlowTask.EnterProgressFrame()
1005 Вызывает SaveConstructionHashes(CurrentlyCompilingBPs)
1008 Перебор — for (FCompilerData& CompilerData : CurrentlyCompilingBPs)
1010   Если (!CompilerData.ShouldSetTemporaryBlueprintFlags())
1012     Переходит к следующей итерации — continue;
1015   Объявляет — UBlueprint* BP = CompilerData.BP;
1016   Записывает в BP->bBeingCompiled значение true
1017   Записывает в BP->CurrentMessageLog значение CompilerData.ActiveResultsLog
1018   Записывает в BP->bIsRegeneratingOnLoad значение !BP->bHasBeenRegenerated && BP->GetLinker()
1020   Если (CompilerData.ShouldResetErrorState())
1022     Объявляет — TArray<UEdGraph*> AllGraphs;
1023     Вызывает BP->GetAllGraphs(AllGraphs)
1024     Перебор — for (UEdGraph* Graph : AllGraphs )
1026       Перебор — for (UEdGraphNode* GraphNode : Graph->Nodes)
1028         Если (GraphNode)
1030           Вызывает GraphNode->ClearCompilerMessage()
1037 Вызывает SlowTask.EnterProgressFrame()
1040 Перебор — for (FCompilerData& CompilerData : CurrentlyCompilingBPs)
1042   Если (CompilerData.ShouldResetAndPopulateGeneratedVariables())
1044     Вызывает CompilerData.Compiler->ResetAndPopulateBlueprintGeneratedVariables()
1047   Если (!CompilerData.ShouldValidate())
1049     Переходит к следующей итерации — continue;
1052   Вызывает CompilerData.Compiler->ValidateVariableNames()
1053   Вызывает CompilerData.Compiler->ValidateClassPropertyDefaults()
1056 Вызывает SlowTask.EnterProgressFrame()
1059 Перебор — for (FCompilerData& CompilerData : CurrentlyCompilingBPs)
1061   Объявляет — UBlueprint* BP = CompilerData.BP;
1062   Если (BP->bIsRegeneratingOnLoad)
1064     Объявляет — FKismetCompilerContext& CompilerContext = *(CompilerData.Compiler);
1065     Вызывает CompilerContext.PreCompileUpdateBlueprintOnLoad(BP)
1069 Вызывает SlowTask.EnterProgressFrame()
1072 Перебор — for (FCompilerData& CompilerData : CurrentlyCompilingBPs)
1074   Объявляет — UBlueprint* BP = CompilerData.BP;
1075   Если (BP->bIsRegeneratingOnLoad)
1077     Вызывает BP->ConformNativeComponents()
1078     Если (FLinkerLoad* Linker = BP->GetLinker())
1080       Если (Linker->UEVer() < VER_UE4_EDITORONLY_BLUEPRINTS)
1082         Вызывает BP->ChangeOwnerOfTemplates()
1088 Вызывает SlowTask.EnterProgressFrame()
1092 Объявляет — using namespace UE::Kismet::BlueprintCompilationManager;
1094 Вызывает DiscardFunctionEntryCaches(CurrentlyCompilingBPs)
1095 Объявляет — TMap<UClass*, UClass*> NewSkeletonToOldSkeleton;
1096 Перебор — for (FCompilerData& CompilerData : CurrentlyCompilingBPs)
1098   Объявляет — UBlueprint* BP = CompilerData.BP;
1099   Объявляет — UClass* OldSkeletonClass = BP->SkeletonGeneratedClass;
1100   Если (OldSkeletonClass)
1102     Если (Private::ConsoleVariables::bEnableSkelReinstUpdate)
1104       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MoveDependentSkelToReinst)
1106       Вызывает FBlueprintCompileReinstancer::MoveDependentSkelToReinst(OldSkeletonClass, NewSkeletonToOldSkeleton)
1108     Иначе
1111       Вызывает MoveSkelCDOAside(OldSkeletonClass, NewSkeletonToOldSkeleton)
1121 Объявляет — bool bSkipUnneededDependencyCompilation = !Private::ConsoleVariables::bForceAllDependenciesToRecompile;
1122 Объявляет — TSet<UObject*> OldFunctionsWithSignatureChanges;
1124 Перебор — for (FCompilerData& CompilerData : CurrentlyCompilingBPs)
1126   Объявляет — UBlueprint* BP = CompilerData.BP;
1128   Если (CompilerData.ShouldRegenerateSkeleton())
1130     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RecompileSkeleton)
1131     Вызывает SCOPED_LOADTIMER_ASSET_TEXT(*BP->GetPathName())
1133     Если (BlueprintsCompiledOrSkeletonCompiled)
1135       Вызывает BlueprintsCompiledOrSkeletonCompiled->Add(BP)
1138     Записывает в BP->SkeletonGeneratedClass значение FastGenerateSkeletonClass(BP, *(CompilerData.Compiler), CompilerData.IsSkeletonOnly(), CompilerData.SkeletonFixupData)
1139     Объявляет — UBlueprintGeneratedClass* AuthoritativeClass = Cast<UBlueprintGeneratedClass>(BP->GeneratedClass);
1140     Если (AuthoritativeClass && bSkipUnneededDependencyCompilation)
1142       Если (CompilerData.InternalOptions.CompileType == EKismetCompileType::Full )
1144         Цикл — for (TFieldIterator<UFunction> FuncIt(AuthoritativeClass, EFieldIteratorFlags::ExcludeSuper); FuncIt; ++FuncIt)
1146           Объявляет — UFunction* OldFunction = *FuncIt;
1148           Если (!OldFunction->HasAnyFunctionFlags(EFunctionFlags::FUNC_BlueprintCallable))
1150             Переходит к следующей итерации — continue;
1156           Объявляет — UFunction* NewFunction = BP->SkeletonGeneratedClass->FindFunctionByName((OldFunction)->GetFName());
1157           Если ( NewFunction == nullptr || !NewFunction->IsSignatureCompatibleWith(OldFunction) || // If a function changes its net flags, callers may now need to do a full EX_FinalFunction/EX_VirtualFunction // instead of a EX_LocalFinalFunction/EX_LocalVirtualFunction: NewFunction->HasAnyFunctionFlags(FUNC_NetFuncFlags) != OldFunction->HasAnyFunctionFlags(FUNC_NetFuncFlags))
1163             Вызывает OldFunctionsWithSignatureChanges.Add(OldFunction)
1164             Выходит из ближайшего цикла или switch — break;
1170   Иначе
1172     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RelinkSkeleton)
1176     Вызывает RelinkSkeleton(BP->SkeletonGeneratedClass)
1179   Если (CompilerData.ShouldMarkUpToDateAfterSkeletonStage())
1182     Записывает в BP->Status значение BP->bHasBeenRegenerated ? CompilerData.OriginalBPStatus : BS_UpToDate
1183     Записывает в BP->bHasBeenRegenerated значение true
1184     Если (BP->GeneratedClass)
1186       Вызывает BP->GeneratedClass->ClearFunctionMapsCaches()
1193 Перебор — for (FCompilerData& CompilerData : CurrentlyCompilingBPs)
1195   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FixUpDelegateParameters)
1197   Объявляет — UBlueprint* BP = CompilerData.BP;
1198   Объявляет — TArray<FSkeletonFixupData>& ParamsToFix = CompilerData.SkeletonFixupData;
1199   Перебор — for( const FSkeletonFixupData& FixupData : ParamsToFix )
1201     Если (FDelegateProperty* DelegateProperty = CastField<FDelegateProperty>(FixupData.DelegateProperty))
1203       Вызывает FSkeletonFixupData::FixUpDelegateProperty(DelegateProperty, FixupData.MemberReference, BP->SkeletonGeneratedClass)
1205     Иначе
1205       Если (FMulticastDelegateProperty* MCDelegateProperty = CastField<FMulticastDelegateProperty>(FixupData.DelegateProperty))
1207         Вызывает FSkeletonFixupData::FixUpDelegateProperty(MCDelegateProperty, FixupData.MemberReference, BP->SkeletonGeneratedClass)
1214 Если (bSkipUnneededDependencyCompilation)
1216   Объявляет — const auto HasNoReferencesToChangedFunctions = [&OldFunctionsWithSignatureChanges](FCompilerData& Data) { if(!Data.ShouldSkipIfDependenciesAreUnchanged()) { return false; } // Anim BPs cannot skip un-needed dependency compilation as their property access bytecode // will need refreshing due to external class layouts changing (they require at least a bytecode recompile or a relink) const bool bIsAnimBlueprintClass = !!Cast<UAnimBlueprint>(Data.BP); if(bIsAnimBlueprintClass) { return false; } // if our parent is still being compiled, then we still need to be compiled: UClass* Iter = Data.BP->ParentClass; while(Iter) { if(UBlueprint* BP = Cast<UBlueprint>(Iter->ClassGeneratedBy)) { if(BP->bBeingCompiled) { return false; } } Iter = Iter->GetSuperClass(); } // look for references to a function with a signature change // in the old class, if it has none, we can skip bytecode recompile: bool bHasNoReferencesToChangedFunctions = true; UBlueprintGeneratedClass* BPGC = Cast<UBlueprintGeneratedClass>(Data.BP->GeneratedClass); if(BPGC) { for(UFunction* CalledFunction : BPGC->CalledFunctions) { if(OldFunctionsWithSignatureChanges.Contains(CalledFunction)) { bHasNoReferencesToChangedFunctions = false; break; } } } if(bHasNoReferencesToChangedFunctions) { // This BP is not actually going to be compiled, clean it up: Data.BP->bBeingCompiled = false; Data.BP->CurrentMessageLog = nullptr; if(UPackage* Package = Data.BP->GetOutermost()) { Package->SetDirtyFlag(Data.bPackageWasDirty); } if(Data.ResultsLog) { Data.ResultsLog->EndEvent(); } Data.BP->bQueuedForCompilation = false; } return bHasNoReferencesToChangedFunctions; };
1281   Вызывает CurrentlyCompilingBPs.RemoveAll(HasNoReferencesToChangedFunctions)
1288 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DetectNewDefaultVariables)
1290 Перебор — for (FCompilerData& CompilerData : CurrentlyCompilingBPs)
1292   Если (CompilerData.JobType == ECompilationManagerJobType::Normal && CompilerData.BP->bHasBeenRegenerated && // Note: This ensures that we'll only do this after the Blueprint has been loaded/created; otherwise the class may not contain any properties to find. CompilerData.BP->GeneratedClass && !CompilerData.ShouldSkipNewVariableDefaultsDetection())
1297     Объявляет — const UClass* ParentClass = CompilerData.BP->ParentClass;
1298     Цикл с условием — while (const UBlueprint* ParentBP = UBlueprint::GetBlueprintFromClass(ParentClass))
1300       Перебор — for (const FBPVariableDescription& ParentBPVarDesc : ParentBP->NewVariables)
1302         Если (!CompilerData.BP->GeneratedClass->FindPropertyByName(ParentBPVarDesc.VarName))
1304           Вызывает CompilerData.NewDefaultVariables.Add(ParentBPVarDesc)
1308       Записывает в ParentClass значение ParentBP->ParentClass
1314 Вызывает SlowTask.EnterProgressFrame()
1317 Перебор — for (FCompilerData& CompilerData : CurrentlyCompilingBPs)
1319   Если (!CompilerData.ShouldReconstructNodes())
1321     Переходит к следующей итерации — continue;
1324   Объявляет — UBlueprint* BP = CompilerData.BP;
1325   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ReconstructNodes)
1326   Вызывает SCOPED_LOADTIMER_ASSET_TEXT(*BP->GetPathName())
1327   Вызывает UE_TRACK_REFERENCING_PACKAGE_SCOPED(BP, PackageAccessTrackingOps::NAME_CookerBuildObject)
1329   Вызывает ConformToParentAndInterfaces(BP)
1332   Если (BP->bIsRegeneratingOnLoad)
1334     Вызывает FBlueprintEditorUtils::ReconstructAllNodes(BP)
1335     Вызывает FBlueprintEditorUtils::ReplaceDeprecatedNodes(BP)
1337   Иначе
1341     Вызывает FBlueprintCompileReinstancer::OptionallyRefreshNodes(BP)
1342     Объявляет — TArray<UBlueprint*> DependentBlueprints;
1343     Вызывает FBlueprintEditorUtils::GetDependentBlueprints(BP, DependentBlueprints)
1345     Перебор — for (UBlueprint* CurrentBP : DependentBlueprints)
1347       Объявляет — const EBlueprintStatus OriginalStatus = CurrentBP->Status;
1348       Объявляет — UPackage* const Package = CurrentBP->GetOutermost();
1349       Объявляет — const bool bStartedWithUnsavedChanges = Package != nullptr ? Package->IsDirty() : true;
1351       Вызывает FBlueprintEditorUtils::RefreshExternalBlueprintDependencyNodes(CurrentBP, BP->GeneratedClass)
1353       Записывает в CurrentBP->Status значение OriginalStatus
1354       Если (Package != nullptr && Package->IsDirty() && !bStartedWithUnsavedChanges)
1356         Вызывает Package->SetDirtyFlag(false)
1363   Если (GEditor && GIsEditor)
1365     Вызывает GEditor->BroadcastBlueprintPreCompile(BP)
1369   Если (CompilerData.ShouldUpdateBlueprintSearchMetadata())
1372     Если (GEditor && GIsEditor)
1375       Если (!BP->bIsRegeneratingOnLoad)
1377         Вызывает FFindInBlueprintSearchManager::Get().AddOrUpdateBlueprintSearchMetadata(BP)
1386   Записывает в BP->bHasBeenRegenerated значение true
1389 Вызывает SlowTask.EnterProgressFrame()
1395 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ReinstanceQueued)
1396 Перебор — for (FCompilerData& CompilerData : CurrentlyCompilingBPs)
1401   Если (CompilerData.ShouldSkipReinstancerCreation())
1403     Переходит к следующей итерации — continue;
1407   Объявляет — bool bRequiresReinstance = CompilerData.ShouldInitiateReinstancing();
1408   Если (!bRequiresReinstance)
1410     Объявляет — UClass* Iter = CompilerData.BP->GeneratedClass;
1411     Если (!Iter)
1413       Записывает в bRequiresReinstance значение true
1415     Цикл с условием — while (Iter)
1417       Если (Iter->HasAnyClassFlags(CLASS_NewerVersionExists))
1419         Записывает в bRequiresReinstance значение true
1420         Выходит из ближайшего цикла или switch — break;
1423       Записывает в Iter значение Iter->GetSuperClass()
1427   Если (!bRequiresReinstance)
1429     Переходит к следующей итерации — continue;
1432   Объявляет — UBlueprint* BP = CompilerData.BP;
1433   Вызывает SCOPED_LOADTIMER_ASSET_TEXT(*BP->GetPathName())
1435   Если (BP->GeneratedClass)
1437     Вызывает OldCDOs.Add(BP, BP->GeneratedClass->GetDefaultObject(false))
1440   Объявляет — EBlueprintCompileReinstancerFlags CompileReinstancerFlags = EBlueprintCompileReinstancerFlags::AutoInferSaveOnCompile | EBlueprintCompileReinstancerFlags::AvoidCDODuplication;
1444   Если (CompilerData.UseDeltaSerializationDuringReinstancing())
1446     Обновляет CompileReinstancerFlags операцией |= с EBlueprintCompileReinstancerFlags::UseDeltaSerialization
1449   Записывает в CompilerData.Reinstancer значение TSharedPtr<FBlueprintCompileReinstancer>( new FBlueprintCompileReinstancer( BP->GeneratedClass, CompileReinstancerFlags ) )
1456   Если (CompilerData.Compiler.IsValid())
1458     Записывает в CompilerData.Compiler->OldClass значение Cast<UBlueprintGeneratedClass>(CompilerData.Reinstancer->DuplicatedClass)
1461   Если (BP->GeneratedClass)
1463     Записывает в BP->GeneratedClass->bLayoutChanging значение true
1464     Вызывает CompilerData.Reinstancer->SaveSparseClassData(BP->GeneratedClass)
1469 Вызывает SlowTask.EnterProgressFrame()
1472 Перебор — for (FCompilerData& CompilerData : CurrentlyCompilingBPs)
1474   Объявляет — UBlueprint* BP = CompilerData.BP;
1475   Если (BP->GeneratedClass && BP->GeneratedClass->GetSuperClass()->HasAnyClassFlags(CLASS_NewerVersionExists))
1477     Вызывает BP->GeneratedClass->SetSuperStruct(BP->GeneratedClass->GetSuperClass()->GetAuthoritativeClass())
1479   Если (BP->GeneratedClass && CompilerData.Reinstancer.IsValid())
1481     Вызывает CompilerData.Reinstancer->TakeOwnershipOfSparseClassData(BP->GeneratedClass)
1485 Вызывает SlowTask.EnterProgressFrame()
1488 Записывает в bGeneratedClassLayoutReady значение false
1489 Перебор — for (FCompilerData& CompilerData : CurrentlyCompilingBPs)
1491   Объявляет — UBlueprint* BP = CompilerData.BP;
1492   Если (CompilerData.ShouldCompileClassLayout())
1494     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CompileClassLayout)
1495     Вызывает SCOPED_LOADTIMER_ASSET_TEXT(*BP->GetPathName())
1497     Вызывает ensure( BP->GeneratedClass == nullptr || BP->GeneratedClass->GetDefaultObject(false) == nullptr || BP->GeneratedClass->GetDefaultObject(false)->GetClass() != BP->GeneratedClass)
1501     Если (BP->ParentClass)
1503       Если (BP->GeneratedClass)
1505         Вызывает BP->GeneratedClass->SetDefaultObject(nullptr)
1509       Записывает в BP->bDisplayCompilePIEWarning значение true
1513       Объявляет — FKismetCompilerContext& CompilerContext = *(CompilerData.Compiler);
1514       Вызывает CompilerContext.CompileClassLayout(EInternalCompilerFlags::PostponeLocalsGenerationUntilPhaseTwo)
1517       Объявляет — TArray<UClass*> ClassesToRelink;
1518       Вызывает GetDerivedClasses(BP->GeneratedClass, ClassesToRelink, false)
1519       Перебор — for (UClass* ChildClass : ClassesToRelink)
1521         Вызывает ChildClass->Bind()
1522         Вызывает ChildClass->StaticLink()
1523         Вызывает ensure(ChildClass->GetDefaultObject(false) == nullptr)
1526     Иначе
1528       Вызывает CompilerData.ActiveResultsLog->Error(*LOCTEXT("KismetCompileError_MalformedParentClasss", "Blueprint @@ has missing or NULL parent class.").ToString(), BP)
1531   Иначе
1531     Если (CompilerData.Compiler.IsValid() && BP->GeneratedClass)
1533       Вызывает CompilerData.Compiler->SetNewClass( CastChecked<UBlueprintGeneratedClass>(BP->GeneratedClass) )
1549 Вызывает FixupDelegateProperties(CurrentlyCompilingBPs)
1551 Записывает в bGeneratedClassLayoutReady значение true
1553 Вызывает ProcessExtensions(CurrentlyCompilingBPs)
1555 Вызывает SlowTask.EnterProgressFrame()
1558 Объявляет — UBlueprintEditorSettings* Settings = GetMutableDefault<UBlueprintEditorSettings>();
1560 Объявляет — const bool bSaveBlueprintsAfterCompile = Settings->SaveOnCompile == SoC_Always;
1561 Объявляет — const bool bSaveBlueprintAfterCompileSucceeded = Settings->SaveOnCompile == SoC_SuccessOnly;
1563 Перебор — for (FCompilerData& CompilerData : CurrentlyCompilingBPs)
1565   Объявляет — UBlueprint* BP = CompilerData.BP;
1566   Объявляет — UClass* BPGC = BP->GeneratedClass;
1568   Если (!CompilerData.ShouldCompileClassFunctions())
1570     Если ( BPGC && ( BPGC->GetDefaultObject(false) == nullptr || BPGC->GetDefaultObject(false)->GetClass() != BPGC) )
1574       Если (CompilerData.Reinstancer.IsValid())
1576         Вызывает CompilerData.Reinstancer->PropagateSparseClassDataToNewClass(BPGC)
1585       Вызывает FBlueprintClassFlagUtils::PropagateParentClassFlags_CompileClassLayout(BPGC)
1586       Вызывает FBlueprintClassFlagUtils::PropagateParentClassFlags_FinishCompilingClass(BPGC)
1587       Вызывает FBlueprintClassFlagUtils::AppendPropertyBasedClassFlags(BPGC)
1590       Записывает в BPGC->bLayoutChanging значение false
1591       Вызывает BPGC->Bind()
1592       Вызывает BPGC->StaticLink(true)
1595       Вызывает BPGC->SetDefaultObject(nullptr)
1596       Вызывает BPGC->GetDefaultObject(true)
1599     Если (CompilerData.IsSkeletonOnly() && BP->bIsRegeneratingOnLoad)
1601       Ветка препроцессора — #if DO_GUARD_SLOW
1602         Вызывает ensure(FBlueprintEditorUtils::IsDataOnlyBlueprint(BP))
1605       Вызывает FKismetEditorUtilities::ConformBlueprintFlagsAndComponents(BP)
1606       Если (BP->GeneratedClass)
1608         Вызывает FBlueprintEditorUtils::RecreateClassMetaData(BP, BP->GeneratedClass, true)
1612   Иначе
1614     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CompileClassFunctions)
1615     Вызывает SCOPED_LOADTIMER_ASSET_TEXT(*BP->GetPathName())
1618     Если (BPGC)
1620       Если (CompilerData.Reinstancer.IsValid())
1622         Вызывает CompilerData.Reinstancer->PropagateSparseClassDataToNewClass(BPGC)
1625       Если ( BPGC->GetDefaultObject(false) && BPGC->GetDefaultObject(false)->GetClass() == BPGC)
1630         Вызывает ensureAlwaysMsgf(false, TEXT("ClassDefaultObject for %s created at the wrong time - it may be corrupt. It is recommended that you save all data and restart the editor session"), *BP->GetName() )
1635         Вызывает BPGC->GetDefaultObject(false)->Rename( nullptr, // destination - this is the important part of this call. Moving the object // out of the way so we can reuse its name: GetTransientPackage(), // Rename options: REN_DoNotDirty | REN_DontCreateRedirectors )
1644       Вызывает BPGC->SetDefaultObject(nullptr)
1647       Записывает в BPGC->bLayoutChanging значение false
1649       Объявляет — FKismetCompilerContext& CompilerContext = *(CompilerData.Compiler);
1650       Вызывает CompilerContext.CompileFunctions( EInternalCompilerFlags::PostponeLocalsGenerationUntilPhaseTwo |EInternalCompilerFlags::PostponeDefaultObjectAssignmentUntilReinstancing |EInternalCompilerFlags::SkipRefreshExternalBlueprintDependencyNodes )
1657     Если (CompilerData.ActiveResultsLog->NumErrors == 0)
1660       Записывает в BP->Status значение (0 == CompilerData.ActiveResultsLog->NumWarnings) ? BS_UpToDate : BS_UpToDateWithWarnings
1662       Записывает в BP->BlueprintSystemVersion значение UBlueprint::GetCurrentBlueprintSystemVersion()
1665       Вызывает FKismetDebugUtilities::ForeachBreakpoint( BP, [](FBlueprintBreakpoint& Breakpoint) { FKismetDebugUtilities::ReapplyBreakpoint(Breakpoint); } )
1673     Иначе
1675       Записывает в BP->Status значение BS_Error
1679     Если (!BP->bIsRegeneratingOnLoad)
1681       Если (bSaveBlueprintsAfterCompile || (bSaveBlueprintAfterCompileSucceeded && BP->Status == BS_UpToDate))
1683         Вызывает CompiledBlueprintsToSave.Add(BP)
1688   Если (BPGC)
1690     Обновляет BPGC->ClassFlags операцией &= с ~CLASS_ReplicationDataIsSetUp
1691     Вызывает BPGC->SetUpRuntimeReplicationData()
1694   Вызывает FKismetCompilerUtilities::UpdateDependentBlueprints(BP)
1696   Вызывает ensure(BPGC == nullptr || BPGC->GetDefaultObject(false)->GetClass() == BPGC)
1700 Вызывает SlowTask.EnterProgressFrame()
1703 Объявляет — double TimeReinstancing = 0.0;
1706 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MoveOldClassesToNewClasses)
1708 Объявляет — TArray<FReinstancingJob> Reinstancers;
1711 Перебор — for (FCompilerData& CompilerData : CurrentlyCompilingBPs)
1713   Если (CompilerData.Reinstancer.IsValid() && CompilerData.Reinstancer->ClassToReinstance)
1715     Вызывает Reinstancers.Push( FReinstancingJob( CompilerData.Reinstancer, CompilerData.Compiler ) )
1721 Объявляет — FScopedDurationTimer ReinstTimer(TimeReinstancing);
1722 Вызывает ReinstanceBatch(Reinstancers, MutableView(ClassesToReinstance), InLoadContext, OldToNewTemplates)
1725 Перебор — for (FReinstancingJob& ReinstancingJob : Reinstancers)
1727   Если (ReinstancingJob.ArchetypeInstancesWithCachedArchetypes.Num() > 0)
1729     Вызывает ObjectsWithCachedArchetypesForReinstancing.Append(ObjectPtrWrap(MoveTemp(ReinstancingJob.ArchetypeInstancesWithCachedArchetypes)))
1730     Записывает в ReinstancingJob.ArchetypeInstancesWithCachedArchetypes значение {}
1739 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SetNewDefaultVariables)
1741 Перебор — for (FCompilerData& CompilerData : CurrentlyCompilingBPs)
1743   Если (!CompilerData.NewDefaultVariables.Num())
1745     Переходит к следующей итерации — continue;
1748   Объявляет — const UBlueprintGeneratedClass* GenClass = Cast<UBlueprintGeneratedClass>(CompilerData.BP->GeneratedClass);
1750   Если (GenClass && GenClass->GetDefaultObject(false))
1752     Перебор — for (const FBPVariableDescription& NewInheritedVar : CompilerData.NewDefaultVariables)
1754       Если (const FProperty* MatchingProperty = GenClass->FindPropertyByName(NewInheritedVar.VarName))
1756         Вызывает FBlueprintEditorUtils::PropertyValueFromString(MatchingProperty, NewInheritedVar.DefaultValue, reinterpret_cast<uint8*>(GenClass->GetDefaultObject(false)))
1764 Перебор — for (FCompilerData& CompilerData : CurrentlyCompilingBPs)
1766   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PostCDOCompiled)
1768   Если (CompilerData.Compiler.IsValid())
1770     Вызывает SCOPED_LOADTIMER_ASSET_TEXT(*CompilerData.BP->GetPathName())
1771     Объявляет — UObject::FPostCDOCompiledContext PostCDOCompiledContext;
1772     Записывает в PostCDOCompiledContext.bIsRegeneratingOnLoad значение CompilerData.BP->bIsRegeneratingOnLoad
1773     Записывает в PostCDOCompiledContext.bIsSkeletonOnly значение CompilerData.IsSkeletonOnly()
1774     Если ( UE::Private::bRunArchetypePostLoadEarly && PostCDOCompiledContext.bIsSkeletonOnly)
1779       Обновляет PostCDOCompiledContext.bIsSkeletonOnly операцией &= с !PostCDOCompiledContext.bIsRegeneratingOnLoad
1782     Вызывает CompilerData.Compiler->PostCDOCompiled(PostCDOCompiledContext)
1787 Перебор — for (FCompilerData& CompilerData : CurrentlyCompilingBPs)
1789   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ClearTemporaryFlags)
1791   Объявляет — UBlueprint* BP = CompilerData.BP;
1795   Вызывает FBlueprintEditorUtils::UpdateDelegatesInBlueprint(BP)
1800   Если (!CompilerData.IsSkeletonOnly() && !BP->bIsRegeneratingOnLoad && BP->GeneratedClass)
1802     Вызывает FKismetEditorUtilities::StripExternalComponents(BP)
1804     Если (BP->SimpleConstructionScript)
1806       Вызывает BP->SimpleConstructionScript->FixupRootNodeParentReferences()
1809     Если (BP->Status != BS_Error)
1811       Если (CompilerData.Compiler.IsValid())
1814         Вызывает CompilerData.Compiler->ValidateGeneratedClass(CastChecked<UBlueprintGeneratedClass>(BP->GeneratedClass))
1816         Если (CompilerData.ShouldValidateClassDefaultObject())
1819           Объявляет — const UObject* ClassDefaultObject = BP->GeneratedClass->GetDefaultObject(false);
1820           Если (ensureAlways(ClassDefaultObject))
1822             Вызывает FKismetCompilerUtilities::ValidateEnumProperties(ClassDefaultObject, *CompilerData.ActiveResultsLog)
1824             Объявляет — FDataValidationContext Context;
1827             Если (UE::Kismet::BlueprintCompilationManager::Private::ConsoleVariables::bDoFullDataValidationDuringCompilation)
1829               Объявляет — EDataValidationResult ValidateBlueprintResult = BP->IsDataValid(/*out*/ Context);
1831             Иначе
1833               Объявляет — EDataValidationResult ValidateCDOResult = ClassDefaultObject->IsDataValid(/*out*/ Context);
1836             Если (Context.GetNumErrors() + Context.GetNumWarnings() > 0)
1838               Объявляет — TArray<FText> Warnings, Errors;
1839               Вызывает Context.SplitIssues(Warnings, Errors)
1841               Перебор — for (const FText& Warning : Warnings)
1843                 Вызывает CompilerData.ActiveResultsLog->Warning(*Warning.ToString())
1846               Перебор — for (const FText& Error : Errors)
1848                 Вызывает CompilerData.ActiveResultsLog->Error(*Error.ToString())
1853             Если (CompilerData.ActiveResultsLog->NumErrors > 0)
1855               Записывает в BP->Status значение BS_Error
1857             Иначе
1857               Если (BP->Status == BS_UpToDate && CompilerData.ActiveResultsLog->NumWarnings > 0)
1859                 Записывает в BP->Status значение BS_UpToDateWithWarnings
1864       Иначе
1866         Вызывает UBlueprint::ValidateGeneratedClass(BP->GeneratedClass)
1871   Если (CompilerData.ShouldRegisterCompilerResults())
1873     Если (IsInGameThread())
1876       Объявляет — FScopedBlueprintMessageLog MessageLog(BP);
1877       Вызывает MessageLog.Log->ClearMessages()
1878       Вызывает MessageLog.Log->AddMessages(CompilerData.ActiveResultsLog->Messages, false)
1880     Иначе
1882       Вызывает Async(EAsyncExecution::TaskGraphMainThread, [Messages = CompilerData.ActiveResultsLog->Messages, WeakBP = TWeakObjectPtr<UBlueprint>(BP)]() { if (WeakBP.IsValid()) { FScopedBlueprintMessageLog MessageLog(WeakBP.Get()); MessageLog.Log->ClearMessages(); MessageLog.Log->AddMessages(Messages, false); } } )
1897   Если (CompilerData.ShouldSetTemporaryBlueprintFlags())
1899     Записывает в BP->bBeingCompiled значение false
1900     Записывает в BP->CurrentMessageLog значение nullptr
1901     Записывает в BP->bIsRegeneratingOnLoad значение false
1904   Если (UPackage* Package = BP->GetOutermost())
1906     Вызывает Package->SetDirtyFlag(CompilerData.bPackageWasDirty)
1912 Перебор — for (FCompilerData& CompilerData : CurrentlyCompilingBPs)
1914   Если (CompilerData.ShouldCompileClassFunctions())
1916     Если (BlueprintsCompiled)
1918       Вызывает BlueprintsCompiled->Add(CompilerData.BP)
1921     Если (!bSuppressBroadcastCompiled)
1924       Объявляет — TGuardValue<std::atomic<bool>, bool> ReinstancingGuard(GIsReinstancing, true);
1925       Вызывает CompilerData.BP->BroadcastCompiled()
1928     Переходит к следующей итерации — continue;
1931   Объявляет — UBlueprint* BP = CompilerData.BP;
1932   Цикл — for( TFieldIterator<UFunction> FuncIter(BP->GeneratedClass, EFieldIteratorFlags::ExcludeSuper); FuncIter; ++FuncIter )
1934     Объявляет — UFunction* CurrentFunction = *FuncIter;
1935     Если ( CurrentFunction->Script.Num() > 0 )
1937       Объявляет — FFixupBytecodeReferences ValidateAr(CurrentFunction);
1942 Если (!bSuppressBroadcastCompiled)
1944   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BroadcastBlueprintCompiled)
1946   Если (GEditor)
1948     Вызывает GEditor->BroadcastBlueprintCompiled()
1953 Вызывает SlowTask.EnterProgressFrame()
1955 Перебор — for (FCompilerData& CompilerData : CurrentlyCompilingBPs)
1957   Если (CompilerData.ResultsLog)
1959     Вызывает CompilerData.ResultsLog->EndEvent()
1961   Записывает в CompilerData.BP->bQueuedForCompilation значение false
1965 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UEdGraphPin::Purge)
1966 Вызывает UEdGraphPin::Purge()
1969 Вызывает SlowTask.EnterProgressFrame()
1971 Вызывает UE_LOGFMT(LogBlueprint, Display, "Finished compiling {0} Blueprint(s):", CurrentlyCompilingBPs.Num())
1972 Перебор — for (const FCompilerData& CompilerData : CurrentlyCompilingBPs)
1974   Вызывает UE_LOGFMT(LogBlueprint, Display, "\t{0}", CompilerData.BP->GetFullName())
1976 Вызывает UE_LOGFMT(LogBlueprint, Display, "\tTime Compiling: {0} ms. Time Reinstancing: {1} ms.", TimeCompiling * 1000.0, TimeReinstancing * 1000.0)
1978 Вызывает VerifyNoQueuedRequests(CurrentlyCompilingBPs)
```

<a id="sym-1042048"></a>

## UE_TRACE_EVENT_BEGIN::__anona24ec6410102

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 893 · function

```
UE_TRACE_EVENT_BEGIN::__anona24ec6410102(FCompilerData& Data)
```

Лямбда AST · строки 893–910

```
892 Захват лямбды — []
894 Если (!IsValid(Data.BP))
896   Вызывает check(!Data.BP->bBeingCompiled)
897   Вызывает check(Data.BP->CurrentMessageLog == nullptr)
898   Если (UPackage* Package = Data.BP->GetOutermost())
900     Вызывает Package->SetDirtyFlag(Data.bPackageWasDirty)
902   Если (Data.ResultsLog)
904     Вызывает Data.ResultsLog->EndEvent()
906   Записывает в Data.BP->bQueuedForCompilation значение false
907   Возвращает true
909 Возвращает false
```

<a id="sym-1042049"></a>

## UE_TRACE_EVENT_BEGIN::__anona24ec6410202

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 934 · function

```
int32 UE_TRACE_EVENT_BEGIN::__anona24ec6410202(const UBlueprint* BP, auto& Self)
```

Лямбда AST · строки 934–952

```
933 Захват лямбды — [&]
935 Если (const int32* Cached = IntendedDepths.Find(BP))
937   Возвращает *Cached
939 Вызывает IntendedDepths.Add(BP, 0)
940 Объявляет — int32 Depth = 0;
941 Цикл — for (UClass* Iter = BP->ParentClass; Iter; Iter = Iter->GetSuperClass())
943   Операция — ++Depth
944   Если (const UBlueprint* ParentBP = Cast<UBlueprint>(Iter->ClassGeneratedBy))
946     Обновляет Depth операцией += с Self(ParentBP, Self)
947     Выходит из ближайшего цикла или switch — break;
950 Вызывает IntendedDepths.Add(BP, Depth)
951 Возвращает Depth
```

<a id="sym-1042050"></a>

## UE_TRACE_EVENT_BEGIN::__anona24ec6410302

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 959 · function

```
UE_TRACE_EVENT_BEGIN::__anona24ec6410302(const FCompilerData& CompilerDataA, const FCompilerData& CompilerDataB)
```

Лямбда AST · строки 959–999

```
958 Захват лямбды — [&IntendedDepths]
960 Объявляет — UBlueprint& A = *(CompilerDataA.BP);
961 Объявляет — UBlueprint& B = *(CompilerDataB.BP);
963 Объявляет — bool bAIsInterface = FBlueprintEditorUtils::IsInterfaceBlueprint(&A);
964 Объявляет — bool bBIsInterface = FBlueprintEditorUtils::IsInterfaceBlueprint(&B);
966 Если (bAIsInterface && !bBIsInterface)
968   Возвращает true
970 Иначе
970   Если (bBIsInterface && !bAIsInterface)
972     Возвращает false
979 Если (A.GeneratedClass == nullptr && B.GeneratedClass == nullptr)
981   Возвращает A.GetFName().LexicalLess(B.GetFName())
983 Иначе
983   Если (A.GeneratedClass == nullptr)
985     Возвращает false
987   Иначе
987     Если (B.GeneratedClass == nullptr)
989       Возвращает true
992 Объявляет — const int32 DepthA = IntendedDepths.FindRef(&A);
993 Объявляет — const int32 DepthB = IntendedDepths.FindRef(&B);
994 Если (DepthA != DepthB)
996   Возвращает DepthA < DepthB
998 Возвращает A.GetFName().LexicalLess(B.GetFName())
```

<a id="sym-1042051"></a>

## UE_TRACE_EVENT_BEGIN::__anona24ec6410402

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 1217 · function

```
UE_TRACE_EVENT_BEGIN::__anona24ec6410402(FCompilerData& Data)
```

Лямбда AST · строки 1217–1278

```
1216 Захват лямбды — [&OldFunctionsWithSignatureChanges]
1218 Если (!Data.ShouldSkipIfDependenciesAreUnchanged())
1220   Возвращает false
1225 Объявляет — const bool bIsAnimBlueprintClass = !!Cast<UAnimBlueprint>(Data.BP);
1226 Если (bIsAnimBlueprintClass)
1228   Возвращает false
1232 Объявляет — UClass* Iter = Data.BP->ParentClass;
1233 Цикл с условием — while(Iter)
1235   Если (UBlueprint* BP = Cast<UBlueprint>(Iter->ClassGeneratedBy))
1237     Если (BP->bBeingCompiled)
1239       Возвращает false
1242   Записывает в Iter значение Iter->GetSuperClass()
1247 Объявляет — bool bHasNoReferencesToChangedFunctions = true;
1248 Объявляет — UBlueprintGeneratedClass* BPGC = Cast<UBlueprintGeneratedClass>(Data.BP->GeneratedClass);
1249 Если (BPGC)
1251   Перебор — for(UFunction* CalledFunction : BPGC->CalledFunctions)
1253     Если (OldFunctionsWithSignatureChanges.Contains(CalledFunction))
1255       Записывает в bHasNoReferencesToChangedFunctions значение false
1256       Выходит из ближайшего цикла или switch — break;
1261 Если (bHasNoReferencesToChangedFunctions)
1264   Записывает в Data.BP->bBeingCompiled значение false
1265   Записывает в Data.BP->CurrentMessageLog значение nullptr
1266   Если (UPackage* Package = Data.BP->GetOutermost())
1268     Вызывает Package->SetDirtyFlag(Data.bPackageWasDirty)
1270   Если (Data.ResultsLog)
1272     Вызывает Data.ResultsLog->EndEvent()
1274   Записывает в Data.BP->bQueuedForCompilation значение false
1277 Возвращает bHasNoReferencesToChangedFunctions
```

<a id="sym-1042052"></a>

## UE_TRACE_EVENT_BEGIN::__anona24ec6410502

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 1668 · function

```
UE_TRACE_EVENT_BEGIN::__anona24ec6410502(FBlueprintBreakpoint& Breakpoint)
```

Лямбда AST · строки 1668–1670

```
1667 Захват лямбды — []
1669 Вызывает FKismetDebugUtilities::ReapplyBreakpoint(Breakpoint)
```

<a id="sym-1042053"></a>

## UE_TRACE_EVENT_BEGIN::__anona24ec6410602

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 1884 · function

```
UE_TRACE_EVENT_BEGIN::__anona24ec6410602()
```

Лямбда AST · строки 1884–1891

```
1883 Захват лямбды — [Messages = CompilerData.ActiveResultsLog->Messages, WeakBP = TWeakObjectPtr<UBlueprint>(BP)]
1885 Если (WeakBP.IsValid())
1887   Объявляет — FScopedBlueprintMessageLog MessageLog(WeakBP.Get());
1888   Вызывает MessageLog.Log->ClearMessages()
1889   Вызывает MessageLog.Log->AddMessages(Messages, false)
```

<a id="sym-1042054"></a>

## FBlueprintCompilationManagerImpl::FixupDelegateProperties

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 1981 · function

```
void FBlueprintCompilationManagerImpl::FixupDelegateProperties(const TArray<FCompilerData> & InCurrentlyCompilingBPs)
```

AST · строки 1981–2031

```
1983 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FixupDelegateProperties)
1985 Если (InCurrentlyCompilingBPs.Num() <= 1)
1988   Завершает вызов без значения
1992 Объявляет — TMap<FFieldVariant, FFieldVariant> AllFieldMappings;
1993 Перебор — for (const FCompilerData& CompilerData : InCurrentlyCompilingBPs)
1996   Если (CompilerData.Reinstancer.IsValid())
1998     Объявляет — TMap<FFieldVariant, FFieldVariant> FieldMappings;
1999     Вызывает CompilerData.Reinstancer->GenerateFieldMappings(FieldMappings)
2000     Вызывает AllFieldMappings.Append(MoveTemp(FieldMappings))
2004 Объявляет — auto FixupDelegateProperty = [&AllFieldMappings](FDelegateProperty* DelegateProperty) { // See if the current signature references a stale function (i.e. one that has been regenerated). auto* PossiblyStaleFunctionPtr = &DelegateProperty->SignatureFunction; if (FFieldVariant* GeneratedFunctionMapping = AllFieldMappings.Find(*PossiblyStaleFunctionPtr)) { // Update the stale reference to point to the regenerated function instead. *PossiblyStaleFunctionPtr = CastChecked<UFunction>(GeneratedFunctionMapping->ToUObject()); } };
2015 Перебор — for (const TPair<FFieldVariant, FFieldVariant>& FieldMapping : AllFieldMappings)
2018   Если (FDelegateProperty* ClassDelegateProperty = CastField<FDelegateProperty>(FieldMapping.Value.ToField()))
2020     Вызывает FixupDelegateProperty(ClassDelegateProperty)
2022   Иначе
2022     Если (UFunction* Function = Cast<UFunction>(FieldMapping.Value.ToUObject()))
2025       Перебор — for (FDelegateProperty* LocalDelegateProperty : TFieldRange<FDelegateProperty>(Function, EFieldIterationFlags::IncludeDeprecated))
2027         Вызывает FixupDelegateProperty(LocalDelegateProperty)
```

<a id="sym-1042055"></a>

## FBlueprintCompilationManagerImpl::FixupDelegateProperties::__anona24ec6410702

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 2005 · function

```
FBlueprintCompilationManagerImpl::FixupDelegateProperties::__anona24ec6410702(FDelegateProperty* DelegateProperty)
```

Лямбда AST · строки 2005–2013

```
2004 Захват лямбды — [&AllFieldMappings]
2007 Объявляет — auto* PossiblyStaleFunctionPtr = &DelegateProperty->SignatureFunction;
2008 Если (FFieldVariant* GeneratedFunctionMapping = AllFieldMappings.Find(*PossiblyStaleFunctionPtr))
2011   Записывает в *PossiblyStaleFunctionPtr значение CastChecked<UFunction>(GeneratedFunctionMapping->ToUObject())
```

<a id="sym-1042056"></a>

## FBlueprintCompilationManagerImpl::ProcessExtensions

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 2033 · function

```
void FBlueprintCompilationManagerImpl::ProcessExtensions(const TArray<FCompilerData> & InCurrentlyCompilingBPs)
```

AST · строки 2033–2084

```
2035 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ProcessExtensions)
2037 Если (CompilerExtensions.Num() == 0)
2039   Завершает вызов без значения
2042 Перебор — for (const FCompilerData& CompilerData : InCurrentlyCompilingBPs)
2044   Объявляет — UBlueprint* BP = CompilerData.BP;
2045   Объявляет — FBlueprintCompiledData CompiledData;
2047   Если (CompilerData.ShouldCompileClassLayout())
2050     Объявляет — UClass* Iter = BP->GetClass();
2051     Цикл с условием — while(Iter != UBlueprint::StaticClass()->GetSuperClass())
2053       Объявляет — auto* Extensions = CompilerExtensions.Find(Iter);
2054       Если (Extensions)
2057         Если (CompiledData.IntermediateGraphs.Num() == 0)
2059           Если (CompilerData.Compiler->ConsolidatedEventGraph)
2061             Вызывает CompiledData.IntermediateGraphs.Emplace(CompilerData.Compiler->ConsolidatedEventGraph)
2064           Перебор — for(const FKismetFunctionContext& Fn : CompilerData.Compiler->FunctionList)
2066             Если (Fn.SourceGraph == CompilerData.Compiler->ConsolidatedEventGraph)
2068               Переходит к следующей итерации — continue;
2071             Вызывает CompiledData.IntermediateGraphs.Emplace(Fn.SourceGraph)
2075         Перебор — for(UBlueprintCompilerExtension* Extension : *Extensions)
2077           Вызывает Extension->BlueprintCompiled(*CompilerData.Compiler, CompiledData)
2080       Записывает в Iter значение Iter->GetSuperClass()
```

<a id="sym-1042057"></a>

## FBlueprintCompilationManagerImpl::FlushReinstancingQueueImpl

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 2086 · function

```
void FBlueprintCompilationManagerImpl::FlushReinstancingQueueImpl(bool bFindAndReplaceCDOReferences,TMap<UClass *,TMap<UObject *,UObject * >> * OldToNewTemplates)
```

AST · строки 2086–2186

```
2088 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FlushReinstancingQueueImpl)
2090 Ветка препроцессора — #if WITH_EDITOR
2091   Объявляет — FScopeLock ScopeLock(&Lock);
2094 Если (GCompilingBlueprint)
2096   Завершает вызов без значения
2099 Объявляет — TGuardValue<bool> GuardTemplateNameFlag(GCompilingBlueprint, true);
2101 Если (ClassesToReinstance.Num() == 0)
2103   Вызывает ClassHashes.Reset()
2104   Завершает вызов без значения
2107 Объявляет — double TimeReinstancing = 0.0;
2108 Объявляет — int NumClassesToReinstance = ClassesToReinstance.Num();
2110 Объявляет — FScopedDurationTimer ReinstTimer(TimeReinstancing);
2112 Объявляет — TGuardValue<std::atomic<bool>, bool> ReinstancingGuard(GIsReinstancing, true);
2114 Объявляет — TMap<UClass*, UClass*> ClassesToReinstanceOwned = ObjectPtrDecay(MoveTemp(ClassesToReinstance));
2115 Записывает в ClassesToReinstance значение {}
2117 Объявляет — FReplaceInstancesOfClassParameters Options;
2118 Записывает в Options.bArchetypesAreUpToDate значение true
2119 Записывает в Options.bReplaceReferencesToOldCDOs значение bFindAndReplaceCDOReferences
2120 Записывает в Options.OldToNewTemplates значение OldToNewTemplates
2121 Записывает в Options.ConstructionVersioningData значение ClassHashes.Num() > 0 ? &ClassHashes : nullptr
2122 Вызывает FBlueprintCompileReinstancer::BatchReplaceInstancesOfClass(ClassesToReinstanceOwned, Options)
2123 Вызывает ClassHashes.Reset()
2127 Если (ObjectsWithCachedArchetypesForReinstancing.Num() > 0)
2129   Объявляет — TSet<UObject*> ObjectsWithCachedArchetypes = ObjectPtrDecay(MoveTemp(ObjectsWithCachedArchetypesForReinstancing));
2130   Записывает в ObjectsWithCachedArchetypesForReinstancing значение {}
2132   Объявляет — FEditorCacheArchetypeManager& CacheManager = FEditorCacheArchetypeManager::Get();
2133   Перебор — for (UObject* ObjectWithCachedArchetype : ObjectsWithCachedArchetypes)
2138     Если (ObjectWithCachedArchetype)
2140       Вызывает CacheManager.ResetCacheArchetype(ObjectWithCachedArchetype)
2146 Если (IsAsyncLoading() && (!IsAsyncLoadingMultithreaded() || !IsInActualLoadingThread()))
2152   Цикл — for (TMap<UClass*, UClass*>::TIterator It(ClassesToReinstanceOwned); It; ++It)
2154     Если (!ClassHasInstancesAsyncLoading(It->Key))
2157       Вызывает It->Key->DestroyPropertiesPendingDestruction()
2158       Вызывает It->Value->DestroyPropertiesPendingDestruction()
2159       Вызывает It.RemoveCurrent()
2163   Записывает в ClassesToReinstance значение ObjectPtrWrap(MoveTemp(ClassesToReinstanceOwned))
2165 Иначе
2168   Цикл — for (decltype(ClassesToReinstanceOwned)::TIterator It(ClassesToReinstanceOwned); It; ++It)
2170     Вызывает It->Key->DestroyPropertiesPendingDestruction()
2171     Вызывает It->Value->DestroyPropertiesPendingDestruction()
2176 Ветка препроцессора — #if VERIFY_NO_STALE_CLASS_REFERENCES
2177   Вызывает FBlueprintSupport::ValidateNoRefsToOutOfDateClasses()
2180 Ветка препроцессора — #if VERIFY_NO_BAD_SKELETON_REFERENCES
2181   Вызывает FBlueprintSupport::ValidateNoExternalRefsToSkeletons()
2184 Вызывает UE_LOGFMT(LogBlueprint, Display, "Finished reinstancing for {0} class(es):", NumClassesToReinstance)
2185 Вызывает UE_LOGFMT(LogBlueprint, Display, "\tTime Reinstancing: {0} ms.", TimeReinstancing * 1000.0)
```

<a id="sym-1042058"></a>

## FBlueprintCompilationManagerImpl::HasBlueprintsToCompile

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 2188 · function

```
bool FBlueprintCompilationManagerImpl::HasBlueprintsToCompile() const
```

AST · строки 2188–2191

```
2190 Возвращает QueuedRequests.Num() != 0
```

<a id="sym-1042059"></a>

## FBlueprintCompilationManagerImpl::IsGeneratedClassLayoutReady

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 2193 · function

```
bool FBlueprintCompilationManagerImpl::IsGeneratedClassLayoutReady() const
```

AST · строки 2193–2196

```
2195 Возвращает bGeneratedClassLayoutReady
```

<a id="sym-1042060"></a>

## FBlueprintCompilationManagerImpl::GetDefaultValue

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 2198 · function

```
void FBlueprintCompilationManagerImpl::GetDefaultValue(const UClass * ForClass,const FProperty * Property,FString & OutDefaultValueAsString) const
```

AST · строки 2198–2226

```
2200 Если (!ForClass || !Property)
2202   Завершает вызов без значения
2205 Если (ForClass->GetDefaultObject(false))
2207   Вызывает FBlueprintEditorUtils::PropertyValueToString(Property, (uint8*)ForClass->GetDefaultObject(false), OutDefaultValueAsString)
2209 Иначе
2211   Объявляет — UBlueprint* BP = Cast<UBlueprint>(ForClass->ClassGeneratedBy);
2212   Если (ensure(BP))
2214     Объявляет — const auto* OldCDO = OldCDOs.Find(BP);
2215     Если (OldCDO && *OldCDO)
2217       Объявляет — const UClass* OldClass = (*OldCDO)->GetClass();
2218       Объявляет — const FProperty* OldProperty = OldClass->FindPropertyByName(Property->GetFName());
2219       Если (OldProperty)
2221         Вызывает FBlueprintEditorUtils::PropertyValueToString(OldProperty, (uint8*)OldCDO->Get(), OutDefaultValueAsString)
```

<a id="sym-1042061"></a>

## FBlueprintCompilationManagerImpl::VerifyNoQueuedRequests

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 2228 · function

```
void FBlueprintCompilationManagerImpl::VerifyNoQueuedRequests(const TArray<FCompilerData> & CurrentlyCompilingBPs)
```

AST · строки 2228–2247

```
2230 Если (QueuedRequests.Num() != 0)
2232   Объявляет — FString QueuedBlueprints = TEXT("");
2233   Перебор — for (const FBPCompileRequest& Request: QueuedRequests)
2235     Обновляет QueuedBlueprints операцией += с Request.BPToCompile->GetName() + TEXT(" ")
2237   Объявляет — FString CompilingBlueprints = TEXT("");
2238   Перебор — for (const FCompilerData& CompilerData : CurrentlyCompilingBPs)
2240     Обновляет CompilingBlueprints операцией += с CompilerData.BP->GetName() + TEXT(" ")
2243   Вызывает ensureMsgf(false, TEXT("Blueprints requested compilation while compiling other blueprints: %s\nWhile Compiling: %s"), *QueuedBlueprints, *CompilingBlueprints)
```

<a id="sym-1042062"></a>

## FBlueprintCompilationManagerImpl::SaveConstructionHashes

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 2249 · function

```
void FBlueprintCompilationManagerImpl::SaveConstructionHashes(const TArray<FCompilerData> & CurrentlyCompilingBPs)
```

AST · строки 2249–2290

```
2251 Если ( !UE::Kismet::BlueprintCompilationManager::Private::ConsoleVariables::bAllowFastReinstancing )
2253   Завершает вызов без значения
2259 Перебор — for (const FCompilerData& CompilerData : CurrentlyCompilingBPs)
2261   Объявляет — UBlueprint* BP = CompilerData.BP;
2262   Если (const UClass* OriginalClass = BP->GeneratedClass)
2264     Если ( const UObject* CDO = OriginalClass->GetDefaultObject(false) )
2266       Если ( FOverridableManager::Get().IsEnabled(CDO) )
2268         Завершает вызов без значения
2274 Перебор — for (const FCompilerData& CompilerData : CurrentlyCompilingBPs)
2276   Объявляет — UBlueprint* BP = CompilerData.BP;
2277   Если (const UClass* OriginalClass = BP->GeneratedClass)
2279     Если (OriginalClass->GetDefaultObject(false))
2282       Объявляет — FBlake3Hash ConstructionHash = FBlueprintCompileReinstancer::CalculateConstructionHashIfNecessary(OriginalClass);
2283       Если (ConstructionHash != FBlake3Hash())
2285         Вызывает ClassHashes.Add(OriginalClass, ConstructionHash)
```

<a id="sym-1042063"></a>

## FBlueprintCompilationManagerImpl::EnsureArchetypesArePostLoaded

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 2292 · function

```
void FBlueprintCompilationManagerImpl::EnsureArchetypesArePostLoaded()
```

AST · строки 2292–2338

```
2294 Если (!UE::Private::bRunArchetypePostLoadEarly)
2296   Завершает вызов без значения
2300 Объявляет — int32 NumProcessed = 0;
2301 Объявляет — TConstArrayView<FBPCompileRequest> QueuedRequestsView = QueuedRequests;
2302 Цикл с условием — while(QueuedRequestsView.Num())
2304   Объявляет — TArray<UObject*> ArchetypesToPreload;
2305   Вызывает GatherArchetypesRequiringPostload(QueuedRequestsView, ArchetypesToPreload)
2306   Если (ArchetypesToPreload.Num() == 0)
2308     Завершает вызов без значения
2311   Объявляет — const int32 NumRequests = QueuedRequests.Num();
2312   Перебор — for (UObject* Archetype : ArchetypesToPreload)
2314     Если (Archetype->HasAnyFlags(RF_NeedPostLoad))
2321       Вызывает Archetype->ClearFlags(RF_NeedPostLoad)
2322       Вызывает Archetype->PostLoad()
2325   Обновляет NumProcessed операцией += с QueuedRequestsView.Num()
2326   Объявляет — const int32 NumNew = QueuedRequests.Num() - NumProcessed;
2327   Если (NumNew != 0)
2329     Записывает в QueuedRequestsView значение TConstArrayView<FBPCompileRequest>(&QueuedRequests[NumProcessed], NumNew)
2331   Иначе
2333     Записывает в QueuedRequestsView значение TConstArrayView<FBPCompileRequest>()
```

<a id="sym-1042064"></a>

## FBlueprintCompilationManagerImpl::DiscardFunctionEntryCaches

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 2340 · function

```
void FBlueprintCompilationManagerImpl::DiscardFunctionEntryCaches(const TArray<FCompilerData> & CurrentlyCompilingBPs)
```

AST · строки 2340–2358

```
2342 Перебор — for (const FCompilerData& CompilerData : CurrentlyCompilingBPs)
2344   Объявляет — UBlueprint* BP = CompilerData.BP;
2345   Объявляет — TArray<UEdGraph*> AllGraphs;
2346   Вызывает BP->GetAllGraphs(AllGraphs)
2347   Объявляет — TArray<UK2Node_FunctionEntry*> EntryNodes;
2348   Перебор — for (UEdGraph* Graph : AllGraphs)
2350     Вызывает Graph->GetNodesOfClass(EntryNodes)
2351     Перебор — for (UK2Node_FunctionEntry* EntryNode : EntryNodes)
2353       Вызывает EntryNode->ClearCachedBlueprintData(BP)
2355     Вызывает EntryNodes.Reset()
```

<a id="sym-1042065"></a>

## FBlueprintCompilationManagerImpl::GatherArchetypesRequiringPostload

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 2360 · function

```
void FBlueprintCompilationManagerImpl::GatherArchetypesRequiringPostload(TConstArrayView<FBPCompileRequest> FromRequests,TArray<UObject * > & OutArchetypesRequiringPostload)
```

AST · строки 2360–2426

```
2362 Перебор — for (const FBPCompileRequest& Request : FromRequests)
2364   Объявляет — UClass* Class = Request.BPToCompile->GeneratedClass;
2365   Если (!Class)
2367     Переходит к следующей итерации — continue;
2370   Объявляет — TArray<UObject*> ArchetypeObjects;
2371   Вызывает GetObjectsOfClass( Class, ArchetypeObjects, /*bIncludeDerivedClasses*/ false, RF_NewerVersionExists|RF_Transient, EInternalObjectFlags::Garbage)
2379   Цикл — for(int32 I = 0; I < ArchetypeObjects.Num(); ++I)
2381     Вызывает GetObjectsWithOuter( ArchetypeObjects[I], ArchetypeObjects, EGetObjectsFlags::IncludeNestedObjects, RF_NewerVersionExists|RF_Transient, EInternalObjectFlags::Garbage)
2394   Вызывает ArchetypeObjects.RemoveAllSwap( [](UObject* Obj) { const bool bNeedsPostLoad = Obj->HasAnyFlags(RF_WasLoaded) && Obj->HasAnyFlags(RF_NeedPostLoad); if(!bNeedsPostLoad) { return true; } bool bIsArchetype = Obj->HasAnyFlags(RF_ArchetypeObject|RF_InheritableComponentTemplate|RF_ClassDefaultObject) || Obj->GetTypedOuter<UClass>() || Obj->GetTypedOuter<UBlueprint>(); if(!bIsArchetype) { const UObject* OuterIter = Obj->GetOuter(); while(OuterIter) { if(OuterIter->HasAnyFlags(RF_ArchetypeObject|RF_InheritableComponentTemplate|RF_ClassDefaultObject)) { bIsArchetype = true; break; } OuterIter = OuterIter->GetOuter(); } } return !bIsArchetype; } )
2424   Вызывает OutArchetypesRequiringPostload.Append(ArchetypeObjects)
```

<a id="sym-1042066"></a>

## FBlueprintCompilationManagerImpl::GatherArchetypesRequiringPostload::__anona24ec6410802

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 2396 · function

```
FBlueprintCompilationManagerImpl::GatherArchetypesRequiringPostload::__anona24ec6410802(UObject* Obj)
```

Лямбда AST · строки 2396–2422

```
2395 Захват лямбды — []
2397 Объявляет — const bool bNeedsPostLoad = Obj->HasAnyFlags(RF_WasLoaded) && Obj->HasAnyFlags(RF_NeedPostLoad);
2398 Если (!bNeedsPostLoad)
2400   Возвращает true
2403 Объявляет — bool bIsArchetype = Obj->HasAnyFlags(RF_ArchetypeObject|RF_InheritableComponentTemplate|RF_ClassDefaultObject) || Obj->GetTypedOuter<UClass>() || Obj->GetTypedOuter<UBlueprint>();
2408 Если (!bIsArchetype)
2410   Объявляет — const UObject* OuterIter = Obj->GetOuter();
2411   Цикл с условием — while(OuterIter)
2413     Если (OuterIter->HasAnyFlags(RF_ArchetypeObject|RF_InheritableComponentTemplate|RF_ClassDefaultObject))
2415       Записывает в bIsArchetype значение true
2416       Выходит из ближайшего цикла или switch — break;
2418     Записывает в OuterIter значение OuterIter->GetOuter()
2421 Возвращает !bIsArchetype
```

<a id="sym-1042067"></a>

## FBlueprintCompilationManagerImpl::ReparentHierarchies

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 2428 · function

```
void FBlueprintCompilationManagerImpl::ReparentHierarchies(const TMap<UClass *,UClass * > & OldToNewClasses,EReparentClassOptions Options)
```

AST · строки 2428–2615

```
2430 Объявляет — const bool bReplaceReferencesToOldClasses = (Options & EReparentClassOptions::ReplaceReferencesToOldClasses) != EReparentClassOptions::None;
2431 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ReparentHierarchies)
2433 Объявляет — TSet<UObject*> OldObjects;
2436 Объявляет — TArray<UClass*> ClassesOrdered;
2438 Объявляет — TMap<UClass*, UClass*> NewToOldClasses;
2440 Объявляет — TSet<UClass*> Classes;
2441 Перебор — for (const TPair<UClass*, UClass*>& OldToNewClass : OldToNewClasses)
2444   Если (OldToNewClass.Key->GetDefaultObject(false) == nullptr)
2446     Переходит к следующей итерации — continue;
2449   Вызывает Classes.Add(OldToNewClass.Value)
2450   Вызывает NewToOldClasses.Add(OldToNewClass.Value, OldToNewClass.Key)
2452   Объявляет — TArray<UClass*> DerivedClasses;
2455   Вызывает GetDerivedClasses(OldToNewClass.Key, DerivedClasses)
2457   Перебор — for (UClass* DerivedClass : DerivedClasses)
2459     Если (DerivedClass->GetDefaultObject(false) == nullptr && DerivedClass->GetSparseClassData(EGetSparseClassDataMethod::ReturnIfNull) == nullptr)
2464       Переходит к следующей итерации — continue;
2467     Если (DerivedClass->HasAnyClassFlags(CLASS_NewerVersionExists))
2472       Вызывает OldObjects.Add(DerivedClass)
2473       Переходит к следующей итерации — continue;
2476     Если (OldToNewClasses.Find(DerivedClass) == nullptr)
2478       Вызывает Classes.Add(DerivedClass)
2483 Записывает в ClassesOrdered значение Classes.Array()
2488 Вызывает ClassesOrdered.Sort( [](UClass& A, UClass& B)->bool { return FBlueprintCompileReinstancer::ReinstancerOrderingFunction(&A, &B); } )
2491 Объявляет — TArray<FReinstancingJob> Reinstancers;
2492 Перебор — for (UClass* Class : ClassesOrdered)
2494   Объявляет — UClass* const* OldClass = NewToOldClasses.Find(Class);
2495   Если (OldClass)
2497     Вызывает Reinstancers.Push( FReinstancingJob( TPair<UClass*, UClass*>(*OldClass, Class) ) )
2499   Иначе
2501     Вызывает Reinstancers.Push( FReinstancingJob( TSharedPtr<FBlueprintCompileReinstancer>( new FBlueprintCompileReinstancer( Class, EBlueprintCompileReinstancerFlags::AutoInferSaveOnCompile | EBlueprintCompileReinstancerFlags::AvoidCDODuplication ) ), TSharedPtr<FKismetCompilerContext>() ) )
2511     Объявляет — FReinstancingJob& ReinstancingJob = Reinstancers.Last();
2512     Вызывает ReinstancingJob.Reinstancer->SaveSparseClassData(Class)
2513     Вызывает ensure(ReinstancingJob.Reinstancer->DuplicatedClass && ReinstancingJob.Reinstancer->ClassToReinstance)
2517 Перебор — for (const FReinstancingJob& ReinstancingJob : Reinstancers)
2519   Если (ReinstancingJob.Reinstancer.IsValid())
2521     Вызывает ReinstancingJob.Reinstancer->TakeOwnershipOfSparseClassData(ReinstancingJob.OldToNew.Value)
2527 Объявляет — TMap<UClass*, UClass*> OldClassToNewClassIncludingChildren = OldToNewClasses;
2528 Перебор — for (const FReinstancingJob& ReinstancingJob : Reinstancers)
2530   Объявляет — UClass* ClassToReinstance = ReinstancingJob.OldToNew.Value;
2533   Если (ReinstancingJob.Reinstancer.IsValid())
2535     Записывает в ClassToReinstance->ClassConstructor значение nullptr
2536     Записывает в ClassToReinstance->ClassVTableHelperCtorCaller значение nullptr
2537     Вызывает ClassToReinstance->CppClassStaticFunctions.Reset()
2540     Объявляет — UClass* const* NewParent = OldToNewClasses.Find(ClassToReinstance->GetSuperClass());
2541     Если (NewParent)
2543       Вызывает ClassToReinstance->SetSuperStruct(*NewParent)
2546     Вызывает ClassToReinstance->Bind()
2547     Вызывает ClassToReinstance->ClearFunctionMapsCaches()
2548     Вызывает ClassToReinstance->StaticLink(true)
2551   Вызывает OldClassToNewClassIncludingChildren.Add(ReinstancingJob.OldToNew.Key, ClassToReinstance)
2555 Объявляет — TMap<UClass*, TMap<UObject*, UObject*>> OldToNewTemplates;
2556 Вызывает ReinstanceBatch(Reinstancers, OldClassToNewClassIncludingChildren, nullptr, &OldToNewTemplates)
2559 Объявляет — TMap<UClass*, UClass*> OldClassToNewClassDerivedTypes;
2561 Если (bReplaceReferencesToOldClasses)
2563   Записывает в OldClassToNewClassDerivedTypes значение OldClassToNewClassIncludingChildren
2566 Объявляет — TSet<UObject*> ObjectsWithCachedArchetypes;
2567 Перебор — for (FReinstancingJob& ReinstancingJob : Reinstancers)
2569   Вызывает OldClassToNewClassDerivedTypes.Add(ReinstancingJob.OldToNew)
2572   Если (ReinstancingJob.ArchetypeInstancesWithCachedArchetypes.Num() > 0)
2574     Вызывает ObjectsWithCachedArchetypes.Append(MoveTemp(ReinstancingJob.ArchetypeInstancesWithCachedArchetypes))
2575     Записывает в ReinstancingJob.ArchetypeInstancesWithCachedArchetypes значение {}
2578 Объявляет — TGuardValue<std::atomic<bool>, bool> ReinstancingGuard(GIsReinstancing, true);
2579 Объявляет — FReplaceInstancesOfClassParameters BatchOptions;
2580 Записывает в BatchOptions.bArchetypesAreUpToDate значение true
2581 Записывает в BatchOptions.bReplaceReferencesToOldClasses значение bReplaceReferencesToOldClasses
2584 Перебор — for (TPair<UClass*, UClass*> OldToNew : OldClassToNewClassDerivedTypes)
2586   Вызывает ensure(OldToNew.Value->HasAnyClassFlags(CLASS_TokenStreamAssembled))
2588   Объявляет — TArray< UObject* > OldObjectsOfType;
2589   Вызывает GetObjectsOfClass(OldToNew.Key, OldObjectsOfType)
2591   Перебор — for (UObject* Obj : OldObjectsOfType)
2593     Если (Obj->HasAnyFlags(RF_NewerVersionExists))
2595       Вызывает OldObjects.Add(Obj)
2599 Записывает в BatchOptions.ObjectsThatShouldUseOldStuff значение &OldObjects
2600 Записывает в BatchOptions.InstancesThatShouldUseOldClass значение &OldObjects
2601 Записывает в BatchOptions.bReplaceReferencesToOldCDOs значение true
2602 Записывает в BatchOptions.OldToNewTemplates значение &OldToNewTemplates
2604 Вызывает FBlueprintCompileReinstancer::BatchReplaceInstancesOfClass(OldClassToNewClassDerivedTypes, BatchOptions )
2607 Если (ObjectsWithCachedArchetypes.Num() > 0)
2609   Объявляет — FEditorCacheArchetypeManager& CacheManager = FEditorCacheArchetypeManager::Get();
2610   Перебор — for (UObject* ObjectWithCachedArchetype : ObjectsWithCachedArchetypes)
2612     Вызывает CacheManager.ResetCacheArchetype(ObjectWithCachedArchetype)
```

<a id="sym-1042068"></a>

## FBlueprintCompilationManagerImpl::ReparentHierarchies::__anona24ec6410902

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 2488 · function

```
bool FBlueprintCompilationManagerImpl::ReparentHierarchies::__anona24ec6410902(UClass& A, UClass& B)
```

Лямбда AST · строки 2488–2488

```
2488 Захват лямбды — []
2488 Возвращает FBlueprintCompileReinstancer::ReinstancerOrderingFunction(&A, &B)
```

<a id="sym-1042069"></a>

## FBlueprintCompilationManagerImpl::BuildDSOMap

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 2618 · function

```
void FBlueprintCompilationManagerImpl::BuildDSOMap(UObject * OldObject,UObject * NewObject,const TMap<UClass *,UClass * > & InOldToNewClassMap,TMap<UObject *,UObject * > & OutOldToNewDSO)
```

AST · строки 2618–2650

```
2621 Объявляет — TArray<UObject*> OldSubobjects;
2622 Вызывает ForEachObjectWithOuter(OldObject, [&OldSubobjects](UObject* Object) { if (Object->HasAnyFlags(RF_DefaultSubObject|RF_ArchetypeObject)) { OldSubobjects.Add(Object); } }, EGetObjectsFlags::None, /*ExclusionFlags*/ RF_MirroredGarbage)
2630 Перебор — for(UObject* OldSubobject : OldSubobjects)
2632   Объявляет — UObject* NewSubobject = NewObject ? StaticFindObjectFast(UObject::StaticClass(), NewObject, OldSubobject->GetFName()) : nullptr;
2636   Если (NewSubobject && InOldToNewClassMap.Contains(NewSubobject->GetClass()))
2638     Переходит к следующей итерации — continue;
2644   Если (NewSubobject)
2646     Вызывает OutOldToNewDSO.Add(OldSubobject, NewSubobject)
2648   Вызывает BuildDSOMap(OldSubobject, NewSubobject, InOldToNewClassMap, OutOldToNewDSO)
```

<a id="sym-1042070"></a>

## FBlueprintCompilationManagerImpl::BuildDSOMap::__anona24ec6410a02

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 2623 · function

```
FBlueprintCompilationManagerImpl::BuildDSOMap::__anona24ec6410a02(UObject* Object)
```

Лямбда AST · строки 2623–2628

```
2622 Захват лямбды — [&OldSubobjects]
2624 Если (Object->HasAnyFlags(RF_DefaultSubObject|RF_ArchetypeObject))
2626   Вызывает OldSubobjects.Add(Object)
```

<a id="sym-1042071"></a>

## FBlueprintCompilationManagerImpl::ReinstanceBatch

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 2652 · function

```
void FBlueprintCompilationManagerImpl::ReinstanceBatch(TArray<FReinstancingJob> & Reinstancers,TMap<UClass *,UClass * > & InOutOldToNewClassMap,FUObjectSerializeContext * InLoadContext,TMap<UClass *,TMap<UObject *,UObject * >> * OldToNewTemplates)
```

AST · строки 2652–3432

```
2654 Объявляет — TGuardValue<std::atomic<bool>, bool> ReinstancingGuard(GIsReinstancing, true);
2658 Объявляет — UE::Core::Private::FPlayInEditorLoadingScope PlayInEditorIDScope(INDEX_NONE);
2660 Объявляет — const auto FilterOutOfDateClasses = [](TArray<UClass*>& ClassList) { // Old versions of classes can be abandoned, classes without CDOs have no instances and don't require reinstancing // but they may still require reparenting.. ClassList.RemoveAllSwap( [](UClass* Class) { return Class->HasAnyClassFlags(CLASS_NewerVersionExists); } ); };
2667 Объявляет — const auto HasChildren = [FilterOutOfDateClasses](UClass* InClass) -> bool { TArray<UClass*> ChildTypes; GetDerivedClasses(InClass, ChildTypes, false); FilterOutOfDateClasses(ChildTypes); return ChildTypes.Num() > 0; };
2675 Объявляет — TSet<UClass*> ClassesToReparentSet;
2676 Объявляет — TArray<UClass*> ClassesToReparent;
2677 Объявляет — TSet<UClass*> ClassesToReinstance;
2681 Перебор — for (const FReinstancingJob& ReinstancingJob : Reinstancers)
2683   Объявляет — UClass* OldClass = ReinstancingJob.OldToNew.Key;
2684   Если (!OldClass)
2686     Переходит к следующей итерации — continue;
2689   Объявляет — UClass* NewClass = ReinstancingJob.OldToNew.Value;
2691   Вызывает InOutOldToNewClassMap.Add(OldClass, NewClass)
2693   Если (!HasChildren(OldClass))
2695     Переходит к следующей итерации — continue;
2698   Объявляет — bool bParentLayoutChanged = !FStructUtils::TheSameLayout(OldClass, NewClass);
2700   Если (!bParentLayoutChanged)
2703     Объявляет — UBlueprintGeneratedClass* OldParent = Cast<UBlueprintGeneratedClass>(OldClass);
2704     Объявляет — UBlueprintGeneratedClass* NewBPGC = Cast<UBlueprintGeneratedClass>(NewClass);
2706     Если (OldParent && NewBPGC && OldParent->UberGraphFunction)
2708       Записывает в bParentLayoutChanged значение !FStructUtils::TheSameLayout(OldParent->UberGraphFunction, NewBPGC->UberGraphFunction)
2712   Если (bParentLayoutChanged)
2715     Объявляет — TArray<UClass*> ClassesToReinstanceList;
2716     Вызывает GetDerivedClasses(OldClass, ClassesToReinstanceList)
2717     Вызывает FilterOutOfDateClasses(ClassesToReinstanceList)
2719     Перебор — for(UClass* ClassToReinstance : ClassesToReinstanceList)
2721       Если (IsValid(ClassToReinstance))
2723         Если (ClassToReinstance->GetDefaultObject(false))
2725           Вызывает ClassesToReinstance.Add(ClassToReinstance)
2727         Иначе
2729           Объявляет — bool bAlreadyInSet = false;
2730           Вызывает ClassesToReparentSet.Add(ClassToReinstance, &bAlreadyInSet)
2731           Если (!bAlreadyInSet)
2733             Вызывает ClassesToReparent.Add(ClassToReinstance)
2739   Иначе
2742     Объявляет — TArray<UClass*> ClassesToReparentList;
2743     Вызывает GetDerivedClasses(OldClass, ClassesToReparentList, false)
2744     Вызывает FilterOutOfDateClasses(ClassesToReparentList)
2746     Перебор — for(UClass* ClassToReparent : ClassesToReparentList)
2748       Если (IsValid(ClassToReparent))
2750         Объявляет — bool bAlreadyInSet = false;
2751         Вызывает ClassesToReparentSet.Add(ClassToReparent, &bAlreadyInSet)
2752         Если (!bAlreadyInSet)
2754           Вызывает ClassesToReparent.Add(ClassToReparent)
2761 Вызывает Algo::TopologicalSort(ClassesToReparent, [&InOutOldToNewClassMap](UClass* Class) { TArray<UClass*> Dependencies; UClass* CurrentClass = Class; while (UClass* SuperClass = CurrentClass->GetSuperClass()) { if(UClass** NewSuperClass = InOutOldToNewClassMap.Find(SuperClass)) { Dependencies.Add(*NewSuperClass); } else { Dependencies.Add(SuperClass); } CurrentClass = SuperClass; } return Dependencies; })
2782 Перебор — for(UClass* Class : ClassesToReparent)
2784   Объявляет — UClass** NewParent = InOutOldToNewClassMap.Find(Class->GetSuperClass());
2785   Вызывает check(NewParent && *NewParent)
2786   Вызывает Class->SetSuperStruct(*NewParent)
2787   Вызывает Class->Bind()
2788   Вызывает Class->StaticLink(true)
2790   Обновляет Class->ClassFlags операцией &= с ~CLASS_ReplicationDataIsSetUp
2791   Вызывает Class->SetUpRuntimeReplicationData()
2795 Перебор — for(UClass* Class : ClassesToReinstance)
2797   Вызывает Reinstancers.Emplace( FReinstancingJob ( TSharedPtr<FBlueprintCompileReinstancer>( new FBlueprintCompileReinstancer( Class, EBlueprintCompileReinstancerFlags::AutoInferSaveOnCompile|EBlueprintCompileReinstancerFlags::AvoidCDODuplication ) ), TSharedPtr<FKismetCompilerContext>() ) )
2810   Объявляет — TSharedPtr<FBlueprintCompileReinstancer>& NewestReinstancer = Reinstancers.Last().Reinstancer;
2811   Вызывает ensure(NewestReinstancer->DuplicatedClass && NewestReinstancer->ClassToReinstance)
2813   Объявляет — UClass* SuperClass = NewestReinstancer->ClassToReinstance->GetSuperClass();
2814   Если (ensure(SuperClass))
2816     Если (SuperClass->HasAnyClassFlags(CLASS_NewerVersionExists))
2818       Вызывает NewestReinstancer->ClassToReinstance->SetSuperStruct(SuperClass->GetAuthoritativeClass())
2823   Вызывает NewestReinstancer->ClassToReinstance->Bind()
2824   Вызывает NewestReinstancer->ClassToReinstance->StaticLink(true)
2826   Обновляет NewestReinstancer->ClassToReinstance->ClassFlags операцией &= с ~CLASS_ReplicationDataIsSetUp
2827   Вызывает NewestReinstancer->ClassToReinstance->SetUpRuntimeReplicationData()
2832 Объявляет — TSet<UBlueprint*> DependentBPs;
2833 Объявляет — TMap<FFieldVariant, FFieldVariant> FieldMappings;
2834 Перебор — for (FReinstancingJob& ReinstancingJob : Reinstancers)
2836   Если (ReinstancingJob.OldToNew.Key)
2838     Вызывает InOutOldToNewClassMap.Add(ReinstancingJob.OldToNew.Key, ReinstancingJob.OldToNew.Value)
2841   Если (ReinstancingJob.Reinstancer.IsValid())
2843     Объявляет — UBlueprint* CompiledBlueprint = UBlueprint::GetBlueprintFromClass(ReinstancingJob.OldToNew.Value);
2844     Вызывает ReinstancingJob.Reinstancer->UpdateBytecodeReferences(DependentBPs, FieldMappings)
2848 Вызывает FBlueprintCompileReinstancer::FinishUpdateBytecodeReferences(DependentBPs, FieldMappings)
2854 Объявляет — TArray<FReinstancingJob*> ReinstancersPtr;
2855 Вызывает ReinstancersPtr.Reset(Reinstancers.Num())
2856 Перебор — for (FReinstancingJob& ReinstancingJob : Reinstancers)
2858   Вызывает ReinstancersPtr.Add(&ReinstancingJob)
2861 Вызывает Algo::TopologicalSort(ReinstancersPtr, [&Reinstancers](FReinstancingJob* ReinstancingJob) { TArray<FReinstancingJob*> Dependencies; auto AddDependentClass = [&Dependencies,&Reinstancers](UClass* DependentClass) { if (FReinstancingJob* ReinstancingJob = Reinstancers.FindByPredicate([DependentClass](FReinstancingJob& ReinstancingJob) { return ReinstancingJob.OldToNew.Key == DependentClass;})) { Dependencies.Add(ReinstancingJob); } }; if (UClass* OldClass = ReinstancingJob->OldToNew.Key) { AddDependentClass(OldClass->GetSuperClass()); if (const UObject* CDO = OldClass->GetDefaultObject(false)) { TArray<UObject*> ContainedOldObjects; GetObjectsWithOuter(CDO, ContainedOldObjects); for (const UObject* OldObject : ContainedOldObjects) { AddDependentClass(OldObject->GetClass()); } } } return Dependencies; })
2891 Перебор — for (const FReinstancingJob* ReinstancingJobPtr : ReinstancersPtr)
2893   Объявляет — TSharedPtr<FBlueprintCompileReinstancer> const& Reinstancer = ReinstancingJobPtr->Reinstancer;
2894   Если (!Reinstancer.IsValid())
2896     Переходит к следующей итерации — continue;
2901   Объявляет — UClass* NewClass = ReinstancingJobPtr->OldToNew.Value;
2902   Если (!NewClass || NewClass->GetSparseClassData(EGetSparseClassDataMethod::ReturnIfNull) != nullptr)
2904     Переходит к следующей итерации — continue;
2908   Вызывает Reinstancer->PropagateSparseClassDataToNewClass(NewClass)
2913 Перебор — for (const FReinstancingJob* ReinstancingJobPtr : ReinstancersPtr)
2915   Объявляет — const FReinstancingJob& ReinstancingJob = *ReinstancingJobPtr;
2916   Объявляет — UObject* OldCDO = nullptr;
2917   Объявляет — UClass* OldClass = ReinstancingJob.OldToNew.Key;
2919   Если (OldClass)
2921     Записывает в OldCDO значение OldClass->GetDefaultObject(false)
2922     Если (OldCDO && ReinstancingJob.Reinstancer.IsValid())
2926       Объявляет — const bool bUsingOverrideSerialization = FOverridableManager::Get().IsEnabled(OldCDO);
2927       Объявляет — const bool bUseDeltaSerialization = bUsingOverrideSerialization ? true : (ReinstancingJob.Reinstancer.IsValid() ? ReinstancingJob.Reinstancer->bUseDeltaSerializationToCopyProperties : false);
2928       Объявляет — UClass* NewClass = ReinstancingJob.OldToNew.Value;
2932       Если (NewClass->GetDefaultObject(false) != nullptr && bUsingOverrideSerialization)
2941         Вызывает NewClass->GetDefaultObject(false)->Rename(nullptr, GetTransientPackage(), REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional)
2942         Вызывает NewClass->SetDefaultObject(nullptr)
2944       Объявляет — UObject* NewCDO = NewClass->GetDefaultObject(true);
2945       Вызывает NewCDO->SetFlags(OldCDO->GetFlags() & RF_Reinst)
2947       Объявляет — UBlueprint* CompiledBlueprint = UBlueprint::GetBlueprintFromClass(OldClass);
2948       Если (CompiledBlueprint && CompiledBlueprint->bIsRegeneratingOnLoad)
2951         Вызывает FBlueprintSupport::RepairDeferredDependenciesInObject(OldCDO)
2954       Объявляет — TMap<UObject*, UObject*> CreatedInstanceMap;
2955       Объявляет — TArray< TTuple<UObject*, UObject*>> OrderedListOfObjectToCopy;
2956       Вызывает FBlueprintCompileReinstancer::PreCreateSubObjectsForReinstantiation(InOutOldToNewClassMap, OldCDO, NewCDO, CreatedInstanceMap, nullptr, &OrderedListOfObjectToCopy)
2959       Объявляет — TMap<UObject*, UObject*> OldToNewInstanceMap(CreatedInstanceMap);
2960       Если (TMap<UObject*, UObject*>* OldToNewTemplateMap = OldToNewTemplates ? OldToNewTemplates->Find(OldClass->GetSuperClass()) : nullptr)
2962         Вызывает OldToNewInstanceMap.Append(*OldToNewTemplateMap)
2964       Перебор — for(const auto& Pair : OrderedListOfObjectToCopy)
2966         Вызывает FBlueprintCompileReinstancer::CopyPropertiesForUnrelatedObjects(Pair.Key, Pair.Value, /*bClearExternalReferences*/true, bUseDeltaSerialization, /*bOnlyHandleDirectSubObjects*/true, &OldToNewInstanceMap, &InOutOldToNewClassMap)
2968       Вызывает FOverridableManager::Get().RestoreOverrideState(OldCDO, NewCDO)
2970       Если (ReinstancingJob.Compiler.IsValid())
2972         Вызывает ReinstancingJob.Compiler->PropagateValuesToCDO(NewCDO, OldCDO)
2980       Если (OldToNewTemplates && !OldToNewInstanceMap.IsEmpty())
2982         Объявляет — TMap<UObject*, UObject*>& OldToNewMap = OldToNewTemplates->FindOrAdd(OldClass);
2983         Перебор — for(const TPair<UObject*, UObject*> OldToNew : OldToNewInstanceMap)
2988           Если (!IsValid(OldToNew.Key) || !OldToNew.Key->IsIn(NewCDO) )
2990             Вызывает OldToNewMap.Add(OldToNew.Key, OldToNew.Value)
2997   Если (UBlueprintGeneratedClass* BPGClass = Cast<UBlueprintGeneratedClass>(ReinstancingJob.OldToNew.Value))
2999     Вызывает BPGClass->UpdateCustomPropertyListForPostConstruction()
3002     Если (ReinstancingJob.Reinstancer.IsValid())
3004       Объявляет — UBlueprint* CurrentBP = Cast<UBlueprint>(BPGClass->ClassGeneratedBy);
3005       Объявляет — UObject* NewCDO = nullptr;
3006       Объявляет — FLinkerLoad* CurrentLinker = nullptr;
3007       Если (CurrentBP)
3009         Записывает в NewCDO значение CurrentBP->GeneratedClass->GetDefaultObject(false)
3010         Записывает в CurrentLinker значение CurrentBP->GetLinker()
3012       Иначе
3012         Если (ReinstancingJob.Reinstancer->ClassToReinstance)
3014           Записывает в NewCDO значение ReinstancingJob.Reinstancer->ClassToReinstance->GetDefaultObject(false)
3015           Записывает в CurrentLinker значение ReinstancingJob.Reinstancer->ClassToReinstance->GetLinker()
3018       Если (CurrentLinker)
3020         Объявляет — int32 OldCDOIndex = INDEX_NONE;
3021         Объявляет — int32 OldClassIndex = INDEX_NONE;
3023         Цикл — for (int32 i = 0; i < CurrentLinker->ExportMap.Num(); i++)
3025           Объявляет — FObjectExport& ThisExport = CurrentLinker->ExportMap[i];
3034           Если ((ThisExport.ObjectFlags & RF_ClassDefaultObject) && (ThisExport.ObjectName == NewCDO->GetFName()))
3036             Записывает в OldCDOIndex значение i
3039           Если (ThisExport.ObjectName == BPGClass->GetFName() && ThisExport.OuterIndex.IsNull() /* The class has to be a direct subobject of the package */ )
3043             Записывает в OldClassIndex значение i
3047         Если (OldCDOIndex != INDEX_NONE)
3049           Вызывает CurrentLinker->PRIVATE_PatchNewObjectIntoExport(OldCDOIndex, NewCDO, InLoadContext)
3050           Вызывает NewCDO->CheckDefaultSubobjects()
3052         Если (OldClassIndex != INDEX_NONE)
3054           Вызывает CurrentLinker->PRIVATE_PatchNewObjectIntoExport(OldClassIndex, BPGClass, InLoadContext)
3061 Объявляет — TMap<UObject*, UObject*> OldArchetypeToNewArchetype;
3065 Объявляет — TSet<UObject*> ArchetypeReferencers;
3069 Если (IsInGameThread() && GUnrealEd && GUnrealEd->Trans)
3071   Вызывает ArchetypeReferencers.Add(GUnrealEd->Trans)
3075 Объявляет — TArray<FArchetypeInfo> OldArchetypeObjects;
3076 Объявляет — TSet<UObject*> OldArchetypeObjectsSet;
3078 Перебор — for (FReinstancingJob* ReinstancingJobPtr : ReinstancersPtr)
3080   Объявляет — FReinstancingJob& ReinstancingJob = *ReinstancingJobPtr;
3081   Объявляет — UClass* OldClass = ReinstancingJob.OldToNew.Key;
3082   Если (OldClass)
3084     Вызывает SCOPED_LOADTIMER_ASSET_TEXT(*WriteToString<256>(TEXT("Reinstancing "), *GetPathNameSafe(ReinstancingJob.OldToNew.Value)))
3086     Объявляет — UClass* NewClass = ReinstancingJob.OldToNew.Value;
3087     Если (NewClass && OldClass->GetDefaultObject(false) && NewClass->GetDefaultObject(false) && OldClass->GetDefaultObject(false) != NewClass->GetDefaultObject(false))
3092       Вызывает OldArchetypeToNewArchetype.Add(OldClass->GetDefaultObject(false), NewClass->GetDefaultObject(false))
3094       Вызывает BuildDSOMap(OldClass->GetDefaultObject(false), NewClass->GetDefaultObject(false), InOutOldToNewClassMap, OldArchetypeToNewArchetype)
3097     Объявляет — TArray<UObject*> ArchetypeObjects;
3098     Вызывает GetObjectsOfClass(OldClass, ArchetypeObjects, /*bIncludeDerivedClasses*/false, RF_NoFlags, EInternalObjectFlags::Garbage)
3104     Вызывает ArchetypeObjects.RemoveAllSwap( [&InOutOldToNewClassMap](UObject* Obj) { bool bIsArchetype = Obj->HasAnyFlags(RF_ArchetypeObject|RF_InheritableComponentTemplate) || (FOverridableManager::Get().IsEnabled(Obj) && Obj->GetOutermostObject()->HasAnyFlags(RF_ClassDefaultObject)) || Obj->GetTypedOuter<UBlueprintGeneratedClass>() || Obj->GetTypedOuter<UBlueprint>(); // remove if this is not an archetype or its already in the transient package, note // that things that are not directly outered to the transient package will be // 'reinst'd', this is specifically to handle components, which need to be up to date // on the REINST_ actor class: // Also no need to reinstantiate if our outer is also being reinstantiated as an archetype. return !bIsArchetype || Obj->GetOutermost() == GetTransientPackage() || Obj->HasAnyFlags(RF_NewerVersionExists) || InOutOldToNewClassMap.Find(Obj->GetOuter()->GetClass()); } )
3125     Перебор — for (UObject* Archetype : ArchetypeObjects)
3127       Вызывает OldArchetypeObjects.Emplace(Archetype, ReinstancingJobPtr)
3128       Вызывает OldArchetypeObjectsSet.Add(Archetype)
3132       Объявляет — UObject* Iter = Archetype->GetOuter();
3133       Цикл с условием — while(Iter)
3135         Объявляет — UBlueprintGeneratedClass* IterAsBPGC = Cast<UBlueprintGeneratedClass>(Iter);
3136         Объявляет — UBlueprint* IterAsBP = Cast<UBlueprint>(Iter);
3137         Если (Iter->HasAnyFlags(RF_ClassDefaultObject) || (IterAsBPGC && !IterAsBPGC->HasAnyClassFlags(CLASS_NewerVersionExists)) || IterAsBP)
3141           Вызывает ArchetypeReferencers.Add(Iter)
3146           Если (IterAsBPGC)
3148             Вызывает ArchetypeReferencers.Add(IterAsBPGC->ClassGeneratedBy)
3149             Записывает в IterAsBP значение Cast<UBlueprint>(IterAsBPGC->ClassGeneratedBy)
3151           Если (IterAsBP)
3153             Если (IterAsBP->SkeletonGeneratedClass)
3155               Вызывает ArchetypeReferencers.Add(IterAsBP->SkeletonGeneratedClass)
3160           Если (FOverridableManager::Get().IsEnabled(Archetype))
3162             Вызывает ForEachObjectWithOuter(Iter, [Archetype, &ArchetypeReferencers](UObject* SubObject) { if (SubObject != Archetype && !SubObject->IsIn(Archetype)) { ArchetypeReferencers.Add(SubObject); } })
3170           Иначе
3172             Объявляет — TArray<UObject*> ContainedObjects;
3173             Вызывает GetObjectsWithOuter(Iter, ContainedObjects)
3174             Вызывает ArchetypeReferencers.Append(ContainedObjects)
3177         Записывает в Iter значение Iter->GetOuter()
3187 Вызывает Algo::TopologicalSort(OldArchetypeObjects, [&OldArchetypeObjectsSet](const FArchetypeInfo& OldArchetypeInfo) { TArray<UObject*> Dependencies; if (OldArchetypeObjectsSet.Find(OldArchetypeInfo.ArchetypeTemplate)) { Dependencies.Add(OldArchetypeInfo.ArchetypeTemplate); } auto GetArchetypeSubObjestDependencies = [&OldArchetypeObjectsSet, &Dependencies](UObject* OldArchetype, auto& Recurse) -> void { TArray<UObject*> OldArchetypeContainedObjects; GetObjectsWithOuter(OldArchetype, OldArchetypeContainedObjects, EGetObjectsFlags::None); for (UObject* OldArchetypeSubObject : OldArchetypeContainedObjects) { if (OldArchetypeObjectsSet.Find(OldArchetypeSubObject)) { Dependencies.Add(OldArchetypeSubObject); } Recurse(OldArchetypeSubObject, Recurse); } }; GetArchetypeSubObjestDependencies(OldArchetypeInfo.Archetype, GetArchetypeSubObjestDependencies); return Dependencies; })
3213 Объявляет — FEditorCacheArchetypeManager& CacheManager = FEditorCacheArchetypeManager::Get();
3217 Вызывает SCOPED_LOADTIMER_ASSET_TEXT(TEXT("FinishReinstancing Archetypes"))
3219 Объявляет — TMap<UObject*, FObjectInstancingGraph> GraphCache;
3221 Перебор — for (const FArchetypeInfo& OldArchetypeInfo : OldArchetypeObjects)
3223   Вызывает checkf(OldArchetypeInfo.ReinstancingJob, TEXT("Expecting the job ptr to be set."))
3224   Объявляет — FReinstancingJob& ReinstancingJob = *OldArchetypeInfo.ReinstancingJob;
3225   Объявляет — UClass* OldClass = ReinstancingJob.OldToNew.Key;
3226   Если (OldClass)
3228     Объявляет — UClass* NewClass = ReinstancingJob.OldToNew.Value;
3229     Объявляет — UObject* OldInstance = OldArchetypeInfo.Archetype;
3231     Объявляет — TMap<UObject*, UObject*> OldToNewInstanceMapTemp;
3232     Объявляет — TMap<UObject*, UObject*>* OldToNewTemplatesForClass = OldToNewTemplates ? &OldToNewTemplates->FindOrAdd(OldClass) : &OldToNewInstanceMapTemp;
3235     Объявляет — FName OriginalName = OldInstance->GetFName();
3236     Объявляет — UObject* OriginalOuter = OldInstance->GetOuter();
3237     Объявляет — EObjectFlags OriginalFlags = OldInstance->GetFlags();
3243     Объявляет — TArray<UObject*> ArchetypeInstances;
3244     Вызывает OldInstance->GetArchetypeInstances(ArchetypeInstances)
3245     Вызывает FBlueprintCompileReinstancer::CacheArchetypes( ArchetypeInstances, CacheManager, ReinstancingJob.ArchetypeInstancesWithCachedArchetypes)
3250     Объявляет — UObject* Template = nullptr;
3251     Если (UObject** NewArchetypeTemplate = OldArchetypeInfo.ArchetypeTemplate ? OldArchetypeToNewArchetype.Find(OldArchetypeInfo.ArchetypeTemplate) : nullptr)
3253       Записывает в Template значение *NewArchetypeTemplate
3256     Объявляет — TArray<UClass*> ClassesOfArchetypeOuterChain;
3257     Объявляет — FObjectInstancingGraph PrePopulatedInstancingGraph;
3258     Объявляет — const bool bUsePrePopulatedInstancingGraph = FBlueprintCompileReinstancer::PrePopulateInstancingGraphForArchetype(GraphCache, PrePopulatedInstancingGraph, OldInstance, Template, &OldArchetypeToNewArchetype);
3259     Если (bUsePrePopulatedInstancingGraph)
3262       Объявляет — FArchiveReplaceObjectRef<UObject> ReplaceInOldInstanceAr(OldInstance, *OldToNewTemplatesForClass);
3265       Объявляет — FArchiveReplaceObjectRef<UObject> ReplaceInCDOAr(Template, *OldToNewTemplatesForClass);
3268       Объявляет — UObject* ArchetypeOuter = OldInstance->GetOuter();
3269       Цикл с условием — while (ArchetypeOuter)
3271         Если (InOutOldToNewClassMap.Find(ArchetypeOuter->GetClass()))
3273           Вызывает ClassesOfArchetypeOuterChain.Add(ArchetypeOuter->GetClass())
3275         Записывает в ArchetypeOuter значение ArchetypeOuter->GetOuter()
3279     Объявляет — UObject* Destination = GetTransientOuterForRename(OldInstance->GetClass());
3280     Вызывает OldInstance->Rename( nullptr, // destination - this is the important part of this call. Moving the object // out of the way so we can reuse its name: Destination, // Rename options: REN_DoNotDirty | REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
3289     Объявляет — FMakeClassSpawnableOnScope TemporarilySpawnable(NewClass);
3291     Объявляет — UObject* NewArchetype = NewObject<UObject>(OriginalOuter, NewClass, OriginalName, OriginalFlags & RF_Reinst, Template, false, bUsePrePopulatedInstancingGraph ? &PrePopulatedInstancingGraph : nullptr);
3293     Вызывает OldArchetypeToNewArchetype.Add(OldInstance, NewArchetype)
3294     Вызывает OldToNewTemplatesForClass->Add(OldInstance, NewArchetype)
3297     Вызывает BuildDSOMap(OldInstance, NewArchetype, InOutOldToNewClassMap, OldArchetypeToNewArchetype)
3299     Вызывает ArchetypeReferencers.Add(NewArchetype)
3301     Вызывает FLinkerLoad::PRIVATE_PatchNewObjectIntoExport(OldInstance, NewArchetype)
3304     Если (NewArchetype)
3309       Объявляет — const bool bUseDeltaSerialization = ReinstancingJob.Reinstancer.IsValid() ? ReinstancingJob.Reinstancer->bUseDeltaSerializationToCopyProperties : false;
3311       Если (TMap<UObject*, UObject*>* OldToNewTemplateMapForSuperClass = OldToNewTemplates ? OldToNewTemplates->Find(OldClass->GetSuperClass()) : nullptr)
3313         Вызывает OldToNewTemplatesForClass->Append(*OldToNewTemplateMapForSuperClass)
3316       Объявляет — TMap<UObject*, UObject*> CreatedInstanceMap;
3317       Объявляет — TArray< TTuple<UObject*, UObject*>> OrderedListOfObjectToCopy;
3318       Вызывает FBlueprintCompileReinstancer::PreCreateSubObjectsForReinstantiation(InOutOldToNewClassMap, OldInstance, NewArchetype, CreatedInstanceMap, OldToNewTemplatesForClass, &OrderedListOfObjectToCopy)
3321       Вызывает OldToNewTemplatesForClass->Append(CreatedInstanceMap)
3322       Перебор — for (const TTuple<UObject*, UObject*>& Pair : OrderedListOfObjectToCopy)
3324         Вызывает FBlueprintCompileReinstancer::CopyPropertiesForUnrelatedObjects(Pair.Key, Pair.Value, /*bClearExternalReferences*/false, bUseDeltaSerialization, /*bOnlyHandleDirectSubObjects*/true, OldToNewTemplatesForClass, &InOutOldToNewClassMap)
3326       Вызывает FOverridableManager::Get().RestoreOverrideState(OldInstance, NewArchetype)
3329       Если (OldToNewTemplates)
3331         Перебор — for (UClass* OuterArchetypeClasses : ClassesOfArchetypeOuterChain)
3333           Вызывает OldToNewTemplates->FindOrAdd(OuterArchetypeClasses).Append(*OldToNewTemplatesForClass)
3340       Перебор — for (const TPair<UObject*, UObject*>& Pair : *OldToNewTemplatesForClass)
3342         Если (UObject** NewArchetypeMapping = OldArchetypeToNewArchetype.Find(Pair.Key))
3344           Записывает в *NewArchetypeMapping значение Pair.Value
3346         Иначе
3348           Вызывает OldArchetypeToNewArchetype.Add(Pair.Key, Pair.Value)
3352       Вызывает OldInstance->RemoveFromRoot()
3353       Вызывает OldInstance->MarkAsGarbage()
3360 Вызывает UE::FPropertyBagRepository::Get().ReassociateObjects(OldArchetypeToNewArchetype)
3365 Перебор — for (const FReinstancingJob* ReinstancingJobPtr : ReinstancersPtr)
3367   Объявляет — const FReinstancingJob& ReinstancingJob = *ReinstancingJobPtr;
3368   Вызывает ArchetypeReferencers.Add(ReinstancingJob.OldToNew.Value)
3369   Вызывает ArchetypeReferencers.Add(ReinstancingJob.OldToNew.Value->ClassGeneratedBy)
3371   Если (!ReinstancingJob.Reinstancer.IsValid())
3373     Переходит к следующей итерации — continue;
3376   Если (UBlueprint* BP = Cast<UBlueprint>(ReinstancingJob.OldToNew.Value->ClassGeneratedBy))
3380     Если ( ensure(BP->SkeletonGeneratedClass) )
3382       Вызывает ArchetypeReferencers.Add(BP->SkeletonGeneratedClass)
3387     Перебор — for(const TWeakObjectPtr<UBlueprint>& Dependent : BP->CachedDependents)
3389       Если (UBlueprint* DependentBP = Dependent.Get())
3391         Вызывает ArchetypeReferencers.Add(DependentBP)
3398 Перебор — for (const TPair<UObject*, UObject*>& Pair : OldArchetypeToNewArchetype)
3400   Если (!ArchetypeReferencers.Contains(Pair.Value))
3402     Вызывает ArchetypeReferencers.Add(Pair.Value)
3408 Объявляет — const bool bIsInActualLoadingThread = IsInActualLoadingThread();
3409 Цикл — for (TObjectIterator<UObjectRedirector> Itr; Itr; ++Itr)
3411   Если (Itr->DestinationObject && Itr->DestinationObject->HasAnyFlags(RF_ClassDefaultObject|RF_ArchetypeObject))
3416     Если (bIsInActualLoadingThread && !Itr->HasAnyInternalFlags(EInternalObjectFlags::AsyncLoadingPhase1))
3418       Переходит к следующей итерации — continue;
3420     Вызывает ArchetypeReferencers.Add(*Itr)
3424 Перебор — for(UObject* ArchetypeReferencer : ArchetypeReferencers)
3427   Если (IsValid(ArchetypeReferencer))
3429     Объявляет — FArchiveReplaceObjectRef<UObject> ReplaceInCDOAr(ArchetypeReferencer, OldArchetypeToNewArchetype);
```

<a id="sym-1042072"></a>

## FBlueprintCompilationManagerImpl::ReinstanceBatch::__anona24ec6410b02

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 2661 · function

```
FBlueprintCompilationManagerImpl::ReinstanceBatch::__anona24ec6410b02(TArray<UClass*>& ClassList)
```

Лямбда AST · строки 2661–2665

```
2660 Захват лямбды — []
2664 Вызывает ClassList.RemoveAllSwap( [](UClass* Class) { return Class->HasAnyClassFlags(CLASS_NewerVersionExists); } )
```

<a id="sym-1042073"></a>

## FBlueprintCompilationManagerImpl::ReinstanceBatch::__anona24ec6410b02::__anona24ec6410c02

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 2664 · function

```
FBlueprintCompilationManagerImpl::ReinstanceBatch::__anona24ec6410b02::__anona24ec6410c02(UClass* Class)
```

Лямбда AST · строки 2664–2664

```
2664 Захват лямбды — []
2664 Возвращает Class->HasAnyClassFlags(CLASS_NewerVersionExists)
```

<a id="sym-1042074"></a>

## FBlueprintCompilationManagerImpl::ReinstanceBatch::__anona24ec6410d02

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 2668 · function

```
bool FBlueprintCompilationManagerImpl::ReinstanceBatch::__anona24ec6410d02(UClass* InClass)
```

Лямбда AST · строки 2668–2673

```
2667 Захват лямбды — [FilterOutOfDateClasses]
2669 Объявляет — TArray<UClass*> ChildTypes;
2670 Вызывает GetDerivedClasses(InClass, ChildTypes, false)
2671 Вызывает FilterOutOfDateClasses(ChildTypes)
2672 Возвращает ChildTypes.Num() > 0
```

<a id="sym-1042075"></a>

## FBlueprintCompilationManagerImpl::ReinstanceBatch::__anona24ec6410e02

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 2762 · function

```
FBlueprintCompilationManagerImpl::ReinstanceBatch::__anona24ec6410e02(UClass* Class)
```

Лямбда AST · строки 2762–2780

```
2761 Захват лямбды — [&InOutOldToNewClassMap]
2763 Объявляет — TArray<UClass*> Dependencies;
2765 Объявляет — UClass* CurrentClass = Class;
2766 Цикл с условием — while (UClass* SuperClass = CurrentClass->GetSuperClass())
2768   Если (UClass** NewSuperClass = InOutOldToNewClassMap.Find(SuperClass))
2770     Вызывает Dependencies.Add(*NewSuperClass)
2772   Иначе
2774     Вызывает Dependencies.Add(SuperClass)
2776   Записывает в CurrentClass значение SuperClass
2779 Возвращает Dependencies
```

<a id="sym-1042076"></a>

## FBlueprintCompilationManagerImpl::ReinstanceBatch::__anona24ec6410f02

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 2862 · function

```
FBlueprintCompilationManagerImpl::ReinstanceBatch::__anona24ec6410f02(FReinstancingJob* ReinstancingJob)
```

Лямбда AST · строки 2862–2888

```
2861 Захват лямбды — [&Reinstancers]
2863 Объявляет — TArray<FReinstancingJob*> Dependencies;
2864 Объявляет — auto AddDependentClass = [&Dependencies,&Reinstancers](UClass* DependentClass) { if (FReinstancingJob* ReinstancingJob = Reinstancers.FindByPredicate([DependentClass](FReinstancingJob& ReinstancingJob) { return ReinstancingJob.OldToNew.Key == DependentClass;})) { Dependencies.Add(ReinstancingJob); } };
2872 Если (UClass* OldClass = ReinstancingJob->OldToNew.Key)
2874   Вызывает AddDependentClass(OldClass->GetSuperClass())
2876   Если (const UObject* CDO = OldClass->GetDefaultObject(false))
2878     Объявляет — TArray<UObject*> ContainedOldObjects;
2879     Вызывает GetObjectsWithOuter(CDO, ContainedOldObjects)
2880     Перебор — for (const UObject* OldObject : ContainedOldObjects)
2882       Вызывает AddDependentClass(OldObject->GetClass())
2887 Возвращает Dependencies
```

<a id="sym-1042077"></a>

## FBlueprintCompilationManagerImpl::ReinstanceBatch::__anona24ec6410f02::__anona24ec6411002

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 2865 · function

```
FBlueprintCompilationManagerImpl::ReinstanceBatch::__anona24ec6410f02::__anona24ec6411002(UClass* DependentClass)
```

Лямбда AST · строки 2865–2870

```
2864 Захват лямбды — [&Dependencies,&Reinstancers]
2866 Если (FReinstancingJob* ReinstancingJob = Reinstancers.FindByPredicate([DependentClass](FReinstancingJob& ReinstancingJob) { return ReinstancingJob.OldToNew.Key == DependentClass;}))
2868   Вызывает Dependencies.Add(ReinstancingJob)
```

<a id="sym-1042078"></a>

## FBlueprintCompilationManagerImpl::ReinstanceBatch::__anona24ec6410f02::__anona24ec6411002::__anona24ec6411102

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 2866 · function

```
FBlueprintCompilationManagerImpl::ReinstanceBatch::__anona24ec6410f02::__anona24ec6411002::__anona24ec6411102(FReinstancingJob& ReinstancingJob)
```

Лямбда AST · строки 2866–2866

```
2866 Захват лямбды — [DependentClass]
2866 Возвращает ReinstancingJob.OldToNew.Key == DependentClass
```

<a id="sym-1042079"></a>

## FBlueprintCompilationManagerImpl::ReinstanceBatch::__anona24ec6411202

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 3106 · function

```
FBlueprintCompilationManagerImpl::ReinstanceBatch::__anona24ec6411202(UObject* Obj)
```

Лямбда AST · строки 3106–3121

```
3105 Захват лямбды — [&InOutOldToNewClassMap]
3107 Объявляет — bool bIsArchetype = Obj->HasAnyFlags(RF_ArchetypeObject|RF_InheritableComponentTemplate) || (FOverridableManager::Get().IsEnabled(Obj) && Obj->GetOutermostObject()->HasAnyFlags(RF_ClassDefaultObject)) || Obj->GetTypedOuter<UBlueprintGeneratedClass>() || Obj->GetTypedOuter<UBlueprint>();
3117 Возвращает !bIsArchetype || Obj->GetOutermost() == GetTransientPackage() || Obj->HasAnyFlags(RF_NewerVersionExists) || InOutOldToNewClassMap.Find(Obj->GetOuter()->GetClass())
```

<a id="sym-1042080"></a>

## FBlueprintCompilationManagerImpl::ReinstanceBatch::__anona24ec6411302

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 3163 · function

```
FBlueprintCompilationManagerImpl::ReinstanceBatch::__anona24ec6411302(UObject* SubObject)
```

Лямбда AST · строки 3163–3168

```
3162 Захват лямбды — [Archetype, &ArchetypeReferencers]
3164 Если (SubObject != Archetype && !SubObject->IsIn(Archetype))
3166   Вызывает ArchetypeReferencers.Add(SubObject)
```

<a id="sym-1042081"></a>

## FBlueprintCompilationManagerImpl::ReinstanceBatch::__anona24ec6411402

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 3188 · function

```
FBlueprintCompilationManagerImpl::ReinstanceBatch::__anona24ec6411402(const FArchetypeInfo& OldArchetypeInfo)
```

Лямбда AST · строки 3188–3211

```
3187 Захват лямбды — [&OldArchetypeObjectsSet]
3189 Объявляет — TArray<UObject*> Dependencies;
3190 Если (OldArchetypeObjectsSet.Find(OldArchetypeInfo.ArchetypeTemplate))
3192   Вызывает Dependencies.Add(OldArchetypeInfo.ArchetypeTemplate)
3195 Объявляет — auto GetArchetypeSubObjestDependencies = [&OldArchetypeObjectsSet, &Dependencies](UObject* OldArchetype, auto& Recurse) -> void { TArray<UObject*> OldArchetypeContainedObjects; GetObjectsWithOuter(OldArchetype, OldArchetypeContainedObjects, EGetObjectsFlags::None); for (UObject* OldArchetypeSubObject : OldArchetypeContainedObjects) { if (OldArchetypeObjectsSet.Find(OldArchetypeSubObject)) { Dependencies.Add(OldArchetypeSubObject); } Recurse(OldArchetypeSubObject, Recurse); } };
3208 Вызывает GetArchetypeSubObjestDependencies(OldArchetypeInfo.Archetype, GetArchetypeSubObjestDependencies)
3210 Возвращает Dependencies
```

<a id="sym-1042082"></a>

## FBlueprintCompilationManagerImpl::ReinstanceBatch::__anona24ec6411402::__anona24ec6411502

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 3196 · function

```
void FBlueprintCompilationManagerImpl::ReinstanceBatch::__anona24ec6411402::__anona24ec6411502(UObject* OldArchetype, auto& Recurse)
```

Лямбда AST · строки 3196–3207

```
3195 Захват лямбды — [&OldArchetypeObjectsSet, &Dependencies]
3197 Объявляет — TArray<UObject*> OldArchetypeContainedObjects;
3198 Вызывает GetObjectsWithOuter(OldArchetype, OldArchetypeContainedObjects, EGetObjectsFlags::None)
3199 Перебор — for (UObject* OldArchetypeSubObject : OldArchetypeContainedObjects)
3201   Если (OldArchetypeObjectsSet.Find(OldArchetypeSubObject))
3203     Вызывает Dependencies.Add(OldArchetypeSubObject)
3205   Вызывает Recurse(OldArchetypeSubObject, Recurse)
```

<a id="sym-1042083"></a>

## FBlueprintCompilationManagerImpl::FastGenerateSkeletonClass

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 3441 · function

```
UClass * FBlueprintCompilationManagerImpl::FastGenerateSkeletonClass(UBlueprint * BP,FKismetCompilerContext & CompilerContext,bool bIsSkeletonOnly,TArray<FSkeletonFixupData> & OutSkeletonFixupData)
```

AST с фрагментами · строки 3441–4001

```
3443 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
3445 Объявляет — FCompilerResultsLog MessageLog;
3447 Объявляет — UClass* ParentClass = BP->ParentClass;
3448 Если (ParentClass == nullptr)
3450   Возвращает nullptr
3453 Если (ParentClass->ClassGeneratedBy)
3455   Если (UBlueprint* ParentBP = Cast<UBlueprint>(ParentClass->ClassGeneratedBy))
3457     Если (ParentBP->SkeletonGeneratedClass)
3459       Записывает в ParentClass значение ParentBP->SkeletonGeneratedClass
3464 Вызывает FBlueprintEditorUtils::PurgeNullGraphs(BP)
3465 Вызывает FBlueprintEditorUtils::RemoveInvalidStructureMemberVariableFromBlueprint(BP)
3467 Объявляет — UBlueprintGeneratedClass* Ret = nullptr;
3468 Объявляет — UBlueprintGeneratedClass* OriginalNewClass = CompilerContext.NewClass;
3469 Объявляет — FString SkelClassName = FString::Printf(TEXT("SKEL_%s_C"), *BP->GetName());
3472 Объявляет — TGuardValue<EKismetCompileType::Type> GuardCompileType(CompilerContext.CompileOptions.CompileType, EKismetCompileType::SkeletonOnly);
3474 Если (BP->SkeletonGeneratedClass == nullptr)
3477   Записывает в BP->SkeletonGeneratedClass значение FindObject<UBlueprintGeneratedClass>(BP->GetOutermost(), *SkelClassName)
3480 Если (BP->SkeletonGeneratedClass == nullptr)
3482   Вызывает CompilerContext.SpawnNewClass(SkelClassName)
3483   Записывает в Ret значение CompilerContext.NewClass
3484   Вызывает Ret->SetFlags(RF_Transient)
3485   Записывает в CompilerContext.NewClass значение OriginalNewClass
3488   Записывает в Ret->bIsInternalClass значение true
3490 Иначе
3492   Записывает в Ret значение CastChecked<UBlueprintGeneratedClass>(*(BP->SkeletonGeneratedClass))
3495   Если (Ret->GetSuperClass() != ParentClass)
3497     Вызывает CompilerContext.ValidateVariableNames()
3499   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS CompilerContext.CleanAndSanitizeClass(Ret, MutableView(Ret->ClassDefaultObject));
3501   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
3504 Записывает в Ret->ClassGeneratedBy значение BP
3507 Объявляет — const auto MakeFunction = [Ret, ParentClass, Schema, BP, &MessageLog, &OutSkeletonFixupData] ( FName FunctionNameFName, UField::FLinkedListBuilder& UFieldListBuilder, EFunctionFlags InFunctionFlags, const TArray<UK2Node_FunctionResult*>& ReturnNodes, const TArray<UEdGraphPin*>& InputPins, bool bIsStaticFunction, bool bForceArrayStructRefsConst, UFunction* SignatureOverride) -> UFunction* { if(!ensure(FunctionNameFName != FName()) || FindObjectFast<UField>(Ret, FunctionNameFName)) { return nullptr; } UFunction* NewFunction = NewObject<UFunction>(Ret, FunctionNameFName, RF_Public|RF_Transient); Ret->AddFunctionToFunctionMap(NewFunction, NewFunction->GetFName()); UFieldListBuilder.AppendNoTerminate(*NewFunction); if(bIsStaticFunction) { NewFunction->FunctionFlags |= FUNC_Static; } UFunction* ParentFn = ParentClass->FindFunctionByName(NewFunction->GetFName()); // Set the parent function prior to searching for a corresponding interface class function. This matches what // is done in the full path (@see FKismetCompilerContext::PrecompileFunction). It is ok for this to be NULL. NewFunction->SetSuperStruct(ParentFn); if(ParentFn == nullptr) { // check for function in implemented interfaces: for(const FBPInterfaceDescription& BPID : BP->ImplementedInterfaces) { // we only want the *skeleton* version of the function: UClass* InterfaceClass = BPID.Interface; // We need to null check because FBlueprintEditorUtils::ConformImplementedInterfaces won't run until 
				// after the skeleton classes have been generated:
				if(InterfaceClass)
				{
					if(UBlueprint* Owner = Cast<UBlueprint>(InterfaceClass->ClassGeneratedBy))
					{
						if( ensure(Owner->SkeletonGeneratedClass) )
						{
							InterfaceClass = Owner->SkeletonGeneratedClass;
						}
					}

					if(UFunction* ParentInterfaceFn = InterfaceClass->FindFunctionByName(NewFunction->GetFName()))
					{
						ParentFn = ParentInterfaceFn;
						break;
					}
				}
			}
		}
		
		FField::FLinkedListBuilder PropertyListBuilder(&NewFunction->ChildProperties);

		// params:
		if(ParentFn || SignatureOverride)
		{
			UFunction* SignatureFn = ParentFn ? ParentFn : SignatureOverride;
			NewFunction->FunctionFlags |= (SignatureFn->FunctionFlags & (FUNC_FuncInherit | FUNC_Public | FUNC_Protected | FUNC_Private | FUNC_BlueprintPure));
			for (TFieldIterator<FProperty> PropIt(SignatureFn); PropIt && (PropIt->PropertyFlags & CPF_Parm); ++PropIt)
			{
				FProperty* ClonedParam = CastField<FProperty>(FField::Duplicate(*PropIt, NewFunction, PropIt->GetFName()));
				check(ClonedParam);
				ClonedParam->PropertyFlags |= CPF_BlueprintVisible|CPF_BlueprintReadOnly;
				ClonedParam->Next = nullptr;
				PropertyListBuilder.AppendNoTerminate(*ClonedParam);
			}
			FMetaData::CopyMetadata(SignatureFn, NewFunction);
		}
		else
		{
			NewFunction->FunctionFlags |= InFunctionFlags;
			for(UEdGraphPin* Pin : InputPins)
			{
				if(Pin->Direction == EEdGraphPinDirection::EGPD_Output && !Schema->IsExecPin(*Pin) && Pin->ParentPin == nullptr && Pin->GetFName() != UK2Node_Event::DelegateOutputName)
				{
					// Reimplementation of FKismetCompilerContext::CreatePropertiesFromList without dependence on 'terms'
					FProperty* Param = FKismetCompilerUtilities::CreatePropertyOnScope(NewFunction, Pin->PinName, Pin->PinType, Ret, CPF_BlueprintVisible|CPF_BlueprintReadOnly, Schema, MessageLog);
					if(Param)
					{
						Param->PropertyFlags |= CPF_Parm;
						if(Pin->PinType.bIsReference)
						{
							Param->PropertyFlags |= CPF_ReferenceParm | CPF_OutParm;
						}

						if(Pin->PinType.bIsConst || (bForceArrayStructRefsConst && (Pin->PinType.IsArray() || Pin->PinType.PinCategory == UEdGraphSchema_K2::PC_Struct) && Pin->PinType.bIsReference))
						{
							Param->PropertyFlags |= CPF_ConstParm;
						}

						if (FObjectProperty* ObjProp = CastField<FObjectProperty>(Param))
						{
							UClass* EffectiveClass = nullptr;
							if (ObjProp->PropertyClass != nullptr)
							{
								EffectiveClass = ObjProp->PropertyClass;
							}
							else if (FClassProperty* ClassProp = CastField<FClassProperty>(ObjProp))
							{
								EffectiveClass = ClassProp->MetaClass;
							}

							if ((EffectiveClass != nullptr) && (EffectiveClass->HasAnyClassFlags(CLASS_Const)))
							{
								Param->PropertyFlags |= CPF_ConstParm;
							}
						}
						else if (FArrayProperty* ArrayProp = CastField<FArrayProperty>(Param))
						{
							Param->PropertyFlags |= CPF_ReferenceParm;

							// ALWAYS pass array parameters as out params, so they're set up as passed by ref Param->PropertyFlags |= CPF_OutParm; } // Delegate properties have a direct reference to a UFunction that we may currently be generating, so we're going
						// to track them and fix them after all UFunctions have been generated. As you can tell we're tightly coupled // to the implementation of CreatePropertyOnScope else if( FDelegateProperty* DelegateProp = CastField<FDelegateProperty>(Param)) { OutSkeletonFixupData.Add( { Pin->PinType.PinSubCategoryMemberReference, DelegateProp } ); } else if( FMulticastDelegateProperty* MCDelegateProp = CastField<FMulticastDelegateProperty>(Param)) { OutSkeletonFixupData.Add( { Pin->PinType.PinSubCategoryMemberReference, MCDelegateProp } ); } PropertyListBuilder.AppendNoTerminate(*Param); } } } if(ReturnNodes.Num() > 0) { // Gather all input pins on these nodes, these are // the outputs of the function: TSet<FName> UsedPinNames; for(UK2Node_FunctionResult* Node : ReturnNodes) { for(UEdGraphPin* Pin : Node->Pins) { if(!Schema->IsExecPin(*Pin) && Pin->ParentPin == nullptr) { if(!UsedPinNames.Contains(Pin->PinName)) { UsedPinNames.Add(Pin->PinName); FProperty* Param = FKismetCompilerUtilities::CreatePropertyOnScope(NewFunction, Pin->PinName, Pin->PinType, Ret, CPF_None, Schema, MessageLog); if(Param) { // we only tag things as CPF_ReturnParm if the value is named ReturnValue.... this is *terrible* behavior: if(Param->GetFName() == UEdGraphSchema_K2::PN_ReturnValue) { Param->PropertyFlags |= CPF_ReturnParm; } Param->PropertyFlags |= CPF_Parm|CPF_OutParm; PropertyListBuilder.AppendNoTerminate(*Param); } } } } } } } // We're linking the skeleton function because TProperty::LinkInternal // will assign add TTypeFundamentals::GetComputedFlagsPropertyFlags() // to PropertyFlags. PropertyFlags must (mostly) match in order for // functions to be compatible: NewFunction->StaticLink(true); return NewFunction; };
3697 Объявляет — const auto AddFunctionForGraphs = [Schema, &MessageLog, ParentClass, Ret, BP, MakeFunction, &CompilerContext](const TCHAR* FunctionNamePostfix, const TArray<UEdGraph*>& Graphs, UField::FLinkedListBuilder& UFieldListBuilder, bool bIsStaticFunction, bool bAreDelegateGraphs) { for( const UEdGraph* Graph : Graphs ) { TArray<UK2Node_FunctionEntry*> EntryNodes; Graph->GetNodesOfClass(EntryNodes); if(EntryNodes.Num() > 0) { TArray<UK2Node_FunctionResult*> ReturnNodes; Graph->GetNodesOfClass(ReturnNodes); UK2Node_FunctionEntry* EntryNode = EntryNodes[0]; FName NewFunctionName = (EntryNode->CustomGeneratedFunctionName != NAME_None) ? EntryNode->CustomGeneratedFunctionName : Graph->GetFName(); UFunction* NewFunction = MakeFunction( FName(*(NewFunctionName.ToString() + FunctionNamePostfix)), UFieldListBuilder, (EFunctionFlags)(EntryNode->GetFunctionFlags() & ~FUNC_Native), ReturnNodes, EntryNode->Pins, bIsStaticFunction, false, nullptr ); if(NewFunction) { FField::FLinkedListBuilder PropertyListBuilder(&NewFunction->ChildProperties); PropertyListBuilder.MoveToEnd(); if(bAreDelegateGraphs) { NewFunction->FunctionFlags |= FUNC_Delegate; } // locals: for( const FBPVariableDescription& BPVD : EntryNode->LocalVariables ) { FKismetCompilerContext::CreateUserDefinedLocalVariableForFunction(BPVD, NewFunction, Ret, PropertyListBuilder, Schema, MessageLog); } // __WorldContext: if(bIsStaticFunction) { if( FindFProperty<FObjectProperty>(NewFunction, TEXT("__WorldContext")) == nullptr ) { FEdGraphPinType WorldContextPinType(UEdGraphSchema_K2::PC_Object, NAME_None, UObject::StaticClass(), EPinContainerType::None, false, FEdGraphTerminalType()); FProperty* Param = FKismetCompilerUtilities::CreatePropertyOnScope(NewFunction, TEXT("__WorldContext"), WorldContextPinType, Ret, CPF_None, Schema, MessageLog); if(Param) { Param->PropertyFlags |= CPF_Parm; PropertyListBuilder.AppendNoTerminate(*Param); } } // set the metdata: NewFunction->SetMetaData(FBlueprintMetadata::MD_WorldContext, TEXT("__WorldContext")); } CompilerContext.SetCalculatedMetaDataAndFlags(NewFunction, EntryNode, Schema); if (EntryNode->MetaData.HasMetaData(FBlueprintMetadata::MD_FieldNotify) && Ret->ImplementsInterface(UNotifyFieldValueChanged::StaticClass())) { ensure(!Ret->FieldNotifies.Contains(FFieldNotificationId(NewFunction->GetFName()))); Ret->FieldNotifies.Add(FFieldNotificationId(NewFunction->GetFName())); } } if (BP->bIsRegeneratingOnLoad) { // Ensure that the function's variable cache is up-to-date after property creation. Note that
					// this may incur a load if the variable's default value (a string) refers to an external asset; // that won't result in a package import until after the BP is compiled, and sometimes users will
					// save the Blueprint after having set the variable's default value without also recompiling it. // In that case we want to ensure these assets are loaded as part of regenerating classes on load. EntryNode->RefreshFunctionVariableCache(); } } } };
3778 Объявляет — auto RetChildrenScope = MutableView(Ret->Children);
3779 Объявляет — UField::FLinkedListBuilder UFieldListBuilder(ToRawPtr(RetChildrenScope));
3782 Объявляет — const auto MakeEventFunction = [&UFieldListBuilder, MakeFunction, Schema]( FName InName, EFunctionFlags ExtraFnFlags, const TArray<UEdGraphPin*>& InputPins, const TArray< TSharedPtr<FUserPinInfo> >& UserPins, UFunction* InSourceFN, bool bInCallInEditor, bool bIsDeprecated, const FString& DeprecationMessage, FKismetUserDeclaredFunctionMetadata* UserDefinedMetaData = nullptr) { UFunction* NewFunction = MakeFunction( InName, UFieldListBuilder, ExtraFnFlags|FUNC_BlueprintCallable|FUNC_BlueprintEvent, TArray<UK2Node_FunctionResult*>(), InputPins, false, true, InSourceFN ); if(NewFunction) { FKismetCompilerContext::SetDefaultInputValueMetaData(NewFunction, UserPins); if (bIsDeprecated) { NewFunction->SetMetaData(FBlueprintMetadata::MD_DeprecatedFunction, TEXT("true")); if (!DeprecationMessage.IsEmpty()) { NewFunction->SetMetaData(FBlueprintMetadata::MD_DeprecationMessage, *DeprecationMessage); } } if(bInCallInEditor) { NewFunction->SetMetaData(FBlueprintMetadata::MD_CallInEditor, TEXT( "true" )); } if (UserDefinedMetaData) { NewFunction->SetMetaData(FBlueprintMetadata::MD_FunctionKeywords, *(UserDefinedMetaData->Keywords).ToString()); } NewFunction->Bind(); NewFunction->StaticLink(true); } };
3823 Объявляет — const auto CreateDelegateProxyFunctions = [Ret, &CompilerContext](UField::FLinkedListBuilder& UFieldListBuilder) { for (const auto& DelegateInfo : CompilerContext.ConvertibleDelegates) { check(DelegateInfo.Key); const UFunction* DelegateSignature = DelegateInfo.Key->GetDelegateSignature(); // The original signature function is actually a UDelegateFunction type. // When we create our own function from the original, we need to ensure that it's a standard UFunction. UObject* NewObject = StaticDuplicateObject(DelegateSignature, Ret, DelegateInfo.Value.ProxyFunctionName, RF_AllFlags, UFunction::StaticClass()); UFunction* NewFunction = CastChecked<UFunction>(NewObject); NewFunction->FunctionFlags &= ~(FUNC_Delegate | FUNC_MulticastDelegate); UFieldListBuilder.AppendNoTerminate(*NewFunction); } };
3844 Вызывает Ret->SetSuperStruct(ParentClass)
3846 Обновляет Ret->ClassFlags операцией |= с (ParentClass->ClassFlags & CLASS_Inherit)
3847 Обновляет Ret->ClassCastFlags операцией |= с ParentClass->ClassCastFlags
3849 Если (FBlueprintEditorUtils::IsInterfaceBlueprint(BP))
3851   Обновляет Ret->ClassFlags операцией |= с CLASS_Interface
3855 Вызывает AddFunctionForGraphs(HEADER_GENERATED_DELEGATE_SIGNATURE_SUFFIX, BP->DelegateSignatureGraphs, UFieldListBuilder, false, true)
3859 Объявляет — TArray<UEdGraph*> AllEventGraphs;
3861 Перебор — for (UEdGraph* UberGraph : BP->UbergraphPages)
3863   Вызывает AllEventGraphs.Add(UberGraph)
3864   Вызывает UberGraph->GetAllChildrenGraphs(AllEventGraphs)
3867 Перебор — for( const UEdGraph* Graph : AllEventGraphs )
3869   Объявляет — TArray<UK2Node_Event*> EventNodes;
3870   Вызывает Graph->GetNodesOfClass(EventNodes)
3871   Перебор — for( UK2Node_Event* Event : EventNodes )
3873     Объявляет — FString DeprecationMessage;
3874     Объявляет — bool bIsDeprecated = false;
3875     Объявляет — bool bCallInEditor = false;
3876     Объявляет — FKismetUserDeclaredFunctionMetadata* UserMetaData = nullptr;
3877     Если (UK2Node_CustomEvent* CustomEvent = Cast<UK2Node_CustomEvent>(Event))
3879       Записывает в bCallInEditor значение CustomEvent->bCallInEditor
3880       Записывает в bIsDeprecated значение CustomEvent->bIsDeprecated
3881       Если (bIsDeprecated)
3883         Записывает в DeprecationMessage значение CustomEvent->DeprecationMessage
3885       Записывает в UserMetaData значение &(CustomEvent->GetUserDefinedMetaData())
3887     Вызывает MakeEventFunction( CompilerContext.GetEventStubFunctionName(Event), (EFunctionFlags)Event->FunctionFlags, Event->Pins, Event->UserDefinedPins, Event->FindEventSignatureFunction(), bCallInEditor, bIsDeprecated, DeprecationMessage, UserMetaData )
3901 Перебор — for (UTimelineTemplate* Timeline : BP->Timelines)
3903   Если (Timeline)
3906     Если (Timeline->HasAllFlags(RF_NeedPostLoad) && Timeline->GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::StoreTimelineNamesInTemplate)
3908       Вызывает FUpdateTimelineCachedNames::Execute(Timeline)
3911     Перебор — for (const FTTEventTrack& EventTrack : Timeline->EventTracks)
3913       Вызывает MakeEventFunction(EventTrack.GetFunctionName(), EFunctionFlags::FUNC_None, TArray<UEdGraphPin*>(), TArray< TSharedPtr<FUserPinInfo> >(), nullptr, false, false, FString())
3916     Вызывает MakeEventFunction(Timeline->GetUpdateFunctionName(), EFunctionFlags::FUNC_None, TArray<UEdGraphPin*>(), TArray< TSharedPtr<FUserPinInfo> >(), nullptr, false, false, FString())
3917     Вызывает MakeEventFunction(Timeline->GetFinishedFunctionName(), EFunctionFlags::FUNC_None, TArray<UEdGraphPin*>(), TArray< TSharedPtr<FUserPinInfo> >(), nullptr, false, false, FString())
3922 Записывает в CompilerContext.NewClass значение Ret
3923 Вызывает CompilerContext.RegisterClassDelegateProxiesFromBlueprint()
3924 Записывает в CompilerContext.NewClass значение OriginalNewClass
3928 Записывает в CompilerContext.NewClass значение Ret
3929 Объявляет — TGuardValue<bool> GuardAssignDelegateSignatureFunction( CompilerContext.bAssignDelegateSignatureFunction, true);
3930 Вызывает CompilerContext.CreateClassVariablesFromBlueprint()
3931 Записывает в CompilerContext.NewClass значение OriginalNewClass
3935 Вызывает UFieldListBuilder.Restart()
3936 Вызывает UFieldListBuilder.MoveToEnd()
3938 Вызывает CreateDelegateProxyFunctions(UFieldListBuilder)
3940 Вызывает AddFunctionForGraphs(TEXT(""), BP->FunctionGraphs, UFieldListBuilder, BPTYPE_FunctionLibrary == BP->BlueprintType, false)
3941 Вызывает AddFunctionForGraphs(TEXT(""), CompilerContext.GeneratedFunctionGraphs, UFieldListBuilder, BPTYPE_FunctionLibrary == BP->BlueprintType, false)
3945 Перебор — for(const FBPInterfaceDescription& BPID : BP->ImplementedInterfaces)
3947   Объявляет — UClass* InterfaceClass = BPID.Interface;
3950   Если (InterfaceClass)
3952     Если (UBlueprint* Owner = Cast<UBlueprint>(InterfaceClass->ClassGeneratedBy))
3954       Если ( ensure(Owner->SkeletonGeneratedClass) )
3956         Записывает в InterfaceClass значение Owner->SkeletonGeneratedClass
3960     Вызывает AddFunctionForGraphs(TEXT(""), BPID.Graphs, UFieldListBuilder, BPTYPE_FunctionLibrary == BP->BlueprintType, false)
3962     Цикл — for (TFieldIterator<UFunction> FunctionIt(InterfaceClass, EFieldIteratorFlags::ExcludeSuper); FunctionIt; ++FunctionIt)
3964       Объявляет — UFunction* Fn = *FunctionIt;
3967       Вызывает MakeFunction( Fn->GetFName(), UFieldListBuilder, Fn->FunctionFlags & ~FUNC_Native, TArray<UK2Node_FunctionResult*>(), TArray<UEdGraphPin*>(), false, false, nullptr )
3982 Если (CompilerContext.UsePersistentUberGraphFrame() && AllEventGraphs.Num() != 0)
3985   Объявляет — FEdGraphPinType Type(TEXT("struct"), NAME_None, FPointerToUberGraphFrame::StaticStruct(), EPinContainerType::None, false, FEdGraphTerminalType());
3986   Записывает в CompilerContext.NewClass значение Ret
3987   Объявляет — FProperty* Property = CompilerContext.CreateVariable(UBlueprintGeneratedClass::GetUberGraphFrameName(), Type);
3988   Записывает в CompilerContext.NewClass значение OriginalNewClass
3989   Вызывает Property->SetPropertyFlags(CPF_DuplicateTransient | CPF_Transient)
3992 Записывает в CompilerContext.NewClass значение Ret
3993 Записывает в CompilerContext.bAssignDelegateSignatureFunction значение true
3994 Вызывает CompilerContext.FinishCompilingClass(Ret)
3995 Записывает в CompilerContext.bAssignDelegateSignatureFunction значение false
3996 Записывает в CompilerContext.NewClass значение OriginalNewClass
3998 Вызывает Ret->GetDefaultObject()->SetFlags(RF_Transient)
4000 Возвращает Ret
```

<a id="sym-1042084"></a>

## FBlueprintCompilationManagerImpl::FastGenerateSkeletonClass::__anona24ec6411602

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 3516 · function

```
UFunction * FBlueprintCompilationManagerImpl::FastGenerateSkeletonClass::__anona24ec6411602( FName FunctionNameFName, UField::FLinkedListBuilder& UFieldListBuilder, EFunctionFlags InFunctionFlags, const TArray<UK2Node_FunctionResult*>& ReturnNodes, const TArray<UEdGraphPin*>& InputPins, bool bIsStaticFunction, bool bForceArrayStructRefsConst, UFunction* SignatureOverride)
```

Лямбда AST · строки 3516–3693

```
3507 Захват лямбды — [Ret, ParentClass, Schema, BP, &MessageLog, &OutSkeletonFixupData]
3517 Если (!ensure(FunctionNameFName != FName()) || FindObjectFast<UField>(Ret, FunctionNameFName))
3520   Возвращает nullptr
3523 Объявляет — UFunction* NewFunction = NewObject<UFunction>(Ret, FunctionNameFName, RF_Public|RF_Transient);
3525 Вызывает Ret->AddFunctionToFunctionMap(NewFunction, NewFunction->GetFName())
3527 Вызывает UFieldListBuilder.AppendNoTerminate(*NewFunction)
3529 Если (bIsStaticFunction)
3531   Обновляет NewFunction->FunctionFlags операцией |= с FUNC_Static
3534 Объявляет — UFunction* ParentFn = ParentClass->FindFunctionByName(NewFunction->GetFName());
3538 Вызывает NewFunction->SetSuperStruct(ParentFn)
3540 Если (ParentFn == nullptr)
3543   Перебор — for(const FBPInterfaceDescription& BPID : BP->ImplementedInterfaces)
3546     Объявляет — UClass* InterfaceClass = BPID.Interface;
3549     Если (InterfaceClass)
3551       Если (UBlueprint* Owner = Cast<UBlueprint>(InterfaceClass->ClassGeneratedBy))
3553         Если ( ensure(Owner->SkeletonGeneratedClass) )
3555           Записывает в InterfaceClass значение Owner->SkeletonGeneratedClass
3559       Если (UFunction* ParentInterfaceFn = InterfaceClass->FindFunctionByName(NewFunction->GetFName()))
3561         Записывает в ParentFn значение ParentInterfaceFn
3562         Выходит из ближайшего цикла или switch — break;
3568 Объявляет — FField::FLinkedListBuilder PropertyListBuilder(&NewFunction->ChildProperties);
3571 Если (ParentFn || SignatureOverride)
3573   Объявляет — UFunction* SignatureFn = ParentFn ? ParentFn : SignatureOverride;
3574   Обновляет NewFunction->FunctionFlags операцией |= с (SignatureFn->FunctionFlags & (FUNC_FuncInherit | FUNC_Public | FUNC_Protected | FUNC_Private | FUNC_BlueprintPure))
3575   Цикл — for (TFieldIterator<FProperty> PropIt(SignatureFn); PropIt && (PropIt->PropertyFlags & CPF_Parm); ++PropIt)
3577     Объявляет — FProperty* ClonedParam = CastField<FProperty>(FField::Duplicate(*PropIt, NewFunction, PropIt->GetFName()));
3578     Вызывает check(ClonedParam)
3579     Обновляет ClonedParam->PropertyFlags операцией |= с CPF_BlueprintVisible|CPF_BlueprintReadOnly
3580     Записывает в ClonedParam->Next значение nullptr
3581     Вызывает PropertyListBuilder.AppendNoTerminate(*ClonedParam)
3583   Вызывает FMetaData::CopyMetadata(SignatureFn, NewFunction)
3585 Иначе
3587   Обновляет NewFunction->FunctionFlags операцией |= с InFunctionFlags
3588   Перебор — for(UEdGraphPin* Pin : InputPins)
3590     Если (Pin->Direction == EEdGraphPinDirection::EGPD_Output && !Schema->IsExecPin(*Pin) && Pin->ParentPin == nullptr && Pin->GetFName() != UK2Node_Event::DelegateOutputName)
3593       Объявляет — FProperty* Param = FKismetCompilerUtilities::CreatePropertyOnScope(NewFunction, Pin->PinName, Pin->PinType, Ret, CPF_BlueprintVisible|CPF_BlueprintReadOnly, Schema, MessageLog);
3594       Если (Param)
3596         Обновляет Param->PropertyFlags операцией |= с CPF_Parm
3597         Если (Pin->PinType.bIsReference)
3599           Обновляет Param->PropertyFlags операцией |= с CPF_ReferenceParm | CPF_OutParm
3602         Если (Pin->PinType.bIsConst || (bForceArrayStructRefsConst && (Pin->PinType.IsArray() || Pin->PinType.PinCategory == UEdGraphSchema_K2::PC_Struct) && Pin->PinType.bIsReference))
3604           Обновляет Param->PropertyFlags операцией |= с CPF_ConstParm
3607         Если (FObjectProperty* ObjProp = CastField<FObjectProperty>(Param))
3609           Объявляет — UClass* EffectiveClass = nullptr;
3610           Если (ObjProp->PropertyClass != nullptr)
3612             Записывает в EffectiveClass значение ObjProp->PropertyClass
3614           Иначе
3614             Если (FClassProperty* ClassProp = CastField<FClassProperty>(ObjProp))
3616               Записывает в EffectiveClass значение ClassProp->MetaClass
3619           Если ((EffectiveClass != nullptr) && (EffectiveClass->HasAnyClassFlags(CLASS_Const)))
3621             Обновляет Param->PropertyFlags операцией |= с CPF_ConstParm
3624         Иначе
3624           Если (FArrayProperty* ArrayProp = CastField<FArrayProperty>(Param))
3626             Обновляет Param->PropertyFlags операцией |= с CPF_ReferenceParm
3629             Обновляет Param->PropertyFlags операцией |= с CPF_OutParm
3634           Иначе
3634             Если ( FDelegateProperty* DelegateProp = CastField<FDelegateProperty>(Param))
3636               Вызывает OutSkeletonFixupData.Add( { Pin->PinType.PinSubCategoryMemberReference, DelegateProp } )
3641             Иначе
3641               Если ( FMulticastDelegateProperty* MCDelegateProp = CastField<FMulticastDelegateProperty>(Param))
3643                 Вызывает OutSkeletonFixupData.Add( { Pin->PinType.PinSubCategoryMemberReference, MCDelegateProp } )
3649         Вызывает PropertyListBuilder.AppendNoTerminate(*Param)
3654   Если (ReturnNodes.Num() > 0)
3658     Объявляет — TSet<FName> UsedPinNames;
3659     Перебор — for(UK2Node_FunctionResult* Node : ReturnNodes)
3661       Перебор — for(UEdGraphPin* Pin : Node->Pins)
3663         Если (!Schema->IsExecPin(*Pin) && Pin->ParentPin == nullptr)
3665           Если (!UsedPinNames.Contains(Pin->PinName))
3667             Вызывает UsedPinNames.Add(Pin->PinName)
3669             Объявляет — FProperty* Param = FKismetCompilerUtilities::CreatePropertyOnScope(NewFunction, Pin->PinName, Pin->PinType, Ret, CPF_None, Schema, MessageLog);
3670             Если (Param)
3673               Если (Param->GetFName() == UEdGraphSchema_K2::PN_ReturnValue)
3675                 Обновляет Param->PropertyFlags операцией |= с CPF_ReturnParm
3677               Обновляет Param->PropertyFlags операцией |= с CPF_Parm|CPF_OutParm
3678               Вызывает PropertyListBuilder.AppendNoTerminate(*Param)
3691 Вызывает NewFunction->StaticLink(true)
3692 Возвращает NewFunction
```

<a id="sym-1042085"></a>

## FBlueprintCompilationManagerImpl::FastGenerateSkeletonClass::__anona24ec6411702

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 3698 · function

```
FBlueprintCompilationManagerImpl::FastGenerateSkeletonClass::__anona24ec6411702(const TCHAR* FunctionNamePostfix, const TArray<UEdGraph*>& Graphs, UField::FLinkedListBuilder& UFieldListBuilder, bool bIsStaticFunction, bool bAreDelegateGraphs)
```

Лямбда AST · строки 3698–3775

```
3697 Захват лямбды — [Schema, &MessageLog, ParentClass, Ret, BP, MakeFunction, &CompilerContext]
3699 Перебор — for( const UEdGraph* Graph : Graphs )
3701   Объявляет — TArray<UK2Node_FunctionEntry*> EntryNodes;
3702   Вызывает Graph->GetNodesOfClass(EntryNodes)
3703   Если (EntryNodes.Num() > 0)
3705     Объявляет — TArray<UK2Node_FunctionResult*> ReturnNodes;
3706     Вызывает Graph->GetNodesOfClass(ReturnNodes)
3707     Объявляет — UK2Node_FunctionEntry* EntryNode = EntryNodes[0];
3708     Объявляет — FName NewFunctionName = (EntryNode->CustomGeneratedFunctionName != NAME_None) ? EntryNode->CustomGeneratedFunctionName : Graph->GetFName();
3710     Объявляет — UFunction* NewFunction = MakeFunction( FName(*(NewFunctionName.ToString() + FunctionNamePostfix)), UFieldListBuilder, (EFunctionFlags)(EntryNode->GetFunctionFlags() & ~FUNC_Native), ReturnNodes, EntryNode->Pins, bIsStaticFunction, false, nullptr );
3721     Если (NewFunction)
3723       Объявляет — FField::FLinkedListBuilder PropertyListBuilder(&NewFunction->ChildProperties);
3724       Вызывает PropertyListBuilder.MoveToEnd()
3726       Если (bAreDelegateGraphs)
3728         Обновляет NewFunction->FunctionFlags операцией |= с FUNC_Delegate
3732       Перебор — for( const FBPVariableDescription& BPVD : EntryNode->LocalVariables )
3734         Вызывает FKismetCompilerContext::CreateUserDefinedLocalVariableForFunction(BPVD, NewFunction, Ret, PropertyListBuilder, Schema, MessageLog)
3738       Если (bIsStaticFunction)
3740         Если ( FindFProperty<FObjectProperty>(NewFunction, TEXT("__WorldContext")) == nullptr )
3742           Объявляет — FEdGraphPinType WorldContextPinType(UEdGraphSchema_K2::PC_Object, NAME_None, UObject::StaticClass(), EPinContainerType::None, false, FEdGraphTerminalType());
3743           Объявляет — FProperty* Param = FKismetCompilerUtilities::CreatePropertyOnScope(NewFunction, TEXT("__WorldContext"), WorldContextPinType, Ret, CPF_None, Schema, MessageLog);
3744           Если (Param)
3746             Обновляет Param->PropertyFlags операцией |= с CPF_Parm
3747             Вызывает PropertyListBuilder.AppendNoTerminate(*Param)
3752         Вызывает NewFunction->SetMetaData(FBlueprintMetadata::MD_WorldContext, TEXT("__WorldContext"))
3755       Вызывает CompilerContext.SetCalculatedMetaDataAndFlags(NewFunction, EntryNode, Schema)
3757       Если (EntryNode->MetaData.HasMetaData(FBlueprintMetadata::MD_FieldNotify) && Ret->ImplementsInterface(UNotifyFieldValueChanged::StaticClass()))
3759         Вызывает ensure(!Ret->FieldNotifies.Contains(FFieldNotificationId(NewFunction->GetFName())))
3760         Вызывает Ret->FieldNotifies.Add(FFieldNotificationId(NewFunction->GetFName()))
3764     Если (BP->bIsRegeneratingOnLoad)
3771       Вызывает EntryNode->RefreshFunctionVariableCache()
```

<a id="sym-1042086"></a>

## FBlueprintCompilationManagerImpl::FastGenerateSkeletonClass::__anona24ec6411802

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 3783 · function

```
FBlueprintCompilationManagerImpl::FastGenerateSkeletonClass::__anona24ec6411802( FName InName, EFunctionFlags ExtraFnFlags, const TArray<UEdGraphPin*>& InputPins, const TArray< TSharedPtr<FUserPinInfo> >& UserPins, UFunction* InSourceFN, bool bInCallInEditor, bool bIsDeprecated, const FString& DeprecationMessage, FKismetUserDeclaredFunctionMetadata* UserDefinedMetaData = nullptr)
```

Лямбда AST · строки 3783–3821

```
3782 Захват лямбды — [&UFieldListBuilder, MakeFunction, Schema]
3784 Объявляет — UFunction* NewFunction = MakeFunction( InName, UFieldListBuilder, ExtraFnFlags|FUNC_BlueprintCallable|FUNC_BlueprintEvent, TArray<UK2Node_FunctionResult*>(), InputPins, false, true, InSourceFN );
3795 Если (NewFunction)
3797   Вызывает FKismetCompilerContext::SetDefaultInputValueMetaData(NewFunction, UserPins)
3799   Если (bIsDeprecated)
3801     Вызывает NewFunction->SetMetaData(FBlueprintMetadata::MD_DeprecatedFunction, TEXT("true"))
3802     Если (!DeprecationMessage.IsEmpty())
3804       Вызывает NewFunction->SetMetaData(FBlueprintMetadata::MD_DeprecationMessage, *DeprecationMessage)
3808   Если (bInCallInEditor)
3810     Вызывает NewFunction->SetMetaData(FBlueprintMetadata::MD_CallInEditor, TEXT( "true" ))
3813   Если (UserDefinedMetaData)
3815     Вызывает NewFunction->SetMetaData(FBlueprintMetadata::MD_FunctionKeywords, *(UserDefinedMetaData->Keywords).ToString())
3818   Вызывает NewFunction->Bind()
3819   Вызывает NewFunction->StaticLink(true)
```

<a id="sym-1042087"></a>

## FBlueprintCompilationManagerImpl::FastGenerateSkeletonClass::__anona24ec6411902

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 3824 · function

```
FBlueprintCompilationManagerImpl::FastGenerateSkeletonClass::__anona24ec6411902(UField::FLinkedListBuilder& UFieldListBuilder)
```

Лямбда AST · строки 3824–3842

```
3823 Захват лямбды — [Ret, &CompilerContext]
3825 Перебор — for (const auto& DelegateInfo : CompilerContext.ConvertibleDelegates)
3827   Вызывает check(DelegateInfo.Key)
3829   Объявляет — const UFunction* DelegateSignature = DelegateInfo.Key->GetDelegateSignature();
3834   Объявляет — UObject* NewObject = StaticDuplicateObject(DelegateSignature, Ret, DelegateInfo.Value.ProxyFunctionName, RF_AllFlags, UFunction::StaticClass());
3836   Объявляет — UFunction* NewFunction = CastChecked<UFunction>(NewObject);
3838   Обновляет NewFunction->FunctionFlags операцией &= с ~(FUNC_Delegate | FUNC_MulticastDelegate)
3840   Вызывает UFieldListBuilder.AppendNoTerminate(*NewFunction)
```

<a id="sym-1042088"></a>

## FBlueprintCompilationManagerImpl::IsQueuedForCompilation

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 4003 · function

```
bool FBlueprintCompilationManagerImpl::IsQueuedForCompilation(UBlueprint * BP)
```

AST · строки 4003–4006

```
4005 Возвращает BP->bQueuedForCompilation
```

<a id="sym-1042089"></a>

## FBlueprintCompilationManagerImpl::ConformToParentAndInterfaces

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 4008 · function

```
void FBlueprintCompilationManagerImpl::ConformToParentAndInterfaces(UBlueprint * BP)
```

AST · строки 4008–4026

```
4012 Объявляет — TGuardValue<bool> LockDependenciesUpToDate(BP->bCachedDependenciesUpToDate, BP->bCachedDependenciesUpToDate);
4015 Вызывает FBlueprintEditorUtils::ConformCallsToParentFunctions(BP)
4018 Вызывает FBlueprintEditorUtils::ConformImplementedEvents(BP)
4021 Вызывает FBlueprintEditorUtils::ConformImplementedInterfaces(BP)
4025 Вызывает FBlueprintEditorUtils::ConformDelegateSignatureGraphs(BP)
```

<a id="sym-1042090"></a>

## FBlueprintCompilationManagerImpl::RelinkSkeleton

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 4028 · function

```
void FBlueprintCompilationManagerImpl::RelinkSkeleton(UClass * SkeletonToRelink)
```

AST · строки 4028–4052

```
4031 Вызывает ensure(SkeletonToRelink->GetDefaultObject(false) == nullptr)
4032 Вызывает ensure(!SkeletonToRelink->GetSuperClass()->HasAnyClassFlags(CLASS_NewerVersionExists))
4034 Записывает в SkeletonToRelink->ClassConstructor значение nullptr
4035 Записывает в SkeletonToRelink->ClassVTableHelperCtorCaller значение nullptr
4036 Вызывает SkeletonToRelink->CppClassStaticFunctions.Reset()
4037 Вызывает SkeletonToRelink->Bind()
4038 Вызывает SkeletonToRelink->ClearFunctionMapsCaches()
4039 Вызывает SkeletonToRelink->StaticLink(true)
4040 Вызывает SkeletonToRelink->GetDefaultObject()->SetFlags(RF_Transient)
4045 Цикл — for (TFieldIterator<UFunction> FuncIter(SkeletonToRelink, EFieldIteratorFlags::ExcludeSuper); FuncIter; ++FuncIter)
4047   Если (UFunction* SuperFunction = SkeletonToRelink->GetSuperClass()->FindFunctionByName(FuncIter->GetFName()))
4049     Вызывает FuncIter->SetSuperStruct(SuperFunction)
```

<a id="sym-1042091"></a>

## FBlueprintCompilationManagerImpl::GatherOutOfDateDependenciesRecursive

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 4054 · function

```
void FBlueprintCompilationManagerImpl::GatherOutOfDateDependenciesRecursive(TObjectPtr<UBlueprint> Gather,TSet<TObjectPtr<UBlueprint>> & OutOfDateDeps)
```

AST · строки 4054–4078

```
4056 Вызывает FBlueprintEditorUtils::EnsureCachedDependenciesUpToDate(Gather)
4058 Если (!Gather->bHasBeenRegenerated && Gather->GetLinker())
4060   Завершает вызов без значения
4064 Перебор — for (TWeakObjectPtr<UBlueprint> BPWeak : Gather->CachedDependencies)
4066   Если (UBlueprint* BP = BPWeak.Get())
4068     Если (BP->Status == BS_Dirty && BP->bQueuedForCompilation == false)
4070       Если (!OutOfDateDeps.Contains(BP))
4072         Вызывает OutOfDateDeps.Add(BP)
4073         Вызывает GatherOutOfDateDependenciesRecursive(BP, OutOfDateDeps)
```

<a id="sym-1042092"></a>

## FBlueprintCompilationManagerImpl::QueueOutOfDateDependencies

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 4080 · function

```
void FBlueprintCompilationManagerImpl::QueueOutOfDateDependencies(const TArray<FBPCompileRequest> & QueuedRequests,TArray<UBlueprint * > & OutBlueprintsToRecompile,TArray<FCompilerData> & CurrentlyCompilingBPs)
```

AST · строки 4080–4168

```
4082 Объявляет — TArray<TObjectPtr<UBlueprint>> RootCompilationRequests;
4087 Вызывает Algo::TransformIf(QueuedRequests, RootCompilationRequests, [](const FBPCompileRequest& CompileRequest) -> bool { return CompileRequest.BPToCompile->GeneratedClass != nullptr && CompileRequest.BPToCompile->GeneratedClass->GetDefaultObject(false) != nullptr && (CompileRequest.CompileOptions & EBlueprintCompileOptions::RegenerateSkeletonOnly) == EBlueprintCompileOptions::None; }, [](const FBPCompileRequest& CompileRequest) { return CompileRequest.BPToCompile; } )
4105 Объявляет — TArray<TObjectPtr<UBlueprint>> FullCompilationRequests;
4106 Вызывает FullCompilationRequests.Reserve(RootCompilationRequests.Num())
4107 Перебор — for(TObjectPtr<UBlueprint> BP : RootCompilationRequests)
4109   Вызывает FullCompilationRequests.Add(BP)
4111   Если (!BP->bHasBeenRegenerated && BP->GetLinker())
4114     Записывает в BP->bCachedDependenciesUpToDate значение false
4117   Объявляет — const bool bWasDependencyCacheOutOfDate = !BP->bCachedDependenciesUpToDate;
4119   Если (BP->BlueprintType == BPTYPE_MacroLibrary)
4121     Объявляет — TArray<UBlueprint*> DependentBlueprints;
4122     Вызывает FBlueprintEditorUtils::GetDependentBlueprints(BP, DependentBlueprints)
4123     Перебор — for(UBlueprint* DependentBlueprint : DependentBlueprints)
4126       Обновляет DependentBlueprint->bCachedDependenciesUpToDate операцией &= с !bWasDependencyCacheOutOfDate
4127       Вызывает FullCompilationRequests.Add(DependentBlueprint)
4134 Объявляет — TSet<TObjectPtr<UBlueprint>> DependenciesToRecompile;
4135 Перебор — for(TObjectPtr<UBlueprint> BP : FullCompilationRequests)
4137   Если (!BP->bQueuedForCompilation)
4139     Если (!DependenciesToRecompile.Contains(BP))
4141       Вызывает DependenciesToRecompile.Add(BP)
4142       Вызывает GatherOutOfDateDependenciesRecursive(BP, DependenciesToRecompile)
4145   Иначе
4149     Вызывает GatherOutOfDateDependenciesRecursive(BP, DependenciesToRecompile)
4153 Перебор — for(TObjectPtr<UBlueprint> BP : DependenciesToRecompile)
4155   Вызывает ensure(!BP->bQueuedForCompilation)
4156   Записывает в BP->bQueuedForCompilation значение true
4157   Вызывает CurrentlyCompilingBPs.Emplace( FCompilerData( BP, ECompilationManagerJobType::Normal, nullptr, EBlueprintCompileOptions::None, false // full compile ) )
4166   Вызывает OutBlueprintsToRecompile.Add(BP)
```

<a id="sym-1042093"></a>

## FBlueprintCompilationManagerImpl::QueueOutOfDateDependencies::__anona24ec6411a02

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 4089 · function

```
bool FBlueprintCompilationManagerImpl::QueueOutOfDateDependencies::__anona24ec6411a02(const FBPCompileRequest& CompileRequest)
```

Лямбда AST · строки 4089–4095

```
4088 Захват лямбды — []
4090 Возвращает CompileRequest.BPToCompile->GeneratedClass != nullptr && CompileRequest.BPToCompile->GeneratedClass->GetDefaultObject(false) != nullptr && (CompileRequest.CompileOptions & EBlueprintCompileOptions::RegenerateSkeletonOnly) == EBlueprintCompileOptions::None
```

<a id="sym-1042094"></a>

## FBlueprintCompilationManagerImpl::QueueOutOfDateDependencies::__anona24ec6411b02

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 4097 · function

```
FBlueprintCompilationManagerImpl::QueueOutOfDateDependencies::__anona24ec6411b02(const FBPCompileRequest& CompileRequest)
```

Лямбда AST · строки 4097–4099

```
4096 Захват лямбды — []
4098 Возвращает CompileRequest.BPToCompile
```

<a id="sym-1042095"></a>

## FBlueprintCompilationManagerImpl::FFixupBytecodeReferences::FFixupBytecodeReferences

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 4171 · function

```
FBlueprintCompilationManagerImpl::FFixupBytecodeReferences::FFixupBytecodeReferences(UObject * InObject)
```

Границы Ctags · строки 4171–4208

```
4173 Записывает в ArIsObjectReferenceCollector значение true
4175 Вызывает InObject->Serialize(*this)
4176 Объявляет — class FArchiveProxyCollector : public FReferenceCollector { /** Archive we are a proxy for */ FArchive& Archive; public: FArchiveProxyCollector(FArchive& InArchive) : Archive(InArchive) { } virtual void HandleObjectReference(UObject*& Object, const UObject* ReferencingObject, const FProperty* ReferencingProperty) override { Archive << Object; } virtual void HandleObjectReferences(UObject** InObjects, const int32 ObjectNum, const UObject* InReferencingObject, const FProperty* InReferencingProperty) override { for (int32 ObjectIndex = 0; ObjectIndex < ObjectNum; ++ObjectIndex) { UObject*& Object = InObjects[ObjectIndex]; Archive << Object; } } virtual bool IsIgnoringArchetypeRef() const override { return false; } virtual bool IsIgnoringTransient() const override { return false; } } ArchiveProxyCollector(*this);
4207 Вызывает InObject->GetClass()->CallAddReferencedObjects(InObject, ArchiveProxyCollector)
```

<a id="sym-1042096"></a>

## FBlueprintCompilationManagerImpl::FFixupBytecodeReferences::FFixupBytecodeReferences::FArchiveProxyCollector::FArchiveProxyCollector

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 4181 · function

```
FBlueprintCompilationManagerImpl::FFixupBytecodeReferences::FFixupBytecodeReferences::FArchiveProxyCollector::FArchiveProxyCollector(FArchive & InArchive)
```

AST · строки 4181–4184

```
4182 Инициализирует — : Archive(InArchive)
4183 Пустое тело функции.
```

<a id="sym-1042097"></a>

## FBlueprintCompilationManagerImpl::FFixupBytecodeReferences::FFixupBytecodeReferences::FArchiveProxyCollector::HandleObjectReference

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 4185 · function

```
void FBlueprintCompilationManagerImpl::FFixupBytecodeReferences::FFixupBytecodeReferences::FArchiveProxyCollector::HandleObjectReference(UObject * & Object,const UObject * ReferencingObject,const FProperty * ReferencingProperty)
```

AST · строки 4185–4188

```
4187 Операция — Archive << Object
```

<a id="sym-1042098"></a>

## FBlueprintCompilationManagerImpl::FFixupBytecodeReferences::FFixupBytecodeReferences::FArchiveProxyCollector::HandleObjectReferences

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 4189 · function

```
void FBlueprintCompilationManagerImpl::FFixupBytecodeReferences::FFixupBytecodeReferences::FArchiveProxyCollector::HandleObjectReferences(UObject ** InObjects,const int32 ObjectNum,const UObject * InReferencingObject,const FProperty * InReferencingProperty)
```

AST · строки 4189–4196

```
4191 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < ObjectNum; ++ObjectIndex)
4193   Объявляет — UObject*& Object = InObjects[ObjectIndex];
4194   Операция — Archive << Object
```

<a id="sym-1042099"></a>

## FBlueprintCompilationManagerImpl::FFixupBytecodeReferences::FFixupBytecodeReferences::FArchiveProxyCollector::IsIgnoringArchetypeRef

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 4197 · function

```
bool FBlueprintCompilationManagerImpl::FFixupBytecodeReferences::FFixupBytecodeReferences::FArchiveProxyCollector::IsIgnoringArchetypeRef() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4197–4200

```
4199 Возвращает false
```

<a id="sym-1042100"></a>

## FBlueprintCompilationManagerImpl::FFixupBytecodeReferences::FFixupBytecodeReferences::FArchiveProxyCollector::IsIgnoringTransient

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 4201 · function

```
bool FBlueprintCompilationManagerImpl::FFixupBytecodeReferences::FFixupBytecodeReferences::FArchiveProxyCollector::IsIgnoringTransient() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4201–4204

```
4203 Возвращает false
```

<a id="sym-1042101"></a>

## FBlueprintCompilationManagerImpl::FFixupBytecodeReferences::operator <<

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 4210 · function

```
FArchive & FBlueprintCompilationManagerImpl::FFixupBytecodeReferences::operator <<(UObject * & Obj)
```

Границы Ctags · строки 4210–4272

```
4212 Если (Obj != NULL)
4214   Если (UClass* RelatedClass = Cast<UClass>(Obj))
4216     Объявляет — UClass* NewClass = RelatedClass->GetAuthoritativeClass();
4217     Вызывает ensure(NewClass)
4218     Если (NewClass != RelatedClass)
4220       Записывает в Obj значение NewClass
4223   Иначе
4223     Если (UField* AsField = Cast<UField>(Obj))
4225       Объявляет — UClass* OwningClass = AsField->GetOwnerClass();
4226       Если (OwningClass)
4228         Объявляет — UClass* NewClass = OwningClass->GetAuthoritativeClass();
4229         Вызывает ensure(NewClass)
4230         Если (NewClass != OwningClass)
4233           Объявляет — TArray<FName> Names;
4234           Объявляет — UObject* Iter = Obj;
4235           Цикл с условием — while (Iter && Iter != OwningClass)
4237             Вызывает Names.Add(Iter->GetFName())
4238             Записывает в Iter значение Iter->GetOuter()
4241           Объявляет — UObject* Owner = NewClass;
4242           Объявляет — UObject* Match = nullptr;
4243           Цикл — for(int32 I = Names.Num() - 1; I >= 0; --I)
4245             Объявляет — UObject* Next = StaticFindObjectFast( UObject::StaticClass(), Owner, Names[I]);
4246             Если ( Next )
4248               Если (I == 0)
4250                 Записывает в Match значение Next
4252               Иначе
4254                 Записывает в Owner значение Match
4257             Иначе
4259               Выходит из ближайшего цикла или switch — break;
4263           Если (Match)
4265             Записывает в Obj значение Match
4271 Возвращает *this
```

<a id="sym-1042102"></a>

## FBlueprintCompilationManagerImpl::FFixupBytecodeReferences::operator <<

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 4274 · function

```
FArchive & FBlueprintCompilationManagerImpl::FFixupBytecodeReferences::operator <<(FField * & Field)
```

Границы Ctags · строки 4274–4307

```
4276 Если (Field != nullptr)
4278   Объявляет — UClass* OwningClass = Field->GetOwnerClass();
4279   Если (OwningClass)
4281     Объявляет — UClass* NewClass = OwningClass->GetAuthoritativeClass();
4282     Вызывает ensure(NewClass)
4283     Если (NewClass && NewClass != OwningClass)
4286       Объявляет — TArray<FFieldVariant> OwnerChain;
4287       Цикл — for (FFieldVariant Iter = Field; Iter.IsValid() && Iter.Get<UObject>(); Iter = Iter.GetOwnerVariant())
4289         Вызывает OwnerChain.Add(Iter)
4291       Объявляет — FString MatchPath = NewClass->GetPathName();
4292       Цикл — for (int32 ChainIndex = OwnerChain.Num() - 1; ChainIndex >= 0; --ChainIndex)
4294         Обновляет MatchPath операцией += с SUBOBJECT_DELIMITER_CHAR
4295         Обновляет MatchPath операцией += с OwnerChain[ChainIndex].GetName()
4297       Объявляет — TFieldPath<FField> Match;
4298       Вызывает Match.Generate(*MatchPath)
4299       Если (Match.Get())
4301         Записывает в Field значение Match.Get()
4306 Возвращает *this
```

<a id="sym-1042103"></a>

## FlushReinstancingQueueImplWrapper

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 4312 · function

```
void FlushReinstancingQueueImplWrapper()
```

Передаёт управление BPCMImpl->FlushReinstancingQueueImpl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4312–4315

```
4314 Вызывает BPCMImpl->FlushReinstancingQueueImpl()
```

<a id="sym-1042104"></a>

## FlushCompilationQueueImplWrapper

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 4317 · function

```
void FlushCompilationQueueImplWrapper(FUObjectSerializeContext * InLoadContext)
```

Передаёт управление FBlueprintCompilationManager::FlushCompilationQueue с аргументами InLoadContext. Сам вызов записан как отдельная инструкция.

AST · строки 4317–4320

```
4319 Вызывает FBlueprintCompilationManager::FlushCompilationQueue(InLoadContext)
```

<a id="sym-1042105"></a>

## MoveSkelCDOAside

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 4327 · function

```
void MoveSkelCDOAside(UClass * Class,TMap<UClass *,UClass * > & OutOldToNewMap)
```

AST · строки 4327–4352

```
4329 Объявляет — UClass* CopyOfOldClass = FBlueprintCompileReinstancer::MoveCDOToNewClass(Class, OutOldToNewMap, true);
4330 Вызывает OutOldToNewMap.Add(Class, CopyOfOldClass)
4334 Объявляет — TArray<UClass*> Children;
4335 Вызывает GetDerivedClasses(Class, Children)
4336 Перебор — for(UClass* Child : Children)
4338   Если (UBlueprint* BP = Cast<UBlueprint>(Child->ClassGeneratedBy))
4340     Если (BP->SkeletonGeneratedClass != Child)
4342       Если ( ensureMsgf ( BP->GeneratedClass != Child, TEXT("Class in skeleton hierarchy is cached as GeneratedClass")) )
4347         Вызывает MoveSkelCDOAside(Child, OutOldToNewMap)
```

<a id="sym-1042106"></a>

## FBPCompileRequest::FBPCompileRequest

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 4358 · function

```
FBPCompileRequest::FBPCompileRequest(UBlueprint * InBPToCompile,EBlueprintCompileOptions InCompileOptions,FCompilerResultsLog * InClientResultsLog)
```

AST · строки 4358–4362

```
4358 Инициализирует — : BPToCompile(InBPToCompile) , CompileOptions(InBPToCompile ? InCompileOptions | InBPToCompile->GetDefaultCompileOptions() : InCompileOptions) , ClientResultsLog(InClientResultsLog)
4361 Пустое тело функции.
```

<a id="sym-1042107"></a>

## FBlueprintCompilationManager::Initialize

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 4367 · function

```
void FBlueprintCompilationManager::Initialize()
```

AST · строки 4367–4373

```
4369 Если (!BPCMImpl)
4371   Записывает в BPCMImpl значение new FBlueprintCompilationManagerImpl()
```

<a id="sym-1042108"></a>

## FBlueprintCompilationManager::Shutdown

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 4375 · function

```
void FBlueprintCompilationManager::Shutdown()
```

AST · строки 4375–4379

```
4377 Операция — delete BPCMImpl
4378 Записывает в BPCMImpl значение nullptr
```

<a id="sym-1042109"></a>

## FBlueprintCompilationManager::FlushCompilationQueue

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 4382 · function

```
void FBlueprintCompilationManager::FlushCompilationQueue(FUObjectSerializeContext * InLoadContext)
```

AST · строки 4382–4393

```
4384 Если (BPCMImpl)
4386   Вызывает LLM_SCOPE_BYNAME(TEXT("Blueprints"))
4387   Вызывает BPCMImpl->FlushCompilationQueueImpl(false, nullptr, nullptr, InLoadContext)
4390   Вызывает BPCMImpl->CompiledBlueprintsToSave.Empty()
4391   Вызывает BPCMImpl->OldCDOs.Empty()
```

<a id="sym-1042110"></a>

## FBlueprintCompilationManager::FlushCompilationQueueAndReinstance

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 4395 · function

```
void FBlueprintCompilationManager::FlushCompilationQueueAndReinstance(const bool bFindAndReplaceCDOReferences)
```

AST · строки 4395–4405

```
4397 Если (BPCMImpl)
4399   Объявляет — TMap<UClass*, TMap<UObject*, UObject*>> OldToNewTemplates;
4400   Вызывает BPCMImpl->FlushCompilationQueueImpl(false, nullptr, nullptr, nullptr, bFindAndReplaceCDOReferences ? &OldToNewTemplates : nullptr)
4401   Вызывает BPCMImpl->FlushReinstancingQueueImpl(bFindAndReplaceCDOReferences, bFindAndReplaceCDOReferences ? &OldToNewTemplates : nullptr)
4403   Вызывает BPCMImpl->OldCDOs.Empty()
```

<a id="sym-1042111"></a>

## FBlueprintCompilationManager::CompileSynchronously

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 4407 · function

```
void FBlueprintCompilationManager::CompileSynchronously(const FBPCompileRequest & Request)
```

AST · строки 4407–4413

```
4409 Если (BPCMImpl)
4411   Вызывает BPCMImpl->CompileSynchronouslyImpl(Request)
```

<a id="sym-1042112"></a>

## FBlueprintCompilationManager::NotifyBlueprintLoaded

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 4415 · function

```
void FBlueprintCompilationManager::NotifyBlueprintLoaded(UBlueprint * BPLoaded)
```

AST · строки 4415–4430

```
4418 Если (!BPCMImpl)
4420   Вызывает FBlueprintCompilationManager::Initialize()
4423 Если (FBlueprintEditorUtils::IsCompileOnLoadDisabled(BPLoaded))
4425   Завершает вызов без значения
4428 Вызывает check(BPLoaded->GetLinker())
4429 Вызывает BPCMImpl->QueueForCompilation(FBPCompileRequest(BPLoaded, EBlueprintCompileOptions::IsRegeneratingOnLoad, nullptr))
```

<a id="sym-1042113"></a>

## FBlueprintCompilationManager::QueueForCompilation

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 4432 · function

```
void FBlueprintCompilationManager::QueueForCompilation(UBlueprint * BPLoaded)
```

AST · строки 4432–4435

```
4434 Вызывает BPCMImpl->QueueForCompilation(FBPCompileRequest(BPLoaded, EBlueprintCompileOptions::None, nullptr))
```

<a id="sym-1042114"></a>

## FBlueprintCompilationManager::IsGeneratedClassLayoutReady

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 4437 · function

```
bool FBlueprintCompilationManager::IsGeneratedClassLayoutReady()
```

AST · строки 4437–4445

```
4439 Если (!BPCMImpl)
4442   Возвращает true
4444 Возвращает BPCMImpl->IsGeneratedClassLayoutReady()
```

<a id="sym-1042115"></a>

## FBlueprintCompilationManager::GetDefaultValue

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 4447 · function

```
bool FBlueprintCompilationManager::GetDefaultValue(const UClass * ForClass,const FProperty * Property,FString & OutDefaultValueAsString)
```

AST · строки 4447–4457

```
4449 Если (!BPCMImpl)
4452   Возвращает false
4455 Вызывает BPCMImpl->GetDefaultValue(ForClass, Property, OutDefaultValueAsString)
4456 Возвращает true
```

<a id="sym-1042116"></a>

## FBlueprintCompilationManager::ReparentHierarchies

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 4460 · function

```
void FBlueprintCompilationManager::ReparentHierarchies(const TMap<UClass *,UClass * > & OldClassToNewClass)
```

Передаёт управление FBlueprintCompilationManagerImpl::ReparentHierarchies с аргументами OldClassToNewClass, EReparentClassOptions::None. Сам вызов записан как отдельная инструкция.

AST · строки 4460–4463

```
4462 Вызывает FBlueprintCompilationManagerImpl::ReparentHierarchies(OldClassToNewClass, EReparentClassOptions::None)
```

<a id="sym-1042117"></a>

## FBlueprintCompilationManager::RegisterCompilerExtension

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 4465 · function

```
void FBlueprintCompilationManager::RegisterCompilerExtension(TSubclassOf<UBlueprint> BlueprintType,UBlueprintCompilerExtension * Extension)
```

AST · строки 4465–4469

```
4467 Вызывает Initialize()
4468 Вызывает BPCMImpl->RegisterCompilerExtension(BlueprintType, Extension)
```

<a id="sym-1042118"></a>

## FBlueprintCompilationManager::ReinstanceStruct

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 4471 · function

```
void FBlueprintCompilationManager::ReinstanceStruct(UUserDefinedStruct * Struct)
```

Передаёт управление FUserDefinedStructureCompilerUtils::ReplaceStructWithTempDuplicateSafe с аргументами Struct. Сам вызов записан как отдельная инструкция.

AST · строки 4471–4474

```
4473 Вызывает FUserDefinedStructureCompilerUtils::ReplaceStructWithTempDuplicateSafe(Struct)
```

<a id="sym-1042119"></a>

## UBlueprintCompilerExtension::UBlueprintCompilerExtension

Source/Editor/Kismet/Private/BlueprintCompilerExtension.cpp, строка 9 · function

```
UBlueprintCompilerExtension::UBlueprintCompilerExtension(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–12

```
10 Инициализирует — : UObject(ObjectInitializer)
11 Пустое тело функции.
```

<a id="sym-1042120"></a>

## UBlueprintCompilerExtension::BlueprintCompiled

Source/Editor/Kismet/Private/BlueprintCompilerExtension.cpp, строка 14 · function

```
void UBlueprintCompilerExtension::BlueprintCompiled(const FKismetCompilerContext & CompilationContext,const FBlueprintCompiledData & Data)
```

Передаёт управление ProcessBlueprintCompiled с аргументами CompilationContext, Data. Сам вызов записан как отдельная инструкция.

AST · строки 14–18

```
17 Вызывает ProcessBlueprintCompiled(CompilationContext, Data)
```

<a id="sym-1042121"></a>

## FBlueprintDebuggerCommands::FBlueprintDebuggerCommands

Source/Editor/Kismet/Private/BlueprintDebugger.cpp, строка 50 · function

```
FBlueprintDebuggerCommands::FBlueprintDebuggerCommands()
```

AST · строки 50–58

```
51 Инициализирует — : TCommands<FBlueprintDebuggerCommands>( TEXT("BlueprintDebugger"), // Context name for fast lookup LOCTEXT("BlueprintDebugger", "Blueprint Debugger"), // Localized context name for displaying NAME_None, // Parent FCoreStyle::Get().GetStyleSetName() // Icon Style Set )
57 Пустое тело функции.
```

<a id="sym-1042122"></a>

## FBlueprintDebuggerCommands::RegisterCommands

Source/Editor/Kismet/Private/BlueprintDebugger.cpp, строка 61 · prototype

```
void FBlueprintDebuggerCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042123)

Комментарий исходника

```
TCommand<> interface
```

<a id="sym-1042123"></a>

## FBlueprintDebuggerCommands::RegisterCommands

Source/Editor/Kismet/Private/BlueprintDebugger.cpp, строка 68 · function

```
void FBlueprintDebuggerCommands::RegisterCommands()
```

AST · строки 68–72

```
70 Вызывает UI_COMMAND(ShowCallStackViewer, "Call Stack", "Toggles visibility of the Call Stack window", EUserInterfaceActionType::Check, FInputChord())
71 Вызывает UI_COMMAND(ShowExecutionTrace, "Data Flow", "Toggles visibility of the Data Flow window", EUserInterfaceActionType::Check, FInputChord())
```

<a id="sym-1042124"></a>

## FBlueprintDebuggerImpl::FBlueprintDebuggerImpl

Source/Editor/Kismet/Private/BlueprintDebugger.cpp, строка 76 · prototype

```
FBlueprintDebuggerImpl::FBlueprintDebuggerImpl()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042132)

<a id="sym-1042125"></a>

## FBlueprintDebuggerImpl::~FBlueprintDebuggerImpl

Source/Editor/Kismet/Private/BlueprintDebugger.cpp, строка 77 · prototype

```
FBlueprintDebuggerImpl::~FBlueprintDebuggerImpl()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042133)

<a id="sym-1042126"></a>

## FBlueprintDebuggerImpl::CreateBluprintDebuggerTab

Source/Editor/Kismet/Private/BlueprintDebugger.cpp, строка 80 · prototype

```
TSharedRef<SDockTab> FBlueprintDebuggerImpl::CreateBluprintDebuggerTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042134)

Комментарий исходника

```
Function registered with tab manager to create the bluepring debugger
```

<a id="sym-1042127"></a>

## FBlueprintDebuggerImpl::SetDebuggedBlueprint

Source/Editor/Kismet/Private/BlueprintDebugger.cpp, строка 83 · prototype

```
void FBlueprintDebuggerImpl::SetDebuggedBlueprint(UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042143)

Комментарий исходника

```
Sets the debugged blueprint in the debugger
```

<a id="sym-1042128"></a>

## FBlueprintDebuggerImpl::FBlueprintDebuggerImpl

Source/Editor/Kismet/Private/BlueprintDebugger.cpp, строка 90 · prototype

```
FBlueprintDebuggerImpl::FBlueprintDebuggerImpl(const FBlueprintDebuggerImpl &)
```

Комментарий исходника

```
prevent copying:
```

<a id="sym-1042129"></a>

## FBlueprintDebuggerImpl::FBlueprintDebuggerImpl

Source/Editor/Kismet/Private/BlueprintDebugger.cpp, строка 91 · prototype

```
FBlueprintDebuggerImpl::FBlueprintDebuggerImpl(FBlueprintDebuggerImpl &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1042130"></a>

## FBlueprintDebuggerImpl::operator =

Source/Editor/Kismet/Private/BlueprintDebugger.cpp, строка 92 · prototype

```
FBlueprintDebuggerImpl & FBlueprintDebuggerImpl::operator =(FBlueprintDebuggerImpl const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1042131"></a>

## FBlueprintDebuggerImpl::operator =

Source/Editor/Kismet/Private/BlueprintDebugger.cpp, строка 93 · prototype

```
FBlueprintDebuggerImpl & FBlueprintDebuggerImpl::operator =(FBlueprintDebuggerImpl &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1042132"></a>

## FBlueprintDebuggerImpl::FBlueprintDebuggerImpl

Source/Editor/Kismet/Private/BlueprintDebugger.cpp, строка 96 · function

```
FBlueprintDebuggerImpl::FBlueprintDebuggerImpl()
```

AST · строки 96–106

```
98 Объявляет — const IWorkspaceMenuStructure& MenuStructure = WorkspaceMenu::GetMenuStructure();
100 Вызывает FBlueprintDebuggerCommands::Register()
101 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(FBlueprintEditorTabs::BlueprintDebuggerID, FOnSpawnTab::CreateRaw(this, &FBlueprintDebuggerImpl::CreateBluprintDebuggerTab)) .SetDisplayName(NSLOCTEXT("BlueprintDebugger", "TabTitle", "Blueprint Debugger")) .SetTooltipText(NSLOCTEXT("BlueprintDebugger", "TooltipText", "Open the Blueprint Debugger tab.")) .SetGroup(MenuStructure.GetDeveloperToolsDebugCategory()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "BlueprintDebugger.TabIcon"))
```

<a id="sym-1042133"></a>

## FBlueprintDebuggerImpl::~FBlueprintDebuggerImpl

Source/Editor/Kismet/Private/BlueprintDebugger.cpp, строка 108 · function

```
FBlueprintDebuggerImpl::~FBlueprintDebuggerImpl()
```

AST · строки 108–122

```
110 Если (FSlateApplication::IsInitialized())
112   Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(FBlueprintEditorTabs::BlueprintDebuggerID)
115 Если (DebuggingToolsTabManager.IsValid())
117   Вызывает FGlobalTabmanager::Get()->UnregisterTabSpawner(FBlueprintEditorTabs::BlueprintDebuggerID)
118   Записывает в BlueprintDebuggerLayout значение TSharedPtr<FTabManager::FLayout>()
119   Записывает в DebuggingToolsTabManager значение TSharedPtr<FTabManager>()
121 Вызывает FBlueprintDebuggerCommands::Unregister()
```

<a id="sym-1042134"></a>

## FBlueprintDebuggerImpl::CreateBluprintDebuggerTab

Source/Editor/Kismet/Private/BlueprintDebugger.cpp, строка 124 · function

```
TSharedRef<SDockTab> FBlueprintDebuggerImpl::CreateBluprintDebuggerTab(const FSpawnTabArgs & Args)
```

AST · строки 124–310

```
126 Объявляет — const TSharedRef<SDockTab> NomadTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab) .Label(NSLOCTEXT("BlueprintDebugger", "TabTitle", "Blueprint Debugger"));
130 Записывает в DebuggingToolsTabManager значение FGlobalTabmanager::Get()->NewTabManager(NomadTab)
132 Вызывает DebuggingToolsTabManager->SetOnPersistLayout( FTabManager::FOnPersistLayout::CreateStatic( [](const TSharedRef<FTabManager::FLayout>& InLayout) { if (InLayout->GetPrimaryArea().Pin().IsValid()) { FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, InLayout); } } ) )
145 Вызывает SKismetDebuggingView::TryRegisterDebugToolbar()
147 Объявляет — const FName ExecutionFlowTabName = FName(TEXT("ExecutionFlowApp"));
148 Объявляет — const FName CallStackTabName = CallStackViewer::GetTabName();
150 Объявляет — TWeakPtr<FTabManager> DebuggingToolsTabManagerWeak = DebuggingToolsTabManager;
154 Вызывает NomadTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateStatic( [](TSharedRef<SDockTab> Self, TWeakPtr<FTabManager> TabManager) { TSharedPtr<FTabManager> OwningTabManager = TabManager.Pin(); if (OwningTabManager.IsValid()) { FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, OwningTabManager->PersistLayout()); OwningTabManager->CloseAllAreas(); } } , DebuggingToolsTabManagerWeak ))
167 Вызывает DebuggingToolsTabManager->RegisterTabSpawner( ExecutionFlowTabName, FOnSpawnTab::CreateStatic( [](const FSpawnTabArgs&)->TSharedRef<SDockTab> { const TSharedPtr<SKismetDebuggingView> KismetDebuggingView = SNew(SKismetDebuggingView) .BlueprintToWatch(nullptr); return SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label_Raw(KismetDebuggingView.Get(), &SKismetDebuggingView::GetTabLabel) [ KismetDebuggingView.ToSharedRef() ]; } ) ) .SetDisplayName(NSLOCTEXT("BlueprintDebugger", "ExecutionFlowTabTitle", "Blueprint Data Flow")) .SetTooltipText(NSLOCTEXT("BlueprintDebugger", "ExecutionFlowTooltipText", "Open the Blueprint Data Flow tab."))
186 Вызывает CallStackViewer::RegisterTabSpawner(*DebuggingToolsTabManager)
188 Записывает в BlueprintDebuggerLayout значение FTabManager::NewLayout("Standalone_BlueprintDebugger_Layout_v2") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(.4f) ->SetHideTabWell(true) ->AddTab(CallStackTabName, ETabState::OpenedTab) ->AddTab(ExecutionFlowTabName, ETabState::OpenedTab) ->SetForegroundTab(CallStackTabName) ) )
204 Записывает в BlueprintDebuggerLayout значение FLayoutSaveRestore::LoadFromConfig(GEditorLayoutIni, BlueprintDebuggerLayout.ToSharedRef())
206 Объявляет — TSharedRef<SWidget> TabContents = DebuggingToolsTabManager->RestoreFrom(BlueprintDebuggerLayout.ToSharedRef(), TSharedPtr<SWindow>()).ToSharedRef();
209 Объявляет — TSharedPtr<FUICommandList> CommandList = MakeShareable(new FUICommandList());
211 Объявляет — TWeakPtr<FTabManager> DebuggingToolsManagerWeak = DebuggingToolsTabManager;
213 Объявляет — const auto ToggleTabVisibility = [](TWeakPtr<FTabManager> InDebuggingToolsManagerWeak, FName InTabName) { TSharedPtr<FTabManager> InDebuggingToolsManager = InDebuggingToolsManagerWeak.Pin(); if (InDebuggingToolsManager.IsValid()) { TSharedPtr<SDockTab> ExistingTab = InDebuggingToolsManager->FindExistingLiveTab(InTabName); if (ExistingTab.IsValid()) { ExistingTab->RequestCloseTab(); } else { InDebuggingToolsManager->TryInvokeTab(InTabName); } } };
230 Объявляет — const auto IsTabVisible = [](TWeakPtr<FTabManager> InDebuggingToolsManagerWeak, FName InTabName) { TSharedPtr<FTabManager> InDebuggingToolsManager = InDebuggingToolsManagerWeak.Pin(); if (InDebuggingToolsManager.IsValid()) { return InDebuggingToolsManager->FindExistingLiveTab(InTabName).IsValid(); } return false; };
240 Вызывает CommandList->MapAction( FBlueprintDebuggerCommands::Get().ShowCallStackViewer, FExecuteAction::CreateStatic( ToggleTabVisibility, DebuggingToolsManagerWeak, CallStackTabName ), FCanExecuteAction::CreateStatic( []() { return true; } ), FIsActionChecked::CreateStatic( IsTabVisible, DebuggingToolsManagerWeak, CallStackTabName ) )
257 Вызывает CommandList->MapAction( FBlueprintDebuggerCommands::Get().ShowExecutionTrace, FExecuteAction::CreateStatic( ToggleTabVisibility, DebuggingToolsManagerWeak, ExecutionFlowTabName ), FCanExecuteAction::CreateStatic( []() { return true; } ), FIsActionChecked::CreateStatic( IsTabVisible, DebuggingToolsManagerWeak, ExecutionFlowTabName ) )
274 Объявляет — FMenuBarBuilder MenuBarBuilder(CommandList);
275 Вызывает MenuBarBuilder.AddPullDownMenu( LOCTEXT("WindowMenuLabel", "Window"), FText::GetEmpty(), FNewMenuDelegate::CreateLambda([](FMenuBuilder& Builder) { Builder.AddMenuEntry(FBlueprintDebuggerCommands::Get().ShowCallStackViewer); Builder.AddMenuEntry(FBlueprintDebuggerCommands::Get().ShowExecutionTrace); }) )
285 Объявляет — TSharedRef<SWidget> MenuBarWidget = MenuBarBuilder.MakeWidget();
287 Вызывает NomadTab->SetContent( SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ MenuBarWidget ] +SVerticalBox::Slot() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.DarkGroupBorder")) .Padding(FMargin(0.f, 2.f)) [ TabContents ] ] )
307 Вызывает DebuggingToolsTabManager->SetMenuMultiBox(MenuBarBuilder.GetMultiBox(), MenuBarWidget)
309 Возвращает NomadTab
```

<a id="sym-1042135"></a>

## FBlueprintDebuggerImpl::CreateBluprintDebuggerTab::__anon93fa02ec0102

Source/Editor/Kismet/Private/BlueprintDebugger.cpp, строка 135 · function

```
FBlueprintDebuggerImpl::CreateBluprintDebuggerTab::__anon93fa02ec0102(const TSharedRef<FTabManager::FLayout>& InLayout)
```

Лямбда AST · строки 135–140

```
134 Захват лямбды — []
136 Если (InLayout->GetPrimaryArea().Pin().IsValid())
138   Вызывает FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, InLayout)
```

<a id="sym-1042136"></a>

## FBlueprintDebuggerImpl::CreateBluprintDebuggerTab::__anon93fa02ec0202

Source/Editor/Kismet/Private/BlueprintDebugger.cpp, строка 156 · function

```
FBlueprintDebuggerImpl::CreateBluprintDebuggerTab::__anon93fa02ec0202(TSharedRef<SDockTab> Self, TWeakPtr<FTabManager> TabManager)
```

Лямбда AST · строки 156–163

```
155 Захват лямбды — []
157 Объявляет — TSharedPtr<FTabManager> OwningTabManager = TabManager.Pin();
158 Если (OwningTabManager.IsValid())
160   Вызывает FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, OwningTabManager->PersistLayout())
161   Вызывает OwningTabManager->CloseAllAreas()
```

<a id="sym-1042137"></a>

## FBlueprintDebuggerImpl::CreateBluprintDebuggerTab::__anon93fa02ec0302

Source/Editor/Kismet/Private/BlueprintDebugger.cpp, строка 171 · function

```
TSharedRef<SDockTab> FBlueprintDebuggerImpl::CreateBluprintDebuggerTab::__anon93fa02ec0302(const FSpawnTabArgs&)
```

Лямбда AST · строки 171–180

```
170 Захват лямбды — []
172 Объявляет — const TSharedPtr<SKismetDebuggingView> KismetDebuggingView = SNew(SKismetDebuggingView) .BlueprintToWatch(nullptr);
174 Возвращает SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label_Raw(KismetDebuggingView.Get(), &SKismetDebuggingView::GetTabLabel) [ KismetDebuggingView.ToSharedRef() ]
```

<a id="sym-1042138"></a>

## FBlueprintDebuggerImpl::CreateBluprintDebuggerTab::__anon93fa02ec0402

Source/Editor/Kismet/Private/BlueprintDebugger.cpp, строка 214 · function

```
FBlueprintDebuggerImpl::CreateBluprintDebuggerTab::__anon93fa02ec0402(TWeakPtr<FTabManager> InDebuggingToolsManagerWeak, FName InTabName)
```

Лямбда AST · строки 214–228

```
213 Захват лямбды — []
215 Объявляет — TSharedPtr<FTabManager> InDebuggingToolsManager = InDebuggingToolsManagerWeak.Pin();
216 Если (InDebuggingToolsManager.IsValid())
218   Объявляет — TSharedPtr<SDockTab> ExistingTab = InDebuggingToolsManager->FindExistingLiveTab(InTabName);
219   Если (ExistingTab.IsValid())
221     Вызывает ExistingTab->RequestCloseTab()
223   Иначе
225     Вызывает InDebuggingToolsManager->TryInvokeTab(InTabName)
```

<a id="sym-1042139"></a>

## FBlueprintDebuggerImpl::CreateBluprintDebuggerTab::__anon93fa02ec0502

Source/Editor/Kismet/Private/BlueprintDebugger.cpp, строка 231 · function

```
FBlueprintDebuggerImpl::CreateBluprintDebuggerTab::__anon93fa02ec0502(TWeakPtr<FTabManager> InDebuggingToolsManagerWeak, FName InTabName)
```

Лямбда AST · строки 231–238

```
230 Захват лямбды — []
232 Объявляет — TSharedPtr<FTabManager> InDebuggingToolsManager = InDebuggingToolsManagerWeak.Pin();
233 Если (InDebuggingToolsManager.IsValid())
235   Возвращает InDebuggingToolsManager->FindExistingLiveTab(InTabName).IsValid()
237 Возвращает false
```

<a id="sym-1042140"></a>

## FBlueprintDebuggerImpl::CreateBluprintDebuggerTab::__anon93fa02ec0602

Source/Editor/Kismet/Private/BlueprintDebugger.cpp, строка 248 · function

```
FBlueprintDebuggerImpl::CreateBluprintDebuggerTab::__anon93fa02ec0602()
```

Лямбда AST · строки 248–248

```
248 Захват лямбды — []
248 Возвращает true
```

<a id="sym-1042141"></a>

## FBlueprintDebuggerImpl::CreateBluprintDebuggerTab::__anon93fa02ec0702

Source/Editor/Kismet/Private/BlueprintDebugger.cpp, строка 265 · function

```
FBlueprintDebuggerImpl::CreateBluprintDebuggerTab::__anon93fa02ec0702()
```

Лямбда AST · строки 265–265

```
265 Захват лямбды — []
265 Возвращает true
```

<a id="sym-1042142"></a>

## FBlueprintDebuggerImpl::CreateBluprintDebuggerTab::__anon93fa02ec0802

Source/Editor/Kismet/Private/BlueprintDebugger.cpp, строка 278 · function

```
FBlueprintDebuggerImpl::CreateBluprintDebuggerTab::__anon93fa02ec0802(FMenuBuilder& Builder)
```

Лямбда AST · строки 278–281

```
278 Захват лямбды — []
279 Вызывает Builder.AddMenuEntry(FBlueprintDebuggerCommands::Get().ShowCallStackViewer)
280 Вызывает Builder.AddMenuEntry(FBlueprintDebuggerCommands::Get().ShowExecutionTrace)
```

<a id="sym-1042143"></a>

## FBlueprintDebuggerImpl::SetDebuggedBlueprint

Source/Editor/Kismet/Private/BlueprintDebugger.cpp, строка 312 · function

```
void FBlueprintDebuggerImpl::SetDebuggedBlueprint(UBlueprint * InBlueprint)
```

AST · строки 312–321

```
314 Объявляет — static const FName ExecutionFlowTabName(TEXT("ExecutionFlowApp"));
315 Объявляет — TSharedPtr<SDockTab> DebuggingViewTab = DebuggingToolsTabManager->TryInvokeTab(ExecutionFlowTabName);
316 Если (DebuggingViewTab.IsValid())
318   Объявляет — TSharedRef<SKismetDebuggingView> DebuggingViewWidget = StaticCastSharedRef<SKismetDebuggingView>(DebuggingViewTab->GetContent());
319   Вызывает DebuggingViewWidget->SetBlueprintToWatch(InBlueprint)
```

<a id="sym-1042144"></a>

## FBlueprintDebugger::FBlueprintDebugger

Source/Editor/Kismet/Private/BlueprintDebugger.cpp, строка 323 · function

```
FBlueprintDebugger::FBlueprintDebugger()
```

AST · строки 323–326

```
324 Инициализирует — : Impl(MakeUnique<FBlueprintDebuggerImpl>())
325 Пустое тело функции.
```

<a id="sym-1042145"></a>

## FBlueprintDebugger::~FBlueprintDebugger

Source/Editor/Kismet/Private/BlueprintDebugger.cpp, строка 328 · function

```
FBlueprintDebugger::~FBlueprintDebugger()
```

AST · строки 328–330

```
329 Пустое тело функции.
```

<a id="sym-1042146"></a>

## FBlueprintDebugger::SetDebuggedBlueprint

Source/Editor/Kismet/Private/BlueprintDebugger.cpp, строка 332 · function

```
void FBlueprintDebugger::SetDebuggedBlueprint(UBlueprint * InBlueprint)
```

Передаёт управление Impl->SetDebuggedBlueprint с аргументами InBlueprint. Сам вызов записан как отдельная инструкция.

AST · строки 332–335

```
334 Вызывает Impl->SetDebuggedBlueprint(InBlueprint)
```

<a id="sym-1042147"></a>

## FBlueprintDebugger::FBlueprintDebugger

Source/Editor/Kismet/Private/BlueprintDebugger.h, строка 12 · prototype

```
FBlueprintDebugger::FBlueprintDebugger()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042144)

Комментарий исходника

```
Initializes the global state of the debugger (commands, tab spawners, etc):
```

<a id="sym-1042148"></a>

## FBlueprintDebugger::~FBlueprintDebugger

Source/Editor/Kismet/Private/BlueprintDebugger.h, строка 15 · prototype

```
FBlueprintDebugger::~FBlueprintDebugger()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042145)

Комментарий исходника

```
Destructor declaration purely so that we can pimpl:
```

<a id="sym-1042149"></a>

## FBlueprintDebugger::SetDebuggedBlueprint

Source/Editor/Kismet/Private/BlueprintDebugger.h, строка 18 · prototype

```
void FBlueprintDebugger::SetDebuggedBlueprint(UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042146)

Комментарий исходника

```
Sets the current debugged blueprint in the debugger
```

<a id="sym-1042150"></a>

## FBlueprintDebugger::FBlueprintDebugger

Source/Editor/Kismet/Private/BlueprintDebugger.h, строка 24 · prototype

```
FBlueprintDebugger::FBlueprintDebugger(const FBlueprintDebugger &)
```

Комментарий исходника

```
prevent copying:
```

<a id="sym-1042151"></a>

## FBlueprintDebugger::FBlueprintDebugger

Source/Editor/Kismet/Private/BlueprintDebugger.h, строка 25 · prototype

```
FBlueprintDebugger::FBlueprintDebugger(FBlueprintDebugger &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1042152"></a>

## FBlueprintDebugger::operator =

Source/Editor/Kismet/Private/BlueprintDebugger.h, строка 26 · prototype

```
FBlueprintDebugger & FBlueprintDebugger::operator =(FBlueprintDebugger const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1042153"></a>

## FBlueprintDebugger::operator =

Source/Editor/Kismet/Private/BlueprintDebugger.h, строка 27 · prototype

```
FBlueprintDebugger & FBlueprintDebugger::operator =(FBlueprintDebugger &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1042154"></a>

## FBlueprintDetails::AddEventsCategory

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 188 · function

```
void FBlueprintDetails::AddEventsCategory(IDetailLayoutBuilder & DetailBuilder,FName PropertyName,UClass * PropertyClass)
```

AST · строки 188–270

```
190 Объявляет — UBlueprint* BlueprintObj = GetBlueprintObj();
191 Вызывает check(BlueprintObj)
194 Если ( PropertyClass && BlueprintObj->AllowsDynamicBinding() )
197   Объявляет — FObjectProperty* VariableProperty = FindFProperty<FObjectProperty>(BlueprintObj->SkeletonGeneratedClass, PropertyName);
199   Если ( FBlueprintEditorUtils::CanClassGenerateEvents(PropertyClass) && VariableProperty )
201     Цикл — for ( TFieldIterator<FMulticastDelegateProperty> PropertyIt(PropertyClass, EFieldIteratorFlags::IncludeSuper); PropertyIt; ++PropertyIt )
203       Объявляет — FMulticastDelegateProperty* Property = *PropertyIt;
205       Объявляет — static const FName HideInDetailPanelName("HideInDetailPanel");
207       Если ( !Property->HasAnyPropertyFlags(CPF_Parm) && Property->HasAllPropertyFlags(CPF_BlueprintAssignable) && !Property->HasMetaData(HideInDetailPanelName) )
210         Объявляет — FName EventName = Property->GetFName();
211         Объявляет — FText EventText = Property->GetDisplayNameText();
213         Объявляет — IDetailCategoryBuilder& EventCategory = DetailBuilder.EditCategory(TEXT("Events"), LOCTEXT("Events", "Events"), ECategoryPriority::Uncommon);
215         Операция — EventCategory.AddCustomRow(EventText) .WholeRowContent() [ SNew(SHorizontalBox) .ToolTipText(Property->GetToolTipText()) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 5.0f, 0.0f) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("GraphEditor.Event_16x")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(EventText) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(0.0f) [ SNew(SButton) .ContentPadding(FMargin(3.0, 2.0)) .OnClicked(this, &FBlueprintVarActionDetails::HandleAddOrViewEventForVariable, EventName, PropertyName, MakeWeakObjectPtr(PropertyClass)) [ SNew(SWidgetSwitcher) .WidgetIndex(this, &FBlueprintVarActionDetails::HandleAddOrViewIndexForButton, EventName, PropertyName) + SWidgetSwitcher::Slot() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.SelectInViewport")) ] + SWidgetSwitcher::Slot() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.Plus")) ] ] ] ]
```

<a id="sym-1042155"></a>

## FBlueprintDetails::HandleAddOrViewEventForVariable

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 272 · function

```
FReply FBlueprintDetails::HandleAddOrViewEventForVariable(const FName EventName,FName PropertyName,TWeakObjectPtr<UClass> PropertyClass)
```

AST · строки 272–296

```
274 Объявляет — UBlueprint* BlueprintObj = GetBlueprintObj();
277 Объявляет — FObjectProperty* VariableProperty = FindFProperty<FObjectProperty>(BlueprintObj->SkeletonGeneratedClass, PropertyName);
279 Если ( VariableProperty )
281   Если ( !FKismetEditorUtilities::FindBoundEventForComponent(BlueprintObj, EventName, VariableProperty->GetFName()) )
283     Вызывает FKismetEditorUtilities::CreateNewBoundEventForClass(PropertyClass.Get(), EventName, BlueprintObj, VariableProperty)
285   Иначе
287     Объявляет — const UK2Node_ComponentBoundEvent* ExistingNode = FKismetEditorUtilities::FindBoundEventForComponent(BlueprintObj, EventName, VariableProperty->GetFName());
288     Если ( ExistingNode )
290       Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(ExistingNode)
295 Возвращает FReply::Handled()
```

<a id="sym-1042156"></a>

## FBlueprintDetails::HandleAddOrViewIndexForButton

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 298 · function

```
int32 FBlueprintDetails::HandleAddOrViewIndexForButton(const FName EventName,FName PropertyName) const
```

AST · строки 298–308

```
300 Объявляет — UBlueprint* BlueprintObj = GetBlueprintObj();
302 Если ( FKismetEditorUtilities::FindBoundEventForComponent(BlueprintObj, EventName, PropertyName) )
304   Возвращает 0
307 Возвращает 1
```

<a id="sym-1042157"></a>

## FBlueprintVarActionDetails::~FBlueprintVarActionDetails

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 310 · function

```
FBlueprintVarActionDetails::~FBlueprintVarActionDetails()
```

AST · строки 310–321

```
312 Если (MyBlueprint.IsValid())
315   Объявляет — TWeakPtr<FBlueprintEditor> BlueprintEditor = MyBlueprint.Pin()->GetBlueprintEditor();
316   Если ( BlueprintEditor.IsValid() )
318     Вызывает BlueprintEditor.Pin()->OnRefresh().RemoveAll(this)
```

<a id="sym-1042158"></a>

## FBlueprintVarActionDetails::CustomizeDetails

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 325 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FBlueprintVarActionDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 325–1364

```
327 Записывает в CachedVariableProperty значение SelectionAsProperty()
329 Если (!CachedVariableProperty.IsValid())
331   Завершает вызов без значения
334 Записывает в CachedVariableName значение GetVariableName()
336 Объявляет — TWeakPtr<FBlueprintEditor> BlueprintEditor = MyBlueprint.Pin()->GetBlueprintEditor();
337 Если ( BlueprintEditor.IsValid() )
339   Вызывает BlueprintEditor.Pin()->OnRefresh().AddSP(this, &FBlueprintVarActionDetails::OnPostEditorRefresh)
342 Объявляет — UBlueprint* BlueprintPtr = GetBlueprintObj();
345 Объявляет — TSharedPtr<INameValidatorInterface> NameValidator = nullptr;
347 Объявляет — const UEdGraphSchema* Schema = nullptr;
348 Если (BlueprintPtr)
350   Объявляет — TArray<UEdGraph*> Graphs;
351   Вызывает BlueprintPtr->GetAllGraphs(Graphs)
352   Если (Graphs.Num() > 0)
354     Записывает в Schema значение Graphs[0]->GetSchema()
358 Если (Schema)
360   Записывает в NameValidator значение Schema->GetNameValidator(BlueprintPtr, GetVariableName(), nullptr, FEdGraphSchemaAction_K2Var::StaticGetTypeId())
364 Объявляет — FProperty* VariableProperty = CachedVariableProperty.Get();
367 Если (UBlueprintGeneratedClass* GeneratedClass = Cast<UBlueprintGeneratedClass>(VariableProperty->GetOwnerClass()))
369   Записывает в PropertyOwnerBlueprint значение Cast<UBlueprint>(GeneratedClass->ClassGeneratedBy)
372 Объявляет — IDetailCategoryBuilder& Category = DetailLayout.EditCategory("Variable", LOCTEXT("VariableDetailsCategory", "Variable"));
373 Объявляет — const FSlateFontInfo DetailFontInfo = IDetailLayoutBuilder::GetDetailFont();
375 Объявляет — const FString DocLink = TEXT("Shared/Editors/BlueprintEditor/VariableDetails");
377 Объявляет — TSharedPtr<SToolTip> VarNameTooltip = IDocumentation::Get()->CreateToolTip(LOCTEXT("VarNameTooltip", "The name of the variable."), NULL, DocLink, TEXT("VariableName"));
379 Операция — Category.AddCustomRow( LOCTEXT("BlueprintVarActionDetails_VariableNameLabel", "Variable Name") ) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("BlueprintVarActionDetails_VariableNameLabel", "Variable Name")) .ToolTip(VarNameTooltip) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MaxDesiredWidth(250.0f) [ SAssignNew(VarNameEditableTextBox, SEditableTextBox) .Text(this, &FBlueprintVarActionDetails::OnGetVarName) .ToolTip(VarNameTooltip) .OnTextChanged(this, &FBlueprintVarActionDetails::OnVarNameChanged) .OnTextCommitted(this, &FBlueprintVarActionDetails::OnVarNameCommitted) .OnVerifyTextChanged_Lambda([this, NameValidator](const FText& InNewText, FText& OutErrorMessage) -> bool { if (NameValidator.IsValid()) { EValidatorResult ValidatorResult = NameValidator->IsValid(InNewText.ToString()); switch (ValidatorResult) { case EValidatorResult::Ok: case EValidatorResult::ExistingName: // These are fine, don't need to surface to the user, the rename can 'proceed' even if the name is the existing one return true; default: OutErrorMessage = INameValidatorInterface::GetErrorText(InNewText.ToString(), ValidatorResult); return false; } } return true; }) .IsReadOnly(this, &FBlueprintVarActionDetails::GetVariableNameChangeEnabled) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
418 Объявляет — TSharedPtr<SToolTip> VarTypeTooltip = IDocumentation::Get()->CreateToolTip(LOCTEXT("VarTypeTooltip", "The type of the variable."), NULL, DocLink, TEXT("VariableType"));
420 Объявляет — TArray<TSharedPtr<IPinTypeSelectorFilter>> CustomPinTypeFilters;
421 Если (BlueprintEditor.IsValid())
423   Вызывает BlueprintEditor.Pin()->GetPinTypeSelectorFilters(CustomPinTypeFilters)
426 Объявляет — const UEdGraphSchema* Schema = GetDefault<UEdGraphSchema_K2>();
427 Если (BlueprintEditor.IsValid())
429   Если (BlueprintEditor.Pin()->GetFocusedGraph())
431     Записывает в Schema значение BlueprintEditor.Pin()->GetFocusedGraph()->GetSchema()
435 Вызывает Category.AddCustomRow(LOCTEXT("VariableTypeLabel", "Variable Type")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("VariableTypeLabel", "Variable Type")) .ToolTip(VarTypeTooltip) .Font(DetailFontInfo) ] .ValueContent() .MaxDesiredWidth(980.f) [ SNew(SPinTypeSelector, FGetPinTypeTree::CreateUObject(GetDefault<UEdGraphSchema_K2>(), &UEdGraphSchema_K2::GetVariableTypeTree)) .TargetPinType(this, &FBlueprintVarActionDetails::OnGetVarType) .OnPinTypeChanged(this, &FBlueprintVarActionDetails::OnVarTypeChanged) .IsEnabled(this, &FBlueprintVarActionDetails::GetVariableTypeChangeEnabled) .Schema(Schema) .TypeTreeFilter(ETypeTreeFilter::None) .Font(DetailFontInfo) .ToolTip(VarTypeTooltip) .CustomFilters(CustomPinTypeFilters) ] .AddCustomContextMenuAction(FUIAction( FExecuteAction::CreateRaw(this, &FBlueprintVarActionDetails::OnBrowseToVarType), FCanExecuteAction::CreateRaw(this, &FBlueprintVarActionDetails::CanBrowseToVarType) ), LOCTEXT("BrowseToType", "Browse to Type"), LOCTEXT("BrowseToTypeToolTip", "Browse to this variable type in the Content Browser."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.BrowseContent") )
465 Объявляет — TSharedPtr<SToolTip> ToolTipTooltip = IDocumentation::Get()->CreateToolTip(LOCTEXT("VarToolTipTooltip", "Extra information about this variable, shown when cursor is over it."), NULL, DocLink, TEXT("Description"));
467 Операция — Category.AddCustomRow( LOCTEXT("IsVariableToolTipLabel", "Description") ) .Visibility(TAttribute<EVisibility>(this, &FBlueprintVarActionDetails::IsTooltipEditVisible)) .NameContent() [ SNew(STextBlock) .Text( LOCTEXT("IsVariableToolTipLabel", "Description") ) .ToolTip(ToolTipTooltip) .Font( DetailFontInfo ) ] .ValueContent() .MinDesiredWidth(250.f) .MaxDesiredWidth(250.f) [ SNew(SMultiLineEditableTextBox) .Text( this, &FBlueprintVarActionDetails::OnGetTooltipText ) .ToolTipText( this, &FBlueprintVarActionDetails::OnGetTooltipText ) .OnTextCommitted( this, &FBlueprintVarActionDetails::OnTooltipTextCommitted, CachedVariableName ) .IsEnabled(IsVariableInBlueprint()) .Font( DetailFontInfo ) .ModiferKeyForNewLine(EModifierKey::Shift) ]
489 Объявляет — TSharedPtr<SToolTip> EditableTooltip = IDocumentation::Get()->CreateToolTip(LOCTEXT("VarEditableTooltip", "Whether this variable is publicly editable on instances of this Blueprint."), NULL, DocLink, TEXT("Editable"));
491 Операция — Category.AddCustomRow( LOCTEXT("IsVariableEditableLabel", "Instance Editable") ) .Visibility(TAttribute<EVisibility>(this, &FBlueprintVarActionDetails::ShowEditableCheckboxVisibility)) .NameContent() [ SNew(STextBlock) .Text( LOCTEXT("IsVariableEditableLabel", "Instance Editable") ) .ToolTip(EditableTooltip) .Font( IDetailLayoutBuilder::GetDetailFont() ) ] .ValueContent() [ SNew(SCheckBox) .IsChecked( this, &FBlueprintVarActionDetails::OnEditableCheckboxState ) .OnCheckStateChanged( this, &FBlueprintVarActionDetails::OnEditableChanged ) .IsEnabled(IsVariableInBlueprint()) .ToolTip(EditableTooltip) ]
509 Объявляет — TSharedPtr<SToolTip> ReadOnlyTooltip = IDocumentation::Get()->CreateToolTip(LOCTEXT("VarReadOnlyTooltip", "Whether this variable can be set by Blueprint nodes or if it is read-only."), NULL, DocLink, TEXT("ReadOnly"));
511 Операция — Category.AddCustomRow(LOCTEXT("IsVariableReadOnlyLabel", "Blueprint Read Only")) .Visibility(TAttribute<EVisibility>(this, &FBlueprintVarActionDetails::ShowReadOnlyCheckboxVisibility)) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("IsVariableReadOnlyLabel", "Blueprint Read Only")) .ToolTip(ReadOnlyTooltip) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FBlueprintVarActionDetails::OnReadyOnlyCheckboxState) .OnCheckStateChanged(this, &FBlueprintVarActionDetails::OnReadyOnlyChanged) .IsEnabled(IsVariableInBlueprint()) .ToolTip(ReadOnlyTooltip) ]
529 Если (BlueprintPtr && FBlueprintEditorUtils::ImplementsInterface(BlueprintPtr, true, UNotifyFieldValueChanged::StaticClass()) && !MyBlueprint.Pin()->SelectionAsDelegate())
532   Объявляет — const FText ToolTip = LOCTEXT("FieldNotifyToolTip", "Generate a field entry for the Field Notification system.");
533   Объявляет — TSharedPtr<SToolTip> FieldNotificationTooltip = IDocumentation::Get()->CreateToolTip(LOCTEXT("FieldNotifyToolTip", "Generate a field entry for the Field Notification system."), NULL, DocLink, TEXT("FieldNotify"));
535   Операция — Category.AddCustomRow(LOCTEXT("IsVariableFieldNotifyLabel", "Field Notify")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("IsVariableFieldNotifyLabel", "Field Notify")) .ToolTip(FieldNotificationTooltip) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .IsChecked(this, &FBlueprintVarActionDetails::OnFieldNotifyCheckboxState) .OnCheckStateChanged(this, &FBlueprintVarActionDetails::OnFieldNotifyChanged) .IsEnabled(IsVariableInBlueprint() && GetPropertyOwnerBlueprint() && IsABlueprintVariable(VariableProperty) && IsAUserVariable(VariableProperty)) .ToolTip(FieldNotificationTooltip) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(UE::FieldNotification::SFieldNotificationCheckList) .FieldName(CachedVariableName) .BlueprintPtr(BlueprintPtr) .Visibility(this, &FBlueprintVarActionDetails::GetFieldNotifyCheckboxListVisibility) ] ]
567 Объявляет — TSharedPtr<SToolTip> Widget3DTooltip = IDocumentation::Get()->CreateToolTip(LOCTEXT("VariableWidget3D_Tooltip", "When true, allows the user to tweak the vector variable by using a 3D transform widget in the viewport (usable when varible is public/enabled)."), NULL, DocLink, TEXT("Widget3D"));
569 Операция — Category.AddCustomRow( LOCTEXT("VariableWidget3D_Prompt", "Show 3D Widget") ) .Visibility(TAttribute<EVisibility>(this, &FBlueprintVarActionDetails::Show3DWidgetVisibility)) .NameContent() [ SNew(STextBlock) .ToolTip(Widget3DTooltip) .Text(LOCTEXT("VariableWidget3D_Prompt", "Show 3D Widget")) .Font( DetailFontInfo ) .IsEnabled(Is3DWidgetEnabled()) ] .ValueContent() [ SNew(SCheckBox) .IsChecked( this, &FBlueprintVarActionDetails::OnCreateWidgetCheckboxState ) .OnCheckStateChanged( this, &FBlueprintVarActionDetails::OnCreateWidgetChanged ) .IsEnabled(Is3DWidgetEnabled() && IsVariableInBlueprint()) .ToolTip(Widget3DTooltip) ]
588 Объявляет — TSharedPtr<SToolTip> ExposeOnSpawnTooltip = IDocumentation::Get()->CreateToolTip(LOCTEXT("VariableExposeToSpawn_Tooltip", "Should this variable be exposed as a pin when spawning this Blueprint?"), NULL, DocLink, TEXT("ExposeOnSpawn"));
590 Операция — Category.AddCustomRow( LOCTEXT("VariableExposeToSpawnLabel", "Expose on Spawn") ) .Visibility(TAttribute<EVisibility>(this, &FBlueprintVarActionDetails::ExposeOnSpawnVisibility)) .NameContent() [ SNew(STextBlock) .ToolTip(ExposeOnSpawnTooltip) .Text( LOCTEXT("VariableExposeToSpawnLabel", "Expose on Spawn") ) .Font( DetailFontInfo ) ] .ValueContent() [ SNew(SCheckBox) .IsChecked( this, &FBlueprintVarActionDetails::OnGetExposedToSpawnCheckboxState ) .OnCheckStateChanged( this, &FBlueprintVarActionDetails::OnExposedToSpawnChanged ) .IsEnabled(IsVariableInBlueprint()) .ToolTip(ExposeOnSpawnTooltip) ]
608 Объявляет — TSharedPtr<SToolTip> PrivateTooltip = IDocumentation::Get()->CreateToolTip(LOCTEXT("VariablePrivate_Tooltip", "Should this variable be private (derived blueprints cannot modify it)?"), NULL, DocLink, TEXT("Private"));
610 Операция — Category.AddCustomRow(LOCTEXT("VariablePrivate", "Private")) .Visibility(TAttribute<EVisibility>(this, &FBlueprintVarActionDetails::ExposePrivateVisibility)) .NameContent() [ SNew(STextBlock) .ToolTip(PrivateTooltip) .Text( LOCTEXT("VariablePrivate", "Private") ) .Font( DetailFontInfo ) ] .ValueContent() [ SNew(SCheckBox) .IsChecked( this, &FBlueprintVarActionDetails::OnGetPrivateCheckboxState ) .OnCheckStateChanged( this, &FBlueprintVarActionDetails::OnPrivateChanged ) .IsEnabled(IsVariableInBlueprint()) .ToolTip(PrivateTooltip) ]
628 Объявляет — TSharedPtr<SToolTip> ExposeToCinematicsTooltip = IDocumentation::Get()->CreateToolTip(LOCTEXT("VariableExposeToCinematics_Tooltip", "Should this variable be exposed for Sequencer to modify?"), NULL, DocLink, TEXT("ExposeToCinematics"));
630 Операция — Category.AddCustomRow( LOCTEXT("VariableExposeToCinematics", "Expose to Cinematics") ) .Visibility(TAttribute<EVisibility>(this, &FBlueprintVarActionDetails::ExposeToCinematicsVisibility)) .NameContent() [ SNew(STextBlock) .ToolTip(ExposeToCinematicsTooltip) .Text( LOCTEXT("VariableExposeToCinematics", "Expose to Cinematics") ) .Font( DetailFontInfo ) ] .ValueContent() [ SNew(SCheckBox) .IsChecked( this, &FBlueprintVarActionDetails::OnGetExposedToCinematicsCheckboxState ) .OnCheckStateChanged( this, &FBlueprintVarActionDetails::OnExposedToCinematicsChanged ) .IsEnabled(IsVariableInBlueprint()) .ToolTip(ExposeToCinematicsTooltip) ]
648 Объявляет — FText LocalizedTooltip;
649 Если (IsConfigCheckBoxEnabled())
652   Объявляет — FFormatNamedArguments ConfigTooltipArgs;
653   Если (UClass* OwnerClass = VariableProperty->GetOwnerClass())
655     Объявляет — const UClass* RealClass = OwnerClass->GetAuthoritativeClass();
656     Вызывает ConfigTooltipArgs.Add(TEXT("ConfigName"), FText::FromName(RealClass->ClassConfigName))
657     Вызывает ConfigTooltipArgs.Add(TEXT("ConfigSection"), FText::FromString(RealClass->GetPathName()))
659   Записывает в LocalizedTooltip значение FText::Format(LOCTEXT("VariableExposeToConfig_Tooltip", "Should this variable read its default value from a config file if it is present?\r\n\r\nThis is used for customizing variable default values and behavior between different projects and configurations.\r\n\r\nConfig file [{ConfigName}]\r\nConfig section [{ConfigSection}]"), ConfigTooltipArgs)
661 Иначе
661   Если (IsVariableInBlueprint())
664     Записывает в LocalizedTooltip значение LOCTEXT("ObjectVariableConfig_Tooltip", "Not allowed to use 'config' with object variables")
666 Объявляет — TSharedPtr<SToolTip> ExposeToConfigTooltip = IDocumentation::Get()->CreateToolTip(LocalizedTooltip, NULL, DocLink, TEXT("ExposeToConfig"));
668 Операция — Category.AddCustomRow( LOCTEXT("VariableExposeToConfig", "Config Variable"), true ) .Visibility(TAttribute<EVisibility>(this, &FBlueprintVarActionDetails::ExposeConfigVisibility)) .NameContent() [ SNew(STextBlock) .ToolTip( ExposeToConfigTooltip ) .Text( LOCTEXT("ExposeToConfigLabel", "Config Variable") ) .Font( DetailFontInfo ) ] .ValueContent() [ SNew(SCheckBox) .ToolTip( ExposeToConfigTooltip ) .IsChecked( this, &FBlueprintVarActionDetails::OnGetConfigVariableCheckboxState ) .OnCheckStateChanged( this, &FBlueprintVarActionDetails::OnSetConfigVariableState ) .IsEnabled(this, &FBlueprintVarActionDetails::IsConfigCheckBoxEnabled) ]
686 Вызывает PopulateCategories(MyBlueprint.Pin().Get(), CategorySource)
687 Объявляет — TSharedPtr<SComboButton> NewComboButton;
688 Объявляет — TSharedPtr<SListView<TSharedPtr<FText>>> NewListView;
690 Объявляет — TSharedPtr<SToolTip> CategoryTooltip = IDocumentation::Get()->CreateToolTip(LOCTEXT("EditCategoryName_Tooltip", "The category of the variable; editing this will place the variable into another category or create a new one."), NULL, DocLink, TEXT("Category"));
692 Операция — Category.AddCustomRow( LOCTEXT("CategoryLabel", "Category") ) .Visibility(GetPropertyOwnerBlueprint()? EVisibility::Visible : EVisibility::Hidden) .NameContent() [ SNew(STextBlock) .Text( LOCTEXT("CategoryLabel", "Category") ) .ToolTip(CategoryTooltip) .Font( DetailFontInfo ) ] .ValueContent() [ SAssignNew(NewComboButton, SComboButton) .ContentPadding(FMargin(0.0f, 0.0f, 5.0f, 0.0f)) .IsEnabled(this, &FBlueprintVarActionDetails::GetVariableCategoryChangeEnabled) .ToolTip(CategoryTooltip) .ButtonContent() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("NoBorder") ) .Padding(FMargin(0, 0, 5, 0)) [ SNew(SEditableTextBox) .Text(this, &FBlueprintVarActionDetails::OnGetCategoryText) .OnTextCommitted(this, &FBlueprintVarActionDetails::OnCategoryTextCommitted, CachedVariableName ) .OnVerifyTextChanged_Lambda([&](const FText& InNewText, FText& OutErrorMessage) -> bool { if (InNewText.IsEmpty()) { OutErrorMessage = LOCTEXT("CategoryEmpty", "Cannot add a category with an empty string."); return false; } if (InNewText.EqualTo(FText::FromString(GetBlueprintObj()->GetName()))) { OutErrorMessage = LOCTEXT("CategoryEqualsBlueprintName", "Cannot add a category with the same name as the blueprint."); return false; } return true; }) .ToolTip(CategoryTooltip) .SelectAllTextWhenFocused(true) .RevertTextOnEscape(true) .Font( DetailFontInfo ) ] ] .MenuContent() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .MaxHeight(400.0f) [ SAssignNew(NewListView, SListView<TSharedPtr<FText>>) .ListItemsSource(&CategorySource) .OnGenerateRow(this, &FBlueprintVarActionDetails::MakeCategoryViewWidget) .OnSelectionChanged(this, &FBlueprintVarActionDetails::OnCategorySelectionChanged) ] ] ]
751 Записывает в CategoryComboButton значение NewComboButton
752 Записывает в CategoryListView значение NewListView
754 Объявляет — TSharedPtr<SToolTip> SliderRangeTooltip = IDocumentation::Get()->CreateToolTip(LOCTEXT("SliderRange_Tooltip", "Allows setting the minimum and maximum values for the UI slider for this variable."), NULL, DocLink, TEXT("SliderRange"));
756 Объявляет — FName UIMin = TEXT("UIMin");
757 Объявляет — FName UIMax = TEXT("UIMax");
758 Операция — Category.AddCustomRow( LOCTEXT("SliderRangeLabel", "Slider Range") ) .Visibility(TAttribute<EVisibility>(this, &FBlueprintVarActionDetails::RangeVisibility)) .NameContent() [ SNew(STextBlock) .Text( LOCTEXT("SliderRangeLabel", "Slider Range") ) .ToolTip(SliderRangeTooltip) .Font( DetailFontInfo ) ] .ValueContent() [ SNew(SHorizontalBox) .ToolTip(SliderRangeTooltip) +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SEditableTextBox) .Text(this, &FBlueprintVarActionDetails::OnGetMetaKeyValue, UIMin) .OnTextCommitted(this, &FBlueprintVarActionDetails::OnMetaKeyValueChanged, UIMin) .IsEnabled(IsVariableInBlueprint()) .Font( DetailFontInfo ) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew( STextBlock ) .Text( LOCTEXT("Min .. Max Separator", " .. ") ) .Font(DetailFontInfo) ] +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SEditableTextBox) .Text(this, &FBlueprintVarActionDetails::OnGetMetaKeyValue, UIMax) .OnTextCommitted(this, &FBlueprintVarActionDetails::OnMetaKeyValueChanged, UIMax) .IsEnabled(IsVariableInBlueprint()) .Font( DetailFontInfo ) ] ]
798 Объявляет — TSharedPtr<SToolTip> ValueRangeTooltip = IDocumentation::Get()->CreateToolTip(LOCTEXT("ValueRangeLabel_Tooltip", "The range of values allowed by this variable. Values outside of this will be clamped to the range."), NULL, DocLink, TEXT("ValueRange"));
800 Объявляет — FName ClampMin = TEXT("ClampMin");
801 Объявляет — FName ClampMax = TEXT("ClampMax");
802 Операция — Category.AddCustomRow(LOCTEXT("ValueRangeLabel", "Value Range")) .Visibility(TAttribute<EVisibility>(this, &FBlueprintVarActionDetails::RangeVisibility)) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("ValueRangeLabel", "Value Range")) .ToolTipText(LOCTEXT("ValueRangeLabel_Tooltip", "The range of values allowed by this variable. Values outside of this will be clamped to the range.")) .ToolTip(ValueRangeTooltip) .Font(DetailFontInfo) ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) [ SNew(SEditableTextBox) .Text(this, &FBlueprintVarActionDetails::OnGetMetaKeyValue, ClampMin) .OnTextCommitted(this, &FBlueprintVarActionDetails::OnMetaKeyValueChanged, ClampMin) .IsEnabled(IsVariableInBlueprint()) .Font(DetailFontInfo) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("Min .. Max Separator", " .. ")) .Font(DetailFontInfo) ] + SHorizontalBox::Slot() .FillWidth(1) [ SNew(SEditableTextBox) .Text(this, &FBlueprintVarActionDetails::OnGetMetaKeyValue, ClampMax) .OnTextCommitted(this, &FBlueprintVarActionDetails::OnMetaKeyValueChanged, ClampMax) .IsEnabled(IsVariableInBlueprint()) .Font(DetailFontInfo) ] ]
842 Объявляет — TSharedPtr<SToolTip> UnitsTooltip = IDocumentation::Get()->CreateToolTip(LOCTEXT("VarUnitsTooltip", "Units of this variable."), NULL, DocLink, TEXT("Units"));
844 Вызывает UnitsOptions.Empty()
845 Вызывает UnitsOptions.Add(MakeShareable(new FString("None")))
846 Перебор — for (const TCHAR* UnitsName : FUnitConversion::GetSupportedUnits())
848   Вызывает UnitsOptions.Add(MakeShareable(new FString(UnitsName)))
851 Операция — Category.AddCustomRow(LOCTEXT("VariableUnitsLabel", "Units")) .Visibility(TAttribute<EVisibility>(this, &FBlueprintVarActionDetails::GetVariableUnitsVisibility)) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("VariableUnitsLabel", "Units")) .ToolTip(UnitsTooltip) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(STextComboBox) .OptionsSource( &UnitsOptions ) .InitiallySelectedItem(GetVariableUnits()) .OnSelectionChanged( this, &FBlueprintVarActionDetails::OnVariableUnitsChanged ) .ToolTip(UnitsTooltip) .Font( DetailFontInfo ) ]
870 Объявляет — TSharedPtr<SToolTip> BitmaskTooltip = IDocumentation::Get()->CreateToolTip(LOCTEXT("VarBitmaskTooltip", "Whether or not to treat this variable as a bitmask."), nullptr, DocLink, TEXT("Bitmask"));
872 Операция — Category.AddCustomRow(LOCTEXT("IsVariableBitmaskLabel", "Bitmask")) .Visibility(TAttribute<EVisibility>(this, &FBlueprintVarActionDetails::BitmaskVisibility)) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("IsVariableBitmaskLabel", "Bitmask")) .ToolTip(BitmaskTooltip) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FBlueprintVarActionDetails::OnBitmaskCheckboxState) .OnCheckStateChanged(this, &FBlueprintVarActionDetails::OnBitmaskChanged) .IsEnabled(IsVariableInBlueprint()) .ToolTip(BitmaskTooltip) ]
890 Вызывает BitmaskEnumTypePaths.Empty()
891 Вызывает BitmaskEnumTypePaths.Add(MakeShareable(new FTopLevelAssetPath()))
892 Цикл — for (TObjectIterator<UEnum> EnumIt; EnumIt; ++EnumIt)
894   Объявляет — UEnum* CurrentEnum = *EnumIt;
895   Если (UEdGraphSchema_K2::IsAllowableBlueprintVariableType(CurrentEnum) && CurrentEnum->HasMetaData(TEXT("Bitflags")))
897     Вызывает BitmaskEnumTypePaths.Add(MakeShareable(new FTopLevelAssetPath(CurrentEnum->GetPackage()->GetFName(), CurrentEnum->GetFName())))
901 Объявляет — TSharedPtr<SToolTip> BitmaskEnumTooltip = IDocumentation::Get()->CreateToolTip(LOCTEXT("VarBitmaskEnumTooltip", "If this is a bitmask, choose an optional enumeration type for the flags. Note that changing this will also reset the default value."), nullptr, DocLink, TEXT("Bitmask Flags"));
903 Операция — Category.AddCustomRow(LOCTEXT("BitmaskEnumLabel", "Bitmask Enum")) .Visibility(TAttribute<EVisibility>(this, &FBlueprintVarActionDetails::BitmaskVisibility)) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("BitmaskEnumLabel", "Bitmask Enum")) .ToolTip(BitmaskEnumTooltip) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SComboBox<TSharedPtr<FTopLevelAssetPath>>) .OptionsSource(&BitmaskEnumTypePaths) .InitiallySelectedItem(GetBitmaskEnumTypePath()) .OnSelectionChanged(this, &FBlueprintVarActionDetails::OnBitmaskEnumTypeChanged) .OnGenerateWidget(this, &FBlueprintVarActionDetails::GenerateBitmaskEnumTypeWidget) .IsEnabled(IsVariableInBlueprint() && OnBitmaskCheckboxState() == ECheckBoxState::Checked) [ SNew(STextBlock) .Text(this, &FBlueprintVarActionDetails::GetBitmaskEnumTypeName) ] ]
926 Вызывает ReplicationOptions.Empty()
927 Вызывает ReplicationOptions.Add(MakeShareable(new FString("None")))
928 Вызывает ReplicationOptions.Add(MakeShareable(new FString("Replicated")))
929 Вызывает ReplicationOptions.Add(MakeShareable(new FString("RepNotify")))
931 Объявляет — TSharedPtr<SToolTip> ReplicationTooltip = IDocumentation::Get()->CreateToolTip( TAttribute<FText>::Create( TAttribute<FText>::FGetter::CreateRaw( this, &FBlueprintVarActionDetails::ReplicationTooltip ) ), NULL, DocLink, TEXT("Replication"));
933 Операция — Category.AddCustomRow( LOCTEXT("VariableReplicationLabel", "Replication") ) .Visibility(TAttribute<EVisibility>(this, &FBlueprintVarActionDetails::ReplicationVisibility)) .NameContent() [ SNew(STextBlock) .ToolTip(ReplicationTooltip) .Text( LOCTEXT("VariableReplicationLabel", "Replication") ) .Font( DetailFontInfo ) ] .ValueContent() [ SNew(STextComboBox) .OptionsSource( &ReplicationOptions ) .InitiallySelectedItem(GetVariableReplicationType()) .OnSelectionChanged( this, &FBlueprintVarActionDetails::OnChangeReplication ) .IsEnabled(this, &FBlueprintVarActionDetails::ReplicationEnabled) .ToolTip(ReplicationTooltip) ]
952 Вызывает ReplicationConditionEnumTypeNames.Empty()
953 Объявляет — UEnum* Enum = StaticEnum<ELifetimeCondition>();
954 Вызывает check(Enum)
956 Цикл — for (int32 i = 0; i < Enum->NumEnums(); i++)
958   Если (!Enum->HasMetaData(TEXT("Hidden"), i))
960     Вызывает ReplicationConditionEnumTypeNames.Add(MakeShareable(new FString(Enum->GetDisplayNameTextByIndex(i).ToString())))
964 Операция — Category.AddCustomRow(LOCTEXT("VariableReplicationConditionsLabel", "Replication Condition")) .Visibility(TAttribute<EVisibility>(this, &FBlueprintVarActionDetails::ReplicationVisibility)) .NameContent() [ SNew(STextBlock) .ToolTip(ReplicationTooltip) .Text(LOCTEXT("VariableReplicationConditionsLabel", "Replication Condition")) .Font(DetailFontInfo) ] .ValueContent() [ SNew(STextComboBox) .OptionsSource(&ReplicationConditionEnumTypeNames) .InitiallySelectedItem(GetVariableReplicationCondition()) .OnSelectionChanged(this, &FBlueprintVarActionDetails::OnChangeReplicationCondition) .IsEnabled(this, &FBlueprintVarActionDetails::ReplicationConditionEnabled) ]
983 Объявляет — UBlueprint* BlueprintObj = GetBlueprintObj();
986 Если ( FBlueprintEditorUtils::DoesSupportEventGraphs(BlueprintObj) )
988   Если (FObjectProperty* ComponentProperty = CastField<FObjectProperty>(VariableProperty))
990     Вызывает AddEventsCategory(DetailLayout, ComponentProperty->GetFName(), ComponentProperty->PropertyClass)
995 Если ((BlueprintObj != nullptr) && (BlueprintObj->GeneratedClass != nullptr))
997   Объявляет — bool bVariableRenamed = false;
998   Если (VariableProperty != nullptr && IsVariableInBlueprint())
1001     Если (PropertyOwnerBlueprint.IsValid() && VariableProperty)
1003       Объявляет — UBlueprint* PropertyBlueprint = PropertyOwnerBlueprint.Get();
1004       Объявляет — const int32 VarIndex = FBlueprintEditorUtils::FindNewVariableIndex(PropertyBlueprint, CachedVariableName);
1005       Если (VarIndex != INDEX_NONE)
1007         Объявляет — const FGuid VarGuid = PropertyBlueprint->NewVariables[VarIndex].VarGuid;
1008         Если (UBlueprintGeneratedClass* AuthoritiveBPGC = Cast<UBlueprintGeneratedClass>(PropertyBlueprint->GeneratedClass))
1010           Если (const FName* OldName = AuthoritiveBPGC->PropertyGuids.FindKey(VarGuid))
1012             Записывает в bVariableRenamed значение CachedVariableName != *OldName
1017     Объявляет — const FProperty* OriginalProperty = nullptr;
1019     Если (!IsALocalVariable(VariableProperty))
1021       Записывает в OriginalProperty значение FindFProperty<FProperty>(BlueprintObj->GeneratedClass, VariableProperty->GetFName())
1023     Иначе
1025       Записывает в OriginalProperty значение VariableProperty
1028     Если (OriginalProperty == nullptr || bVariableRenamed)
1031       Записывает в VariableProperty значение nullptr
1033     Иначе
1033       Если (const FStructProperty* StructProperty = CastField<const FStructProperty>(OriginalProperty))
1036         Объявляет — const UUserDefinedStruct* BGStruct = Cast<const UUserDefinedStruct>(StructProperty->Struct);
1037         Если (BGStruct && (EUserDefinedStructureStatus::UDSS_UpToDate != BGStruct->Status))
1039           Записывает в VariableProperty значение nullptr
1045   Объявляет — UClass* VariableClass = (VariableProperty ? VariableProperty->GetTypedOwner<UClass>() : nullptr);
1047   Объявляет — FText ErrorMessage;
1048   Объявляет — IDetailCategoryBuilder& DefaultValueCategory = DetailLayout.EditCategory(TEXT("DefaultValueCategory"), LOCTEXT("DefaultValueCategoryHeading", "Default Value"));
1050   Если (VariableProperty == nullptr)
1052     Если (BlueprintObj->Status != BS_UpToDate)
1054       Записывает в ErrorMessage значение LOCTEXT("VariableMissing_DirtyBlueprint", "Please compile the blueprint")
1056     Иначе
1058       Записывает в ErrorMessage значение LOCTEXT("VariableMissing_CleanBlueprint", "Failed to find variable property")
1063   Если (!ErrorMessage.IsEmpty())
1065     Операция — DefaultValueCategory.AddCustomRow( ErrorMessage ) .WholeRowWidget .VAlign(VAlign_Center) [ SNew(STextBlock) .ToolTipText(ErrorMessage) .Text(ErrorMessage) .Font(DetailFontInfo) ]
1075   Иначе
1077     Объявляет — TSharedPtr<IDetailsView> DetailsView;
1078     Если (BlueprintEditor.IsValid())
1080       Записывает в DetailsView значение BlueprintEditor.Pin()->GetInspector()->GetPropertyView()
1083     Если (IsALocalVariable(VariableProperty))
1085       Объявляет — UFunction* StructScope = VariableProperty->GetOwner<UFunction>();
1086       Вызывает check(StructScope)
1088       Объявляет — UEdGraph* Graph = FBlueprintEditorUtils::FindScopeGraph(GetBlueprintObj(), (UFunction*)StructScope);
1091       Объявляет — TArray<UK2Node_FunctionEntry*> EntryNodes;
1092       Вызывает Graph->GetNodesOfClass(EntryNodes)
1095       Вызывает check(EntryNodes.Num() > 0)
1097       Объявляет — UK2Node_FunctionEntry* FuncEntry = EntryNodes[0];
1099       Объявляет — TSharedPtr<FStructOnScope> StructData = MakeShareable(new FStructOnScope((UFunction*)StructScope));
1100       Вызывает StructData->SetPackage(BlueprintObj->GetPackage())
1102       Перебор — for (const FBPVariableDescription& LocalVar : FuncEntry->LocalVariables)
1104         Если (LocalVar.VarName == VariableProperty->GetFName())
1107           Если (!LocalVar.DefaultValue.IsEmpty())
1109             Вызывает FBlueprintEditorUtils::PropertyValueFromString(VariableProperty, LocalVar.DefaultValue, StructData->GetStructMemory())
1111           Выходит из ближайшего цикла или switch — break;
1115       Если (DetailsView.IsValid())
1117         Объявляет — TWeakObjectPtr<UK2Node_EditablePinBase> EntryNode = FuncEntry;
1118         Вызывает DetailsView->OnFinishedChangingProperties().AddSP(this, &FBlueprintVarActionDetails::OnFinishedChangingLocalVariable, StructData, EntryNode)
1121       Объявляет — IDetailPropertyRow* Row = DefaultValueCategory.AddExternalStructureProperty(StructData, VariableProperty->GetFName());
1123     Иначе
1125       Объявляет — UBlueprint* CurrPropertyOwnerBlueprint = IsVariableInheritedByBlueprint() ? GetBlueprintObj() : GetPropertyOwnerBlueprint();
1126       Объявляет — UObject* TargetBlueprintDefaultObject = nullptr;
1127       Если (CurrPropertyOwnerBlueprint && CurrPropertyOwnerBlueprint->GeneratedClass)
1129         Записывает в TargetBlueprintDefaultObject значение CurrPropertyOwnerBlueprint->GeneratedClass->GetDefaultObject()
1131       Иначе
1131         Если (UBlueprint* PropertyOwnerBP = GetPropertyOwnerBlueprint())
1133           Записывает в TargetBlueprintDefaultObject значение PropertyOwnerBP->GeneratedClass->GetDefaultObject()
1135         Иначе
1135           Если (CachedVariableProperty.IsValid())
1138             Объявляет — UClass* OwnerClass = CachedVariableProperty->GetOwnerClass();
1139             Записывает в TargetBlueprintDefaultObject значение OwnerClass ? OwnerClass->GetDefaultObject() : nullptr
1142       Если (TargetBlueprintDefaultObject != nullptr)
1145         Объявляет — TArray<UObject*> ObjectList;
1146         Вызывает ObjectList.Add(TargetBlueprintDefaultObject)
1147         Объявляет — IDetailPropertyRow* Row = DefaultValueCategory.AddExternalObjectProperty(ObjectList, VariableProperty->GetFName());
1148         Если (Row != nullptr)
1150           Вызывает Row->IsEnabled(IsVariableInheritedByBlueprint())
1153         Если (DetailsView.IsValid())
1155           Вызывает DetailsView->OnFinishedChangingProperties().AddSP(this, &FBlueprintVarActionDetails::OnFinishedChangingVariable)
1161   Объявляет — TSharedPtr<SToolTip> TransientTooltip = IDocumentation::Get()->CreateToolTip(LOCTEXT("VariableTransient_Tooltip", "Should this variable not serialize and be zero-filled at load?"), NULL, DocLink, TEXT("Transient"));
1163   Операция — Category.AddCustomRow(LOCTEXT("VariableTransient", "Transient"), true) .Visibility(TAttribute<EVisibility>(this, &FBlueprintVarActionDetails::GetTransientVisibility)) .NameContent() [ SNew(STextBlock) .ToolTip(TransientTooltip) .Text( LOCTEXT("VariableTransient", "Transient") ) .Font( DetailFontInfo ) ] .ValueContent() [ SNew(SCheckBox) .IsChecked( this, &FBlueprintVarActionDetails::OnGetTransientCheckboxState ) .OnCheckStateChanged( this, &FBlueprintVarActionDetails::OnTransientChanged ) .IsEnabled(IsVariableInBlueprint()) .ToolTip(TransientTooltip) ]
1181   Объявляет — TSharedPtr<SToolTip> SaveGameTooltip = IDocumentation::Get()->CreateToolTip(LOCTEXT("VariableSaveGame_Tooltip", "Should this variable be serialized for saved games?"), NULL, DocLink, TEXT("SaveGame"));
1183   Операция — Category.AddCustomRow(LOCTEXT("VariableSaveGame", "SaveGame"), true) .Visibility(TAttribute<EVisibility>(this, &FBlueprintVarActionDetails::GetSaveGameVisibility)) .NameContent() [ SNew(STextBlock) .ToolTip(SaveGameTooltip) .Text( LOCTEXT("VariableSaveGame", "SaveGame") ) .Font( DetailFontInfo ) ] .ValueContent() [ SNew(SCheckBox) .IsChecked( this, &FBlueprintVarActionDetails::OnGetSaveGameCheckboxState ) .OnCheckStateChanged( this, &FBlueprintVarActionDetails::OnSaveGameChanged ) .IsEnabled(IsVariableInBlueprint()) .ToolTip(SaveGameTooltip) ]
1201   Объявляет — TSharedPtr<SToolTip> AdvancedDisplayTooltip = IDocumentation::Get()->CreateToolTip(LOCTEXT("VariableAdvancedDisplay_Tooltip", "Hide this variable in Class Defaults windows by default"), NULL, DocLink, TEXT("AdvancedDisplay"));
1203   Операция — Category.AddCustomRow(LOCTEXT("VariableAdvancedDisplay", "Advanced Display"), true) .Visibility(TAttribute<EVisibility>(this, &FBlueprintVarActionDetails::GetAdvancedDisplayVisibility)) .NameContent() [ SNew(STextBlock) .ToolTip(AdvancedDisplayTooltip) .Text(LOCTEXT("VariableAdvancedDisplay", "Advanced Display")) .Font(DetailFontInfo) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FBlueprintVarActionDetails::OnGetAdvancedDisplayCheckboxState) .OnCheckStateChanged(this, &FBlueprintVarActionDetails::OnAdvancedDisplayChanged) .IsEnabled(IsVariableInBlueprint()) .ToolTip(AdvancedDisplayTooltip) ]
1221   Объявляет — TSharedPtr<SToolTip> MultilineTooltip = IDocumentation::Get()->CreateToolTip(LOCTEXT("VariableMultilineTooltip_Tooltip", "Allow the value of this variable to have newlines (use Shift+Enter to add one while editing)"), NULL, DocLink, TEXT("Multiline"));
1223   Операция — Category.AddCustomRow(LOCTEXT("VariableMultilineTooltip", "Multi line"), true) .Visibility(TAttribute<EVisibility>(this, &FBlueprintVarActionDetails::GetMultilineVisibility)) .NameContent() [ SNew(STextBlock) .ToolTip(MultilineTooltip) .Text(LOCTEXT("VariableMultiline", "Multi line")) .Font(DetailFontInfo) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FBlueprintVarActionDetails::OnGetMultilineCheckboxState) .OnCheckStateChanged(this, &FBlueprintVarActionDetails::OnMultilineChanged) .IsEnabled(IsVariableInBlueprint()) .ToolTip(MultilineTooltip) ]
1241   Объявляет — TSharedPtr<SToolTip> DeprecatedTooltip = IDocumentation::Get()->CreateToolTip(LOCTEXT("VariableDeprecated_Tooltip", "Deprecate usage of this variable. Any nodes that reference it will produce a compiler warning indicating that it should be removed or replaced."), nullptr, DocLink, TEXT("Deprecated"));
1243   Операция — Category.AddCustomRow(LOCTEXT("VariableDeprecated", "Deprecated"), true) .Visibility(TAttribute<EVisibility>(this, &FBlueprintVarActionDetails::GetDeprecatedVisibility)) .NameContent() [ SNew(STextBlock) .ToolTip(DeprecatedTooltip) .Text(LOCTEXT("VariableDeprecated", "Deprecated")) .Font(DetailFontInfo) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FBlueprintVarActionDetails::OnGetDeprecatedCheckboxState) .OnCheckStateChanged(this, &FBlueprintVarActionDetails::OnDeprecatedChanged) .IsEnabled(IsVariableInBlueprint()) .ToolTip(DeprecatedTooltip) ]
1261   Объявляет — TSharedPtr<SToolTip> DeprecationMessageTooltip = IDocumentation::Get()->CreateToolTip(LOCTEXT("VariableDeprecationMessage_Tooltip", "Optional message to include with the deprecation compiler warning. For example: \'X is no longer being used. Please replace with Y.\'"), nullptr, DocLink, TEXT("DeprecationMessage"));
1263   Операция — Category.AddCustomRow(LOCTEXT("VariableDeprecationMessageLabel", "Deprecation Message"), true) .Visibility(TAttribute<EVisibility>(this, &FBlueprintVarActionDetails::GetDeprecatedVisibility)) .IsEnabled(TAttribute<bool>(this, &FBlueprintVarActionDetails::IsVariableDeprecated)) .NameContent() [ SNew(STextBlock) .ToolTip(DeprecationMessageTooltip) .Text(LOCTEXT("VariableDeprecationMessageLabel", "Deprecation Message")) .Font(DetailFontInfo) ] .ValueContent() [ SNew(SEditableTextBox) .Text(this, &FBlueprintVarActionDetails::GetDeprecationMessageText) .OnTextCommitted(this, &FBlueprintVarActionDetails::OnDeprecationMessageTextCommitted, CachedVariableName) .IsEnabled(IsVariableInBlueprint()) .ToolTipText(this, &FBlueprintVarActionDetails::GetDeprecationMessageText) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
1283   Вызывает CollectDropDownOptions()
1285   Объявляет — TSharedPtr<SToolTip> GetOptionsTooltip = IDocumentation::Get()->CreateToolTip( LOCTEXT( "VariableGetOptions_Tooltip", "The name of the function which will populate a list of options the user can select from for the value of this variable." ), nullptr, DocLink, TEXT("GetOptions") );
1293   Объявляет — TSharedPtr<SToolTip> GetOptionsInputTooltip = IDocumentation::Get()->CreateToolTip( LOCTEXT( "VariableGetOptions_InputTooltip", "List of functions that return an array of names or strings.\n" "You can also enter the name of a global static function, in the form of 'ClassName.FunctionName'." ), nullptr, DocLink, TEXT("GetOptions") );
1302   Операция — Category.AddCustomRow(LOCTEXT("VariableGetOptions", "Drop-down Options"), true) .Visibility(TAttribute<EVisibility>(this, &FBlueprintVarActionDetails::GetDropDownOptionsVisibility)) .NameContent() [ SNew(STextBlock) .ToolTip(GetOptionsTooltip) .Text(LOCTEXT("VariableGetOptions", "Drop-down Options")) .Font(DetailFontInfo) ] .ValueContent() [ SNew(SSearchableComboBox) .ToolTip(GetOptionsInputTooltip) .OptionsSource(&DropDownFunctionOptions) .OnGenerateWidget(this, &FBlueprintVarActionDetails::GenerateDropDownOptionWidget) .OnSelectionChanged(this, &FBlueprintVarActionDetails::OnDropDownOptionSelectionChanged) .Content() [ SNew(SEditableTextBox) .ToolTip(GetOptionsInputTooltip) .SelectAllTextWhenFocused(true) .RevertTextOnEscape(true) .Font(DetailFontInfo) .Text(this, &FBlueprintVarActionDetails::GetDropDownOptionDisplayText) .OnTextCommitted(this, &FBlueprintVarActionDetails::OnDropDownOptionTextChanged) ] ]
1330   Объявляет — TSharedPtr<SToolTip> PropertyFlagsTooltip = IDocumentation::Get()->CreateToolTip(LOCTEXT("DefinedPropertyFlags_Tooltip", "List of defined flags for this property"), NULL, DocLink, TEXT("PropertyFlags"));
1332   Операция — Category.AddCustomRow(LOCTEXT("DefinedPropertyFlags", "Defined Property Flags"), true) .WholeRowWidget .VAlign(VAlign_Center) [ SNew(STextBlock) .ToolTip(PropertyFlagsTooltip) .Text( LOCTEXT("DefinedPropertyFlags", "Defined Property Flags") ) .Font( IDetailLayoutBuilder::GetDetailFontBold() ) ]
1342   Операция — Category.AddCustomRow(FText::GetEmpty(), true) .WholeRowWidget [ SAssignNew(PropertyFlagWidget, SListView< TSharedPtr< FString > >) .OnGenerateRow(this, &FBlueprintVarActionDetails::OnGenerateWidgetForPropertyList) .ListItemsSource(&PropertyFlags) .SelectionMode(ESelectionMode::None) .ScrollbarVisibility(EVisibility::Collapsed) .ToolTip(PropertyFlagsTooltip) ]
1353   Вызывает RefreshPropertyFlags()
1357 Объявляет — FBlueprintEditorModule& BlueprintEditorModule = FModuleManager::GetModuleChecked<FBlueprintEditorModule>("Kismet");
1358 Объявляет — TArray<TSharedPtr<IDetailCustomization>> Customizations = BlueprintEditorModule.CustomizeVariable(CachedVariableProperty->GetClass(), BlueprintEditor.Pin());
1359 Вызывает ExternalDetailCustomizations.Append(Customizations)
1360 Перебор — for (TSharedPtr<IDetailCustomization> ExternalDetailCustomization : ExternalDetailCustomizations)
1362   Вызывает ExternalDetailCustomization->CustomizeDetails(DetailLayout)
```

<a id="sym-1042159"></a>

## FBlueprintVarActionDetails::CustomizeDetails::__anon967bf1260102

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 396 · function

```
bool FBlueprintVarActionDetails::CustomizeDetails::__anon967bf1260102(const FText& InNewText, FText& OutErrorMessage)
```

Лямбда AST · строки 396–413

```
395 Захват лямбды — [this, NameValidator]
397 Если (NameValidator.IsValid())
399   Объявляет — EValidatorResult ValidatorResult = NameValidator->IsValid(InNewText.ToString());
400   Выбор ветви — switch (ValidatorResult)
402     Ветка EValidatorResult::Ok
403     Ветка EValidatorResult::ExistingName
405       Возвращает true
406     Ветка default
407       Записывает в OutErrorMessage значение INameValidatorInterface::GetErrorText(InNewText.ToString(), ValidatorResult)
408       Возвращает false
412 Возвращает true
```

<a id="sym-1042160"></a>

## FBlueprintVarActionDetails::CustomizeDetails::__anon967bf1260202

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 717 · function

```
bool FBlueprintVarActionDetails::CustomizeDetails::__anon967bf1260202(const FText& InNewText, FText& OutErrorMessage)
```

Лямбда AST · строки 717–729

```
716 Захват лямбды — [&]
718 Если (InNewText.IsEmpty())
720   Записывает в OutErrorMessage значение LOCTEXT("CategoryEmpty", "Cannot add a category with an empty string.")
721   Возвращает false
723 Если (InNewText.EqualTo(FText::FromString(GetBlueprintObj()->GetName())))
725   Записывает в OutErrorMessage значение LOCTEXT("CategoryEqualsBlueprintName", "Cannot add a category with the same name as the blueprint.")
726   Возвращает false
728 Возвращает true
```

<a id="sym-1042161"></a>

## FBlueprintVarActionDetails::RefreshPropertyFlags

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 1368 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void FBlueprintVarActionDetails::RefreshPropertyFlags()
```

AST · строки 1368–1381

```
1370 Объявляет — FProperty* VariableProperty = CachedVariableProperty.Get();
1371 Если (VariableProperty)
1373   Вызывает PropertyFlags.Empty()
1374   Перебор — for( const TCHAR* PropertyFlag : ParsePropertyFlags(VariableProperty->PropertyFlags) )
1376     Вызывает PropertyFlags.Add(MakeShareable<FString>(new FString(PropertyFlag)))
1379   Вызывает PropertyFlagWidget.Pin()->RequestListRefresh()
```

<a id="sym-1042162"></a>

## FBlueprintVarActionDetails::OnGenerateWidgetForPropertyList

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 1383 · function

```
TSharedRef<ITableRow> FBlueprintVarActionDetails::OnGenerateWidgetForPropertyList(TSharedPtr<FString> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1383–1404

```
1385 Возвращает SNew(STableRow< TSharedPtr< FString > >, OwnerTable) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(STextBlock) .Text(FText::FromString(*Item.Get())) .ToolTipText(FText::FromString(*Item.Get())) .Font( IDetailLayoutBuilder::GetDetailFont() ) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .IsChecked(ECheckBoxState::Checked) .IsEnabled(false) ] ]
```

<a id="sym-1042163"></a>

## FBlueprintVarActionDetails::IsAUserVariable

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 1406 · function

```
bool FBlueprintVarActionDetails::IsAUserVariable(FProperty * VariableProperty) const
```

AST · строки 1406–1415

```
1408 Объявляет — FObjectProperty* VariableObjProp = VariableProperty ? CastField<FObjectProperty>(VariableProperty) : NULL;
1410 Если (VariableObjProp != NULL && VariableObjProp->PropertyClass != NULL)
1412   Возвращает FBlueprintEditorUtils::IsVariableCreatedByBlueprint(GetBlueprintObj(), VariableObjProp)
1414 Возвращает true
```

<a id="sym-1042164"></a>

## FBlueprintVarActionDetails::IsASCSVariable

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 1417 · function

```
bool FBlueprintVarActionDetails::IsASCSVariable(FProperty * VariableProperty) const
```

AST · строки 1417–1425

```
1419 Объявляет — FObjectProperty* VariableObjProp = VariableProperty ? CastField<FObjectProperty>(VariableProperty) : NULL;
1420 Если (VariableObjProp != NULL && VariableObjProp->PropertyClass != NULL)
1422   Возвращает (!IsAUserVariable(VariableProperty) && VariableObjProp->PropertyClass->IsChildOf(UActorComponent::StaticClass()))
1424 Возвращает false
```

<a id="sym-1042165"></a>

## FBlueprintVarActionDetails::IsABlueprintVariable

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 1427 · function

```
bool FBlueprintVarActionDetails::IsABlueprintVariable(FProperty * VariableProperty) const
```

AST · строки 1427–1435

```
1429 Объявляет — UClass* VarSourceClass = VariableProperty ? VariableProperty->GetOwner<UClass>() : NULL;
1430 Если (VarSourceClass)
1432   Возвращает (VarSourceClass->ClassGeneratedBy != NULL)
1434 Возвращает false
```

<a id="sym-1042166"></a>

## FBlueprintVarActionDetails::IsALocalVariable

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 1437 · function

```
bool FBlueprintVarActionDetails::IsALocalVariable(FProperty * VariableProperty) const
```

AST · строки 1437–1440

```
1439 Возвращает VariableProperty && (VariableProperty->GetOwner<UFunction>() != NULL)
```

<a id="sym-1042167"></a>

## FBlueprintVarActionDetails::GetLocalVariableScope

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 1442 · function

```
UStruct * FBlueprintVarActionDetails::GetLocalVariableScope(FProperty * VariableProperty) const
```

AST · строки 1442–1450

```
1444 Если (IsALocalVariable(VariableProperty))
1446   Возвращает VariableProperty->GetOwner<UFunction>()
1449 Возвращает NULL
```

<a id="sym-1042168"></a>

## FBlueprintVarActionDetails::GetVariableNameChangeEnabled

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 1452 · function

```
bool FBlueprintVarActionDetails::GetVariableNameChangeEnabled() const
```

AST · строки 1452–1484

```
1454 Объявляет — bool bIsReadOnly = true;
1456 Объявляет — UBlueprint* BlueprintObj = GetBlueprintObj();
1457 Вызывает check(BlueprintObj != nullptr)
1459 Объявляет — FProperty* VariableProperty = CachedVariableProperty.Get();
1460 Если (VariableProperty != nullptr && IsVariableInBlueprint())
1462   Если (FBlueprintEditorUtils::FindNewVariableIndex(BlueprintObj, CachedVariableName) != INDEX_NONE)
1464     Записывает в bIsReadOnly значение false
1466   Иначе
1466     Если (BlueprintObj->FindTimelineTemplateByVariableName(CachedVariableName))
1468       Записывает в bIsReadOnly значение false
1470     Иначе
1470       Если (IsASCSVariable(VariableProperty) && BlueprintObj->SimpleConstructionScript != nullptr)
1472         Если (USCS_Node* Node = BlueprintObj->SimpleConstructionScript->FindSCSNode(CachedVariableName))
1474           Записывает в bIsReadOnly значение !FComponentEditorUtils::IsValidVariableNameString(Node->ComponentTemplate, Node->GetVariableName().ToString())
1477       Иначе
1477         Если (IsALocalVariable(VariableProperty))
1479           Записывает в bIsReadOnly значение false
1483 Возвращает bIsReadOnly
```

<a id="sym-1042169"></a>

## FBlueprintVarActionDetails::OnGetVarName

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 1486 · function

```
FText FBlueprintVarActionDetails::OnGetVarName() const
```

Возвращает результат FText::FromName с аргументами CachedVariableName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1486–1489

```
1488 Возвращает FText::FromName(CachedVariableName)
```

<a id="sym-1042170"></a>

## FBlueprintVarActionDetails::OnVarNameChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 1491 · function

```
void FBlueprintVarActionDetails::OnVarNameChanged(const FText & InNewText)
```

AST · строки 1491–1535

```
1493 Записывает в bIsVarNameInvalid значение true
1495 Объявляет — UBlueprint* BlueprintObj = GetBlueprintObj();
1496 Вызывает check(BlueprintObj != nullptr)
1498 Объявляет — FProperty* VariableProperty = CachedVariableProperty.Get();
1499 Если (VariableProperty && IsASCSVariable(VariableProperty) && BlueprintObj->SimpleConstructionScript != nullptr)
1501   Перебор — for (USCS_Node* Node : BlueprintObj->SimpleConstructionScript->GetAllNodes())
1503     Если (Node && Node->GetVariableName() == CachedVariableName && !FComponentEditorUtils::IsValidVariableNameString(Node->ComponentTemplate, InNewText.ToString()))
1505       Вызывает VarNameEditableTextBox->SetError(LOCTEXT("ComponentVariableRenameFailed_NotValid", "This name is reserved for engine use."))
1506       Завершает вызов без значения
1511 Объявляет — TSharedPtr<INameValidatorInterface> NameValidator = MakeShareable(new FKismetNameValidator(BlueprintObj, CachedVariableName, GetLocalVariableScope(VariableProperty)));
1513 Объявляет — EValidatorResult ValidatorResult = NameValidator->IsValid(InNewText.ToString());
1514 Если (ValidatorResult == EValidatorResult::AlreadyInUse)
1516   Вызывает VarNameEditableTextBox->SetError(FText::Format(LOCTEXT("RenameFailed_InUse", "{0} is in use by another variable or function!"), InNewText))
1518 Иначе
1518   Если (ValidatorResult == EValidatorResult::EmptyName)
1520     Вызывает VarNameEditableTextBox->SetError(LOCTEXT("RenameFailed_LeftBlank", "Names cannot be left blank!"))
1522   Иначе
1522     Если (ValidatorResult == EValidatorResult::TooLong)
1524       Вызывает VarNameEditableTextBox->SetError(FText::Format( LOCTEXT("RenameFailed_NameTooLong", "Names must have fewer than {0} characters!"), FText::AsNumber( FKismetNameValidator::GetMaximumNameLength())))
1526     Иначе
1526       Если (ValidatorResult == EValidatorResult::LocallyInUse)
1528         Вызывает VarNameEditableTextBox->SetError(LOCTEXT("ConflictsWithProperty", "Conflicts with another local variable or function parameter!"))
1530       Иначе
1532         Записывает в bIsVarNameInvalid значение false
1533         Вызывает VarNameEditableTextBox->SetError(FText::GetEmpty())
```

<a id="sym-1042171"></a>

## FBlueprintVarActionDetails::OnVarNameCommitted

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 1537 · function

```
void FBlueprintVarActionDetails::OnVarNameCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

AST · строки 1537–1580

```
1539 Если (InTextCommit != ETextCommit::OnCleared && !bIsVarNameInvalid)
1541   Объявляет — const FScopedTransaction Transaction( LOCTEXT( "RenameVariable", "Rename Variable" ) );
1543   Объявляет — FName NewVarName = FName(*InNewText.ToString());
1546   Объявляет — bool bIsTimeline = false;
1548   Объявляет — FProperty* VariableProperty = CachedVariableProperty.Get();
1549   Если (VariableProperty != NULL)
1552     Объявляет — FObjectProperty* ObjProperty = CastField<FObjectProperty>(VariableProperty);
1553     Если (ObjProperty != NULL && ObjProperty->PropertyClass == UTimelineComponent::StaticClass())
1555       Записывает в bIsTimeline значение true
1559     Если (bIsTimeline)
1561       Вызывает FBlueprintEditorUtils::RenameTimeline(GetBlueprintObj(), CachedVariableName, NewVarName)
1563     Иначе
1563       Если (IsALocalVariable(VariableProperty))
1565         Объявляет — UFunction* LocalVarScope = VariableProperty->GetOwner<UFunction>();
1566         Вызывает FBlueprintEditorUtils::RenameLocalVariable(GetBlueprintObj(), LocalVarScope, CachedVariableName, NewVarName)
1568       Иначе
1570         Вызывает FBlueprintEditorUtils::RenameMemberVariable(GetBlueprintObj(), CachedVariableName, NewVarName)
1573     Вызывает check(MyBlueprint.IsValid())
1574     Вызывает MyBlueprint.Pin()->SelectItemByName(NewVarName, ESelectInfo::OnMouseClick)
1578 Записывает в bIsVarNameInvalid значение false
1579 Вызывает VarNameEditableTextBox->SetError(FText::GetEmpty())
```

<a id="sym-1042172"></a>

## FBlueprintVarActionDetails::GetVariableTypeChangeEnabled

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 1582 · function

```
bool FBlueprintVarActionDetails::GetVariableTypeChangeEnabled() const
```

AST · строки 1582–1602

```
1584 Объявляет — FProperty* VariableProperty = CachedVariableProperty.Get();
1585 Если (VariableProperty && !VariableProperty->IsA<FMulticastDelegateProperty>() && IsVariableInBlueprint())
1587   Если (!IsALocalVariable(VariableProperty))
1589     Если (GetBlueprintObj()->SkeletonGeneratedClass->GetAuthoritativeClass() != VariableProperty->GetOwnerClass()->GetAuthoritativeClass())
1591       Возвращает false
1594     Если (FBlueprintEditorUtils::FindNewVariableIndex(GetBlueprintObj(), CachedVariableName) == INDEX_NONE)
1596       Возвращает false
1599   Возвращает true
1601 Возвращает false
```

<a id="sym-1042173"></a>

## FBlueprintVarActionDetails::GetVariableCategoryChangeEnabled

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 1604 · function

```
bool FBlueprintVarActionDetails::GetVariableCategoryChangeEnabled() const
```

AST · строки 1604–1621

```
1606 Объявляет — FProperty* VariableProperty = CachedVariableProperty.Get();
1607 Если (VariableProperty && IsVariableInBlueprint())
1609   Если (UClass* VarSourceClass = VariableProperty->GetOwner<UClass>())
1612     Возвращает VarSourceClass == GetBlueprintObj()->SkeletonGeneratedClass
1614   Иначе
1614     Если (IsALocalVariable(VariableProperty))
1616       Возвращает true
1620 Возвращает false
```

<a id="sym-1042174"></a>

## FBlueprintVarActionDetails::OnGetVarType

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 1623 · function

```
FEdGraphPinType FBlueprintVarActionDetails::OnGetVarType() const
```

AST · строки 1623–1634

```
1625 Объявляет — FProperty* VariableProperty = CachedVariableProperty.Get();
1626 Если (VariableProperty)
1628   Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
1629   Объявляет — FEdGraphPinType Type;
1630   Вызывает K2Schema->ConvertPropertyToPinType(VariableProperty, Type)
1631   Возвращает Type
1633 Возвращает FEdGraphPinType()
```

<a id="sym-1042175"></a>

## FBlueprintVarActionDetails::OnVarTypeChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 1636 · function

```
void FBlueprintVarActionDetails::OnVarTypeChanged(const FEdGraphPinType & NewPinType)
```

AST · строки 1636–1672

```
1638 Если (FBlueprintEditorUtils::IsPinTypeValid(NewPinType))
1640   Объявляет — FName VarName = CachedVariableName;
1642   Если (VarName != NAME_None)
1645     Записывает в MyBlueprint.Pin()->GetLastPinTypeUsed() значение NewPinType
1647     Объявляет — FProperty* VariableProperty = CachedVariableProperty.Get();
1648     Если (VariableProperty)
1650       Если (IsALocalVariable(VariableProperty))
1652         Вызывает FBlueprintEditorUtils::ChangeLocalVariableType(GetBlueprintObj(), GetLocalVariableScope(VariableProperty), VarName, NewPinType)
1654       Иначе
1656         Вызывает FBlueprintEditorUtils::ChangeMemberVariableType(GetBlueprintObj(), VarName, NewPinType)
1659       Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditor = MyBlueprint.Pin()->GetBlueprintEditor().Pin();
1662       Объявляет — const UObject* PinSubCategoryObject = NewPinType.PinSubCategoryObject.Get();
1663       Если (PinSubCategoryObject && BlueprintEditor.IsValid())
1665         Объявляет — FBlueprintEditor::FImportNamespaceExParameters Params;
1666         Вызывает FBlueprintNamespaceUtilities::GetDefaultImportsForObject(PinSubCategoryObject, Params.NamespacesToImport)
1667         Вызывает BlueprintEditor->ImportNamespaceEx(Params)
```

<a id="sym-1042176"></a>

## FBlueprintVarActionDetails::OnGetTooltipText

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 1674 · function

```
FText FBlueprintVarActionDetails::OnGetTooltipText() const
```

AST · строки 1674–1687

```
1676 Объявляет — FName VarName = CachedVariableName;
1677 Если (VarName != NAME_None)
1679   Если ( UBlueprint* OwnerBlueprint = GetPropertyOwnerBlueprint() )
1681     Объявляет — FString Result;
1682     Вызывает FBlueprintEditorUtils::GetBlueprintVariableMetaData(GetPropertyOwnerBlueprint(), VarName, GetLocalVariableScope(CachedVariableProperty.Get()), TEXT("tooltip"), Result)
1683     Возвращает FText::FromString(Result)
1686 Возвращает FText()
```

<a id="sym-1042177"></a>

## FBlueprintVarActionDetails::OnTooltipTextCommitted

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 1689 · function

```
void FBlueprintVarActionDetails::OnTooltipTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit,FName VarName)
```

AST · строки 1689–1692

```
1691 Вызывает FBlueprintEditorUtils::SetBlueprintVariableMetaData(GetBlueprintObj(), VarName, GetLocalVariableScope(CachedVariableProperty.Get()), TEXT("tooltip"), NewText.ToString() )
```

<a id="sym-1042178"></a>

## FBlueprintVarActionDetails::PopulateCategories

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 1694 · function

```
void FBlueprintVarActionDetails::PopulateCategories(SMyBlueprint * MyBlueprint,TArray<TSharedPtr<FText>> & CategorySource)
```

AST · строки 1694–1827

```
1696 Объявляет — auto IsNewCategorySource = [&CategorySource](const FText& NewCategory) { return !CategorySource.ContainsByPredicate([&NewCategory](const TSharedPtr<FText>& ExistingCategory) { return ExistingCategory->ToString().Equals(NewCategory.ToString(), ESearchCase::CaseSensitive); }); };
1704 Объявляет — bool bShowUserVarsOnly = MyBlueprint->ShowUserVarsOnly();
1705 Объявляет — UBlueprint* Blueprint = MyBlueprint->GetBlueprintObj();
1706 Вызывает check(Blueprint != NULL)
1707 Если (Blueprint->SkeletonGeneratedClass == NULL)
1709   Вызывает UE_LOGF(LogBlueprint, Error, "Blueprint %ls has NULL SkeletonGeneratedClass in FBlueprintVarActionDetails::PopulateCategories().  Cannot Populate Categories.", *GetNameSafe(Blueprint))
1710   Завершает вызов без значения
1713 Вызывает check(Blueprint->SkeletonGeneratedClass != NULL)
1714 Объявляет — EFieldIteratorFlags::SuperClassFlags SuperClassFlag = EFieldIteratorFlags::ExcludeSuper;
1715 Если (!bShowUserVarsOnly)
1717   Записывает в SuperClassFlag значение EFieldIteratorFlags::IncludeSuper
1720 Объявляет — TArray<FName> VisibleVariables;
1721 Цикл — for (TFieldIterator<FProperty> PropertyIt(Blueprint->SkeletonGeneratedClass, SuperClassFlag); PropertyIt; ++PropertyIt)
1723   Объявляет — FProperty* Property = *PropertyIt;
1725   Если ((!Property->HasAnyPropertyFlags(CPF_Parm) && Property->HasAllPropertyFlags(CPF_BlueprintVisible)))
1727     Вызывает VisibleVariables.Add(Property->GetFName())
1731 Вызывает CategorySource.Reset()
1732 Вызывает CategorySource.Add(MakeShared<FText>(UEdGraphSchema_K2::VR_DefaultCategory))
1733 Объявляет — FBlueprintEditorModule& BlueprintEditorModule = FModuleManager::LoadModuleChecked<FBlueprintEditorModule>("Kismet");
1734 Перебор — for (const UE::BlueprintEditor::FAdditionalCategory& Category : BlueprintEditorModule.GetAdditionalBlueprintCategories(Blueprint))
1736   Если (IsNewCategorySource(Category.Category))
1738     Вызывает CategorySource.Add(MakeShared<FText>(Category.Category))
1742 Перебор — for (const FName& VariableName : VisibleVariables)
1744   Объявляет — FText Category = FBlueprintEditorUtils::GetBlueprintVariableCategory(Blueprint, VariableName, nullptr);
1745   Если (!Category.IsEmpty() && !Category.EqualTo(FText::FromString(Blueprint->GetName())))
1747     Если (IsNewCategorySource(Category))
1749       Вызывает CategorySource.Add(MakeShared<FText>(Category))
1755 Перебор — for (UEdGraph* FunctionGraph : Blueprint->FunctionGraphs)
1757   Если (UFunction* Function = Blueprint->SkeletonGeneratedClass->FindFunctionByName(FunctionGraph->GetFName()))
1759     Объявляет — FText FunctionCategory = FObjectEditorUtils::GetCategoryText(Function);
1761     Если (!FunctionCategory.IsEmpty())
1763       Если (IsNewCategorySource(FunctionCategory))
1765         Вызывает CategorySource.Add(MakeShared<FText>(FunctionCategory))
1770   Объявляет — UK2Node_EditablePinBase* EntryNode = FBlueprintEditorUtils::GetEntryNode(FunctionGraph);
1771   Если (UK2Node_FunctionEntry* FunctionEntryNode = Cast<UK2Node_FunctionEntry>(EntryNode))
1773     Перебор — for (FBPVariableDescription& Variable : FunctionEntryNode->LocalVariables)
1775       Если (IsNewCategorySource(Variable.Category))
1777         Вызывает CategorySource.Add(MakeShared<FText>(Variable.Category))
1783 Перебор — for (UEdGraph* MacroGraph : Blueprint->MacroGraphs)
1785   Объявляет — UK2Node_EditablePinBase* EntryNode = FBlueprintEditorUtils::GetEntryNode(MacroGraph);
1786   Если (UK2Node_Tunnel* TypedEntryNode = ExactCast<UK2Node_Tunnel>(EntryNode))
1788     Если (!TypedEntryNode->MetaData.Category.IsEmpty())
1790       Если (IsNewCategorySource(TypedEntryNode->MetaData.Category))
1792         Вызывает CategorySource.Add(MakeShared<FText>(TypedEntryNode->MetaData.Category))
1799 Цикл — for (TFieldIterator<UFunction> FunctionIt(Blueprint->ParentClass, EFieldIteratorFlags::IncludeSuper); FunctionIt; ++FunctionIt)
1801   Объявляет — const UFunction* Function = *FunctionIt;
1802   Объявляет — const FName FunctionName = Function->GetFName();
1804   Если (UEdGraphSchema_K2::CanKismetOverrideFunction(Function) && !UEdGraphSchema_K2::FunctionCanBePlacedAsEvent(Function))
1806     Объявляет — FText FunctionCategory = FObjectEditorUtils::GetCategoryText(Function);
1808     Если (!FunctionCategory.IsEmpty())
1810       Если (IsNewCategorySource(FunctionCategory))
1812         Вызывает CategorySource.Add(MakeShared<FText>(FunctionCategory))
1819 Вызывает CategorySource.Sort([](const TSharedPtr <FText> &LHS, const TSharedPtr <FText> &RHS) { if (LHS.IsValid() && RHS.IsValid()) { return (LHS->EqualTo(UEdGraphSchema_K2::VR_DefaultCategory) || LHS->CompareToCaseIgnored(*RHS) <= 0); } return false; })
```

<a id="sym-1042179"></a>

## FBlueprintVarActionDetails::PopulateCategories::__anon967bf1260302

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 1697 · function

```
FBlueprintVarActionDetails::PopulateCategories::__anon967bf1260302(const FText& NewCategory)
```

Лямбда AST · строки 1697–1702

```
1696 Захват лямбды — [&CategorySource]
1698 Возвращает !CategorySource.ContainsByPredicate([&NewCategory](const TSharedPtr<FText>& ExistingCategory) { return ExistingCategory->ToString().Equals(NewCategory.ToString(), ESearchCase::CaseSensitive); })
```

<a id="sym-1042180"></a>

## FBlueprintVarActionDetails::PopulateCategories::__anon967bf1260302::__anon967bf1260402

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 1699 · function

```
FBlueprintVarActionDetails::PopulateCategories::__anon967bf1260302::__anon967bf1260402(const TSharedPtr<FText>& ExistingCategory)
```

Лямбда AST · строки 1699–1701

```
1698 Захват лямбды — [&NewCategory]
1700 Возвращает ExistingCategory->ToString().Equals(NewCategory.ToString(), ESearchCase::CaseSensitive)
```

<a id="sym-1042181"></a>

## FBlueprintVarActionDetails::PopulateCategories::__anon967bf1260502

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 1820 · function

```
FBlueprintVarActionDetails::PopulateCategories::__anon967bf1260502(const TSharedPtr <FText> &LHS, const TSharedPtr <FText> &RHS)
```

Лямбда AST · строки 1820–1826

```
1819 Захват лямбды — []
1821 Если (LHS.IsValid() && RHS.IsValid())
1823   Возвращает (LHS->EqualTo(UEdGraphSchema_K2::VR_DefaultCategory) || LHS->CompareToCaseIgnored(*RHS) <= 0)
1825 Возвращает false
```

<a id="sym-1042182"></a>

## FBlueprintVarActionDetails::EdGraphSelectionAsVar

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 1829 · function

```
UK2Node_Variable * FBlueprintVarActionDetails::EdGraphSelectionAsVar() const
```

AST · строки 1829–1850

```
1831 Объявляет — TWeakPtr<FBlueprintEditor> BlueprintEditor = MyBlueprint.Pin()->GetBlueprintEditor();
1833 Если ( BlueprintEditor.IsValid() )
1836   Объявляет — FGraphPanelSelectionSet Objects = BlueprintEditor.Pin()->GetSelectedNodes();
1838   Если (Objects.Num() == 1)
1840     Объявляет — FGraphPanelSelectionSet::TIterator Iter(Objects);
1841     Объявляет — UObject* Object = *Iter;
1843     Если (Object && Object->IsA<UK2Node_Variable>())
1845       Возвращает Cast<UK2Node_Variable>(Object)
1849 Возвращает nullptr
```

<a id="sym-1042183"></a>

## FBlueprintVarActionDetails::SelectionAsProperty

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 1852 · function

```
FProperty * FBlueprintVarActionDetails::SelectionAsProperty() const
```

AST · строки 1852–1864

```
1854 Если (FEdGraphSchemaAction_BlueprintVariableBase* BPVar = MyBlueprint.Pin()->SelectionAsBlueprintVariable())
1856   Возвращает BPVar->GetProperty()
1858 Иначе
1858   Если (UK2Node_Variable* GraphVar = EdGraphSelectionAsVar())
1860     Возвращает GraphVar->GetPropertyForVariable()
1863 Возвращает nullptr
```

<a id="sym-1042184"></a>

## FBlueprintVarActionDetails::GetVariableName

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 1866 · function

```
FName FBlueprintVarActionDetails::GetVariableName() const
```

AST · строки 1866–1878

```
1868 Если (FEdGraphSchemaAction_BlueprintVariableBase* BPVar = MyBlueprint.Pin()->SelectionAsBlueprintVariable())
1870   Возвращает BPVar->GetVariableName()
1872 Иначе
1872   Если (UK2Node_Variable* GraphVar = EdGraphSelectionAsVar())
1874     Возвращает GraphVar->GetVarName()
1877 Возвращает NAME_None
```

<a id="sym-1042185"></a>

## FBlueprintVarActionDetails::OnGetCategoryText

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 1880 · function

```
FText FBlueprintVarActionDetails::OnGetCategoryText() const
```

AST · строки 1880–1903

```
1882 Объявляет — FName VarName = CachedVariableName;
1883 Если (VarName != NAME_None)
1885   Если ( UBlueprint* OwnerBlueprint = GetPropertyOwnerBlueprint() )
1887     Объявляет — FText Category = FBlueprintEditorUtils::GetBlueprintVariableCategory(OwnerBlueprint, VarName, GetLocalVariableScope(CachedVariableProperty.Get()));
1890     Если ( Category.EqualTo(FText::FromString(OwnerBlueprint->GetName())) || Category.EqualTo(UEdGraphSchema_K2::VR_DefaultCategory) )
1892       Возвращает UEdGraphSchema_K2::VR_DefaultCategory
1894     Иначе
1896       Возвращает Category
1900   Возвращает FText::FromName(VarName)
1902 Возвращает FText()
```

<a id="sym-1042186"></a>

## FBlueprintVarActionDetails::OnCategoryTextCommitted

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 1905 · function

```
void FBlueprintVarActionDetails::OnCategoryTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit,FName VarName)
```

AST · строки 1905–1914

```
1907 Если (InTextCommit == ETextCommit::OnEnter || InTextCommit == ETextCommit::OnUserMovedFocus)
1909   Вызывает FBlueprintEditorUtils::SetBlueprintVariableCategory(GetBlueprintObj(), VarName, GetLocalVariableScope(CachedVariableProperty.Get()), NewText)
1910   Вызывает check(MyBlueprint.IsValid())
1911   Вызывает PopulateCategories(MyBlueprint.Pin().Get(), CategorySource)
1912   Вызывает MyBlueprint.Pin()->ExpandCategory(NewText)
```

<a id="sym-1042187"></a>

## FBlueprintVarActionDetails::MakeCategoryViewWidget

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 1916 · function

```
TSharedRef<ITableRow> FBlueprintVarActionDetails::MakeCategoryViewWidget(TSharedPtr<FText> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1916–1922

```
1918 Возвращает SNew(STableRow<TSharedPtr<FString>>, OwnerTable) [ SNew(STextBlock) .Text(*Item.Get()) ]
```

<a id="sym-1042188"></a>

## FBlueprintVarActionDetails::OnCategorySelectionChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 1924 · function

```
void FBlueprintVarActionDetails::OnCategorySelectionChanged(TSharedPtr<FText> ProposedSelection,ESelectInfo::Type)
```

AST · строки 1924–1936

```
1926 Объявляет — FName VarName = CachedVariableName;
1927 Если (ProposedSelection.IsValid() && VarName != NAME_None)
1929   Объявляет — FText NewCategory = *ProposedSelection.Get();
1931   Вызывает FBlueprintEditorUtils::SetBlueprintVariableCategory(GetBlueprintObj(), VarName, GetLocalVariableScope(CachedVariableProperty.Get()), NewCategory )
1932   Вызывает CategoryListView.Pin()->ClearSelection()
1933   Вызывает CategoryComboButton.Pin()->SetIsOpen(false)
1934   Вызывает MyBlueprint.Pin()->ExpandCategory(NewCategory)
```

<a id="sym-1042189"></a>

## FBlueprintVarActionDetails::ShowEditableCheckboxVisibility

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 1938 · function

```
EVisibility FBlueprintVarActionDetails::ShowEditableCheckboxVisibility() const
```

AST · строки 1938–1949

```
1940 Объявляет — FProperty* VariableProperty = CachedVariableProperty.Get();
1941 Если (VariableProperty && GetPropertyOwnerBlueprint())
1943   Если (IsABlueprintVariable(VariableProperty) && IsAUserVariable(VariableProperty))
1945     Возвращает EVisibility::Visible
1948 Возвращает EVisibility::Collapsed
```

<a id="sym-1042190"></a>

## FBlueprintVarActionDetails::OnEditableCheckboxState

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 1951 · function

```
ECheckBoxState FBlueprintVarActionDetails::OnEditableCheckboxState() const
```

AST · строки 1951–1959

```
1953 Объявляет — FProperty* VariableProperty = CachedVariableProperty.Get();
1954 Если (VariableProperty)
1956   Возвращает VariableProperty->HasAnyPropertyFlags(CPF_DisableEditOnInstance) ? ECheckBoxState::Unchecked : ECheckBoxState::Checked
1958 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1042191"></a>

## FBlueprintVarActionDetails::OnEditableChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 1961 · function

```
void FBlueprintVarActionDetails::OnEditableChanged(ECheckBoxState InNewState)
```

AST · строки 1961–1970

```
1963 Объявляет — FName VarName = CachedVariableName;
1966 Объявляет — const bool bVariableIsExposed = InNewState == ECheckBoxState::Checked;
1968 Объявляет — UBlueprint* BlueprintObj = MyBlueprint.Pin()->GetBlueprintObj();
1969 Вызывает FBlueprintEditorUtils::SetBlueprintOnlyEditableFlag(BlueprintObj, VarName, !bVariableIsExposed)
```

<a id="sym-1042192"></a>

## FBlueprintVarActionDetails::ShowReadOnlyCheckboxVisibility

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 1972 · function

```
EVisibility FBlueprintVarActionDetails::ShowReadOnlyCheckboxVisibility() const
```

AST · строки 1972–1983

```
1974 Объявляет — FProperty* VariableProperty = CachedVariableProperty.Get();
1975 Если (VariableProperty && GetPropertyOwnerBlueprint())
1977   Если (IsABlueprintVariable(VariableProperty) && IsAUserVariable(VariableProperty))
1979     Возвращает EVisibility::Visible
1982 Возвращает EVisibility::Collapsed
```

<a id="sym-1042193"></a>

## FBlueprintVarActionDetails::OnReadyOnlyCheckboxState

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 1985 · function

```
ECheckBoxState FBlueprintVarActionDetails::OnReadyOnlyCheckboxState() const
```

AST · строки 1985–1993

```
1987 Объявляет — FProperty* VariableProperty = CachedVariableProperty.Get();
1988 Если (VariableProperty)
1990   Возвращает VariableProperty->HasAnyPropertyFlags(CPF_BlueprintReadOnly) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
1992 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1042194"></a>

## FBlueprintVarActionDetails::OnReadyOnlyChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 1995 · function

```
void FBlueprintVarActionDetails::OnReadyOnlyChanged(ECheckBoxState InNewState)
```

AST · строки 1995–2004

```
1997 Объявляет — FName VarName = CachedVariableName;
2000 Объявляет — const bool bVariableIsReadOnly = InNewState == ECheckBoxState::Checked;
2002 Объявляет — UBlueprint* BlueprintObj = MyBlueprint.Pin()->GetBlueprintObj();
2003 Вызывает FBlueprintEditorUtils::SetBlueprintPropertyReadOnlyFlag(BlueprintObj, VarName, bVariableIsReadOnly)
```

<a id="sym-1042195"></a>

## FBlueprintVarActionDetails::GetVariableUnitsVisibility

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2006 · function

```
EVisibility FBlueprintVarActionDetails::GetVariableUnitsVisibility() const
```

AST · строки 2006–2020

```
2008 Объявляет — FProperty* VariableProperty = CachedVariableProperty.Get();
2009 Если (VariableProperty)
2011   Объявляет — const bool bIsInteger = VariableProperty->IsA(FIntProperty::StaticClass()) || VariableProperty->IsA(FInt64Property::StaticClass());
2012   Объявляет — const bool bIsReal = VariableProperty->IsA(FFloatProperty::StaticClass()) || VariableProperty->IsA(FDoubleProperty::StaticClass());
2014   Если (IsABlueprintVariable(VariableProperty) && !IsALocalVariable(VariableProperty) && (bIsInteger || bIsReal))
2016     Возвращает EVisibility::Visible
2019 Возвращает EVisibility::Hidden
```

<a id="sym-1042196"></a>

## FBlueprintVarActionDetails::GetVariableUnits

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2022 · function

```
TSharedPtr<FString> FBlueprintVarActionDetails::GetVariableUnits() const
```

AST · строки 2022–2043

```
2024 Если (CachedVariableName != NAME_None)
2026   Если (const UBlueprint* BlueprintObj = GetPropertyOwnerBlueprint() )
2028     Объявляет — FString Result;
2029     Если (FBlueprintEditorUtils::GetBlueprintVariableMetaData(BlueprintObj, CachedVariableName, GetLocalVariableScope(CachedVariableProperty.Get()), "ForceUnits", /*out*/ Result))
2031       Перебор — for (const TSharedPtr<FString>& UnitOption : UnitsOptions)
2033         Если (*UnitOption == Result)
2035           Возвращает UnitOption
2042 Возвращает UnitsOptions.IsEmpty() ? MakeShareable(new FString("None")) : UnitsOptions[0]
```

<a id="sym-1042197"></a>

## FBlueprintVarActionDetails::OnVariableUnitsChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2045 · function

```
void FBlueprintVarActionDetails::OnVariableUnitsChanged(TSharedPtr<FString> UnitsSelected,ESelectInfo::Type SelectInfo)
```

AST · строки 2045–2061

```
2047 Если (CachedVariableName != NAME_None)
2049   Если ( UBlueprint* BlueprintObj = GetPropertyOwnerBlueprint() )
2051     Если (UnitsSelected && !UnitsOptions.IsEmpty() && UnitsSelected != UnitsOptions[0] )
2053       Вызывает FBlueprintEditorUtils::SetBlueprintVariableMetaData(BlueprintObj, CachedVariableName, GetLocalVariableScope(CachedVariableProperty.Get()), "ForceUnits", *UnitsSelected)
2055     Иначе
2057       Вызывает FBlueprintEditorUtils::RemoveBlueprintVariableMetaData(BlueprintObj, CachedVariableName, GetLocalVariableScope(CachedVariableProperty.Get()), "ForceUnits")
```

<a id="sym-1042198"></a>

## FBlueprintVarActionDetails::OnFieldNotifyCheckboxState

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2063 · function

```
ECheckBoxState FBlueprintVarActionDetails::OnFieldNotifyCheckboxState() const
```

AST · строки 2063–2093

```
2065 Объявляет — UBlueprint* const BlueprintObj = GetPropertyOwnerBlueprint();
2066 Объявляет — const FName VarName = CachedVariableName;
2068 Если (!VarName.IsNone())
2070   Если (BlueprintObj)
2072     Объявляет — const int32 VarIndex = FBlueprintEditorUtils::FindNewVariableIndex(BlueprintObj, VarName);
2073     Если (VarIndex != INDEX_NONE)
2075       Возвращает BlueprintObj->NewVariables[VarIndex].HasMetaData(FBlueprintMetadata::MD_FieldNotify) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
2079   Объявляет — const UClass* VarSourceClass = BlueprintObj ? *BlueprintObj->GeneratedClass : nullptr;
2080   Если (VarSourceClass == nullptr && CachedVariableProperty.IsValid())
2082     Записывает в VarSourceClass значение CachedVariableProperty->GetOwner<UClass>()
2085   Если (VarSourceClass && VarSourceClass->ImplementsInterface(UNotifyFieldValueChanged::StaticClass()) && VarSourceClass->GetDefaultObject())
2087     Объявляет — TScriptInterface<INotifyFieldValueChanged> DefaultObject = VarSourceClass->GetDefaultObject();
2088     Возвращает DefaultObject->GetFieldNotificationDescriptor().GetField(VarSourceClass, VarName).IsValid() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
2092 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1042199"></a>

## FBlueprintVarActionDetails::OnFieldNotifyChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2095 · function

```
void FBlueprintVarActionDetails::OnFieldNotifyChanged(ECheckBoxState InNewState)
```

AST · строки 2095–2114

```
2097 Объявляет — FName VarName = CachedVariableName;
2100 Объявляет — const bool bVariableIsFieldNotify = InNewState == ECheckBoxState::Checked;
2102 Объявляет — UBlueprint* BlueprintObj = MyBlueprint.Pin()->GetBlueprintObj();
2103 Если (bVariableIsFieldNotify)
2107   Вызывает FBlueprintEditorUtils::SetBlueprintVariableMetaData(BlueprintObj, VarName, GetLocalVariableScope(CachedVariableProperty.Get()), FBlueprintMetadata::MD_FieldNotify, TEXT(""))
2109 Иначе
2111   Вызывает FBlueprintEditorUtils::RemoveFieldNotifyFromAllMetadata(BlueprintObj, VarName)
2112   Вызывает FBlueprintEditorUtils::RemoveBlueprintVariableMetaData(GetBlueprintObj(), VarName, GetLocalVariableScope(CachedVariableProperty.Get()), FBlueprintMetadata::MD_FieldNotify)
```

<a id="sym-1042200"></a>

## FBlueprintVarActionDetails::GetFieldNotifyCheckboxListVisibility

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2116 · function

```
EVisibility FBlueprintVarActionDetails::GetFieldNotifyCheckboxListVisibility() const
```

AST · строки 2116–2131

```
2118 Объявляет — UBlueprint* const BlueprintObj = GetBlueprintObj();
2119 Объявляет — const FName VarName = CachedVariableName;
2121 Если (BlueprintObj && !VarName.IsNone())
2124   Объявляет — const int32 VarIndex = FBlueprintEditorUtils::FindNewVariableIndex(BlueprintObj, VarName);
2125   Если (VarIndex != INDEX_NONE)
2127     Возвращает BlueprintObj->NewVariables[VarIndex].HasMetaData(FBlueprintMetadata::MD_FieldNotify) ? EVisibility::Visible : EVisibility::Collapsed
2130 Возвращает EVisibility::Collapsed
```

<a id="sym-1042201"></a>

## FBlueprintVarActionDetails::OnCreateWidgetCheckboxState

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2133 · function

```
ECheckBoxState FBlueprintVarActionDetails::OnCreateWidgetCheckboxState() const
```

AST · строки 2133–2143

```
2135 Объявляет — FProperty* Property = CachedVariableProperty.Get();
2136 Если (Property)
2138   Объявляет — bool bMakingWidget = FEdMode::ShouldCreateWidgetForProperty(Property);
2140   Возвращает bMakingWidget ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
2142 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1042202"></a>

## FBlueprintVarActionDetails::OnCreateWidgetChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2145 · function

```
void FBlueprintVarActionDetails::OnCreateWidgetChanged(ECheckBoxState InNewState)
```

AST · строки 2145–2159

```
2147 Объявляет — const FName VarName = CachedVariableName;
2148 Если (VarName != NAME_None)
2150   Если (InNewState == ECheckBoxState::Checked)
2152     Вызывает FBlueprintEditorUtils::SetBlueprintVariableMetaData(GetBlueprintObj(), VarName, GetLocalVariableScope(CachedVariableProperty.Get()), FEdMode::MD_MakeEditWidget, TEXT("true"))
2154   Иначе
2156     Вызывает FBlueprintEditorUtils::RemoveBlueprintVariableMetaData(GetBlueprintObj(), VarName, GetLocalVariableScope(CachedVariableProperty.Get()), FEdMode::MD_MakeEditWidget)
```

<a id="sym-1042203"></a>

## FBlueprintVarActionDetails::Show3DWidgetVisibility

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2161 · function

```
EVisibility FBlueprintVarActionDetails::Show3DWidgetVisibility() const
```

AST · строки 2161–2172

```
2163 Объявляет — FProperty* VariableProperty = CachedVariableProperty.Get();
2164 Если (VariableProperty && GetPropertyOwnerBlueprint())
2166   Если (IsABlueprintVariable(VariableProperty) && FEdMode::CanCreateWidgetForProperty(VariableProperty))
2168     Возвращает EVisibility::Visible
2171 Возвращает EVisibility::Collapsed
```

<a id="sym-1042204"></a>

## FBlueprintVarActionDetails::Is3DWidgetEnabled

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2174 · function

```
bool FBlueprintVarActionDetails::Is3DWidgetEnabled()
```

AST · строки 2174–2182

```
2176 Объявляет — FProperty* VariableProperty = CachedVariableProperty.Get();
2177 Если (VariableProperty)
2179   Возвращает ( VariableProperty && !VariableProperty->HasAnyPropertyFlags(CPF_DisableEditOnInstance) )
2181 Возвращает false
```

<a id="sym-1042205"></a>

## FBlueprintVarActionDetails::OnGetExposedToSpawnCheckboxState

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2184 · function

```
ECheckBoxState FBlueprintVarActionDetails::OnGetExposedToSpawnCheckboxState() const
```

AST · строки 2184–2192

```
2186 Объявляет — FProperty* Property = CachedVariableProperty.Get();
2187 Если (Property)
2189   Возвращает (Property && Property->GetBoolMetaData(FBlueprintMetadata::MD_ExposeOnSpawn) != false) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
2191 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1042206"></a>

## FBlueprintVarActionDetails::OnExposedToSpawnChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2194 · function

```
void FBlueprintVarActionDetails::OnExposedToSpawnChanged(ECheckBoxState InNewState)
```

AST · строки 2194–2209

```
2196 Объявляет — const FName VarName = CachedVariableName;
2197 Если (VarName != NAME_None)
2199   Объявляет — const bool bExposeOnSpawn = (InNewState == ECheckBoxState::Checked);
2200   Если (bExposeOnSpawn)
2202     Вызывает FBlueprintEditorUtils::SetBlueprintVariableMetaData(GetBlueprintObj(), VarName, NULL, FBlueprintMetadata::MD_ExposeOnSpawn, TEXT("true"))
2204   Иначе
2206     Вызывает FBlueprintEditorUtils::RemoveBlueprintVariableMetaData(GetBlueprintObj(), VarName, NULL, FBlueprintMetadata::MD_ExposeOnSpawn)
```

<a id="sym-1042207"></a>

## FBlueprintVarActionDetails::ExposeOnSpawnVisibility

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2211 · function

```
EVisibility FBlueprintVarActionDetails::ExposeOnSpawnVisibility() const
```

AST · строки 2211–2227

```
2213 Объявляет — FProperty* VariableProperty = CachedVariableProperty.Get();
2214 Если (VariableProperty && GetPropertyOwnerBlueprint())
2216   Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
2217   Объявляет — FEdGraphPinType VariablePinType;
2218   Вызывает K2Schema->ConvertPropertyToPinType(VariableProperty, VariablePinType)
2220   Объявляет — const bool bShowPrivacySetting = IsABlueprintVariable(VariableProperty) && IsAUserVariable(VariableProperty);
2221   Если (bShowPrivacySetting && (K2Schema->FindSetVariableByNameFunction(VariablePinType) != NULL))
2223     Возвращает EVisibility::Visible
2226 Возвращает EVisibility::Collapsed
```

<a id="sym-1042208"></a>

## FBlueprintVarActionDetails::OnGetPrivateCheckboxState

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2229 · function

```
ECheckBoxState FBlueprintVarActionDetails::OnGetPrivateCheckboxState() const
```

AST · строки 2229–2237

```
2231 Объявляет — FProperty* Property = CachedVariableProperty.Get();
2232 Если (Property)
2234   Возвращает (Property && Property->GetBoolMetaData(FBlueprintMetadata::MD_Private) != false) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
2236 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1042209"></a>

## FBlueprintVarActionDetails::OnPrivateChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2239 · function

```
void FBlueprintVarActionDetails::OnPrivateChanged(ECheckBoxState InNewState)
```

AST · строки 2239–2254

```
2241 Объявляет — const FName VarName = CachedVariableName;
2242 Если (VarName != NAME_None)
2244   Объявляет — const bool bExposeOnSpawn = (InNewState == ECheckBoxState::Checked);
2245   Если (bExposeOnSpawn)
2247     Вызывает FBlueprintEditorUtils::SetBlueprintVariableMetaData(GetBlueprintObj(), VarName, NULL, FBlueprintMetadata::MD_Private, TEXT("true"))
2249   Иначе
2251     Вызывает FBlueprintEditorUtils::RemoveBlueprintVariableMetaData(GetBlueprintObj(), VarName, NULL, FBlueprintMetadata::MD_Private)
```

<a id="sym-1042210"></a>

## FBlueprintVarActionDetails::ExposePrivateVisibility

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2256 · function

```
EVisibility FBlueprintVarActionDetails::ExposePrivateVisibility() const
```

AST · строки 2256–2267

```
2258 Объявляет — FProperty* Property = CachedVariableProperty.Get();
2259 Если (Property && GetPropertyOwnerBlueprint())
2261   Если (IsABlueprintVariable(Property) && IsAUserVariable(Property))
2263     Возвращает EVisibility::Visible
2266 Возвращает EVisibility::Collapsed
```

<a id="sym-1042211"></a>

## FBlueprintVarActionDetails::OnGetExposedToCinematicsCheckboxState

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2269 · function

```
ECheckBoxState FBlueprintVarActionDetails::OnGetExposedToCinematicsCheckboxState() const
```

AST · строки 2269–2277

```
2271 Объявляет — FProperty* Property = CachedVariableProperty.Get();
2272 Если (Property)
2274   Возвращает Property && Property->HasAnyPropertyFlags(CPF_Interp) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
2276 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1042212"></a>

## FBlueprintVarActionDetails::OnExposedToCinematicsChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2279 · function

```
void FBlueprintVarActionDetails::OnExposedToCinematicsChanged(ECheckBoxState InNewState)
```

AST · строки 2279–2289

```
2282 Объявляет — const bool bExposeToCinematics = (InNewState == ECheckBoxState::Checked);
2284 Объявляет — const FName VarName = CachedVariableName;
2285 Если (VarName != NAME_None)
2287   Вызывает FBlueprintEditorUtils::SetInterpFlag(GetBlueprintObj(), VarName, bExposeToCinematics)
```

<a id="sym-1042213"></a>

## FBlueprintVarActionDetails::ExposeToCinematicsVisibility

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2291 · function

```
EVisibility FBlueprintVarActionDetails::ExposeToCinematicsVisibility() const
```

AST · строки 2291–2326

```
2293 Объявляет — FProperty* VariableProperty = CachedVariableProperty.Get();
2294 Если (VariableProperty && !IsALocalVariable(VariableProperty))
2296   Объявляет — const bool bIsInteger = VariableProperty->IsA(FIntProperty::StaticClass());
2297   Объявляет — const bool bIsByte = VariableProperty->IsA(FByteProperty::StaticClass());
2298   Объявляет — const bool bIsEnum = VariableProperty->IsA(FEnumProperty::StaticClass());
2299   Объявляет — const bool bIsFloat = VariableProperty->IsA(FFloatProperty::StaticClass());
2300   Объявляет — const bool bIsBool = VariableProperty->IsA(FBoolProperty::StaticClass());
2301   Объявляет — const bool bIsStr = VariableProperty->IsA(FStrProperty::StaticClass());
2303   Объявляет — const FStructProperty* AsStructProperty = CastField<FStructProperty>(VariableProperty);
2304   Объявляет — const bool bIsVectorStruct = AsStructProperty != nullptr && AsStructProperty->Struct->GetFName() == NAME_Vector;
2305   Объявляет — const bool bIsTransformStruct = AsStructProperty != nullptr && AsStructProperty->Struct->GetFName() == NAME_Transform;
2306   Объявляет — const bool bIsColorStruct = AsStructProperty != nullptr && AsStructProperty->Struct->GetFName() == NAME_Color;
2307   Объявляет — const bool bIsLinearColorStruct = AsStructProperty != nullptr && AsStructProperty->Struct->GetFName() == NAME_LinearColor;
2309   Объявляет — const FObjectProperty* AsObjectProperty = CastField<FObjectProperty>(VariableProperty);
2310   Объявляет — const bool bIsActorProperty = AsObjectProperty != nullptr && AsObjectProperty->PropertyClass && AsObjectProperty->PropertyClass->IsChildOf(AActor::StaticClass());
2312   Если (bIsInteger || bIsByte || bIsEnum || bIsFloat || bIsBool || bIsStr || bIsVectorStruct || bIsTransformStruct || bIsColorStruct || bIsLinearColorStruct || bIsActorProperty)
2314     Возвращает EVisibility::Visible
2316   Иначе
2318     Объявляет — ISequencerModule* SequencerModule = FModuleManager::Get().GetModulePtr<ISequencerModule>("Sequencer");
2319     Если (SequencerModule->CanAnimateProperty(VariableProperty))
2321       Возвращает EVisibility::Visible
2325 Возвращает EVisibility::Collapsed
```

<a id="sym-1042214"></a>

## FBlueprintVarActionDetails::GetVariableReplicationCondition

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2328 · function

```
TSharedPtr<FString> FBlueprintVarActionDetails::GetVariableReplicationCondition() const
```

AST · строки 2328–2340

```
2330 Объявляет — ELifetimeCondition VariableRepCondition = COND_None;
2332 Объявляет — const FProperty* const Property = CachedVariableProperty.Get();
2334 Если (Property)
2336   Записывает в VariableRepCondition значение Property->GetBlueprintReplicationCondition()
2339 Возвращает ReplicationConditionEnumTypeNames[(uint8)VariableRepCondition]
```

<a id="sym-1042215"></a>

## FBlueprintVarActionDetails::OnChangeReplicationCondition

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2342 · function

```
void FBlueprintVarActionDetails::OnChangeReplicationCondition(TSharedPtr<FString> ItemSelected,ESelectInfo::Type SelectInfo)
```

AST · строки 2342–2365

```
2344 Объявляет — int32 NewSelection;
2345 Объявляет — const bool bFound = ReplicationConditionEnumTypeNames.Find(ItemSelected, NewSelection);
2346 Вызывает check(bFound && NewSelection != INDEX_NONE)
2348 Объявляет — const ELifetimeCondition NewRepCondition = (ELifetimeCondition)NewSelection;
2350 Объявляет — UBlueprint* const BlueprintObj = GetBlueprintObj();
2351 Объявляет — const FName VarName = CachedVariableName;
2353 Если (BlueprintObj && VarName != NAME_None)
2355   Объявляет — const int32 VarIndex = FBlueprintEditorUtils::FindNewVariableIndex(BlueprintObj, VarName);
2357   Если (VarIndex != INDEX_NONE)
2359     Записывает в BlueprintObj->NewVariables[VarIndex].ReplicationCondition значение NewRepCondition
2361     Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(BlueprintObj)
```

<a id="sym-1042216"></a>

## FBlueprintVarActionDetails::ReplicationConditionEnabled

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2367 · function

```
bool FBlueprintVarActionDetails::ReplicationConditionEnabled() const
```

AST · строки 2367–2384

```
2369 Объявляет — const FProperty* const VariableProperty = CachedVariableProperty.Get();
2370 Если (VariableProperty)
2372   Объявляет — const uint64 *PropFlagPtr = FBlueprintEditorUtils::GetBlueprintVariablePropertyFlags(GetBlueprintObj(), VariableProperty->GetFName());
2373   Объявляет — uint64 PropFlags = 0;
2375   Если (PropFlagPtr != nullptr)
2377     Записывает в PropFlags значение *PropFlagPtr
2378     Возвращает (PropFlags & CPF_Net) > 0
2383 Возвращает false
```

<a id="sym-1042217"></a>

## FBlueprintVarActionDetails::ReplicationEnabled

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2386 · function

```
bool FBlueprintVarActionDetails::ReplicationEnabled() const
```

AST · строки 2386–2401

```
2390 Объявляет — bool bVariableCanBeReplicated = true;
2391 Объявляет — const FProperty* const VariableProperty = CachedVariableProperty.Get();
2392 Если (VariableProperty)
2395   Записывает в bVariableCanBeReplicated значение CastField<FSetProperty>(VariableProperty) == nullptr && CastField<FMapProperty>(VariableProperty) == nullptr && CastField<FMulticastInlineDelegateProperty>(VariableProperty) == nullptr
2400 Возвращает bVariableCanBeReplicated && IsVariableInBlueprint()
```

<a id="sym-1042218"></a>

## FBlueprintVarActionDetails::ReplicationTooltip

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2403 · function

```
FText FBlueprintVarActionDetails::ReplicationTooltip() const
```

AST · строки 2403–2425

```
2405 Если (ReplicationEnabled())
2407   Возвращает LOCTEXT("VariableReplicate_Tooltip", "Should this Variable be replicated over the network?")
2409 Иначе
2411   Объявляет — const FProperty* const VariableProperty = CachedVariableProperty.Get();
2412   Если (CastField<FSetProperty>(VariableProperty) || CastField<FMapProperty>(VariableProperty))
2414     Возвращает LOCTEXT("VariableReplicateDisabledSetsAndMaps_Tooltip", "Set and Map properties cannot be replicated")
2416   Иначе
2416     Если (CastField<FMulticastInlineDelegateProperty>(VariableProperty))
2418       Возвращает LOCTEXT("VariableReplicateDisabledEventDispatchers_Tooltip", "Event Dispatcher properties cannot be replicated")
2420     Иначе
2422       Возвращает LOCTEXT("VariableReplicateDisabledDefault_Tooltip", "This property type cannot be replicated")
```

<a id="sym-1042219"></a>

## FBlueprintVarActionDetails::OnGetConfigVariableCheckboxState

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2427 · function

```
ECheckBoxState FBlueprintVarActionDetails::OnGetConfigVariableCheckboxState() const
```

AST · строки 2427–2443

```
2429 Объявляет — UBlueprint* BlueprintObj = GetPropertyOwnerBlueprint();
2430 Объявляет — const FName VarName = CachedVariableName;
2431 Объявляет — ECheckBoxState CheckboxValue = ECheckBoxState::Unchecked;
2433 Если ( BlueprintObj && VarName != NAME_None )
2435   Объявляет — const int32 VarIndex = FBlueprintEditorUtils::FindNewVariableIndex( BlueprintObj, VarName );
2437   Если ( VarIndex != INDEX_NONE && BlueprintObj->NewVariables[ VarIndex ].PropertyFlags & CPF_Config )
2439     Записывает в CheckboxValue значение ECheckBoxState::Checked
2442 Возвращает CheckboxValue
```

<a id="sym-1042220"></a>

## FBlueprintVarActionDetails::OnSetConfigVariableState

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2445 · function

```
void FBlueprintVarActionDetails::OnSetConfigVariableState(ECheckBoxState InNewState)
```

AST · строки 2445–2467

```
2447 Объявляет — UBlueprint* BlueprintObj = GetBlueprintObj();
2448 Объявляет — const FName VarName = CachedVariableName;
2450 Если ( BlueprintObj && VarName != NAME_None )
2452   Объявляет — const int32 VarIndex = FBlueprintEditorUtils::FindNewVariableIndex( BlueprintObj, VarName );
2454   Если ( VarIndex != INDEX_NONE )
2456     Если ( InNewState == ECheckBoxState::Checked )
2458       Обновляет BlueprintObj->NewVariables[ VarIndex ].PropertyFlags операцией |= с CPF_Config
2460     Иначе
2462       Обновляет BlueprintObj->NewVariables[ VarIndex ].PropertyFlags операцией &= с ~CPF_Config
2464     Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified( BlueprintObj )
```

<a id="sym-1042221"></a>

## FBlueprintVarActionDetails::ExposeConfigVisibility

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2469 · function

```
EVisibility FBlueprintVarActionDetails::ExposeConfigVisibility() const
```

AST · строки 2469–2480

```
2471 Объявляет — FProperty* Property = CachedVariableProperty.Get();
2472 Если (Property)
2474   Если (IsABlueprintVariable(Property) && IsAUserVariable(Property))
2476     Возвращает EVisibility::Visible
2479 Возвращает EVisibility::Collapsed
```

<a id="sym-1042222"></a>

## FBlueprintVarActionDetails::IsConfigCheckBoxEnabled

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2482 · function

```
bool FBlueprintVarActionDetails::IsConfigCheckBoxEnabled() const
```

AST · строки 2482–2495

```
2484 Объявляет — bool bEnabled = IsVariableInBlueprint();
2485 Если (bEnabled && CachedVariableProperty.IsValid())
2487   Если (FProperty* VariableProperty = CachedVariableProperty.Get())
2490     Записывает в bEnabled значение VariableProperty->IsA<FClassProperty>() || VariableProperty->IsA<FSoftClassProperty>() || VariableProperty->IsA<FSoftObjectProperty>() || (!VariableProperty->IsA<FObjectPropertyBase>() && !VariableProperty->IsA<FInterfaceProperty>())
2494 Возвращает bEnabled
```

<a id="sym-1042223"></a>

## FBlueprintVarActionDetails::OnGetMetaKeyValue

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2497 · function

```
FText FBlueprintVarActionDetails::OnGetMetaKeyValue(FName Key) const
```

AST · строки 2497–2511

```
2499 Объявляет — FName VarName = CachedVariableName;
2500 Если (VarName != NAME_None)
2502   Если ( UBlueprint* BlueprintObj = GetPropertyOwnerBlueprint() )
2504     Объявляет — FString Result;
2505     Вызывает FBlueprintEditorUtils::GetBlueprintVariableMetaData(BlueprintObj, VarName, GetLocalVariableScope(CachedVariableProperty.Get()), Key, /*out*/ Result)
2507     Возвращает FText::FromString(Result)
2510 Возвращает FText()
```

<a id="sym-1042224"></a>

## FBlueprintVarActionDetails::OnMetaKeyValueChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2513 · function

```
void FBlueprintVarActionDetails::OnMetaKeyValueChanged(const FText & NewMinValue,ETextCommit::Type CommitInfo,FName Key)
```

AST · строки 2513–2523

```
2515 Объявляет — FName VarName = CachedVariableName;
2516 Если (VarName != NAME_None)
2518   Если ((CommitInfo == ETextCommit::OnEnter) || (CommitInfo == ETextCommit::OnUserMovedFocus))
2520     Вызывает FBlueprintEditorUtils::SetBlueprintVariableMetaData(GetBlueprintObj(), VarName, GetLocalVariableScope(CachedVariableProperty.Get()), Key, NewMinValue.ToString())
```

<a id="sym-1042225"></a>

## FBlueprintVarActionDetails::RangeVisibility

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2525 · function

```
EVisibility FBlueprintVarActionDetails::RangeVisibility() const
```

AST · строки 2525–2546

```
2527 Объявляет — FProperty* VariableProperty = CachedVariableProperty.Get();
2528 Если (VariableProperty)
2530   Объявляет — const bool bIsInteger = VariableProperty->IsA(FIntProperty::StaticClass());
2531   Объявляет — const bool bIsNonEnumByte = (VariableProperty->IsA(FByteProperty::StaticClass()) && CastField<const FByteProperty>(VariableProperty)->Enum == nullptr);
2532   Объявляет — const bool bIsReal = (VariableProperty->IsA(FFloatProperty::StaticClass()) || VariableProperty->IsA(FDoubleProperty::StaticClass()));
2536   Объявляет — const FStructProperty* StructProp = CastField<FStructProperty>(VariableProperty);
2537   Объявляет — const UStruct* InnerStruct = StructProp ? StructProp->Struct.Get() : nullptr;
2538   Объявляет — const bool bIsSupportedStruct = InnerStruct ? RangeVisibilityUtils::StructsSupportingRangeVisibility.Contains(InnerStruct->GetFName()) : false;
2540   Если (IsABlueprintVariable(VariableProperty) && (bIsInteger || bIsNonEnumByte || bIsReal || bIsSupportedStruct))
2542     Возвращает EVisibility::Visible
2545 Возвращает EVisibility::Collapsed
```

<a id="sym-1042226"></a>

## FBlueprintVarActionDetails::BitmaskVisibility

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2548 · function

```
EVisibility FBlueprintVarActionDetails::BitmaskVisibility() const
```

AST · строки 2548–2557

```
2550 Объявляет — FProperty* VariableProperty = CachedVariableProperty.Get();
2551 Если (VariableProperty && IsABlueprintVariable(VariableProperty) && VariableProperty->IsA(FIntProperty::StaticClass()))
2553   Возвращает EVisibility::Visible
2556 Возвращает EVisibility::Collapsed
```

<a id="sym-1042227"></a>

## FBlueprintVarActionDetails::OnBitmaskCheckboxState

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2559 · function

```
ECheckBoxState FBlueprintVarActionDetails::OnBitmaskCheckboxState() const
```

AST · строки 2559–2567

```
2561 Объявляет — FProperty* Property = CachedVariableProperty.Get();
2562 Если (Property)
2564   Возвращает (Property && Property->HasMetaData(FBlueprintMetadata::MD_Bitmask)) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
2566 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1042228"></a>

## FBlueprintVarActionDetails::OnBitmaskChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2569 · function

```
void FBlueprintVarActionDetails::OnBitmaskChanged(ECheckBoxState InNewState)
```

AST · строки 2569–2610

```
2571 Объявляет — const FName VarName = CachedVariableName;
2572 Если (VarName != NAME_None)
2574   Объявляет — UBlueprint* LocalBlueprint = GetBlueprintObj();
2576   Объявляет — const bool bIsBitmask = (InNewState == ECheckBoxState::Checked);
2577   Если (bIsBitmask)
2579     Вызывает FBlueprintEditorUtils::SetBlueprintVariableMetaData(LocalBlueprint, VarName, nullptr, FBlueprintMetadata::MD_Bitmask, TEXT(""))
2581   Иначе
2583     Вызывает FBlueprintEditorUtils::RemoveBlueprintVariableMetaData(LocalBlueprint, VarName, nullptr, FBlueprintMetadata::MD_Bitmask)
2587   Если (LocalBlueprint->GeneratedClass)
2589     Объявляет — UObject* CDO = LocalBlueprint->GeneratedClass->GetDefaultObject(false);
2590     Объявляет — FProperty* VarProperty = FindFProperty<FProperty>(LocalBlueprint->GeneratedClass, VarName);
2592     Если (CDO != nullptr && VarProperty != nullptr)
2594       Вызывает VarProperty->InitializeValue_InContainer(CDO)
2598   Объявляет — TArray<UK2Node_Variable*> VariableNodes;
2599   Вызывает FBlueprintEditorUtils::GetAllNodesOfClass<UK2Node_Variable>(GetBlueprintObj(), VariableNodes)
2601   Цикл — for (TArray<UK2Node_Variable*>::TConstIterator NodeIt(VariableNodes); NodeIt; ++NodeIt)
2603     Объявляет — UK2Node_Variable* CurrentNode = *NodeIt;
2604     Если (VarName == CurrentNode->GetVarName())
2606       Вызывает CurrentNode->ReconstructNode()
```

<a id="sym-1042229"></a>

## FBlueprintVarActionDetails::GetBitmaskEnumTypePath

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2612 · function

```
TSharedPtr<FTopLevelAssetPath> FBlueprintVarActionDetails::GetBitmaskEnumTypePath() const
```

AST · строки 2612–2635

```
2614 Объявляет — TSharedPtr<FTopLevelAssetPath> Result;
2615 Объявляет — const FName VarName = CachedVariableName;
2617 Если (BitmaskEnumTypePaths.Num() > 0 && VarName != NAME_None)
2619   Записывает в Result значение BitmaskEnumTypePaths[0]
2621   Объявляет — FString OutValue;
2622   Вызывает FBlueprintEditorUtils::GetBlueprintVariableMetaData(GetBlueprintObj(), VarName, nullptr, FBlueprintMetadata::MD_BitmaskEnum, OutValue)
2624   Цикл — for (int32 i = 1; i < BitmaskEnumTypePaths.Num(); ++i)
2626     Если (OutValue == BitmaskEnumTypePaths[i]->ToString())
2628       Записывает в Result значение BitmaskEnumTypePaths[i]
2629       Выходит из ближайшего цикла или switch — break;
2634 Возвращает Result
```

<a id="sym-1042230"></a>

## FBlueprintVarActionDetails::OnBitmaskEnumTypeChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2637 · function

```
void FBlueprintVarActionDetails::OnBitmaskEnumTypeChanged(TSharedPtr<FTopLevelAssetPath> ItemSelected,ESelectInfo::Type SelectInfo)
```

AST · строки 2637–2677

```
2639 Объявляет — const FName VarName = CachedVariableName;
2640 Если (VarName != NAME_None)
2642   Объявляет — UBlueprint* LocalBlueprint = GetBlueprintObj();
2644   Если (ItemSelected == BitmaskEnumTypePaths[0])
2646     Вызывает FBlueprintEditorUtils::RemoveBlueprintVariableMetaData(LocalBlueprint, VarName, nullptr, FBlueprintMetadata::MD_BitmaskEnum)
2648   Иначе
2648     Если (ItemSelected.IsValid())
2650       Вызывает FBlueprintEditorUtils::SetBlueprintVariableMetaData(LocalBlueprint, VarName, nullptr, FBlueprintMetadata::MD_BitmaskEnum, ItemSelected->ToString())
2654   Если (LocalBlueprint->GeneratedClass)
2656     Объявляет — UObject* CDO = LocalBlueprint->GeneratedClass->GetDefaultObject(false);
2657     Объявляет — FProperty* VarProperty = FindFProperty<FProperty>(LocalBlueprint->GeneratedClass, VarName);
2659     Если (CDO != nullptr && VarProperty != nullptr)
2661       Вызывает VarProperty->InitializeValue_InContainer(CDO)
2665   Объявляет — TArray<UK2Node_Variable*> VariableNodes;
2666   Вызывает FBlueprintEditorUtils::GetAllNodesOfClass<UK2Node_Variable>(GetBlueprintObj(), VariableNodes)
2668   Цикл — for (TArray<UK2Node_Variable*>::TConstIterator NodeIt(VariableNodes); NodeIt; ++NodeIt)
2670     Объявляет — UK2Node_Variable* CurrentNode = *NodeIt;
2671     Если (VarName == CurrentNode->GetVarName())
2673       Вызывает CurrentNode->ReconstructNode()
```

<a id="sym-1042231"></a>

## FBlueprintVarActionDetails::GenerateBitmaskEnumTypeWidget

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2679 · function

```
TSharedRef<SWidget> FBlueprintVarActionDetails::GenerateBitmaskEnumTypeWidget(TSharedPtr<FTopLevelAssetPath> Item)
```

AST · строки 2679–2685

```
2681 Вызывает check(Item.IsValid())
2683 Возвращает SNew(STextBlock) .Text(FText::FromName(Item->GetAssetName()))
```

<a id="sym-1042232"></a>

## FBlueprintVarActionDetails::GetBitmaskEnumTypeName

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2687 · function

```
FText FBlueprintVarActionDetails::GetBitmaskEnumTypeName() const
```

AST · строки 2687–2691

```
2689 Объявляет — const TSharedPtr<FTopLevelAssetPath> BitmaskEnumTypePath = GetBitmaskEnumTypePath();
2690 Возвращает BitmaskEnumTypePath? FText::FromName(BitmaskEnumTypePath->GetAssetName()) : FText()
```

<a id="sym-1042233"></a>

## FBlueprintVarActionDetails::GetVariableReplicationType

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2693 · function

```
TSharedPtr<FString> FBlueprintVarActionDetails::GetVariableReplicationType() const
```

AST · строки 2693–2731

```
2695 Объявляет — EVariableReplication::Type VariableReplication = EVariableReplication::None;
2697 Объявляет — uint64 PropFlags = 0;
2698 Объявляет — FProperty* VariableProperty = CachedVariableProperty.Get();
2700 Если (VariableProperty && (IsVariableInBlueprint() || IsVariableInheritedByBlueprint()))
2702   Объявляет — UBlueprint* BlueprintObj = GetPropertyOwnerBlueprint();
2703   Если (BlueprintObj != nullptr)
2705     Объявляет — uint64 *PropFlagPtr = FBlueprintEditorUtils::GetBlueprintVariablePropertyFlags(BlueprintObj, VariableProperty->GetFName());
2707     Если (PropFlagPtr != NULL)
2709       Записывает в PropFlags значение *PropFlagPtr
2710       Объявляет — bool IsReplicated = (PropFlags & CPF_Net) > 0;
2711       Объявляет — bool bHasRepNotify = FBlueprintEditorUtils::GetBlueprintVariableRepNotifyFunc(BlueprintObj, VariableProperty->GetFName()) != NAME_None;
2712       Если (bHasRepNotify)
2715         Объявляет — UClass* GenClass = GetPropertyOwnerBlueprint()->SkeletonGeneratedClass;
2716         Объявляет — UFunction* OnRepFunc = GenClass->FindFunctionByName(FBlueprintEditorUtils::GetBlueprintVariableRepNotifyFunc(BlueprintObj, VariableProperty->GetFName()));
2717         Если (OnRepFunc == NULL || OnRepFunc->NumParms != 0 || OnRepFunc->GetReturnProperty() != NULL)
2719           Записывает в bHasRepNotify значение false
2720           Вызывает ReplicationOnRepFuncChanged(FName(NAME_None).ToString())
2724       Записывает в VariableReplication значение !IsReplicated ? EVariableReplication::None : bHasRepNotify ? EVariableReplication::RepNotify : EVariableReplication::Replicated
2730 Возвращает ReplicationOptions[(int32)VariableReplication]
```

<a id="sym-1042234"></a>

## FBlueprintVarActionDetails::OnChangeReplication

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2733 · function

```
void FBlueprintVarActionDetails::OnChangeReplication(TSharedPtr<FString> ItemSelected,ESelectInfo::Type SelectInfo)
```

AST · строки 2733–2795

```
2735 Объявляет — int32 NewSelection;
2736 Объявляет — bool bFound = ReplicationOptions.Find(ItemSelected, NewSelection);
2737 Вызывает check(bFound && NewSelection != INDEX_NONE)
2739 Объявляет — EVariableReplication::Type VariableReplication = (EVariableReplication::Type)NewSelection;
2741 Объявляет — FProperty* VariableProperty = CachedVariableProperty.Get();
2743 Объявляет — UBlueprint* const BlueprintObj = GetBlueprintObj();
2744 Объявляет — const FName VarName = CachedVariableName;
2745 Объявляет — int32 VarIndex = INDEX_NONE;
2746 Если (BlueprintObj && VarName != NAME_None)
2748   Записывает в VarIndex значение FBlueprintEditorUtils::FindNewVariableIndex(BlueprintObj, VarName)
2751 Если (VariableProperty)
2753   Объявляет — uint64 *PropFlagPtr = FBlueprintEditorUtils::GetBlueprintVariablePropertyFlags(GetBlueprintObj(), VariableProperty->GetFName());
2754   Если (PropFlagPtr != NULL)
2756     Выбор ветви — switch(VariableReplication)
2758       Ветка EVariableReplication::None
2759         Обновляет *PropFlagPtr операцией &= с ~CPF_Net
2760         Вызывает ReplicationOnRepFuncChanged(FName(NAME_None).ToString())
2763         Если (VarIndex != INDEX_NONE)
2765           Записывает в BlueprintObj->NewVariables[VarIndex].ReplicationCondition значение COND_None
2768         Выходит из ближайшего цикла или switch — break;
2770       Ветка EVariableReplication::Replicated
2771         Обновляет *PropFlagPtr операцией |= с CPF_Net
2772         Вызывает ReplicationOnRepFuncChanged(FName(NAME_None).ToString())
2773         Выходит из ближайшего цикла или switch — break;
2775       Ветка EVariableReplication::RepNotify
2776         Обновляет *PropFlagPtr операцией |= с CPF_Net
2777         Объявляет — FString NewFuncName = FString::Printf(TEXT("OnRep_%s"), *VariableProperty->GetName());
2778         Объявляет — UEdGraph* FuncGraph = FindObject<UEdGraph>(BlueprintObj, *NewFuncName);
2779         Если (!FuncGraph)
2781           Записывает в FuncGraph значение FBlueprintEditorUtils::CreateNewGraph(BlueprintObj, FName(*NewFuncName), UEdGraph::StaticClass(), UEdGraphSchema_K2::StaticClass())
2782           Вызывает FBlueprintEditorUtils::AddFunctionGraph<UClass>(BlueprintObj, FuncGraph, false, NULL)
2785         Если (FuncGraph)
2787           Вызывает ReplicationOnRepFuncChanged(NewFuncName)
2789         Выходит из ближайшего цикла или switch — break;
2792     Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(BlueprintObj)
```

<a id="sym-1042235"></a>

## FBlueprintVarActionDetails::ReplicationOnRepFuncChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2797 · function

```
void FBlueprintVarActionDetails::ReplicationOnRepFuncChanged(const FString & NewOnRepFunc) const
```

AST · строки 2797–2819

```
2799 Объявляет — FName NewFuncName = FName(*NewOnRepFunc);
2800 Объявляет — FProperty* VariableProperty = CachedVariableProperty.Get();
2802 Если (VariableProperty)
2804   Вызывает FBlueprintEditorUtils::SetBlueprintVariableRepNotifyFunc(GetBlueprintObj(), VariableProperty->GetFName(), NewFuncName)
2805   Объявляет — uint64 *PropFlagPtr = FBlueprintEditorUtils::GetBlueprintVariablePropertyFlags(GetBlueprintObj(), VariableProperty->GetFName());
2806   Если (PropFlagPtr != NULL)
2808     Если (NewFuncName != NAME_None)
2810       Обновляет *PropFlagPtr операцией |= с CPF_RepNotify
2811       Обновляет *PropFlagPtr операцией |= с CPF_Net
2813     Иначе
2815       Обновляет *PropFlagPtr операцией &= с ~CPF_RepNotify
```

<a id="sym-1042236"></a>

## FBlueprintVarActionDetails::ReplicationVisibility

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2821 · function

```
EVisibility FBlueprintVarActionDetails::ReplicationVisibility() const
```

AST · строки 2821–2832

```
2823 Объявляет — FProperty* VariableProperty = CachedVariableProperty.Get();
2824 Если (VariableProperty)
2826   Если (IsAUserVariable(VariableProperty) && IsABlueprintVariable(VariableProperty))
2828     Возвращает EVisibility::Visible
2831 Возвращает EVisibility::Collapsed
```

<a id="sym-1042237"></a>

## FBlueprintVarActionDetails::BuildEventsMenuForVariable

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2834 · function

```
TSharedRef<SWidget> FBlueprintVarActionDetails::BuildEventsMenuForVariable() const
```

AST · строки 2834–2853

```
2836 Если (MyBlueprint.IsValid())
2838   Объявляет — TSharedPtr<SMyBlueprint> MyBlueprintPtr = MyBlueprint.Pin();
2839   Объявляет — FEdGraphSchemaAction_K2Var* Variable = MyBlueprintPtr->SelectionAsVar();
2840   Объявляет — FObjectProperty* ComponentProperty = Variable ? CastField<FObjectProperty>(Variable->GetProperty()) : NULL;
2841   Объявляет — TWeakPtr<FBlueprintEditor> BlueprintEditorPtr = MyBlueprintPtr->GetBlueprintEditor();
2842   Если ( BlueprintEditorPtr.IsValid() && ComponentProperty )
2844     Объявляет — TSharedPtr<SSubobjectBlueprintEditor> Editor = StaticCastSharedPtr<SSubobjectBlueprintEditor>(BlueprintEditorPtr.Pin()->GetSubobjectEditor());
2845     Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
2846     Вызывает Editor->BuildMenuEventsSection( MenuBuilder, BlueprintEditorPtr.Pin()->GetBlueprintObj(), ComponentProperty->PropertyClass, FCanExecuteAction::CreateSP(BlueprintEditorPtr.Pin().Get(), &FBlueprintEditor::InEditingMode), FGetSelectedObjectsDelegate::CreateSP(MyBlueprintPtr.Get(), &SMyBlueprint::GetSelectedItemsForContextMenu))
2849     Возвращает MenuBuilder.MakeWidget()
2852 Возвращает SNullWidget::NullWidget
```

<a id="sym-1042238"></a>

## FBlueprintVarActionDetails::OnPostEditorRefresh

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2855 · function

```
void FBlueprintVarActionDetails::OnPostEditorRefresh()
```

AST · строки 2855–2859

```
2857 Записывает в CachedVariableProperty значение SelectionAsProperty()
2858 Записывает в CachedVariableName значение GetVariableName()
```

<a id="sym-1042239"></a>

## FBlueprintVarActionDetails::GetTransientVisibility

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2861 · function

```
EVisibility FBlueprintVarActionDetails::GetTransientVisibility() const
```

AST · строки 2861–2872

```
2863 Объявляет — FProperty* VariableProperty = CachedVariableProperty.Get();
2864 Если (VariableProperty)
2866   Если (IsABlueprintVariable(VariableProperty) && IsAUserVariable(VariableProperty))
2868     Возвращает EVisibility::Visible
2871 Возвращает EVisibility::Collapsed
```

<a id="sym-1042240"></a>

## FBlueprintVarActionDetails::OnGetTransientCheckboxState

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2874 · function

```
ECheckBoxState FBlueprintVarActionDetails::OnGetTransientCheckboxState() const
```

AST · строки 2874–2882

```
2876 Объявляет — FProperty* Property = CachedVariableProperty.Get();
2877 Если (Property)
2879   Возвращает (Property && Property->HasAnyPropertyFlags(CPF_Transient)) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
2881 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1042241"></a>

## FBlueprintVarActionDetails::OnTransientChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2884 · function

```
void FBlueprintVarActionDetails::OnTransientChanged(ECheckBoxState InNewState)
```

AST · строки 2884–2892

```
2886 Объявляет — FProperty* Property = CachedVariableProperty.Get();
2887 Если (Property)
2889   Объявляет — const bool bTransientFlag = (InNewState == ECheckBoxState::Checked);
2890   Вызывает FBlueprintEditorUtils::SetVariableTransientFlag(GetBlueprintObj(), Property->GetFName(), bTransientFlag)
```

<a id="sym-1042242"></a>

## FBlueprintVarActionDetails::GetSaveGameVisibility

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2894 · function

```
EVisibility FBlueprintVarActionDetails::GetSaveGameVisibility() const
```

AST · строки 2894–2905

```
2896 Объявляет — FProperty* VariableProperty = CachedVariableProperty.Get();
2897 Если (VariableProperty)
2899   Если (IsABlueprintVariable(VariableProperty) && IsAUserVariable(VariableProperty))
2901     Возвращает EVisibility::Visible
2904 Возвращает EVisibility::Collapsed
```

<a id="sym-1042243"></a>

## FBlueprintVarActionDetails::OnGetSaveGameCheckboxState

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2907 · function

```
ECheckBoxState FBlueprintVarActionDetails::OnGetSaveGameCheckboxState() const
```

AST · строки 2907–2915

```
2909 Объявляет — FProperty* Property = CachedVariableProperty.Get();
2910 Если (Property)
2912   Возвращает (Property && Property->HasAnyPropertyFlags(CPF_SaveGame)) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
2914 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1042244"></a>

## FBlueprintVarActionDetails::OnSaveGameChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2917 · function

```
void FBlueprintVarActionDetails::OnSaveGameChanged(ECheckBoxState InNewState)
```

AST · строки 2917–2925

```
2919 Объявляет — FProperty* Property = CachedVariableProperty.Get();
2920 Если (Property)
2922   Объявляет — const bool bSaveGameFlag = (InNewState == ECheckBoxState::Checked);
2923   Вызывает FBlueprintEditorUtils::SetVariableSaveGameFlag(GetBlueprintObj(), Property->GetFName(), bSaveGameFlag)
```

<a id="sym-1042245"></a>

## FBlueprintVarActionDetails::GetAdvancedDisplayVisibility

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2927 · function

```
EVisibility FBlueprintVarActionDetails::GetAdvancedDisplayVisibility() const
```

AST · строки 2927–2938

```
2929 Объявляет — FProperty* VariableProperty = CachedVariableProperty.Get();
2930 Если (VariableProperty)
2932   Если (IsABlueprintVariable(VariableProperty) && IsAUserVariable(VariableProperty))
2934     Возвращает EVisibility::Visible
2937 Возвращает EVisibility::Collapsed
```

<a id="sym-1042246"></a>

## FBlueprintVarActionDetails::OnGetAdvancedDisplayCheckboxState

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2940 · function

```
ECheckBoxState FBlueprintVarActionDetails::OnGetAdvancedDisplayCheckboxState() const
```

AST · строки 2940–2948

```
2942 Объявляет — FProperty* Property = CachedVariableProperty.Get();
2943 Если (Property)
2945   Возвращает (Property && Property->HasAnyPropertyFlags(CPF_AdvancedDisplay)) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
2947 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1042247"></a>

## FBlueprintVarActionDetails::OnAdvancedDisplayChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2950 · function

```
void FBlueprintVarActionDetails::OnAdvancedDisplayChanged(ECheckBoxState InNewState)
```

AST · строки 2950–2957

```
2952 Если (FProperty* Property = CachedVariableProperty.Get())
2954   Объявляет — const bool bAdvancedFlag = (InNewState == ECheckBoxState::Checked);
2955   Вызывает FBlueprintEditorUtils::SetVariableAdvancedDisplayFlag(GetBlueprintObj(), Property->GetFName(), bAdvancedFlag)
```

<a id="sym-1042248"></a>

## FBlueprintVarActionDetails::GetMultilineVisibility

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2959 · function

```
EVisibility FBlueprintVarActionDetails::GetMultilineVisibility() const
```

AST · строки 2959–2987

```
2961 Объявляет — FProperty* VariableProperty = nullptr;
2962 Если (FProperty* RawVariableProperty = CachedVariableProperty.Get())
2964   Если (IsABlueprintVariable(RawVariableProperty))
2966     Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(RawVariableProperty))
2968       Записывает в VariableProperty значение ArrayProperty->Inner
2970     Иначе
2970       Если (const FSetProperty* SetProperty = CastField<FSetProperty>(RawVariableProperty))
2972         Записывает в VariableProperty значение SetProperty->ElementProp
2974       Иначе
2974         Если (const FMapProperty* MapProperty = CastField<FMapProperty>(RawVariableProperty))
2976           Записывает в VariableProperty значение MapProperty->ValueProp
2978         Иначе
2980           Записывает в VariableProperty значение RawVariableProperty
2985 Объявляет — const bool bCanBeMultiline = (VariableProperty != nullptr) && (VariableProperty->IsA(FTextProperty::StaticClass()) || VariableProperty->IsA(FStrProperty::StaticClass()));
2986 Возвращает bCanBeMultiline ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1042249"></a>

## FBlueprintVarActionDetails::OnGetMultilineCheckboxState

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2989 · function

```
ECheckBoxState FBlueprintVarActionDetails::OnGetMultilineCheckboxState() const
```

AST · строки 2989–2997

```
2991 Объявляет — FProperty* Property = CachedVariableProperty.Get();
2992 Если (Property)
2994   Возвращает (Property && Property->GetBoolMetaData(TEXT("MultiLine"))) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
2996 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1042250"></a>

## FBlueprintVarActionDetails::OnMultilineChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 2999 · function

```
void FBlueprintVarActionDetails::OnMultilineChanged(ECheckBoxState InNewState)
```

AST · строки 2999–3014

```
3001 Объявляет — FProperty* Property = CachedVariableProperty.Get();
3002 Если (Property)
3004   Объявляет — const bool bMultiline = (InNewState == ECheckBoxState::Checked);
3005   Если (bMultiline)
3007     Вызывает FBlueprintEditorUtils::SetBlueprintVariableMetaData(GetBlueprintObj(), Property->GetFName(), GetLocalVariableScope(CachedVariableProperty.Get()), TEXT("MultiLine"), TEXT("true"))
3009   Иначе
3011     Вызывает FBlueprintEditorUtils::RemoveBlueprintVariableMetaData(GetBlueprintObj(), Property->GetFName(), GetLocalVariableScope(CachedVariableProperty.Get()), TEXT("MultiLine"))
```

<a id="sym-1042251"></a>

## FBlueprintVarActionDetails::GetDeprecatedVisibility

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3016 · function

```
EVisibility FBlueprintVarActionDetails::GetDeprecatedVisibility() const
```

AST · строки 3016–3026

```
3018 Если (FProperty* VariableProperty = CachedVariableProperty.Get())
3020   Если (IsABlueprintVariable(VariableProperty) && IsAUserVariable(VariableProperty))
3022     Возвращает EVisibility::Visible
3025 Возвращает EVisibility::Collapsed
```

<a id="sym-1042252"></a>

## FBlueprintVarActionDetails::OnGetDeprecatedCheckboxState

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3028 · function

```
ECheckBoxState FBlueprintVarActionDetails::OnGetDeprecatedCheckboxState() const
```

AST · строки 3028–3031

```
3030 Возвращает IsVariableDeprecated() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1042253"></a>

## FBlueprintVarActionDetails::OnDeprecatedChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3033 · function

```
void FBlueprintVarActionDetails::OnDeprecatedChanged(ECheckBoxState InNewState)
```

AST · строки 3033–3041

```
3035 Объявляет — FProperty* Property = CachedVariableProperty.Get();
3036 Если (Property)
3038   Объявляет — const bool bDeprecatedFlag = (InNewState == ECheckBoxState::Checked);
3039   Вызывает FBlueprintEditorUtils::SetVariableDeprecatedFlag(GetBlueprintObj(), Property->GetFName(), bDeprecatedFlag)
```

<a id="sym-1042254"></a>

## FBlueprintVarActionDetails::GetDropDownOptionsVisibility

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3043 · function

```
EVisibility FBlueprintVarActionDetails::GetDropDownOptionsVisibility() const
```

AST · строки 3043–3057

```
3045 Если (FProperty* VariableProperty = CachedVariableProperty.Get())
3047   Объявляет — const bool bMatchingType = VariableProperty->IsA(FNameProperty::StaticClass()) || VariableProperty->IsA(FStrProperty::StaticClass());
3050   Если (bMatchingType && IsABlueprintVariable(VariableProperty) && IsAUserVariable(VariableProperty))
3052     Возвращает EVisibility::Visible
3056 Возвращает EVisibility::Collapsed
```

<a id="sym-1042255"></a>

## FBlueprintVarActionDetails::OnDropDownOptionSelectionChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3059 · function

```
void FBlueprintVarActionDetails::OnDropDownOptionSelectionChanged(TSharedPtr<FString> InString,ESelectInfo::Type)
```

Передаёт управление SetDropDownOptionsFunctionName с аргументами *InString. Сам вызов записан как отдельная инструкция.

AST · строки 3059–3063

```
3062 Вызывает SetDropDownOptionsFunctionName(*InString)
```

<a id="sym-1042256"></a>

## FBlueprintVarActionDetails::OnDropDownOptionTextChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3065 · function

```
void FBlueprintVarActionDetails::OnDropDownOptionTextChanged(const FText & Text,ETextCommit::Type)
```

AST · строки 3065–3068

```
3067 Вызывает SetDropDownOptionsFunctionName(Text.ToString())
```

<a id="sym-1042257"></a>

## FBlueprintVarActionDetails::GenerateDropDownOptionWidget

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3070 · function

```
TSharedRef<SWidget> FBlueprintVarActionDetails::GenerateDropDownOptionWidget(TSharedPtr<FString> InItem) const
```

AST · строки 3070–3075

```
3072 Возвращает SNew(STextBlock) .Text(FText::FromString(*InItem.Get())) .Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-1042258"></a>

## FBlueprintVarActionDetails::CollectDropDownOptions

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3077 · function

```
void FBlueprintVarActionDetails::CollectDropDownOptions()
```

AST · строки 3077–3147

```
3079 Вызывает DropDownFunctionOptions.Empty()
3081 Объявляет — const FProperty* VariableProperty = CachedVariableProperty.Get();
3082 Если (!VariableProperty)
3084   Завершает вызов без значения
3087 Цикл — for (TFieldIterator<UFunction> It(VariableProperty->GetOwner<UClass>(), EFieldIteratorFlags::IncludeSuper); It; ++It)
3089   Объявляет — const UFunction* Func = *It;
3092   Если (Func && !Func->HasMetaData(FBlueprintMetadata::MD_Latent))
3094     Объявляет — bool bSignatureValid = false;
3095     Цикл — for (TFieldIterator<FProperty> PropertyId(Func); PropertyId; ++PropertyId)
3097       Объявляет — FProperty* Property = *PropertyId;
3098       Если (!(Property->PropertyFlags & CPF_Parm))
3100         Переходит к следующей итерации — continue;
3104       Если (bSignatureValid)
3106         Записывает в bSignatureValid значение false
3107         Выходит из ближайшего цикла или switch — break;
3111       Если (!(Property->PropertyFlags & (CPF_ReturnParm | CPF_OutParm)))
3113         Выходит из ближайшего цикла или switch — break;
3117       Объявляет — const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property);
3118       Если (!ArrayProperty)
3120         Выходит из ближайшего цикла или switch — break;
3124       Если (!ArrayProperty->Inner->SameType(VariableProperty))
3126         Выходит из ближайшего цикла или switch — break;
3130       Записывает в bSignatureValid значение true
3133     Если (bSignatureValid)
3135       Вызывает DropDownFunctionOptions.Add(MakeShared<FString>(Func->GetName()))
3141 Вызывает DropDownFunctionOptions.Sort([](const TSharedPtr<FString>& A, const TSharedPtr<FString>& B) { return A->Compare(*B) < 0; })
3146 Вызывает DropDownFunctionOptions.Insert(MakeShared<FString>(BlueprintDocumentationDetailDefs::EmptyDropDownOptionName), 0)
```

<a id="sym-1042259"></a>

## FBlueprintVarActionDetails::CollectDropDownOptions::__anon967bf1260602

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3142 · function

```
FBlueprintVarActionDetails::CollectDropDownOptions::__anon967bf1260602(const TSharedPtr<FString>& A, const TSharedPtr<FString>& B)
```

Лямбда AST · строки 3142–3144

```
3141 Захват лямбды — []
3143 Возвращает A->Compare(*B) < 0
```

<a id="sym-1042260"></a>

## FBlueprintVarActionDetails::GetDropDownOptionDisplayText

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3149 · function

```
FText FBlueprintVarActionDetails::GetDropDownOptionDisplayText() const
```

AST · строки 3149–3152

```
3151 Возвращает FText::FromString(GetDropDownOptionsFunctionName())
```

<a id="sym-1042261"></a>

## FBlueprintVarActionDetails::GetDropDownOptionsFunctionName

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3154 · function

```
FString FBlueprintVarActionDetails::GetDropDownOptionsFunctionName() const
```

AST · строки 3154–3172

```
3156 Объявляет — const UBlueprint* PropertyBlueprint = GetPropertyOwnerBlueprint();
3157 Если (!PropertyBlueprint)
3159   Возвращает { }
3162 Объявляет — FString Value;
3163 Вызывает FBlueprintEditorUtils::GetBlueprintVariableMetaData( PropertyBlueprint, CachedVariableName, GetLocalVariableScope(CachedVariableProperty.Get()), FBlueprintMetadata::MD_GetOptions, Value )
3171 Возвращает Value
```

<a id="sym-1042262"></a>

## FBlueprintVarActionDetails::SetDropDownOptionsFunctionName

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3174 · function

```
void FBlueprintVarActionDetails::SetDropDownOptionsFunctionName(const FString & InFunctionName)
```

AST · строки 3174–3204

```
3176 Объявляет — UBlueprint* PropertyBlueprint = GetPropertyOwnerBlueprint();
3177 Если (!PropertyBlueprint)
3179   Завершает вызов без значения
3182 Если (!GetDropDownOptionsFunctionName().Equals(InFunctionName))
3184   Если (InFunctionName.IsEmpty() || InFunctionName == BlueprintDocumentationDetailDefs::EmptyDropDownOptionName)
3186     Вызывает FBlueprintEditorUtils::RemoveBlueprintVariableMetaData( PropertyBlueprint, CachedVariableName, GetLocalVariableScope(CachedVariableProperty.Get()), FBlueprintMetadata::MD_GetOptions )
3193   Иначе
3195     Вызывает FBlueprintEditorUtils::SetBlueprintVariableMetaData( PropertyBlueprint, CachedVariableName, GetLocalVariableScope(CachedVariableProperty.Get()), FBlueprintMetadata::MD_GetOptions, *InFunctionName )
```

<a id="sym-1042263"></a>

## FBlueprintVarActionDetails::GetDeprecationMessageText

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3206 · function

```
FText FBlueprintVarActionDetails::GetDeprecationMessageText() const
```

AST · строки 3206–3219

```
3208 Объявляет — FName VarName = CachedVariableName;
3209 Если (VarName != NAME_None)
3211   Если (UBlueprint* OwnerBlueprint = GetPropertyOwnerBlueprint())
3213     Объявляет — FString Result;
3214     Вызывает FBlueprintEditorUtils::GetBlueprintVariableMetaData(GetPropertyOwnerBlueprint(), VarName, GetLocalVariableScope(CachedVariableProperty.Get()), FBlueprintMetadata::MD_DeprecationMessage, Result)
3215     Возвращает FText::FromString(Result)
3218 Возвращает FText()
```

<a id="sym-1042264"></a>

## FBlueprintVarActionDetails::OnDeprecationMessageTextCommitted

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3221 · function

```
void FBlueprintVarActionDetails::OnDeprecationMessageTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit,FName VarName)
```

AST · строки 3221–3231

```
3223 Если (NewText.IsEmpty())
3225   Вызывает FBlueprintEditorUtils::RemoveBlueprintVariableMetaData(GetBlueprintObj(), VarName, GetLocalVariableScope(CachedVariableProperty.Get()), FBlueprintMetadata::MD_DeprecationMessage)
3227 Иначе
3229   Вызывает FBlueprintEditorUtils::SetBlueprintVariableMetaData(GetBlueprintObj(), VarName, GetLocalVariableScope(CachedVariableProperty.Get()), FBlueprintMetadata::MD_DeprecationMessage, NewText.ToString())
```

<a id="sym-1042265"></a>

## FBlueprintVarActionDetails::IsTooltipEditVisible

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3233 · function

```
EVisibility FBlueprintVarActionDetails::IsTooltipEditVisible() const
```

AST · строки 3233–3244

```
3235 Объявляет — FProperty* VariableProperty = CachedVariableProperty.Get();
3236 Если (VariableProperty)
3238   Если ((IsABlueprintVariable(VariableProperty) && IsAUserVariable(VariableProperty)) || IsALocalVariable(VariableProperty))
3240     Возвращает EVisibility::Visible
3243 Возвращает EVisibility::Collapsed
```

<a id="sym-1042266"></a>

## FBlueprintVarActionDetails::OnBrowseToVarType

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3246 · function

```
void FBlueprintVarActionDetails::OnBrowseToVarType() const
```

AST · строки 3246–3261

```
3248 Объявляет — FEdGraphPinType PinType = OnGetVarType();
3249 Если (const UObject* Object = PinType.PinSubCategoryObject.Get())
3251   Если (Object->IsAsset())
3253     Объявляет — FAssetData AssetData(Object, false);
3254     Если (AssetData.IsValid())
3256       Объявляет — TArray<FAssetData> AssetDataList = { AssetData };
3257       Вызывает GEditor->SyncBrowserToObjects(AssetDataList)
```

<a id="sym-1042267"></a>

## FBlueprintVarActionDetails::CanBrowseToVarType

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3263 · function

```
bool FBlueprintVarActionDetails::CanBrowseToVarType() const
```

AST · строки 3263–3279

```
3265 Объявляет — FEdGraphPinType PinType = OnGetVarType();
3266 Если (const UObject* Object = PinType.PinSubCategoryObject.Get())
3268   Если (Object->IsAsset())
3270     Объявляет — FAssetData AssetData(Object, false);
3271     Если (AssetData.IsValid())
3273       Возвращает true
3278 Возвращает false
```

<a id="sym-1042268"></a>

## FBlueprintVarActionDetails::OnFinishedChangingVariable

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3281 · function

```
void FBlueprintVarActionDetails::OnFinishedChangingVariable(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 3281–3289

```
3283 Если (InPropertyChangedEvent.GetNumObjectsBeingEdited() == 0)
3285   Завершает вызов без значения
3288 Вызывает ImportNamespacesForPropertyValue(InPropertyChangedEvent.MemberProperty, InPropertyChangedEvent.GetObjectBeingEdited(0))
```

<a id="sym-1042269"></a>

## FBlueprintVarActionDetails::OnFinishedChangingLocalVariable

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3291 · function

```
void FBlueprintVarActionDetails::OnFinishedChangingLocalVariable(const FPropertyChangedEvent & InPropertyChangedEvent,TSharedPtr<FStructOnScope> InStructData,TWeakObjectPtr<UK2Node_EditablePinBase> InEntryNode)
```

AST · строки 3291–3337

```
3293 Если (!InPropertyChangedEvent.MemberProperty || !InPropertyChangedEvent.MemberProperty->GetOwnerStruct() || !InPropertyChangedEvent.MemberProperty->GetOwnerStruct()->IsA<UFunction>())
3297   Завершает вызов без значения
3301 Объявляет — const FProperty* DirectProperty = InPropertyChangedEvent.MemberProperty;
3302 Цикл с условием — while (!DirectProperty->GetOwner<const UFunction>())
3304   Записывает в DirectProperty значение DirectProperty->GetOwnerChecked<const FProperty>()
3307 Объявляет — FString DefaultValueString;
3308 Объявляет — bool bDefaultValueSet = false;
3310 Если (InStructData.IsValid())
3312   Объявляет — UK2Node_FunctionEntry* FuncEntry = Cast<UK2Node_FunctionEntry>(InEntryNode.Get());
3314   Записывает в bDefaultValueSet значение FBlueprintEditorUtils::PropertyValueToString(DirectProperty, InStructData->GetStructMemory(), DefaultValueString, FuncEntry)
3316   Если (bDefaultValueSet)
3319     Перебор — for (FBPVariableDescription& LocalVar : FuncEntry->LocalVariables)
3321       Если (LocalVar.VarName == DirectProperty->GetFName() && LocalVar.DefaultValue != DefaultValueString)
3323         Объявляет — const FScopedTransaction Transaction(LOCTEXT("ChangeDefaults", "Change Defaults"));
3325         Вызывает FuncEntry->Modify()
3326         Вызывает GetBlueprintObj()->Modify()
3327         Записывает в LocalVar.DefaultValue значение DefaultValueString
3328         Вызывает FuncEntry->RefreshFunctionVariableCache()
3329         Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(GetBlueprintObj())
3330         Выходит из ближайшего цикла или switch — break;
3335   Вызывает ImportNamespacesForPropertyValue(DirectProperty, InStructData->GetStructMemory())
```

<a id="sym-1042270"></a>

## FBlueprintVarActionDetails::ImportNamespacesForPropertyValue

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3339 · function

```
void FBlueprintVarActionDetails::ImportNamespacesForPropertyValue(const FProperty * InProperty,const void * InContainer)
```

AST · строки 3339–3353

```
3342 Объявляет — TSharedPtr<SMyBlueprint> MyBlueprintPtr = MyBlueprint.Pin();
3343 Если (MyBlueprintPtr.IsValid())
3345   Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditor = MyBlueprintPtr->GetBlueprintEditor().Pin();
3346   Если (BlueprintEditor.IsValid())
3348     Объявляет — FBlueprintEditor::FImportNamespaceExParameters Params;
3349     Вызывает FBlueprintNamespaceUtilities::GetPropertyValueNamespaces(InProperty, InContainer, Params.NamespacesToImport)
3350     Вызывает BlueprintEditor->ImportNamespaceEx(Params)
```

<a id="sym-1042271"></a>

## FBlueprintVarActionDetails::IsVariableInheritedByBlueprint

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3355 · function

```
bool FBlueprintVarActionDetails::IsVariableInheritedByBlueprint() const
```

AST · строки 3355–3368

```
3357 Объявляет — UClass* PropertyOwnerClass = nullptr;
3358 Если (UBlueprint* PropertyOwnerBP = GetPropertyOwnerBlueprint())
3360   Записывает в PropertyOwnerClass значение PropertyOwnerBP->SkeletonGeneratedClass
3362 Иначе
3362   Если (CachedVariableProperty.IsValid())
3364     Записывает в PropertyOwnerClass значение CachedVariableProperty->GetOwnerClass()
3366 Объявляет — const UClass* SkeletonGeneratedClass = GetBlueprintObj()->SkeletonGeneratedClass;
3367 Возвращает SkeletonGeneratedClass && SkeletonGeneratedClass->IsChildOf(PropertyOwnerClass)
```

<a id="sym-1042272"></a>

## FBlueprintVarActionDetails::IsVariableDeprecated

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3370 · function

```
bool FBlueprintVarActionDetails::IsVariableDeprecated() const
```

AST · строки 3370–3375

```
3372 Объявляет — FProperty* Property = CachedVariableProperty.Get();
3374 Возвращает Property && Property->HasAnyPropertyFlags(CPF_Deprecated)
```

<a id="sym-1042273"></a>

## GatherAllResultNodes

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3377 · function

```
TArray<UK2Node_EditablePinBase * > GatherAllResultNodes(UK2Node_EditablePinBase * TargetNode)
```

AST · строки 3377–3389

```
3379 Если (UK2Node_FunctionResult* ResultNode = Cast<UK2Node_FunctionResult>(TargetNode))
3381   Возвращает (TArray<UK2Node_EditablePinBase*>)ResultNode->GetAllResultNodes()
3383 Объявляет — TArray<UK2Node_EditablePinBase*> Result;
3384 Если (TargetNode)
3386   Вызывает Result.Add(TargetNode)
3388 Возвращает Result
```

<a id="sym-1042274"></a>

## FBlueprintGraphArgumentDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3395 · prototype

```
FBlueprintGraphArgumentDragDropOp::DRAG_DROP_OPERATOR_TYPE(FBlueprintGraphArgumentDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1042275"></a>

## FBlueprintGraphArgumentDragDropOp::FBlueprintGraphArgumentDragDropOp

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3397 · function

```
FBlueprintGraphArgumentDragDropOp::FBlueprintGraphArgumentDragDropOp(UK2Node_EditablePinBase * InTargetNode,TWeakPtr<FUserPinInfo> InParamItemPtr)
```

AST · строки 3397–3402

```
3398 Инициализирует — : TargetNode(InTargetNode) , ParamItemPtr(InParamItemPtr)
3401 Записывает в MouseCursor значение EMouseCursor::GrabHandClosed
```

<a id="sym-1042276"></a>

## FBlueprintGraphArgumentDragDropOp::Init

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3404 · function

```
void FBlueprintGraphArgumentDragDropOp::Init()
```

AST · строки 3404–3409

```
3406 Вызывает SetValidTarget(false)
3407 Вызывает SetupDefaults()
3408 Вызывает Construct()
```

<a id="sym-1042277"></a>

## FBlueprintGraphArgumentDragDropOp::SetValidTarget

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3411 · function

```
void FBlueprintGraphArgumentDragDropOp::SetValidTarget(bool IsValidTarget)
```

AST · строки 3411–3427

```
3413 Объявляет — FText PinName = FText::FromName(ParamItemPtr.IsValid() ? ParamItemPtr.Pin()->PinName : NAME_None);
3414 Объявляет — FFormatNamedArguments Args;
3415 Вызывает Args.Add(TEXT("PinName"), PinName)
3417 Если (IsValidTarget)
3419   Записывает в CurrentHoverText значение FText::Format(LOCTEXT("MovePinHere", "Move '{PinName}' Here"), Args)
3420   Записывает в CurrentIconBrush значение FAppStyle::Get().GetBrush("Graph.ConnectorFeedback.OK")
3422 Иначе
3424   Записывает в CurrentHoverText значение FText::Format(LOCTEXT("CannotMovePinHere", "Cannot Move '{PinName}' Here"), Args)
3425   Записывает в CurrentIconBrush значение FAppStyle::Get().GetBrush("Graph.ConnectorFeedback.Error")
```

<a id="sym-1042278"></a>

## FBlueprintGraphArgumentDragDropOp::GetTargetNode

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3429 · function

```
UK2Node_EditablePinBase * FBlueprintGraphArgumentDragDropOp::GetTargetNode() const
```

AST · строки 3429–3432

```
3431 Возвращает TargetNode
```

<a id="sym-1042279"></a>

## FBlueprintGraphArgumentDragDropOp::GetParamItem

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3434 · function

```
TWeakPtr<FUserPinInfo> FBlueprintGraphArgumentDragDropOp::GetParamItem() const
```

AST · строки 3434–3437

```
3436 Возвращает ParamItemPtr
```

<a id="sym-1042280"></a>

## FBlueprintGraphArgumentDragDropHandler::FBlueprintGraphArgumentDragDropHandler

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3448 · function

```
FBlueprintGraphArgumentDragDropHandler::FBlueprintGraphArgumentDragDropHandler(TWeakPtr<FBaseBlueprintGraphActionDetails> InGraphActionDetailsPtr,UK2Node_EditablePinBase * InTargetNode,TWeakPtr<FUserPinInfo> InParamItemPtr)
```

AST · строки 3448–3456

```
3452 Инициализирует — : GraphActionDetailsPtr(InGraphActionDetailsPtr) , TargetNode(InTargetNode) , ParamItemPtr(InParamItemPtr)
3455 Пустое тело функции.
```

<a id="sym-1042281"></a>

## FBlueprintGraphArgumentDragDropHandler::CreateDragDropOperation

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3458 · function

```
TSharedPtr<FDragDropOperation> FBlueprintGraphArgumentDragDropHandler::CreateDragDropOperation() const
```

AST · строки 3458–3463

```
3460 Объявляет — TSharedPtr<FBlueprintGraphArgumentDragDropOp> DragOp = MakeShared<FBlueprintGraphArgumentDragDropOp>(TargetNode, ParamItemPtr);
3461 Вызывает DragOp->Init()
3462 Возвращает DragOp
```

<a id="sym-1042282"></a>

## FBlueprintGraphArgumentDragDropHandler::ComputeNewIndex

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3466 · function

```
int32 FBlueprintGraphArgumentDragDropHandler::ComputeNewIndex(int32 OriginalIndex,int32 DropOntoIndex,EItemDropZone DropZone)
```

AST · строки 3466–3483

```
3468 Вызывает check(DropZone != EItemDropZone::OntoItem)
3470 Объявляет — int32 NewIndex = DropOntoIndex;
3471 Если (DropZone == EItemDropZone::BelowItem)
3474   Операция — NewIndex++
3476 Если (OriginalIndex < NewIndex)
3479   Операция — NewIndex--
3482 Возвращает ensure(NewIndex >= 0) ? NewIndex : 0
```

<a id="sym-1042283"></a>

## FBlueprintGraphArgumentDragDropHandler::AcceptDrop

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3485 · function

```
bool FBlueprintGraphArgumentDragDropHandler::AcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone) const
```

AST · строки 3485–3525

```
3487 Объявляет — const TSharedPtr<FBlueprintGraphArgumentDragDropOp> DragOp = DragDropEvent.GetOperationAs<FBlueprintGraphArgumentDragDropOp>();
3488 Если (!DragOp.IsValid() || DragOp->GetTargetNode() != TargetNode)
3490   Возвращает false
3493 Если (!ensure(ParamItemPtr.IsValid()) || !ensure(DragOp->GetParamItem().IsValid()))
3495   Возвращает false
3499 Объявляет — const int32 OriginalParamIndex = DragOp->GetTargetNode()->UserDefinedPins.Find(DragOp->GetParamItem().Pin());
3500 Объявляет — const int32 OntoParamIndex = TargetNode->UserDefinedPins.Find(ParamItemPtr.Pin());
3501 Объявляет — const int32 NewParamIndex = ComputeNewIndex(OriginalParamIndex, OntoParamIndex, DropZone);
3502 Если (OriginalParamIndex == INDEX_NONE || OriginalParamIndex == NewParamIndex || NewParamIndex < 0 || NewParamIndex >= TargetNode->UserDefinedPins.Num())
3504   Возвращает false
3507 Объявляет — const FScopedTransaction Transaction(LOCTEXT("K2_MovePin", "Move Pin"));
3508 Объявляет — TArray<UK2Node_EditablePinBase*> TargetNodes = GatherAllResultNodes(TargetNode);
3509 Перебор — for (UK2Node_EditablePinBase* Node : TargetNodes)
3511   Вызывает Node->Modify()
3513   Объявляет — TSharedPtr<FUserPinInfo> ParamToMove = Node->UserDefinedPins[OriginalParamIndex];
3514   Вызывает Node->UserDefinedPins.RemoveAt(OriginalParamIndex)
3515   Вызывает Node->UserDefinedPins.Insert(ParamToMove, NewParamIndex)
3517   Объявляет — TSharedPtr<FBaseBlueprintGraphActionDetails> GraphActionDetails = GraphActionDetailsPtr.Pin();
3518   Если (GraphActionDetails.IsValid())
3520     Вызывает GraphActionDetails->OnParamsChanged(Node, true)
3524 Возвращает true
```

<a id="sym-1042284"></a>

## FBlueprintGraphArgumentDragDropHandler::CanAcceptDrop

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3527 · function

```
TOptional<EItemDropZone> FBlueprintGraphArgumentDragDropHandler::CanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone) const
```

AST · строки 3527–3550

```
3529 Объявляет — const TSharedPtr<FBlueprintGraphArgumentDragDropOp> DragOp = DragDropEvent.GetOperationAs<FBlueprintGraphArgumentDragDropOp>();
3530 Если (!DragOp.IsValid() || DragOp->GetTargetNode() != TargetNode)
3532   Возвращает TOptional<EItemDropZone>()
3537 Объявляет — const EItemDropZone OverrideZone = (DropZone == EItemDropZone::BelowItem) ? EItemDropZone::BelowItem : EItemDropZone::AboveItem;
3540 Объявляет — const int32 OriginalParamIndex = DragOp->GetTargetNode()->UserDefinedPins.Find(DragOp->GetParamItem().Pin());
3541 Объявляет — const int32 OntoParamIndex = TargetNode->UserDefinedPins.Find(ParamItemPtr.Pin());
3542 Объявляет — const int32 NewParamIndex = ComputeNewIndex(OriginalParamIndex, OntoParamIndex, OverrideZone);
3543 Если (OriginalParamIndex == INDEX_NONE || OriginalParamIndex == NewParamIndex || NewParamIndex < 0 || NewParamIndex >= TargetNode->UserDefinedPins.Num())
3545   Возвращает TOptional<EItemDropZone>()
3548 Вызывает DragOp->SetValidTarget(true)
3549 Возвращает OverrideZone
```

<a id="sym-1042285"></a>

## FBlueprintGraphArgumentGroupLayout::SetOnRebuildChildren

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3563 · function

```
void FBlueprintGraphArgumentGroupLayout::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

AST · строки 3563–3566

```
3565 Вызывает GraphActionDetailsPtr.Pin()->SetRefreshDelegate(InOnRegenerateChildren, TargetNode == GraphActionDetailsPtr.Pin()->GetFunctionEntryNode().Get())
```

<a id="sym-1042286"></a>

## FBlueprintGraphArgumentGroupLayout::GenerateChildContent

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3568 · function

```
void FBlueprintGraphArgumentGroupLayout::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 3568–3623

```
3570 Объявляет — bool WasContentAdded = false;
3571 Если (TargetNode.IsValid())
3573   Объявляет — TArray<TSharedPtr<FUserPinInfo>> Pins = TargetNode->UserDefinedPins;
3575   Если (Pins.Num() > 0)
3577     Объявляет — bool bIsInputNode = TargetNode == GraphActionDetailsPtr.Pin()->GetFunctionEntryNode().Get();
3578     Цикл — for (int32 i = 0; i < Pins.Num(); ++i)
3584       Объявляет — FString ArgumentName;
3585       Если (UEdGraphPin* Pin = TargetNode->FindPin(Pins[i]->PinName, Pins[i]->DesiredPinDirection))
3587         Записывает в ArgumentName значение Pin->PinId.ToString()
3589       Иначе
3591         Записывает в ArgumentName значение bIsInputNode ? FString::Printf(TEXT("InputArgument%i"), i) : FString::Printf(TEXT("OutputArgument%i"), i)
3594       Объявляет — TSharedRef<class FBlueprintGraphArgumentLayout> BlueprintArgumentLayout = MakeShareable(new FBlueprintGraphArgumentLayout( TWeakPtr<FUserPinInfo>(Pins[i]), TargetNode.Get(), GraphActionDetailsPtr, FName(*ArgumentName), bIsInputNode));
3600       Вызывает ChildrenBuilder.AddCustomBuilder(BlueprintArgumentLayout)
3601       Записывает в WasContentAdded значение true
3605 Если (!WasContentAdded)
3608   Операция — ChildrenBuilder.AddCustomRow(FText::GetEmpty()).WholeRowContent() .MaxDesiredWidth(980.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("NoArgumentsAddedForBlueprint", "Please press the + icon above to add parameters")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-1042287"></a>

## ShouldAllowWildcard

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3626 · function

```
bool ShouldAllowWildcard(UK2Node_EditablePinBase * TargetNode)
```

AST · строки 3626–3636

```
3629 Если ( TargetNode->IsA(UK2Node_Tunnel::StaticClass()) )
3631   Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
3632   Возвращает ( K2Schema->GetGraphType( TargetNode->GetGraph() ) == GT_Macro )
3635 Возвращает false
```

<a id="sym-1042288"></a>

## FBlueprintGraphArgumentLayout::~FBlueprintGraphArgumentLayout

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3638 · function

```
FBlueprintGraphArgumentLayout::~FBlueprintGraphArgumentLayout()
```

AST · строки 3638–3644

```
3640 Если (IsValid(TargetNode) && TargetNode->HasValidBlueprint() && GraphChangedHandler != FDelegateHandle())
3642   Вызывает TargetNode->GetGraph()->RemoveOnGraphChangedHandler(GraphChangedHandler)
```

<a id="sym-1042289"></a>

## FBlueprintGraphArgumentLayout::GenerateHeaderRowContent

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3646 · function

```
void FBlueprintGraphArgumentLayout::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 3646–3727

```
3648 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
3650 Объявляет — ETypeTreeFilter TypeTreeFilter = ETypeTreeFilter::None;
3651 Если (TargetNode->CanModifyExecutionWires())
3653   Обновляет TypeTreeFilter операцией |= с ETypeTreeFilter::AllowExec
3656 Если (ShouldAllowWildcard(TargetNode))
3658   Обновляет TypeTreeFilter операцией |= с ETypeTreeFilter::AllowWildcard
3661 Объявляет — TArray<TSharedPtr<IPinTypeSelectorFilter>> CustomPinTypeFilters;
3662 Если (GraphActionDetailsPtr.IsValid())
3664   Объявляет — TSharedPtr<SMyBlueprint> MyBlueprintPtr = GraphActionDetailsPtr.Pin()->GetMyBlueprint().Pin();
3665   Если (MyBlueprintPtr.IsValid())
3667     Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditorPtr = MyBlueprintPtr->GetBlueprintEditor().Pin();
3668     Если (BlueprintEditorPtr.IsValid())
3670       Вызывает BlueprintEditorPtr->GetPinTypeSelectorFilters(CustomPinTypeFilters)
3675 Вызывает NodeRow .NameContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Center) [ SNew(SBox) .MinDesiredWidth(125.f) [ SAssignNew(ArgumentNameWidget, SEditableTextBox) .Text( this, &FBlueprintGraphArgumentLayout::OnGetArgNameText ) .OnTextChanged(this, &FBlueprintGraphArgumentLayout::OnArgNameChange) .OnTextCommitted(this, &FBlueprintGraphArgumentLayout::OnArgNameTextCommitted) .ToolTipText(this, &FBlueprintGraphArgumentLayout::OnGetArgToolTipText) .Font( IDetailLayoutBuilder::GetDetailFont() ) .IsEnabled(!ShouldPinBeReadOnly()) ] ] ] .ValueContent() .MaxDesiredWidth(980.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(0.0f) .FillWidth(1.0f) [ SNew(SPinTypeSelector, FGetPinTypeTree::CreateUObject(K2Schema, &UEdGraphSchema_K2::GetVariableTypeTree)) .TargetPinType(this, &FBlueprintGraphArgumentLayout::OnGetPinInfo) .OnPinTypePreChanged(this, &FBlueprintGraphArgumentLayout::OnPrePinInfoChange) .OnPinTypeChanged(this, &FBlueprintGraphArgumentLayout::PinInfoChanged) .Schema(K2Schema) .TypeTreeFilter(TypeTreeFilter) .bAllowArrays(!ShouldPinBeReadOnly()) .IsEnabled(!ShouldPinBeReadOnly(true)) .Font( IDetailLayoutBuilder::GetDetailFont() ) .CustomFilters(CustomPinTypeFilters) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(10, 0, 0, 0) .AutoWidth() [ PropertyCustomizationHelpers::MakeClearButton(FSimpleDelegate::CreateSP(this, &FBlueprintGraphArgumentLayout::OnRemoveClicked), LOCTEXT("FunctionArgDetailsClearTooltip", "Remove this parameter."), !IsPinEditingReadOnly()) ] ] .DragDropHandler(MakeShared<FBlueprintGraphArgumentDragDropHandler>(GraphActionDetailsPtr, TargetNode, ParamItemPtr))
```

<a id="sym-1042290"></a>

## FBlueprintGraphArgumentLayout::GenerateChildContent

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3729 · function

```
void FBlueprintGraphArgumentLayout::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 3729–3843

```
3731 Объявляет — bool bMadePinWidgets = false;
3732 Если (bHasDefaultValue)
3734   Объявляет — UEdGraphPin* FoundPin = GetPin();
3735   Если (FoundPin)
3738     Объявляет — const UClass* ClassObject = Cast<UClass>(FoundPin->PinType.PinSubCategoryObject.Get());
3739     Объявляет — const bool bTypeWithNoDefaults = (FoundPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Object) || (FoundPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Class) || (FoundPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Interface) || (FoundPin->PinType.PinCategory == UEdGraphSchema_K2::PC_SoftObject && ClassObject && ClassObject->IsChildOf(AActor::StaticClass())) || UEdGraphSchema_K2::IsExecPin(*FoundPin) || FoundPin->PinType.IsContainer();
3744     Если (!FoundPin->PinType.bIsReference && !bTypeWithNoDefaults)
3746       Записывает в bMadePinWidgets значение true
3747       Записывает в DefaultValuePinWidget значение FNodeFactory::CreatePinWidget(FoundPin)
3748       Вызывает DefaultValuePinWidget->SetOnlyShowDefaultValue(true)
3749       Объявляет — TSharedRef<SWidget> DefaultValueWidget = DefaultValuePinWidget->GetDefaultValueWidget();
3751       Если (DefaultValueWidget != SNullWidget::NullWidget)
3753         Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("FunctionArgDetailsDefaultValue", "Default Value")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("FunctionArgDetailsDefaultValue", "Default Value")) .ToolTipText(LOCTEXT("FunctionArgDetailsDefaultValueParamTooltip", "The default value of the parameter.")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MaxDesiredWidth(512) [ DefaultValueWidget ]
3767       Иначе
3769         Вызывает DefaultValuePinWidget.Reset()
3774   Объявляет — bool bMacroGraph = false;
3775   Если (TargetNode && TargetNode->HasValidBlueprint())
3777     Если (const UBlueprint* Blueprint = TargetNode->GetBlueprint())
3779       Если (Blueprint->BlueprintType == BPTYPE_MacroLibrary)
3781         Записывает в bMacroGraph значение true
3783       Иначе
3783         Если (const UEdGraph* Graph = TargetNode->GetGraph())
3785           Записывает в bMacroGraph значение Blueprint->MacroGraphs.Contains(Graph)
3791   Если (FoundPin && !UEdGraphSchema_K2::IsExecPin(*FoundPin) && !bMacroGraph)
3793     Объявляет — auto ShouldPassByRefBeReadOnly = [this] { // Array types will always be implicitly passed by reference, regardless of // the checkbox setting so make it readonly. return OnGetPinInfo().IsArray() || ShouldPinBeReadOnly(); };
3800     Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("FunctionArgDetailsPassByReference", "Pass-by-Reference")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("FunctionArgDetailsPassByReference", "Pass-by-Reference")) .ToolTipText(LOCTEXT("FunctionArgDetailsPassByReferenceTooltip", "Pass this parameter by reference?")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FBlueprintGraphArgumentLayout::IsRefChecked) .OnCheckStateChanged(this, &FBlueprintGraphArgumentLayout::OnRefCheckStateChanged) .IsEnabled(!ShouldPassByRefBeReadOnly()) ]
3816     Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("FunctionArgDetailsConst", "Const")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("FunctionArgDetailsConst", "Const")) .ToolTipText(LOCTEXT("FunctionArgDetailsConstTooltip", "When passing by reference a parameter can be specified as const (not writable)")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FBlueprintGraphArgumentLayout::IsConstChecked) .OnCheckStateChanged(this, &FBlueprintGraphArgumentLayout::OnConstCheckStateChanged) .IsEnabled(this, &FBlueprintGraphArgumentLayout::CanChangeConst) ]
3834 Если (bMadePinWidgets)
3837   Если (TargetNode && TargetNode->HasValidBlueprint())
3839     Записывает в GraphChangedHandler значение TargetNode->GetGraph()->AddOnGraphChangedHandler( FOnGraphChanged::FDelegate::CreateSP(this, &FBlueprintGraphArgumentLayout::OnArgumentGraphChanged))
```

<a id="sym-1042291"></a>

## FBlueprintGraphArgumentLayout::GenerateChildContent::__anon967bf1260702

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3794 · function

```
FBlueprintGraphArgumentLayout::GenerateChildContent::__anon967bf1260702
```

Лямбда AST · строки 3794–3798

```
3793 Захват лямбды — [this]
3797 Возвращает OnGetPinInfo().IsArray() || ShouldPinBeReadOnly()
```

<a id="sym-1042292"></a>

## FBlueprintGraphArgumentLayout::OnRemoveClicked

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3845 · function

```
void FBlueprintGraphArgumentLayout::OnRemoveClicked()
```

AST · строки 3845–3865

```
3847 Объявляет — TSharedPtr<FUserPinInfo> ParamItem = ParamItemPtr.Pin();
3848 Если (ParamItem.IsValid())
3850   Объявляет — const FScopedTransaction Transaction( LOCTEXT( "RemoveParam", "Remove Parameter" ) );
3852   Объявляет — TSharedPtr<FBaseBlueprintGraphActionDetails> GraphActionDetails = GraphActionDetailsPtr.Pin();
3853   Объявляет — TArray<UK2Node_EditablePinBase*> TargetNodes = GatherAllResultNodes(TargetNode);
3854   Перебор — for (UK2Node_EditablePinBase* Node : TargetNodes)
3856     Вызывает Node->Modify()
3857     Вызывает Node->RemoveUserDefinedPinByName(ParamItem->PinName)
3859     Если (GraphActionDetails.IsValid())
3861       Вызывает GraphActionDetails->OnParamsChanged(Node, true)
```

<a id="sym-1042293"></a>

## FBlueprintGraphArgumentLayout::OnArgumentGraphChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3867 · function

```
void FBlueprintGraphArgumentLayout::OnArgumentGraphChanged(const FEdGraphEditAction & Action)
```

AST · строки 3867–3875

```
3869 Объявляет — TSharedPtr<FBaseBlueprintGraphActionDetails> GraphActionDetails = GraphActionDetailsPtr.Pin();
3870 Если (GraphActionDetails.IsValid())
3872   Вызывает GraphActionDetails->OnPostEditorRefresh()
3873   Вызывает DefaultValuePinWidget.Reset()
```

<a id="sym-1042294"></a>

## FBlueprintGraphArgumentLayout::ShouldPinBeReadOnly

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3877 · function

```
bool FBlueprintGraphArgumentLayout::ShouldPinBeReadOnly(bool bIsEditingPinType) const
```

AST · строки 3877–3894

```
3879 Если (TargetNode && ParamItemPtr.IsValid())
3882   Если ((ParamItemPtr.Pin()->PinType.PinCategory == UEdGraphSchema_K2::PC_Exec) && (!TargetNode->CanModifyExecutionWires()))
3884     Возвращает true
3886   Иначе
3889     Возвращает IsPinEditingReadOnly(bIsEditingPinType)
3893 Возвращает false
```

<a id="sym-1042295"></a>

## FBlueprintGraphArgumentLayout::IsPinEditingReadOnly

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3896 · function

```
bool FBlueprintGraphArgumentLayout::IsPinEditingReadOnly(bool bIsEditingPinType) const
```

AST · строки 3896–3907

```
3898 Если (UEdGraph* NodeGraph = TargetNode->GetGraph())
3901   Если (!bIsEditingPinType && Cast<UK2Node_MathExpression>(NodeGraph->GetOuter()) )
3903     Возвращает true
3906 Возвращает false
```

<a id="sym-1042296"></a>

## FBlueprintGraphArgumentLayout::OnGetArgNameText

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3909 · function

```
FText FBlueprintGraphArgumentLayout::OnGetArgNameText() const
```

AST · строки 3909–3916

```
3911 Если (ParamItemPtr.IsValid())
3913   Возвращает FText::FromName(ParamItemPtr.Pin()->PinName)
3915 Возвращает FText()
```

<a id="sym-1042297"></a>

## FBlueprintGraphArgumentLayout::OnGetArgToolTipText

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3918 · function

```
FText FBlueprintGraphArgumentLayout::OnGetArgToolTipText() const
```

AST · строки 3918–3926

```
3920 Если (ParamItemPtr.IsValid())
3922   Объявляет — FText PinTypeText = UEdGraphSchema_K2::TypeToText(ParamItemPtr.Pin()->PinType);
3923   Возвращает FText::Format(LOCTEXT("BlueprintArgToolTipText", "Name: {0}\nType: {1}"), FText::FromName(ParamItemPtr.Pin()->PinName), PinTypeText)
3925 Возвращает FText::GetEmpty()
```

<a id="sym-1042298"></a>

## FBlueprintGraphArgumentLayout::OnArgNameChange

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3928 · function

```
void FBlueprintGraphArgumentLayout::OnArgNameChange(const FText & InNewText)
```

AST · строки 3928–3957

```
3930 Объявляет — bool bVerified = true;
3932 Объявляет — FText ErrorMessage;
3934 Если (!ParamItemPtr.IsValid())
3936   Завершает вызов без значения
3939 Если (InNewText.IsEmpty())
3941   Записывает в ErrorMessage значение LOCTEXT("EmptyArgument", "Name cannot be empty!")
3942   Записывает в bVerified значение false
3944 Иначе
3946   Записывает в bVerified значение GraphActionDetailsPtr.Pin()->OnVerifyPinRename(TargetNode, ParamItemPtr.Pin()->PinName, InNewText.ToString(), ErrorMessage)
3949 Если (!bVerified)
3951   Вызывает ArgumentNameWidget.Pin()->SetError(ErrorMessage)
3953 Иначе
3955   Вызывает ArgumentNameWidget.Pin()->SetError(FText::GetEmpty())
```

<a id="sym-1042299"></a>

## FBlueprintGraphArgumentLayout::OnArgNameTextCommitted

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3959 · function

```
void FBlueprintGraphArgumentLayout::OnArgNameTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit)
```

AST · строки 3959–3970

```
3961 Если (!NewText.IsEmpty() && TargetNode && ParamItemPtr.IsValid() && GraphActionDetailsPtr.IsValid() && !ShouldPinBeReadOnly())
3963   Объявляет — const FName OldName = ParamItemPtr.Pin()->PinName;
3964   Объявляет — const FString& NewName = NewText.ToString();
3965   Если (!OldName.ToString().Equals(NewName))
3967     Вызывает GraphActionDetailsPtr.Pin()->OnPinRenamed(TargetNode, OldName, NewName)
```

<a id="sym-1042300"></a>

## FBlueprintGraphArgumentLayout::OnGetPinInfo

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3972 · function

```
FEdGraphPinType FBlueprintGraphArgumentLayout::OnGetPinInfo() const
```

AST · строки 3972–3979

```
3974 Если (ParamItemPtr.IsValid())
3976   Возвращает ParamItemPtr.Pin()->PinType
3978 Возвращает FEdGraphPinType()
```

<a id="sym-1042301"></a>

## FBlueprintGraphArgumentLayout::GetPin

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3981 · function

```
UEdGraphPin * FBlueprintGraphArgumentLayout::GetPin() const
```

AST · строки 3981–3988

```
3983 Если (ParamItemPtr.IsValid() && TargetNode)
3985   Возвращает TargetNode->FindPin(ParamItemPtr.Pin()->PinName, ParamItemPtr.Pin()->DesiredPinDirection)
3987 Возвращает nullptr
```

<a id="sym-1042302"></a>

## FBlueprintGraphArgumentLayout::IsRefChecked

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3990 · function

```
ECheckBoxState FBlueprintGraphArgumentLayout::IsRefChecked() const
```

AST · строки 3990–3997

```
3992 Объявляет — const FEdGraphPinType PinType = OnGetPinInfo();
3996 Возвращает (PinType.bIsReference || PinType.IsArray()) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1042303"></a>

## FBlueprintGraphArgumentLayout::IsConstChecked

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 3999 · function

```
ECheckBoxState FBlueprintGraphArgumentLayout::IsConstChecked() const
```

AST · строки 3999–4002

```
4001 Возвращает OnGetPinInfo().bIsConst ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1042304"></a>

## FBlueprintGraphArgumentLayout::OnRefCheckStateChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 4004 · function

```
void FBlueprintGraphArgumentLayout::OnRefCheckStateChanged(ECheckBoxState InState)
```

AST · строки 4004–4019

```
4006 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ChangeByRef", "Change Pass By Reference"));
4008 Объявляет — const bool bIsReference = (InState == ECheckBoxState::Checked);
4009 Объявляет — FEdGraphPinType PinType = OnGetPinInfo();
4010 Записывает в PinType.bIsReference значение bIsReference
4011 Если (!bIsReference)
4015   Записывает в PinType.bIsConst значение ShouldBeForceConst()
4018 Вызывает PinInfoChanged(PinType)
```

<a id="sym-1042305"></a>

## FBlueprintGraphArgumentLayout::OnConstCheckStateChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 4021 · function

```
void FBlueprintGraphArgumentLayout::OnConstCheckStateChanged(ECheckBoxState InState)
```

AST · строки 4021–4028

```
4023 Объявляет — FEdGraphPinType PinType = OnGetPinInfo();
4025 Записывает в PinType.bIsConst значение ShouldBeForceConst() || (InState == ECheckBoxState::Checked)
4027 Вызывает PinInfoChanged(PinType)
```

<a id="sym-1042306"></a>

## FBlueprintGraphArgumentLayout::ShouldBeForceConst

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 4030 · function

```
bool FBlueprintGraphArgumentLayout::ShouldBeForceConst() const
```

AST · строки 4030–4037

```
4035 Объявляет — FEdGraphPinType PinType = OnGetPinInfo();
4036 Возвращает (PinType.bIsReference || PinType.IsArray()) && TargetNode && TargetNode->ShouldUseConstRefParams()
```

<a id="sym-1042307"></a>

## FBlueprintGraphArgumentLayout::CanChangeConst

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 4039 · function

```
bool FBlueprintGraphArgumentLayout::CanChangeConst() const
```

AST · строки 4039–4042

```
4041 Возвращает !ShouldBeForceConst() && IsRefChecked() == ECheckBoxState::Checked
```

<a id="sym-1042308"></a>

## FBlueprintGraphArgumentLayout::PinInfoChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 4044 · function

```
void FBlueprintGraphArgumentLayout::PinInfoChanged(const FEdGraphPinType & PinType)
```

AST · строки 4044–4106

```
4046 Если (ParamItemPtr.IsValid() && FBlueprintEditorUtils::IsPinTypeValid(PinType))
4048   Объявляет — const FName PinName = ParamItemPtr.Pin()->PinName;
4049   Объявляет — TSharedPtr<class FBaseBlueprintGraphActionDetails> GraphActionDetailsPinned = GraphActionDetailsPtr.Pin();
4050   Если (GraphActionDetailsPinned.IsValid())
4052     Объявляет — TSharedPtr<SMyBlueprint> MyBPPinned = GraphActionDetailsPinned->GetMyBlueprint().Pin();
4053     Если (MyBPPinned.IsValid())
4055       Записывает в MyBPPinned->GetLastFunctionPinTypeUsed() значение PinType
4057     Если ( !ShouldPinBeReadOnly(true) )
4059       Объявляет — TArray<UK2Node_EditablePinBase*> TargetNodes = GatherAllResultNodes(TargetNode);
4060       Перебор — for (UK2Node_EditablePinBase* Node : TargetNodes)
4062         Если (Node)
4064           Объявляет — TSharedPtr<FUserPinInfo>* UDPinPtr = Node->UserDefinedPins.FindByPredicate([PinName](TSharedPtr<FUserPinInfo>& UDPin) { return UDPin.IsValid() && (UDPin->PinName == PinName); });
4068           Если (UDPinPtr)
4070             Вызывает Node->Modify()
4071             Записывает в (*UDPinPtr)->PinType значение PinType
4077             Если (!PinType.bIsConst && Node->ShouldUseConstRefParams())
4079               Записывает в (*UDPinPtr)->PinType.bIsConst значение PinType.IsArray() || PinType.bIsReference
4083             Вызывает (*UDPinPtr)->PinDefaultValue.Reset()
4085             Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditor;
4086             Если (MyBPPinned.IsValid())
4088               Записывает в BlueprintEditor значение MyBPPinned->GetBlueprintEditor().Pin()
4092             Объявляет — const UObject* PinSubCategoryObject = PinType.PinSubCategoryObject.Get();
4093             Если (PinSubCategoryObject && BlueprintEditor.IsValid())
4095               Объявляет — FBlueprintEditor::FImportNamespaceExParameters Params;
4096               Вызывает FBlueprintNamespaceUtilities::GetDefaultImportsForObject(PinSubCategoryObject, Params.NamespacesToImport)
4097               Вызывает BlueprintEditor->ImportNamespaceEx(Params)
4100           Вызывает GraphActionDetailsPinned->OnParamsChanged(Node)
```

<a id="sym-1042309"></a>

## FBlueprintGraphArgumentLayout::PinInfoChanged::__anon967bf1260802

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 4065 · function

```
FBlueprintGraphArgumentLayout::PinInfoChanged::__anon967bf1260802(TSharedPtr<FUserPinInfo>& UDPin)
```

Лямбда AST · строки 4065–4067

```
4064 Захват лямбды — [PinName]
4066 Возвращает UDPin.IsValid() && (UDPin->PinName == PinName)
```

<a id="sym-1042310"></a>

## FBlueprintGraphArgumentLayout::OnPrePinInfoChange

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 4108 · function

```
void FBlueprintGraphArgumentLayout::OnPrePinInfoChange(const FEdGraphPinType & PinType)
```

AST · строки 4108–4121

```
4110 Если (!ShouldPinBeReadOnly(true))
4112   Объявляет — TArray<UK2Node_EditablePinBase*> TargetNodes = GatherAllResultNodes(TargetNode);
4113   Перебор — for (UK2Node_EditablePinBase* Node : TargetNodes)
4115     Если (Node)
4117       Вызывает Node->Modify()
```

<a id="sym-1042311"></a>

## FBlueprintGraphLocalVariableGroupLayout::GenerateChildContent

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 4123 · function

```
void FBlueprintGraphLocalVariableGroupLayout::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 4123–4195

```
4125 Объявляет — bool WasContentAdded = false;
4126 Если (TargetGraph.IsValid())
4128   Если (const UEdGraph* TopLevelGraph = FBlueprintEditorUtils::GetTopLevelGraph(TargetGraph.Get()))
4130     Объявляет — bool bSchemaImplementsGetLocalVariables = false;
4133     Если (UEdGraphSchema const* Schema = TopLevelGraph->GetSchema())
4135       Объявляет — FGraphDisplayInfo EdGraphDisplayInfo;
4136       Вызывает Schema->GetGraphDisplayInformation(*TopLevelGraph, EdGraphDisplayInfo)
4139       Объявляет — TArray<FBPVariableDescription> LocalVariables;
4140       Записывает в bSchemaImplementsGetLocalVariables значение Schema->GetLocalVariables(TargetGraph.Get(), LocalVariables)
4141       Перебор — for (const FBPVariableDescription& LocalVariable : LocalVariables)
4143         Объявляет — TSharedRef<class FBlueprintGraphLocalVariableLayout> BlueprintLocalVariableLayout = MakeShareable(new FBlueprintGraphLocalVariableLayout(OwningFunction, LocalVariable));
4144         Вызывает ChildrenBuilder.AddCustomBuilder(BlueprintLocalVariableLayout)
4145         Записывает в WasContentAdded значение true
4149     Если (!bSchemaImplementsGetLocalVariables)
4151       Объявляет — TArray<UK2Node_FunctionEntry*> FunctionEntryNodes;
4152       Вызывает TopLevelGraph->GetNodesOfClass<UK2Node_FunctionEntry>(FunctionEntryNodes)
4153       Если (!FunctionEntryNodes.IsEmpty())
4155         Объявляет — TArray<FBPVariableDescription>& LocalVariables = FunctionEntryNodes[0]->LocalVariables;
4158         Объявляет — FText ActionCategory;
4159         Цикл — for (int I = 0; I < LocalVariables.Num(); ++I)
4161           Объявляет — TSharedPtr<class FBlueprintGraphLocalVariableLayout> BlueprintLocalVariableLayout = nullptr;
4162           Если (PropertyHandle)
4164             Записывает в BlueprintLocalVariableLayout значение MakeShareable(new FBlueprintGraphLocalVariableLayout(OwningFunction, PropertyHandle->GetChildHandle(I)))
4166           Иначе
4168             Записывает в BlueprintLocalVariableLayout значение MakeShareable(new FBlueprintGraphLocalVariableLayout(OwningFunction, LocalVariables[I]))
4170           Вызывает ChildrenBuilder.AddCustomBuilder(BlueprintLocalVariableLayout.ToSharedRef())
4171           Записывает в WasContentAdded значение true
4177 Если (!WasContentAdded)
4180   Операция — ChildrenBuilder.AddCustomRow(FText::GetEmpty()).WholeRowContent() .MaxDesiredWidth(980.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("NoLocalVariablesAddedForBlueprint", "No Local Variables")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-1042312"></a>

## FBlueprintGraphLocalVariableLayout::GetPropertyHandle

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 4197 · function

```
TSharedPtr<IPropertyHandle> FBlueprintGraphLocalVariableLayout::GetPropertyHandle() const
```

AST · строки 4197–4200

```
4199 Возвращает Data.IsType<TSharedPtr<IPropertyHandle>>() ? Data.Get<TSharedPtr<IPropertyHandle>>() : nullptr
```

<a id="sym-1042313"></a>

## FBlueprintGraphLocalVariableLayout::GetVariable

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 4202 · function

```
const FBPVariableDescription & FBlueprintGraphLocalVariableLayout::GetVariable() const
```

Границы Ctags · строки 4202–4213

```
4205 Если (const TSharedPtr<IPropertyHandle> PropertyHandle = GetPropertyHandle())
4207   Объявляет — void* Address;
4208   Вызывает PropertyHandle->GetValueData(Address)
4209   Возвращает *(FBPVariableDescription*)Address
4212 Возвращает Data.Get<FBPVariableDescription>()
```

<a id="sym-1042314"></a>

## FBlueprintGraphLocalVariableLayout::SetVariable

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 4215 · function

```
void FBlueprintGraphLocalVariableLayout::SetVariable(const FBPVariableDescription & NewValue)
```

AST · строки 4215–4223

```
4217 Объявляет — const TSharedPtr<IPropertyHandle> PropertyHandle = GetPropertyHandle();
4218 Вызывает checkf(PropertyHandle != nullptr, TEXT("Tried to call a setter on a read-only local variable layout"))
4220 Объявляет — void* Address;
4221 Вызывает PropertyHandle->GetValueData(Address)
4222 Записывает в *(FBPVariableDescription*)Address значение NewValue
```

<a id="sym-1042315"></a>

## FBlueprintGraphLocalVariableLayout::GenerateHeaderRowContent

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 4225 · function

```
void FBlueprintGraphLocalVariableLayout::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST с фрагментами · строки 4225–4291

```
4227 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
4228 Объявляет — TSharedPtr<IPropertyHandle> PropHandle = GetPropertyHandle();
4230 Вызывает NodeRow .NameContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Center) [ SNew(SBox) .MinDesiredWidth(125.f) [ SAssignNew(VariableNameWidget, SEditableTextBox) .Text( this, &FBlueprintGraphLocalVariableLayout::OnGetVarNameText ) #if UE_BP_LOCAL_VAR_LAYOUT_SETTERS_IMPLEMENTED .OnTextChanged(this, &FBlueprintGraphLocalVariableLayout::OnVarNameChange) .OnTextCommitted(this, &FBlueprintGraphLocalVariableLayout::OnVarNameTextCommitted) #endif .ToolTipText(this, &FBlueprintGraphLocalVariableLayout::OnGetVarToolTipText) .Font( IDetailLayoutBuilder::GetDetailFont() ) .IsEnabled(!ShouldVarBeReadOnly()) ] ] ] .ValueContent() .MaxDesiredWidth(980.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(0.0f) .FillWidth(1.0f) [ SNew(SPinTypeSelector, FGetPinTypeTree::CreateUObject(K2Schema, &UEdGraphSchema_K2::GetVariableTypeTree)) .TargetPinType(this, &FBlueprintGraphLocalVariableLayout::OnGetVariableType) #if UE_BP_LOCAL_VAR_LAYOUT_SETTERS_IMPLEMENTED .OnPinTypePreChanged(this, &FBlueprintGraphLocalVariableLayout::OnPreVariableTypeChange) .OnPinTypeChanged(this, &FBlueprintGraphLocalVariableLayout::VariableTypeChanged) #endif .Schema(K2Schema) .bAllowArrays(!ShouldVarBeReadOnly()) .IsEnabled(!ShouldVarBeReadOnly(true)) .Font( IDetailLayoutBuilder::GetDetailFont() ) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(10, 0, 0, 0) .AutoWidth() #if UE_BP_LOCAL_VAR_LAYOUT_SETTERS_IMPLEMENTED [ PropertyCustomizationHelpers::MakeClearButton(FSimpleDelegate::CreateSP(this, &FBlueprintGraphLocalVariableLayout::OnRemoveClicked), LOCTEXT("LocalVariableDetailsClearTooltip", "Remove this variable."), !IsVariableEditingReadOnly()) ] #endif ] .PropertyHandleList({GetPropertyHandle()})
4286 Ветка препроцессора — #if UE_BP_LOCAL_VAR_LAYOUT_SETTERS_IMPLEMENTED
4287   Фрагмент с неоднозначным синтаксисом — .
4287   Вызывает DragDropHandler(/* implement drag drop handler and add it here */)
4288   Операция — static_assert(false)
4290 Операция — ;
```

<a id="sym-1042316"></a>

## FBlueprintGraphLocalVariableLayout::GenerateChildContent

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 4293 · function

```
void FBlueprintGraphLocalVariableLayout::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 4293–4314

```
4295 Если (const UFunction* Function = OwningFunction.Get())
4297   Объявляет — const TSharedPtr<FStructOnScope> StructData = MakeShareable(new FStructOnScope(Function));
4300   Цикл — for (TFieldIterator<FProperty> PropertyIterator(Function); PropertyIterator; ++PropertyIterator)
4302     Объявляет — const FProperty *VariableProperty = *PropertyIterator;
4303     Если (VariableProperty->GetFName() == GetName())
4305       Вызывает FBlueprintEditorUtils::PropertyValueFromString(VariableProperty, GetVariable().DefaultValue, StructData->GetStructMemory())
4306       Выходит из ближайшего цикла или switch — break;
4309   Если (IDetailPropertyRow* Row = ChildrenBuilder.AddExternalStructureProperty(StructData.ToSharedRef(), GetName()))
4311     Вызывает Row->DisplayName(LOCTEXT("LocalVariableDefaultValue", "Default Value"))
```

<a id="sym-1042317"></a>

## FBlueprintGraphLocalVariableLayout::ShouldVarBeReadOnly

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 4316 · function

```
bool FBlueprintGraphLocalVariableLayout::ShouldVarBeReadOnly(bool bIsEditingPinType) const
```

AST · строки 4316–4323

```
4318 Ветка препроцессора — #if UE_BP_LOCAL_VAR_LAYOUT_SETTERS_IMPLEMENTED
4320   Операция — static_assert(false);
4322 Возвращает true
```

<a id="sym-1042318"></a>

## FBlueprintGraphLocalVariableLayout::IsVariableEditingReadOnly

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 4325 · function

```
bool FBlueprintGraphLocalVariableLayout::IsVariableEditingReadOnly(bool bIsEditingPinType) const
```

AST с фрагментами · строки 4325–4332

```
4327 Ветка препроцессора — #if UE_BP_LOCAL_VAR_LAYOUT_SETTERS_IMPLEMENTED
4329   Операция — static_assert(false)
4331 Возвращает true
```

<a id="sym-1042319"></a>

## FBlueprintGraphLocalVariableLayout::OnGetVarNameText

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 4334 · function

```
FText FBlueprintGraphLocalVariableLayout::OnGetVarNameText() const
```

AST · строки 4334–4337

```
4336 Возвращает FText::FromName(GetName())
```

<a id="sym-1042320"></a>

## FBlueprintGraphLocalVariableLayout::OnGetVarToolTipText

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 4339 · function

```
FText FBlueprintGraphLocalVariableLayout::OnGetVarToolTipText() const
```

AST · строки 4339–4344

```
4341 Объявляет — const FBPVariableDescription& Variable = GetVariable();
4342 Объявляет — const FText PinTypeText = UEdGraphSchema_K2::TypeToText(Variable.VarType);
4343 Возвращает FText::Format(LOCTEXT("BlueprintArgToolTipText", "Name: {0}\nType: {1}"), FText::FromName(Variable.VarName), PinTypeText)
```

<a id="sym-1042321"></a>

## FBlueprintGraphLocalVariableLayout::OnGetVariableType

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 4346 · function

```
FEdGraphPinType FBlueprintGraphLocalVariableLayout::OnGetVariableType() const
```

AST · строки 4346–4349

```
4348 Возвращает GetVariable().VarType
```

<a id="sym-1042322"></a>

## FBlueprintGraphActionDetails::CustomizeDetails

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 4352 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FBlueprintGraphActionDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 4352–5023

```
4354 Записывает в DetailsLayoutPtr значение &DetailLayout
4355 Записывает в ObjectsBeingEdited значение DetailsLayoutPtr->GetSelectedObjects()
4357 Вызывает SetEntryAndResultNodes()
4359 Объявляет — UK2Node_EditablePinBase* FunctionEntryNode = FunctionEntryNodePtr.Get();
4360 Объявляет — UK2Node_EditablePinBase* FunctionResultNode = FunctionResultNodePtr.Get();
4363 Вызывает AccessSpecifierLabels.Empty(3)
4364 Вызывает AccessSpecifierLabels.Add( MakeShareable( new FAccessSpecifierLabel( AccessSpecifierProperName(FUNC_Public), FUNC_Public )))
4365 Вызывает AccessSpecifierLabels.Add( MakeShareable( new FAccessSpecifierLabel( AccessSpecifierProperName(FUNC_Protected), FUNC_Protected )))
4366 Вызывает AccessSpecifierLabels.Add( MakeShareable( new FAccessSpecifierLabel( AccessSpecifierProperName(FUNC_Private), FUNC_Private )))
4368 Объявляет — const bool bHasAGraph = (GetGraph() != NULL);
4370 Если (FunctionEntryNode && FunctionEntryNode->IsEditable())
4372   Объявляет — const bool bIsCustomEvent = IsCustomEvent();
4373   Объявляет — const bool bIsFunctionGraph = FunctionEntryNode->IsA<UK2Node_FunctionEntry>();
4375   Объявляет — IDetailCategoryBuilder& Category = DetailLayout.EditCategory("Graph", LOCTEXT("FunctionDetailsGraph", "Graph"));
4376   Если (bHasAGraph)
4378     Операция — Category.AddCustomRow( LOCTEXT( "DefaultTooltip", "Description" ) ) .NameContent() [ SNew(STextBlock) .Text( LOCTEXT( "DefaultTooltip", "Description" ) ) .ToolTipText(LOCTEXT("FunctionTooltipTooltip", "Enter a short message describing the purpose and operation of this graph")) .Font( IDetailLayoutBuilder::GetDetailFont() ) ] .ValueContent() [ SNew(SMultiLineEditableTextBox) .Text( this, &FBlueprintGraphActionDetails::OnGetTooltipText ) .OnTextCommitted( this, &FBlueprintGraphActionDetails::OnTooltipTextCommitted ) .Font( IDetailLayoutBuilder::GetDetailFont() ) .ModiferKeyForNewLine(EModifierKey::Shift) ]
4396     Если (!GetGraph()->GetOuter()->GetClass()->IsChildOf(UK2Node_Composite::StaticClass()))
4398       Вызывает FBlueprintVarActionDetails::PopulateCategories(MyBlueprint.Pin().Get(), CategorySource)
4399       Объявляет — TSharedPtr<SComboButton> NewComboButton;
4400       Объявляет — TSharedPtr<SListView<TSharedPtr<FText>>> NewListView;
4402       Объявляет — const FString DocLink = TEXT("Shared/Editors/BlueprintEditor/GraphDetails");
4403       Объявляет — TSharedPtr<SToolTip> CategoryTooltip = IDocumentation::Get()->CreateToolTip(LOCTEXT("EditGraphCategoryName_Tooltip", "The category of the graph; editing this will place the graph into another category or create a new one."), NULL, DocLink, TEXT("Category"));
4405       Операция — Category.AddCustomRow( LOCTEXT("CategoryLabel", "Category") ) .NameContent() [ SNew(STextBlock) .Text( LOCTEXT("CategoryLabel", "Category") ) .ToolTip(CategoryTooltip) .Font( IDetailLayoutBuilder::GetDetailFont() ) ] .ValueContent() [ SAssignNew(NewComboButton, SComboButton) .ContentPadding(FMargin(0,0,5,0)) .ToolTip(CategoryTooltip) .ButtonContent() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("NoBorder") ) .Padding(FMargin(0, 0, 5, 0)) [ SNew(SEditableTextBox) .Text(this, &FBlueprintGraphActionDetails::OnGetCategoryText) .OnTextCommitted(this, &FBlueprintGraphActionDetails::OnCategoryTextCommitted ) .ToolTip(CategoryTooltip) .SelectAllTextWhenFocused(true) .RevertTextOnEscape(true) .Font( IDetailLayoutBuilder::GetDetailFont() ) ] ] .MenuContent() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .MaxHeight(400.0f) [ SAssignNew(NewListView, SListView<TSharedPtr<FText>>) .ListItemsSource(&CategorySource) .OnGenerateRow(this, &FBlueprintGraphActionDetails::MakeCategoryViewWidget) .OnSelectionChanged(this, &FBlueprintGraphActionDetails::OnCategorySelectionChanged) ] ] ]
4448       Записывает в CategoryComboButton значение NewComboButton
4449       Записывает в CategoryListView значение NewListView
4451       Объявляет — TSharedPtr<SToolTip> KeywordsTooltip = IDocumentation::Get()->CreateToolTip(LOCTEXT("EditKeywords_Tooltip", "Keywords for searching for the function or macro."), NULL, DocLink, TEXT("Keywords"));
4452       Операция — Category.AddCustomRow( LOCTEXT("KeywordsLabel", "Keywords") ) .NameContent() [ SNew(STextBlock) .Text( LOCTEXT("KeywordsLabel", "Keywords") ) .ToolTip(KeywordsTooltip) .Font( IDetailLayoutBuilder::GetDetailFont() ) ] .ValueContent() [ SNew(SEditableTextBox) .Text(this, &FBlueprintGraphActionDetails::OnGetKeywordsText) .OnTextCommitted(this, &FBlueprintGraphActionDetails::OnKeywordsTextCommitted ) .ToolTip(KeywordsTooltip) .RevertTextOnEscape(true) .Font( IDetailLayoutBuilder::GetDetailFont() ) ]
4470       Объявляет — TSharedPtr<SToolTip> CompactNodeTitleTooltip = IDocumentation::Get()->CreateToolTip(LOCTEXT("EditCompactNodeTitle_Tooltip", "Sets the compact node title for calls to this function or macro. Compact node titles convert a node to display as a compact node and are used as a keyword for searching."), NULL, DocLink, TEXT("Compact Node Title"));
4471       Операция — Category.AddCustomRow( LOCTEXT("CompactNodeTitleLabel", "Compact Node Title") ) .NameContent() [ SNew(STextBlock) .Text( LOCTEXT("CompactNodeTitleLabel", "Compact Node Title") ) .ToolTip(CompactNodeTitleTooltip) .Font( IDetailLayoutBuilder::GetDetailFont() ) ] .ValueContent() [ SNew(SEditableTextBox) .Text(this, &FBlueprintGraphActionDetails::OnGetCompactNodeTitleText) .OnTextCommitted(this, &FBlueprintGraphActionDetails::OnCompactNodeTitleTextCommitted ) .ToolTip(CompactNodeTitleTooltip) .RevertTextOnEscape(true) .Font( IDetailLayoutBuilder::GetDetailFont() ) ]
4490     Объявляет — UBlueprint* BlueprintPtr = GetBlueprintObj();
4492     Если (BlueprintPtr && IsFieldNotifyCheckVisible())
4494       Объявляет — const FText ToolTip = LOCTEXT("FieldNotifyToolTip", "Generate a field entry for the Field Notification system.");
4495       Объявляет — const FString DocLink = TEXT("Shared/Editors/BlueprintEditor/GraphDetails");
4496       Объявляет — TSharedPtr<SToolTip> FieldNotificationTooltip = IDocumentation::Get()->CreateToolTip(LOCTEXT("FieldNotifyToolTip", "Generate a field entry for the Field Notification system."), NULL, DocLink, TEXT("FieldNotify"));
4498       Операция — Category.AddCustomRow(LOCTEXT("IsFunctionFieldNotifyLabel", "Field Notify")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("IsFunctionFieldNotifyLabel", "Field Notify")) .ToolTip(FieldNotificationTooltip) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FBlueprintGraphActionDetails::OnFieldNotifyCheckboxState) .OnCheckStateChanged(this, &FBlueprintGraphActionDetails::OnFieldNotifyChanged) .IsEnabled(this, &FBlueprintGraphActionDetails::GetIsFieldNotfyEnabled) .ToolTip(FieldNotificationTooltip) ]
4516     Если (GetInstanceColorVisibility())
4518       Операция — Category.AddCustomRow( LOCTEXT( "InstanceColor", "Instance Color" ) ) .NameContent() [ SNew(STextBlock) .Text( LOCTEXT( "InstanceColor", "Instance Color" ) ) .ToolTipText( LOCTEXT("FunctionColorTooltip", "Choose a title bar color for references of this graph") ) .Font( IDetailLayoutBuilder::GetDetailFont() ) ] .ValueContent() [ SAssignNew( ColorBlock, SColorBlock ) .Color( this, &FBlueprintGraphActionDetails::GetNodeTitleColor ) .CornerRadius(FVector4(4.0f, 4.0f, 4.0f, 4.0f)) .Size(FVector2D(70.0f, 22.0f)) .AlphaDisplayMode(EColorBlockAlphaDisplayMode::Ignore) .OnMouseButtonDown( this, &FBlueprintGraphActionDetails::ColorBlock_OnMouseButtonDown ) ]
4536     Если (IsPureFunctionVisible())
4538       Операция — Category.AddCustomRow( LOCTEXT( "FunctionPure_Tooltip", "Pure" ) ) .NameContent() [ SNew(STextBlock) .Text( LOCTEXT( "FunctionPure_Tooltip", "Pure" ) ) .ToolTipText( LOCTEXT("FunctionIsPure_Tooltip", "Force this to be a pure function?") ) .Font( IDetailLayoutBuilder::GetDetailFont() ) ] .ValueContent() [ SNew( SCheckBox ) .IsChecked( this, &FBlueprintGraphActionDetails::GetIsPureFunction ) .OnCheckStateChanged( this, &FBlueprintGraphActionDetails::OnIsPureFunctionModified ) ]
4553     Если (IsConstFunctionVisible())
4555       Операция — Category.AddCustomRow( LOCTEXT( "FunctionConst_Tooltip", "Const" ), true ) .NameContent() [ SNew(STextBlock) .Text( LOCTEXT( "FunctionConst_Tooltip", "Const" ) ) .ToolTipText( LOCTEXT("FunctionIsConst_Tooltip", "Force this to be a const function?") ) .Font( IDetailLayoutBuilder::GetDetailFont() ) ] .ValueContent() [ SNew( SCheckBox ) .IsChecked( this, &FBlueprintGraphActionDetails::GetIsConstFunction ) .OnCheckStateChanged( this, &FBlueprintGraphActionDetails::OnIsConstFunctionModified ) ]
4570     Если (IsExecFunctionVisible())
4572       Операция — Category.AddCustomRow( LOCTEXT( "FunctionExec_Tooltip", "Exec" ), true ) .NameContent() [ SNew(STextBlock) .Text( LOCTEXT( "FunctionExec_Tooltip", "Exec" ) ) .ToolTipText( LOCTEXT("FunctionIsExec_Tooltip", "Cause this function to be able to process console commands?") ) .Font( IDetailLayoutBuilder::GetDetailFont() ) ] .ValueContent() [ SNew( SCheckBox ) .IsChecked( this, &FBlueprintGraphActionDetails::GetIsExecFunction ) .OnCheckStateChanged( this, &FBlueprintGraphActionDetails::OnIsExecFunctionModified ) ]
4587     Если (IsThreadSafeFunctionVisible())
4589       Операция — Category.AddCustomRow( LOCTEXT( "FunctionThreadSafe_Tooltip", "Thread Safe" ), true ) .NameContent() [ SNew(STextBlock) .Text( LOCTEXT( "FunctionThreadSafe_Tooltip", "Thread Safe" ) ) .ToolTipText( LOCTEXT("FunctionIsThreadSafe_Tooltip", "Enable thread-safety checks on this function. Only thread-safe functions and operations are allowed in this function.") ) .Font( IDetailLayoutBuilder::GetDetailFont() ) ] .ValueContent() [ SNew( SCheckBox ) .IsChecked( this, &FBlueprintGraphActionDetails::GetIsThreadSafeFunction ) .OnCheckStateChanged( this, &FBlueprintGraphActionDetails::OnIsThreadSafeFunctionModified ) ]
4604     Если (IsUnsafeDuringActorConstructionVisible())
4606       Операция — Category.AddCustomRow(LOCTEXT("FunctionUnsafeDuringActorConstruction_Tooltip", "Unsafe During Actor Construction"), true) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("FunctionUnsafeDuringActorConstruction_Tooltip", "Unsafe During Actor Construction")) .ToolTipText(LOCTEXT("FunctionIsUnsafeDuringActorConstruction_Tooltip", "Mark this function as unsafe during actor construction so that a warning is generated when it is called by a Construction Script - useful when calling native functions that are also unsafe during construction")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FBlueprintGraphActionDetails::GetIsUnsafeDuringActorConstruction) .OnCheckStateChanged(this, &FBlueprintGraphActionDetails::OnIsUnsafeDuringActorConstructionModified) ]
4623   Если (bIsCustomEvent)
4626     Операция — struct LocalCustomEventUtils { /** Checks to see if the selected node is NOT an override */ static bool IsNotCustomEventOverride(TWeakObjectPtr<UK2Node_EditablePinBase> SelectedNode) { bool bIsOverride = false; if (SelectedNode.IsValid()) { UK2Node_CustomEvent const* SelectedCustomEvent = Cast<UK2Node_CustomEvent const>(SelectedNode.Get()); check(SelectedCustomEvent != nullptr); bIsOverride = SelectedCustomEvent->IsOverride(); } return !bIsOverride; } /** If the selected node represent an override, this returns tooltip text explaining why you can't alter the replication settings */
				static FText GetDisabledTooltip(TWeakObjectPtr<UK2Node_EditablePinBase> SelectedNode)
				{
					FText ToolTipOut = FText::GetEmpty();
					if (!IsNotCustomEventOverride(SelectedNode))
					{
						ToolTipOut = LOCTEXT("CannotChangeOverrideReplication", "Cannot alter a custom-event's replication settings when it overrides an event declared in a parent.");
					}
					return ToolTipOut;
				}

				/** Determines if the selected node's "Reliable" net setting should be enabled for the user */ static bool CanSetReliabilityProperty(TWeakObjectPtr<UK2Node_EditablePinBase> SelectedNode) { bool bIsReliabilitySettingEnabled = false; if (IsNotCustomEventOverride(SelectedNode) && SelectedNode.IsValid()) { UK2Node_CustomEvent const* SelectedCustomEvent = Cast<UK2Node_CustomEvent const>(SelectedNode.Get()); check(SelectedCustomEvent != nullptr); bIsReliabilitySettingEnabled = ((SelectedCustomEvent->GetNetFlags() & FUNC_Net) != 0); } return bIsReliabilitySettingEnabled; } }
4668     Объявляет — FCanExecuteAction CanExecuteDelegate = FCanExecuteAction::CreateStatic(&LocalCustomEventUtils::IsNotCustomEventOverride, FunctionEntryNodePtr);
4670     Объявляет — FMenuBuilder RepComboMenu( true, NULL );
4671     Вызывает RepComboMenu.AddMenuEntry( ReplicationSpecifierProperName(0), LOCTEXT("NotReplicatedToolTip", "This event is not replicated to anyone."), FSlateIcon(), FUIAction(FExecuteAction::CreateStatic( &FBlueprintGraphActionDetails::SetNetFlags, FunctionEntryNodePtr, 0U ), CanExecuteDelegate))
4675     Вызывает RepComboMenu.AddMenuEntry( ReplicationSpecifierProperName(FUNC_NetMulticast), LOCTEXT("MulticastToolTip", "Replicate this event from the server to everyone else. Server executes this event locally too. Only call this from the server."), FSlateIcon(), FUIAction(FExecuteAction::CreateStatic( &FBlueprintGraphActionDetails::SetNetFlags, FunctionEntryNodePtr, static_cast<uint32>(FUNC_NetMulticast) ), CanExecuteDelegate))
4679     Вызывает RepComboMenu.AddMenuEntry( ReplicationSpecifierProperName(FUNC_NetServer), LOCTEXT("ServerToolTip", "Replicate this event from net owning client to server."), FSlateIcon(), FUIAction(FExecuteAction::CreateStatic( &FBlueprintGraphActionDetails::SetNetFlags, FunctionEntryNodePtr, static_cast<uint32>(FUNC_NetServer) ), CanExecuteDelegate))
4683     Вызывает RepComboMenu.AddMenuEntry( ReplicationSpecifierProperName(FUNC_NetClient), LOCTEXT("ClientToolTip", "Replicate this event from the server to owning client."), FSlateIcon(), FUIAction(FExecuteAction::CreateStatic( &FBlueprintGraphActionDetails::SetNetFlags, FunctionEntryNodePtr, static_cast<uint32>(FUNC_NetClient) ), CanExecuteDelegate))
4688     Объявляет — const FString DocLink = TEXT("Shared/Editors/BlueprintEditor/GraphDetails");
4689     Объявляет — TSharedPtr<SToolTip> KeywordsTooltip = IDocumentation::Get()->CreateToolTip(LOCTEXT("EditEventKeywords_Tooltip", "Keywords for searching for the event."), nullptr, DocLink, TEXT("Keywords"));
4690     Операция — Category.AddCustomRow(LOCTEXT("EventsKeywordsLabel", "Keywords")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("KeywordsLabel", "Keywords")) .ToolTip(KeywordsTooltip) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SEditableTextBox) .Text(this, &FBlueprintGraphActionDetails::OnGetKeywordsText) .OnTextCommitted(this, &FBlueprintGraphActionDetails::OnKeywordsTextCommitted) .ToolTip(KeywordsTooltip) .RevertTextOnEscape(true) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
4709     Операция — Category.AddCustomRow( LOCTEXT( "FunctionReplicate", "Replicates" ) ) .NameContent() [ SNew(STextBlock) .Text( LOCTEXT( "FunctionReplicate", "Replicates" ) ) .ToolTipText( LOCTEXT("FunctionReplicate_Tooltip", "Should this Event be replicated to all clients when called on the server?") ) .Font( IDetailLayoutBuilder::GetDetailFont() ) ] .ValueContent() [ SNew(SVerticalBox) +SVerticalBox::Slot() [ SNew(SComboButton) .ContentPadding(0.0f) .IsEnabled_Static(&LocalCustomEventUtils::IsNotCustomEventOverride, FunctionEntryNodePtr) .ToolTipText_Static(&LocalCustomEventUtils::GetDisabledTooltip, FunctionEntryNodePtr) .ButtonContent() [ SNew(STextBlock) .Text(this, &FBlueprintGraphActionDetails::GetCurrentReplicatedEventString) .Font( IDetailLayoutBuilder::GetDetailFont() ) ] .MenuContent() [ SNew(SVerticalBox) +SVerticalBox::Slot() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .MaxHeight(400.0f) [ RepComboMenu.MakeWidget() ] ] ] ] +SVerticalBox::Slot() .AutoHeight() .MaxHeight(400.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew( SCheckBox ) .IsChecked( this, &FBlueprintGraphActionDetails::GetIsReliableReplicatedFunction ) .IsEnabled_Static(&LocalCustomEventUtils::CanSetReliabilityProperty, FunctionEntryNodePtr) .ToolTipText_Static(&LocalCustomEventUtils::GetDisabledTooltip, FunctionEntryNodePtr) .OnCheckStateChanged( this, &FBlueprintGraphActionDetails::OnIsReliableReplicationFunctionModified ) [ SNew(STextBlock) .Text( LOCTEXT( "FunctionReplicateReliable", "Reliable" ) ) ] ] ] ]
4770   Объявляет — const bool bShowCallInEditor = bIsCustomEvent || bIsFunctionGraph;
4771   Если ( bShowCallInEditor )
4773     Операция — Category.AddCustomRow( LOCTEXT( "EditorCallable", "Call In Editor" ) ) .NameContent() [ SNew(STextBlock) .Text( LOCTEXT( "EditorCallable", "Call In Editor" ) ) .ToolTipText( LOCTEXT("EditorCallable_Tooltip", "Enable this event to be called from within the editor") ) .Font( IDetailLayoutBuilder::GetDetailFont() ) ] .ValueContent() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew( SCheckBox ) .IsChecked( this, &FBlueprintGraphActionDetails::GetIsEditorCallableEvent ) .ToolTipText( LOCTEXT("EditorCallable_Tooltip", "Enable this event to be called from within the editor" )) .OnCheckStateChanged( this, &FBlueprintGraphActionDetails::OnEditorCallableEventModified ) ] ] ]
4800   Объявляет — const bool bShowDeprecated = bIsCustomEvent || bIsFunctionGraph;
4801   Если (bShowDeprecated)
4803     Объявляет — FFormatNamedArguments DeprecationTooltipFormatArgs;
4804     Если (bIsFunctionGraph)
4806       Вызывает DeprecationTooltipFormatArgs.Add(TEXT("FunctionOrCustomEvent"), LOCTEXT("FunctionOrEvent_Function", "function"))
4808     Иначе
4810       Вызывает DeprecationTooltipFormatArgs.Add(TEXT("FunctionOrCustomEvent"), LOCTEXT("FunctionOrEvent_CustomEvent", "custom event"))
4813     Объявляет — bool bIsOverride = false;
4814     Объявляет — FFunctionFromNodeHelper FunctionFromNode(FunctionEntryNode);
4815     Если (FunctionFromNode.Function)
4817       Записывает в bIsOverride значение (UEdGraphSchema_K2::GetCallableParentFunction(FunctionFromNode.Function) != nullptr)
4820     Объявляет — const FText DeprecatedTooltipText = FText::Format(LOCTEXT("DeprecatedFunction_Tooltip", "Deprecate usage of this {FunctionOrCustomEvent}. Any nodes that reference it will produce a compiler warning indicating that it should be removed or replaced."), DeprecationTooltipFormatArgs);
4822     Операция — Category.AddCustomRow(LOCTEXT("DeprecatedFunction", "Deprecated"), true) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("DeprecatedFunction", "Deprecated")) .ToolTipText(DeprecatedTooltipText) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FBlueprintGraphActionDetails::OnGetDeprecatedCheckboxState) .ToolTipText(DeprecatedTooltipText) .OnCheckStateChanged(this, &FBlueprintGraphActionDetails::OnDeprecatedChanged) .IsEnabled(!bIsOverride) ]
4839     Объявляет — const FText DeprecationMessageTooltipText = LOCTEXT("DeprecationMessage_Tooltip", "Optional message to include with the deprecation compiler warning. For example: \'X is no longer being used. Please replace with Y.\'");
4841     Операция — Category.AddCustomRow(LOCTEXT("DeprecationMessage", "Deprecation Message"), true) .IsEnabled(TAttribute<bool>(this, &FBlueprintGraphActionDetails::IsFunctionDeprecated)) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("DeprecationMessage", "Deprecation Message")) .ToolTipText(DeprecationMessageTooltipText) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SEditableTextBox) .Text(this, &FBlueprintGraphActionDetails::GetDeprecationMessageText) .OnTextCommitted(this, &FBlueprintGraphActionDetails::OnDeprecationMessageTextCommitted) .IsEnabled(!bIsOverride) .ToolTipText(this, &FBlueprintGraphActionDetails::GetDeprecationMessageText) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
4861   Объявляет — const bool bShowAccessSpecifiers = bIsCustomEvent || bIsFunctionGraph;
4862   Если (IsAccessSpecifierVisible())
4864     Операция — Category.AddCustomRow(LOCTEXT("AccessSpecifier", "Access Specifier")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("AccessSpecifier", "Access Specifier")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SAssignNew(AccessSpecifierComboButton, SComboButton) .ContentPadding(0.0f) .ButtonContent() [ SNew(STextBlock) .Text(this, &FBlueprintGraphActionDetails::GetCurrentAccessSpecifierName) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .MenuContent() [ SNew(SListView<TSharedPtr<FAccessSpecifierLabel> >) .ListItemsSource(&AccessSpecifierLabels) .OnGenerateRow(this, &FBlueprintGraphActionDetails::HandleGenerateRowAccessSpecifier) .OnSelectionChanged(this, &FBlueprintGraphActionDetails::OnAccessSpecifierSelected) ] ]
4891   Объявляет — IDetailCategoryBuilder& InputsCategory = DetailLayout.EditCategory("Inputs", LOCTEXT("FunctionDetailsInputs", "Inputs"));
4893   Объявляет — TSharedRef<FBlueprintGraphArgumentGroupLayout> InputArgumentGroup = MakeShareable(new FBlueprintGraphArgumentGroupLayout(SharedThis(this), FunctionEntryNode));
4895   Вызывает InputsCategory.AddCustomBuilder(InputArgumentGroup)
4897   Объявляет — TSharedRef<SHorizontalBox> InputsHeaderContentWidget = SNew(SHorizontalBox);
4898   Объявляет — TWeakPtr<SWidget> WeakInputsHeaderWidget = InputsHeaderContentWidget;
4900   Операция — InputsHeaderContentWidget->AddSlot() .HAlign(HAlign_Right) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(FMargin(1, 0)) .OnClicked(this, &FBlueprintGraphActionDetails::OnAddNewInputClicked) .Visibility(this, &FBlueprintGraphActionDetails::GetAddNewInputOutputVisibility) .HAlign(HAlign_Right) .ToolTipText(LOCTEXT("FunctionNewInputArgTooltip", "Create a new input argument")) .VAlign(VAlign_Center) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("FunctionNewInputArg"))) .IsEnabled(this, &FBlueprintGraphActionDetails::IsAddNewInputOutputEnabled) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.PlusCircle")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
4920   Вызывает InputsCategory.HeaderContent(InputsHeaderContentWidget)
4922   Если (bHasAGraph)
4924     Объявляет — IDetailCategoryBuilder& OutputsCategory = DetailLayout.EditCategory("Outputs", LOCTEXT("FunctionDetailsOutputs", "Outputs"));
4926     Объявляет — TSharedRef<FBlueprintGraphArgumentGroupLayout> OutputArgumentGroup = MakeShareable(new FBlueprintGraphArgumentGroupLayout(SharedThis(this), FunctionResultNode));
4928     Вызывает OutputsCategory.AddCustomBuilder(OutputArgumentGroup)
4930     Объявляет — TSharedRef<SHorizontalBox> OutputsHeaderContentWidget = SNew(SHorizontalBox);
4931     Объявляет — TWeakPtr<SWidget> WeakOutputsHeaderWidget = OutputsHeaderContentWidget;
4933     Операция — OutputsHeaderContentWidget->AddSlot() .HAlign(HAlign_Right) .Padding(FMargin(0,0,2,0)) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(FMargin(1, 0)) .OnClicked(this, &FBlueprintGraphActionDetails::OnAddNewOutputClicked) .Visibility(this, &FBlueprintGraphActionDetails::GetAddNewInputOutputVisibility) .HAlign(HAlign_Right) .ToolTipText(LOCTEXT("FunctionNewOutputArgTooltip", "Create a new output argument")) .VAlign(VAlign_Center) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("FunctionNewOutputArg"))) .IsEnabled(this, &FBlueprintGraphActionDetails::IsAddNewInputOutputEnabled) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.PlusCircle")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
4953     Вызывает OutputsCategory.HeaderContent(OutputsHeaderContentWidget)
4956   Если (bShowLocalVariables)
4958     Объявляет — const UEdGraph* TopLevelGraph = FBlueprintEditorUtils::GetTopLevelGraph(GetGraph());
4959     Объявляет — TSharedPtr<IPropertyHandle> LocalVariablesProperty = nullptr;
4960     Если (TopLevelGraph)
4962       Записывает в LocalVariablesProperty значение DetailLayout.AddObjectPropertyData({FunctionEntryNode}, TEXT("LocalVariables"))
4965     Объявляет — IDetailCategoryBuilder& LocalVarsCategory = DetailLayout.EditCategory("Local Variables", LOCTEXT("FunctionDetailsLocalVariables", "Local Variables"));
4966     Объявляет — TSharedRef<FBlueprintGraphLocalVariableGroupLayout> LocalVarsArgumentGroup = MakeShareable(new FBlueprintGraphLocalVariableGroupLayout(SharedThis(this), GetGraph(), GetBlueprintObj(), FindFunction(), LocalVariablesProperty));
4968     Вызывает LocalVarsCategory.AddCustomBuilder(LocalVarsArgumentGroup)
4970     Объявляет — TSharedRef<SHorizontalBox> LocalVarsHeaderContentWidget = SNew(SHorizontalBox);
4972     Вызывает LocalVarsCategory.HeaderContent(LocalVarsHeaderContentWidget)
4976   Объявляет — TWeakPtr<FBlueprintEditor> BlueprintEditor = MyBlueprint.Pin()->GetBlueprintEditor();
4977   Объявляет — FBlueprintEditorModule& BlueprintEditorModule = FModuleManager::GetModuleChecked<FBlueprintEditorModule>("Kismet");
4978   Объявляет — TArray<TSharedPtr<IDetailCustomization>> Customizations = BlueprintEditorModule.CustomizeFunction(FunctionEntryNode->GetClass(), BlueprintEditor.Pin());
4979   Вызывает ExternalDetailCustomizations.Append(Customizations)
4980   Если (ExternalDetailCustomizations.Num() > 0)
4982     Перебор — for (TSharedPtr<IDetailCustomization> ExternalDetailCustomization : ExternalDetailCustomizations)
4984       Вызывает ExternalDetailCustomization->CustomizeDetails(DetailLayout)
4988 Иначе
4988   Если (bHasAGraph)
4991     Объявляет — TWeakPtr<FBlueprintEditor> BlueprintEditor = MyBlueprint.Pin()->GetBlueprintEditor();
4992     Объявляет — FBlueprintEditorModule& BlueprintEditorModule = FModuleManager::GetModuleChecked<FBlueprintEditorModule>("Kismet");
4993     Объявляет — TArray<TSharedPtr<IDetailCustomization>> Customizations = BlueprintEditorModule.CustomizeGraph(GetGraph()->GetSchema(), BlueprintEditor.Pin());
4994     Вызывает ExternalDetailCustomizations.Append(Customizations)
4995     Если (ExternalDetailCustomizations.Num() > 0)
4997       Перебор — for (TSharedPtr<IDetailCustomization> ExternalDetailCustomization : ExternalDetailCustomizations)
4999         Вызывает ExternalDetailCustomization->CustomizeDetails(DetailLayout)
5002     Иначе
5004       Объявляет — IDetailCategoryBuilder& Category = DetailLayout.EditCategory("Graph", LOCTEXT("FunctionDetailsGraph", "Graph"));
5005       Операция — Category.AddCustomRow( FText::GetEmpty() ) .WholeRowContent() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text( LOCTEXT("GraphPresentButNotEditable", "Graph is not editable.") ) ]
5015 Если (MyBlueprint.IsValid())
5017   Объявляет — TWeakPtr<FBlueprintEditor> BlueprintEditor = MyBlueprint.Pin()->GetBlueprintEditor();
5018   Если (BlueprintEditor.IsValid())
5020     Записывает в BlueprintEditorRefreshDelegateHandle значение BlueprintEditor.Pin()->OnRefresh().AddSP(this, &FBlueprintGraphActionDetails::OnPostEditorRefresh)
```

<a id="sym-1042323"></a>

## FBlueprintGraphActionDetails::CustomizeDetails::LocalCustomEventUtils::IsNotCustomEventOverride

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 4629 · function

```
bool FBlueprintGraphActionDetails::CustomizeDetails::LocalCustomEventUtils::IsNotCustomEventOverride(TWeakObjectPtr<UK2Node_EditablePinBase> SelectedNode)
```

AST · строки 4629–4641

```
4631 Объявляет — bool bIsOverride = false;
4632 Если (SelectedNode.IsValid())
4634   Объявляет — UK2Node_CustomEvent const* SelectedCustomEvent = Cast<UK2Node_CustomEvent const>(SelectedNode.Get());
4635   Вызывает check(SelectedCustomEvent != nullptr)
4637   Записывает в bIsOverride значение SelectedCustomEvent->IsOverride()
4640 Возвращает !bIsOverride
```

<a id="sym-1042324"></a>

## FBlueprintGraphActionDetails::CustomizeDetails::LocalCustomEventUtils::GetDisabledTooltip

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 4644 · function

```
FText FBlueprintGraphActionDetails::CustomizeDetails::LocalCustomEventUtils::GetDisabledTooltip(TWeakObjectPtr<UK2Node_EditablePinBase> SelectedNode)
```

AST · строки 4644–4652

```
4646 Объявляет — FText ToolTipOut = FText::GetEmpty();
4647 Если (!IsNotCustomEventOverride(SelectedNode))
4649   Записывает в ToolTipOut значение LOCTEXT("CannotChangeOverrideReplication", "Cannot alter a custom-event's replication settings when it overrides an event declared in a parent.")
4651 Возвращает ToolTipOut
```

<a id="sym-1042325"></a>

## FBlueprintGraphActionDetails::CustomizeDetails::LocalCustomEventUtils::CanSetReliabilityProperty

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 4655 · function

```
bool FBlueprintGraphActionDetails::CustomizeDetails::LocalCustomEventUtils::CanSetReliabilityProperty(TWeakObjectPtr<UK2Node_EditablePinBase> SelectedNode)
```

AST · строки 4655–4666

```
4657 Объявляет — bool bIsReliabilitySettingEnabled = false;
4658 Если (IsNotCustomEventOverride(SelectedNode) && SelectedNode.IsValid())
4660   Объявляет — UK2Node_CustomEvent const* SelectedCustomEvent = Cast<UK2Node_CustomEvent const>(SelectedNode.Get());
4661   Вызывает check(SelectedCustomEvent != nullptr)
4663   Записывает в bIsReliabilitySettingEnabled значение ((SelectedCustomEvent->GetNetFlags() & FUNC_Net) != 0)
4665 Возвращает bIsReliabilitySettingEnabled
```

<a id="sym-1042326"></a>

## FBlueprintGraphActionDetails::IsFieldNotifyCheckVisible

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5026 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION bool FBlueprintGraphActionDetails::IsFieldNotifyCheckVisible() const
```

AST · строки 5026–5044

```
5028 Объявляет — bool bSupportedType = false;
5029 Объявляет — bool bIsEditable = false;
5030 Объявляет — bool bImplementsFieldNotify = false;
5031 Объявляет — UK2Node_EditablePinBase* FunctionEntryNode = FunctionEntryNodePtr.Get();
5032 Объявляет — UFunction* Function = FindFunction();
5034 Если (FunctionEntryNode && Function)
5036   Объявляет — UBlueprint* Blueprint = FunctionEntryNode->GetBlueprint();
5037   Объявляет — const bool bIsInterface = FBlueprintEditorUtils::IsInterfaceBlueprint(Blueprint);
5038   Записывает в bImplementsFieldNotify значение FBlueprintEditorUtils::ImplementsInterface(Blueprint, true, UNotifyFieldValueChanged::StaticClass())
5040   Записывает в bSupportedType значение !bIsInterface && FunctionEntryNode->IsA<UK2Node_FunctionEntry>()
5041   Записывает в bIsEditable значение FunctionEntryNode->IsEditable()
5043 Возвращает bSupportedType && bIsEditable && bImplementsFieldNotify
```

<a id="sym-1042327"></a>

## FBlueprintGraphActionDetails::GetIsFieldNotfyEnabled

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5046 · function

```
bool FBlueprintGraphActionDetails::GetIsFieldNotfyEnabled() const
```

AST · строки 5046–5056

```
5048 Объявляет — UK2Node_EditablePinBase* FunctionEntryNode = FunctionEntryNodePtr.Get();
5049 Объявляет — UK2Node_EditablePinBase* FunctionResultNode = FunctionResultNodePtr.Get();
5051 Если (FunctionEntryNode && FunctionResultNode)
5053   Возвращает GetIsConstFunction() == ECheckBoxState::Checked && GetIsPureFunction() == ECheckBoxState::Checked && FunctionEntryNode->GetAllPins().Num() == 1 && FunctionResultNode->GetAllPins().Num() == 2
5055 Возвращает false
```

<a id="sym-1042328"></a>

## FBlueprintGraphActionDetails::OnFieldNotifyCheckboxState

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5058 · function

```
ECheckBoxState FBlueprintGraphActionDetails::OnFieldNotifyCheckboxState() const
```

AST · строки 5058–5083

```
5060 Объявляет — UBlueprint* const BlueprintObj = GetBlueprintObj();
5062 Если (UFunction* Function = FindFunction())
5064   Объявляет — const FName FuncName = Function->GetFName();
5066   Если (BlueprintObj && GetIsFieldNotfyEnabled())
5068     Если (!FuncName.IsNone())
5070       Возвращает GetMetadataBlock()->HasMetaData(FBlueprintMetadata::MD_FieldNotify) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
5072     Иначе
5072       Если (BlueprintObj->GeneratedClass && BlueprintObj->GeneratedClass->ImplementsInterface(UNotifyFieldValueChanged::StaticClass()) && BlueprintObj->GeneratedClass->GetDefaultObject())
5074         Объявляет — TScriptInterface<INotifyFieldValueChanged> DefaultObject = BlueprintObj->GeneratedClass->GetDefaultObject();
5075         Возвращает DefaultObject->GetFieldNotificationDescriptor().GetField(BlueprintObj->GeneratedClass, FuncName).IsValid() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
5079   Вызывает FBlueprintEditorUtils::RemoveFieldNotifyFromAllMetadata(BlueprintObj, FuncName)
5080   Вызывает GetMetadataBlock()->RemoveMetaData(FBlueprintMetadata::MD_FieldNotify)
5082 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1042329"></a>

## FBlueprintGraphActionDetails::OnFieldNotifyChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5085 · function

```
void FBlueprintGraphActionDetails::OnFieldNotifyChanged(ECheckBoxState InNewState)
```

AST · строки 5085–5106

```
5087 Объявляет — UBlueprint* const BlueprintObj = GetBlueprintObj();
5088 Если (UFunction* Function = FindFunction())
5090   Объявляет — const FName FuncName = Function->GetFName();
5091   Объявляет — const bool bFuncIsFieldNotify = InNewState == ECheckBoxState::Checked;
5093   Если (BlueprintObj)
5095     Если (bFuncIsFieldNotify)
5097       Вызывает GetMetadataBlock()->SetMetaData(FBlueprintMetadata::MD_FieldNotify, FString())
5099     Иначе
5101       Вызывает FBlueprintEditorUtils::RemoveFieldNotifyFromAllMetadata(BlueprintObj, FuncName)
5102       Вызывает GetMetadataBlock()->RemoveMetaData(FBlueprintMetadata::MD_FieldNotify)
```

<a id="sym-1042330"></a>

## FBlueprintGraphActionDetails::OnGenerateReplicationComboWidget

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5108 · function

```
TSharedRef<ITableRow> FBlueprintGraphActionDetails::OnGenerateReplicationComboWidget(TSharedPtr<FReplicationSpecifierLabel> InNetFlag,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 5108–5117

```
5110 Возвращает SNew(STableRow< TSharedPtr<FString> >, OwnerTable) [ SNew( STextBlock ) .Text( InNetFlag.IsValid() ? InNetFlag.Get()->LocalizedName : FText::GetEmpty() ) .ToolTipText( InNetFlag.IsValid() ? InNetFlag.Get()->LocalizedToolTip : FText::GetEmpty() ) ]
```

<a id="sym-1042331"></a>

## FBlueprintGraphActionDetails::SetNetFlags

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5119 · function

```
void FBlueprintGraphActionDetails::SetNetFlags(TWeakObjectPtr<UK2Node_EditablePinBase> FunctionEntryNode,uint32 NetFlags)
```

AST · строки 5119–5154

```
5121 Если ( FunctionEntryNode.IsValid() )
5123   Объявляет — const int32 FlagsToSet = NetFlags ? FUNC_Net|NetFlags : 0;
5124   Объявляет — const int32 FlagsToClear = FUNC_Net|FUNC_NetMulticast|FUNC_NetServer|FUNC_NetClient;
5126   Если ( FlagsToSet != FlagsToClear )
5128     Объявляет — const FScopedTransaction Transaction( LOCTEXT("GraphSetNetFlags", "Change Replication") );
5129     Вызывает FunctionEntryNode->Modify()
5131     Объявляет — bool bBlueprintModified = false;
5133     Если (UK2Node_FunctionEntry* TypedEntryNode = Cast<UK2Node_FunctionEntry>(FunctionEntryNode.Get()))
5135       Объявляет — int32 ExtraFlags = TypedEntryNode->GetExtraFlags();
5136       Обновляет ExtraFlags операцией &= с ~FlagsToClear
5137       Обновляет ExtraFlags операцией |= с FlagsToSet
5138       Вызывает TypedEntryNode->SetExtraFlags(ExtraFlags)
5139       Записывает в bBlueprintModified значение true
5141     Если (UK2Node_CustomEvent* CustomEventNode = Cast<UK2Node_CustomEvent>(FunctionEntryNode.Get()))
5143       Обновляет CustomEventNode->FunctionFlags операцией &= с ~FlagsToClear
5144       Обновляет CustomEventNode->FunctionFlags операцией |= с FlagsToSet
5145       Записывает в bBlueprintModified значение true
5148     Если ( bBlueprintModified )
5150       Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified( FunctionEntryNode->GetBlueprint() )
```

<a id="sym-1042332"></a>

## FBlueprintGraphActionDetails::GetCurrentReplicatedEventString

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5156 · function

```
FText FBlueprintGraphActionDetails::GetCurrentReplicatedEventString() const
```

AST · строки 5156–5178

```
5158 Объявляет — const UK2Node_EditablePinBase* FunctionEntryNode = FunctionEntryNodePtr.Get();
5159 Объявляет — const UK2Node_CustomEvent* CustomEvent = Cast<const UK2Node_CustomEvent>(FunctionEntryNode);
5161 Объявляет — uint32 const ReplicatedNetMask = (FUNC_NetMulticast | FUNC_NetServer | FUNC_NetClient);
5163 Объявляет — FText ReplicationText;
5165 Если (CustomEvent)
5167   Объявляет — uint32 NetFlags = CustomEvent->FunctionFlags & ReplicatedNetMask;
5168   Если (CustomEvent->IsOverride())
5170     Объявляет — UFunction* SuperFunction = FindUField<UFunction>(CustomEvent->GetBlueprint()->ParentClass, CustomEvent->CustomFunctionName);
5171     Вызывает check(SuperFunction != NULL)
5173     Записывает в NetFlags значение SuperFunction->FunctionFlags & ReplicatedNetMask
5175   Записывает в ReplicationText значение ReplicationSpecifierProperName(NetFlags)
5177 Возвращает ReplicationText
```

<a id="sym-1042333"></a>

## FBaseBlueprintGraphActionDetails::AttemptToCreateResultNode

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5180 · function

```
bool FBaseBlueprintGraphActionDetails::AttemptToCreateResultNode()
```

AST · строки 5180–5187

```
5182 Если (!FunctionResultNodePtr.IsValid())
5184   Записывает в FunctionResultNodePtr значение FBlueprintEditorUtils::FindOrCreateFunctionResultNode(FunctionEntryNodePtr.Get())
5186 Возвращает FunctionResultNodePtr.IsValid()
```

<a id="sym-1042334"></a>

## FBaseBlueprintGraphActionDetails::~FBaseBlueprintGraphActionDetails

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5189 · function

```
FBaseBlueprintGraphActionDetails::~FBaseBlueprintGraphActionDetails()
```

AST · строки 5189–5200

```
5191 Если (BlueprintEditorRefreshDelegateHandle.IsValid() && MyBlueprint.IsValid())
5194   Объявляет — TWeakPtr<FBlueprintEditor> BlueprintEditor = MyBlueprint.Pin()->GetBlueprintEditor();
5195   Если (BlueprintEditor.IsValid())
5197     Вызывает BlueprintEditor.Pin()->OnRefresh().Remove(BlueprintEditorRefreshDelegateHandle)
```

<a id="sym-1042335"></a>

## FBaseBlueprintGraphActionDetails::OnPostEditorRefresh

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5202 · function

```
void FBaseBlueprintGraphActionDetails::OnPostEditorRefresh()
```

AST · строки 5202–5207

```
5205 Вызывает RegenerateInputsChildrenDelegate.ExecuteIfBound()
5206 Вызывает RegenerateOutputsChildrenDelegate.ExecuteIfBound()
```

<a id="sym-1042336"></a>

## FBaseBlueprintGraphActionDetails::SetRefreshDelegate

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5209 · function

```
void FBaseBlueprintGraphActionDetails::SetRefreshDelegate(FSimpleDelegate RefreshDelegate,bool bForInputs)
```

AST · строки 5209–5212

```
5211 Записывает в ((bForInputs) ? RegenerateInputsChildrenDelegate : RegenerateOutputsChildrenDelegate) значение RefreshDelegate
```

<a id="sym-1042337"></a>

## FBlueprintGraphActionDetails::GetIsEditorCallableEvent

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5214 · function

```
ECheckBoxState FBlueprintGraphActionDetails::GetIsEditorCallableEvent() const
```

AST · строки 5214–5236

```
5216 Объявляет — ECheckBoxState Result = ECheckBoxState::Unchecked;
5218 Если ( FunctionEntryNodePtr.IsValid() )
5220   Если ( UK2Node_CustomEvent* CustomEventNode = Cast<UK2Node_CustomEvent>(FunctionEntryNodePtr.Get()))
5222     Если ( CustomEventNode->bCallInEditor )
5224       Записывает в Result значение ECheckBoxState::Checked
5227   Иначе
5227     Если ( UK2Node_FunctionEntry* EntryPoint = Cast<UK2Node_FunctionEntry>(FunctionEntryNodePtr.Get()) )
5229       Если ( EntryPoint->MetaData.bCallInEditor )
5231         Записывает в Result значение ECheckBoxState::Checked
5235 Возвращает Result
```

<a id="sym-1042338"></a>

## FBlueprintGraphActionDetails::OnEditorCallableEventModified

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5238 · function

```
void FBlueprintGraphActionDetails::OnEditorCallableEventModified(const ECheckBoxState NewCheckedState) const
```

AST · строки 5238–5266

```
5240 Если ( FunctionEntryNodePtr.IsValid() )
5242   Объявляет — const bool bCallInEditor = NewCheckedState == ECheckBoxState::Checked;
5243   Объявляет — const FText TransactionType = bCallInEditor ? LOCTEXT( "DisableCallInEditor", "Disable Call In Editor " ) : LOCTEXT( "EnableCallInEditor", "Enable Call In Editor" );
5246   Если ( UK2Node_CustomEvent* CustomEventNode = Cast<UK2Node_CustomEvent>(FunctionEntryNodePtr.Get()) )
5248     Если ( UBlueprint* Blueprint = FunctionEntryNodePtr->GetBlueprint() )
5250       Объявляет — const FScopedTransaction Transaction( TransactionType );
5251       Записывает в CustomEventNode->bCallInEditor значение bCallInEditor
5252       Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified( CustomEventNode->GetBlueprint() )
5255   Иначе
5255     Если ( UK2Node_FunctionEntry* EntryPoint = Cast<UK2Node_FunctionEntry>(FunctionEntryNodePtr.Get()) )
5257       Объявляет — const FScopedTransaction Transaction( TransactionType );
5258       Записывает в EntryPoint->MetaData.bCallInEditor значение bCallInEditor
5259       Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified( EntryPoint->GetBlueprint() )
5261     Иначе
5263       Вызывает checkf(false, TEXT("Only Events and Functions are Callable In Editor"))
```

<a id="sym-1042339"></a>

## FBlueprintGraphActionDetails::IsFunctionDeprecated

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5268 · function

```
bool FBlueprintGraphActionDetails::IsFunctionDeprecated() const
```

AST · строки 5268–5291

```
5270 Объявляет — bool bIsDeprecated = false;
5272 Объявляет — UK2Node_EditablePinBase* Node = FunctionEntryNodePtr.Get();
5273 Если (Node != nullptr)
5275   Объявляет — UK2Node_CustomEvent* CustomEventNode = Cast<UK2Node_CustomEvent>(Node);
5276   Если (CustomEventNode != nullptr)
5278     Записывает в bIsDeprecated значение CustomEventNode->bIsDeprecated
5280   Иначе
5282     Объявляет — UK2Node_FunctionEntry* FunctionEntryNode = Cast<UK2Node_FunctionEntry>(Node);
5283     Если (FunctionEntryNode != nullptr)
5285       Записывает в bIsDeprecated значение FunctionEntryNode->MetaData.bIsDeprecated
5290 Возвращает bIsDeprecated
```

<a id="sym-1042340"></a>

## FBlueprintGraphActionDetails::OnGetDeprecatedCheckboxState

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5293 · function

```
ECheckBoxState FBlueprintGraphActionDetails::OnGetDeprecatedCheckboxState() const
```

AST · строки 5293–5296

```
5295 Возвращает IsFunctionDeprecated() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1042341"></a>

## FBlueprintGraphActionDetails::OnDeprecatedChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5298 · function

```
void FBlueprintGraphActionDetails::OnDeprecatedChanged(ECheckBoxState InNewState)
```

AST · строки 5298–5317

```
5300 Объявляет — const bool bIsDeprecated = (InNewState == ECheckBoxState::Checked);
5302 Объявляет — UK2Node_EditablePinBase* Node = FunctionEntryNodePtr.Get();
5303 Если (Node != nullptr)
5305   Объявляет — UK2Node_CustomEvent* CustomEventNode = Cast<UK2Node_CustomEvent>(Node);
5306   Если (CustomEventNode != nullptr)
5308     Записывает в CustomEventNode->bIsDeprecated значение bIsDeprecated
5310   Иначе
5312     Записывает в CastChecked<UK2Node_FunctionEntry>(Node)->MetaData.bIsDeprecated значение bIsDeprecated
5315   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Node->GetBlueprint())
```

<a id="sym-1042342"></a>

## FBlueprintGraphActionDetails::GetDeprecationMessageText

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5319 · function

```
FText FBlueprintGraphActionDetails::GetDeprecationMessageText() const
```

AST · строки 5319–5342

```
5321 Объявляет — FText DeprecationMessage;
5323 Объявляет — UK2Node_EditablePinBase* Node = FunctionEntryNodePtr.Get();
5324 Если (Node != nullptr)
5326   Объявляет — UK2Node_CustomEvent* CustomEventNode = Cast<UK2Node_CustomEvent>(Node);
5327   Если (CustomEventNode != nullptr)
5329     Записывает в DeprecationMessage значение FText::FromString(CustomEventNode->DeprecationMessage)
5331   Иначе
5333     Объявляет — UK2Node_FunctionEntry* FunctionEntryNode = Cast<UK2Node_FunctionEntry>(Node);
5334     Если (FunctionEntryNode != nullptr)
5336       Записывает в DeprecationMessage значение FText::FromString(FunctionEntryNode->MetaData.DeprecationMessage)
5341 Возвращает DeprecationMessage
```

<a id="sym-1042343"></a>

## FBlueprintGraphActionDetails::OnDeprecationMessageTextCommitted

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5344 · function

```
void FBlueprintGraphActionDetails::OnDeprecationMessageTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit)
```

AST · строки 5344–5363

```
5346 Объявляет — const FString DeprecationMessage = NewText.ToString();
5348 Объявляет — UK2Node_EditablePinBase* Node = FunctionEntryNodePtr.Get();
5349 Если (Node != nullptr)
5351   Объявляет — UK2Node_CustomEvent* CustomEventNode = Cast<UK2Node_CustomEvent>(Node);
5352   Если (CustomEventNode != nullptr)
5354     Записывает в CustomEventNode->DeprecationMessage значение DeprecationMessage
5356   Иначе
5358     Записывает в CastChecked<UK2Node_FunctionEntry>(Node)->MetaData.DeprecationMessage значение DeprecationMessage
5361   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Node->GetBlueprint())
```

<a id="sym-1042344"></a>

## FBlueprintDelegateActionDetails::GetDelegateProperty

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5365 · function

```
FMulticastDelegateProperty * FBlueprintDelegateActionDetails::GetDelegateProperty() const
```

AST · строки 5365–5375

```
5367 Если (MyBlueprint.IsValid())
5369   Если (const FEdGraphSchemaAction_K2Delegate* DelegateVar = MyBlueprint.Pin()->SelectionAsDelegate())
5371     Возвращает DelegateVar->GetDelegateProperty()
5374 Возвращает NULL
```

<a id="sym-1042345"></a>

## FBlueprintDelegateActionDetails::IsBlueprintProperty

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5377 · function

```
bool FBlueprintDelegateActionDetails::IsBlueprintProperty() const
```

AST · строки 5377–5387

```
5379 Объявляет — const FMulticastDelegateProperty* Property = GetDelegateProperty();
5380 Объявляет — const UBlueprint* Blueprint = GetBlueprintObj();
5381 Если (Property && Blueprint)
5383   Возвращает (Property->GetOwner<UObject>() == Blueprint->SkeletonGeneratedClass)
5386 Возвращает false
```

<a id="sym-1042346"></a>

## FBlueprintDelegateActionDetails::SetEntryNode

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5389 · function

```
void FBlueprintDelegateActionDetails::SetEntryNode()
```

AST · строки 5389–5401

```
5391 Если (UEdGraph* NewTargetGraph = GetGraph())
5393   Объявляет — TArray<UK2Node_FunctionEntry*> EntryNodes;
5394   Вызывает NewTargetGraph->GetNodesOfClass(EntryNodes)
5396   Если ((EntryNodes.Num() > 0) && EntryNodes[0]->IsEditable())
5398     Записывает в FunctionEntryNodePtr значение EntryNodes[0]
```

<a id="sym-1042347"></a>

## FBlueprintDelegateActionDetails::GetGraph

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5403 · function

```
UEdGraph * FBlueprintDelegateActionDetails::GetGraph() const
```

AST · строки 5403–5413

```
5405 Если (MyBlueprint.IsValid())
5407   Если (const FEdGraphSchemaAction_K2Delegate* DelegateVar = MyBlueprint.Pin()->SelectionAsDelegate())
5409     Возвращает DelegateVar->EdGraph
5412 Возвращает NULL
```

<a id="sym-1042348"></a>

## FBlueprintDelegateActionDetails::CustomizeDetails

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5415 · function

```
void FBlueprintDelegateActionDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 5415–5489

```
5417 Записывает в DetailsLayoutPtr значение &DetailLayout
5418 Записывает в ObjectsBeingEdited значение DetailsLayoutPtr->GetSelectedObjects()
5420 Вызывает SetEntryNode()
5422 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
5423 Объявляет — const FSlateFontInfo DetailFontInfo = IDetailLayoutBuilder::GetDetailFont();
5425 Если (UK2Node_EditablePinBase* FunctionEntryNode = FunctionEntryNodePtr.Get())
5427   Объявляет — IDetailCategoryBuilder& InputsCategory = DetailLayout.EditCategory("DelegateInputs", LOCTEXT("DelegateDetailsInputs", "Inputs"));
5428   Объявляет — TSharedRef<FBlueprintGraphArgumentGroupLayout> InputArgumentGroup = MakeShareable(new FBlueprintGraphArgumentGroupLayout(SharedThis(this), FunctionEntryNode));
5429   Вызывает InputsCategory.AddCustomBuilder(InputArgumentGroup)
5431   Объявляет — TSharedRef<SHorizontalBox> InputsHeaderContentWidget = SNew(SHorizontalBox);
5432   Объявляет — TWeakPtr<SWidget> WeakInputsHeaderWidget = InputsHeaderContentWidget;
5433   Операция — InputsHeaderContentWidget->AddSlot() [ SNew(SHorizontalBox) ]
5437   Операция — InputsHeaderContentWidget->AddSlot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "RoundButton") .ForegroundColor(FAppStyle::Get().GetSlateColor("DefaultForeground")) .ContentPadding(FMargin(2, 0)) .OnClicked(this, &FBlueprintDelegateActionDetails::OnAddNewInputClicked) .HAlign(HAlign_Right) .ToolTipText(LOCTEXT("DelegateNewOutputArgTooltip", "Create a new input argument")) .VAlign(VAlign_Center) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("DelegateNewInputArg"))) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0, 1)) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Plus")) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(2, 0, 0, 0)) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFontBold()) .Text(LOCTEXT("DelegateNewParameterInputArg", "New Parameter")) .Visibility(this, &FBlueprintDelegateActionDetails::OnGetSectionTextVisibility, WeakInputsHeaderWidget) .ShadowOffset(FVector2D(1, 1)) ] ] ]
5471   Вызывает InputsCategory.HeaderContent(InputsHeaderContentWidget)
5473   Вызывает CollectAvailibleSignatures()
5475   Операция — InputsCategory.AddCustomRow( LOCTEXT("CopySignatureFrom", "Copy signature from") ) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("CopySignatureFrom", "Copy signature from")) .Font( DetailFontInfo ) ] .ValueContent() [ SAssignNew(CopySignatureComboButton, STextComboBox) .OptionsSource(&FunctionsToCopySignatureFrom) .OnSelectionChanged(this, &FBlueprintDelegateActionDetails::OnFunctionSelected) ]
```

<a id="sym-1042349"></a>

## FBlueprintDelegateActionDetails::CollectAvailibleSignatures

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5491 · function

```
void FBlueprintDelegateActionDetails::CollectAvailibleSignatures()
```

AST · строки 5491–5515

```
5493 Вызывает FunctionsToCopySignatureFrom.Empty()
5494 Если (FMulticastDelegateProperty* Property = GetDelegateProperty())
5496   Если (UClass* ScopeClass = Property->GetOwner<UClass>())
5498     Цикл — for(TFieldIterator<UFunction> It(ScopeClass, EFieldIteratorFlags::IncludeSuper); It; ++It)
5500       Объявляет — UFunction* Func = *It;
5501       Если (UEdGraphSchema_K2::FunctionCanBeUsedInDelegate(Func) && !UEdGraphSchema_K2::HasFunctionAnyOutputParameter(Func))
5503         Объявляет — TSharedPtr<FString> ItemData = MakeShareable(new FString(Func->GetName()));
5504         Вызывает FunctionsToCopySignatureFrom.Add(ItemData)
5509     Вызывает FunctionsToCopySignatureFrom.Sort([](const TSharedPtr<FString>& ElementA, const TSharedPtr<FString>& ElementB) -> bool { return *ElementA < *ElementB; })
```

<a id="sym-1042350"></a>

## FBlueprintDelegateActionDetails::CollectAvailibleSignatures::__anon967bf1260902

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5510 · function

```
bool FBlueprintDelegateActionDetails::CollectAvailibleSignatures::__anon967bf1260902(const TSharedPtr<FString>& ElementA, const TSharedPtr<FString>& ElementB)
```

Лямбда AST · строки 5510–5512

```
5509 Захват лямбды — []
5511 Возвращает *ElementA < *ElementB
```

<a id="sym-1042351"></a>

## FBlueprintDelegateActionDetails::OnFunctionSelected

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5517 · function

```
void FBlueprintDelegateActionDetails::OnFunctionSelected(TSharedPtr<FString> FunctionName,ESelectInfo::Type SelectInfo)
```

AST · строки 5517–5549

```
5519 Объявляет — UK2Node_EditablePinBase* FunctionEntryNode = FunctionEntryNodePtr.Get();
5520 Объявляет — FMulticastDelegateProperty* Property = GetDelegateProperty();
5521 Объявляет — UClass* ScopeClass = Property ? Property->GetOwner<UClass>() : NULL;
5522 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
5524 Если (FunctionEntryNode && FunctionName.IsValid() && ScopeClass)
5526   Объявляет — const FName Name( *(*FunctionName) );
5527   Если (UFunction* NewSignature = ScopeClass->FindFunctionByName(Name))
5529     Объявляет — const FScopedTransaction Transaction(LOCTEXT("CopySignature", "Copy Signature"));
5531     Цикл с условием — while (FunctionEntryNode->UserDefinedPins.Num())
5533       Объявляет — TSharedPtr<FUserPinInfo> Pin = FunctionEntryNode->UserDefinedPins[0];
5534       Вызывает FunctionEntryNode->RemoveUserDefinedPin(Pin)
5537     Цикл — for (TFieldIterator<FProperty> PropIt(NewSignature); PropIt && (PropIt->PropertyFlags & CPF_Parm); ++PropIt)
5539       Объявляет — FProperty* FuncParam = *PropIt;
5540       Объявляет — FEdGraphPinType TypeOut;
5541       Вызывает Schema->ConvertPropertyToPinType(FuncParam, TypeOut)
5542       Объявляет — UEdGraphPin* EdGraphPin = FunctionEntryNode->CreateUserDefinedPin(FuncParam->GetFName(), TypeOut, EGPD_Output);
5543       Вызывает ensure(EdGraphPin)
5546     Вызывает OnParamsChanged(FunctionEntryNode)
```

<a id="sym-1042352"></a>

## FBaseBlueprintGraphActionDetails::OnParamsChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5551 · function

```
void FBaseBlueprintGraphActionDetails::OnParamsChanged(UK2Node_EditablePinBase * TargetNode,bool bForceRefresh)
```

AST · строки 5551–5575

```
5553 Объявляет — UEdGraph* Graph = GetGraph();
5556 Если (TargetNode)
5558   Вызывает RegenerateInputsChildrenDelegate.ExecuteIfBound()
5559   Вызывает RegenerateOutputsChildrenDelegate.ExecuteIfBound()
5563   Объявляет — const bool bCurDisableOrphanSaving = TargetNode->bDisableOrphanPinSaving;
5564   Записывает в TargetNode->bDisableOrphanPinSaving значение true
5566   Вызывает TargetNode->ReconstructNode()
5568   Записывает в TargetNode->bDisableOrphanPinSaving значение bCurDisableOrphanSaving
5571   Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
5573   Вызывает K2Schema->HandleParameterDefaultValueChanged(TargetNode)
```

<a id="sym-1042353"></a>

## FBlueprintDelegateActionDetails::OnGetSectionTextVisibility

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5577 · function

```
EVisibility FBlueprintDelegateActionDetails::OnGetSectionTextVisibility(TWeakPtr<SWidget> RowWidget) const
```

AST · строки 5577–5590

```
5579 Объявляет — bool ShowText = RowWidget.Pin()->IsHovered();
5582 Если (ShowText)
5584   Возвращает EVisibility::SelfHitTestInvisible
5586 Иначе
5588   Возвращает EVisibility::Collapsed
```

<a id="sym-1042354"></a>

## FPinRenamedHelper::EditMacroInstance

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5597 · function

```
void FPinRenamedHelper::EditMacroInstance(UK2Node_MacroInstance * MacroInstance,UBlueprint * Blueprint)
```

AST · строки 5597–5604

```
5599 Вызывает NodesToRename.Add(MacroInstance)
5600 Если (Blueprint)
5602   Вызывает ModifiedBlueprints.Add(Blueprint)
```

<a id="sym-1042355"></a>

## FPinRenamedHelper::EditCallSite

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5606 · function

```
void FPinRenamedHelper::EditCallSite(UK2Node_CallFunction * CallSite,UBlueprint * Blueprint)
```

AST · строки 5606–5613

```
5608 Вызывает NodesToRename.Add(CallSite)
5609 Если (Blueprint)
5611   Вызывает ModifiedBlueprints.Add(Blueprint)
```

<a id="sym-1042356"></a>

## FBaseBlueprintGraphActionDetails::OnVerifyPinRename

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5616 · function

```
bool FBaseBlueprintGraphActionDetails::OnVerifyPinRename(UK2Node_EditablePinBase * InTargetNode,const FName InOldName,const FString & InNewName,FText & OutErrorMessage)
```

AST · строки 5616–5671

```
5619 Если (InOldName.ToString() == InNewName)
5621   Возвращает true
5624 Если (InNewName.Len() >= NAME_SIZE)
5626   Записывает в OutErrorMessage значение FText::Format( LOCTEXT("PinNameTooLong", "The name you entered is too long. Names must be less than {0} characters"), FText::AsNumber( NAME_SIZE ) )
5627   Возвращает false
5630 Объявляет — static const TArray<FString> ReservedParamNames = { TEXT("None"), TEXT("Self") };
5636 Перебор — for(const FString& ReservedName : ReservedParamNames)
5638   Если (!FCString::Stricmp(*InNewName, *ReservedName))
5640     Записывает в OutErrorMessage значение FText::Format(LOCTEXT("PinNameIsReserved", "'{0}' is a reserved name"), FText::FromString(ReservedName))
5641     Возвращает false
5645 Если (InTargetNode)
5647   Объявляет — UK2Node_EditablePinBase* EntryNode = FunctionEntryNodePtr.Get();
5648   Объявляет — UK2Node_EditablePinBase* ResultNode = FunctionResultNodePtr.Get();
5649   Объявляет — const FName NewFName = *InNewName;
5651   Объявляет — ERenamePinResult RenameResult = InTargetNode->RenameUserDefinedPin(InOldName, NewFName, true);
5653   Если (RenameResult != ERenamePinResult_NameCollision)
5655     Объявляет — UK2Node_EditablePinBase* OtherNode = (InTargetNode == EntryNode) ? ResultNode : EntryNode;
5658     Если (OtherNode)
5660       Записывает в RenameResult значение OtherNode->RenameUserDefinedPin(InOldName, NewFName, true)
5664   Если (RenameResult == ERenamePinResult_NameCollision)
5666     Записывает в OutErrorMessage значение LOCTEXT("ConflictsWithProperty", "Conflicts with another local variable or function parameter!")
5667     Возвращает false
5670 Возвращает true
```

<a id="sym-1042357"></a>

## FBaseBlueprintGraphActionDetails::OnPinRenamed

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5673 · function

```
bool FBaseBlueprintGraphActionDetails::OnPinRenamed(UK2Node_EditablePinBase * TargetNode,const FName OldName,const FString & NewName)
```

AST · строки 5673–5783

```
5676 Объявляет — FText ErrorMessage;
5677 Если (!OnVerifyPinRename(TargetNode, OldName, NewName, ErrorMessage))
5679   Возвращает false
5682 Объявляет — UEdGraph* Graph = GetGraph();
5684 Если (TargetNode)
5686   Объявляет — FPinRenamedHelper PinRenamedHelper;
5688   Объявляет — const FScopedTransaction Transaction(LOCTEXT("RenameParam", "Rename Parameter"));
5690   Объявляет — TArray<UK2Node_EditablePinBase*> TerminalNodes = GatherAllResultNodes(FunctionResultNodePtr.Get());
5691   Если (UK2Node_EditablePinBase* EntryNode = FunctionEntryNodePtr.Get())
5693     Вызывает TerminalNodes.Add(EntryNode)
5696   Объявляет — bool bHasFunctionEntryNode = false;
5697   Объявляет — bool bHasFunctionResultNode = false;
5698   Перебор — for (UK2Node_EditablePinBase* TerminalNode : TerminalNodes)
5700     Вызывает TerminalNode->Modify()
5701     Вызывает PinRenamedHelper.NodesToRename.Add(TerminalNode)
5705     Обновляет bHasFunctionEntryNode операцией |= с TerminalNode->IsA<UK2Node_FunctionEntry>()
5706     Обновляет bHasFunctionResultNode операцией |= с TerminalNode->IsA<UK2Node_FunctionResult>()
5709   Объявляет — UBlueprint* TargetBlueprint = GetBlueprintObj();
5710   Вызывает PinRenamedHelper.ModifiedBlueprints.Add(TargetBlueprint)
5713   Вызывает PinRenamedHelper.Broadcast(TargetBlueprint, TargetNode, Graph)
5715   Объявляет — const FName NewFName = *NewName;
5718   Перебор — for (UK2Node* NodeToRename : PinRenamedHelper.NodesToRename)
5720     Если (ERenamePinResult::ERenamePinResult_NameCollision == NodeToRename->RenameUserDefinedPin(OldName, NewFName, /*bTest =*/ true))
5722       Возвращает false
5727   Перебор — for (UK2Node* NodeToRename : PinRenamedHelper.NodesToRename)
5730     Вызывает NodeToRename->RenameUserDefinedPin(OldName, NewFName, /*bTest =*/ false)
5735   Перебор — for (UK2Node_EditablePinBase* TerminalNode : TerminalNodes)
5737     Объявляет — TSharedPtr<FUserPinInfo>* UDPinPtr = TerminalNode->UserDefinedPins.FindByPredicate([&](TSharedPtr<FUserPinInfo>& Pin) { return Pin.IsValid() && (Pin->PinName == OldName); });
5741     Если (UDPinPtr)
5743       Записывает в (*UDPinPtr)->PinName значение NewFName
5749   Если (bHasFunctionEntryNode)
5751     Если (!Graph)
5754       Возвращает false
5757     Объявляет — TArray<UK2Node_VariableGet*> GetterNodes;
5758     Вызывает Graph->GetNodesOfClass<UK2Node_VariableGet>(GetterNodes)
5760     Перебор — for (UK2Node_VariableGet* GetterNode : GetterNodes)
5762       Вызывает check(GetterNode)
5763       Если (GetterNode->ReferencesVariable(OldName, nullptr))
5765         Вызывает GetterNode->HandleVariableRenamed(TargetBlueprint, TargetBlueprint->GeneratedClass, Graph, OldName, NewFName)
5769     Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(TargetBlueprint)
5771   Иначе
5771     Если (bHasFunctionResultNode)
5773       Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(TargetBlueprint)
5777   Перебор — for (UBlueprint* ModifiedBlueprint : PinRenamedHelper.ModifiedBlueprints)
5779     Вызывает ModifiedBlueprint->BroadcastChanged()
5782 Возвращает true
```

<a id="sym-1042358"></a>

## FBaseBlueprintGraphActionDetails::OnPinRenamed::__anon967bf1260a02

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5738 · function

```
FBaseBlueprintGraphActionDetails::OnPinRenamed::__anon967bf1260a02(TSharedPtr<FUserPinInfo>& Pin)
```

Лямбда AST · строки 5738–5740

```
5737 Захват лямбды — [&]
5739 Возвращает Pin.IsValid() && (Pin->PinName == OldName)
```

<a id="sym-1042359"></a>

## FBlueprintGraphActionDetails::SetEntryAndResultNodes

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5785 · function

```
void FBlueprintGraphActionDetails::SetEntryAndResultNodes()
```

AST · строки 5785–5799

```
5788 Записывает в FunctionEntryNodePtr значение nullptr
5789 Записывает в FunctionResultNodePtr значение nullptr
5791 Если (UEdGraph* NewTargetGraph = GetGraph())
5793   Вызывает FBlueprintEditorUtils::GetEntryAndResultNodes(NewTargetGraph, FunctionEntryNodePtr, FunctionResultNodePtr)
5795 Иначе
5795   Если (UK2Node_EditablePinBase* Node = GetEditableNode())
5797     Записывает в FunctionEntryNodePtr значение Node
```

<a id="sym-1042360"></a>

## FBaseBlueprintGraphActionDetails::GetGraph

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5801 · function

```
UEdGraph * FBaseBlueprintGraphActionDetails::GetGraph() const
```

AST · строки 5801–5832

```
5803 Вызывает check(ObjectsBeingEdited.Num() > 0)
5805 Если (ObjectsBeingEdited.Num() == 1)
5807   Объявляет — UObject* const Object = ObjectsBeingEdited[0].Get();
5808   Если (!Object)
5810     Возвращает nullptr
5813   Если (Object->IsA<UK2Node_Composite>())
5815     Возвращает Cast<UK2Node_Composite>(Object)->BoundGraph
5817   Иначе
5817     Если (!Object->IsA<UK2Node_MacroInstance>() && (Object->IsA<UK2Node_Tunnel>() || Object->IsA<UK2Node_FunctionTerminator>()))
5819       Возвращает Cast<UK2Node>(Object)->GetGraph()
5821     Иначе
5821       Если (UK2Node_CallFunction* FunctionCall = Cast<UK2Node_CallFunction>(Object))
5823         Возвращает FindObject<UEdGraph>(FunctionCall->GetBlueprint(), *(FunctionCall->FunctionReference.GetMemberName().ToString()))
5825       Иначе
5825         Если (Object->IsA<UEdGraph>())
5827           Возвращает Cast<UEdGraph>(Object)
5831 Возвращает nullptr
```

<a id="sym-1042361"></a>

## FBlueprintGraphActionDetails::GetEditableNode

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5834 · function

```
UK2Node_EditablePinBase * FBlueprintGraphActionDetails::GetEditableNode() const
```

AST · строки 5834–5853

```
5836 Вызывает check(ObjectsBeingEdited.Num() > 0)
5838 Если (ObjectsBeingEdited.Num() == 1)
5840   Объявляет — UObject* const Object = ObjectsBeingEdited[0].Get();
5841   Если (!Object)
5843     Возвращает nullptr
5846   Если (Object->IsA<UK2Node_CustomEvent>())
5848     Возвращает Cast<UK2Node_CustomEvent>(Object)
5852 Возвращает nullptr
```

<a id="sym-1042362"></a>

## FBlueprintGraphActionDetails::FindFunction

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5855 · function

```
UFunction * FBlueprintGraphActionDetails::FindFunction() const
```

AST · строки 5855–5878

```
5857 Если (UK2Node_CustomEvent* EventNode = Cast<UK2Node_CustomEvent>(FunctionEntryNodePtr.Get()))
5859   Возвращает FFunctionFromNodeHelper::FunctionFromNode(EventNode)
5861 Иначе
5861   Если (UEdGraph* Graph = GetGraph())
5863     Если (UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraph(Graph))
5865       Объявляет — UClass* Class = Blueprint->SkeletonGeneratedClass;
5867       Цикл — for (TFieldIterator<UFunction> FunctionIt(Class, EFieldIteratorFlags::IncludeSuper); FunctionIt; ++FunctionIt)
5869         Объявляет — UFunction* Function = *FunctionIt;
5870         Если (Function->GetName() == Graph->GetName())
5872           Возвращает Function
5877 Возвращает nullptr
```

<a id="sym-1042363"></a>

## FBlueprintGraphActionDetails::GetMetadataBlock

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5880 · function

```
FKismetUserDeclaredFunctionMetadata * FBlueprintGraphActionDetails::GetMetadataBlock() const
```

AST · строки 5880–5898

```
5882 Объявляет — UK2Node_EditablePinBase* FunctionEntryNode = FunctionEntryNodePtr.Get();
5883 Если (UK2Node_FunctionEntry* TypedEntryNode = Cast<UK2Node_FunctionEntry>(FunctionEntryNode))
5885   Возвращает &(TypedEntryNode->MetaData)
5887 Иначе
5887   Если (UK2Node_Tunnel* TunnelNode = ExactCast<UK2Node_Tunnel>(FunctionEntryNode))
5890     Возвращает &(TunnelNode->MetaData)
5892   Иначе
5892     Если (UK2Node_CustomEvent* EventNode = Cast<UK2Node_CustomEvent>(FunctionEntryNode))
5894       Возвращает &(EventNode->GetUserDefinedMetaData())
5897 Возвращает nullptr
```

<a id="sym-1042364"></a>

## FBlueprintGraphActionDetails::OnGetTooltipText

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5900 · function

```
FText FBlueprintGraphActionDetails::OnGetTooltipText() const
```

AST · строки 5900–5910

```
5902 Если (FKismetUserDeclaredFunctionMetadata* Metadata = GetMetadataBlock())
5904   Возвращает Metadata->ToolTip
5906 Иначе
5908   Возвращает LOCTEXT( "NoTooltip", "(None)" )
```

<a id="sym-1042365"></a>

## FBlueprintGraphActionDetails::OnTooltipTextCommitted

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5912 · function

```
void FBlueprintGraphActionDetails::OnTooltipTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit)
```

AST · строки 5912–5923

```
5914 Если (FKismetUserDeclaredFunctionMetadata* Metadata = GetMetadataBlock())
5916   Записывает в Metadata->ToolTip значение NewText
5917   Если (UFunction* Function = FindFunction())
5919     Вызывает Function->Modify()
5920     Вызывает Function->SetMetaData(FBlueprintMetadata::MD_Tooltip, *NewText.ToString())
```

<a id="sym-1042366"></a>

## FBlueprintGraphActionDetails::OnGetCategoryText

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5925 · function

```
FText FBlueprintGraphActionDetails::OnGetCategoryText() const
```

AST · строки 5925–5940

```
5927 Если (FKismetUserDeclaredFunctionMetadata* Metadata = GetMetadataBlock())
5929   Если ( Metadata->Category.IsEmpty() || Metadata->Category.EqualTo(UEdGraphSchema_K2::VR_DefaultCategory) )
5931     Возвращает LOCTEXT("DefaultCategory", "Default")
5934   Возвращает Metadata->Category
5936 Иначе
5938   Возвращает LOCTEXT( "NoFunctionCategory", "(None)" )
```

<a id="sym-1042367"></a>

## FBlueprintGraphActionDetails::OnCategoryTextCommitted

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5942 · function

```
void FBlueprintGraphActionDetails::OnCategoryTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit)
```

AST · строки 5942–5952

```
5944 Если (InTextCommit == ETextCommit::OnEnter || InTextCommit == ETextCommit::OnUserMovedFocus)
5947   Объявляет — FText CategoryName = FText::TrimPrecedingAndTrailing(NewText);
5949   Вызывает FBlueprintEditorUtils::SetBlueprintFunctionOrMacroCategory(GetGraph(), CategoryName)
5950   Вызывает MyBlueprint.Pin()->Refresh()
```

<a id="sym-1042368"></a>

## FBlueprintGraphActionDetails::OnCategorySelectionChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5954 · function

```
void FBlueprintGraphActionDetails::OnCategorySelectionChanged(TSharedPtr<FText> ProposedSelection,ESelectInfo::Type)
```

AST · строки 5954–5968

```
5956 Если (ProposedSelection.IsValid())
5958   Если (FKismetUserDeclaredFunctionMetadata* Metadata = GetMetadataBlock())
5960     Вызывает FBlueprintEditorUtils::SetBlueprintFunctionOrMacroCategory(GetGraph(), *ProposedSelection.Get())
5961     Вызывает MyBlueprint.Pin()->Refresh()
5963     Вызывает CategoryListView.Pin()->ClearSelection()
5964     Вызывает CategoryComboButton.Pin()->SetIsOpen(false)
5965     Вызывает MyBlueprint.Pin()->ExpandCategory(*ProposedSelection.Get())
```

<a id="sym-1042369"></a>

## FBlueprintGraphActionDetails::MakeCategoryViewWidget

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5970 · function

```
TSharedRef<ITableRow> FBlueprintGraphActionDetails::MakeCategoryViewWidget(TSharedPtr<FText> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 5970–5976

```
5972 Возвращает SNew(STableRow<TSharedPtr<FString>>, OwnerTable) [ SNew(STextBlock) .Text(*Item.Get()) ]
```

<a id="sym-1042370"></a>

## FBlueprintGraphActionDetails::OnGetKeywordsText

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5978 · function

```
FText FBlueprintGraphActionDetails::OnGetKeywordsText() const
```

AST · строки 5978–5986

```
5980 Объявляет — FText ResultKeywords;
5981 Если (FKismetUserDeclaredFunctionMetadata* Metadata = GetMetadataBlock())
5983   Записывает в ResultKeywords значение Metadata->Keywords
5985 Возвращает ResultKeywords
```

<a id="sym-1042371"></a>

## FBlueprintGraphActionDetails::OnKeywordsTextCommitted

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 5988 · function

```
void FBlueprintGraphActionDetails::OnKeywordsTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit)
```

AST · строки 5988–6011

```
5990 Если (InTextCommit == ETextCommit::OnEnter || InTextCommit == ETextCommit::OnUserMovedFocus)
5992   Если (FKismetUserDeclaredFunctionMetadata* Metadata = GetMetadataBlock())
5995     Объявляет — FText Keywords = FText::TrimPrecedingAndTrailing(NewText);
5997     Если (!Keywords.EqualTo(Metadata->Keywords))
5999       Записывает в Metadata->Keywords значение Keywords
6001       Если (UFunction* Function = FindFunction())
6003         Вызывает Function->Modify()
6004         Вызывает Function->SetMetaData(FBlueprintMetadata::MD_FunctionKeywords, *Keywords.ToString())
6006       Вызывает OnParamsChanged(GetFunctionEntryNode().Get(), true)
6007       Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(GetBlueprintObj())
```

<a id="sym-1042372"></a>

## FBlueprintGraphActionDetails::OnGetCompactNodeTitleText

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6013 · function

```
FText FBlueprintGraphActionDetails::OnGetCompactNodeTitleText() const
```

AST · строки 6013–6021

```
6015 Объявляет — FText ResultKeywords;
6016 Если (FKismetUserDeclaredFunctionMetadata* Metadata = GetMetadataBlock())
6018   Записывает в ResultKeywords значение Metadata->CompactNodeTitle
6020 Возвращает ResultKeywords
```

<a id="sym-1042373"></a>

## FBlueprintGraphActionDetails::OnCompactNodeTitleTextCommitted

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6023 · function

```
void FBlueprintGraphActionDetails::OnCompactNodeTitleTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit)
```

AST · строки 6023–6055

```
6025 Если (InTextCommit == ETextCommit::OnEnter || InTextCommit == ETextCommit::OnUserMovedFocus)
6027   Если (FKismetUserDeclaredFunctionMetadata* Metadata = GetMetadataBlock())
6030     Объявляет — FText CompactNodeTitle = FText::TrimPrecedingAndTrailing(NewText);
6032     Если (!CompactNodeTitle.EqualTo(Metadata->CompactNodeTitle))
6034       Записывает в Metadata->CompactNodeTitle значение CompactNodeTitle
6036       Если (UFunction* Function = FindFunction())
6038         Вызывает Function->Modify()
6040         Если (CompactNodeTitle.IsEmpty())
6043           Вызывает Function->RemoveMetaData(FBlueprintMetadata::MD_FunctionKeywords)
6045         Иначе
6047           Вызывает Function->SetMetaData(FBlueprintMetadata::MD_CompactNodeTitle, *CompactNodeTitle.ToString())
6050       Вызывает OnParamsChanged(GetFunctionEntryNode().Get(), true)
6051       Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(GetBlueprintObj())
```

<a id="sym-1042374"></a>

## FBlueprintGraphActionDetails::AccessSpecifierProperName

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6057 · function

```
FText FBlueprintGraphActionDetails::AccessSpecifierProperName(uint32 AccessSpecifierFlag) const
```

AST · строки 6057–6071

```
6059 Выбор ветви — switch(AccessSpecifierFlag)
6061   Ветка FUNC_Public
6062     Возвращает LOCTEXT( "Public", "Public" )
6063   Ветка FUNC_Private
6064     Возвращает LOCTEXT( "Private", "Private" )
6065   Ветка FUNC_Protected
6066     Возвращает LOCTEXT( "Protected", "Protected" )
6067   Ветка 0
6068     Возвращает LOCTEXT( "Unknown", "Unknown" )
6070 Возвращает LOCTEXT( "Error", "Error" )
```

<a id="sym-1042375"></a>

## FBlueprintGraphActionDetails::ReplicationSpecifierProperName

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6073 · function

```
FText FBlueprintGraphActionDetails::ReplicationSpecifierProperName(uint32 ReplicationSpecifierFlag) const
```

AST · строки 6073–6087

```
6075 Выбор ветви — switch(ReplicationSpecifierFlag)
6077   Ветка FUNC_NetMulticast
6078     Возвращает LOCTEXT( "MulticastDropDown", "Multicast" )
6079   Ветка FUNC_NetServer
6080     Возвращает LOCTEXT( "ServerDropDown", "Run on Server" )
6081   Ветка FUNC_NetClient
6082     Возвращает LOCTEXT( "ClientDropDown", "Run on owning Client" )
6083   Ветка 0
6084     Возвращает LOCTEXT( "NotReplicatedDropDown", "Not Replicated" )
6086 Возвращает LOCTEXT( "Error", "Error" )
```

<a id="sym-1042376"></a>

## FBlueprintGraphActionDetails::HandleGenerateRowAccessSpecifier

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6089 · function

```
TSharedRef<ITableRow> FBlueprintGraphActionDetails::HandleGenerateRowAccessSpecifier(TSharedPtr<FAccessSpecifierLabel> SpecifierName,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 6089–6097

```
6091 Возвращает SNew(STableRow< TSharedPtr<FAccessSpecifierLabel> >, OwnerTable) .Content() [ SNew( STextBlock ) .Text( SpecifierName.IsValid() ? SpecifierName->LocalizedName : FText::GetEmpty() ) ]
```

<a id="sym-1042377"></a>

## FBlueprintGraphActionDetails::GetCurrentAccessSpecifierName

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6099 · function

```
FText FBlueprintGraphActionDetails::GetCurrentAccessSpecifierName() const
```

AST · строки 6099–6112

```
6101 Объявляет — uint32 AccessSpecifierFlag = 0;
6102 Объявляет — UK2Node_EditablePinBase* FunctionEntryNode = FunctionEntryNodePtr.Get();
6103 Если (UK2Node_FunctionEntry* EntryNode = Cast<UK2Node_FunctionEntry>(FunctionEntryNode))
6105   Записывает в AccessSpecifierFlag значение FUNC_AccessSpecifiers & EntryNode->GetFunctionFlags()
6107 Иначе
6107   Если (UK2Node_CustomEvent* CustomEventNode = Cast<UK2Node_CustomEvent>(FunctionEntryNode))
6109     Записывает в AccessSpecifierFlag значение FUNC_AccessSpecifiers & CustomEventNode->FunctionFlags
6111 Возвращает AccessSpecifierProperName( AccessSpecifierFlag )
```

<a id="sym-1042378"></a>

## FBlueprintGraphActionDetails::IsAccessSpecifierVisible

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6114 · function

```
bool FBlueprintGraphActionDetails::IsAccessSpecifierVisible() const
```

AST · строки 6114–6128

```
6116 Объявляет — bool bSupportedType = false;
6117 Объявляет — bool bIsEditable = false;
6118 Объявляет — UK2Node_EditablePinBase* FunctionEntryNode = FunctionEntryNodePtr.Get();
6119 Если (FunctionEntryNode)
6121   Объявляет — UBlueprint* Blueprint = FunctionEntryNode->GetBlueprint();
6122   Объявляет — const bool bIsInterface = FBlueprintEditorUtils::IsInterfaceBlueprint(Blueprint);
6124   Записывает в bSupportedType значение !bIsInterface && (FunctionEntryNode->IsA<UK2Node_FunctionEntry>() || FunctionEntryNode->IsA<UK2Node_Event>())
6125   Записывает в bIsEditable значение FunctionEntryNode->IsEditable()
6127 Возвращает bSupportedType && bIsEditable
```

<a id="sym-1042379"></a>

## FBlueprintGraphActionDetails::OnAccessSpecifierSelected

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6130 · function

```
void FBlueprintGraphActionDetails::OnAccessSpecifierSelected(TSharedPtr<FAccessSpecifierLabel> SpecifierName,ESelectInfo::Type SelectInfo)
```

AST · строки 6130–6170

```
6132 Если (AccessSpecifierComboButton.IsValid())
6134   Вызывает AccessSpecifierComboButton->SetIsOpen(false)
6137 Объявляет — UK2Node_EditablePinBase* FunctionEntryNode = FunctionEntryNodePtr.Get();
6138 Если (FunctionEntryNode && SpecifierName.IsValid())
6140   Объявляет — const FScopedTransaction Transaction( LOCTEXT( "ChangeAccessSpecifier", "Change Access Specifier" ) );
6142   Вызывает FunctionEntryNode->Modify()
6143   Объявляет — UFunction* Function = FindFunction();
6144   Если (Function)
6146     Вызывает Function->Modify()
6149   Объявляет — const EFunctionFlags ClearAccessSpecifierMask = ~FUNC_AccessSpecifiers;
6150   Если (UK2Node_FunctionEntry* EntryNode = Cast<UK2Node_FunctionEntry>(FunctionEntryNode))
6152     Объявляет — int32 ExtraFlags = EntryNode->GetExtraFlags();
6153     Обновляет ExtraFlags операцией &= с ClearAccessSpecifierMask
6154     Обновляет ExtraFlags операцией |= с SpecifierName->SpecifierFlag
6155     Вызывает EntryNode->SetExtraFlags(ExtraFlags)
6157   Иначе
6157     Если (UK2Node_Event* EventNode = Cast<UK2Node_Event>(FunctionEntryNode))
6159       Обновляет EventNode->FunctionFlags операцией &= с ClearAccessSpecifierMask
6160       Обновляет EventNode->FunctionFlags операцией |= с SpecifierName->SpecifierFlag
6162   Если (Function)
6164     Обновляет Function->FunctionFlags операцией &= с ClearAccessSpecifierMask
6165     Обновляет Function->FunctionFlags операцией |= с SpecifierName->SpecifierFlag
6168   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprintObj())
```

<a id="sym-1042380"></a>

## FBlueprintGraphActionDetails::GetInstanceColorVisibility

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6172 · function

```
bool FBlueprintGraphActionDetails::GetInstanceColorVisibility() const
```

AST · строки 6172–6191

```
6176 Объявляет — UEdGraph* Graph = GetGraph();
6177 Если (Graph)
6179   Объявляет — const UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraph(Graph);
6180   Если (Blueprint)
6182     Объявляет — const bool bIsTopLevelFunctionGraph = Blueprint->FunctionGraphs.Contains(Graph);
6183     Объявляет — const bool bIsTopLevelMacroGraph = Blueprint->MacroGraphs.Contains(Graph);
6184     Объявляет — const bool bIsMacroGraph = Blueprint->BlueprintType == BPTYPE_MacroLibrary;
6185     Возвращает ((bIsMacroGraph || bIsTopLevelMacroGraph) || !bIsTopLevelFunctionGraph)
6190 Возвращает false
```

<a id="sym-1042381"></a>

## FBlueprintGraphActionDetails::GetNodeTitleColor

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6193 · function

```
FLinearColor FBlueprintGraphActionDetails::GetNodeTitleColor() const
```

AST · строки 6193–6203

```
6195 Если (FKismetUserDeclaredFunctionMetadata* Metadata = GetMetadataBlock())
6197   Возвращает Metadata->InstanceTitleColor
6199 Иначе
6201   Возвращает FLinearColor::White
```

<a id="sym-1042382"></a>

## FBlueprintGraphActionDetails::ColorBlock_OnMouseButtonDown

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6205 · function

```
FReply FBlueprintGraphActionDetails::ColorBlock_OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 6205–6238

```
6207 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
6209   Если (FKismetUserDeclaredFunctionMetadata* Metadata = GetMetadataBlock())
6211     Объявляет — TWeakPtr<FBlueprintGraphActionDetails> WeakSelf = SharedThis(this);
6213     Объявляет — FColorPickerArgs PickerArgs;
6214     Записывает в PickerArgs.bIsModal значение true
6215     Записывает в PickerArgs.ParentWidget значение ColorBlock
6216     Записывает в PickerArgs.DisplayGamma значение TAttribute<float>::Create( TAttribute<float>::FGetter::CreateUObject(GEngine, &UEngine::GetDisplayGamma) )
6217     Записывает в PickerArgs.InitialColor значение Metadata->InstanceTitleColor
6218     Записывает в PickerArgs.OnColorCommitted значение FOnLinearColorValueChanged::CreateLambda([WeakSelf](FLinearColor NewValue) { if (TSharedPtr<FBlueprintGraphActionDetails> Self = WeakSelf.Pin()) { if (FKismetUserDeclaredFunctionMetadata* Metadata = Self->GetMetadataBlock()) { Metadata->InstanceTitleColor = NewValue; } } })
6229     Вызывает OpenColorPicker(PickerArgs)
6232   Возвращает FReply::Handled()
6234 Иначе
6236   Возвращает FReply::Unhandled()
```

<a id="sym-1042383"></a>

## FBlueprintGraphActionDetails::ColorBlock_OnMouseButtonDown::__anon967bf1260b02

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6219 · function

```
FBlueprintGraphActionDetails::ColorBlock_OnMouseButtonDown::__anon967bf1260b02(FLinearColor NewValue)
```

Лямбда AST · строки 6219–6227

```
6218 Захват лямбды — [WeakSelf]
6220 Если (TSharedPtr<FBlueprintGraphActionDetails> Self = WeakSelf.Pin())
6222   Если (FKismetUserDeclaredFunctionMetadata* Metadata = Self->GetMetadataBlock())
6224     Записывает в Metadata->InstanceTitleColor значение NewValue
```

<a id="sym-1042384"></a>

## FBlueprintGraphActionDetails::IsCustomEvent

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6240 · function

```
bool FBlueprintGraphActionDetails::IsCustomEvent() const
```

AST · строки 6240–6243

```
6242 Возвращает (NULL != Cast<UK2Node_CustomEvent>(FunctionEntryNodePtr.Get()))
```

<a id="sym-1042385"></a>

## FBlueprintGraphActionDetails::OnIsReliableReplicationFunctionModified

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6245 · function

```
void FBlueprintGraphActionDetails::OnIsReliableReplicationFunctionModified(const ECheckBoxState NewCheckedState)
```

AST · строки 6245–6276

```
6247 Объявляет — UK2Node_EditablePinBase* FunctionEntryNode = FunctionEntryNodePtr.Get();
6248 Объявляет — UK2Node_CustomEvent* CustomEvent = Cast<UK2Node_CustomEvent>(FunctionEntryNode);
6249 Если ( CustomEvent )
6251   Если (NewCheckedState == ECheckBoxState::Checked)
6253     Если (UK2Node_FunctionEntry* TypedEntryNode = Cast<UK2Node_FunctionEntry>(FunctionEntryNode))
6255       Вызывает TypedEntryNode->AddExtraFlags(FUNC_NetReliable)
6257     Если (UK2Node_CustomEvent* CustomEventNode = Cast<UK2Node_CustomEvent>(FunctionEntryNode))
6259       Обновляет CustomEventNode->FunctionFlags операцией |= с FUNC_NetReliable
6262   Иначе
6264     Если (UK2Node_FunctionEntry* TypedEntryNode = Cast<UK2Node_FunctionEntry>(FunctionEntryNode))
6266       Вызывает TypedEntryNode->ClearExtraFlags(FUNC_NetReliable)
6268     Если (UK2Node_CustomEvent* CustomEventNode = Cast<UK2Node_CustomEvent>(FunctionEntryNode))
6270       Обновляет CustomEventNode->FunctionFlags операцией &= с ~FUNC_NetReliable
6274   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprintObj())
```

<a id="sym-1042386"></a>

## FBlueprintGraphActionDetails::GetIsReliableReplicatedFunction

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6278 · function

```
ECheckBoxState FBlueprintGraphActionDetails::GetIsReliableReplicatedFunction() const
```

AST · строки 6278–6294

```
6280 Объявляет — const UK2Node_EditablePinBase* FunctionEntryNode = FunctionEntryNodePtr.Get();
6281 Объявляет — const UK2Node_CustomEvent* CustomEvent = Cast<const UK2Node_CustomEvent>(FunctionEntryNode);
6282 Если (!CustomEvent)
6284   Возвращает ECheckBoxState::Undetermined
6287 Объявляет — uint32 const NetReliableMask = (FUNC_Net | FUNC_NetReliable);
6288 Если ((CustomEvent->GetNetFlags() & NetReliableMask) == NetReliableMask)
6290   Возвращает ECheckBoxState::Checked
6293 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1042387"></a>

## FBlueprintGraphActionDetails::IsPureFunctionVisible

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6296 · function

```
bool FBlueprintGraphActionDetails::IsPureFunctionVisible() const
```

AST · строки 6296–6310

```
6298 Объявляет — bool bSupportedType = false;
6299 Объявляет — bool bIsEditable = false;
6300 Объявляет — UK2Node_EditablePinBase* FunctionEntryNode = FunctionEntryNodePtr.Get();
6301 Если (FunctionEntryNode)
6303   Объявляет — UBlueprint* Blueprint = FunctionEntryNode->GetBlueprint();
6304   Объявляет — const bool bIsInterface = FBlueprintEditorUtils::IsInterfaceBlueprint(Blueprint);
6306   Записывает в bSupportedType значение !bIsInterface && FunctionEntryNode->IsA<UK2Node_FunctionEntry>()
6307   Записывает в bIsEditable значение FunctionEntryNode->IsEditable()
6309 Возвращает bSupportedType && bIsEditable
```

<a id="sym-1042388"></a>

## FBlueprintGraphActionDetails::OnIsPureFunctionModified

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6312 · function

```
void FBlueprintGraphActionDetails::OnIsPureFunctionModified(const ECheckBoxState NewCheckedState)
```

AST · строки 6312–6328

```
6314 Объявляет — UK2Node_EditablePinBase* FunctionEntryNode = FunctionEntryNodePtr.Get();
6315 Объявляет — UFunction* Function = FindFunction();
6316 Объявляет — UK2Node_FunctionEntry* EntryNode = Cast<UK2Node_FunctionEntry>(FunctionEntryNode);
6317 Если (EntryNode && Function)
6319   Объявляет — const FScopedTransaction Transaction( LOCTEXT( "ChangePure", "Change Pure" ) );
6320   Вызывает EntryNode->Modify()
6321   Вызывает Function->Modify()
6324   Обновляет Function->FunctionFlags операцией ^= с FUNC_BlueprintPure
6325   Вызывает EntryNode->SetExtraFlags(EntryNode->GetExtraFlags() ^ FUNC_BlueprintPure)
6326   Вызывает OnParamsChanged(FunctionEntryNode)
```

<a id="sym-1042389"></a>

## FBlueprintGraphActionDetails::GetIsPureFunction

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6330 · function

```
ECheckBoxState FBlueprintGraphActionDetails::GetIsPureFunction() const
```

AST · строки 6330–6339

```
6332 Объявляет — UK2Node_EditablePinBase* FunctionEntryNode = FunctionEntryNodePtr.Get();
6333 Объявляет — UK2Node_FunctionEntry* EntryNode = Cast<UK2Node_FunctionEntry>(FunctionEntryNode);
6334 Если (!EntryNode)
6336   Возвращает ECheckBoxState::Undetermined
6338 Возвращает (EntryNode->GetFunctionFlags() & FUNC_BlueprintPure) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1042390"></a>

## FBlueprintGraphActionDetails::IsConstFunctionVisible

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6341 · function

```
bool FBlueprintGraphActionDetails::IsConstFunctionVisible() const
```

AST · строки 6341–6353

```
6343 Объявляет — bool bVisible = false;
6344 Объявляет — UFunction* Function = FindFunction();
6345 Объявляет — UK2Node_FunctionEntry* EntryNode = Cast<UK2Node_FunctionEntry>(FunctionEntryNodePtr.Get());
6346 Если (Function && EntryNode)
6348   Объявляет — const bool bIsStatic = EntryNode->GetFunctionFlags() & FUNC_Static;
6349   Объявляет — const bool bIsEditable = EntryNode->IsEditable();
6350   Записывает в bVisible значение bIsEditable && !bIsStatic
6352 Возвращает bVisible
```

<a id="sym-1042391"></a>

## FBlueprintGraphActionDetails::OnIsConstFunctionModified

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6355 · function

```
void FBlueprintGraphActionDetails::OnIsConstFunctionModified(const ECheckBoxState NewCheckedState)
```

AST · строки 6355–6371

```
6357 Объявляет — UK2Node_EditablePinBase* FunctionEntryNode = FunctionEntryNodePtr.Get();
6358 Объявляет — UFunction* Function = FindFunction();
6359 Объявляет — UK2Node_FunctionEntry* EntryNode = Cast<UK2Node_FunctionEntry>(FunctionEntryNode);
6360 Если (EntryNode && Function)
6362   Объявляет — const FScopedTransaction Transaction( LOCTEXT( "ChangeConst", "Change Const" ) );
6363   Вызывает EntryNode->Modify()
6364   Вызывает Function->Modify()
6367   Обновляет Function->FunctionFlags операцией ^= с FUNC_Const
6368   Вызывает EntryNode->SetExtraFlags(EntryNode->GetExtraFlags() ^ FUNC_Const)
6369   Вызывает OnParamsChanged(FunctionEntryNode)
```

<a id="sym-1042392"></a>

## FBlueprintGraphActionDetails::GetIsConstFunction

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6373 · function

```
ECheckBoxState FBlueprintGraphActionDetails::GetIsConstFunction() const
```

AST · строки 6373–6382

```
6375 Объявляет — UK2Node_EditablePinBase* FunctionEntryNode = FunctionEntryNodePtr.Get();
6376 Объявляет — UK2Node_FunctionEntry* EntryNode = Cast<UK2Node_FunctionEntry>(FunctionEntryNode);
6377 Если (!EntryNode)
6379   Возвращает ECheckBoxState::Undetermined
6381 Возвращает (EntryNode->GetFunctionFlags() & FUNC_Const) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1042393"></a>

## FBlueprintGraphActionDetails::IsExecFunctionVisible

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6384 · function

```
bool FBlueprintGraphActionDetails::IsExecFunctionVisible() const
```

AST · строки 6384–6395

```
6386 Объявляет — bool bSupportedType = false;
6387 Объявляет — bool bIsEditable = false;
6388 Объявляет — UK2Node_EditablePinBase* FunctionEntryNode = FunctionEntryNodePtr.Get();
6389 Если (FunctionEntryNode)
6391   Записывает в bSupportedType значение FunctionEntryNode->IsA<UK2Node_FunctionEntry>()
6392   Записывает в bIsEditable значение FunctionEntryNode->IsEditable()
6394 Возвращает bSupportedType && bIsEditable
```

<a id="sym-1042394"></a>

## FBlueprintGraphActionDetails::OnIsExecFunctionModified

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6397 · function

```
void FBlueprintGraphActionDetails::OnIsExecFunctionModified(const ECheckBoxState NewCheckedState)
```

AST · строки 6397–6413

```
6399 Объявляет — UK2Node_EditablePinBase* FunctionEntryNode = FunctionEntryNodePtr.Get();
6400 Объявляет — UFunction* Function = FindFunction();
6401 Объявляет — UK2Node_FunctionEntry* EntryNode = Cast<UK2Node_FunctionEntry>(FunctionEntryNode);
6402 Если (EntryNode && Function)
6404   Объявляет — const FScopedTransaction Transaction(LOCTEXT("ChangeExec", "Change Exec"));
6405   Вызывает EntryNode->Modify()
6406   Вызывает Function->Modify()
6409   Обновляет Function->FunctionFlags операцией ^= с FUNC_Exec
6410   Вызывает EntryNode->SetExtraFlags(EntryNode->GetExtraFlags() ^ FUNC_Exec)
6411   Вызывает OnParamsChanged(FunctionEntryNode)
```

<a id="sym-1042395"></a>

## FBlueprintGraphActionDetails::GetIsExecFunction

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6415 · function

```
ECheckBoxState FBlueprintGraphActionDetails::GetIsExecFunction() const
```

AST · строки 6415–6424

```
6417 Объявляет — UK2Node_EditablePinBase* FunctionEntryNode = FunctionEntryNodePtr.Get();
6418 Объявляет — UK2Node_FunctionEntry* EntryNode = Cast<UK2Node_FunctionEntry>(FunctionEntryNode);
6419 Если (!EntryNode)
6421   Возвращает ECheckBoxState::Undetermined
6423 Возвращает (EntryNode->GetFunctionFlags() & FUNC_Exec) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1042396"></a>

## FBlueprintGraphActionDetails::IsThreadSafeFunctionVisible

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6426 · function

```
bool FBlueprintGraphActionDetails::IsThreadSafeFunctionVisible() const
```

AST · строки 6426–6439

```
6428 Объявляет — bool bSupportedType = false;
6429 Объявляет — bool bIsEditable = false;
6431 Объявляет — UK2Node_EditablePinBase* FunctionEntryNode = FunctionEntryNodePtr.Get();
6432 Если (FunctionEntryNode)
6434   Записывает в bSupportedType значение FunctionEntryNode->IsA<UK2Node_FunctionEntry>()
6435   Записывает в bIsEditable значение FunctionEntryNode->IsEditable()
6438 Возвращает bIsEditable && bSupportedType
```

<a id="sym-1042397"></a>

## FBlueprintGraphActionDetails::OnIsThreadSafeFunctionModified

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6441 · function

```
void FBlueprintGraphActionDetails::OnIsThreadSafeFunctionModified(const ECheckBoxState NewCheckedState)
```

AST · строки 6441–6456

```
6443 Если ( FunctionEntryNodePtr.IsValid() )
6445   Объявляет — const bool bThreadSafe = NewCheckedState == ECheckBoxState::Checked;
6446   Объявляет — const FText TransactionType = bThreadSafe ? LOCTEXT( "DisableThreadSafe", "Disable Thread Safe" ) : LOCTEXT( "EnableThreadSafe", "Enable Thread Safe" );
6448   Если ( UK2Node_FunctionEntry* EntryPoint = Cast<UK2Node_FunctionEntry>(FunctionEntryNodePtr.Get()) )
6450     Объявляет — const FScopedTransaction Transaction( TransactionType );
6451     Вызывает EntryPoint->Modify()
6452     Записывает в EntryPoint->MetaData.bThreadSafe значение bThreadSafe
6453     Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified( EntryPoint->GetBlueprint() )
```

<a id="sym-1042398"></a>

## FBlueprintGraphActionDetails::GetIsThreadSafeFunction

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6458 · function

```
ECheckBoxState FBlueprintGraphActionDetails::GetIsThreadSafeFunction() const
```

AST · строки 6458–6467

```
6460 Объявляет — UK2Node_EditablePinBase* FunctionEntryNode = FunctionEntryNodePtr.Get();
6461 Объявляет — UK2Node_FunctionEntry* EntryNode = Cast<UK2Node_FunctionEntry>(FunctionEntryNode);
6462 Если (!EntryNode)
6464   Возвращает ECheckBoxState::Undetermined
6466 Возвращает EntryNode->MetaData.bThreadSafe ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1042399"></a>

## FBlueprintGraphActionDetails::IsUnsafeDuringActorConstructionVisible

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6469 · function

```
bool FBlueprintGraphActionDetails::IsUnsafeDuringActorConstructionVisible() const
```

AST · строки 6469–6482

```
6471 Объявляет — bool bSupportedType = false;
6472 Объявляет — bool bIsEditable = false;
6474 Объявляет — UK2Node_EditablePinBase* FunctionEntryNode = FunctionEntryNodePtr.Get();
6475 Если (FunctionEntryNode)
6477   Записывает в bSupportedType значение FunctionEntryNode->IsA<UK2Node_FunctionEntry>()
6478   Записывает в bIsEditable значение FunctionEntryNode->IsEditable()
6481 Возвращает bIsEditable && bSupportedType
```

<a id="sym-1042400"></a>

## FBlueprintGraphActionDetails::OnIsUnsafeDuringActorConstructionModified

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6484 · function

```
void FBlueprintGraphActionDetails::OnIsUnsafeDuringActorConstructionModified(const ECheckBoxState NewCheckedState)
```

AST · строки 6484–6501

```
6486 Если (FunctionEntryNodePtr.IsValid())
6488   Объявляет — const bool bIsUnsafeDuringActorConstruction = NewCheckedState == ECheckBoxState::Checked;
6489   Объявляет — const FText TransactionType = bIsUnsafeDuringActorConstruction ? LOCTEXT("DisableIsUnsafeDuringActorConstruction", "Disable Unsafe During Actor Construction") : LOCTEXT("EnableIsUnsafeDuringActorConstruction", "Enable Unsafe During Actor Construction");
6493   Если (UK2Node_FunctionEntry* EntryPoint = Cast<UK2Node_FunctionEntry>(FunctionEntryNodePtr.Get()))
6495     Объявляет — const FScopedTransaction Transaction(TransactionType);
6496     Вызывает EntryPoint->Modify()
6497     Записывает в EntryPoint->MetaData.bIsUnsafeDuringActorConstruction значение bIsUnsafeDuringActorConstruction
6498     Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(EntryPoint->GetBlueprint())
```

<a id="sym-1042401"></a>

## FBlueprintGraphActionDetails::GetIsUnsafeDuringActorConstruction

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6503 · function

```
ECheckBoxState FBlueprintGraphActionDetails::GetIsUnsafeDuringActorConstruction() const
```

AST · строки 6503–6512

```
6505 Объявляет — UK2Node_EditablePinBase* FunctionEntryNode = FunctionEntryNodePtr.Get();
6506 Объявляет — UK2Node_FunctionEntry* EntryNode = Cast<UK2Node_FunctionEntry>(FunctionEntryNode);
6507 Если (!EntryNode)
6509   Возвращает ECheckBoxState::Undetermined
6511 Возвращает EntryNode->MetaData.bIsUnsafeDuringActorConstruction ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1042402"></a>

## FBaseBlueprintGraphActionDetails::OnAddNewInputClicked

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6514 · function

```
FReply FBaseBlueprintGraphActionDetails::OnAddNewInputClicked()
```

AST · строки 6514–6543

```
6516 Объявляет — UK2Node_EditablePinBase* FunctionEntryNode = FunctionEntryNodePtr.Get();
6518 Если ( FunctionEntryNode )
6520   Объявляет — FScopedTransaction Transaction( LOCTEXT( "AddInParam", "Add In Parameter" ) );
6521   Вызывает FunctionEntryNode->Modify()
6523   Объявляет — FEdGraphPinType PinType = MyBlueprint.Pin()->GetLastFunctionPinTypeUsed();
6526   Если ((PinType.PinCategory == UEdGraphSchema_K2::PC_Exec) && (!FunctionEntryNode->CanModifyExecutionWires()))
6528     Вызывает MyBlueprint.Pin()->ResetLastPinType()
6529     Записывает в PinType значение MyBlueprint.Pin()->GetLastFunctionPinTypeUsed()
6531   Объявляет — const FName NewPinName = TEXT("NewParam");
6532   Если (FunctionEntryNode->CreateUserDefinedPin(NewPinName, PinType, EGPD_Output))
6534     Вызывает OnParamsChanged(FunctionEntryNode, true)
6536   Иначе
6538     Вызывает Transaction.Cancel()
6542 Возвращает FReply::Handled()
```

<a id="sym-1042403"></a>

## FBlueprintGraphActionDetails::GetAddNewInputOutputVisibility

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6545 · function

```
EVisibility FBlueprintGraphActionDetails::GetAddNewInputOutputVisibility() const
```

AST · строки 6545–6560

```
6547 Объявляет — UK2Node_EditablePinBase* FunctionEntryNode = FunctionEntryNodePtr.Get();
6548 Если (FunctionEntryNodePtr.IsValid())
6550   Если (UEdGraph* Graph = FunctionEntryNode->GetGraph())
6553     Если (Cast<UK2Node_MathExpression>(Graph->GetOuter()))
6555       Возвращает EVisibility::Collapsed
6559 Возвращает EVisibility::Visible
```

<a id="sym-1042404"></a>

## FBlueprintGraphActionDetails::IsAddNewInputOutputEnabled

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6562 · function

```
bool FBlueprintGraphActionDetails::IsAddNewInputOutputEnabled() const
```

AST · строки 6562–6573

```
6564 Если (DetailsLayoutPtr)
6566   Если (TSharedPtr<const IDetailsView> DetailsView = DetailsLayoutPtr->GetDetailsViewSharedPtr())
6568     Возвращает DetailsView->IsPropertyEditingEnabled()
6572 Возвращает false
```

<a id="sym-1042405"></a>

## FBlueprintGraphActionDetails::OnGetSectionTextVisibility

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6575 · function

```
EVisibility FBlueprintGraphActionDetails::OnGetSectionTextVisibility(TWeakPtr<SWidget> RowWidget) const
```

AST · строки 6575–6588

```
6577 Объявляет — bool ShowText = RowWidget.Pin()->IsHovered();
6580 Если (ShowText)
6582   Возвращает EVisibility::SelfHitTestInvisible
6584 Иначе
6586   Возвращает EVisibility::Collapsed
```

<a id="sym-1042406"></a>

## FBlueprintGraphActionDetails::OnAddNewOutputClicked

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6590 · function

```
FReply FBlueprintGraphActionDetails::OnAddNewOutputClicked()
```

AST · строки 6590–6653

```
6592 Объявляет — FScopedTransaction Transaction( LOCTEXT( "AddOutParam", "Add Out Parameter" ) );
6594 Вызывает GetBlueprintObj()->Modify()
6595 Вызывает GetGraph()->Modify()
6596 Объявляет — UK2Node_EditablePinBase* EntryPin = FunctionEntryNodePtr.Get();
6597 Вызывает EntryPin->Modify()
6598 Цикл — for (int32 iPin = 0; iPin < EntryPin->Pins.Num() ; iPin++)
6600   Вызывает EntryPin->Pins[iPin]->Modify()
6603 Объявляет — UK2Node_EditablePinBase* PreviousResultNode = FunctionResultNodePtr.Get();
6605 Вызывает AttemptToCreateResultNode()
6607 Объявляет — UK2Node_EditablePinBase* FunctionResultNode = FunctionResultNodePtr.Get();
6608 Если ( FunctionResultNode )
6610   Объявляет — FEdGraphPinType PinType = MyBlueprint.Pin()->GetLastFunctionPinTypeUsed();
6611   Записывает в PinType.bIsReference значение false
6613   Если ((PinType.PinCategory == UEdGraphSchema_K2::PC_Exec) && (!FunctionResultNode->CanModifyExecutionWires()))
6615     Вызывает MyBlueprint.Pin()->ResetLastPinType()
6616     Записывает в PinType значение MyBlueprint.Pin()->GetLastFunctionPinTypeUsed()
6619   Объявляет — const FName NewPinName = FunctionResultNode->CreateUniquePinName(TEXT("NewParam"));
6620   Объявляет — TArray<UK2Node_EditablePinBase*> TargetNodes = GatherAllResultNodes(FunctionResultNode);
6621   Объявляет — bool bAllChanged = TargetNodes.Num() > 0;
6622   Перебор — for (UK2Node_EditablePinBase* Node : TargetNodes)
6624     Вызывает Node->Modify()
6625     Объявляет — UEdGraphPin* NewPin = Node->CreateUserDefinedPin(NewPinName, PinType, EGPD_Input, false);
6626     Обновляет bAllChanged операцией &= с (nullptr != NewPin)
6628     Если (bAllChanged)
6630       Вызывает OnParamsChanged(Node, true)
6632     Иначе
6634       Выходит из ближайшего цикла или switch — break;
6637   Если (!bAllChanged)
6639     Вызывает Transaction.Cancel()
6642   Если (!PreviousResultNode)
6644     Вызывает DetailsLayoutPtr->ForceRefreshDetails()
6647 Иначе
6649   Вызывает Transaction.Cancel()
6652 Возвращает FReply::Handled()
```

<a id="sym-1042407"></a>

## FBlueprintGlobalOptionsManagedListDetails::FBlueprintGlobalOptionsManagedListDetails

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6656 · function

```
FBlueprintGlobalOptionsManagedListDetails::FBlueprintGlobalOptionsManagedListDetails(TWeakPtr<class FBlueprintGlobalOptionsDetails> InGlobalOptionsDetailsPtr)
```

AST · строки 6656–6659

```
6657 Инициализирует — : GlobalOptionsDetailsPtr(InGlobalOptionsDetailsPtr)
6658 Пустое тело функции.
```

<a id="sym-1042408"></a>

## FBlueprintGlobalOptionsManagedListDetails::GetBlueprintObjectChecked

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6661 · function

```
UBlueprint * FBlueprintGlobalOptionsManagedListDetails::GetBlueprintObjectChecked() const
```

AST · строки 6661–6673

```
6663 Объявляет — UBlueprint* BlueprintObject = nullptr;
6665 Объявляет — TSharedPtr<FBlueprintGlobalOptionsDetails> PinnedGlobalOptionsDetailsPtr = GlobalOptionsDetailsPtr.Pin();
6666 Если (PinnedGlobalOptionsDetailsPtr.IsValid())
6668   Записывает в BlueprintObject значение PinnedGlobalOptionsDetailsPtr->GetBlueprintObj()
6671 Вызывает check(BlueprintObject)
6672 Возвращает BlueprintObject
```

<a id="sym-1042409"></a>

## FBlueprintGlobalOptionsManagedListDetails::GetPinnedBlueprintEditorPtr

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6675 · function

```
TSharedPtr<FBlueprintEditor> FBlueprintGlobalOptionsManagedListDetails::GetPinnedBlueprintEditorPtr() const
```

AST · строки 6675–6684

```
6677 Объявляет — TSharedPtr<FBlueprintGlobalOptionsDetails> PinnedGlobalOptionsDetailsPtr = GlobalOptionsDetailsPtr.Pin();
6678 Если (PinnedGlobalOptionsDetailsPtr.IsValid())
6680   Возвращает PinnedGlobalOptionsDetailsPtr->GetBlueprintEditorPtr().Pin()
6683 Возвращает TSharedPtr<FBlueprintEditor>()
```

<a id="sym-1042410"></a>

## FBlueprintGlobalOptionsManagedListDetails::OnRefreshInDetailsView

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6686 · function

```
void FBlueprintGlobalOptionsManagedListDetails::OnRefreshInDetailsView()
```

AST · строки 6686–6698

```
6688 Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditorPtr = GetPinnedBlueprintEditorPtr();
6689 Если (BlueprintEditorPtr.IsValid())
6691   Объявляет — TSharedPtr<SKismetInspector> Inspector = BlueprintEditorPtr->GetInspector();
6692   Если (Inspector.IsValid())
6695     Вызывает Inspector->ShowDetailsForSingleObject(GetBlueprintObjectChecked())
```

<a id="sym-1042411"></a>

## FBlueprintImportsLayout::FBlueprintImportsLayout

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6701 · function

```
FBlueprintImportsLayout::FBlueprintImportsLayout(TWeakPtr<class FBlueprintGlobalOptionsDetails> InGlobalOptionsDetails,bool bInShowDefaultImports)
```

AST · строки 6701–6709

```
6702 Инициализирует — : FBlueprintGlobalOptionsManagedListDetails(InGlobalOptionsDetails) , bShouldShowDefaultImports(bInShowDefaultImports)
6705 Записывает в DisplayOptions.TitleText значение bShouldShowDefaultImports ? LOCTEXT("BlueprintDefaultNamespaceTitle", "Default Namespaces") : LOCTEXT("BlueprintImportedNamespaceTitle", "Imported Namespaces")
6708 Записывает в DisplayOptions.NoItemsLabelText значение LOCTEXT("NoBlueprintImports", "No Imports")
```

<a id="sym-1042412"></a>

## FBlueprintImportsLayout::MakeAddItemWidget

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6711 · function

```
TSharedPtr<SWidget> FBlueprintImportsLayout::MakeAddItemWidget()
```

AST · строки 6711–6728

```
6713 Если (bShouldShowDefaultImports)
6715   Возвращает nullptr
6718 Возвращает SNew(SBlueprintNamespaceEntry) .AllowTextEntry(false) .OnNamespaceSelected(this, &FBlueprintImportsLayout::OnNamespaceSelected) .OnGetNamespacesToExclude(this, &FBlueprintImportsLayout::OnGetNamespacesToExclude) .ExcludedNamespaceTooltipText(LOCTEXT("CannotSelectNamespaceForImport", "This namespace is already imported.")) .ButtonContent() [ SNew(STextBlock) .Text(LOCTEXT("BlueprintAddImportButton", "Add")) ]
```

<a id="sym-1042413"></a>

## FBlueprintImportsLayout::GetManagedListItems

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6730 · function

```
void FBlueprintImportsLayout::GetManagedListItems(TArray<FManagedListItem> & OutListItems) const
```

AST · строки 6730–6759

```
6732 Объявляет — auto AddNamespaceItemsToOutputList = [&OutListItems](const TSet<FString>& NamespaceItems, bool bIsRemovable) { for (const FString& NamespaceItem : NamespaceItems) { FManagedListItem ItemDesc; ItemDesc.ItemName = NamespaceItem; ItemDesc.DisplayName = FText::FromString(NamespaceItem); ItemDesc.bIsRemovable = bIsRemovable; OutListItems.Add(MoveTemp(ItemDesc)); } };
6745 Объявляет — TSet<FString> NamespaceItems;
6746 Объявляет — const UBlueprint* Blueprint = GetBlueprintObjectChecked();
6749 Вызывает FBlueprintNamespaceUtilities::GetSharedGlobalImports(NamespaceItems)
6750 Вызывает FBlueprintNamespaceUtilities::GetDefaultImportsForObject(Blueprint, NamespaceItems)
6752 Если (!bShouldShowDefaultImports)
6755   Записывает в NamespaceItems значение Blueprint->ImportedNamespaces.Difference(NamespaceItems)
6758 Вызывает AddNamespaceItemsToOutputList(NamespaceItems, !bShouldShowDefaultImports)
```

<a id="sym-1042414"></a>

## FBlueprintImportsLayout::GetManagedListItems::__anon967bf1260c02

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6733 · function

```
FBlueprintImportsLayout::GetManagedListItems::__anon967bf1260c02(const TSet<FString>& NamespaceItems, bool bIsRemovable)
```

Лямбда AST · строки 6733–6743

```
6732 Захват лямбды — [&OutListItems]
6734 Перебор — for (const FString& NamespaceItem : NamespaceItems)
6736   Объявляет — FManagedListItem ItemDesc;
6737   Записывает в ItemDesc.ItemName значение NamespaceItem
6738   Записывает в ItemDesc.DisplayName значение FText::FromString(NamespaceItem)
6739   Записывает в ItemDesc.bIsRemovable значение bIsRemovable
6741   Вызывает OutListItems.Add(MoveTemp(ItemDesc))
```

<a id="sym-1042415"></a>

## FBlueprintImportsLayout::OnRemoveItem

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6761 · function

```
void FBlueprintImportsLayout::OnRemoveItem(const FManagedListItem & Item)
```

AST · строки 6761–6772

```
6763 Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditorPtr = GetPinnedBlueprintEditorPtr();
6764 Если (BlueprintEditorPtr.IsValid())
6766   Вызывает BlueprintEditorPtr->RemoveNamespace(Item.ItemName)
6769 Вызывает RegenerateChildContent()
6771 Вызывает OnRefreshInDetailsView()
```

<a id="sym-1042416"></a>

## FBlueprintImportsLayout::OnNamespaceSelected

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6774 · function

```
void FBlueprintImportsLayout::OnNamespaceSelected(const FString & InNamespace)
```

AST · строки 6774–6792

```
6776 Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditorPtr = GetPinnedBlueprintEditorPtr();
6777 Если (BlueprintEditorPtr.IsValid())
6779   Объявляет — FBlueprintEditor::FImportNamespaceExParameters Params;
6780   Записывает в Params.bIsAutoImport значение false
6781   Вызывает Params.NamespacesToImport.Add(InNamespace)
6782   Записывает в Params.OnPostImportCallback значение FSimpleDelegate::CreateLambda([this]() { RegenerateChildContent(); })
6788   Вызывает BlueprintEditorPtr->ImportNamespaceEx(Params)
6791 Вызывает OnRefreshInDetailsView()
```

<a id="sym-1042417"></a>

## FBlueprintImportsLayout::OnNamespaceSelected::__anon967bf1260d02

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6783 · function

```
FBlueprintImportsLayout::OnNamespaceSelected::__anon967bf1260d02()
```

Лямбда AST · строки 6783–6785

```
6782 Захват лямбды — [this]
6784 Вызывает RegenerateChildContent()
```

<a id="sym-1042418"></a>

## FBlueprintImportsLayout::OnGetNamespacesToExclude

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6794 · function

```
void FBlueprintImportsLayout::OnGetNamespacesToExclude(TSet<FString> & OutNamespacesToExclude) const
```

AST · строки 6794–6802

```
6796 Объявляет — const UBlueprint* Blueprint = GetBlueprintObjectChecked();
6798 Вызывает FBlueprintNamespaceUtilities::GetSharedGlobalImports(OutNamespacesToExclude)
6799 Вызывает FBlueprintNamespaceUtilities::GetDefaultImportsForObject(Blueprint, OutNamespacesToExclude)
6801 Вызывает OutNamespacesToExclude.Append(Blueprint->ImportedNamespaces)
```

<a id="sym-1042419"></a>

## FBlueprintInterfaceLayout::FBlueprintInterfaceLayout

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6805 · function

```
FBlueprintInterfaceLayout::FBlueprintInterfaceLayout(TWeakPtr<class FBlueprintGlobalOptionsDetails> InGlobalOptionsDetails,TSharedPtr<IPropertyHandle> InInterfacesProperty)
```

AST · строки 6805–6814

```
6806 Инициализирует — : FBlueprintGlobalOptionsManagedListDetails(InGlobalOptionsDetails) , InterfacesProperty(InInterfacesProperty)
6809 Записывает в DisplayOptions.TitleText значение InterfacesProperty ? LOCTEXT("BlueprintImplementedInterfaceTitle", "Implemented Interfaces") : LOCTEXT("BlueprintInheritedInterfaceTitle", "Inherited Interfaces")
6812 Записывает в DisplayOptions.NoItemsLabelText значение LOCTEXT("NoBlueprintInterface", "No Interfaces")
6813 Записывает в DisplayOptions.BrowseButtonToolTipText значение LOCTEXT("BlueprintInterfaceBrowseTooltip", "Opens this interface")
```

<a id="sym-1042420"></a>

## FBlueprintInterfaceLayout::GetPropertyHandle

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6816 · function

```
TSharedPtr<IPropertyHandle> FBlueprintInterfaceLayout::GetPropertyHandle() const
```

AST · строки 6816–6819

```
6818 Возвращает InterfacesProperty
```

<a id="sym-1042421"></a>

## FBlueprintInterfaceLayout::MakeAddItemWidget

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6821 · function

```
TSharedPtr<SWidget> FBlueprintInterfaceLayout::MakeAddItemWidget()
```

AST · строки 6821–6835

```
6823 Если (InterfacesProperty)
6825   Возвращает SAssignNew(AddInterfaceComboButton, SComboButton) .ButtonContent() [ SNew(STextBlock) .Text(LOCTEXT("BlueprintAddInterfaceButton", "Add")) ] .OnGetMenuContent(this, &FBlueprintInterfaceLayout::OnGetAddInterfaceMenuContent)
6834 Возвращает nullptr
```

<a id="sym-1042422"></a>

## FBlueprintInterfaceLayout::GetManagedListItems

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6837 · function

```
void FBlueprintInterfaceLayout::GetManagedListItems(TArray<FManagedListItem> & OutListItems) const
```

AST · строки 6837–6896

```
6839 Объявляет — const UBlueprint* Blueprint = GetBlueprintObjectChecked();
6841 Если (InterfacesProperty)
6843   Вызывает checkf( &Blueprint->ImplementedInterfaces == (TArray<FBPInterfaceDescription>*)InterfacesProperty->GetValueBaseAddress((uint8*)Blueprint), TEXT("Different Property provided than ImplementedInterfaces") )
6849   Цикл — for (int32 InterfaceIndex = 0; InterfaceIndex < Blueprint->ImplementedInterfaces.Num(); ++InterfaceIndex)
6851     Если (const TSubclassOf<UInterface> Interface = Blueprint->ImplementedInterfaces[InterfaceIndex].Interface)
6853       Объявляет — FManagedListItem ItemDesc;
6854       Записывает в ItemDesc.ItemName значение Interface->GetPathName()
6855       Записывает в ItemDesc.DisplayName значение Interface->GetDisplayNameText()
6856       Записывает в ItemDesc.bIsRemovable значение true
6857       Объявляет — const TSharedPtr<IPropertyHandle> Property = GetPropertyHandle()->GetChildHandle(InterfaceIndex);
6858       Если (Property && Property->IsValidHandle())
6860         Вызывает ItemDesc.PropertyHandles.Add(Property)
6864       Если (UBlueprintGeneratedClass* Class = Cast<UBlueprintGeneratedClass>(*Interface))
6866         Записывает в ItemDesc.AssetPtr значение Class->ClassGeneratedBy
6869       Вызывает OutListItems.Add(MoveTemp(ItemDesc))
6873 Иначе
6876   Объявляет — UClass* BlueprintParent = Blueprint->ParentClass;
6877   Цикл с условием — while (BlueprintParent)
6879     Цикл — for (TArray<FImplementedInterface>::TIterator It(BlueprintParent->Interfaces); It; ++It)
6881       Объявляет — FImplementedInterface& CurrentInterface = *It;
6882       Если (CurrentInterface.Class)
6884         Объявляет — FManagedListItem ItemDesc;
6885         Записывает в ItemDesc.ItemName значение CurrentInterface.Class->GetPathName()
6886         Записывает в ItemDesc.DisplayName значение CurrentInterface.Class->GetDisplayNameText()
6887         Записывает в ItemDesc.bIsRemovable значение false
6889         Вызывает OutListItems.Add(MoveTemp(ItemDesc))
6893     Записывает в BlueprintParent значение BlueprintParent->GetSuperClass()
```

<a id="sym-1042423"></a>

## FBlueprintInterfaceLayout::OnRemoveItem

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6898 · function

```
void FBlueprintInterfaceLayout::OnRemoveItem(const FManagedListItem & Item)
```

AST · строки 6898–6928

```
6900 Объявляет — const EAppReturnType::Type DialogReturn = FMessageDialog::Open(EAppMsgType::YesNoCancel, NSLOCTEXT("UnrealEd", "TransferInterfaceFunctionsToBlueprint", "Would you like to transfer the interface functions to be part of your blueprint?"));
6902 Если (DialogReturn == EAppReturnType::Cancel)
6905   Завершает вызов без значения
6907 Объявляет — const FTopLevelAssetPath InterfacePathName(Item.ItemName);
6909 Объявляет — UBlueprint* Blueprint = GetBlueprintObjectChecked();
6910 Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditorPtr = GetPinnedBlueprintEditorPtr();
6911 Если (BlueprintEditorPtr.IsValid())
6914   Объявляет — TArray<UEdGraph*> Graphs;
6915   Вызывает FBlueprintEditorUtils::GetInterfaceGraphs(Blueprint, InterfacePathName, Graphs)
6916   Цикл — for (TArray<UEdGraph*>::TIterator GraphIt(Graphs); GraphIt; ++GraphIt)
6918     Вызывает BlueprintEditorPtr->CloseDocumentTab(*GraphIt)
6923 Вызывает FBlueprintEditorUtils::RemoveInterface(Blueprint, InterfacePathName, DialogReturn == EAppReturnType::Yes)
6925 Вызывает RegenerateChildContent()
6927 Вызывает OnRefreshInDetailsView()
```

<a id="sym-1042424"></a>

## FBlueprintInterfaceLayout::OnClassPicked

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6930 · function

```
void FBlueprintInterfaceLayout::OnClassPicked(UClass * PickedClass)
```

AST · строки 6930–6947

```
6932 Если (AddInterfaceComboButton.IsValid())
6934   Вызывает AddInterfaceComboButton->SetIsOpen(false)
6937 Если (PickedClass)
6939   Объявляет — UBlueprint* Blueprint = GetBlueprintObjectChecked();
6941   Вызывает FBlueprintEditorUtils::ImplementNewInterface(Blueprint, PickedClass->GetClassPathName())
6943   Вызывает RegenerateChildContent()
6946 Вызывает OnRefreshInDetailsView()
```

<a id="sym-1042425"></a>

## FBlueprintInterfaceLayout::OnGetAddInterfaceMenuContent

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6949 · function

```
TSharedRef<SWidget> FBlueprintInterfaceLayout::OnGetAddInterfaceMenuContent()
```

AST · строки 6949–6968

```
6951 Объявляет — UBlueprint* Blueprint = GetBlueprintObjectChecked();
6953 Объявляет — TArray<UBlueprint*> Blueprints;
6954 Вызывает Blueprints.Add(Blueprint)
6955 Объявляет — TSharedRef<SWidget> ClassPicker = FBlueprintEditorUtils::ConstructBlueprintInterfaceClassPicker(Blueprints, FOnClassPicked::CreateSP(this, &FBlueprintInterfaceLayout::OnClassPicked));
6957 Возвращает SNew(SBox) .WidthOverride(350.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .MaxHeight(400.0f) .AutoHeight() [ ClassPicker ] ]
```

<a id="sym-1042426"></a>

## FBlueprintGlobalOptionsDetails::GetBlueprintObj

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6973 · function

```
UBlueprint * FBlueprintGlobalOptionsDetails::GetBlueprintObj() const
```

AST · строки 6973–6986

```
6975 Если (UBlueprint* BP = BlueprintObjOverride.Get())
6977   Возвращает BP
6980 Если (BlueprintEditorPtr.IsValid())
6982   Возвращает BlueprintEditorPtr.Pin()->GetBlueprintObj()
6985 Возвращает NULL
```

<a id="sym-1042427"></a>

## FBlueprintGlobalOptionsDetails::GetParentClassName

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6988 · function

```
FText FBlueprintGlobalOptionsDetails::GetParentClassName() const
```

AST · строки 6988–6993

```
6990 Объявляет — const UBlueprint* Blueprint = GetBlueprintObj();
6991 Объявляет — const UClass* ParentClass = Blueprint ? *Blueprint->ParentClass : NULL;
6992 Возвращает ParentClass ? ParentClass->GetDisplayNameText() : FText::FromName(NAME_None)
```

<a id="sym-1042428"></a>

## FBlueprintGlobalOptionsDetails::CanReparent

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 6995 · function

```
bool FBlueprintGlobalOptionsDetails::CanReparent() const
```

AST · строки 6995–6998

```
6997 Возвращает BlueprintEditorPtr.IsValid() && BlueprintEditorPtr.Pin()->ReparentBlueprint_IsVisible()
```

<a id="sym-1042429"></a>

## FBlueprintGlobalOptionsDetails::GetParentClassMenuContent

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 7000 · function

```
TSharedRef<SWidget> FBlueprintGlobalOptionsDetails::GetParentClassMenuContent()
```

AST · строки 7000–7018

```
7002 Объявляет — TArray<UBlueprint*> Blueprints;
7003 Вызывает Blueprints.Add(GetBlueprintObj())
7004 Объявляет — TSharedRef<SWidget> ClassPicker = FBlueprintEditorUtils::ConstructBlueprintParentClassPicker(Blueprints, FOnClassPicked::CreateSP(this, &FBlueprintGlobalOptionsDetails::OnClassPicked));
7007 Возвращает SNew(SBox) .WidthOverride(350.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .MaxHeight(400.0f) .AutoHeight() [ ClassPicker ] ]
```

<a id="sym-1042430"></a>

## FBlueprintGlobalOptionsDetails::OnClassPicked

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 7020 · function

```
void FBlueprintGlobalOptionsDetails::OnClassPicked(UClass * PickedClass)
```

AST · строки 7020–7032

```
7022 Вызывает ParentClassComboButton->SetIsOpen(false)
7023 Если (BlueprintEditorPtr.IsValid())
7025   Вызывает BlueprintEditorPtr.Pin()->ReparentBlueprint_NewParentChosen(PickedClass)
7028 Вызывает check(BlueprintEditorPtr.IsValid())
7029 Объявляет — TSharedPtr<SKismetInspector> Inspector = BlueprintEditorPtr.Pin()->GetInspector();
7031 Вызывает Inspector->ShowDetailsForSingleObject(GetBlueprintObj())
```

<a id="sym-1042431"></a>

## FBlueprintGlobalOptionsDetails::CanDeprecateBlueprint

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 7034 · function

```
bool FBlueprintGlobalOptionsDetails::CanDeprecateBlueprint() const
```

AST · строки 7034–7048

```
7036 Если (UBlueprint* Blueprint = GetBlueprintObj())
7039   Если (Blueprint->ParentClass && Blueprint->ParentClass->HasAnyClassFlags(CLASS_Deprecated))
7041     Возвращает false
7044   Возвращает true
7047 Возвращает false
```

<a id="sym-1042432"></a>

## FBlueprintGlobalOptionsDetails::OnDeprecateBlueprint

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 7050 · function

```
void FBlueprintGlobalOptionsDetails::OnDeprecateBlueprint(ECheckBoxState InCheckState)
```

AST · строки 7050–7054

```
7052 Записывает в GetBlueprintObj()->bDeprecate значение InCheckState == ECheckBoxState::Checked? true : false
7053 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprintObj())
```

<a id="sym-1042433"></a>

## FBlueprintGlobalOptionsDetails::IsDeprecatedBlueprint

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 7056 · function

```
ECheckBoxState FBlueprintGlobalOptionsDetails::IsDeprecatedBlueprint() const
```

AST · строки 7056–7063

```
7058 Если (UBlueprint* Blueprint = GetBlueprintObj())
7060   Возвращает Blueprint->bDeprecate ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
7062 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1042434"></a>

## FBlueprintGlobalOptionsDetails::GetDeprecatedTooltip

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 7065 · function

```
FText FBlueprintGlobalOptionsDetails::GetDeprecatedTooltip() const
```

AST · строки 7065–7073

```
7067 Если (CanDeprecateBlueprint())
7069   Возвращает LOCTEXT("DeprecateBlueprintTooltip", "Deprecate the Blueprint and all child Blueprints to make it no longer placeable in the World nor child classes created from it.")
7072 Возвращает LOCTEXT("DisabledDeprecateBlueprintTooltip", "This Blueprint is deprecated because of a parent, it is not possible to remove deprecation from it!")
```

<a id="sym-1042435"></a>

## FBlueprintGlobalOptionsDetails::OnNamespaceValueCommitted

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 7075 · function

```
void FBlueprintGlobalOptionsDetails::OnNamespaceValueCommitted(const FString & InNamespace)
```

AST · строки 7075–7092

```
7077 Если (UBlueprint* Blueprint = GetBlueprintObj())
7080   Объявляет — const FString OldNamespace = Blueprint->BlueprintNamespace;
7081   Если (OldNamespace == InNamespace)
7083     Завершает вызов без значения
7087   Вызывает check(NamespacePropertyHandle.IsValid())
7088   Вызывает NamespacePropertyHandle->SetValue(InNamespace)
7090   Вызывает HandleNamespaceValueChange(OldNamespace, InNamespace)
```

<a id="sym-1042436"></a>

## FBlueprintGlobalOptionsDetails::ShouldShowNamespaceResetToDefault

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 7094 · function

```
bool FBlueprintGlobalOptionsDetails::ShouldShowNamespaceResetToDefault() const
```

AST · строки 7094–7098

```
7096 Вызывает check(NamespacePropertyHandle.IsValid())
7097 Возвращает NamespacePropertyHandle->CanResetToDefault()
```

<a id="sym-1042437"></a>

## FBlueprintGlobalOptionsDetails::OnNamespaceResetToDefaultValue

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 7100 · function

```
void FBlueprintGlobalOptionsDetails::OnNamespaceResetToDefaultValue()
```

AST · строки 7100–7122

```
7102 Вызывает check(NamespacePropertyHandle.IsValid())
7105 Объявляет — FString OriginalValue;
7106 Вызывает NamespacePropertyHandle->GetValue(OriginalValue)
7109 Вызывает NamespacePropertyHandle->ResetToDefault()
7112 Объявляет — FString DefaultNamespaceValue;
7113 Вызывает NamespacePropertyHandle->GetValue(DefaultNamespaceValue)
7116 Если (NamespaceValueWidget.IsValid())
7118   Вызывает NamespaceValueWidget->SetCurrentNamespace(DefaultNamespaceValue)
7121 Вызывает HandleNamespaceValueChange(OriginalValue, DefaultNamespaceValue)
```

<a id="sym-1042438"></a>

## FBlueprintGlobalOptionsDetails::HandleNamespaceValueChange

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 7124 · function

```
void FBlueprintGlobalOptionsDetails::HandleNamespaceValueChange(const FString & InOldValue,const FString & InNewValue)
```

AST · строки 7124–7192

```
7127 Объявляет — FBlueprintNamespaceRegistry& BlueprintNamespaceRegistry = FBlueprintNamespaceRegistry::Get();
7128 Если (!InOldValue.IsEmpty() && BlueprintNamespaceRegistry.IsRegisteredPath(InOldValue))
7132   Объявляет — FScopedSlowTask SlowTask(0.0f, LOCTEXT("RebuildingNamespaceRegistry", "Updating the namespace registry..."));
7136   Вызывает BlueprintNamespaceRegistry.Rebuild()
7139 Если (!InNewValue.IsEmpty() && !BlueprintNamespaceRegistry.IsRegisteredPath(InNewValue))
7142   Вызывает BlueprintNamespaceRegistry.RegisterNamespace(InNewValue)
7146 Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditor = GetBlueprintEditorPtr().Pin();
7147 Если (BlueprintEditor.IsValid())
7149   Если (const UBlueprint* Blueprint = BlueprintEditor->GetBlueprintObj())
7151     Объявляет — bool bRefreshDetailsView = false;
7152     Если (Blueprint->ImportedNamespaces.Contains(InOldValue))
7155       Если (!BlueprintNamespaceRegistry.IsInclusivePath(InOldValue))
7157         Вызывает BlueprintEditor->RemoveNamespace(InOldValue)
7162       Записывает в bRefreshDetailsView значение true
7165     Если (Blueprint->ImportedNamespaces.Contains(InNewValue))
7169       Записывает в bRefreshDetailsView значение true
7171     Иначе
7173       Объявляет — FBlueprintEditor::FImportNamespaceExParameters Params;
7174       Записывает в Params.bIsAutoImport значение false
7175       Вызывает Params.NamespacesToImport.Add(InNewValue)
7176       Записывает в Params.OnPostImportCallback значение FSimpleDelegate::CreateLambda([&bRefreshDetailsView]() { bRefreshDetailsView = true; })
7182       Вызывает BlueprintEditor->ImportNamespaceEx(Params)
7186     Если (bRefreshDetailsView)
7188       Вызывает BlueprintEditor->RefreshInspector()
```

<a id="sym-1042439"></a>

## FBlueprintGlobalOptionsDetails::HandleNamespaceValueChange::__anon967bf1260e02

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 7177 · function

```
FBlueprintGlobalOptionsDetails::HandleNamespaceValueChange::__anon967bf1260e02()
```

Лямбда AST · строки 7177–7179

```
7176 Захват лямбды — [&bRefreshDetailsView]
7178 Записывает в bRefreshDetailsView значение true
```

<a id="sym-1042440"></a>

## FBlueprintGlobalOptionsDetails::CustomizeDetails

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 7194 · function

```
void FBlueprintGlobalOptionsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 7194–7349

```
7196 Объявляет — const UBlueprint* Blueprint = GetBlueprintObj();
7197 Если (Blueprint != NULL)
7200   Цикл — for (TFieldIterator<FProperty> PropertyIt(Blueprint->GetClass(), EFieldIteratorFlags::IncludeSuper); PropertyIt; ++PropertyIt)
7202     Объявляет — FProperty* Property = *PropertyIt;
7203     Объявляет — const FString& Category = Property->GetMetaData(TEXT("Category"));
7205     Если (Category != TEXT("BlueprintOptions") && Category != TEXT("ClassOptions"))
7207       Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(Property->GetFName()))
7212   Объявляет — IDetailCategoryBuilder& Category = DetailLayout.EditCategory("ClassOptions", LOCTEXT("ClassOptions", "Class Options"));
7215   Объявляет — const TSharedPtr<IPropertyHandle> ParentClassProperty = DetailLayout.AddObjectPropertyData({const_cast<UBlueprint*>(Blueprint)}, TEXT("ParentClass"));
7217   Вызывает Category.AddCustomRow( LOCTEXT("ClassOptions", "Class Options") ) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("BlueprintDetails_ParentClass", "Parent Class")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SAssignNew(ParentClassComboButton, SComboButton) .IsEnabled(this, &FBlueprintGlobalOptionsDetails::CanReparent) .OnGetMenuContent(this, &FBlueprintGlobalOptionsDetails::GetParentClassMenuContent) .ButtonContent() [ SNew(STextBlock) .Text(this, &FBlueprintGlobalOptionsDetails::GetParentClassName) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ] .PropertyHandleList({ParentClassProperty})
7243   Объявляет — const bool bIsInterfaceBP = FBlueprintEditorUtils::IsInterfaceBlueprint(Blueprint);
7244   Объявляет — const bool bIsMacroLibrary = Blueprint->BlueprintType == BPTYPE_MacroLibrary;
7245   Объявляет — const bool bIsLevelScriptBP = FBlueprintEditorUtils::IsLevelScriptBlueprint(Blueprint);
7246   Объявляет — const bool bIsFunctionLibrary = Blueprint->BlueprintType == BPTYPE_FunctionLibrary;
7249   Объявляет — TSharedPtr<FBlueprintEditor> PinnedBlueprintEditorPtr = BlueprintEditorPtr.Pin();
7250   Если (PinnedBlueprintEditorPtr.IsValid() && PinnedBlueprintEditorPtr->GetCurrentMode() != FBlueprintEditorApplicationModes::BlueprintDefaultsMode)
7252     Объявляет — const bool bSupportsInterfaces = !bIsInterfaceBP && !bIsMacroLibrary && !bIsFunctionLibrary;
7253     Объявляет — const bool bSupportsNamespaces = GetDefault<UBlueprintEditorSettings>()->bEnableNamespaceImportingFeatures;
7255     Если (bSupportsNamespaces)
7258       Объявляет — IDetailCategoryBuilder& ImportsCategory = DetailLayout.EditCategory("Imports", LOCTEXT("BlueprintImportDetailsCategory", "Imports"));
7260       Объявляет — TSharedRef<FBlueprintImportsLayout> DefaultImportsLayout = MakeShareable(new FBlueprintImportsLayout(SharedThis(this), /*bShowDefaultImports = */true));
7261       Вызывает ImportsCategory.AddCustomBuilder(DefaultImportsLayout)
7263       Объявляет — TSharedRef<FBlueprintImportsLayout> LocalImportsLayout = MakeShareable(new FBlueprintImportsLayout(SharedThis(this), /*bShowDefaultImports = */false));
7264       Вызывает ImportsCategory.AddCustomBuilder(LocalImportsLayout)
7267     Если (bSupportsInterfaces)
7270       Объявляет — IDetailCategoryBuilder& InterfacesCategory = DetailLayout.EditCategory("Interfaces", LOCTEXT("BlueprintInterfacesDetailsCategory", "Interfaces"));
7273       Объявляет — const TSharedPtr<IPropertyHandle> InterfacesProperty = DetailLayout.AddObjectPropertyData({ const_cast<UBlueprint*>(Blueprint) }, TEXT("ImplementedInterfaces"));
7275       Объявляет — TSharedRef<FBlueprintInterfaceLayout> InheritedInterfacesLayout = MakeShareable(new FBlueprintInterfaceLayout( SharedThis(this) ));
7278       Вызывает InterfacesCategory.AddCustomBuilder(InheritedInterfacesLayout)
7280       Объявляет — TSharedRef<FBlueprintInterfaceLayout> LocalInterfacesLayout = MakeShareable(new FBlueprintInterfaceLayout( SharedThis(this), InterfacesProperty.ToSharedRef() ));
7284       Вызывает InterfacesCategory.AddCustomBuilder(LocalInterfacesLayout)
7289   Объявляет — static FName DeprecatePropName(TEXT("bDeprecate"));
7290   Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(DeprecatePropName))
7293   Объявляет — const UBlueprintEditorSettings* EditorSettings = GetDefault<UBlueprintEditorSettings>();
7294   Если (EditorSettings && !EditorSettings->bAllowExplicitImpureNodeDisabling)
7296     Объявляет — static FName CompileModePropertyName(TEXT("CompileMode"));
7297     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(CompileModePropertyName))
7301   Если (bIsLevelScriptBP)
7303     Объявляет — static FName RunOnDragPropName(TEXT("bRunConstructionScriptOnDrag"));
7304     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(RunOnDragPropName))
7306   Иначе
7309     Вызывает Category.AddCustomRow( LOCTEXT("DeprecateLabel", "Deprecate"), true ) .NameContent() [ SNew(STextBlock) .Text( LOCTEXT("DeprecateLabel", "Deprecate") ) .ToolTipText( this, &FBlueprintGlobalOptionsDetails::GetDeprecatedTooltip ) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SCheckBox) .IsEnabled( this, &FBlueprintGlobalOptionsDetails::CanDeprecateBlueprint ) .IsChecked( this, &FBlueprintGlobalOptionsDetails::IsDeprecatedBlueprint ) .OnCheckStateChanged( this, &FBlueprintGlobalOptionsDetails::OnDeprecateBlueprint ) .ToolTipText( this, &FBlueprintGlobalOptionsDetails::GetDeprecatedTooltip ) ] .PropertyHandleList({DetailLayout.GetProperty(DeprecatePropName)})
7328   Объявляет — static FName BlueprintNamespacePropertyName = GET_MEMBER_NAME_CHECKED(UBlueprint, BlueprintNamespace);
7329   Записывает в NamespacePropertyHandle значение DetailLayout.GetProperty(BlueprintNamespacePropertyName)
7330   Вызывает DetailLayout.EditDefaultProperty(NamespacePropertyHandle)->CustomWidget() .NameContent() [ NamespacePropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(NamespacePropertyValueCustomization_MinDesiredWidth) [ SAssignNew(NamespaceValueWidget, SBlueprintNamespaceEntry) .Font(IDetailLayoutBuilder::GetDetailFont()) .AllowTextEntry(true) .CurrentNamespace(Blueprint->BlueprintNamespace) .OnNamespaceSelected(this, &FBlueprintGlobalOptionsDetails::OnNamespaceValueCommitted) ] .OverrideResetToDefault(FResetToDefaultOverride::Create( TAttribute<bool>(this, &FBlueprintGlobalOptionsDetails::ShouldShowNamespaceResetToDefault), FSimpleDelegate::CreateSP(this, &FBlueprintGlobalOptionsDetails::OnNamespaceResetToDefaultValue)) )
```

<a id="sym-1042441"></a>

## FBlueprintComponentDetails::CustomizeDetails

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 7351 · function

```
void FBlueprintComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 7351–7584

```
7353 Вызывает check( BlueprintEditorPtr.IsValid() )
7354 Объявляет — TSharedPtr<SSubobjectEditor> Editor = BlueprintEditorPtr.Pin()->GetSubobjectEditor();
7355 Вызывает check( Editor.IsValid() )
7356 Объявляет — const UBlueprint* BlueprintObj = GetBlueprintObj();
7357 Вызывает check(BlueprintObj != nullptr)
7359 Объявляет — TArray<FSubobjectEditorTreeNodePtrType> Nodes = Editor->GetSelectedNodes();
7361 Если (!Nodes.Num())
7363   Записывает в CachedNodePtr значение nullptr
7365 Иначе
7365   Если (Nodes.Num() == 1)
7367     Записывает в CachedNodePtr значение Nodes[0]
7370 Если ( CachedNodePtr.IsValid() )
7372   Объявляет — IDetailCategoryBuilder& VariableCategory = DetailLayout.EditCategory("Variable", LOCTEXT("VariableDetailsCategory", "Variable"), ECategoryPriority::Variable);
7374   Записывает в VariableNameEditableTextBox значение SNew(SEditableTextBox) .Text(this, &FBlueprintComponentDetails::OnGetVariableText) .OnTextChanged(this, &FBlueprintComponentDetails::OnVariableTextChanged) .OnTextCommitted(this, &FBlueprintComponentDetails::OnVariableTextCommitted) .IsReadOnly(!CachedNodePtr->CanRename()) .Font(IDetailLayoutBuilder::GetDetailFont())
7381   Операция — VariableCategory.AddCustomRow(LOCTEXT("BlueprintComponentDetails_VariableNameLabel", "Variable Name")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("BlueprintComponentDetails_VariableNameLabel", "Variable Name")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ VariableNameEditableTextBox.ToSharedRef() ]
7393   Операция — VariableCategory.AddCustomRow(LOCTEXT("BlueprintComponentDetails_VariableTooltipLabel", "Tooltip")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("BlueprintComponentDetails_VariableTooltipLabel", "Tooltip")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SEditableTextBox) .Text(this, &FBlueprintComponentDetails::OnGetTooltipText) .OnTextCommitted(this, &FBlueprintComponentDetails::OnTooltipTextCommitted, CachedNodePtr->GetVariableName()) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
7408   Вызывает PopulateVariableCategories()
7409   Объявляет — const FText CategoryTooltip = LOCTEXT("EditCategoryName_Tooltip", "The category of the variable; editing this will place the variable into another category or create a new one.");
7411   Операция — VariableCategory.AddCustomRow( LOCTEXT("BlueprintComponentDetails_VariableCategoryLabel", "Category") ) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("BlueprintComponentDetails_VariableCategoryLabel", "Category")) .ToolTipText(CategoryTooltip) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SAssignNew(VariableCategoryComboButton, SComboButton) .ContentPadding(FMargin(0,0,5,0)) .IsEnabled(this, &FBlueprintComponentDetails::OnVariableCategoryChangeEnabled) .ButtonContent() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(FMargin(0, 0, 5, 0)) [ SNew(SEditableTextBox) .Text(this, &FBlueprintComponentDetails::OnGetVariableCategoryText) .OnTextCommitted(this, &FBlueprintComponentDetails::OnVariableCategoryTextCommitted, CachedNodePtr->GetVariableName()) .OnVerifyTextChanged_Lambda([&](const FText& InNewText, FText& OutErrorMessage) -> bool { UBlueprint* MyBlueprint = GetBlueprintObj(); if (!MyBlueprint) { // Probably during shutdown, just ignore the change return false; } if (InNewText.IsEmpty()) { OutErrorMessage = LOCTEXT("CategoryEmpty", "Cannot add a category with an empty string."); return false; } if (InNewText.EqualTo(FText::FromString(MyBlueprint->GetName()))) { OutErrorMessage = LOCTEXT("CategoryEqualsBlueprintName", "Cannot add a category with the same name as the blueprint."); return false; } return true; }) .ToolTipText(CategoryTooltip) .SelectAllTextWhenFocused(true) .RevertTextOnEscape(true) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] .MenuContent() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .MaxHeight(400.0f) [ SAssignNew(VariableCategoryListView, SListView<TSharedPtr<FText>>) .ListItemsSource(&VariableCategorySource) .OnGenerateRow(this, &FBlueprintComponentDetails::MakeVariableCategoryViewWidget) .OnSelectionChanged(this, &FBlueprintComponentDetails::OnVariableCategorySelectionChanged) ] ] ]
7475   Если (GetAllowNativeComponentClassOverrides())
7477     Объявляет — const UActorComponent* ComponentTemplate = (CachedNodePtr->IsNativeComponent() ? CachedNodePtr->GetComponentTemplate() : nullptr);
7478     Если (ComponentTemplate)
7480       Объявляет — UClass* BaseClass = ComponentTemplate->GetClass();
7482       Если (const FBPComponentClassOverride* Override = BlueprintObj->ComponentClassOverrides.FindByKey(ComponentTemplate->GetFName()))
7484         Объявляет — AActor* Owner = ComponentTemplate->GetOwner();
7485         Объявляет — AActor* OwnerArchetype = CastChecked<AActor>(Owner->GetArchetype());
7486         Если (UActorComponent* ArchetypeComponent = Cast<UActorComponent>((UObject*)FindObjectWithOuter(OwnerArchetype, UActorComponent::StaticClass(), ComponentTemplate->GetFName())))
7488           Записывает в BaseClass значение ArchetypeComponent->GetClass()
7492       Объявляет — const FText ComponentClassTooltip = LOCTEXT("BlueprintComponentDetails_ComponentClassOverrideTooltip", "The class to use when creating this component for this class. This can only be done for components defined in native at this time.");
7494       Операция — VariableCategory.AddCustomRow( LOCTEXT("BlueprintComponentDetails_ComponentClassOverride", "Component Class") ) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("BlueprintComponentDetails_ComponentClassOverrideLabel", "Component Class")) .ToolTipText(ComponentClassTooltip) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SClassPropertyEntryBox) .MetaClass(BaseClass) .AllowNone(false) .SelectedClass(this, &FBlueprintComponentDetails::GetSelectedEntryClass) .OnSetClass(this, &FBlueprintComponentDetails::HandleNewEntryClassSelected)]
7512   Объявляет — IDetailCategoryBuilder& SocketsCategory = DetailLayout.EditCategory("Sockets", LOCTEXT("BlueprintComponentDetailsCategory", "Sockets"), ECategoryPriority::Important);
7514   Операция — SocketsCategory.AddCustomRow(LOCTEXT("BlueprintComponentDetails_Sockets", "Sockets")) .RowTag("ParentSocket") .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("BlueprintComponentDetails_ParentSocket", "Parent Socket")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SEditableTextBox) .Text(this, &FBlueprintComponentDetails::GetSocketName) .IsReadOnly(true) .Font(IDetailLayoutBuilder::GetDetailFont()) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(2.0f, 1.0f) [ PropertyCustomizationHelpers::MakeBrowseButton( FSimpleDelegate::CreateSP(this, &FBlueprintComponentDetails::OnBrowseSocket), LOCTEXT( "SocketBrowseButtonToolTipText", "Select a different Parent Socket - cannot change socket on inherited components"), TAttribute<bool>(this, &FBlueprintComponentDetails::CanChangeSocket) ) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(2.0f, 1.0f) [ PropertyCustomizationHelpers::MakeClearButton( FSimpleDelegate::CreateSP(this, &FBlueprintComponentDetails::OnClearSocket), LOCTEXT("SocketClearButtonToolTipText", "Clear the Parent Socket - cannot change socket on inherited components"), TAttribute<bool>(this, &FBlueprintComponentDetails::CanChangeSocket) ) ] ]
7561 Если ( FBlueprintEditorUtils::DoesSupportEventGraphs(BlueprintObj) && Nodes.Num() == 1 )
7564   Если (const UActorComponent* ComponentTemplate = CachedNodePtr->GetComponentTemplate())
7566     Вызывает AddEventsCategory(DetailLayout, CachedNodePtr->GetVariableName(), ComponentTemplate->GetClass())
7570 Объявляет — TSharedPtr<IPropertyHandle> PrimaryTickProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UActorComponent, PrimaryComponentTick));
7572 Если (PrimaryTickProperty->IsValidHandle())
7574   Объявляет — IDetailCategoryBuilder& TickCategory = DetailLayout.EditCategory("ComponentTick");
7576   Вызывает TickCategory.AddProperty(PrimaryTickProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTickFunction, bStartWithTickEnabled)))
7577   Вызывает TickCategory.AddProperty(PrimaryTickProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTickFunction, TickInterval)))
7578   Вызывает TickCategory.AddProperty(PrimaryTickProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTickFunction, bTickEvenWhenPaused)), EPropertyLocation::Advanced)
7579   Вызывает TickCategory.AddProperty(PrimaryTickProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTickFunction, bAllowTickOnDedicatedServer)), EPropertyLocation::Advanced)
7580   Вызывает TickCategory.AddProperty(PrimaryTickProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTickFunction, TickGroup)), EPropertyLocation::Advanced)
7583 Вызывает PrimaryTickProperty->MarkHiddenByCustomization()
```

<a id="sym-1042442"></a>

## FBlueprintComponentDetails::CustomizeDetails::__anon967bf1260f02

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 7434 · function

```
bool FBlueprintComponentDetails::CustomizeDetails::__anon967bf1260f02(const FText& InNewText, FText& OutErrorMessage)
```

Лямбда AST · строки 7434–7452

```
7433 Захват лямбды — [&]
7435 Объявляет — UBlueprint* MyBlueprint = GetBlueprintObj();
7436 Если (!MyBlueprint)
7439   Возвращает false
7441 Если (InNewText.IsEmpty())
7443   Записывает в OutErrorMessage значение LOCTEXT("CategoryEmpty", "Cannot add a category with an empty string.")
7444   Возвращает false
7446 Если (InNewText.EqualTo(FText::FromString(MyBlueprint->GetName())))
7448   Записывает в OutErrorMessage значение LOCTEXT("CategoryEqualsBlueprintName", "Cannot add a category with the same name as the blueprint.")
7449   Возвращает false
7451 Возвращает true
```

<a id="sym-1042443"></a>

## FBlueprintComponentDetails::OnGetVariableText

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 7586 · function

```
FText FBlueprintComponentDetails::OnGetVariableText() const
```

AST · строки 7586–7591

```
7588 Вызывает check(CachedNodePtr.IsValid())
7590 Возвращает FText::FromName(CachedNodePtr->GetVariableName())
```

<a id="sym-1042444"></a>

## FBlueprintComponentDetails::OnVariableTextChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 7593 · function

```
void FBlueprintComponentDetails::OnVariableTextChanged(const FText & InNewText)
```

AST · строки 7593–7631

```
7595 Вызывает check(CachedNodePtr.IsValid())
7597 Записывает в bIsVariableNameInvalid значение true
7599 Объявляет — const FString& NewTextStr = InNewText.ToString();
7601 Если (USubobjectDataSubsystem* System = USubobjectDataSubsystem::Get())
7603   Объявляет — FText ErrorMsg;
7604   Если (!System->IsValidRename(CachedNodePtr->GetDataHandle(), InNewText, ErrorMsg))
7606     Вызывает VariableNameEditableTextBox->SetError(ErrorMsg)
7607     Завершает вызов без значения
7611 Объявляет — TSharedPtr<INameValidatorInterface> VariableNameValidator = MakeShareable(new FKismetNameValidator(GetBlueprintObj(), CachedNodePtr->GetVariableName()));
7613 Объявляет — EValidatorResult ValidatorResult = VariableNameValidator->IsValid(NewTextStr);
7614 Если (ValidatorResult == EValidatorResult::AlreadyInUse)
7616   Вызывает VariableNameEditableTextBox->SetError(FText::Format(LOCTEXT("ComponentVariableRenameFailed_InUse", "{0} is in use by another variable or function!"), InNewText))
7618 Иначе
7618   Если (ValidatorResult == EValidatorResult::EmptyName)
7620     Вызывает VariableNameEditableTextBox->SetError(LOCTEXT("RenameFailed_LeftBlank", "Names cannot be left blank!"))
7622   Иначе
7622     Если (ValidatorResult == EValidatorResult::TooLong)
7624       Вызывает VariableNameEditableTextBox->SetError(FText::Format( LOCTEXT("RenameFailed_NameTooLong", "Names must have fewer than {0} characters!"), FText::AsNumber( FKismetNameValidator::GetMaximumNameLength())))
7626     Иначе
7628       Записывает в bIsVariableNameInvalid значение false
7629       Вызывает VariableNameEditableTextBox->SetError(FText::GetEmpty())
```

<a id="sym-1042445"></a>

## FBlueprintComponentDetails::OnVariableTextCommitted

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 7633 · function

```
void FBlueprintComponentDetails::OnVariableTextCommitted(const FText & InNewName,ETextCommit::Type InTextCommit)
```

AST · строки 7633–7645

```
7635 Если (!bIsVariableNameInvalid)
7637   Вызывает check(CachedNodePtr.IsValid())
7639   Объявляет — const FScopedTransaction Transaction(LOCTEXT("RenameComponentVariable", "Rename Component Variable"));
7640   Вызывает USubobjectDataSubsystem::RenameSubobjectMemberVariable(GetBlueprintObj(), CachedNodePtr->GetDataHandle(), FName(*InNewName.ToString()))
7643 Записывает в bIsVariableNameInvalid значение false
7644 Вызывает VariableNameEditableTextBox->SetError(FText::GetEmpty())
```

<a id="sym-1042446"></a>

## FBlueprintComponentDetails::OnGetTooltipText

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 7647 · function

```
FText FBlueprintComponentDetails::OnGetTooltipText() const
```

AST · строки 7647–7660

```
7649 Вызывает check(CachedNodePtr.IsValid())
7651 Объявляет — FName VarName = CachedNodePtr->GetVariableName();
7652 Если (VarName != NAME_None)
7654   Объявляет — FString Result;
7655   Вызывает FBlueprintEditorUtils::GetBlueprintVariableMetaData(GetBlueprintObj(), VarName, NULL, TEXT("tooltip"), Result)
7656   Возвращает FText::FromString(Result)
7659 Возвращает FText()
```

<a id="sym-1042447"></a>

## FBlueprintComponentDetails::OnTooltipTextCommitted

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 7662 · function

```
void FBlueprintComponentDetails::OnTooltipTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit,FName VarName)
```

AST · строки 7662–7665

```
7664 Вызывает FBlueprintEditorUtils::SetBlueprintVariableMetaData(GetBlueprintObj(), VarName, NULL, TEXT("tooltip"), NewText.ToString() )
```

<a id="sym-1042448"></a>

## FBlueprintComponentDetails::OnVariableCategoryChangeEnabled

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 7667 · function

```
bool FBlueprintComponentDetails::OnVariableCategoryChangeEnabled() const
```

AST · строки 7667–7672

```
7669 Вызывает check(CachedNodePtr.IsValid())
7670 Объявляет — const FSubobjectData* Data = CachedNodePtr->GetDataSource();
7671 Возвращает !Data->IsInheritedComponent()
```

<a id="sym-1042449"></a>

## FBlueprintComponentDetails::OnGetVariableCategoryText

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 7674 · function

```
FText FBlueprintComponentDetails::OnGetVariableCategoryText() const
```

AST · строки 7674–7695

```
7676 Вызывает check(CachedNodePtr.IsValid())
7678 Объявляет — FName VarName = CachedNodePtr->GetVariableName();
7679 Если (VarName != NAME_None)
7681   Объявляет — FText Category = FBlueprintEditorUtils::GetBlueprintVariableCategory(GetBlueprintObj(), VarName, NULL);
7684   Если ( Category.EqualTo(FText::FromString(GetBlueprintObj()->GetName())) )
7686     Возвращает UEdGraphSchema_K2::VR_DefaultCategory
7688   Иначе
7690     Возвращает Category
7694 Возвращает FText()
```

<a id="sym-1042450"></a>

## FBlueprintComponentDetails::OnVariableCategoryTextCommitted

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 7697 · function

```
void FBlueprintComponentDetails::OnVariableCategoryTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit,FName VarName)
```

AST · строки 7697–7706

```
7699 Вызывает check(CachedNodePtr.IsValid())
7701 Если (InTextCommit == ETextCommit::OnEnter || InTextCommit == ETextCommit::OnUserMovedFocus)
7703   Вызывает FBlueprintEditorUtils::SetBlueprintVariableCategory(GetBlueprintObj(), CachedNodePtr->GetVariableName(), NULL, NewText)
7704   Вызывает PopulateVariableCategories()
```

<a id="sym-1042451"></a>

## FBlueprintComponentDetails::OnVariableCategorySelectionChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 7708 · function

```
void FBlueprintComponentDetails::OnVariableCategorySelectionChanged(TSharedPtr<FText> ProposedSelection,ESelectInfo::Type)
```

AST · строки 7708–7724

```
7710 Вызывает check(CachedNodePtr.IsValid())
7712 Объявляет — FName VarName = CachedNodePtr->GetVariableName();
7713 Если (ProposedSelection.IsValid() && VarName != NAME_None)
7715   Объявляет — FText NewCategory = *ProposedSelection.Get();
7716   Вызывает FBlueprintEditorUtils::SetBlueprintVariableCategory(GetBlueprintObj(), VarName, NULL, NewCategory)
7718   Вызывает check(VariableCategoryListView.IsValid())
7719   Вызывает check(VariableCategoryComboButton.IsValid())
7721   Вызывает VariableCategoryListView->ClearSelection()
7722   Вызывает VariableCategoryComboButton->SetIsOpen(false)
```

<a id="sym-1042452"></a>

## FBlueprintComponentDetails::MakeVariableCategoryViewWidget

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 7726 · function

```
TSharedRef<ITableRow> FBlueprintComponentDetails::MakeVariableCategoryViewWidget(TSharedPtr<FText> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 7726–7733

```
7728 Возвращает SNew(STableRow<TSharedPtr<FString>>, OwnerTable) [ SNew(STextBlock) .Text(*Item.Get()) ]
```

<a id="sym-1042453"></a>

## FBlueprintComponentDetails::PopulateVariableCategories

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 7735 · function

```
void FBlueprintComponentDetails::PopulateVariableCategories()
```

AST · строки 7735–7786

```
7737 Объявляет — auto IsNewCategorySource = [this](const FText& NewCategory) { return !VariableCategorySource.ContainsByPredicate([&NewCategory](const TSharedPtr<FText>& ExistingCategory) { return ExistingCategory->ToString().Equals(NewCategory.ToString(), ESearchCase::CaseSensitive); }); };
7745 Объявляет — UBlueprint* BlueprintObj = GetBlueprintObj();
7747 Вызывает check(BlueprintObj)
7748 Вызывает check(BlueprintObj->SkeletonGeneratedClass)
7750 Объявляет — TSet<FName> VisibleVariables;
7751 Цикл — for (TFieldIterator<FProperty> PropertyIt(BlueprintObj->SkeletonGeneratedClass, EFieldIteratorFlags::IncludeSuper); PropertyIt; ++PropertyIt)
7753   Объявляет — FProperty* Property = *PropertyIt;
7755   Если ((!Property->HasAnyPropertyFlags(CPF_Parm) && Property->HasAllPropertyFlags(CPF_BlueprintVisible)))
7757     Вызывает VisibleVariables.Add(Property->GetFName())
7761 Вызывает FBlueprintEditorUtils::GetSCSVariableNameList(BlueprintObj, VisibleVariables)
7763 Вызывает VariableCategorySource.Reset()
7764 Вызывает VariableCategorySource.Add(MakeShared<FText>(UEdGraphSchema_K2::VR_DefaultCategory))
7765 Перебор — for (const FName& VariableName : VisibleVariables)
7767   Объявляет — FText Category = FBlueprintEditorUtils::GetBlueprintVariableCategory(BlueprintObj, VariableName, nullptr);
7768   Если (!Category.IsEmpty() && !Category.EqualTo(FText::FromString(BlueprintObj->GetName())))
7770     Если (IsNewCategorySource(Category))
7772       Вызывает VariableCategorySource.Add(MakeShared<FText>(Category))
7778 Вызывает VariableCategorySource.Sort([](const TSharedPtr <FText> &LHS, const TSharedPtr <FText> &RHS) { if (LHS.IsValid() && RHS.IsValid()) { return (LHS->EqualTo(UEdGraphSchema_K2::VR_DefaultCategory) || LHS->CompareToCaseIgnored(*RHS) <= 0); } return false; })
```

<a id="sym-1042454"></a>

## FBlueprintComponentDetails::PopulateVariableCategories::__anon967bf1261002

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 7738 · function

```
FBlueprintComponentDetails::PopulateVariableCategories::__anon967bf1261002(const FText& NewCategory)
```

Лямбда AST · строки 7738–7743

```
7737 Захват лямбды — [this]
7739 Возвращает !VariableCategorySource.ContainsByPredicate([&NewCategory](const TSharedPtr<FText>& ExistingCategory) { return ExistingCategory->ToString().Equals(NewCategory.ToString(), ESearchCase::CaseSensitive); })
```

<a id="sym-1042455"></a>

## FBlueprintComponentDetails::PopulateVariableCategories::__anon967bf1261002::__anon967bf1261102

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 7740 · function

```
FBlueprintComponentDetails::PopulateVariableCategories::__anon967bf1261002::__anon967bf1261102(const TSharedPtr<FText>& ExistingCategory)
```

Лямбда AST · строки 7740–7742

```
7739 Захват лямбды — [&NewCategory]
7741 Возвращает ExistingCategory->ToString().Equals(NewCategory.ToString(), ESearchCase::CaseSensitive)
```

<a id="sym-1042456"></a>

## FBlueprintComponentDetails::PopulateVariableCategories::__anon967bf1261202

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 7779 · function

```
FBlueprintComponentDetails::PopulateVariableCategories::__anon967bf1261202(const TSharedPtr <FText> &LHS, const TSharedPtr <FText> &RHS)
```

Лямбда AST · строки 7779–7785

```
7778 Захват лямбды — []
7780 Если (LHS.IsValid() && RHS.IsValid())
7782   Возвращает (LHS->EqualTo(UEdGraphSchema_K2::VR_DefaultCategory) || LHS->CompareToCaseIgnored(*RHS) <= 0)
7784 Возвращает false
```

<a id="sym-1042457"></a>

## FBlueprintComponentDetails::GetSelectedEntryClass

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 7788 · function

```
const UClass * FBlueprintComponentDetails::GetSelectedEntryClass() const
```

AST · строки 7788–7813

```
7790 Вызывает check(CachedNodePtr.IsValid())
7792 Если (const UActorComponent* ComponentTemplate = CachedNodePtr->GetComponentTemplate())
7794   Объявляет — UBlueprint* BlueprintObj = GetBlueprintObj();
7795   Вызывает check(BlueprintObj)
7797   Тело цикла — do
7799     Если (const FBPComponentClassOverride* Override = BlueprintObj->ComponentClassOverrides.FindByKey(ComponentTemplate->GetFName()))
7801       Возвращает Override->ComponentClass
7804     Записывает в BlueprintObj значение UBlueprint::GetBlueprintFromClass(Cast<UBlueprintGeneratedClass>(BlueprintObj->ParentClass))
7797   Условие продолжения — (BlueprintObj)
7808   Возвращает ComponentTemplate->GetClass()
7811 Возвращает nullptr
```

<a id="sym-1042458"></a>

## FBlueprintComponentDetails::HandleNewEntryClassSelected

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 7815 · function

```
void FBlueprintComponentDetails::HandleNewEntryClassSelected(const UClass * NewEntryClass) const
```

AST · строки 7815–7831

```
7817 Объявляет — const UClass* PreviousClass = GetSelectedEntryClass();
7819 Если (PreviousClass != NewEntryClass)
7821   Вызывает check(CachedNodePtr.IsValid())
7823   Если (const UActorComponent* ComponentTemplate = CachedNodePtr->GetComponentTemplate())
7825     Если (USubobjectDataSubsystem* System = USubobjectDataSubsystem::Get())
7827       Вызывает System->ChangeSubobjectClass(CachedNodePtr->GetDataHandle(), NewEntryClass)
```

<a id="sym-1042459"></a>

## FBlueprintComponentDetails::GetSocketName

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 7834 · function

```
FText FBlueprintComponentDetails::GetSocketName() const
```

AST · строки 7834–7842

```
7836 Вызывает check(CachedNodePtr.IsValid())
7837 Если (FSubobjectData* Data = CachedNodePtr->GetDataSource())
7839   Возвращает Data->GetSocketName()
7841 Возвращает FText::GetEmpty()
```

<a id="sym-1042460"></a>

## FBlueprintComponentDetails::CanChangeSocket

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 7844 · function

```
bool FBlueprintComponentDetails::CanChangeSocket() const
```

AST · строки 7844–7853

```
7846 Вызывает check(CachedNodePtr.IsValid())
7848 Если (FSubobjectData* Data = CachedNodePtr->GetDataSource())
7850   Возвращает !Data->IsInheritedComponent()
7852 Возвращает true
```

<a id="sym-1042461"></a>

## FBlueprintComponentDetails::OnBrowseSocket

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 7855 · function

```
void FBlueprintComponentDetails::OnBrowseSocket()
```

AST · строки 7855–7887

```
7857 Вызывает check(CachedNodePtr.IsValid())
7858 Объявляет — FSubobjectData* Data = CachedNodePtr->GetDataSource();
7859 Если (Data && Data->HasValidSocket())
7861   Объявляет — TSharedPtr<SSubobjectEditor> Editor = BlueprintEditorPtr.Pin()->GetSubobjectEditor();
7862   Вызывает check(Editor.IsValid())
7864   Объявляет — FSubobjectEditorTreeNodePtrType ParentFNode = CachedNodePtr->GetParent();
7865   Объявляет — FSubobjectData* ParentData = ParentFNode.IsValid() ? ParentFNode->GetDataSource() : nullptr;
7866   Если (ParentData)
7869     Если (USceneComponent* ParentSceneComponent = const_cast<USceneComponent*>(ParentData->GetObjectForBlueprint<USceneComponent>(Editor->GetBlueprint())))
7871       Если (ParentSceneComponent->HasAnySockets())
7874         Вызывает FSlateApplication::Get().PushMenu( BlueprintEditorPtr.Pin()->GetToolkitHost()->GetParentWidget(), FWidgetPath(), SNew(SSocketChooserPopup) .SceneComponent( ParentSceneComponent ) .OnSocketChosen( this, &FBlueprintComponentDetails::OnSocketSelection ), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect( FPopupTransitionEffect::TypeInPopup ) )
```

<a id="sym-1042462"></a>

## FBlueprintComponentDetails::OnClearSocket

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 7889 · function

```
void FBlueprintComponentDetails::OnClearSocket()
```

AST · строки 7889–7899

```
7891 Вызывает check(CachedNodePtr.IsValid())
7892 Объявляет — FSubobjectData* Data = CachedNodePtr->GetDataSource();
7894 Если (Data && Data->HasValidSocket())
7896   Вызывает Data->SetupAttachment(NAME_None)
7897   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprintObj())
```

<a id="sym-1042463"></a>

## FBlueprintComponentDetails::OnSocketSelection

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 7901 · function

```
void FBlueprintComponentDetails::OnSocketSelection(FName SocketName)
```

AST · строки 7901–7912

```
7903 Вызывает check(CachedNodePtr.IsValid())
7905 Объявляет — FSubobjectData* Data = CachedNodePtr->GetDataSource();
7906 Если (Data && Data->HasValidSocket())
7909   Вызывает Data->SetSocketName(SocketName)
7910   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprintObj())
```

<a id="sym-1042464"></a>

## FBlueprintGraphNodeDetails::CustomizeDetails

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 7915 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FBlueprintGraphNodeDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 7915–7998

```
7917 Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects;
7918 Вызывает DetailLayout.GetObjectsBeingCustomized(SelectedObjects)
7919 Если ( SelectedObjects.Num() == 1 )
7921   Если (SelectedObjects[0].IsValid() && SelectedObjects[0]->IsA<UEdGraphNode>())
7923     Записывает в GraphNodePtr значение Cast<UEdGraphNode>(SelectedObjects[0].Get())
7927 Если (!GraphNodePtr.IsValid() || !GraphNodePtr.Get()->GetCanRenameNode())
7929   Завершает вызов без значения
7932 Объявляет — IDetailCategoryBuilder& Category = DetailLayout.EditCategory("GraphNodeDetail", LOCTEXT("GraphNodeDetailsCategory", "Graph Node"), ECategoryPriority::Important);
7933 Объявляет — const FSlateFontInfo DetailFontInfo = IDetailLayoutBuilder::GetDetailFont();
7934 Объявляет — FText RowHeader;
7935 Объявляет — FText NameContent;
7937 Если ( GraphNodePtr->IsA( UEdGraphNode_Comment::StaticClass() ))
7939   Записывает в RowHeader значение LOCTEXT("GraphNodeDetail_CommentRowTitle", "Comment")
7940   Записывает в NameContent значение LOCTEXT("GraphNodeDetail_CommentContentTitle", "Comment Text")
7942 Иначе
7944   Записывает в RowHeader значение LOCTEXT("GraphNodeDetail_NodeRowTitle", "Node Title")
7945   Записывает в NameContent значение LOCTEXT("GraphNodeDetail_ContentTitle", "Name")
7948 Объявляет — bool bNameAllowsMultiLine = false;
7949 Если ( GraphNodePtr.IsValid() && GraphNodePtr.Get()->IsA<UEdGraphNode_Comment>() )
7951   Записывает в bNameAllowsMultiLine значение true
7954 Объявляет — TSharedPtr<SWidget> EditNameWidget;
7955 Объявляет — float WidgetMinDesiredWidth = BlueprintDocumentationDetailDefs::DetailsTitleMinWidth;
7956 Объявляет — float WidgetMaxDesiredWidth = BlueprintDocumentationDetailDefs::DetailsTitleMaxWidth;
7957 Если ( bNameAllowsMultiLine )
7959   Вызывает SAssignNew(MultiLineNameEditableTextBox, SMultiLineEditableTextBox) .Text(this, &FBlueprintGraphNodeDetails::OnGetName) .OnTextChanged(this, &FBlueprintGraphNodeDetails::OnNameChanged) .OnTextCommitted(this, &FBlueprintGraphNodeDetails::OnNameCommitted) .ClearKeyboardFocusOnCommit(true) .ModiferKeyForNewLine(EModifierKey::Shift) .RevertTextOnEscape(true) .SelectAllTextWhenFocused(true) .IsReadOnly(this, &FBlueprintGraphNodeDetails::IsNameReadOnly) .Font(DetailFontInfo) .WrapTextAt(WidgetMaxDesiredWidth - BlueprintDocumentationDetailDefs::DetailsTitleWrapPadding)
7971   Записывает в EditNameWidget значение MultiLineNameEditableTextBox
7973 Иначе
7975   Вызывает SAssignNew(NameEditableTextBox, SEditableTextBox) .Text(this, &FBlueprintGraphNodeDetails::OnGetName) .OnTextChanged(this, &FBlueprintGraphNodeDetails::OnNameChanged) .OnTextCommitted(this, &FBlueprintGraphNodeDetails::OnNameCommitted) .Font(DetailFontInfo)
7981   Записывает в EditNameWidget значение NameEditableTextBox
7982   Записывает в WidgetMaxDesiredWidth значение WidgetMinDesiredWidth
7985 Операция — Category.AddCustomRow( RowHeader ) .NameContent() [ SNew(STextBlock) .Text( NameContent ) .Font(DetailFontInfo) ] .ValueContent() .MinDesiredWidth(WidgetMinDesiredWidth) .MaxDesiredWidth(WidgetMaxDesiredWidth) [ EditNameWidget.ToSharedRef() ]
```

<a id="sym-1042465"></a>

## FBlueprintGraphNodeDetails::SetNameError

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 8001 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void FBlueprintGraphNodeDetails::SetNameError(const FText & Error)
```

AST · строки 8001–8011

```
8003 Если ( NameEditableTextBox.IsValid() )
8005   Вызывает NameEditableTextBox->SetError( Error )
8007 Если ( MultiLineNameEditableTextBox.IsValid() )
8009   Вызывает MultiLineNameEditableTextBox->SetError( Error )
```

<a id="sym-1042466"></a>

## FBlueprintGraphNodeDetails::IsNameReadOnly

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 8013 · function

```
bool FBlueprintGraphNodeDetails::IsNameReadOnly() const
```

AST · строки 8013–8021

```
8015 Объявляет — bool bReadOnly = true;
8016 Если (GraphNodePtr.IsValid())
8018   Записывает в bReadOnly значение !GraphNodePtr->bCanRenameNode
8020 Возвращает bReadOnly
```

<a id="sym-1042467"></a>

## FBlueprintGraphNodeDetails::OnGetName

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 8023 · function

```
FText FBlueprintGraphNodeDetails::OnGetName() const
```

AST · строки 8023–8031

```
8025 Объявляет — FText Name;
8026 Если (GraphNodePtr.IsValid())
8028   Записывает в Name значение GraphNodePtr->GetNodeTitle( ENodeTitleType::EditableTitle )
8030 Возвращает Name
```

<a id="sym-1042468"></a>

## FGraphNodeNameValidatorHelper::Validate

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 8035 · function

```
EValidatorResult FGraphNodeNameValidatorHelper::Validate(TWeakObjectPtr<UEdGraphNode> GraphNodePtr,TWeakPtr<FBlueprintEditor> BlueprintEditorPtr,const FString & NewName)
```

AST · строки 8035–8045

```
8037 Вызывает check(GraphNodePtr.IsValid() && BlueprintEditorPtr.IsValid())
8038 Объявляет — TSharedPtr<INameValidatorInterface> NameValidator = GraphNodePtr->MakeNameValidator();
8039 Если (!NameValidator.IsValid())
8041   Объявляет — const FName NodeName(*GraphNodePtr->GetNodeTitle(ENodeTitleType::EditableTitle).ToString());
8042   Записывает в NameValidator значение MakeShareable(new FKismetNameValidator(BlueprintEditorPtr.Pin()->GetBlueprintObj(), NodeName))
8044 Возвращает NameValidator->IsValid(NewName)
```

<a id="sym-1042469"></a>

## FBlueprintGraphNodeDetails::OnNameChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 8048 · function

```
void FBlueprintGraphNodeDetails::OnNameChanged(const FText & InNewText)
```

AST · строки 8048–8070

```
8050 Если ( GraphNodePtr.IsValid() && BlueprintEditorPtr.IsValid() )
8052   Объявляет — const EValidatorResult ValidatorResult = FGraphNodeNameValidatorHelper::Validate(GraphNodePtr, BlueprintEditorPtr, InNewText.ToString());
8053   Если (ValidatorResult == EValidatorResult::AlreadyInUse)
8055     Вызывает SetNameError(FText::Format(LOCTEXT("RenameFailed_InUse", "{0} is in use by another variable or function!"), InNewText))
8057   Иначе
8057     Если (ValidatorResult == EValidatorResult::EmptyName)
8059       Вызывает SetNameError(LOCTEXT("RenameFailed_LeftBlank", "Names cannot be left blank!"))
8061     Иначе
8061       Если (ValidatorResult == EValidatorResult::TooLong)
8063         Вызывает SetNameError(FText::Format( LOCTEXT("RenameFailed_NameTooLong", "Names must have fewer than {0} characters!"), FText::AsNumber( FKismetNameValidator::GetMaximumNameLength())))
8065       Иначе
8067         Вызывает SetNameError(FText::GetEmpty())
```

<a id="sym-1042470"></a>

## FBlueprintGraphNodeDetails::OnNameCommitted

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 8072 · function

```
void FBlueprintGraphNodeDetails::OnNameCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

AST · строки 8072–8081

```
8074 Если (BlueprintEditorPtr.IsValid() && GraphNodePtr.IsValid())
8076   Если (FGraphNodeNameValidatorHelper::Validate(GraphNodePtr, BlueprintEditorPtr, InNewText.ToString()) == EValidatorResult::Ok)
8078     Вызывает BlueprintEditorPtr.Pin()->OnNodeTitleCommitted(InNewText, InTextCommit, GraphNodePtr.Get())
```

<a id="sym-1042471"></a>

## FBlueprintGraphNodeDetails::GetBlueprintObj

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 8083 · function

```
UBlueprint * FBlueprintGraphNodeDetails::GetBlueprintObj() const
```

AST · строки 8083–8091

```
8085 Если (BlueprintEditorPtr.IsValid())
8087   Возвращает BlueprintEditorPtr.Pin()->GetBlueprintObj()
8090 Возвращает NULL
```

<a id="sym-1042472"></a>

## FChildActorComponentDetails::MakeInstance

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 8093 · function

```
TSharedRef<IDetailCustomization> FChildActorComponentDetails::MakeInstance(TWeakPtr<FBlueprintEditor> BlueprintEditorPtrIn)
```

AST · строки 8093–8096

```
8095 Возвращает MakeShareable(new FChildActorComponentDetails(BlueprintEditorPtrIn))
```

<a id="sym-1042473"></a>

## FChildActorComponentDetails::FChildActorComponentDetails

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 8098 · function

```
FChildActorComponentDetails::FChildActorComponentDetails(TWeakPtr<FBlueprintEditor> BlueprintEditorPtrIn)
```

AST · строки 8098–8101

```
8099 Инициализирует — : BlueprintEditorPtr(BlueprintEditorPtrIn)
8100 Пустое тело функции.
```

<a id="sym-1042474"></a>

## FChildActorComponentDetails::CustomizeDetails

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 8103 · function

```
void FChildActorComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 8103–8167

```
8105 Объявляет — TSharedPtr<IPropertyHandle> ActorClassProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UChildActorComponent, ChildActorClass));
8106 Если (ActorClassProperty->IsValidHandle())
8108   Если (BlueprintEditorPtr.IsValid())
8110     Если (UBlueprint* Blueprint = BlueprintEditorPtr.Pin()->GetBlueprintObj())
8112       Объявляет — static FText RestrictReason = LOCTEXT("NoSelfChildActors", "Cannot append a child-actor of this blueprint type (could cause infinite recursion).");
8113       Объявляет — TSharedPtr<FPropertyRestriction> ClassRestriction = MakeShareable(new FPropertyRestriction(RestrictReason));
8115       Если (Blueprint->GeneratedClass)
8117         Вызывает ClassRestriction->AddDisabledValue(Blueprint->GeneratedClass->GetPathName())
8120       Вызывает ActorClassProperty->AddRestriction(ClassRestriction.ToSharedRef())
8124   Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
8125   Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
8127   Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(TEXT("ChildActorComponent"));
8130   Вызывает CategoryBuilder.AddProperty(GET_MEMBER_NAME_CHECKED(UChildActorComponent, ChildActorClass))
8136   Объявляет — bool bHideChildActorTemplateProperty = false;
8137   Перебор — for (const TWeakObjectPtr<UObject>& ObjectBeingCustomized : ObjectsBeingCustomized)
8139     Если (UChildActorComponent* CAC = Cast<UChildActorComponent>(ObjectBeingCustomized.Get()))
8141       Если (CAC->ChildActorTemplate)
8143         Если (FChildActorComponentEditorUtils::ShouldShowChildActorNodeInTreeView(CAC))
8146           Записывает в bHideChildActorTemplateProperty значение true
8149       Иначе
8152         Записывает в bHideChildActorTemplateProperty значение true
8157     Если (bHideChildActorTemplateProperty)
8159       Выходит из ближайшего цикла или switch — break;
8164   Вызывает CategoryBuilder.AddProperty(GET_MEMBER_NAME_CHECKED(UChildActorComponent, ChildActorTemplate)) .Visibility(bHideChildActorTemplateProperty ? EVisibility::Hidden : EVisibility::Visible)
```

<a id="sym-1042475"></a>

## FBlueprintDocumentationDetails::CustomizeDetails

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 8169 · function

```
void FBlueprintDocumentationDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 8169–8237

```
8171 Вызывает check( BlueprintEditorPtr.IsValid() )
8173 Записывает в DocumentationNodePtr значение EdGraphSelectionAsDocumentNode()
8175 Если ( DocumentationNodePtr.IsValid() )
8178   Записывает в DocumentationLink значение DocumentationNodePtr->GetDocumentationLink()
8179   Записывает в DocumentationExcerpt значение DocumentationNodePtr->GetDocumentationExcerptName()
8181   Объявляет — IDetailCategoryBuilder& DocumentationCategory = DetailLayout.EditCategory("Documentation", LOCTEXT("DocumentationDetailsCategory", "Documentation"), ECategoryPriority::Default);
8183   Операция — DocumentationCategory.AddCustomRow( LOCTEXT( "DocumentationLinkLabel", "Documentation Link" )) .NameContent() .HAlign( HAlign_Fill ) [ SNew( STextBlock ) .Text( LOCTEXT( "FBlueprintDocumentationDetails_Link", "Link" ) ) .ToolTipText( LOCTEXT( "FBlueprintDocumentationDetails_LinkPathTooltip", "The documentation content path" )) .Font( IDetailLayoutBuilder::GetDetailFont() ) ] .ValueContent() .HAlign( HAlign_Left ) .MinDesiredWidth( BlueprintDocumentationDetailDefs::DetailsTitleMinWidth ) .MaxDesiredWidth( BlueprintDocumentationDetailDefs::DetailsTitleMaxWidth ) [ SNew( SEditableTextBox ) .Padding( FMargin( 4.f, 2.f )) .Text( this, &FBlueprintDocumentationDetails::OnGetDocumentationLink ) .ToolTipText( LOCTEXT( "FBlueprintDocumentationDetails_LinkTooltip", "The path of the documentation content relative to /Engine/Documentation/Source" )) .OnTextCommitted( this, &FBlueprintDocumentationDetails::OnDocumentationLinkCommitted ) .Font( IDetailLayoutBuilder::GetDetailFont() ) ]
8205   Операция — DocumentationCategory.AddCustomRow( LOCTEXT( "DocumentationExcerptsLabel", "Documentation Excerpts" )) .NameContent() .HAlign( HAlign_Left ) [ SNew( STextBlock ) .Text( LOCTEXT( "FBlueprintDocumentationDetails_Excerpt", "Excerpt" ) ) .ToolTipText( LOCTEXT( "FBlueprintDocumentationDetails_ExcerptTooltip", "The current documentation excerpt" )) .Font( IDetailLayoutBuilder::GetDetailFont() ) ] .ValueContent() .HAlign( HAlign_Left ) .MinDesiredWidth( BlueprintDocumentationDetailDefs::DetailsTitleMinWidth ) .MaxDesiredWidth( BlueprintDocumentationDetailDefs::DetailsTitleMaxWidth ) [ SAssignNew( ExcerptComboButton, SComboButton ) .ContentPadding( 2.f ) .IsEnabled( this, &FBlueprintDocumentationDetails::OnExcerptChangeEnabled ) .ButtonContent() [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush( "NoBorder" )) .Padding( FMargin( 0, 0, 5, 0 )) [ SNew( STextBlock ) .Text( this, &FBlueprintDocumentationDetails::OnGetDocumentationExcerpt ) .ToolTipText( LOCTEXT( "FBlueprintDocumentationDetails_ExcerptComboTooltip", "Select Excerpt" )) .Font( IDetailLayoutBuilder::GetDetailFont() ) ] ] .OnGetMenuContent( this, &FBlueprintDocumentationDetails::GenerateExcerptList ) ]
```

<a id="sym-1042476"></a>

## FBlueprintDocumentationDetails::EdGraphSelectionAsDocumentNode

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 8239 · function

```
TWeakObjectPtr<UEdGraphNode_Documentation> FBlueprintDocumentationDetails::EdGraphSelectionAsDocumentNode()
```

AST · строки 8239–8259

```
8241 Вызывает DocumentationNodePtr.Reset()
8243 Если ( BlueprintEditorPtr.IsValid() )
8246   Если ( BlueprintEditorPtr.Pin()->GetNumberOfSelectedNodes() == 1 )
8248     Объявляет — FGraphPanelSelectionSet Objects = BlueprintEditorPtr.Pin()->GetSelectedNodes();
8249     Объявляет — FGraphPanelSelectionSet::TIterator Iter( Objects );
8250     Объявляет — UObject* Object = *Iter;
8252     Если ( Object && Object->IsA<UEdGraphNode_Documentation>() )
8254       Записывает в DocumentationNodePtr значение Cast<UEdGraphNode_Documentation>( Object )
8258 Возвращает DocumentationNodePtr
```

<a id="sym-1042477"></a>

## FBlueprintDocumentationDetails::OnGetDocumentationLink

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 8261 · function

```
FText FBlueprintDocumentationDetails::OnGetDocumentationLink() const
```

Возвращает результат FText::FromString с аргументами  DocumentationLink . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8261–8264

```
8263 Возвращает FText::FromString( DocumentationLink )
```

<a id="sym-1042478"></a>

## FBlueprintDocumentationDetails::OnGetDocumentationExcerpt

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 8266 · function

```
FText FBlueprintDocumentationDetails::OnGetDocumentationExcerpt() const
```

Возвращает результат FText::FromString с аргументами  DocumentationExcerpt . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8266–8269

```
8268 Возвращает FText::FromString( DocumentationExcerpt )
```

<a id="sym-1042479"></a>

## FBlueprintDocumentationDetails::OnExcerptChangeEnabled

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 8271 · function

```
bool FBlueprintDocumentationDetails::OnExcerptChangeEnabled() const
```

AST · строки 8271–8274

```
8273 Возвращает IDocumentation::Get()->PageExists( DocumentationLink )
```

<a id="sym-1042480"></a>

## FBlueprintDocumentationDetails::OnDocumentationLinkCommitted

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 8276 · function

```
void FBlueprintDocumentationDetails::OnDocumentationLinkCommitted(const FText & InNewName,ETextCommit::Type InTextCommit)
```

AST · строки 8276–8280

```
8278 Записывает в DocumentationLink значение InNewName.ToString()
8279 Записывает в DocumentationExcerpt значение NSLOCTEXT( "FBlueprintDocumentationDetails", "ExcerptCombo_DefaultText", "Select Excerpt" ).ToString()
```

<a id="sym-1042481"></a>

## FBlueprintDocumentationDetails::MakeExcerptViewWidget

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 8282 · function

```
TSharedRef<ITableRow> FBlueprintDocumentationDetails::MakeExcerptViewWidget(TSharedPtr<FString> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 8282–8290

```
8284 Возвращает SNew( STableRow<TSharedPtr<FString>>, OwnerTable ) [ SNew( STextBlock ) .Text( FText::FromString(*Item.Get()) ) ]
```

<a id="sym-1042482"></a>

## FBlueprintDocumentationDetails::OnExcerptSelectionChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 8292 · function

```
void FBlueprintDocumentationDetails::OnExcerptSelectionChanged(TSharedPtr<FString> ProposedSelection,ESelectInfo::Type)
```

AST · строки 8292–8301

```
8294 Если ( ProposedSelection.IsValid() && DocumentationNodePtr.IsValid() )
8296   Записывает в DocumentationNodePtr->Link значение DocumentationLink
8297   Записывает в DocumentationExcerpt значение *ProposedSelection.Get()
8298   Записывает в DocumentationNodePtr->Excerpt значение DocumentationExcerpt
8299   Вызывает ExcerptComboButton->SetIsOpen( false )
```

<a id="sym-1042483"></a>

## FBlueprintDocumentationDetails::GenerateExcerptList

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.cpp, строка 8303 · function

```
TSharedRef<SWidget> FBlueprintDocumentationDetails::GenerateExcerptList()
```

AST · строки 8303–8329

```
8305 Вызывает ExcerptList.Empty()
8307 Если ( IDocumentation::Get()->PageExists( DocumentationLink ))
8309   Объявляет — TSharedPtr<IDocumentationPage> DocumentationPage = IDocumentation::Get()->GetPage( DocumentationLink, NULL );
8310   Объявляет — TArray<FExcerpt> Excerpts;
8311   Вызывает DocumentationPage->GetExcerpts( Excerpts )
8313   Перебор — for (const FExcerpt& Excerpt : Excerpts)
8315     Вызывает ExcerptList.Add( MakeShareable( new FString( Excerpt.Name )))
8319 Возвращает SNew( SHorizontalBox ) +SHorizontalBox::Slot() .Padding( 2.f ) [ SNew( SListView< TSharedPtr<FString>> ) .ListItemsSource( &ExcerptList ) .OnGenerateRow( this, &FBlueprintDocumentationDetails::MakeExcerptViewWidget ) .OnSelectionChanged( this, &FBlueprintDocumentationDetails::OnExcerptSelectionChanged ) ]
```

<a id="sym-1042484"></a>

## FBlueprintDetails::FBlueprintDetails

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 102 · function

```
FBlueprintDetails::FBlueprintDetails(TWeakPtr<SMyBlueprint> InMyBlueprint)
```

AST · строки 102–105

```
103 Инициализирует — : Blueprint(InMyBlueprint.Pin()->GetBlueprintObj())
104 Пустое тело функции.
```

<a id="sym-1042485"></a>

## FBlueprintDetails::FBlueprintDetails

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 107 · function

```
FBlueprintDetails::FBlueprintDetails(TWeakPtr<FBlueprintEditor> InBlueprintEditorPtr)
```

AST · строки 107–110

```
108 Инициализирует — : Blueprint(InBlueprintEditorPtr.Pin()->GetBlueprintObj())
109 Пустое тело функции.
```

<a id="sym-1042486"></a>

## FBlueprintDetails::GetBlueprintObj

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 114 · function

```
UBlueprint * FBlueprintDetails::GetBlueprintObj() const
```

Возвращает результат Blueprint.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–114

```
114 Возвращает Blueprint.Get()
```

<a id="sym-1042487"></a>

## FBlueprintDetails::AddEventsCategory

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 124 · prototype

```
void FBlueprintDetails::AddEventsCategory(IDetailLayoutBuilder & DetailBuilder,FName PropertyName,UClass * ComponentClass)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042154)

Комментарий исходника

```
Adds any FMulticastDelegateProperties on the given details builder with either
a green "+" symbol to create a bound node, or a "view" option if it already exists.

@param DetailBuilder		Details builder to add the events to
@param PropertyName		Name of the selected property
@param ComponentClass		The class to find any Multicast delegate properties on
```

<a id="sym-1042488"></a>

## FBlueprintDetails::HandleAddOrViewEventForVariable

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 126 · prototype

```
FReply FBlueprintDetails::HandleAddOrViewEventForVariable(const FName EventName,FName PropertyName,TWeakObjectPtr<UClass> PropertyClass)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042155)

<a id="sym-1042489"></a>

## FBlueprintDetails::HandleAddOrViewIndexForButton

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 127 · prototype

```
int32 FBlueprintDetails::HandleAddOrViewIndexForButton(const FName EventName,FName PropertyName) const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042156)

<a id="sym-1042490"></a>

## FBlueprintVarActionDetails::MakeInstance

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 139 · function

```
TSharedRef<class IDetailCustomization> FBlueprintVarActionDetails::MakeInstance(TWeakPtr<SMyBlueprint> InMyBlueprint)
```

AST · строки 139–142

```
141 Возвращает MakeShareable(new FBlueprintVarActionDetails(InMyBlueprint))
```

<a id="sym-1042491"></a>

## FBlueprintVarActionDetails::FBlueprintVarActionDetails

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 144 · function

```
FBlueprintVarActionDetails::FBlueprintVarActionDetails(TWeakPtr<SMyBlueprint> InMyBlueprint)
```

AST · строки 144–149

```
145 Инициализирует — : FBlueprintDetails(InMyBlueprint) , MyBlueprint(InMyBlueprint) , bIsVarNameInvalid(false)
148 Пустое тело функции.
```

<a id="sym-1042492"></a>

## FBlueprintVarActionDetails::~FBlueprintVarActionDetails

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 151 · prototype

```
FBlueprintVarActionDetails::~FBlueprintVarActionDetails()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042157)

<a id="sym-1042493"></a>

## FBlueprintVarActionDetails::CustomizeDetails

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 154 · prototype

```
void FBlueprintVarActionDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1042494"></a>

## FBlueprintVarActionDetails::PopulateCategories

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 156 · prototype

```
void FBlueprintVarActionDetails::PopulateCategories(SMyBlueprint * MyBlueprint,TArray<TSharedPtr<FText>> & CategorySource)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042178)

<a id="sym-1042495"></a>

## FBlueprintVarActionDetails::EdGraphSelectionAsVar

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 160 · prototype

```
UK2Node_Variable * FBlueprintVarActionDetails::EdGraphSelectionAsVar() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042182)

Комментарий исходника

```
Accessors passed to parent
```

<a id="sym-1042496"></a>

## FBlueprintVarActionDetails::SelectionAsProperty

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 161 · prototype

```
FProperty * FBlueprintVarActionDetails::SelectionAsProperty() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042183)

<a id="sym-1042497"></a>

## FBlueprintVarActionDetails::GetVariableName

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 162 · prototype

```
FName FBlueprintVarActionDetails::GetVariableName() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042184)

<a id="sym-1042498"></a>

## FBlueprintVarActionDetails::IsAUserVariable

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 165 · prototype

```
bool FBlueprintVarActionDetails::IsAUserVariable(FProperty * VariableProperty) const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042163)

Комментарий исходника

```
Commonly queried attributes about the schema action
```

<a id="sym-1042499"></a>

## FBlueprintVarActionDetails::IsASCSVariable

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 166 · prototype

```
bool FBlueprintVarActionDetails::IsASCSVariable(FProperty * VariableProperty) const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042164)

<a id="sym-1042500"></a>

## FBlueprintVarActionDetails::IsABlueprintVariable

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 167 · prototype

```
bool FBlueprintVarActionDetails::IsABlueprintVariable(FProperty * VariableProperty) const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042165)

<a id="sym-1042501"></a>

## FBlueprintVarActionDetails::IsALocalVariable

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 168 · prototype

```
bool FBlueprintVarActionDetails::IsALocalVariable(FProperty * VariableProperty) const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042166)

<a id="sym-1042502"></a>

## FBlueprintVarActionDetails::GetLocalVariableScope

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 169 · prototype

```
UStruct * FBlueprintVarActionDetails::GetLocalVariableScope(FProperty * VariableProperty) const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042167)

<a id="sym-1042503"></a>

## FBlueprintVarActionDetails::GetVariableNameChangeEnabled

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 172 · prototype

```
bool FBlueprintVarActionDetails::GetVariableNameChangeEnabled() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042168)

Комментарий исходника

```
Callbacks for uproperty details customization
```

<a id="sym-1042504"></a>

## FBlueprintVarActionDetails::OnGetVarName

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 173 · prototype

```
FText FBlueprintVarActionDetails::OnGetVarName() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042169)

<a id="sym-1042505"></a>

## FBlueprintVarActionDetails::OnVarNameChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 174 · prototype

```
void FBlueprintVarActionDetails::OnVarNameChanged(const FText & InNewText)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042170)

<a id="sym-1042506"></a>

## FBlueprintVarActionDetails::OnVarNameCommitted

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 175 · prototype

```
void FBlueprintVarActionDetails::OnVarNameCommitted(const FText & InNewName,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042171)

<a id="sym-1042507"></a>

## FBlueprintVarActionDetails::GetVariableTypeChangeEnabled

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 176 · prototype

```
bool FBlueprintVarActionDetails::GetVariableTypeChangeEnabled() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042172)

<a id="sym-1042508"></a>

## FBlueprintVarActionDetails::OnGetVarType

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 177 · prototype

```
FEdGraphPinType FBlueprintVarActionDetails::OnGetVarType() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042174)

<a id="sym-1042509"></a>

## FBlueprintVarActionDetails::OnVarTypeChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 178 · prototype

```
void FBlueprintVarActionDetails::OnVarTypeChanged(const FEdGraphPinType & NewPinType)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042175)

<a id="sym-1042510"></a>

## FBlueprintVarActionDetails::IsTooltipEditVisible

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 179 · prototype

```
EVisibility FBlueprintVarActionDetails::IsTooltipEditVisible() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042265)

<a id="sym-1042511"></a>

## FBlueprintVarActionDetails::OnBrowseToVarType

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 181 · prototype

```
void FBlueprintVarActionDetails::OnBrowseToVarType() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042266)

<a id="sym-1042512"></a>

## FBlueprintVarActionDetails::CanBrowseToVarType

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 182 · prototype

```
bool FBlueprintVarActionDetails::CanBrowseToVarType() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042267)

<a id="sym-1042513"></a>

## FBlueprintVarActionDetails::OnFinishedChangingVariable

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 189 · prototype

```
void FBlueprintVarActionDetails::OnFinishedChangingVariable(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042268)

Комментарий исходника

```
Callback when changing a variable property

@param InPropertyChangedEvent	Information on the property changed
```

<a id="sym-1042514"></a>

## FBlueprintVarActionDetails::OnFinishedChangingLocalVariable

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 198 · prototype

```
void FBlueprintVarActionDetails::OnFinishedChangingLocalVariable(const FPropertyChangedEvent & InPropertyChangedEvent,TSharedPtr<FStructOnScope> InStructData,TWeakObjectPtr<UK2Node_EditablePinBase> InEntryNode)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042269)

Комментарий исходника

```
Callback when changing a local variable property

@param InPropertyChangedEvent	Information on the property changed
@param InStructData				The struct data where the value of the properties are stored
@param InEntryNode				Entry node where the default values of local variables are stored
```

<a id="sym-1042515"></a>

## FBlueprintVarActionDetails::ImportNamespacesForPropertyValue

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 206 · prototype

```
void FBlueprintVarActionDetails::ImportNamespacesForPropertyValue(const FProperty * InProperty,const void * InContainer)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042270)

Комментарий исходника

```
Auto-import any namespaces associated with a variable's value into the current editor context

@param InProperty				A reference to the variable property
@param InContainer				A pointer to the data container (e.g. struct or object) where the property's value is stored
```

<a id="sym-1042516"></a>

## FBlueprintVarActionDetails::GetVariableCategoryChangeEnabled

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 209 · prototype

```
bool FBlueprintVarActionDetails::GetVariableCategoryChangeEnabled() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042173)

Комментарий исходника

```
Callback to decide if the category drop down menu should be enabled
```

<a id="sym-1042517"></a>

## FBlueprintVarActionDetails::OnGetTooltipText

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 211 · prototype

```
FText FBlueprintVarActionDetails::OnGetTooltipText() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042176)

<a id="sym-1042518"></a>

## FBlueprintVarActionDetails::OnTooltipTextCommitted

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 212 · prototype

```
void FBlueprintVarActionDetails::OnTooltipTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit,FName VarName)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042177)

<a id="sym-1042519"></a>

## FBlueprintVarActionDetails::OnGetCategoryText

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 214 · prototype

```
FText FBlueprintVarActionDetails::OnGetCategoryText() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042185)

<a id="sym-1042520"></a>

## FBlueprintVarActionDetails::OnCategoryTextCommitted

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 215 · prototype

```
void FBlueprintVarActionDetails::OnCategoryTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit,FName VarName)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042186)

<a id="sym-1042521"></a>

## FBlueprintVarActionDetails::MakeCategoryViewWidget

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 216 · prototype

```
TSharedRef<ITableRow> FBlueprintVarActionDetails::MakeCategoryViewWidget(TSharedPtr<FText> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042187)

<a id="sym-1042522"></a>

## FBlueprintVarActionDetails::OnCategorySelectionChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 217 · prototype

```
void FBlueprintVarActionDetails::OnCategorySelectionChanged(TSharedPtr<FText> ProposedSelection,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042188)

<a id="sym-1042523"></a>

## FBlueprintVarActionDetails::ShowEditableCheckboxVisibility

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 219 · prototype

```
EVisibility FBlueprintVarActionDetails::ShowEditableCheckboxVisibility() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042189)

<a id="sym-1042524"></a>

## FBlueprintVarActionDetails::OnEditableCheckboxState

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 220 · prototype

```
ECheckBoxState FBlueprintVarActionDetails::OnEditableCheckboxState() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042190)

<a id="sym-1042525"></a>

## FBlueprintVarActionDetails::OnEditableChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 221 · prototype

```
void FBlueprintVarActionDetails::OnEditableChanged(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042191)

<a id="sym-1042526"></a>

## FBlueprintVarActionDetails::ShowReadOnlyCheckboxVisibility

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 223 · prototype

```
EVisibility FBlueprintVarActionDetails::ShowReadOnlyCheckboxVisibility() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042192)

<a id="sym-1042527"></a>

## FBlueprintVarActionDetails::OnReadyOnlyCheckboxState

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 224 · prototype

```
ECheckBoxState FBlueprintVarActionDetails::OnReadyOnlyCheckboxState() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042193)

<a id="sym-1042528"></a>

## FBlueprintVarActionDetails::OnReadyOnlyChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 225 · prototype

```
void FBlueprintVarActionDetails::OnReadyOnlyChanged(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042194)

<a id="sym-1042529"></a>

## FBlueprintVarActionDetails::GetVariableUnitsVisibility

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 227 · prototype

```
EVisibility FBlueprintVarActionDetails::GetVariableUnitsVisibility() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042195)

<a id="sym-1042530"></a>

## FBlueprintVarActionDetails::GetVariableUnits

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 228 · prototype

```
TSharedPtr<FString> FBlueprintVarActionDetails::GetVariableUnits() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042196)

<a id="sym-1042531"></a>

## FBlueprintVarActionDetails::OnVariableUnitsChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 229 · prototype

```
void FBlueprintVarActionDetails::OnVariableUnitsChanged(TSharedPtr<FString> ItemSelected,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042197)

<a id="sym-1042532"></a>

## FBlueprintVarActionDetails::OnFieldNotifyCheckboxState

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 231 · prototype

```
ECheckBoxState FBlueprintVarActionDetails::OnFieldNotifyCheckboxState() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042198)

<a id="sym-1042533"></a>

## FBlueprintVarActionDetails::OnFieldNotifyChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 232 · prototype

```
void FBlueprintVarActionDetails::OnFieldNotifyChanged(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042199)

<a id="sym-1042534"></a>

## FBlueprintVarActionDetails::GetFieldNotifyCheckboxListVisibility

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 233 · prototype

```
EVisibility FBlueprintVarActionDetails::GetFieldNotifyCheckboxListVisibility() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042200)

<a id="sym-1042535"></a>

## FBlueprintVarActionDetails::OnCreateWidgetCheckboxState

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 235 · prototype

```
ECheckBoxState FBlueprintVarActionDetails::OnCreateWidgetCheckboxState() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042201)

<a id="sym-1042536"></a>

## FBlueprintVarActionDetails::OnCreateWidgetChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 236 · prototype

```
void FBlueprintVarActionDetails::OnCreateWidgetChanged(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042202)

<a id="sym-1042537"></a>

## FBlueprintVarActionDetails::Show3DWidgetVisibility

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 237 · prototype

```
EVisibility FBlueprintVarActionDetails::Show3DWidgetVisibility() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042203)

<a id="sym-1042538"></a>

## FBlueprintVarActionDetails::Is3DWidgetEnabled

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 238 · prototype

```
bool FBlueprintVarActionDetails::Is3DWidgetEnabled()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042204)

<a id="sym-1042539"></a>

## FBlueprintVarActionDetails::OnGetExposedToSpawnCheckboxState

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 240 · prototype

```
ECheckBoxState FBlueprintVarActionDetails::OnGetExposedToSpawnCheckboxState() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042205)

<a id="sym-1042540"></a>

## FBlueprintVarActionDetails::OnExposedToSpawnChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 241 · prototype

```
void FBlueprintVarActionDetails::OnExposedToSpawnChanged(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042206)

<a id="sym-1042541"></a>

## FBlueprintVarActionDetails::ExposeOnSpawnVisibility

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 242 · prototype

```
EVisibility FBlueprintVarActionDetails::ExposeOnSpawnVisibility() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042207)

<a id="sym-1042542"></a>

## FBlueprintVarActionDetails::OnGetPrivateCheckboxState

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 244 · prototype

```
ECheckBoxState FBlueprintVarActionDetails::OnGetPrivateCheckboxState() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042208)

<a id="sym-1042543"></a>

## FBlueprintVarActionDetails::OnPrivateChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 245 · prototype

```
void FBlueprintVarActionDetails::OnPrivateChanged(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042209)

<a id="sym-1042544"></a>

## FBlueprintVarActionDetails::ExposePrivateVisibility

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 246 · prototype

```
EVisibility FBlueprintVarActionDetails::ExposePrivateVisibility() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042210)

<a id="sym-1042545"></a>

## FBlueprintVarActionDetails::OnGetExposedToCinematicsCheckboxState

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 248 · prototype

```
ECheckBoxState FBlueprintVarActionDetails::OnGetExposedToCinematicsCheckboxState() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042211)

<a id="sym-1042546"></a>

## FBlueprintVarActionDetails::OnExposedToCinematicsChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 249 · prototype

```
void FBlueprintVarActionDetails::OnExposedToCinematicsChanged(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042212)

<a id="sym-1042547"></a>

## FBlueprintVarActionDetails::ExposeToCinematicsVisibility

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 250 · prototype

```
EVisibility FBlueprintVarActionDetails::ExposeToCinematicsVisibility() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042213)

<a id="sym-1042548"></a>

## FBlueprintVarActionDetails::OnGetConfigVariableCheckboxState

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 252 · prototype

```
ECheckBoxState FBlueprintVarActionDetails::OnGetConfigVariableCheckboxState() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042219)

<a id="sym-1042549"></a>

## FBlueprintVarActionDetails::OnSetConfigVariableState

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 253 · prototype

```
void FBlueprintVarActionDetails::OnSetConfigVariableState(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042220)

<a id="sym-1042550"></a>

## FBlueprintVarActionDetails::ExposeConfigVisibility

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 254 · prototype

```
EVisibility FBlueprintVarActionDetails::ExposeConfigVisibility() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042221)

<a id="sym-1042551"></a>

## FBlueprintVarActionDetails::IsConfigCheckBoxEnabled

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 255 · prototype

```
bool FBlueprintVarActionDetails::IsConfigCheckBoxEnabled() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042222)

<a id="sym-1042552"></a>

## FBlueprintVarActionDetails::OnGetMetaKeyValue

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 257 · prototype

```
FText FBlueprintVarActionDetails::OnGetMetaKeyValue(FName Key) const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042223)

<a id="sym-1042553"></a>

## FBlueprintVarActionDetails::OnMetaKeyValueChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 258 · prototype

```
void FBlueprintVarActionDetails::OnMetaKeyValueChanged(const FText & NewMinValue,ETextCommit::Type CommitInfo,FName Key)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042224)

<a id="sym-1042554"></a>

## FBlueprintVarActionDetails::RangeVisibility

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 259 · prototype

```
EVisibility FBlueprintVarActionDetails::RangeVisibility() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042225)

<a id="sym-1042555"></a>

## FBlueprintVarActionDetails::OnBitmaskCheckboxState

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 261 · prototype

```
ECheckBoxState FBlueprintVarActionDetails::OnBitmaskCheckboxState() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042227)

<a id="sym-1042556"></a>

## FBlueprintVarActionDetails::BitmaskVisibility

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 262 · prototype

```
EVisibility FBlueprintVarActionDetails::BitmaskVisibility() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042226)

<a id="sym-1042557"></a>

## FBlueprintVarActionDetails::OnBitmaskChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 263 · prototype

```
void FBlueprintVarActionDetails::OnBitmaskChanged(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042228)

<a id="sym-1042558"></a>

## FBlueprintVarActionDetails::GetBitmaskEnumTypePath

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 265 · prototype

```
TSharedPtr<FTopLevelAssetPath> FBlueprintVarActionDetails::GetBitmaskEnumTypePath() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042229)

<a id="sym-1042559"></a>

## FBlueprintVarActionDetails::OnBitmaskEnumTypeChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 266 · prototype

```
void FBlueprintVarActionDetails::OnBitmaskEnumTypeChanged(TSharedPtr<FTopLevelAssetPath> ItemSelected,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042230)

<a id="sym-1042560"></a>

## FBlueprintVarActionDetails::GenerateBitmaskEnumTypeWidget

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 267 · prototype

```
TSharedRef<SWidget> FBlueprintVarActionDetails::GenerateBitmaskEnumTypeWidget(TSharedPtr<FTopLevelAssetPath> Item)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042231)

<a id="sym-1042561"></a>

## FBlueprintVarActionDetails::GetBitmaskEnumTypeName

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 268 · prototype

```
FText FBlueprintVarActionDetails::GetBitmaskEnumTypeName() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042232)

<a id="sym-1042562"></a>

## FBlueprintVarActionDetails::GetVariableReplicationType

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 270 · prototype

```
TSharedPtr<FString> FBlueprintVarActionDetails::GetVariableReplicationType() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042233)

<a id="sym-1042563"></a>

## FBlueprintVarActionDetails::OnChangeReplication

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 271 · prototype

```
void FBlueprintVarActionDetails::OnChangeReplication(TSharedPtr<FString> ItemSelected,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042234)

<a id="sym-1042564"></a>

## FBlueprintVarActionDetails::ReplicationOnRepFuncChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 272 · prototype

```
void FBlueprintVarActionDetails::ReplicationOnRepFuncChanged(const FString & NewOnRepFunc) const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042235)

<a id="sym-1042565"></a>

## FBlueprintVarActionDetails::ReplicationVisibility

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 273 · prototype

```
EVisibility FBlueprintVarActionDetails::ReplicationVisibility() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042236)

<a id="sym-1042566"></a>

## FBlueprintVarActionDetails::GetVariableReplicationCondition

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 277 · prototype

```
TSharedPtr<FString> FBlueprintVarActionDetails::GetVariableReplicationCondition() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042214)

<a id="sym-1042567"></a>

## FBlueprintVarActionDetails::OnChangeReplicationCondition

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 278 · prototype

```
void FBlueprintVarActionDetails::OnChangeReplicationCondition(TSharedPtr<FString> ItemSelected,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042215)

<a id="sym-1042568"></a>

## FBlueprintVarActionDetails::ReplicationConditionEnabled

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 279 · prototype

```
bool FBlueprintVarActionDetails::ReplicationConditionEnabled() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042216)

<a id="sym-1042569"></a>

## FBlueprintVarActionDetails::ReplicationEnabled

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 280 · prototype

```
bool FBlueprintVarActionDetails::ReplicationEnabled() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042217)

<a id="sym-1042570"></a>

## FBlueprintVarActionDetails::ReplicationTooltip

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 281 · prototype

```
FText FBlueprintVarActionDetails::ReplicationTooltip() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042218)

<a id="sym-1042571"></a>

## FBlueprintVarActionDetails::GetTransientVisibility

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 283 · prototype

```
EVisibility FBlueprintVarActionDetails::GetTransientVisibility() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042239)

<a id="sym-1042572"></a>

## FBlueprintVarActionDetails::OnGetTransientCheckboxState

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 284 · prototype

```
ECheckBoxState FBlueprintVarActionDetails::OnGetTransientCheckboxState() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042240)

<a id="sym-1042573"></a>

## FBlueprintVarActionDetails::OnTransientChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 285 · prototype

```
void FBlueprintVarActionDetails::OnTransientChanged(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042241)

<a id="sym-1042574"></a>

## FBlueprintVarActionDetails::GetSaveGameVisibility

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 287 · prototype

```
EVisibility FBlueprintVarActionDetails::GetSaveGameVisibility() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042242)

<a id="sym-1042575"></a>

## FBlueprintVarActionDetails::OnGetSaveGameCheckboxState

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 288 · prototype

```
ECheckBoxState FBlueprintVarActionDetails::OnGetSaveGameCheckboxState() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042243)

<a id="sym-1042576"></a>

## FBlueprintVarActionDetails::OnSaveGameChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 289 · prototype

```
void FBlueprintVarActionDetails::OnSaveGameChanged(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042244)

<a id="sym-1042577"></a>

## FBlueprintVarActionDetails::GetAdvancedDisplayVisibility

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 291 · prototype

```
EVisibility FBlueprintVarActionDetails::GetAdvancedDisplayVisibility() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042245)

<a id="sym-1042578"></a>

## FBlueprintVarActionDetails::OnGetAdvancedDisplayCheckboxState

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 292 · prototype

```
ECheckBoxState FBlueprintVarActionDetails::OnGetAdvancedDisplayCheckboxState() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042246)

<a id="sym-1042579"></a>

## FBlueprintVarActionDetails::OnAdvancedDisplayChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 293 · prototype

```
void FBlueprintVarActionDetails::OnAdvancedDisplayChanged(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042247)

<a id="sym-1042580"></a>

## FBlueprintVarActionDetails::GetMultilineVisibility

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 295 · prototype

```
EVisibility FBlueprintVarActionDetails::GetMultilineVisibility() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042248)

<a id="sym-1042581"></a>

## FBlueprintVarActionDetails::OnGetMultilineCheckboxState

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 296 · prototype

```
ECheckBoxState FBlueprintVarActionDetails::OnGetMultilineCheckboxState() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042249)

<a id="sym-1042582"></a>

## FBlueprintVarActionDetails::OnMultilineChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 297 · prototype

```
void FBlueprintVarActionDetails::OnMultilineChanged(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042250)

<a id="sym-1042583"></a>

## FBlueprintVarActionDetails::GetDeprecatedVisibility

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 299 · prototype

```
EVisibility FBlueprintVarActionDetails::GetDeprecatedVisibility() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042251)

<a id="sym-1042584"></a>

## FBlueprintVarActionDetails::OnGetDeprecatedCheckboxState

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 300 · prototype

```
ECheckBoxState FBlueprintVarActionDetails::OnGetDeprecatedCheckboxState() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042252)

<a id="sym-1042585"></a>

## FBlueprintVarActionDetails::OnDeprecatedChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 301 · prototype

```
void FBlueprintVarActionDetails::OnDeprecatedChanged(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042253)

<a id="sym-1042586"></a>

## FBlueprintVarActionDetails::GetDropDownOptionsVisibility

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 303 · prototype

```
EVisibility FBlueprintVarActionDetails::GetDropDownOptionsVisibility() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042254)

<a id="sym-1042587"></a>

## FBlueprintVarActionDetails::OnDropDownOptionSelectionChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 304 · prototype

```
void FBlueprintVarActionDetails::OnDropDownOptionSelectionChanged(TSharedPtr<FString> InString,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042255)

<a id="sym-1042588"></a>

## FBlueprintVarActionDetails::OnDropDownOptionTextChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 305 · prototype

```
void FBlueprintVarActionDetails::OnDropDownOptionTextChanged(const FText & Text,ETextCommit::Type)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042256)

<a id="sym-1042589"></a>

## FBlueprintVarActionDetails::GenerateDropDownOptionWidget

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 306 · prototype

```
TSharedRef<SWidget> FBlueprintVarActionDetails::GenerateDropDownOptionWidget(TSharedPtr<FString> InItem) const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042257)

<a id="sym-1042590"></a>

## FBlueprintVarActionDetails::CollectDropDownOptions

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 307 · prototype

```
void FBlueprintVarActionDetails::CollectDropDownOptions()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042258)

<a id="sym-1042591"></a>

## FBlueprintVarActionDetails::GetDropDownOptionDisplayText

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 308 · prototype

```
FText FBlueprintVarActionDetails::GetDropDownOptionDisplayText() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042260)

<a id="sym-1042592"></a>

## FBlueprintVarActionDetails::GetDropDownOptionsFunctionName

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 309 · prototype

```
FString FBlueprintVarActionDetails::GetDropDownOptionsFunctionName() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042261)

<a id="sym-1042593"></a>

## FBlueprintVarActionDetails::SetDropDownOptionsFunctionName

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 310 · prototype

```
void FBlueprintVarActionDetails::SetDropDownOptionsFunctionName(const FString & InFunctionName)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042262)

<a id="sym-1042594"></a>

## FBlueprintVarActionDetails::GetDeprecationMessageText

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 312 · prototype

```
FText FBlueprintVarActionDetails::GetDeprecationMessageText() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042263)

<a id="sym-1042595"></a>

## FBlueprintVarActionDetails::OnDeprecationMessageTextCommitted

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 313 · prototype

```
void FBlueprintVarActionDetails::OnDeprecationMessageTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit,FName VarName)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042264)

<a id="sym-1042596"></a>

## FBlueprintVarActionDetails::RefreshPropertyFlags

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 316 · prototype

```
void FBlueprintVarActionDetails::RefreshPropertyFlags()
```

Комментарий исходника

```
Refresh the property flags list
```

<a id="sym-1042597"></a>

## FBlueprintVarActionDetails::OnGenerateWidgetForPropertyList

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 319 · prototype

```
TSharedRef<ITableRow> FBlueprintVarActionDetails::OnGenerateWidgetForPropertyList(TSharedPtr<FString> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042162)

Комментарий исходника

```
Generates the widget for the property flag list
```

<a id="sym-1042598"></a>

## FBlueprintVarActionDetails::BuildEventsMenuForVariable

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 322 · prototype

```
TSharedRef<SWidget> FBlueprintVarActionDetails::BuildEventsMenuForVariable() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042237)

Комментарий исходника

```
Delegate to build variable events droplist menu
```

<a id="sym-1042599"></a>

## FBlueprintVarActionDetails::OnPostEditorRefresh

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 325 · prototype

```
void FBlueprintVarActionDetails::OnPostEditorRefresh()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042238)

Комментарий исходника

```
Refreshes cached data that changes after a Blueprint recompile
```

<a id="sym-1042600"></a>

## FBlueprintVarActionDetails::GetPropertyOwnerBlueprint

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 328 · function

```
UBlueprint * FBlueprintVarActionDetails::GetPropertyOwnerBlueprint() const
```

Возвращает результат PropertyOwnerBlueprint.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 328–328

```
328 Возвращает PropertyOwnerBlueprint.Get()
```

<a id="sym-1042601"></a>

## FBlueprintVarActionDetails::IsVariableInBlueprint

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 331 · function

```
bool FBlueprintVarActionDetails::IsVariableInBlueprint() const
```

AST · строки 331–331

```
331 Возвращает GetPropertyOwnerBlueprint() == GetBlueprintObj()
```

<a id="sym-1042602"></a>

## FBlueprintVarActionDetails::IsVariableInheritedByBlueprint

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 334 · prototype

```
bool FBlueprintVarActionDetails::IsVariableInheritedByBlueprint() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042271)

Комментарий исходника

```
Returns TRUE if the Variable is inherited by the current Blueprint
```

<a id="sym-1042603"></a>

## FBlueprintVarActionDetails::IsVariableDeprecated

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 337 · prototype

```
bool FBlueprintVarActionDetails::IsVariableDeprecated() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042272)

Комментарий исходника

```
Returns TRUE if the Variable is marked as deprecated
```

<a id="sym-1042604"></a>

## FBaseBlueprintGraphActionDetails::~FBaseBlueprintGraphActionDetails

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 388 · prototype

```
FBaseBlueprintGraphActionDetails::~FBaseBlueprintGraphActionDetails()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042334)

<a id="sym-1042605"></a>

## FBaseBlueprintGraphActionDetails::FBaseBlueprintGraphActionDetails

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 390 · function

```
FBaseBlueprintGraphActionDetails::FBaseBlueprintGraphActionDetails(TWeakPtr<SMyBlueprint> InMyBlueprint)
```

AST · строки 390–393

```
391 Инициализирует — : MyBlueprint(InMyBlueprint)
392 Пустое тело функции.
```

<a id="sym-1042606"></a>

## FBaseBlueprintGraphActionDetails::CustomizeDetails

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 396 · function

```
void FBaseBlueprintGraphActionDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 396–399

```
398 Вызывает check(false)
```

<a id="sym-1042607"></a>

## FBaseBlueprintGraphActionDetails::GetGraph

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 402 · prototype

```
UEdGraph * FBaseBlueprintGraphActionDetails::GetGraph() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042360)

Комментарий исходника

```
Gets the graph that we are currently editing
```

<a id="sym-1042608"></a>

## FBaseBlueprintGraphActionDetails::OnParamsChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 405 · prototype

```
void FBaseBlueprintGraphActionDetails::OnParamsChanged(UK2Node_EditablePinBase * TargetNode,bool bForceRefresh=false)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042352)

Комментарий исходника

```
Refreshes the graph and ensures the target node is up to date
```

<a id="sym-1042609"></a>

## FBaseBlueprintGraphActionDetails::OnVerifyPinRename

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 408 · prototype

```
bool FBaseBlueprintGraphActionDetails::OnVerifyPinRename(UK2Node_EditablePinBase * InTargetNode,const FName InOldName,const FString & InNewName,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042356)

Комментарий исходника

```
Checks if the pin rename can occur
```

<a id="sym-1042610"></a>

## FBaseBlueprintGraphActionDetails::OnPinRenamed

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 411 · prototype

```
bool FBaseBlueprintGraphActionDetails::OnPinRenamed(UK2Node_EditablePinBase * TargetNode,const FName OldName,const FString & NewName)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042357)

Комментарий исходника

```
Refreshes the graph and ensures the target node is up to date
```

<a id="sym-1042611"></a>

## FBaseBlueprintGraphActionDetails::GetMyBlueprint

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 414 · function

```
TWeakPtr<SMyBlueprint> FBaseBlueprintGraphActionDetails::GetMyBlueprint() const
```

Возвращает результат MyBlueprint.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 414–414

```
414 Возвращает MyBlueprint.Pin()
```

<a id="sym-1042612"></a>

## FBaseBlueprintGraphActionDetails::GetFunctionEntryNode

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 417 · function

```
TWeakObjectPtr<class UK2Node_EditablePinBase> FBaseBlueprintGraphActionDetails::GetFunctionEntryNode() const
```

AST · строки 417–417

```
417 Возвращает FunctionEntryNodePtr
```

<a id="sym-1042613"></a>

## FBaseBlueprintGraphActionDetails::SetRefreshDelegate

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 420 · prototype

```
void FBaseBlueprintGraphActionDetails::SetRefreshDelegate(FSimpleDelegate RefreshDelegate,bool bForInputs)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042336)

Комментарий исходника

```
Sets the delegate to be called when refreshing our children
```

<a id="sym-1042614"></a>

## FBaseBlueprintGraphActionDetails::GetBlueprintObj

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 423 · function

```
UBlueprint * FBaseBlueprintGraphActionDetails::GetBlueprintObj() const
```

AST · строки 423–423

```
423 Возвращает MyBlueprint.Pin()->GetBlueprintObj()
```

<a id="sym-1042615"></a>

## FBaseBlueprintGraphActionDetails::OnAddNewInputClicked

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 425 · prototype

```
FReply FBaseBlueprintGraphActionDetails::OnAddNewInputClicked()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042402)

<a id="sym-1042616"></a>

## FBaseBlueprintGraphActionDetails::OnPostEditorRefresh

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 428 · prototype

```
void FBaseBlueprintGraphActionDetails::OnPostEditorRefresh()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042335)

Комментарий исходника

```
Called when blueprint changes
```

<a id="sym-1042617"></a>

## FBaseBlueprintGraphActionDetails::AttemptToCreateResultNode

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 432 · prototype

```
bool FBaseBlueprintGraphActionDetails::AttemptToCreateResultNode()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042333)

Комментарий исходника

```
Tries to create the result node (if there are output args)
```

<a id="sym-1042618"></a>

## FBlueprintDelegateActionDetails::MakeInstance

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 461 · function

```
TSharedRef<class IDetailCustomization> FBlueprintDelegateActionDetails::MakeInstance(TWeakPtr<SMyBlueprint> InMyBlueprint)
```

AST · строки 461–464

```
463 Возвращает MakeShareable(new FBlueprintDelegateActionDetails(InMyBlueprint))
```

<a id="sym-1042619"></a>

## FBlueprintDelegateActionDetails::FBlueprintDelegateActionDetails

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 466 · function

```
FBlueprintDelegateActionDetails::FBlueprintDelegateActionDetails(TWeakPtr<SMyBlueprint> InMyBlueprint)
```

AST · строки 466–469

```
467 Инициализирует — : FBaseBlueprintGraphActionDetails(InMyBlueprint)
468 Пустое тело функции.
```

<a id="sym-1042620"></a>

## FBlueprintDelegateActionDetails::CustomizeDetails

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 472 · prototype

```
void FBlueprintDelegateActionDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042348)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1042621"></a>

## FBlueprintDelegateActionDetails::GetGraph

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 475 · prototype

```
UEdGraph * FBlueprintDelegateActionDetails::GetGraph() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042347)

Комментарий исходника

```
Gets the graph that we are currently editing
```

<a id="sym-1042622"></a>

## FBlueprintDelegateActionDetails::SetEntryNode

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 479 · prototype

```
void FBlueprintDelegateActionDetails::SetEntryNode()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042346)

<a id="sym-1042623"></a>

## FBlueprintDelegateActionDetails::GetDelegateProperty

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 481 · prototype

```
FMulticastDelegateProperty * FBlueprintDelegateActionDetails::GetDelegateProperty() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042344)

<a id="sym-1042624"></a>

## FBlueprintDelegateActionDetails::CollectAvailibleSignatures

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 483 · prototype

```
void FBlueprintDelegateActionDetails::CollectAvailibleSignatures()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042349)

<a id="sym-1042625"></a>

## FBlueprintDelegateActionDetails::OnFunctionSelected

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 484 · prototype

```
void FBlueprintDelegateActionDetails::OnFunctionSelected(TSharedPtr<FString> FunctionItemData,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042351)

<a id="sym-1042626"></a>

## FBlueprintDelegateActionDetails::IsBlueprintProperty

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 485 · prototype

```
bool FBlueprintDelegateActionDetails::IsBlueprintProperty() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042345)

<a id="sym-1042627"></a>

## FBlueprintDelegateActionDetails::OnGetSectionTextVisibility

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 486 · prototype

```
EVisibility FBlueprintDelegateActionDetails::OnGetSectionTextVisibility(TWeakPtr<SWidget> RowWidget) const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042353)

<a id="sym-1042628"></a>

## FBlueprintGraphArgumentGroupLayout::FBlueprintGraphArgumentGroupLayout

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 497 · function

```
FBlueprintGraphArgumentGroupLayout::FBlueprintGraphArgumentGroupLayout(TWeakPtr<class FBaseBlueprintGraphActionDetails> InGraphActionDetails,UK2Node_EditablePinBase * InTargetNode)
```

AST · строки 497–499

```
498 Инициализирует — : GraphActionDetailsPtr(InGraphActionDetails) , TargetNode(InTargetNode)
499 Пустое тело функции.
```

<a id="sym-1042629"></a>

## FBlueprintGraphArgumentGroupLayout::SetOnRebuildChildren

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 503 · prototype

```
void FBlueprintGraphArgumentGroupLayout::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042285)

Комментарий исходника

```
IDetailCustomNodeBuilder Interface
```

<a id="sym-1042630"></a>

## FBlueprintGraphArgumentGroupLayout::GenerateHeaderRowContent

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 504 · function

```
void FBlueprintGraphArgumentGroupLayout::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 504–504

```
504 Пустое тело функции.
```

<a id="sym-1042631"></a>

## FBlueprintGraphArgumentGroupLayout::GenerateChildContent

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 505 · prototype

```
void FBlueprintGraphArgumentGroupLayout::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042286)

<a id="sym-1042632"></a>

## FBlueprintGraphArgumentGroupLayout::Tick

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 506 · function

```
void FBlueprintGraphArgumentGroupLayout::Tick(float DeltaTime)
```

AST · строки 506–506

```
506 Пустое тело функции.
```

<a id="sym-1042633"></a>

## FBlueprintGraphArgumentGroupLayout::RequiresTick

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 507 · function

```
bool FBlueprintGraphArgumentGroupLayout::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 507–507

```
507 Возвращает false
```

<a id="sym-1042634"></a>

## FBlueprintGraphArgumentGroupLayout::GetName

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 508 · function

```
FName FBlueprintGraphArgumentGroupLayout::GetName() const
```

AST · строки 508–508

```
508 Возвращает NAME_None
```

<a id="sym-1042635"></a>

## FBlueprintGraphArgumentGroupLayout::InitiallyCollapsed

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 509 · function

```
bool FBlueprintGraphArgumentGroupLayout::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 509–509

```
509 Возвращает false
```

<a id="sym-1042636"></a>

## FBlueprintGraphArgumentLayout::FBlueprintGraphArgumentLayout

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 523 · function

```
FBlueprintGraphArgumentLayout::FBlueprintGraphArgumentLayout(TWeakPtr<FUserPinInfo> PinInfo,UK2Node_EditablePinBase * InTargetNode,TWeakPtr<class FBaseBlueprintGraphActionDetails> InGraphActionDetails,FName InArgName,bool bInHasDefaultValue)
```

AST · строки 523–528

```
524 Инициализирует — : GraphActionDetailsPtr(InGraphActionDetails) , ParamItemPtr(PinInfo) , TargetNode(InTargetNode) , bHasDefaultValue(bInHasDefaultValue) , ArgumentName(InArgName)
528 Пустое тело функции.
```

<a id="sym-1042637"></a>

## FBlueprintGraphArgumentLayout::~FBlueprintGraphArgumentLayout

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 529 · prototype

```
FBlueprintGraphArgumentLayout::~FBlueprintGraphArgumentLayout()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042288)

<a id="sym-1042638"></a>

## FBlueprintGraphArgumentLayout::SetOnRebuildChildren

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 533 · function

```
void FBlueprintGraphArgumentLayout::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

AST · строки 533–533

```
533 Пустое тело функции.
```

<a id="sym-1042639"></a>

## FBlueprintGraphArgumentLayout::GenerateHeaderRowContent

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 534 · prototype

```
void FBlueprintGraphArgumentLayout::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042289)

<a id="sym-1042640"></a>

## FBlueprintGraphArgumentLayout::GenerateChildContent

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 535 · prototype

```
void FBlueprintGraphArgumentLayout::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042290)

<a id="sym-1042641"></a>

## FBlueprintGraphArgumentLayout::Tick

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 536 · function

```
void FBlueprintGraphArgumentLayout::Tick(float DeltaTime)
```

AST · строки 536–536

```
536 Пустое тело функции.
```

<a id="sym-1042642"></a>

## FBlueprintGraphArgumentLayout::RequiresTick

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 537 · function

```
bool FBlueprintGraphArgumentLayout::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 537–537

```
537 Возвращает false
```

<a id="sym-1042643"></a>

## FBlueprintGraphArgumentLayout::GetName

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 538 · function

```
FName FBlueprintGraphArgumentLayout::GetName() const
```

AST · строки 538–538

```
538 Возвращает ArgumentName
```

<a id="sym-1042644"></a>

## FBlueprintGraphArgumentLayout::InitiallyCollapsed

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 539 · function

```
bool FBlueprintGraphArgumentLayout::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 539–539

```
539 Возвращает true
```

<a id="sym-1042645"></a>

## FBlueprintGraphArgumentLayout::ShouldPinBeReadOnly

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 543 · prototype

```
bool FBlueprintGraphArgumentLayout::ShouldPinBeReadOnly(bool bIsEditingPinType=false) const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042294)

Комментарий исходника

```
Determines if this pin should not be editable
```

<a id="sym-1042646"></a>

## FBlueprintGraphArgumentLayout::IsPinEditingReadOnly

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 546 · prototype

```
bool FBlueprintGraphArgumentLayout::IsPinEditingReadOnly(bool bIsEditingPinType=false) const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042295)

Комментарий исходника

```
Determines if editing the pins on the node should be read only
```

<a id="sym-1042647"></a>

## FBlueprintGraphArgumentLayout::OnRemoveClicked

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 549 · prototype

```
void FBlueprintGraphArgumentLayout::OnRemoveClicked()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042292)

Комментарий исходника

```
Callbacks for all the functionality for modifying arguments
```

<a id="sym-1042648"></a>

## FBlueprintGraphArgumentLayout::OnArgumentGraphChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 551 · prototype

```
void FBlueprintGraphArgumentLayout::OnArgumentGraphChanged(const FEdGraphEditAction & Action)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042293)

<a id="sym-1042649"></a>

## FBlueprintGraphArgumentLayout::OnGetArgNameText

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 553 · prototype

```
FText FBlueprintGraphArgumentLayout::OnGetArgNameText() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042296)

<a id="sym-1042650"></a>

## FBlueprintGraphArgumentLayout::OnGetArgToolTipText

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 554 · prototype

```
FText FBlueprintGraphArgumentLayout::OnGetArgToolTipText() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042297)

<a id="sym-1042651"></a>

## FBlueprintGraphArgumentLayout::OnArgNameChange

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 555 · prototype

```
void FBlueprintGraphArgumentLayout::OnArgNameChange(const FText & InNewText)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042298)

<a id="sym-1042652"></a>

## FBlueprintGraphArgumentLayout::OnArgNameTextCommitted

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 556 · prototype

```
void FBlueprintGraphArgumentLayout::OnArgNameTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042299)

<a id="sym-1042653"></a>

## FBlueprintGraphArgumentLayout::OnGetPinInfo

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 558 · prototype

```
FEdGraphPinType FBlueprintGraphArgumentLayout::OnGetPinInfo() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042300)

<a id="sym-1042654"></a>

## FBlueprintGraphArgumentLayout::PinInfoChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 559 · prototype

```
void FBlueprintGraphArgumentLayout::PinInfoChanged(const FEdGraphPinType & PinType)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042308)

<a id="sym-1042655"></a>

## FBlueprintGraphArgumentLayout::OnPrePinInfoChange

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 560 · prototype

```
void FBlueprintGraphArgumentLayout::OnPrePinInfoChange(const FEdGraphPinType & PinType)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042310)

<a id="sym-1042656"></a>

## FBlueprintGraphArgumentLayout::GetPin

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 563 · prototype

```
UEdGraphPin * FBlueprintGraphArgumentLayout::GetPin() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042301)

Комментарий исходника

```
Returns the graph pin representing this variable
```

<a id="sym-1042657"></a>

## FBlueprintGraphArgumentLayout::IsRefChecked

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 566 · prototype

```
ECheckBoxState FBlueprintGraphArgumentLayout::IsRefChecked() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042302)

Комментарий исходника

```
Returns whether the "Pass-by-Reference" checkbox is checked or not
```

<a id="sym-1042658"></a>

## FBlueprintGraphArgumentLayout::IsConstChecked

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 567 · prototype

```
ECheckBoxState FBlueprintGraphArgumentLayout::IsConstChecked() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042303)

<a id="sym-1042659"></a>

## FBlueprintGraphArgumentLayout::OnRefCheckStateChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 570 · prototype

```
void FBlueprintGraphArgumentLayout::OnRefCheckStateChanged(ECheckBoxState InState)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042304)

Комментарий исходника

```
Handles toggling the "Pass-by-Reference" checkbox
```

<a id="sym-1042660"></a>

## FBlueprintGraphArgumentLayout::OnConstCheckStateChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 572 · prototype

```
void FBlueprintGraphArgumentLayout::OnConstCheckStateChanged(ECheckBoxState InState)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042305)

<a id="sym-1042661"></a>

## FBlueprintGraphArgumentLayout::ShouldBeForceConst

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 573 · prototype

```
bool FBlueprintGraphArgumentLayout::ShouldBeForceConst() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042306)

<a id="sym-1042662"></a>

## FBlueprintGraphArgumentLayout::CanChangeConst

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 574 · prototype

```
bool FBlueprintGraphArgumentLayout::CanChangeConst() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042307)

<a id="sym-1042663"></a>

## FBlueprintGraphLocalVariableGroupLayout::FBlueprintGraphLocalVariableGroupLayout

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 610 · function

```
FBlueprintGraphLocalVariableGroupLayout::FBlueprintGraphLocalVariableGroupLayout(TWeakPtr<class FBaseBlueprintGraphActionDetails> InGraphActionDetails,TWeakObjectPtr<UEdGraph> InTargetGraph,TWeakObjectPtr<UBlueprint> InBlueprintObj,TWeakObjectPtr<UFunction> InOwningFunction,TSharedPtr<IPropertyHandle> Property=nullptr)
```

AST · строки 610–616

```
612 Инициализирует — : GraphActionDetailsPtr(InGraphActionDetails) , TargetGraph(InTargetGraph) , BlueprintObj(InBlueprintObj) , PropertyHandle(Property) , OwningFunction(InOwningFunction)
616 Пустое тело функции.
```

<a id="sym-1042664"></a>

## FBlueprintGraphLocalVariableGroupLayout::GetPropertyHandle

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 618 · function

```
TSharedPtr<IPropertyHandle> FBlueprintGraphLocalVariableGroupLayout::GetPropertyHandle() const
```

AST · строки 618–618

```
618 Возвращает PropertyHandle
```

<a id="sym-1042665"></a>

## FBlueprintGraphLocalVariableGroupLayout::GenerateHeaderRowContent

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 622 · function

```
void FBlueprintGraphLocalVariableGroupLayout::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 622–622

```
622 Пустое тело функции.
```

<a id="sym-1042666"></a>

## FBlueprintGraphLocalVariableGroupLayout::GenerateChildContent

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 623 · prototype

```
void FBlueprintGraphLocalVariableGroupLayout::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042311)

<a id="sym-1042667"></a>

## FBlueprintGraphLocalVariableGroupLayout::Tick

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 624 · function

```
void FBlueprintGraphLocalVariableGroupLayout::Tick(float DeltaTime)
```

AST · строки 624–624

```
624 Пустое тело функции.
```

<a id="sym-1042668"></a>

## FBlueprintGraphLocalVariableGroupLayout::RequiresTick

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 625 · function

```
bool FBlueprintGraphLocalVariableGroupLayout::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 625–625

```
625 Возвращает false
```

<a id="sym-1042669"></a>

## FBlueprintGraphLocalVariableGroupLayout::GetName

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 626 · function

```
FName FBlueprintGraphLocalVariableGroupLayout::GetName() const
```

AST · строки 626–626

```
626 Возвращает NAME_None
```

<a id="sym-1042670"></a>

## FBlueprintGraphLocalVariableGroupLayout::InitiallyCollapsed

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 627 · function

```
bool FBlueprintGraphLocalVariableGroupLayout::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 627–627

```
627 Возвращает false
```

<a id="sym-1042671"></a>

## FBlueprintGraphLocalVariableLayout::FBlueprintGraphLocalVariableLayout

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 650 · function

```
FBlueprintGraphLocalVariableLayout::FBlueprintGraphLocalVariableLayout(TWeakObjectPtr<UFunction> InOwningFunction,const FBPVariableDescription & VariableDescription)
```

AST · строки 650–654

```
651 Инициализирует — : OwningFunction(InOwningFunction)
653 Вызывает Data.Set<FBPVariableDescription>(VariableDescription)
```

<a id="sym-1042672"></a>

## FBlueprintGraphLocalVariableLayout::FBlueprintGraphLocalVariableLayout

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 656 · function

```
FBlueprintGraphLocalVariableLayout::FBlueprintGraphLocalVariableLayout(TWeakObjectPtr<UFunction> InOwningFunction,TSharedPtr<IPropertyHandle> Property=nullptr)
```

AST · строки 656–660

```
657 Инициализирует — : OwningFunction(InOwningFunction)
659 Вызывает Data.Set<TSharedPtr<IPropertyHandle>>(Property)
```

<a id="sym-1042673"></a>

## FBlueprintGraphLocalVariableLayout::GetPropertyHandle

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 662 · prototype

```
TSharedPtr<IPropertyHandle> FBlueprintGraphLocalVariableLayout::GetPropertyHandle() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042312)

<a id="sym-1042674"></a>

## FBlueprintGraphLocalVariableLayout::GetVariable

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 664 · prototype

```
const FBPVariableDescription & FBlueprintGraphLocalVariableLayout::GetVariable() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042313)

<a id="sym-1042675"></a>

## FBlueprintGraphLocalVariableLayout::SetVariable

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 665 · prototype

```
void FBlueprintGraphLocalVariableLayout::SetVariable(const FBPVariableDescription &)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042314)

<a id="sym-1042676"></a>

## FBlueprintGraphLocalVariableLayout::SetOnRebuildChildren

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 669 · function

```
void FBlueprintGraphLocalVariableLayout::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

AST · строки 669–669

```
669 Пустое тело функции.
```

<a id="sym-1042677"></a>

## FBlueprintGraphLocalVariableLayout::GenerateHeaderRowContent

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 670 · prototype

```
void FBlueprintGraphLocalVariableLayout::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042315)

<a id="sym-1042678"></a>

## FBlueprintGraphLocalVariableLayout::GenerateChildContent

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 671 · prototype

```
void FBlueprintGraphLocalVariableLayout::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042316)

<a id="sym-1042679"></a>

## FBlueprintGraphLocalVariableLayout::Tick

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 672 · function

```
void FBlueprintGraphLocalVariableLayout::Tick(float DeltaTime)
```

AST · строки 672–672

```
672 Пустое тело функции.
```

<a id="sym-1042680"></a>

## FBlueprintGraphLocalVariableLayout::RequiresTick

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 673 · function

```
bool FBlueprintGraphLocalVariableLayout::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 673–673

```
673 Возвращает false
```

<a id="sym-1042681"></a>

## FBlueprintGraphLocalVariableLayout::GetName

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 674 · function

```
FName FBlueprintGraphLocalVariableLayout::GetName() const
```

AST · строки 674–674

```
674 Возвращает GetVariable().VarName
```

<a id="sym-1042682"></a>

## FBlueprintGraphLocalVariableLayout::InitiallyCollapsed

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 675 · function

```
bool FBlueprintGraphLocalVariableLayout::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 675–675

```
675 Возвращает true
```

<a id="sym-1042683"></a>

## FBlueprintGraphLocalVariableLayout::ShouldVarBeReadOnly

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 679 · prototype

```
bool FBlueprintGraphLocalVariableLayout::ShouldVarBeReadOnly(bool bIsEditingPinType=false) const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042317)

Комментарий исходника

```
Determines if this pin should not be editable
```

<a id="sym-1042684"></a>

## FBlueprintGraphLocalVariableLayout::IsVariableEditingReadOnly

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 682 · prototype

```
bool FBlueprintGraphLocalVariableLayout::IsVariableEditingReadOnly(bool bIsEditingPinType=false) const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042318)

Комментарий исходника

```
Determines if editing the pins on the node should be read only
```

<a id="sym-1042685"></a>

## FBlueprintGraphLocalVariableLayout::OnGetVarNameText

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 686 · prototype

```
FText FBlueprintGraphLocalVariableLayout::OnGetVarNameText() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042319)

Комментарий исходника

```
Callbacks for all the functionality for modifying local variables
```

<a id="sym-1042686"></a>

## FBlueprintGraphLocalVariableLayout::OnGetVarToolTipText

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 687 · prototype

```
FText FBlueprintGraphLocalVariableLayout::OnGetVarToolTipText() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042320)

<a id="sym-1042687"></a>

## FBlueprintGraphLocalVariableLayout::OnGetVariableType

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 688 · prototype

```
FEdGraphPinType FBlueprintGraphLocalVariableLayout::OnGetVariableType() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042321)

<a id="sym-1042688"></a>

## FBlueprintGraphLocalVariableLayout::OnRemoveClicked

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 692 · prototype

```
void FBlueprintGraphLocalVariableLayout::OnRemoveClicked()
```

Реализация для этой записи пока не установлена.

<a id="sym-1042689"></a>

## FBlueprintGraphLocalVariableLayout::OnVarNameChange

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 693 · prototype

```
void FBlueprintGraphLocalVariableLayout::OnVarNameChange(const FText & InNewText)
```

Реализация для этой записи пока не установлена.

<a id="sym-1042690"></a>

## FBlueprintGraphLocalVariableLayout::OnVarNameTextCommitted

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 694 · prototype

```
void FBlueprintGraphLocalVariableLayout::OnVarNameTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1042691"></a>

## FBlueprintGraphLocalVariableLayout::VariableTypeChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 695 · prototype

```
void FBlueprintGraphLocalVariableLayout::VariableTypeChanged(const FEdGraphPinType & PinType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1042692"></a>

## FBlueprintGraphLocalVariableLayout::OnPreVariableTypeChange

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 696 · prototype

```
void FBlueprintGraphLocalVariableLayout::OnPreVariableTypeChange(const FEdGraphPinType & PinType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1042693"></a>

## FBlueprintGraphActionDetails::MakeInstance

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 719 · function

```
TSharedRef<class IDetailCustomization> FBlueprintGraphActionDetails::MakeInstance(TWeakPtr<SMyBlueprint> InMyBlueprint,bool bInShowLocalVariables=false)
```

AST · строки 719–722

```
721 Возвращает MakeShareable(new FBlueprintGraphActionDetails(InMyBlueprint, bInShowLocalVariables))
```

<a id="sym-1042694"></a>

## FBlueprintGraphActionDetails::FBlueprintGraphActionDetails

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 724 · function

```
FBlueprintGraphActionDetails::FBlueprintGraphActionDetails(TWeakPtr<SMyBlueprint> InMyBlueprint,bool bInShowLocalVariables=false)
```

AST · строки 724–728

```
725 Инициализирует — : FBaseBlueprintGraphActionDetails(InMyBlueprint) , bShowLocalVariables(bInShowLocalVariables)
727 Пустое тело функции.
```

<a id="sym-1042695"></a>

## FBlueprintGraphActionDetails::CustomizeDetails

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 731 · prototype

```
void FBlueprintGraphActionDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1042696"></a>

## FBlueprintGraphActionDetails::FAccessSpecifierLabel::FAccessSpecifierLabel

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 739 · function

```
FBlueprintGraphActionDetails::FAccessSpecifierLabel::FAccessSpecifierLabel(FText InLocalizedName,EFunctionFlags InSpecifierFlag)
```

AST · строки 739–741

```
739 Инициализирует — : LocalizedName( InLocalizedName ), SpecifierFlag( InSpecifierFlag )
741 Пустое тело функции.
```

<a id="sym-1042697"></a>

## FBlueprintGraphActionDetails::SetEntryAndResultNodes

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 747 · prototype

```
void FBlueprintGraphActionDetails::SetEntryAndResultNodes()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042359)

Комментарий исходника

```
Setup for the nodes this details customizer needs to access
```

<a id="sym-1042698"></a>

## FBlueprintGraphActionDetails::GetEditableNode

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 750 · prototype

```
UK2Node_EditablePinBase * FBlueprintGraphActionDetails::GetEditableNode() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042361)

Комментарий исходника

```
Gets the node we are currently editing if available
```

<a id="sym-1042699"></a>

## FBlueprintGraphActionDetails::FindFunction

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 753 · prototype

```
UFunction * FBlueprintGraphActionDetails::FindFunction() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042362)

Комментарий исходника

```
Get function associated with the selected graph
```

<a id="sym-1042700"></a>

## FBlueprintGraphActionDetails::GetMetadataBlock

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 756 · prototype

```
FKismetUserDeclaredFunctionMetadata * FBlueprintGraphActionDetails::GetMetadataBlock() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042363)

Комментарий исходника

```
Utility for editing metadata on the function
```

<a id="sym-1042701"></a>

## FBlueprintGraphActionDetails::OnGetTooltipText

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 759 · prototype

```
FText FBlueprintGraphActionDetails::OnGetTooltipText() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042364)

Комментарий исходника

```
Callbacks for uproperty details customization
```

<a id="sym-1042702"></a>

## FBlueprintGraphActionDetails::OnTooltipTextCommitted

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 760 · prototype

```
void FBlueprintGraphActionDetails::OnTooltipTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042365)

<a id="sym-1042703"></a>

## FBlueprintGraphActionDetails::OnGetCategoryText

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 762 · prototype

```
FText FBlueprintGraphActionDetails::OnGetCategoryText() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042366)

<a id="sym-1042704"></a>

## FBlueprintGraphActionDetails::OnCategoryTextCommitted

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 763 · prototype

```
void FBlueprintGraphActionDetails::OnCategoryTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042367)

<a id="sym-1042705"></a>

## FBlueprintGraphActionDetails::OnGetKeywordsText

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 765 · prototype

```
FText FBlueprintGraphActionDetails::OnGetKeywordsText() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042370)

<a id="sym-1042706"></a>

## FBlueprintGraphActionDetails::OnKeywordsTextCommitted

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 766 · prototype

```
void FBlueprintGraphActionDetails::OnKeywordsTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042371)

<a id="sym-1042707"></a>

## FBlueprintGraphActionDetails::OnGetCompactNodeTitleText

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 768 · prototype

```
FText FBlueprintGraphActionDetails::OnGetCompactNodeTitleText() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042372)

<a id="sym-1042708"></a>

## FBlueprintGraphActionDetails::OnCompactNodeTitleTextCommitted

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 769 · prototype

```
void FBlueprintGraphActionDetails::OnCompactNodeTitleTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042373)

<a id="sym-1042709"></a>

## FBlueprintGraphActionDetails::AccessSpecifierProperName

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 771 · prototype

```
FText FBlueprintGraphActionDetails::AccessSpecifierProperName(uint32 AccessSpecifierFlag) const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042374)

<a id="sym-1042710"></a>

## FBlueprintGraphActionDetails::IsAccessSpecifierVisible

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 772 · prototype

```
bool FBlueprintGraphActionDetails::IsAccessSpecifierVisible() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042378)

<a id="sym-1042711"></a>

## FBlueprintGraphActionDetails::HandleGenerateRowAccessSpecifier

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 773 · prototype

```
TSharedRef<ITableRow> FBlueprintGraphActionDetails::HandleGenerateRowAccessSpecifier(TSharedPtr<FAccessSpecifierLabel> SpecifierName,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042376)

<a id="sym-1042712"></a>

## FBlueprintGraphActionDetails::GetCurrentAccessSpecifierName

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 774 · prototype

```
FText FBlueprintGraphActionDetails::GetCurrentAccessSpecifierName() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042377)

<a id="sym-1042713"></a>

## FBlueprintGraphActionDetails::OnAccessSpecifierSelected

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 775 · prototype

```
void FBlueprintGraphActionDetails::OnAccessSpecifierSelected(TSharedPtr<FAccessSpecifierLabel> SpecifierName,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042379)

<a id="sym-1042714"></a>

## FBlueprintGraphActionDetails::GetInstanceColorVisibility

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 777 · prototype

```
bool FBlueprintGraphActionDetails::GetInstanceColorVisibility() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042380)

<a id="sym-1042715"></a>

## FBlueprintGraphActionDetails::GetNodeTitleColor

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 778 · prototype

```
FLinearColor FBlueprintGraphActionDetails::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042381)

<a id="sym-1042716"></a>

## FBlueprintGraphActionDetails::ColorBlock_OnMouseButtonDown

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 779 · prototype

```
FReply FBlueprintGraphActionDetails::ColorBlock_OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042382)

<a id="sym-1042717"></a>

## FBlueprintGraphActionDetails::IsCustomEvent

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 781 · prototype

```
bool FBlueprintGraphActionDetails::IsCustomEvent() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042384)

<a id="sym-1042718"></a>

## FBlueprintGraphActionDetails::OnIsReliableReplicationFunctionModified

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 782 · prototype

```
void FBlueprintGraphActionDetails::OnIsReliableReplicationFunctionModified(const ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042385)

<a id="sym-1042719"></a>

## FBlueprintGraphActionDetails::GetIsReliableReplicatedFunction

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 783 · prototype

```
ECheckBoxState FBlueprintGraphActionDetails::GetIsReliableReplicatedFunction() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042386)

<a id="sym-1042720"></a>

## FBlueprintGraphActionDetails::FReplicationSpecifierLabel::FReplicationSpecifierLabel

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 791 · function

```
FBlueprintGraphActionDetails::FReplicationSpecifierLabel::FReplicationSpecifierLabel(FText InLocalizedName,uint32 InSpecifierFlag,FText InLocalizedToolTip)
```

AST · строки 791–793

```
791 Инициализирует — : LocalizedName( InLocalizedName ), LocalizedToolTip( InLocalizedToolTip ), SpecifierFlag( InSpecifierFlag )
793 Пустое тело функции.
```

<a id="sym-1042721"></a>

## FBlueprintGraphActionDetails::GetCurrentReplicatedEventString

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 796 · prototype

```
FText FBlueprintGraphActionDetails::GetCurrentReplicatedEventString() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042332)

<a id="sym-1042722"></a>

## FBlueprintGraphActionDetails::ReplicationSpecifierProperName

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 797 · prototype

```
FText FBlueprintGraphActionDetails::ReplicationSpecifierProperName(uint32 ReplicationSpecifierFlag) const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042375)

<a id="sym-1042723"></a>

## FBlueprintGraphActionDetails::OnGenerateReplicationComboWidget

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 798 · prototype

```
TSharedRef<ITableRow> FBlueprintGraphActionDetails::OnGenerateReplicationComboWidget(TSharedPtr<FReplicationSpecifierLabel> InNetFlag,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042330)

<a id="sym-1042724"></a>

## FBlueprintGraphActionDetails::IsPureFunctionVisible

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 800 · prototype

```
bool FBlueprintGraphActionDetails::IsPureFunctionVisible() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042387)

<a id="sym-1042725"></a>

## FBlueprintGraphActionDetails::OnIsPureFunctionModified

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 801 · prototype

```
void FBlueprintGraphActionDetails::OnIsPureFunctionModified(const ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042388)

<a id="sym-1042726"></a>

## FBlueprintGraphActionDetails::GetIsPureFunction

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 802 · prototype

```
ECheckBoxState FBlueprintGraphActionDetails::GetIsPureFunction() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042389)

<a id="sym-1042727"></a>

## FBlueprintGraphActionDetails::IsConstFunctionVisible

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 804 · prototype

```
bool FBlueprintGraphActionDetails::IsConstFunctionVisible() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042390)

<a id="sym-1042728"></a>

## FBlueprintGraphActionDetails::OnIsConstFunctionModified

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 805 · prototype

```
void FBlueprintGraphActionDetails::OnIsConstFunctionModified(const ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042391)

<a id="sym-1042729"></a>

## FBlueprintGraphActionDetails::GetIsConstFunction

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 806 · prototype

```
ECheckBoxState FBlueprintGraphActionDetails::GetIsConstFunction() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042392)

<a id="sym-1042730"></a>

## FBlueprintGraphActionDetails::IsExecFunctionVisible

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 808 · prototype

```
bool FBlueprintGraphActionDetails::IsExecFunctionVisible() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042393)

<a id="sym-1042731"></a>

## FBlueprintGraphActionDetails::OnIsExecFunctionModified

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 809 · prototype

```
void FBlueprintGraphActionDetails::OnIsExecFunctionModified(const ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042394)

<a id="sym-1042732"></a>

## FBlueprintGraphActionDetails::GetIsExecFunction

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 810 · prototype

```
ECheckBoxState FBlueprintGraphActionDetails::GetIsExecFunction() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042395)

<a id="sym-1042733"></a>

## FBlueprintGraphActionDetails::IsThreadSafeFunctionVisible

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 812 · prototype

```
bool FBlueprintGraphActionDetails::IsThreadSafeFunctionVisible() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042396)

<a id="sym-1042734"></a>

## FBlueprintGraphActionDetails::OnIsThreadSafeFunctionModified

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 813 · prototype

```
void FBlueprintGraphActionDetails::OnIsThreadSafeFunctionModified(const ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042397)

<a id="sym-1042735"></a>

## FBlueprintGraphActionDetails::GetIsThreadSafeFunction

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 814 · prototype

```
ECheckBoxState FBlueprintGraphActionDetails::GetIsThreadSafeFunction() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042398)

<a id="sym-1042736"></a>

## FBlueprintGraphActionDetails::IsUnsafeDuringActorConstructionVisible

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 816 · prototype

```
bool FBlueprintGraphActionDetails::IsUnsafeDuringActorConstructionVisible() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042399)

<a id="sym-1042737"></a>

## FBlueprintGraphActionDetails::OnIsUnsafeDuringActorConstructionModified

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 817 · prototype

```
void FBlueprintGraphActionDetails::OnIsUnsafeDuringActorConstructionModified(const ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042400)

<a id="sym-1042738"></a>

## FBlueprintGraphActionDetails::GetIsUnsafeDuringActorConstruction

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 818 · prototype

```
ECheckBoxState FBlueprintGraphActionDetails::GetIsUnsafeDuringActorConstruction() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042401)

<a id="sym-1042739"></a>

## FBlueprintGraphActionDetails::IsFieldNotifyCheckVisible

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 820 · prototype

```
bool FBlueprintGraphActionDetails::IsFieldNotifyCheckVisible() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1042740"></a>

## FBlueprintGraphActionDetails::GetIsFieldNotfyEnabled

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 821 · prototype

```
bool FBlueprintGraphActionDetails::GetIsFieldNotfyEnabled() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042327)

<a id="sym-1042741"></a>

## FBlueprintGraphActionDetails::OnFieldNotifyCheckboxState

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 822 · prototype

```
ECheckBoxState FBlueprintGraphActionDetails::OnFieldNotifyCheckboxState() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042328)

<a id="sym-1042742"></a>

## FBlueprintGraphActionDetails::OnFieldNotifyChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 823 · prototype

```
void FBlueprintGraphActionDetails::OnFieldNotifyChanged(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042329)

<a id="sym-1042743"></a>

## FBlueprintGraphActionDetails::GetIsEditorCallableEvent

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 826 · prototype

```
ECheckBoxState FBlueprintGraphActionDetails::GetIsEditorCallableEvent() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042337)

Комментарий исходника

```
Determines if the selected event is identified as editor callable
```

<a id="sym-1042744"></a>

## FBlueprintGraphActionDetails::OnEditorCallableEventModified

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 829 · prototype

```
void FBlueprintGraphActionDetails::OnEditorCallableEventModified(const ECheckBoxState NewCheckedState) const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042338)

Комментарий исходника

```
Enables/Disables selected event as editor callable
```

<a id="sym-1042745"></a>

## FBlueprintGraphActionDetails::IsFunctionDeprecated

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 831 · prototype

```
bool FBlueprintGraphActionDetails::IsFunctionDeprecated() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042339)

<a id="sym-1042746"></a>

## FBlueprintGraphActionDetails::OnGetDeprecatedCheckboxState

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 832 · prototype

```
ECheckBoxState FBlueprintGraphActionDetails::OnGetDeprecatedCheckboxState() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042340)

<a id="sym-1042747"></a>

## FBlueprintGraphActionDetails::OnDeprecatedChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 833 · prototype

```
void FBlueprintGraphActionDetails::OnDeprecatedChanged(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042341)

<a id="sym-1042748"></a>

## FBlueprintGraphActionDetails::GetDeprecationMessageText

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 835 · prototype

```
FText FBlueprintGraphActionDetails::GetDeprecationMessageText() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042342)

<a id="sym-1042749"></a>

## FBlueprintGraphActionDetails::OnDeprecationMessageTextCommitted

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 836 · prototype

```
void FBlueprintGraphActionDetails::OnDeprecationMessageTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042343)

<a id="sym-1042750"></a>

## FBlueprintGraphActionDetails::OnAddNewOutputClicked

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 838 · prototype

```
FReply FBlueprintGraphActionDetails::OnAddNewOutputClicked()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042406)

<a id="sym-1042751"></a>

## FBlueprintGraphActionDetails::GetAddNewInputOutputVisibility

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 841 · prototype

```
EVisibility FBlueprintGraphActionDetails::GetAddNewInputOutputVisibility() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042403)

Комментарий исходника

```
Callback to determine if the "New" button for adding input/output pins is visible
```

<a id="sym-1042752"></a>

## FBlueprintGraphActionDetails::IsAddNewInputOutputEnabled

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 844 · prototype

```
bool FBlueprintGraphActionDetails::IsAddNewInputOutputEnabled() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042404)

Комментарий исходника

```
Callback to determine if the "new" button for adding input/output pins is enabled
```

<a id="sym-1042753"></a>

## FBlueprintGraphActionDetails::OnGetSectionTextVisibility

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 846 · prototype

```
EVisibility FBlueprintGraphActionDetails::OnGetSectionTextVisibility(TWeakPtr<SWidget> RowWidget) const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042405)

<a id="sym-1042754"></a>

## FBlueprintGraphActionDetails::SetNetFlags

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 849 · prototype

```
void FBlueprintGraphActionDetails::SetNetFlags(TWeakObjectPtr<UK2Node_EditablePinBase> FunctionEntryNode,uint32 NetFlags)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042331)

Комментарий исходника

```
Called to set the replication type from the details view combo
```

<a id="sym-1042755"></a>

## FBlueprintGraphActionDetails::OnCategorySelectionChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 852 · prototype

```
void FBlueprintGraphActionDetails::OnCategorySelectionChanged(TSharedPtr<FText> ProposedSelection,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042368)

Комментарий исходника

```
Callback when a graph category is changed
```

<a id="sym-1042756"></a>

## FBlueprintGraphActionDetails::MakeCategoryViewWidget

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 855 · prototype

```
TSharedRef<ITableRow> FBlueprintGraphActionDetails::MakeCategoryViewWidget(TSharedPtr<FText> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042369)

Комментарий исходника

```
Callback to make category widgets
```

<a id="sym-1042757"></a>

## FBlueprintGlobalOptionsManagedListDetails::FBlueprintGlobalOptionsManagedListDetails

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 886 · prototype

```
FBlueprintGlobalOptionsManagedListDetails::FBlueprintGlobalOptionsManagedListDetails(TWeakPtr<class FBlueprintGlobalOptionsDetails> InGlobalOptionsDetailsPtr)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042407)

Комментарий исходника

```
Constructor method
```

<a id="sym-1042758"></a>

## FBlueprintGlobalOptionsManagedListDetails::GetBlueprintObjectChecked

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 890 · prototype

```
UBlueprint * FBlueprintGlobalOptionsManagedListDetails::GetBlueprintObjectChecked() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042408)

Комментарий исходника

```
Access to external resources
```

<a id="sym-1042759"></a>

## FBlueprintGlobalOptionsManagedListDetails::GetPinnedBlueprintEditorPtr

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 891 · prototype

```
TSharedPtr<FBlueprintEditor> FBlueprintGlobalOptionsManagedListDetails::GetPinnedBlueprintEditorPtr() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042409)

<a id="sym-1042760"></a>

## FBlueprintGlobalOptionsManagedListDetails::OnRefreshInDetailsView

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 894 · prototype

```
void FBlueprintGlobalOptionsManagedListDetails::OnRefreshInDetailsView()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042410)

Комментарий исходника

```
Helper function to set the Blueprint back into the KismetInspector's details view
```

<a id="sym-1042761"></a>

## FBlueprintImportsLayout::FBlueprintImportsLayout

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 905 · prototype

```
FBlueprintImportsLayout::FBlueprintImportsLayout(TWeakPtr<class FBlueprintGlobalOptionsDetails> InGlobalOptionsDetails,bool bInShowDefaultImports)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042411)

<a id="sym-1042762"></a>

## FBlueprintImportsLayout::MakeAddItemWidget

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 909 · prototype

```
TSharedPtr<SWidget> FBlueprintImportsLayout::MakeAddItemWidget()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042412)

Комментарий исходника

```
FBlueprintManagedListDetails interface
```

<a id="sym-1042763"></a>

## FBlueprintImportsLayout::GetManagedListItems

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 910 · prototype

```
void FBlueprintImportsLayout::GetManagedListItems(TArray<FManagedListItem> & OutListItems) const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042413)

<a id="sym-1042764"></a>

## FBlueprintImportsLayout::OnRemoveItem

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 911 · prototype

```
void FBlueprintImportsLayout::OnRemoveItem(const FManagedListItem & Item)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042415)

<a id="sym-1042765"></a>

## FBlueprintImportsLayout::OnNamespaceSelected

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 914 · prototype

```
void FBlueprintImportsLayout::OnNamespaceSelected(const FString & InNamespace)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042416)

<a id="sym-1042766"></a>

## FBlueprintImportsLayout::OnGetNamespacesToExclude

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 915 · prototype

```
void FBlueprintImportsLayout::OnGetNamespacesToExclude(TSet<FString> & OutNamespacesToExclude) const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042418)

<a id="sym-1042767"></a>

## FBlueprintInterfaceLayout::FBlueprintInterfaceLayout

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 926 · prototype

```
FBlueprintInterfaceLayout::FBlueprintInterfaceLayout(TWeakPtr<class FBlueprintGlobalOptionsDetails> InGlobalOptionsDetails,TSharedPtr<IPropertyHandle> InInterfacesProperty=nullptr)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042419)

<a id="sym-1042768"></a>

## FBlueprintInterfaceLayout::GetPropertyHandle

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 929 · prototype

```
TSharedPtr<IPropertyHandle> FBlueprintInterfaceLayout::GetPropertyHandle() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042420)

Комментарий исходника

```
IDetailCustomNodeBuilder interface
```

<a id="sym-1042769"></a>

## FBlueprintInterfaceLayout::MakeAddItemWidget

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 933 · prototype

```
TSharedPtr<SWidget> FBlueprintInterfaceLayout::MakeAddItemWidget()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042421)

Комментарий исходника

```
FBlueprintManagedListDetails interface
```

<a id="sym-1042770"></a>

## FBlueprintInterfaceLayout::GetManagedListItems

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 934 · prototype

```
void FBlueprintInterfaceLayout::GetManagedListItems(TArray<FManagedListItem> & OutListItems) const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042422)

<a id="sym-1042771"></a>

## FBlueprintInterfaceLayout::OnRemoveItem

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 935 · prototype

```
void FBlueprintInterfaceLayout::OnRemoveItem(const FManagedListItem & Item)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042423)

<a id="sym-1042772"></a>

## FBlueprintInterfaceLayout::OnGetAddInterfaceMenuContent

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 940 · prototype

```
TSharedRef<SWidget> FBlueprintInterfaceLayout::OnGetAddInterfaceMenuContent()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042425)

Комментарий исходника

```
Callbacks for details UI
```

<a id="sym-1042773"></a>

## FBlueprintInterfaceLayout::OnClassPicked

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 943 · prototype

```
void FBlueprintInterfaceLayout::OnClassPicked(UClass * PickedClass)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042424)

Комментарий исходника

```
Callback function when an interface class is picked
```

<a id="sym-1042774"></a>

## FBlueprintGlobalOptionsDetails::FBlueprintGlobalOptionsDetails

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 958 · function

```
FBlueprintGlobalOptionsDetails::FBlueprintGlobalOptionsDetails(TWeakPtr<FBlueprintEditor> InBlueprintEditorPtr)
```

AST · строки 958–963

```
959 Инициализирует — :BlueprintEditorPtr(InBlueprintEditorPtr) ,BlueprintObjOverride(nullptr)
961 Пустое тело функции.
```

<a id="sym-1042775"></a>

## FBlueprintGlobalOptionsDetails::FBlueprintGlobalOptionsDetails

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 965 · function

```
FBlueprintGlobalOptionsDetails::FBlueprintGlobalOptionsDetails(TWeakObjectPtr<UBlueprint> InBlueprintPtr)
```

AST · строки 965–969

```
966 Инициализирует — :BlueprintObjOverride(InBlueprintPtr)
967 Пустое тело функции.
```

<a id="sym-1042776"></a>

## FBlueprintGlobalOptionsDetails::MakeInstance

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 972 · function

```
TSharedRef<class IDetailCustomization> FBlueprintGlobalOptionsDetails::MakeInstance(TWeakPtr<FBlueprintEditor> InBlueprintEditorPtr)
```

AST · строки 972–975

```
974 Возвращает MakeShareable(new FBlueprintGlobalOptionsDetails(InBlueprintEditorPtr))
```

<a id="sym-1042777"></a>

## FBlueprintGlobalOptionsDetails::MakeInstanceForDiff

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 979 · function

```
TSharedRef<IDetailCustomization> FBlueprintGlobalOptionsDetails::MakeInstanceForDiff(TWeakObjectPtr<UBlueprint> InBlueprintPtr)
```

AST · строки 979–982

```
981 Возвращает MakeShareable(new FBlueprintGlobalOptionsDetails(InBlueprintPtr))
```

<a id="sym-1042778"></a>

## FBlueprintGlobalOptionsDetails::CustomizeDetails

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 985 · prototype

```
void FBlueprintGlobalOptionsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042440)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1042779"></a>

## FBlueprintGlobalOptionsDetails::GetBlueprintObj

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 988 · prototype

```
UBlueprint * FBlueprintGlobalOptionsDetails::GetBlueprintObj() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042426)

Комментарий исходника

```
Gets the Blueprint being edited
```

<a id="sym-1042780"></a>

## FBlueprintGlobalOptionsDetails::GetBlueprintEditorPtr

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 991 · function

```
TWeakPtr<FBlueprintEditor> FBlueprintGlobalOptionsDetails::GetBlueprintEditorPtr() const
```

AST · строки 991–991

```
991 Возвращает BlueprintEditorPtr
```

<a id="sym-1042781"></a>

## FBlueprintGlobalOptionsDetails::GetParentClassName

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 995 · prototype

```
FText FBlueprintGlobalOptionsDetails::GetParentClassName() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042427)

Комментарий исходника

```
Gets the Blueprint parent class name text
```

<a id="sym-1042782"></a>

## FBlueprintGlobalOptionsDetails::CanReparent

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 998 · prototype

```
bool FBlueprintGlobalOptionsDetails::CanReparent() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042428)

Комментарий исходника

```
Determine whether or not we should be allowed to reparent (but still display the parent class regardless)
```

<a id="sym-1042783"></a>

## FBlueprintGlobalOptionsDetails::GetParentClassMenuContent

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1001 · prototype

```
TSharedRef<SWidget> FBlueprintGlobalOptionsDetails::GetParentClassMenuContent()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042429)

Комментарий исходника

```
Gets the menu content that's displayed when the parent class combo box is clicked
```

<a id="sym-1042784"></a>

## FBlueprintGlobalOptionsDetails::OnClassPicked

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1004 · prototype

```
void FBlueprintGlobalOptionsDetails::OnClassPicked(UClass * SelectedClass)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042430)

Комментарий исходника

```
Delegate called when a class is selected from the class picker
```

<a id="sym-1042785"></a>

## FBlueprintGlobalOptionsDetails::CanDeprecateBlueprint

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1007 · prototype

```
bool FBlueprintGlobalOptionsDetails::CanDeprecateBlueprint() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042431)

Комментарий исходника

```
Returns TRUE if the Blueprint can be deprecated
```

<a id="sym-1042786"></a>

## FBlueprintGlobalOptionsDetails::OnDeprecateBlueprint

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1010 · prototype

```
void FBlueprintGlobalOptionsDetails::OnDeprecateBlueprint(ECheckBoxState InCheckState)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042432)

Комментарий исходника

```
Callback when toggling the Deprecate checkbox, handles marking a Blueprint as deprecated
```

<a id="sym-1042787"></a>

## FBlueprintGlobalOptionsDetails::IsDeprecatedBlueprint

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1013 · prototype

```
ECheckBoxState FBlueprintGlobalOptionsDetails::IsDeprecatedBlueprint() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042433)

Комментарий исходника

```
Callback for Deprecate checkbox, returns checked if the Blueprint is deprecated
```

<a id="sym-1042788"></a>

## FBlueprintGlobalOptionsDetails::GetDeprecatedTooltip

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1016 · prototype

```
FText FBlueprintGlobalOptionsDetails::GetDeprecatedTooltip() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042434)

Комментарий исходника

```
Returns the tooltip explaining deprecation
```

<a id="sym-1042789"></a>

## FBlueprintGlobalOptionsDetails::OnNamespaceValueCommitted

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1019 · prototype

```
void FBlueprintGlobalOptionsDetails::OnNamespaceValueCommitted(const FString & InNamespace)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042435)

Комментарий исходника

```
Callback for when a new Blueprint namespace value is entered
```

<a id="sym-1042790"></a>

## FBlueprintGlobalOptionsDetails::ShouldShowNamespaceResetToDefault

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1022 · prototype

```
bool FBlueprintGlobalOptionsDetails::ShouldShowNamespaceResetToDefault() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042436)

Комментарий исходника

```
Determine Blueprint namespace "reset to default" button visibility
```

<a id="sym-1042791"></a>

## FBlueprintGlobalOptionsDetails::OnNamespaceResetToDefaultValue

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1025 · prototype

```
void FBlueprintGlobalOptionsDetails::OnNamespaceResetToDefaultValue()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042437)

Комментарий исходника

```
Invoked when the Blueprint namespace "reset to default" button is clicked
```

<a id="sym-1042792"></a>

## FBlueprintGlobalOptionsDetails::HandleNamespaceValueChange

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1028 · prototype

```
void FBlueprintGlobalOptionsDetails::HandleNamespaceValueChange(const FString & InOldValue,const FString & InNewValue)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042438)

Комментарий исходника

```
Called when the assigned Blueprint namespace value is changed
```

<a id="sym-1042793"></a>

## FBlueprintComponentDetails::FBlueprintComponentDetails

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1057 · function

```
FBlueprintComponentDetails::FBlueprintComponentDetails(TWeakPtr<FBlueprintEditor> InBlueprintEditorPtr)
```

AST · строки 1057–1063

```
1058 Инициализирует — : FBlueprintDetails(InBlueprintEditorPtr) , BlueprintEditorPtr(InBlueprintEditorPtr) , bIsVariableNameInvalid(false)
1061 Пустое тело функции.
```

<a id="sym-1042794"></a>

## FBlueprintComponentDetails::MakeInstance

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1066 · function

```
TSharedRef<class IDetailCustomization> FBlueprintComponentDetails::MakeInstance(TWeakPtr<FBlueprintEditor> InBlueprintEditorPtr)
```

AST · строки 1066–1069

```
1068 Возвращает MakeShareable(new FBlueprintComponentDetails(InBlueprintEditorPtr))
```

<a id="sym-1042795"></a>

## FBlueprintComponentDetails::CustomizeDetails

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1072 · prototype

```
void FBlueprintComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042441)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1042796"></a>

## FBlueprintComponentDetails::OnGetVariableText

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1076 · prototype

```
FText FBlueprintComponentDetails::OnGetVariableText() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042443)

Комментарий исходника

```
Callbacks for widgets
```

<a id="sym-1042797"></a>

## FBlueprintComponentDetails::OnVariableTextChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1077 · prototype

```
void FBlueprintComponentDetails::OnVariableTextChanged(const FText & InNewText)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042444)

<a id="sym-1042798"></a>

## FBlueprintComponentDetails::OnVariableTextCommitted

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1078 · prototype

```
void FBlueprintComponentDetails::OnVariableTextCommitted(const FText & InNewName,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042445)

<a id="sym-1042799"></a>

## FBlueprintComponentDetails::OnGetTooltipText

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1079 · prototype

```
FText FBlueprintComponentDetails::OnGetTooltipText() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042446)

<a id="sym-1042800"></a>

## FBlueprintComponentDetails::OnTooltipTextCommitted

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1080 · prototype

```
void FBlueprintComponentDetails::OnTooltipTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit,FName VarName)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042447)

<a id="sym-1042801"></a>

## FBlueprintComponentDetails::OnVariableCategoryChangeEnabled

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1081 · prototype

```
bool FBlueprintComponentDetails::OnVariableCategoryChangeEnabled() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042448)

<a id="sym-1042802"></a>

## FBlueprintComponentDetails::OnGetVariableCategoryText

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1082 · prototype

```
FText FBlueprintComponentDetails::OnGetVariableCategoryText() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042449)

<a id="sym-1042803"></a>

## FBlueprintComponentDetails::OnVariableCategoryTextCommitted

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1083 · prototype

```
void FBlueprintComponentDetails::OnVariableCategoryTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit,FName VarName)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042450)

<a id="sym-1042804"></a>

## FBlueprintComponentDetails::OnVariableCategorySelectionChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1084 · prototype

```
void FBlueprintComponentDetails::OnVariableCategorySelectionChanged(TSharedPtr<FText> ProposedSelection,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042451)

<a id="sym-1042805"></a>

## FBlueprintComponentDetails::MakeVariableCategoryViewWidget

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1085 · prototype

```
TSharedRef<ITableRow> FBlueprintComponentDetails::MakeVariableCategoryViewWidget(TSharedPtr<FText> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042452)

<a id="sym-1042806"></a>

## FBlueprintComponentDetails::GetSelectedEntryClass

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1086 · prototype

```
const UClass * FBlueprintComponentDetails::GetSelectedEntryClass() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042457)

<a id="sym-1042807"></a>

## FBlueprintComponentDetails::HandleNewEntryClassSelected

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1087 · prototype

```
void FBlueprintComponentDetails::HandleNewEntryClassSelected(const UClass * NewEntryClass) const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042458)

<a id="sym-1042808"></a>

## FBlueprintComponentDetails::GetSocketName

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1089 · prototype

```
FText FBlueprintComponentDetails::GetSocketName() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042459)

<a id="sym-1042809"></a>

## FBlueprintComponentDetails::CanChangeSocket

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1090 · prototype

```
bool FBlueprintComponentDetails::CanChangeSocket() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042460)

<a id="sym-1042810"></a>

## FBlueprintComponentDetails::OnBrowseSocket

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1091 · prototype

```
void FBlueprintComponentDetails::OnBrowseSocket()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042461)

<a id="sym-1042811"></a>

## FBlueprintComponentDetails::OnClearSocket

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1092 · prototype

```
void FBlueprintComponentDetails::OnClearSocket()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042462)

<a id="sym-1042812"></a>

## FBlueprintComponentDetails::OnSocketSelection

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1094 · prototype

```
void FBlueprintComponentDetails::OnSocketSelection(FName SocketName)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042463)

<a id="sym-1042813"></a>

## FBlueprintComponentDetails::PopulateVariableCategories

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1096 · prototype

```
void FBlueprintComponentDetails::PopulateVariableCategories()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042453)

<a id="sym-1042814"></a>

## FBlueprintGraphNodeDetails::FBlueprintGraphNodeDetails

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1124 · function

```
FBlueprintGraphNodeDetails::FBlueprintGraphNodeDetails(TWeakPtr<FBlueprintEditor> InBlueprintEditorPtr)
```

AST · строки 1124–1129

```
1125 Инициализирует — : GraphNodePtr(NULL) , BlueprintEditorPtr(InBlueprintEditorPtr)
1127 Пустое тело функции.
```

<a id="sym-1042815"></a>

## FBlueprintGraphNodeDetails::MakeInstance

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1132 · function

```
TSharedRef<class IDetailCustomization> FBlueprintGraphNodeDetails::MakeInstance(TWeakPtr<FBlueprintEditor> InBlueprintEditorPtr)
```

AST · строки 1132–1135

```
1134 Возвращает MakeShareable(new FBlueprintGraphNodeDetails(InBlueprintEditorPtr))
```

<a id="sym-1042816"></a>

## FBlueprintGraphNodeDetails::CustomizeDetails

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1138 · prototype

```
void FBlueprintGraphNodeDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1042817"></a>

## FBlueprintGraphNodeDetails::GetBlueprintObj

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1143 · prototype

```
UBlueprint * FBlueprintGraphNodeDetails::GetBlueprintObj() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042471)

Комментарий исходника

```
Returns the currently edited blueprint
```

<a id="sym-1042818"></a>

## FBlueprintGraphNodeDetails::SetNameError

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1148 · prototype

```
void FBlueprintGraphNodeDetails::SetNameError(const FText & Error)
```

Комментарий исходника

```
Set error to name textbox
```

<a id="sym-1042819"></a>

## FBlueprintGraphNodeDetails::OnGetName

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1151 · prototype

```
FText FBlueprintGraphNodeDetails::OnGetName() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042467)

Комментарий исходника

```
Callbacks for uproperty details customization
```

<a id="sym-1042820"></a>

## FBlueprintGraphNodeDetails::IsNameReadOnly

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1152 · prototype

```
bool FBlueprintGraphNodeDetails::IsNameReadOnly() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042466)

<a id="sym-1042821"></a>

## FBlueprintGraphNodeDetails::OnNameChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1153 · prototype

```
void FBlueprintGraphNodeDetails::OnNameChanged(const FText & InNewText)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042469)

<a id="sym-1042822"></a>

## FBlueprintGraphNodeDetails::OnNameCommitted

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1154 · prototype

```
void FBlueprintGraphNodeDetails::OnNameCommitted(const FText & InNewName,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042470)

<a id="sym-1042823"></a>

## FChildActorComponentDetails::MakeInstance

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1171 · prototype

```
TSharedRef<IDetailCustomization> FChildActorComponentDetails::MakeInstance(TWeakPtr<FBlueprintEditor> BlueprintEditorPtr)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042472)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1042824"></a>

## FChildActorComponentDetails::FChildActorComponentDetails

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1174 · prototype

```
FChildActorComponentDetails::FChildActorComponentDetails(TWeakPtr<FBlueprintEditor> BlueprintEditorPtr)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042473)

Комментарий исходника

```
Constructor
```

<a id="sym-1042825"></a>

## FChildActorComponentDetails::CustomizeDetails

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1177 · prototype

```
void FChildActorComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042474)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1042826"></a>

## FBlueprintDocumentationDetails::FBlueprintDocumentationDetails

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1189 · function

```
FBlueprintDocumentationDetails::FBlueprintDocumentationDetails(TWeakPtr<FBlueprintEditor> InBlueprintEditorPtr)
```

AST · строки 1189–1192

```
1190 Инициализирует — : BlueprintEditorPtr(InBlueprintEditorPtr)
1191 Пустое тело функции.
```

<a id="sym-1042827"></a>

## FBlueprintDocumentationDetails::MakeInstance

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1195 · function

```
TSharedRef<class IDetailCustomization> FBlueprintDocumentationDetails::MakeInstance(TWeakPtr<FBlueprintEditor> InBlueprintEditorPtr)
```

AST · строки 1195–1198

```
1197 Возвращает MakeShareable(new FBlueprintDocumentationDetails(InBlueprintEditorPtr))
```

<a id="sym-1042828"></a>

## FBlueprintDocumentationDetails::CustomizeDetails

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1201 · prototype

```
void FBlueprintDocumentationDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042475)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1042829"></a>

## FBlueprintDocumentationDetails::GetBlueprintObj

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1206 · function

```
UBlueprint * FBlueprintDocumentationDetails::GetBlueprintObj() const
```

AST · строки 1206–1206

```
1206 Возвращает BlueprintEditorPtr.Pin()->GetBlueprintObj()
```

<a id="sym-1042830"></a>

## FBlueprintDocumentationDetails::EdGraphSelectionAsDocumentNode

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1209 · prototype

```
TWeakObjectPtr<UEdGraphNode_Documentation> FBlueprintDocumentationDetails::EdGraphSelectionAsDocumentNode()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042476)

Комментарий исходника

```
Get the currently selected node from the edgraph
```

<a id="sym-1042831"></a>

## FBlueprintDocumentationDetails::OnGetDocumentationLink

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1212 · prototype

```
FText FBlueprintDocumentationDetails::OnGetDocumentationLink() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042477)

Комментарий исходника

```
Accessor for the current nodes documentation link
```

<a id="sym-1042832"></a>

## FBlueprintDocumentationDetails::OnGetDocumentationExcerpt

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1215 · prototype

```
FText FBlueprintDocumentationDetails::OnGetDocumentationExcerpt() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042478)

Комментарий исходника

```
Accessor for the nodes current documentation excerpt
```

<a id="sym-1042833"></a>

## FBlueprintDocumentationDetails::OnExcerptChangeEnabled

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1218 · prototype

```
bool FBlueprintDocumentationDetails::OnExcerptChangeEnabled() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042479)

Комментарий исходника

```
Accessor to evaluate if the current excerpt can be modified
```

<a id="sym-1042834"></a>

## FBlueprintDocumentationDetails::OnDocumentationLinkCommitted

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1221 · prototype

```
void FBlueprintDocumentationDetails::OnDocumentationLinkCommitted(const FText & InNewName,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042480)

Комментарий исходника

```
Handler for the documentation link being committed
```

<a id="sym-1042835"></a>

## FBlueprintDocumentationDetails::MakeExcerptViewWidget

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1224 · prototype

```
TSharedRef<ITableRow> FBlueprintDocumentationDetails::MakeExcerptViewWidget(TSharedPtr<FString> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042481)

Комментарий исходника

```
Generate table row for excerpt combo
```

<a id="sym-1042836"></a>

## FBlueprintDocumentationDetails::OnExcerptSelectionChanged

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1227 · prototype

```
void FBlueprintDocumentationDetails::OnExcerptSelectionChanged(TSharedPtr<FString> ProposedSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042482)

Комментарий исходника

```
Apply selection changes from the excerpt combo
```

<a id="sym-1042837"></a>

## FBlueprintDocumentationDetails::GenerateExcerptList

Source/Editor/Kismet/Private/BlueprintDetailsCustomization.h, строка 1230 · prototype

```
TSharedRef<SWidget> FBlueprintDocumentationDetails::GenerateExcerptList()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042483)

Комментарий исходника

```
Generate excerpt list widget from documentation page
```

<a id="sym-1042838"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/Kismet/Private/BlueprintDragDropMenuItem.cpp, строка 35 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogBlueprintDragDropMenuItem,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1042839"></a>

## FBlueprintDragDropMenuItem::FBlueprintDragDropMenuItem

Source/Editor/Kismet/Private/BlueprintDragDropMenuItem.cpp, строка 38 · function

```
FBlueprintDragDropMenuItem::FBlueprintDragDropMenuItem(FBlueprintActionContext const & Context,UBlueprintNodeSpawner const * SampleAction,int32 MenuGrouping,FText InNodeCategory,FText InMenuDesc,FText InToolTip)
```

AST · строки 38–43

```
39 Инициализирует — : FEdGraphSchemaAction(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), MenuGrouping)
41 Вызывает AppendAction(SampleAction)
42 Вызывает check(SampleAction != nullptr)
```

<a id="sym-1042840"></a>

## FBlueprintDragDropMenuItem::PerformAction

Source/Editor/Kismet/Private/BlueprintDragDropMenuItem.cpp, строка 46 · function

```
UEdGraphNode * FBlueprintDragDropMenuItem::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 46–51

```
49 Объявляет — FBlueprintActionMenuItem BlueprintActionItem(GetSampleAction());
50 Возвращает BlueprintActionItem.PerformAction(ParentGraph, FromPin, Location, bSelectNewNode)
```

<a id="sym-1042841"></a>

## FBlueprintDragDropMenuItem::PerformAction

Source/Editor/Kismet/Private/BlueprintDragDropMenuItem.cpp, строка 54 · function

```
UEdGraphNode * FBlueprintDragDropMenuItem::PerformAction(UEdGraph * ParentGraph,TArray<UEdGraphPin * > & FromPins,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 54–70

```
56 Объявляет — UEdGraphPin* FromPin = nullptr;
57 Если (FromPins.Num() > 0)
59   Записывает в FromPin значение FromPins[0]
62 Объявляет — UEdGraphNode* SpawnedNode = PerformAction(ParentGraph, FromPin, Location, bSelectNewNode);
64 Цикл — for (int32 PinIndex = 1; PinIndex < FromPins.Num(); ++PinIndex)
66   Вызывает SpawnedNode->AutowireNewNode(FromPins[PinIndex])
69 Возвращает SpawnedNode
```

<a id="sym-1042842"></a>

## FBlueprintDragDropMenuItem::AddReferencedObjects

Source/Editor/Kismet/Private/BlueprintDragDropMenuItem.cpp, строка 73 · function

```
void FBlueprintDragDropMenuItem::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 73–80

```
75 Вызывает FEdGraphSchemaAction::AddReferencedObjects(Collector)
79 Вызывает Collector.AddReferencedObjects(ActionSet)
```

<a id="sym-1042843"></a>

## FBlueprintDragDropMenuItem::AppendAction

Source/Editor/Kismet/Private/BlueprintDragDropMenuItem.cpp, строка 83 · function

```
void FBlueprintDragDropMenuItem::AppendAction(UBlueprintNodeSpawner const * Action)
```

Передаёт управление ActionSet.Add с аргументами Action. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает ActionSet.Add(Action)
```

<a id="sym-1042844"></a>

## FBlueprintDragDropMenuItem::GetMenuIcon

Source/Editor/Kismet/Private/BlueprintDragDropMenuItem.cpp, строка 89 · function

```
FSlateBrush const * FBlueprintDragDropMenuItem::GetMenuIcon(FSlateColor & ColorOut)
```

AST · строки 89–112

```
91 Объявляет — FSlateBrush const* IconBrush = nullptr;
92 Записывает в ColorOut значение FSlateColor(FLinearColor::White)
94 Объявляет — UBlueprintNodeSpawner const* SampleAction = GetSampleAction();
95 Если (UBlueprintDelegateNodeSpawner const* DelegateSpawner = Cast<UBlueprintDelegateNodeSpawner const>(SampleAction))
97   Записывает в IconBrush значение FAppStyle::GetBrush(TEXT("GraphEditor.Delegate_16x"))
99 Иначе
99   Если (UBlueprintVariableNodeSpawner const* VariableSpawner = Cast<UBlueprintVariableNodeSpawner const>(SampleAction))
101     Если (FProperty const* Property = VariableSpawner->GetVarProperty())
103       Объявляет — UStruct* const PropertyOwner = Property->GetOwnerChecked<UStruct>();
106       Объявляет — FSlateBrush const* Discarded = nullptr;
107       Объявляет — FSlateColor DiscardedColor;
108       Записывает в IconBrush значение FBlueprintEditor::GetVarIconAndColor(PropertyOwner, Property->GetFName(), ColorOut, Discarded, DiscardedColor)
111 Возвращает IconBrush
```

<a id="sym-1042845"></a>

## FBlueprintDragDropMenuItem::GetSampleAction

Source/Editor/Kismet/Private/BlueprintDragDropMenuItem.cpp, строка 115 · function

```
UBlueprintNodeSpawner const * FBlueprintDragDropMenuItem::GetSampleAction() const
```

AST · строки 115–119

```
117 Вызывает check(ActionSet.Num() > 0)
118 Возвращает *ActionSet.CreateConstIterator()
```

<a id="sym-1042846"></a>

## FBlueprintDragDropMenuItem::GetActionSet

Source/Editor/Kismet/Private/BlueprintDragDropMenuItem.cpp, строка 122 · function

```
TSet<UBlueprintNodeSpawner const * > const & FBlueprintDragDropMenuItem::GetActionSet() const
```

Возвращает результат ObjectPtrDecay с аргументами ActionSet. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 122–125

```
124 Возвращает ObjectPtrDecay(ActionSet)
```

<a id="sym-1042847"></a>

## FBlueprintDragDropMenuItem::OnDragged

Source/Editor/Kismet/Private/BlueprintDragDropMenuItem.cpp, строка 128 · function

```
TSharedPtr<FDragDropOperation> FBlueprintDragDropMenuItem::OnDragged(FNodeCreationAnalytic AnalyticsDelegate) const
```

AST · строки 128–157

```
130 Объявляет — TSharedPtr<FDragDropOperation> DragDropAction = nullptr;
132 Объявляет — UBlueprintNodeSpawner const* SampleAction = GetSampleAction();
133 Если (UBlueprintDelegateNodeSpawner const* DelegateSpawner = Cast<UBlueprintDelegateNodeSpawner const>(SampleAction))
135   Если (FMulticastDelegateProperty const* Property = DelegateSpawner->GetDelegateProperty())
137     Объявляет — UStruct* const PropertyOwner = Property->GetOwnerChecked<UStruct>();
138     Объявляет — TSharedRef<FDragDropOperation> DragDropOpRef = FKismetDelegateDragDropAction::New(nullptr, Property->GetFName(), PropertyOwner, AnalyticsDelegate);
139     Записывает в DragDropAction значение TSharedPtr<FDragDropOperation>(DragDropOpRef)
142 Иначе
142   Если (UBlueprintVariableNodeSpawner const* VariableSpawner = Cast<UBlueprintVariableNodeSpawner const>(SampleAction))
144     Если (FProperty const* Property = VariableSpawner->GetVarProperty())
146       Объявляет — UStruct* const PropertyOwner = Property->GetOwnerChecked<UStruct>();
147       Объявляет — TSharedRef<FDragDropOperation> DragDropOpRef = FKismetVariableDragDropAction::New(nullptr, Property->GetFName(), PropertyOwner, AnalyticsDelegate);
148       Записывает в DragDropAction значение TSharedPtr<FDragDropOperation>(DragDropOpRef)
152   Иначе
154     Вызывает UE_LOGF(LogBlueprintDragDropMenuItem, Warning, "Unhandled spawner type: '%ls'", *SampleAction->GetClass()->GetName())
156 Возвращает DragDropAction
```

<a id="sym-1042848"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 193 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogBlueprintEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1042849"></a>

## FSelectionDetailsSummoner::FSelectionDetailsSummoner

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 207 · function

```
FSelectionDetailsSummoner::FSelectionDetailsSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp)
```

AST · строки 207–217

```
208 Инициализирует — : FWorkflowTabFactory(FBlueprintEditorTabs::DetailsID, InHostingApp)
210 Записывает в TabLabel значение LOCTEXT("DetailsView_TabTitle", "Details")
211 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details")
213 Записывает в bIsSingleton значение true
215 Записывает в ViewMenuDescription значение LOCTEXT("DetailsView_MenuTitle", "Details")
216 Записывает в ViewMenuTooltip значение LOCTEXT("DetailsView_ToolTip", "Shows the details view")
```

<a id="sym-1042850"></a>

## FSelectionDetailsSummoner::CreateTabBody

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 219 · function

```
TSharedRef<SWidget> FSelectionDetailsSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 219–224

```
221 Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditorPtr = StaticCastSharedPtr<FBlueprintEditor>(HostingApp.Pin());
223 Возвращает BlueprintEditorPtr->GetInspector()
```

<a id="sym-1042851"></a>

## FSelectionDetailsSummoner::SpawnTab

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 226 · function

```
TSharedRef<SDockTab> FSelectionDetailsSummoner::SpawnTab(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 226–236

```
228 Объявляет — TSharedRef<SDockTab> Tab = FWorkflowTabFactory::SpawnTab(Info);
230 Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditorPtr = StaticCastSharedPtr<FBlueprintEditor>(HostingApp.Pin());
231 Вызывает BlueprintEditorPtr->GetInspector()->SetOwnerTab(Tab)
233 Вызывает BlueprintEditorPtr->GetInspector()->GetPropertyView()->SetHostTabManager(Info.TabManager)
235 Возвращает Tab
```

<a id="sym-1042852"></a>

## BlueprintEditorImpl::FImportedClassViewerFilterProxy::FImportedClassViewerFilterProxy

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 250 · function

```
BlueprintEditorImpl::FImportedClassViewerFilterProxy::FImportedClassViewerFilterProxy(TSharedPtr<IClassViewerFilter> InClassViewerFilter)
```

AST · строки 250–254

```
251 Инициализирует — : ClassViewerFilter(InClassViewerFilter) , bIsFilterEnabled(true)
253 Пустое тело функции.
```

<a id="sym-1042853"></a>

## BlueprintEditorImpl::FImportedClassViewerFilterProxy::IsClassAllowed

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 257 · function

```
bool BlueprintEditorImpl::FImportedClassViewerFilterProxy::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 257–270

```
259 Если (!GetDefault<UBlueprintEditorSettings>()->bEnableNamespaceFilteringFeatures)
261   Возвращает true
264 Если (bIsFilterEnabled && ClassViewerFilter.IsValid())
266   Возвращает ClassViewerFilter->IsClassAllowed(InInitOptions, InClass, InFilterFuncs)
269 Возвращает true
```

<a id="sym-1042854"></a>

## BlueprintEditorImpl::FImportedClassViewerFilterProxy::IsUnloadedClassAllowed

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 272 · function

```
bool BlueprintEditorImpl::FImportedClassViewerFilterProxy::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InBlueprint,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 272–285

```
274 Если (!GetDefault<UBlueprintEditorSettings>()->bEnableNamespaceFilteringFeatures)
276   Возвращает true
279 Если (bIsFilterEnabled && ClassViewerFilter.IsValid())
281   Возвращает ClassViewerFilter->IsUnloadedClassAllowed(InInitOptions, InBlueprint, InFilterFuncs)
284 Возвращает true
```

<a id="sym-1042855"></a>

## BlueprintEditorImpl::FImportedClassViewerFilterProxy::GetFilterOptions

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 287 · function

```
void BlueprintEditorImpl::FImportedClassViewerFilterProxy::GetFilterOptions(TArray<TSharedRef<FClassViewerFilterOption>> & OutFilterOptions)
```

AST · строки 287–304

```
289 Если (!GetDefault<UBlueprintEditorSettings>()->bEnableNamespaceFilteringFeatures)
291   Завершает вызов без значения
294 Если (!ToggleFilterOption.IsValid())
296   Записывает в ToggleFilterOption значение MakeShared<FClassViewerFilterOption>()
297   Записывает в ToggleFilterOption->bEnabled значение bIsFilterEnabled
298   Записывает в ToggleFilterOption->LabelText значение LOCTEXT("ClassViewerNamespaceFilterMenuOptionLabel", "Show Only Imported Types")
299   Записывает в ToggleFilterOption->ToolTipText значение LOCTEXT("ClassViewerNamespaceFilterMenuOptionToolTip", "Don't include non-imported class types.")
300   Записывает в ToggleFilterOption->OnOptionChanged значение FOnClassViewerFilterOptionChanged::CreateSP(this, &FImportedClassViewerFilterProxy::OnFilterOptionChanged)
303 Вызывает OutFilterOptions.Add(ToggleFilterOption.ToSharedRef())
```

<a id="sym-1042856"></a>

## BlueprintEditorImpl::FImportedClassViewerFilterProxy::OnFilterOptionChanged

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 307 · function

```
void BlueprintEditorImpl::FImportedClassViewerFilterProxy::OnFilterOptionChanged(bool bIsEnabled)
```

Выполняет присваивание bIsFilterEnabled из bIsEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 307–310

```
309 Записывает в bIsFilterEnabled значение bIsEnabled
```

<a id="sym-1042857"></a>

## BlueprintEditorImpl::FImportedPinTypeSelectorFilterProxy::DECLARE_MULTICAST_DELEGATE

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 326 · prototype

```
BlueprintEditorImpl::FImportedPinTypeSelectorFilterProxy::DECLARE_MULTICAST_DELEGATE(FOnFilterChanged)
```

Явное объявление · строки 326–326

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFilterChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1042858"></a>

## BlueprintEditorImpl::FImportedPinTypeSelectorFilterProxy::FImportedPinTypeSelectorFilterProxy

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 329 · function

```
BlueprintEditorImpl::FImportedPinTypeSelectorFilterProxy::FImportedPinTypeSelectorFilterProxy(TSharedPtr<IPinTypeSelectorFilter> InPinTypeSelectorFilter)
```

AST · строки 329–333

```
330 Инициализирует — : PinTypeSelectorFilter(InPinTypeSelectorFilter) , bIsFilterEnabled(true)
332 Пустое тело функции.
```

<a id="sym-1042859"></a>

## BlueprintEditorImpl::FImportedPinTypeSelectorFilterProxy::ShouldShowPinTypeTreeItem

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 336 · function

```
bool BlueprintEditorImpl::FImportedPinTypeSelectorFilterProxy::ShouldShowPinTypeTreeItem(FPinTypeTreeItem InItem) const
```

AST · строки 336–349

```
338 Если (!GetDefault<UBlueprintEditorSettings>()->bEnableNamespaceFilteringFeatures)
340   Возвращает true
343 Если (bIsFilterEnabled && PinTypeSelectorFilter.IsValid())
345   Возвращает PinTypeSelectorFilter->ShouldShowPinTypeTreeItem(InItem)
348 Возвращает true
```

<a id="sym-1042860"></a>

## BlueprintEditorImpl::FImportedPinTypeSelectorFilterProxy::RegisterOnFilterChanged

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 351 · function

```
FDelegateHandle BlueprintEditorImpl::FImportedPinTypeSelectorFilterProxy::RegisterOnFilterChanged(FSimpleDelegate InOnFilterChanged)
```

Возвращает результат OnFilterChanged.Add с аргументами InOnFilterChanged. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 351–354

```
353 Возвращает OnFilterChanged.Add(InOnFilterChanged)
```

<a id="sym-1042861"></a>

## BlueprintEditorImpl::FImportedPinTypeSelectorFilterProxy::UnregisterOnFilterChanged

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 356 · function

```
void BlueprintEditorImpl::FImportedPinTypeSelectorFilterProxy::UnregisterOnFilterChanged(FDelegateHandle InDelegateHandle)
```

Передаёт управление OnFilterChanged.Remove с аргументами InDelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 356–359

```
358 Вызывает OnFilterChanged.Remove(InDelegateHandle)
```

<a id="sym-1042862"></a>

## BlueprintEditorImpl::FImportedPinTypeSelectorFilterProxy::GetFilterOptionsWidget

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 361 · function

```
TSharedPtr<SWidget> BlueprintEditorImpl::FImportedPinTypeSelectorFilterProxy::GetFilterOptionsWidget()
```

AST · строки 361–380

```
363 Если (!GetDefault<UBlueprintEditorSettings>()->bEnableNamespaceFilteringFeatures)
365   Возвращает nullptr
368 Если (!FilterOptionsWidget.IsValid())
370   Операция — SAssignNew(FilterOptionsWidget, SCheckBox) .IsChecked(this, &FImportedPinTypeSelectorFilterProxy::IsFilterToggleChecked) .OnCheckStateChanged(this, &FImportedPinTypeSelectorFilterProxy::OnToggleFilter) [ SNew(STextBlock) .Text(LOCTEXT("PinTypeNamespaceFilterToggleOptionLabel", "Hide Non-Imported Types")) ]
379 Возвращает FilterOptionsWidget
```

<a id="sym-1042863"></a>

## BlueprintEditorImpl::FImportedPinTypeSelectorFilterProxy::IsFilterToggleChecked

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 383 · function

```
ECheckBoxState BlueprintEditorImpl::FImportedPinTypeSelectorFilterProxy::IsFilterToggleChecked() const
```

Выбирает возвращаемое выражение по условию bIsFilterEnabled. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 383–386

```
385 Возвращает bIsFilterEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1042864"></a>

## BlueprintEditorImpl::FImportedPinTypeSelectorFilterProxy::OnToggleFilter

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 388 · function

```
void BlueprintEditorImpl::FImportedPinTypeSelectorFilterProxy::OnToggleFilter(ECheckBoxState NewState)
```

AST · строки 388–394

```
390 Записывает в bIsFilterEnabled значение (NewState == ECheckBoxState::Checked)
393 Вызывает OnFilterChanged.Broadcast()
```

<a id="sym-1042865"></a>

## BlueprintEditorImpl::FPermissionsPinTypeSelectorFilter::FPermissionsPinTypeSelectorFilter

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 414 · function

```
BlueprintEditorImpl::FPermissionsPinTypeSelectorFilter::FPermissionsPinTypeSelectorFilter(TConstArrayView<UBlueprint * > InBlueprints)
```

AST · строки 414–423

```
416 Объявляет — FAssetReferenceFilterContext Context;
417 Перебор — for (UBlueprint* Blueprint : InBlueprints)
419   Вызывает Context.AddReferencingAsset(FAssetData(Blueprint))
422 Записывает в AssetReferenceFilter значение GEditor->MakeAssetReferenceFilter(Context)
```

<a id="sym-1042866"></a>

## BlueprintEditorImpl::FPermissionsPinTypeSelectorFilter::ShouldShowPinTypeTreeItem

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 426 · function

```
bool BlueprintEditorImpl::FPermissionsPinTypeSelectorFilter::ShouldShowPinTypeTreeItem(FPinTypeTreeItem InItem) const
```

AST · строки 426–451

```
428 Объявляет — FTopLevelAssetPath TopLevelAssetPath;
429 Объявляет — const FAssetData& AssetData = InItem->GetCachedAssetData();
430 Если (AssetData.IsValid())
432   Записывает в TopLevelAssetPath значение FTopLevelAssetPath(AssetData.PackageName, AssetData.AssetName)
436 Если (!FBlueprintActionDatabase::IsPinTypeAllowed(InItem->GetPinTypeNoResolve(), TopLevelAssetPath))
438   Возвращает false
442 Если (AssetReferenceFilter.IsValid() && AssetData.IsValid())
444   Если (!AssetReferenceFilter->PassesFilter(AssetData))
446     Возвращает false
450 Возвращает true
```

<a id="sym-1042867"></a>

## BlueprintEditorImpl::GraphHasUserPlacedNodes

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 465 · prototype

```
bool BlueprintEditorImpl::GraphHasUserPlacedNodes(UEdGraph const * InGraph)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042875)

Комментарий исходника

```
Utility function that will check to see if the specified graph has any 
nodes other than those that come default, pre-placed, in the graph.

@param  InGraph  The graph to check.
@return True if the graph has any nodes added by the user, otherwise false.
```

<a id="sym-1042868"></a>

## BlueprintEditorImpl::GraphHasDefaultNode

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 474 · prototype

```
bool BlueprintEditorImpl::GraphHasDefaultNode(UEdGraph const * InGraph)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042876)

Комментарий исходника

```
Utility function that will check to see if the specified graph has any
nodes that were default, pre-placed, in the graph.

@param  InGraph  The graph to check.
@return True if the graph has any pre-placed nodes, otherwise false.
```

<a id="sym-1042869"></a>

## BlueprintEditorImpl::SetSaveOnCompileSetting

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 482 · prototype

```
void BlueprintEditorImpl::SetSaveOnCompileSetting(ESaveOnCompile NewSetting)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042877)

Комментарий исходника

```
Utility function that will set the global save-on-compile setting to the
specified value.

@param  NewSetting	The new save-on-compile setting that you want applied.
```

<a id="sym-1042870"></a>

## BlueprintEditorImpl::IsSaveOnCompileOptionSet

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 492 · prototype

```
bool BlueprintEditorImpl::IsSaveOnCompileOptionSet(TWeakPtr<FBlueprintEditor> Editor,ESaveOnCompile Option)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042878)

Комментарий исходника

```
Utility function used to determine what save-on-compile setting should be 
presented to the user.

@param  Editor	The editor currently querying for the setting value.
@param  Option	The setting to check for.
@return False if the option isn't set, or if the save-on-compile is disabled for the blueprint being edited (otherwise true).
```

<a id="sym-1042871"></a>

## BlueprintEditorImpl::ToggleJumpToErrorNodeSetting

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 495 · prototype

```
void BlueprintEditorImpl::ToggleJumpToErrorNodeSetting()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042879)

Комментарий исходника

```
Flips the value of the editor's "JumpToNodeErrors" setting.
```

<a id="sym-1042872"></a>

## BlueprintEditorImpl::IsJumpToErrorNodeOptionSet

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 503 · prototype

```
bool BlueprintEditorImpl::IsJumpToErrorNodeOptionSet()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042880)

Комментарий исходника

```
Utility function that will check to see if the "Jump to Error Nodes" 
setting is enabled.

@return True if UBlueprintEditorSettings::bJumpToNodeErrors is set, otherwise false.
```

<a id="sym-1042873"></a>

## BlueprintEditorImpl::FindNodeWithError

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 512 · prototype

```
UEdGraphNode * BlueprintEditorImpl::FindNodeWithError(UBlueprint * Blueprint,EMessageSeverity::Type Severity=EMessageSeverity::Error)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042881)

Комментарий исходника

```
Searches through a blueprint, looking for the most severe error'ing node.

@param  Blueprint	The blueprint to search through.
@param  Severity		Defines the severity of the error/warning to search for.
@return The first node found with the specified error.
```

<a id="sym-1042874"></a>

## BlueprintEditorImpl::FindNodeWithError

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 521 · prototype

```
UEdGraphNode * BlueprintEditorImpl::FindNodeWithError(FCompilerResultsLog const & ErrorLog,EMessageSeverity::Type Severity=EMessageSeverity::Error)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042882)

Комментарий исходника

```
Searches through an error log, looking for the most severe error'ing node.

@param  ErrorLog		The error log you want to search through.
@param  Severity		Defines the severity of the error/warning to search for.
@return The first node found with the specified error.
```

<a id="sym-1042875"></a>

## BlueprintEditorImpl::GraphHasUserPlacedNodes

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 524 · function

```
bool BlueprintEditorImpl::GraphHasUserPlacedNodes(UEdGraph const * InGraph)
```

AST · строки 524–543

```
526 Объявляет — bool bHasUserPlacedNodes = false;
528 Перебор — for (UEdGraphNode const* Node : InGraph->Nodes)
530   Если (Node == nullptr)
532     Переходит к следующей итерации — continue;
535   Если (!Node->GetPackage()->GetMetaData().HasValue(Node, FNodeMetadata::DefaultGraphNode))
537     Записывает в bHasUserPlacedNodes значение true
538     Выходит из ближайшего цикла или switch — break;
542 Возвращает bHasUserPlacedNodes
```

<a id="sym-1042876"></a>

## BlueprintEditorImpl::GraphHasDefaultNode

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 545 · function

```
bool BlueprintEditorImpl::GraphHasDefaultNode(UEdGraph const * InGraph)
```

AST · строки 545–564

```
547 Объявляет — bool bHasDefaultNodes = false;
549 Перебор — for (UEdGraphNode const* Node : InGraph->Nodes)
551   Если (Node == nullptr)
553     Переходит к следующей итерации — continue;
556   Если (Node->GetPackage()->GetMetaData().HasValue(Node, FNodeMetadata::DefaultGraphNode) && Node->IsNodeEnabled())
558     Записывает в bHasDefaultNodes значение true
559     Выходит из ближайшего цикла или switch — break;
563 Возвращает bHasDefaultNodes
```

<a id="sym-1042877"></a>

## BlueprintEditorImpl::SetSaveOnCompileSetting

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 566 · function

```
void BlueprintEditorImpl::SetSaveOnCompileSetting(ESaveOnCompile NewSetting)
```

AST · строки 566–571

```
568 Объявляет — UBlueprintEditorSettings* Settings = GetMutableDefault<UBlueprintEditorSettings>();
569 Записывает в Settings->SaveOnCompile значение NewSetting
570 Вызывает Settings->SaveConfig()
```

<a id="sym-1042878"></a>

## BlueprintEditorImpl::IsSaveOnCompileOptionSet

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 573 · function

```
bool BlueprintEditorImpl::IsSaveOnCompileOptionSet(TWeakPtr<FBlueprintEditor> Editor,ESaveOnCompile Option)
```

AST · строки 573–588

```
575 Объявляет — const UBlueprintEditorSettings* Settings = GetDefault<UBlueprintEditorSettings>();
577 Объявляет — ESaveOnCompile CurrentSetting = Settings->SaveOnCompile;
578 Если (!Editor.IsValid() || !Editor.Pin()->IsSaveOnCompileEnabled())
584   Записывает в CurrentSetting значение SoC_Never
587 Возвращает (CurrentSetting == Option)
```

<a id="sym-1042879"></a>

## BlueprintEditorImpl::ToggleJumpToErrorNodeSetting

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 590 · function

```
void BlueprintEditorImpl::ToggleJumpToErrorNodeSetting()
```

AST · строки 590–595

```
592 Объявляет — UBlueprintEditorSettings* Settings = GetMutableDefault<UBlueprintEditorSettings>();
593 Записывает в Settings->bJumpToNodeErrors значение !Settings->bJumpToNodeErrors
594 Вызывает Settings->SaveConfig()
```

<a id="sym-1042880"></a>

## BlueprintEditorImpl::IsJumpToErrorNodeOptionSet

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 597 · function

```
bool BlueprintEditorImpl::IsJumpToErrorNodeOptionSet()
```

AST · строки 597–601

```
599 Объявляет — const UBlueprintEditorSettings* Settings = GetDefault<UBlueprintEditorSettings>();
600 Возвращает Settings->bJumpToNodeErrors
```

<a id="sym-1042881"></a>

## BlueprintEditorImpl::FindNodeWithError

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 603 · function

```
UEdGraphNode * BlueprintEditorImpl::FindNodeWithError(UBlueprint * Blueprint,EMessageSeverity::Type Severity)
```

AST · строки 603–627

```
605 Объявляет — TArray<UEdGraph*> Graphs;
606 Вызывает Blueprint->GetAllGraphs(Graphs)
608 Объявляет — UEdGraphNode* ChoiceNode = nullptr;
609 Перебор — for (UEdGraph* Graph : Graphs)
611   Перебор — for (UEdGraphNode* Node : Graph->Nodes)
613     Если (Node && Node->bHasCompilerMessage && !Node->ErrorMsg.IsEmpty() && (Node->ErrorType <= Severity))
615       Если ((ChoiceNode == nullptr) || (ChoiceNode->ErrorType > Node->ErrorType))
617         Записывает в ChoiceNode значение Node
618         Если (ChoiceNode->ErrorType == 0)
620           Выходит из ближайшего цикла или switch — break;
626 Возвращает ChoiceNode
```

<a id="sym-1042882"></a>

## BlueprintEditorImpl::FindNodeWithError

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 629 · function

```
UEdGraphNode * BlueprintEditorImpl::FindNodeWithError(FCompilerResultsLog const & ErrorLog,EMessageSeverity::Type Severity)
```

AST · строки 629–649

```
631 Объявляет — UEdGraphNode* ChoiceNode = nullptr;
632 Перебор — for (TWeakObjectPtr<UEdGraphNode> NodePtr : ErrorLog.AnnotatedNodes)
634   Объявляет — UEdGraphNode* Node = NodePtr.Get();
635   Если ((Node != nullptr) && (Node->ErrorType <= Severity))
637     Если ((ChoiceNode == nullptr) || (Node->ErrorType < ChoiceNode->ErrorType))
639       Записывает в ChoiceNode значение Node
640       Если (ChoiceNode->ErrorType == 0)
642         Выходит из ближайшего цикла или switch — break;
648 Возвращает ChoiceNode
```

<a id="sym-1042883"></a>

## FBlueprintEditor::IsASubGraph

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 659 · function

```
bool FBlueprintEditor::IsASubGraph(const UEdGraph * GraphPtr)
```

AST · строки 659–670

```
661 Если ( GraphPtr && GraphPtr->GetOuter() )
664   Если ( GraphPtr->GetOuter()->IsA( UK2Node_Composite::StaticClass() ) )
666     Возвращает true
669 Возвращает false
```

<a id="sym-1042884"></a>

## FBlueprintEditor::GetGlyphForGraph

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 673 · function

```
const FSlateBrush * FBlueprintEditor::GetGlyphForGraph(const UEdGraph * Graph,bool bInLargeIcon)
```

AST · строки 673–759

```
675 Объявляет — const FSlateBrush* ReturnValue = FAppStyle::GetBrush( bInLargeIcon ? TEXT("GraphEditor.Function_24x") : TEXT("GraphEditor.Function_16x") );
677 Вызывает check(Graph != nullptr)
678 Объявляет — const UEdGraphSchema* Schema = Graph->GetSchema();
679 Если (Schema != nullptr)
681   Объявляет — const EGraphType GraphType = Schema->GetGraphType(Graph);
682   Выбор ветви — switch (GraphType)
684     Ветка default
685     Ветка GT_StateMachine
687       Записывает в ReturnValue значение FAppStyle::GetBrush( bInLargeIcon ? TEXT("GraphEditor.StateMachine_24x") : TEXT("GraphEditor.StateMachine_16x") )
689       Выходит из ближайшего цикла или switch — break;
690     Ветка GT_Function
692       Если ( Graph->IsA(UAnimationTransitionGraph::StaticClass()) )
694         Объявляет — UObject* GraphOuter = Graph->GetOuter();
695         Если ( GraphOuter != nullptr && GraphOuter->IsA(UAnimStateConduitNode::StaticClass()) )
697           Записывает в ReturnValue значение FAppStyle::GetBrush( bInLargeIcon ? TEXT("GraphEditor.Conduit_24x") : TEXT("GraphEditor.Conduit_16x") )
699         Иначе
701           Записывает в ReturnValue значение FAppStyle::GetBrush( bInLargeIcon ? TEXT("GraphEditor.Rule_24x") : TEXT("GraphEditor.Rule_16x") )
704       Иначе
707         Если ( IsASubGraph( Graph ) )
709           Записывает в ReturnValue значение FAppStyle::GetBrush( bInLargeIcon ? TEXT("GraphEditor.SubGraph_24x") : TEXT("GraphEditor.SubGraph_16x") )
711         Иначе
713           Записывает в ReturnValue значение FAppStyle::GetBrush( bInLargeIcon ? TEXT("GraphEditor.Function_24x") : TEXT("GraphEditor.Function_16x") )
717       Выходит из ближайшего цикла или switch — break;
718     Ветка GT_Macro
720       Записывает в ReturnValue значение FAppStyle::GetBrush( bInLargeIcon ? TEXT("GraphEditor.Macro_24x") : TEXT("GraphEditor.Macro_16x") )
722       Выходит из ближайшего цикла или switch — break;
723     Ветка GT_Ubergraph
725       Записывает в ReturnValue значение FAppStyle::GetBrush( bInLargeIcon ? TEXT("GraphEditor.EventGraph_24x") : TEXT("GraphEditor.EventGraph_16x") )
727       Выходит из ближайшего цикла или switch — break;
728     Ветка GT_Animation
730       Если ( Graph->IsA(UAnimationStateGraph::StaticClass()) )
732         Записывает в ReturnValue значение FAppStyle::GetBrush( bInLargeIcon ? TEXT("GraphEditor.State_24x") : TEXT("GraphEditor.State_16x") )
734       Иначе
734         Если ( Graph->IsA(UBlendSpaceGraph::StaticClass()) )
736           Записывает в ReturnValue значение FAppStyle::GetBrush(TEXT("BlendSpace.Graph") )
738         Иначе
738           Если ( Graph->IsA(UAnimationBlendSpaceSampleGraph::StaticClass()) )
740             Записывает в ReturnValue значение FAppStyle::GetBrush(TEXT("BlendSpace.SampleGraph") )
742           Иначе
745             Если ( Graph->InterfaceGuid.IsValid() )
747               Записывает в ReturnValue значение FAppStyle::GetBrush(bInLargeIcon ? TEXT("GraphEditor.Function_24x") : TEXT("GraphEditor.Function_16x"))
749             Иначе
751               Записывает в ReturnValue значение FAppStyle::GetBrush(bInLargeIcon ? TEXT("GraphEditor.Animation_24x") : TEXT("GraphEditor.Animation_16x"))
758 Возвращает ReturnValue
```

<a id="sym-1042885"></a>

## FBlueprintEditor::GetVarIconAndColor

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 761 · function

```
FSlateBrush const * FBlueprintEditor::GetVarIconAndColor(const UStruct * VarScope,FName VarName,FSlateColor & IconColorOut,FSlateBrush const * & SecondaryBrushOut,FSlateColor & SecondaryColorOut)
```

AST · строки 761–770

```
763 Записывает в SecondaryBrushOut значение nullptr
764 Если (VarScope != nullptr)
766   Объявляет — FProperty* Property = FindFProperty<FProperty>(VarScope, VarName);
767   Возвращает GetVarIconAndColorFromProperty(Property, IconColorOut, SecondaryBrushOut, SecondaryColorOut)
769 Возвращает FAppStyle::GetBrush(TEXT("Kismet.AllClasses.VariableIcon"))
```

<a id="sym-1042886"></a>

## FBlueprintEditor::GetVarIconAndColorFromProperty

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 772 · function

```
FSlateBrush const * FBlueprintEditor::GetVarIconAndColorFromProperty(const FProperty * Property,FSlateColor & IconColorOut,FSlateBrush const * & SecondaryBrushOut,FSlateColor & SecondaryColorOut)
```

AST · строки 772–786

```
774 Записывает в SecondaryBrushOut значение nullptr
775 Если (Property != nullptr)
777   Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
779   Объявляет — FEdGraphPinType PinType;
780   Если (K2Schema->ConvertPropertyToPinType(Property, PinType))
782     Возвращает GetVarIconAndColorFromPinType(PinType, IconColorOut, SecondaryBrushOut, SecondaryColorOut)
785 Возвращает FAppStyle::GetBrush(TEXT("Kismet.AllClasses.VariableIcon"))
```

<a id="sym-1042887"></a>

## FBlueprintEditor::GetVarIconAndColorFromPinType

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 788 · function

```
FSlateBrush const * FBlueprintEditor::GetVarIconAndColorFromPinType(const FEdGraphPinType & PinType,FSlateColor & IconColorOut,FSlateBrush const * & SecondaryBrushOut,FSlateColor & SecondaryColorOut)
```

AST · строки 788–796

```
791 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
792 Записывает в IconColorOut значение K2Schema->GetPinTypeColor(PinType)
793 Записывает в SecondaryBrushOut значение FBlueprintEditorUtils::GetSecondaryIconFromPin(PinType)
794 Записывает в SecondaryColorOut значение K2Schema->GetSecondaryPinTypeColor(PinType)
795 Возвращает FBlueprintEditorUtils::GetIconFromPin(PinType)
```

<a id="sym-1042888"></a>

## FBlueprintEditor::IsInAScriptingMode

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 798 · function

```
bool FBlueprintEditor::IsInAScriptingMode() const
```

AST · строки 798–801

```
800 Возвращает IsModeCurrent(FBlueprintEditorApplicationModes::StandardBlueprintEditorMode) || IsModeCurrent(FBlueprintEditorApplicationModes::BlueprintMacroMode)
```

<a id="sym-1042889"></a>

## FBlueprintEditor::CreateEditorModeManager

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 803 · function

```
void FBlueprintEditor::CreateEditorModeManager()
```

AST · строки 803–806

```
805 Записывает в EditorModeManager значение MakeShared<FAssetEditorModeManager>()
```

<a id="sym-1042890"></a>

## FBlueprintEditor::OnRequestClose

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 808 · function

```
bool FBlueprintEditor::OnRequestClose(EAssetEditorCloseReason InCloseReason)
```

Возвращает результат FWorkflowCentricApplication::OnRequestClose с аргументами InCloseReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 808–811

```
810 Возвращает FWorkflowCentricApplication::OnRequestClose(InCloseReason)
```

<a id="sym-1042891"></a>

## FBlueprintEditor::OnClose

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 813 · function

```
void FBlueprintEditor::OnClose()
```

AST · строки 813–839

```
815 Объявляет — UTypedElementSelectionSet* SelectionSet = GetEditorModeManager().GetEditorSelectionSet();
816 Объявляет — const bool bHasSelectionSet = SelectionSet != nullptr;
817 Если (bHasSelectionSet)
819   Вызывает SelectionSet->ClearSelection(FTypedElementSelectionOptions())
823 Объявляет — TSharedPtr<SDockTab> FindResultsTab = TabManager->FindExistingLiveTab(FBlueprintEditorTabs::FindResultsID);
824 Если (FindResultsTab.IsValid() && !IsInAScriptingMode())
826   Вызывает FindResultsTab->RequestCloseTab()
830 Объявляет — TSharedPtr<SDockTab> ReplaceRefsTab = TabManager->FindExistingLiveTab(FBlueprintEditorTabs::ReplaceNodeReferencesID);
831 Если (ReplaceRefsTab.IsValid())
833   Вызывает ReplaceRefsTab->RequestCloseTab()
836 Записывает в bEditorMarkedAsClosed значение true
838 Вызывает FWorkflowCentricApplication::OnClose()
```

<a id="sym-1042892"></a>

## FBlueprintEditor::AddViewportOverlayWidget

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 841 · function

```
void FBlueprintEditor::AddViewportOverlayWidget(TSharedRef<SWidget> InViewportOverlayWidget,int32 ZOrder)
```

AST · строки 841–847

```
843 Если (SubobjectViewport.IsValid())
845   Вызывает SubobjectViewport->AddOverlayWidget(InViewportOverlayWidget, ZOrder)
```

<a id="sym-1042893"></a>

## FBlueprintEditor::RemoveViewportOverlayWidget

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 849 · function

```
void FBlueprintEditor::RemoveViewportOverlayWidget(TSharedRef<SWidget> InViewportOverlayWidget)
```

AST · строки 849–855

```
851 Если (SubobjectViewport.IsValid())
853   Вызывает SubobjectViewport->RemoveOverlayWidget(InViewportOverlayWidget)
```

<a id="sym-1042894"></a>

## FBlueprintEditor::InEditingMode

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 857 · function

```
bool FBlueprintEditor::InEditingMode() const
```

AST · строки 857–921

```
859 Объявляет — UBlueprint* Blueprint = GetBlueprintObj();
860 Если (!FSlateApplication::Get().InKismetDebuggingMode())
862   Если (!IsPlayInEditorActive())
864     Возвращает true
866   Иначе
868     Если (Blueprint)
870       Если (Blueprint->CanAlwaysRecompileWhilePlayingInEditor())
872         Возвращает true
874       Иначе
876         Если (ModifyDuringPIEStatus == ESafeToModifyDuringPIEStatus::Unknown)
879           Записывает в ModifyDuringPIEStatus значение ESafeToModifyDuringPIEStatus::Safe
881           Объявляет — auto CheckClassList = [](UClass* TestClass, const TArray<TSoftClassPtr<UObject>>& ClassList) { for (const TSoftClassPtr<UObject>& SoftBaseClass : ClassList) { // Safe to call Get() instead of doing a load, as we can't possibly be derived from an unloaded class if (UClass* BaseClass = SoftBaseClass.Get()) { if (TestClass->IsChildOf(BaseClass)) { return true; } } } return false; };
897           Объявляет — UClass* TestClass = Blueprint->GeneratedClass;
898           Если (!TestClass)
902             Записывает в TestClass значение Blueprint->ParentClass
904           Если (TestClass)
906             Если (CheckClassList(TestClass, GetDefault<UBlueprintEditorSettings>()->BaseClassesToDisallowRecompilingDuringPlayInEditor) || CheckClassList(TestClass, GetDefault<UBlueprintEditorProjectSettings>()->BaseClassesToDisallowRecompilingDuringPlayInEditor))
909               Записывает в ModifyDuringPIEStatus значение ESafeToModifyDuringPIEStatus::NotSafe
914         Возвращает ModifyDuringPIEStatus == ESafeToModifyDuringPIEStatus::Safe
920 Возвращает false
```

<a id="sym-1042895"></a>

## FBlueprintEditor::InEditingMode::__anone448290e0102

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 882 · function

```
FBlueprintEditor::InEditingMode::__anone448290e0102(UClass* TestClass, const TArray<TSoftClassPtr<UObject>>& ClassList)
```

Лямбда AST · строки 882–895

```
881 Захват лямбды — []
883 Перебор — for (const TSoftClassPtr<UObject>& SoftBaseClass : ClassList)
886   Если (UClass* BaseClass = SoftBaseClass.Get())
888     Если (TestClass->IsChildOf(BaseClass))
890       Возвращает true
894 Возвращает false
```

<a id="sym-1042896"></a>

## FBlueprintEditor::IsCompilingEnabled

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 923 · function

```
bool FBlueprintEditor::IsCompilingEnabled() const
```

AST · строки 923–927

```
925 Объявляет — UBlueprint* Blueprint = GetBlueprintObj();
926 Возвращает Blueprint && Blueprint->BlueprintType != BPTYPE_MacroLibrary && InEditingMode()
```

<a id="sym-1042897"></a>

## FBlueprintEditor::IsPlayInEditorActive

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 929 · function

```
bool FBlueprintEditor::IsPlayInEditorActive() const
```

Результат определяет оператор != для левого операнда GEditor->PlayWorld и правого операнда nullptr.

AST · строки 929–932

```
931 Возвращает GEditor->PlayWorld != nullptr
```

<a id="sym-1042898"></a>

## FBlueprintEditor::IsDebuggerVisible

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 934 · function

```
EVisibility FBlueprintEditor::IsDebuggerVisible() const
```

AST · строки 934–937

```
936 Возвращает IsPlayInEditorActive() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1042899"></a>

## FBlueprintEditor::GetNumberOfSelectedNodes

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 939 · function

```
int32 FBlueprintEditor::GetNumberOfSelectedNodes() const
```

AST · строки 939–942

```
941 Возвращает GetSelectedNodes().Num()
```

<a id="sym-1042900"></a>

## FBlueprintEditor::GetSelectedNodes

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 944 · function

```
FGraphPanelSelectionSet FBlueprintEditor::GetSelectedNodes() const
```

AST · строки 944–953

```
946 Объявляет — FGraphPanelSelectionSet CurrentSelection;
947 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
948 Если (FocusedGraphEd.IsValid())
950   Записывает в CurrentSelection значение FocusedGraphEd->GetSelectedNodes()
952 Возвращает CurrentSelection
```

<a id="sym-1042901"></a>

## FBlueprintEditor::GetSingleSelectedNode

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 955 · function

```
UEdGraphNode * FBlueprintEditor::GetSingleSelectedNode() const
```

AST · строки 955–959

```
957 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
958 Возвращает (SelectedNodes.Num() == 1) ? Cast<UEdGraphNode>(*SelectedNodes.CreateConstIterator()) : nullptr
```

<a id="sym-1042902"></a>

## FBlueprintEditor::AnalyticsTrackNodeEvent

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 961 · function

```
void FBlueprintEditor::AnalyticsTrackNodeEvent(UBlueprint * Blueprint,UEdGraphNode * GraphNode,bool bNodeDelete) const
```

AST · строки 961–999

```
963 Если (Blueprint && GraphNode && FEngineAnalytics::IsAvailable())
966   Объявляет — const FString EditorName = Cast<UAnimBlueprint>(Blueprint) != nullptr ? TEXT("Persona") : TEXT("BlueprintEditor");
969   Объявляет — const UGeneralProjectSettings& ProjectSettings = *GetDefault<UGeneralProjectSettings>();
970   Объявляет — FString ProjectID = ProjectSettings.ProjectID.ToString();
971   Объявляет — TArray<FAnalyticsEventAttribute> NodeAttributes;
972   Вызывает NodeAttributes.Add(FAnalyticsEventAttribute(TEXT("ProjectId"), ProjectID))
973   Вызывает NodeAttributes.Add(FAnalyticsEventAttribute(TEXT("BlueprintId"), Blueprint->GetBlueprintGuid().ToString()))
974   Объявляет — TArray<TKeyValuePair<FString, FString>> Attributes;
976   Если (UK2Node* K2Node = Cast<UK2Node>(GraphNode))
978     Вызывает K2Node->GetNodeAttributes(Attributes)
980   Иначе
980     Если (UEdGraphNode_Comment* CommentNode = Cast<UEdGraphNode_Comment>(GraphNode))
982       Вызывает Attributes.Add(TKeyValuePair<FString, FString>(TEXT("Type"), TEXT("Comment")))
983       Вызывает Attributes.Add(TKeyValuePair<FString, FString>(TEXT("Class"), CommentNode->GetClass()->GetName()))
984       Вызывает Attributes.Add(TKeyValuePair<FString, FString>(TEXT("Name"), CommentNode->GetName()))
986   Если (Attributes.Num() > 0)
989     Перебор — for (const TKeyValuePair<FString, FString>& Attribute : Attributes)
991       Вызывает NodeAttributes.Add(FAnalyticsEventAttribute(Attribute.Key, Attribute.Value))
994     Объявляет — FString EventType = bNodeDelete ? FString::Printf(TEXT("Editor.Usage.%s.NodeDeleted"), *EditorName) : FString::Printf(TEXT("Editor.Usage.%s.NodeCreated"), *EditorName);
996     Вызывает FEngineAnalytics::GetProvider().RecordEvent(EventType, NodeAttributes)
```

<a id="sym-1042903"></a>

## FBlueprintEditor::AnalyticsTrackCompileEvent

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 1001 · function

```
void FBlueprintEditor::AnalyticsTrackCompileEvent(UBlueprint * Blueprint,int32 NumErrors,int32 NumWarnings) const
```

AST · строки 1001–1023

```
1003 Если (Blueprint && FEngineAnalytics::IsAvailable())
1006   Объявляет — const FString EditorName = Cast<UAnimBlueprint>(Blueprint) != nullptr ? TEXT("Persona") : TEXT("BlueprintEditor");
1009   Объявляет — const UGeneralProjectSettings& ProjectSettings = *GetDefault<UGeneralProjectSettings>();
1010   Объявляет — FString ProjectID = ProjectSettings.ProjectID.ToString();
1012   Объявляет — const bool bSuccess = NumErrors == 0;
1013   Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
1014   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("ProjectId"), ProjectID))
1015   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("BlueprintId"), Blueprint->GetBlueprintGuid().ToString()))
1016   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Success"), bSuccess? TEXT("True") : TEXT("False")))
1017   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("NumErrors"), FString::FromInt(NumErrors)))
1018   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("NumWarnings"), FString::FromInt(NumWarnings)))
1021   Вызывает FEngineAnalytics::GetProvider().RecordEvent(FString::Printf(TEXT("Editor.Usage.%s.Compile"), *EditorName), Attributes)
```

<a id="sym-1042904"></a>

## FBlueprintEditor::GetPinTypeSelectorFilters

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 1025 · function

```
void FBlueprintEditor::GetPinTypeSelectorFilters(TArray<TSharedPtr<IPinTypeSelectorFilter>> & OutFilters) const
```

AST · строки 1025–1029

```
1027 Вызывает OutFilters.Add(ImportedPinTypeSelectorFilter)
1028 Вызывает OutFilters.Add(PermissionsPinTypeSelectorFilter)
```

<a id="sym-1042905"></a>

## FBlueprintEditor::RefreshEditors

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 1031 · function

```
void FBlueprintEditor::RefreshEditors(ERefreshBlueprintEditorReason::Type Reason)
```

AST · строки 1031–1110

```
1033 Объявляет — bool bForceFocusOnSelectedNodes = false;
1035 Если (CurrentUISelection == SelectionState_MyBlueprint)
1039 Иначе
1039   Если (CurrentUISelection == SelectionState_Components)
1041     Если (SubobjectEditor.IsValid())
1043       Вызывает SubobjectEditor->RefreshSelectionDetails()
1046   Иначе
1046     Если (CurrentUISelection == SelectionState_Graph)
1048       Записывает в bForceFocusOnSelectedNodes значение true
1050     Иначе
1050       Если (CurrentUISelection == SelectionState_ClassSettings)
1054       Иначе
1054         Если (CurrentUISelection == SelectionState_ClassDefaults)
1056           Вызывает StartEditingDefaults(/*bAutoFocus=*/ false, true)
1060 Вызывает DocumentManager->CleanInvalidTabs()
1064 Если (Reason != ERefreshBlueprintEditorReason::BlueprintCompiled)
1066   Вызывает DocumentManager->RefreshAllTabs()
1068   Записывает в bForceFocusOnSelectedNodes значение true
1071 Если (bForceFocusOnSelectedNodes)
1073   Вызывает FocusInspectorOnGraphSelection(GetSelectedNodes(), /*bForceRefresh=*/ true)
1076 Если (ReplaceReferencesWidget.IsValid())
1078   Вызывает ReplaceReferencesWidget->Refresh()
1081 Если (MyBlueprintWidget.IsValid())
1083   Вызывает MyBlueprintWidget->Refresh()
1086 Если (SubobjectEditor.IsValid())
1088   Вызывает SubobjectEditor->RefreshComponentTypesList()
1089   Вызывает SubobjectEditor->UpdateTree()
1092   Вызывает UpdateSubobjectPreview()
1095 Если (BookmarksWidget.IsValid())
1097   Вызывает BookmarksWidget->RefreshBookmarksTree()
1106 Вызывает RefreshStandAloneDefaultsEditor()
1109 Вызывает BroadcastRefresh()
```

<a id="sym-1042906"></a>

## FBlueprintEditor::RefreshMyBlueprint

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 1112 · function

```
void FBlueprintEditor::RefreshMyBlueprint()
```

AST · строки 1112–1118

```
1114 Если (MyBlueprintWidget.IsValid())
1116   Вызывает MyBlueprintWidget->Refresh()
```

<a id="sym-1042907"></a>

## FBlueprintEditor::RefreshInspector

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 1120 · function

```
void FBlueprintEditor::RefreshInspector()
```

AST · строки 1120–1126

```
1122 Если (Inspector.IsValid())
1124   Вызывает Inspector->GetPropertyView()->ForceRefresh()
```

<a id="sym-1042908"></a>

## FBlueprintEditor::SetUISelectionState

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 1128 · function

```
void FBlueprintEditor::SetUISelectionState(FName SelectionOwner)
```

AST · строки 1128–1136

```
1130 Если ( SelectionOwner != CurrentUISelection )
1132   Вызывает ClearSelectionStateFor(CurrentUISelection)
1134   Записывает в CurrentUISelection значение SelectionOwner
```

<a id="sym-1042909"></a>

## FBlueprintEditor::AddToSelection

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 1138 · function

```
void FBlueprintEditor::AddToSelection(UEdGraphNode * InNode)
```

AST · строки 1138–1141

```
1140 Вызывает FocusedGraphEdPtr.Pin()->SetNodeSelection(InNode, true)
```

<a id="sym-1042910"></a>

## FBlueprintEditor::ClearSelectionStateFor

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 1143 · function

```
void FBlueprintEditor::ClearSelectionStateFor(FName SelectionOwner)
```

AST · строки 1143–1178

```
1145 Если ( SelectionOwner == SelectionState_Graph )
1147   Объявляет — TArray< TSharedPtr<SDockTab> > GraphEditorTabs;
1148   Вызывает DocumentManager->FindAllTabsForFactory(GraphEditorTabFactoryPtr, /*out*/ GraphEditorTabs)
1150   Перебор — for (TSharedPtr<SDockTab>& GraphEditorTab : GraphEditorTabs)
1152     Объявляет — TSharedRef<SGraphEditor> Editor = StaticCastSharedRef<SGraphEditor>((GraphEditorTab)->GetContent());
1154     Вызывает Editor->ClearSelectionSet()
1157 Иначе
1157   Если ( SelectionOwner == SelectionState_Components )
1159     Если ( SubobjectEditor.IsValid() )
1161       Объявляет — UTypedElementSelectionSet* SelectionSet = GetEditorModeManager().GetEditorSelectionSet();
1162       Объявляет — const bool bHasSelectionSet = SelectionSet != nullptr;
1163       Если (bHasSelectionSet)
1165         Вызывает SelectionSet->ClearSelection(FTypedElementSelectionOptions())
1168       Вызывает SubobjectEditor->ClearSelection()
1171   Иначе
1171     Если ( SelectionOwner == SelectionState_MyBlueprint )
1173       Если ( MyBlueprintWidget.IsValid() )
1175         Вызывает MyBlueprintWidget->ClearGraphActionMenuSelection()
```

<a id="sym-1042911"></a>

## FBlueprintEditor::SummonSearchUI

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 1180 · function

```
void FBlueprintEditor::SummonSearchUI(bool bSetFindWithinBlueprint,FString NewSearchTerms,bool bSelectFirstResult)
```

AST · строки 1180–1198

```
1182 Объявляет — TSharedPtr<SFindInBlueprints> FindResultsToUse;
1184 Если (bSetFindWithinBlueprint)
1186   Записывает в FindResultsToUse значение FindResults
1187   Вызывает TabManager->TryInvokeTab(FBlueprintEditorTabs::FindResultsID)
1189 Иначе
1191   Записывает в FindResultsToUse значение FFindInBlueprintSearchManager::Get().GetGlobalFindResults()
1194 Если (FindResultsToUse.IsValid())
1196   Вызывает FindResultsToUse->FocusForUse(bSetFindWithinBlueprint, NewSearchTerms, bSelectFirstResult)
```

<a id="sym-1042912"></a>

## FBlueprintEditor::SummonFindAndReplaceUI

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 1200 · function

```
void FBlueprintEditor::SummonFindAndReplaceUI()
```

Передаёт управление TabManager->TryInvokeTab с аргументами FBlueprintEditorTabs::ReplaceNodeReferencesID. Сам вызов записан как отдельная инструкция.

AST · строки 1200–1203

```
1202 Вызывает TabManager->TryInvokeTab(FBlueprintEditorTabs::ReplaceNodeReferencesID)
```

<a id="sym-1042913"></a>

## FBlueprintEditor::EnableSubobjectPreview

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 1205 · function

```
void FBlueprintEditor::EnableSubobjectPreview(bool bEnable)
```

AST · строки 1205–1211

```
1207 Если (SubobjectViewport.IsValid())
1209   Вызывает SubobjectViewport->EnablePreview(bEnable)
```

<a id="sym-1042914"></a>

## FBlueprintEditor::UpdateSubobjectPreview

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 1213 · function

```
void FBlueprintEditor::UpdateSubobjectPreview(bool bUpdateNow)
```

AST · строки 1213–1227

```
1216 Если (SubobjectViewport.IsValid())
1218   Объявляет — TSharedPtr<SDockTab> OwnerTab = Inspector->GetOwnerTab();
1219   Если ( OwnerTab.IsValid() )
1221     Обновляет bUpdateNow операцией &= с OwnerTab->IsForeground()
1225   Вызывает SubobjectViewport->RequestRefresh(false, bUpdateNow)
```

<a id="sym-1042915"></a>

## FBlueprintEditor::GetSubobjectEditorObjectContext

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 1229 · function

```
UObject * FBlueprintEditor::GetSubobjectEditorObjectContext() const
```

AST · строки 1229–1239

```
1232 Объявляет — UBlueprint* Blueprint = GetBlueprintObj();
1233 Если (Blueprint != nullptr && Blueprint->GeneratedClass != nullptr)
1235   Возвращает Blueprint->GeneratedClass->GetDefaultObject()
1238 Возвращает nullptr
```

<a id="sym-1042916"></a>

## FBlueprintEditor::OnSelectionUpdated

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 1241 · function

```
void FBlueprintEditor::OnSelectionUpdated(const TArray<TSharedPtr<FSubobjectEditorTreeNode>> & SelectedNodes)
```

AST · строки 1241–1389

```
1244 Если (const TSharedPtr<FComponentVisualizer> ComponentVisualizer = GUnrealEd->ComponentVisManager.GetActiveComponentVis())
1246   Объявляет — bool bClearActiveVisualizer = true;
1247   Перебор — for (const FSubobjectEditorTreeNodePtrType& SelectedNode : SelectedNodes)
1249     Объявляет — const FSubobjectData* const Data = SelectedNode->GetDataSource();
1250     Объявляет — const UActorComponent* const Component = Data ? Data->FindComponentInstanceInActor(GetPreviewActor()) : nullptr;
1251     Если (Component != nullptr && Component->IsRegistered() && Component == ComponentVisualizer->GetEditedComponent())
1253       Записывает в bClearActiveVisualizer значение false
1254       Выходит из ближайшего цикла или switch — break;
1259   Если (bClearActiveVisualizer)
1261     Вызывает GUnrealEd->ComponentVisManager.ClearActiveComponentVis()
1265 Если (SubobjectViewport.IsValid())
1267   Вызывает SubobjectViewport->OnComponentSelectionChanged()
1270 Объявляет — UBlueprint* Blueprint = GetBlueprintObj();
1271 Вызывает check(Blueprint != nullptr && Blueprint->SimpleConstructionScript != nullptr)
1274 Объявляет — AActor* EditorActorInstance = Blueprint->SimpleConstructionScript->GetComponentEditorActorInstance();
1275 Если (EditorActorInstance != nullptr)
1277   Перебор — for (UActorComponent* Component : EditorActorInstance->GetComponents())
1279     Если (UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(Component))
1281       Вызывает PrimitiveComponent->PushSelectionToProxy()
1286 Если (Inspector.IsValid())
1289   Если (SelectedNodes.Num() > 0)
1291     Вызывает SetUISelectionState(FBlueprintEditor::SelectionState_Components)
1295   Объявляет — FText InspectorTitle = FText::GetEmpty();
1296   Объявляет — TArray<UObject*> InspectorObjects;
1297   Объявляет — bool bShowComponents = true;
1298   Вызывает InspectorObjects.Empty(SelectedNodes.Num())
1299   Перебор — for (FSubobjectEditorTreeNodePtrType NodePtr : SelectedNodes)
1301     Объявляет — const FSubobjectData* NodeData = NodePtr ? NodePtr->GetDataSource() : nullptr;
1302     Если (NodeData)
1304       Если (const AActor* Actor = NodeData->GetObject<AActor>())
1306         Если (const AActor* DefaultActor = NodeData->GetObjectForBlueprint<AActor>(GetBlueprintObj()))
1308           Вызывает InspectorObjects.Add(const_cast<AActor*>(DefaultActor))
1310           Объявляет — FString Title;
1311           Вызывает DefaultActor->GetName(Title)
1312           Записывает в InspectorTitle значение FText::FromString(Title)
1313           Записывает в bShowComponents значение false
1315           Вызывает TryInvokingDetailsTab()
1318       Иначе
1320         Объявляет — const UActorComponent* EditableComponent = NodeData->GetObjectForBlueprint<UActorComponent>(GetBlueprintObj());
1321         Если (EditableComponent)
1323           Записывает в InspectorTitle значение FText::FromString(NodePtr->GetDisplayString())
1324           Вызывает InspectorObjects.Add(const_cast<UActorComponent*>(EditableComponent))
1327         Если (SubobjectViewport.IsValid())
1329           Объявляет — TSharedPtr<SDockTab> OwnerTab = SubobjectViewport->GetOwnerTab();
1330           Если (OwnerTab.IsValid())
1332             Вызывает OwnerTab->FlashTab()
1339   Объявляет — const bool bHasSceneComponent = InspectorObjects.ContainsByPredicate([](const UObject* Obj) { return Obj && Obj->IsA<USceneComponent>(); });
1340   Вызывает GetEditorModeManager().SetSelectionHasSceneComponent(bHasSceneComponent)
1343   Объявляет — SKismetInspector::FShowDetailsOptions Options(InspectorTitle, true);
1344   Записывает в Options.bShowComponents значение bShowComponents
1345   Вызывает Inspector->ShowDetailsForObjects(InspectorObjects, Options)
1349 Объявляет — TArray<IBlueprintSelectionNotifier*> Notifiers = IModularFeatures::Get().GetModularFeatureImplementations<IBlueprintSelectionNotifier>( IBlueprintSelectionNotifier::GetModularFeatureName());
1352 Объявляет — UTypedElementSelectionSet* SelectionSet = GetEditorModeManager().GetEditorSelectionSet();
1353 Объявляет — const bool bHasSelectionSet = SelectionSet != nullptr;
1354 Если (bHasSelectionSet)
1356   Вызывает SelectionSet->ClearSelection(FTypedElementSelectionOptions())
1360 Объявляет — TArray<FTypedElementHandle> SelectedElements;
1361 Перебор — for (const FSubobjectEditorTreeNodePtrType& SelectedNode : SelectedNodes)
1363   Если (const FSubobjectData* const Data = SelectedNode->GetDataSource())
1365     Если (const UActorComponent* Component = Data->FindComponentInstanceInActor(GetPreviewActor()))
1368       Объявляет — FTypedElementHandle ElementHandle = UEngineElementsLibrary::AcquireEditorComponentElementHandle(Component);
1369       Если (ElementHandle.IsSet())
1371         Вызывает SelectedElements.Add(ElementHandle)
1373         Если (bHasSelectionSet)
1375           Вызывает SelectionSet->SelectElement(ElementHandle, FTypedElementSelectionOptions())
1382 Перебор — for (IBlueprintSelectionNotifier* Notifier : Notifiers)
1384   Если (Notifier)
1386     Вызывает Notifier->OnBlueprintSelectionUpdated(this, Blueprint, SelectedElements)
```

<a id="sym-1042917"></a>

## FBlueprintEditor::OnSelectionUpdated::__anone448290e0202

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 1339 · function

```
FBlueprintEditor::OnSelectionUpdated::__anone448290e0202(const UObject* Obj)
```

Лямбда AST · строки 1339–1339

```
1339 Захват лямбды — []
1339 Возвращает Obj && Obj->IsA<USceneComponent>()
```

<a id="sym-1042918"></a>

## FBlueprintEditor::OnComponentDoubleClicked

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 1391 · function

```
void FBlueprintEditor::OnComponentDoubleClicked(TSharedPtr<FSubobjectEditorTreeNode> Node)
```

AST · строки 1391–1398

```
1393 Объявляет — TSharedPtr<SDockTab> OwnerTab = Inspector->GetOwnerTab();
1394 Если ( OwnerTab.IsValid() )
1396   Вызывает GetTabManager()->TryInvokeTab(FBlueprintEditorTabs::SCSViewportID)
```

<a id="sym-1042919"></a>

## FBlueprintEditor::OnComponentAddedToBlueprint

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 1400 · function

```
void FBlueprintEditor::OnComponentAddedToBlueprint(const FSubobjectData & NewSubobjectData)
```

AST · строки 1400–1430

```
1403 Объявляет — bool bIsEditingEventTarget = false;
1404 Если (const UBlueprint* TargetBlueprint = NewSubobjectData.GetBlueprint())
1406   Перебор — for (UObject* EditorObject : GetEditingObjects())
1408     Если (EditorObject == TargetBlueprint)
1410       Записывает в bIsEditingEventTarget значение true
1411       Выходит из ближайшего цикла или switch — break;
1417 Если (!bIsEditingEventTarget)
1419   Завершает вызов без значения
1422 Объявляет — const UObject* NewSubobject = NewSubobjectData.GetObject();
1423 Вызывает check(NewSubobject)
1429 Вызывает FBlueprintNamespaceUtilities::GetDefaultImportsForObject(NewSubobject->GetClass(), DeferredNamespaceImports)
```

<a id="sym-1042920"></a>

## FBlueprintEditor::CreateGraphTitleBarWidget

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 1432 · function

```
TSharedRef<SWidget> FBlueprintEditor::CreateGraphTitleBarWidget(TSharedRef<FTabInfo> InTabInfo,UEdGraph * InGraph)
```

AST · строки 1432–1440

```
1435 Возвращает SNew(SGraphTitleBar) .EdGraphObj(InGraph) .Kismet2(SharedThis(this)) .OnDifferentGraphCrumbClicked(this, &FBlueprintEditor::OnChangeBreadCrumbGraph) .HistoryNavigationWidget(InTabInfo->CreateHistoryNavigationWidget())
```

<a id="sym-1042921"></a>

## FBlueprintEditor::CreateGraphEditorWidget

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 1443 · function

```
TSharedRef<SGraphEditor> FBlueprintEditor::CreateGraphEditorWidget(TSharedRef<FTabInfo> InTabInfo,UEdGraph * InGraph)
```

AST · строки 1443–1866

```
1445 Вызывает check((InGraph != nullptr) && IsEditingSingleBlueprint())
1448 Если (!GraphEditorCommands.IsValid())
1450   Записывает в GraphEditorCommands значение MakeShareable( new FUICommandList )
1452   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().PromoteToVariable, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnPromoteToVariable, true ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanPromoteToVariable, true ) )
1457   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().PromoteToLocalVariable, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnPromoteToVariable, false ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanPromoteToVariable, false ) )
1462   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().SplitStructPin, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnSplitStructPin ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanSplitStructPin ) )
1467   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().RecombineStructPin, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnRecombineStructPin ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanRecombineStructPin ) )
1472   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().AddExecutionPin, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnAddExecutionPin ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanAddExecutionPin ) )
1477   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().InsertExecutionPinBefore, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnInsertExecutionPinBefore ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanInsertExecutionPin ) )
1482   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().InsertExecutionPinAfter, FExecuteAction::CreateSP(this, &FBlueprintEditor::OnInsertExecutionPinAfter), FCanExecuteAction::CreateSP(this, &FBlueprintEditor::CanInsertExecutionPin) )
1487   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().RemoveExecutionPin, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnRemoveExecutionPin ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanRemoveExecutionPin ) )
1492   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().RemoveThisStructVarPin, FExecuteAction::CreateSP(this, &FBlueprintEditor::OnRemoveThisStructVarPin), FCanExecuteAction::CreateSP(this, &FBlueprintEditor::CanRemoveThisStructVarPin) )
1497   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().RemoveOtherStructVarPins, FExecuteAction::CreateSP(this, &FBlueprintEditor::OnRemoveOtherStructVarPins), FCanExecuteAction::CreateSP(this, &FBlueprintEditor::CanRemoveOtherStructVarPins) )
1502   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().RestoreAllStructVarPins, FExecuteAction::CreateSP(this, &FBlueprintEditor::OnRestoreAllStructVarPins), FCanExecuteAction::CreateSP(this, &FBlueprintEditor::CanRestoreAllStructVarPins) )
1507   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().ResetPinToDefaultValue, FExecuteAction::CreateSP(this, &FBlueprintEditor::OnResetPinToDefaultValue), FCanExecuteAction::CreateSP(this, &FBlueprintEditor::CanResetPinToDefaultValue) )
1512   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().AddOptionPin, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnAddOptionPin ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanAddOptionPin ) )
1517   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().RemoveOptionPin, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnRemoveOptionPin ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanRemoveOptionPin ) )
1522   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().ChangePinType, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnChangePinType ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanChangePinType ) )
1527   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().AddParentNode, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnAddParentNode ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanAddParentNode ) )
1532   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().CreateMatchingFunction, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnCreateMatchingFunction ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanCreateMatchingFunction ) )
1538   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().AddBreakpoint, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnAddBreakpoint ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanAddBreakpoint ), FIsActionChecked(), FIsActionButtonVisible::CreateSP( this, &FBlueprintEditor::CanAddBreakpoint ) )
1545   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().RemoveBreakpoint, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnRemoveBreakpoint ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanRemoveBreakpoint ), FIsActionChecked(), FIsActionButtonVisible::CreateSP( this, &FBlueprintEditor::CanRemoveBreakpoint ) )
1552   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().EnableBreakpoint, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnEnableBreakpoint ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanEnableBreakpoint ), FIsActionChecked(), FIsActionButtonVisible::CreateSP( this, &FBlueprintEditor::CanEnableBreakpoint ) )
1559   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().DisableBreakpoint, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnDisableBreakpoint ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanDisableBreakpoint ), FIsActionChecked(), FIsActionButtonVisible::CreateSP( this, &FBlueprintEditor::CanDisableBreakpoint ) )
1566   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().ToggleBreakpoint, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnToggleBreakpoint ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanToggleBreakpoint ), FIsActionChecked(), FIsActionButtonVisible::CreateSP( this, &FBlueprintEditor::CanToggleBreakpoint ) )
1574   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().CollapseNodes, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnCollapseNodes ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanCollapseNodes ) )
1579   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().CollapseSelectionToFunction, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnCollapseSelectionToFunction ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanCollapseSelectionToFunction ), FIsActionChecked(), FIsActionButtonVisible::CreateSP( this, &FBlueprintEditor::NewDocument_IsVisibleForType, CGT_NewFunctionGraph ) )
1586   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().CollapseSelectionToMacro, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnCollapseSelectionToMacro ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanCollapseSelectionToMacro ), FIsActionChecked(), FIsActionButtonVisible::CreateSP( this, &FBlueprintEditor::NewDocument_IsVisibleForType, CGT_NewMacroGraph ) )
1593   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().ConvertFunctionToEvent, FExecuteAction::CreateSP(this, &FBlueprintEditor::OnConvertFunctionToEvent), FCanExecuteAction::CreateSP(this, &FBlueprintEditor::CanConvertFunctionToEvent), FIsActionChecked() )
1599   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().ConvertEventToFunction, FExecuteAction::CreateSP(this, &FBlueprintEditor::OnConvertEventToFunction), FCanExecuteAction::CreateSP(this, &FBlueprintEditor::CanConvertEventToFunction), FIsActionChecked() )
1605   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().PromoteSelectionToFunction, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnPromoteSelectionToFunction ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanPromoteSelectionToFunction ), FIsActionChecked(), FIsActionButtonVisible::CreateSP( this, &FBlueprintEditor::NewDocument_IsVisibleForType, CGT_NewFunctionGraph ) )
1612   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().PromoteSelectionToMacro, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnPromoteSelectionToMacro ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanPromoteSelectionToMacro ), FIsActionChecked(), FIsActionButtonVisible::CreateSP( this, &FBlueprintEditor::NewDocument_IsVisibleForType, CGT_NewMacroGraph ) )
1620   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().AlignNodesTop, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnAlignTop ) )
1624   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().AlignNodesMiddle, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnAlignMiddle ) )
1628   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().AlignNodesBottom, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnAlignBottom ) )
1632   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().AlignNodesLeft, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnAlignLeft ) )
1636   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().AlignNodesCenter, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnAlignCenter ) )
1640   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().AlignNodesRight, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnAlignRight ) )
1644   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().StraightenConnections, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnStraightenConnections ) )
1649   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().DistributeNodesHorizontally, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnDistributeNodesH ) )
1653   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().DistributeNodesVertically, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnDistributeNodesV ) )
1657   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().StackNodesHorizontally, FExecuteAction::CreateSP(this, &FBlueprintEditor::OnStackNodesH) )
1661   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().StackNodesVertically, FExecuteAction::CreateSP(this, &FBlueprintEditor::OnStackNodesV) )
1665   Вызывает GraphEditorCommands->MapAction( FGenericCommands::Get().Rename, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnRenameNode ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanRenameNodes ) )
1670   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().ExpandNodes, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnExpandNodes ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanExpandNodes ), FIsActionChecked(), FIsActionButtonVisible::CreateSP( this, &FBlueprintEditor::CanExpandNodes ) )
1678   Вызывает GraphEditorCommands->MapAction( FGenericCommands::Get().SelectAll, FExecuteAction::CreateSP( this, &FBlueprintEditor::SelectAllNodes ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanSelectAllNodes ) )
1683   Вызывает GraphEditorCommands->MapAction( FGenericCommands::Get().Delete, FExecuteAction::CreateSP( this, &FBlueprintEditor::DeleteSelectedNodes ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanDeleteNodes ) )
1688   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().DeleteAndReconnectNodes, FExecuteAction::CreateSP(this, &FBlueprintEditor::DeleteSelectedNodes), FCanExecuteAction::CreateSP(this, &FBlueprintEditor::CanDeleteNodes) )
1693   Вызывает GraphEditorCommands->MapAction( FGenericCommands::Get().Copy, FExecuteAction::CreateSP( this, &FBlueprintEditor::CopySelectedNodes ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanCopyNodes ) )
1698   Вызывает GraphEditorCommands->MapAction( FGenericCommands::Get().Cut, FExecuteAction::CreateSP( this, &FBlueprintEditor::CutSelectedNodes ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanCutNodes ) )
1703   Вызывает GraphEditorCommands->MapAction( FGenericCommands::Get().Paste, FExecuteAction::CreateSP( this, &FBlueprintEditor::PasteGeneric ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanPasteGeneric ) )
1708   Вызывает GraphEditorCommands->MapAction( FGenericCommands::Get().Duplicate, FExecuteAction::CreateSP( this, &FBlueprintEditor::DuplicateNodes ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanDuplicateNodes ) )
1713   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().SelectReferenceInLevel, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnSelectReferenceInLevel ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanSelectReferenceInLevel ), FIsActionChecked(), FIsActionButtonVisible::CreateSP( this, &FBlueprintEditor::CanSelectReferenceInLevel ) )
1720   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().AssignReferencedActor, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnAssignReferencedActor ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanAssignReferencedActor ) )
1724   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().StartWatchingPin, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnStartWatchingPin ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanStartWatchingPin ) )
1729   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().StopWatchingPin, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnStopWatchingPin ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanStopWatchingPin ) )
1734   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().CreateComment, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnCreateComment ) )
1738   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().CreateCustomEvent, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnCreateCustomEvent ) )
1742   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().ShowAllPins, FExecuteAction::CreateSP(this, &FBlueprintEditor::SetPinVisibility, SGraphEditor::Pin_Show) )
1746   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().HideNoConnectionPins, FExecuteAction::CreateSP(this, &FBlueprintEditor::SetPinVisibility, SGraphEditor::Pin_HideNoConnection) )
1750   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().HideNoConnectionNoDefaultPins, FExecuteAction::CreateSP(this, &FBlueprintEditor::SetPinVisibility, SGraphEditor::Pin_HideNoConnectionNoDefault) )
1754   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().FindReferences, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnFindReferences, /*bSearchAllBlueprints=*/false, EGetFindReferenceSearchStringFlags::Legacy), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanFindReferences ) )
1759   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().FindReferencesByNameLocal, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnFindReferences, /*bSearchAllBlueprints=*/false, EGetFindReferenceSearchStringFlags::None ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanFindReferences ) )
1764   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().FindReferencesByNameGlobal, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnFindReferences, /*bSearchAllBlueprints=*/true, EGetFindReferenceSearchStringFlags::None ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanFindReferences ) )
1769   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().FindReferencesByClassMemberLocal, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnFindReferences, /*bSearchAllBlueprints=*/false, EGetFindReferenceSearchStringFlags::UseSearchSyntax ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanFindReferences ) )
1774   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().FindReferencesByClassMemberGlobal, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnFindReferences, /*bSearchAllBlueprints=*/true, EGetFindReferenceSearchStringFlags::UseSearchSyntax ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanFindReferences ) )
1779   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().GoToDefinition, FExecuteAction::CreateSP( this, &FBlueprintEditor::OnGoToDefinition ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanGoToDefinition ) )
1784   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().GoToDocumentation, FExecuteAction::CreateSP(this, &FBlueprintEditor::OnGoToDocumentation), FCanExecuteAction::CreateSP(this, &FBlueprintEditor::CanGoToDocumentation) )
1789   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().OpenInNewTab, FExecuteAction::CreateSP(this, &FBlueprintEditor::OnOpenSelectedNodesInNewTab), FCanExecuteAction::CreateSP(this, &FBlueprintEditor::CanOpenSelectedNodesInNewTab), FIsActionButtonVisible::CreateSP(this, &FBlueprintEditor::CanOpenSelectedNodesInNewTab) )
1795   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().EnableNodes, FExecuteAction(), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &FBlueprintEditor::GetEnabledCheckBoxStateForSelectedNodes) )
1801   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().DisableNodes, FExecuteAction::CreateSP(this, &FBlueprintEditor::OnSetEnabledStateForSelectedNodes, ENodeEnabledState::Disabled), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &FBlueprintEditor::CheckEnabledStateForSelectedNodes, ENodeEnabledState::Disabled) )
1807   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().EnableNodes_Always, FExecuteAction::CreateSP(this, &FBlueprintEditor::OnSetEnabledStateForSelectedNodes, ENodeEnabledState::Enabled), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &FBlueprintEditor::CheckEnabledStateForSelectedNodes, ENodeEnabledState::Enabled) )
1813   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().EnableNodes_DevelopmentOnly, FExecuteAction::CreateSP(this, &FBlueprintEditor::OnSetEnabledStateForSelectedNodes, ENodeEnabledState::DevelopmentOnly), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &FBlueprintEditor::CheckEnabledStateForSelectedNodes, ENodeEnabledState::DevelopmentOnly) )
1819   Вызывает OnCreateGraphEditorCommands(GraphEditorCommands)
1824 Объявляет — TSharedPtr<SWidget> TitleBarWidget = CreateGraphTitleBarWidget(InTabInfo, InGraph);
1826 Объявляет — SGraphEditor::FGraphEditorEvents InEvents;
1827 Вызывает SetupGraphEditorEvents(InGraph, InEvents)
1830 Вызывает GraphEditorCommands->Append( FPlayWorldCommands::GlobalPlayWorldActions.ToSharedRef() )
1832 Объявляет — TSharedRef<SGraphEditor> Editor = SNew(SGraphEditor) .AdditionalCommands(GraphEditorCommands) .IsEditable(this, &FBlueprintEditor::IsEditable, InGraph) .DisplayAsReadOnly(this, &FBlueprintEditor::IsGraphReadOnly, InGraph) .TitleBar(TitleBarWidget) .Appearance(this, &FBlueprintEditor::GetGraphAppearance, InGraph) .GraphToEdit(InGraph) .GraphEvents(InEvents) .OnNavigateHistoryBack(FSimpleDelegate::CreateSP(this, &FBlueprintEditor::NavigateTab, FDocumentTracker::NavigateBackwards)) .OnNavigateHistoryForward(FSimpleDelegate::CreateSP(this, &FBlueprintEditor::NavigateTab, FDocumentTracker::NavigateForwards)) .AssetEditorToolkit(this->AsShared());
1844 Операция — ;
1846 Вызывает OnSetPinVisibility.AddSP(&Editor.Get(), &SGraphEditor::SetPinVisibility)
1848 Объявляет — FVector2f ViewOffset = FVector2f::ZeroVector;
1849 Объявляет — float ZoomAmount = INDEX_NONE;
1851 Объявляет — TSharedPtr<SDockTab> ActiveTab = DocumentManager->GetActiveTab();
1852 Если (ActiveTab.IsValid())
1855   Объявляет — TSharedPtr<SGraphEditor> GraphEditor = StaticCastSharedRef<SGraphEditor>(ActiveTab->GetContent());
1857   Если (GraphEditor.IsValid() && GraphEditor->GetCurrentGraph() == InGraph)
1859     Вызывает GraphEditor->GetViewLocation(ViewOffset, ZoomAmount)
1863 Вызывает Editor->SetViewLocation(ViewOffset, ZoomAmount)
1865 Возвращает Editor
```

<a id="sym-1042922"></a>

## FBlueprintEditor::SetupGraphEditorEvents

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 1868 · function

```
void FBlueprintEditor::SetupGraphEditorEvents(UEdGraph * InGraph,SGraphEditor::FGraphEditorEvents & InEvents)
```

AST · строки 1868–1886

```
1870 Записывает в InEvents.OnSelectionChanged значение SGraphEditor::FOnSelectionChanged::CreateSP( this, &FBlueprintEditor::OnSelectedNodesChanged )
1871 Записывает в InEvents.OnDropActors значение SGraphEditor::FOnDropActors::CreateSP( this, &FBlueprintEditor::OnGraphEditorDropActor )
1872 Записывает в InEvents.OnDropStreamingLevels значение SGraphEditor::FOnDropStreamingLevels::CreateSP( this, &FBlueprintEditor::OnGraphEditorDropStreamingLevel )
1873 Записывает в InEvents.OnNodeDoubleClicked значение FSingleNodeEvent::CreateSP(this, &FBlueprintEditor::OnNodeDoubleClicked)
1874 Записывает в InEvents.OnVerifyTextCommit значение FOnNodeVerifyTextCommit::CreateSP(this, &FBlueprintEditor::OnNodeVerifyTitleCommit)
1875 Записывает в InEvents.OnTextCommitted значение FOnNodeTextCommitted::CreateSP(this, &FBlueprintEditor::OnNodeTitleCommitted)
1876 Записывает в InEvents.OnSpawnNodeByShortcutAtLocation значение SGraphEditor::FOnSpawnNodeByShortcutAtLocation::CreateSP(this, &FBlueprintEditor::OnSpawnGraphNodeByShortcut, InGraph)
1877 Записывает в InEvents.OnNodeSpawnedByKeymap значение SGraphEditor::FOnNodeSpawnedByKeymap::CreateSP(this, &FBlueprintEditor::OnNodeSpawnedByKeymap )
1878 Записывает в InEvents.OnDisallowedPinConnection значение SGraphEditor::FOnDisallowedPinConnection::CreateSP(this, &FBlueprintEditor::OnDisallowedPinConnection)
1879 Записывает в InEvents.OnDoubleClicked значение SGraphEditor::FOnDoubleClicked::CreateSP(this, &FBlueprintEditor::NavigateToParentGraphByDoubleClick)
1882 Если (InGraph->Schema != nullptr && InGraph->Schema->IsChildOf(UEdGraphSchema_K2::StaticClass()))
1884   Записывает в InEvents.OnCreateActionMenuAtLocation значение SGraphEditor::FOnCreateActionMenuAtLocation::CreateSP(this, &FBlueprintEditor::OnCreateGraphActionMenu)
```

<a id="sym-1042923"></a>

## FBlueprintEditor::GetCurrentGraphAppearance

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 1888 · function

```
FGraphAppearanceInfo FBlueprintEditor::GetCurrentGraphAppearance() const
```

AST · строки 1888–1891

```
1890 Возвращает GetGraphAppearance(GetFocusedGraph())
```

<a id="sym-1042924"></a>

## FBlueprintEditor::GetGraphAppearance

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 1893 · function

```
FGraphAppearanceInfo FBlueprintEditor::GetGraphAppearance(UEdGraph * InGraph) const
```

AST · строки 1893–1940

```
1896 Объявляет — FGraphAppearanceInfo AppearanceInfo;
1898 Объявляет — UBlueprint* Blueprint = (InGraph != nullptr) ? FBlueprintEditorUtils::FindBlueprintForGraph(InGraph) : GetBlueprintObj();
1899 Если (Blueprint != nullptr)
1901   Если (FBlueprintEditorUtils::IsEditorUtilityBlueprint(Blueprint))
1903     Записывает в AppearanceInfo.CornerText значение LOCTEXT("EditorUtilityAppearanceCornerText", "EDITOR UTILITY")
1905   Иначе
1907     Выбор ветви — switch (Blueprint->BlueprintType)
1909       Ветка BPTYPE_LevelScript
1910         Записывает в AppearanceInfo.CornerText значение LOCTEXT("AppearanceCornerText_LevelScript", "LEVEL BLUEPRINT")
1911         Выходит из ближайшего цикла или switch — break;
1912       Ветка BPTYPE_MacroLibrary
1913         Записывает в AppearanceInfo.CornerText значение LOCTEXT("AppearanceCornerText_Macro", "MACRO")
1914         Выходит из ближайшего цикла или switch — break;
1915       Ветка BPTYPE_Interface
1916         Записывает в AppearanceInfo.CornerText значение LOCTEXT("AppearanceCornerText_Interface", "INTERFACE")
1917         Выходит из ближайшего цикла или switch — break;
1918       Ветка default
1919         Записывает в AppearanceInfo.CornerText значение LOCTEXT("AppearanceCornerText_Blueprint", "BLUEPRINT")
1920         Выходит из ближайшего цикла или switch — break;
1925 Объявляет — UEdGraph const* EditingGraph = GetFocusedGraph();
1926 Если (InGraph && BlueprintEditorImpl::GraphHasDefaultNode(InGraph))
1928   Записывает в AppearanceInfo.InstructionText значение LOCTEXT("AppearanceInstructionText_DefaultGraph", "Drag Off Pins to Create/Connect New Nodes.")
1930 Иначе
1932   Записывает в AppearanceInfo.InstructionText значение LOCTEXT("AppearanceInstructionText_EmptyGraph", "Right-Click to Create New Nodes.")
1934 Объявляет — auto InstructionOpacityDelegate = TAttribute<float>::FGetter::CreateSP(this, &FBlueprintEditor::GetInstructionTextOpacity, InGraph);
1935 Вызывает AppearanceInfo.InstructionFade.Bind(InstructionOpacityDelegate)
1937 Записывает в AppearanceInfo.PIENotifyText значение GetPIEStatus()
1939 Возвращает AppearanceInfo
```

<a id="sym-1042925"></a>

## FBlueprintEditor::OnChangeBreadCrumbGraph

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 1943 · function

```
void FBlueprintEditor::OnChangeBreadCrumbGraph(UEdGraph * InGraph)
```

AST · строки 1943–1949

```
1945 Если (InGraph)
1947   Вызывает JumpToHyperlink(InGraph, false)
```

<a id="sym-1042926"></a>

## FBlueprintEditor::FBlueprintEditor

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 1951 · function

```
FBlueprintEditor::FBlueprintEditor()
```

AST · строки 1951–1986

```
1952 Инициализирует — : bSaveIntermediateBuildProducts(false) , bIsReparentingBlueprint(false) , bPendingDeferredClose(false) , CachedNumWarnings(0) , CachedNumErrors(0) , bRequestedSavingOpenDocumentState(false) , bBlueprintModifiedOnOpen (false) , PinVisibility(SGraphEditor::Pin_Show) , bIsActionMenuContextSensitive(true) , CurrentUISelection(NAME_None) , bEditorMarkedAsClosed(false) , bHideUnrelatedNodes(false) , bLockNodeFadeState(false) , bSelectRegularNode(false) , HasOpenActionMenu(nullptr) , InstructionsFadeCountdown(0.f)
1969 Записывает в AnalyticsStats.GraphActionMenusNonCtxtSensitiveExecCount значение 0
1970 Записывает в AnalyticsStats.GraphActionMenusCtxtSensitiveExecCount значение 0
1971 Записывает в AnalyticsStats.GraphActionMenusCancelledCount значение 0
1972 Записывает в AnalyticsStats.MyBlueprintNodeDragPlacementCount значение 0
1973 Записывает в AnalyticsStats.PaletteNodeDragPlacementCount значение 0
1974 Записывает в AnalyticsStats.NodeGraphContextCreateCount значение 0
1975 Записывает в AnalyticsStats.NodePinContextCreateCount значение 0
1976 Записывает в AnalyticsStats.NodeKeymapCreateCount значение 0
1977 Записывает в AnalyticsStats.NodePasteCreateCount значение 0
1979 Объявляет — UEditorEngine* Editor = (UEditorEngine*)GEngine;
1980 Если (Editor != nullptr)
1982   Вызывает Editor->RegisterForUndo(this)
1985 Записывает в DocumentManager значение MakeShareable(new FDocumentTracker)
```

<a id="sym-1042927"></a>

## FBlueprintEditor::EnsureBlueprintIsUpToDate

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 1988 · function

```
void FBlueprintEditor::EnsureBlueprintIsUpToDate(UBlueprint * BlueprintObj)
```

AST · строки 1988–2070

```
1991 Вызывает FBlueprintEditorUtils::PurgeNullGraphs(BlueprintObj)
1994 Вызывает FKismetEditorUtilities::UpgradeCosmeticallyStaleBlueprint(BlueprintObj)
1996 Если (FBlueprintEditorUtils::SupportsConstructionScript(BlueprintObj))
1999   Если (BlueprintObj->SimpleConstructionScript == nullptr)
2001     Вызывает check(nullptr != BlueprintObj->GeneratedClass)
2002     Записывает в BlueprintObj->SimpleConstructionScript значение NewObject<USimpleConstructionScript>(BlueprintObj->GeneratedClass)
2003     Вызывает BlueprintObj->SimpleConstructionScript->SetFlags(RF_Transactional)
2006     Вызывает CreateSubobjectEditors()
2010   Если (UEdGraph* ExistingUCS = FBlueprintEditorUtils::FindUserConstructionScript(BlueprintObj))
2012     Записывает в ExistingUCS->bAllowDeletion значение false
2014   Иначе
2014     Если (GetDefault<UBlueprintEditorSettings>()->IsFunctionAllowedForAsset(BlueprintObj, UEdGraphSchema_K2::FN_UserConstructionScript))
2016       Объявляет — UEdGraph* UCSGraph = FBlueprintEditorUtils::CreateNewGraph(BlueprintObj, UEdGraphSchema_K2::FN_UserConstructionScript, UEdGraph::StaticClass(), UEdGraphSchema_K2::StaticClass());
2017       Вызывает FBlueprintEditorUtils::AddFunctionGraph(BlueprintObj, UCSGraph, /*bIsUserCreated=*/ false, AActor::StaticClass())
2018       Записывает в UCSGraph->bAllowDeletion значение false
2023   Если (BlueprintObj->SimpleConstructionScript != nullptr)
2025     Вызывает BlueprintObj->SimpleConstructionScript->ValidateSceneRootNodes()
2028 Иначе
2031   Если (BlueprintObj->SimpleConstructionScript)
2034     Перебор — for (USCS_Node* SCS_Node : BlueprintObj->SimpleConstructionScript->GetAllNodes())
2036       Если (SCS_Node)
2038         Вызывает FBlueprintEditorUtils::RemoveVariableNodes(BlueprintObj, SCS_Node->GetVariableName())
2043     Записывает в BlueprintObj->SimpleConstructionScript значение nullptr
2046     Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(BlueprintObj)
2050   Если (UEdGraph* ExistingUCS = FBlueprintEditorUtils::FindUserConstructionScript(BlueprintObj))
2052     Записывает в ExistingUCS->bAllowDeletion значение true
2057 Вызывает FBlueprintEditorUtils::ConformCallsToParentFunctions(BlueprintObj)
2060 Вызывает FBlueprintEditorUtils::ConformImplementedEvents(BlueprintObj)
2063 Вызывает FBlueprintEditorUtils::ConformImplementedInterfaces(BlueprintObj)
2066 Вызывает FBlueprintEditorUtils::UpdateOutOfDateCompositeNodes(BlueprintObj)
2069 Вызывает FBlueprintEditorUtils::UpdateTransactionalFlags(BlueprintObj)
```

<a id="sym-1042928"></a>

## FLoadObjectsFromAssetRegistryHelper::Load

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 2075 · function

```
void FLoadObjectsFromAssetRegistryHelper::Load(TSet<TWeakObjectPtr<TObjectType>> & Collection)
```

AST · строки 2075–2106

```
2077 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
2079 Объявляет — const double CompileStartTime = FPlatformTime::Seconds();
2081 Объявляет — TArray<FAssetData> AssetDatas;
2082 Вызывает AssetRegistryModule.Get().GetAssetsByClass(TObjectType::StaticClass()->GetClassPathName(), AssetDatas)
2084 Перебор — for (FAssetData& AssetData : AssetDatas)
2086   Если (AssetData.IsValid())
2088     Объявляет — FString AssetPath = AssetData.GetObjectPathString();
2090     Объявляет — FString PackagePathString = FPackageName::ObjectPathToPackageName(AssetPath);
2091     Объявляет — FPackagePath UnusedPackagePath;
2092     Если (FPackagePath::TryFromMountedName(PackagePathString, UnusedPackagePath))
2094       Объявляет — TObjectType* Object = LoadObject<TObjectType>(nullptr, *AssetPath, nullptr, 0, nullptr);
2095       Если (Object)
2097         Вызывает Collection.Add(MakeWeakObjectPtr(Object))
2103 Объявляет — const double FinishTime = FPlatformTime::Seconds();
2105 Вызывает UE_LOGF(LogBlueprint, Log, "Loading all assets of type: %ls took %.2f seconds", *TObjectType::StaticClass()->GetName(), static_cast<float>(FinishTime - CompileStartTime))
```

<a id="sym-1042929"></a>

## FBlueprintEditor::CommonInitialization

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 2109 · function

```
void FBlueprintEditor::CommonInitialization(const TArray<UBlueprint * > & InitBlueprints,bool bShouldOpenInDefaultsMode)
```

AST · строки 2109–2200

```
2111 Объявляет — TSharedPtr<FBlueprintEditor> ThisPtr(SharedThis(this));
2114 Вызывает DocumentManager->Initialize(ThisPtr)
2118 Вызывает DocumentManager->RegisterDocumentFactory(MakeShareable(new FTimelineEditorSummoner(ThisPtr)))
2120 Объявляет — TSharedRef<FDocumentTabFactory> GraphEditorFactory = MakeShareable(new FGraphEditorSummoner(ThisPtr, FGraphEditorSummoner::FOnCreateGraphEditorWidget::CreateSP(this, &FBlueprintEditor::CreateGraphEditorWidget) ));
2125 Записывает в GraphEditorTabFactoryPtr значение GraphEditorFactory
2126 Вызывает DocumentManager->RegisterDocumentFactory(GraphEditorFactory)
2130 Записывает в ImportedNamespaceHelper значение MakeShared<FBlueprintNamespaceHelper>()
2133 Перебор — for (const UBlueprint* BP : InitBlueprints)
2135   Вызывает ImportedNamespaceHelper->AddBlueprint(BP)
2139 Записывает в ImportedClassViewerFilter значение MakeShared<BlueprintEditorImpl::FImportedClassViewerFilterProxy>(ImportedNamespaceHelper->GetClassViewerFilter())
2140 Записывает в ImportedPinTypeSelectorFilter значение MakeShared<BlueprintEditorImpl::FImportedPinTypeSelectorFilterProxy>(ImportedNamespaceHelper->GetPinTypeSelectorFilter())
2141 Записывает в PermissionsPinTypeSelectorFilter значение MakeShared<BlueprintEditorImpl::FPermissionsPinTypeSelectorFilter>(InitBlueprints)
2144 Записывает в OnActiveTabChangedDelegateHandle значение FGlobalTabmanager::Get()->OnActiveTabChanged_Subscribe( FOnActiveTabChanged::FDelegate::CreateRaw(this, &FBlueprintEditor::OnActiveTabChanged) )
2146 Если (InitBlueprints.Num() == 1)
2148   Если (!bShouldOpenInDefaultsMode)
2151     Если (ShouldLoadBPLibrariesFromAssetRegistry())
2153       Вызывает LoadLibrariesFromAssetRegistry()
2157     Вызывает FBlueprintActionDatabase::Get()
2160   Вызывает FLoadObjectsFromAssetRegistryHelper::Load<UUserDefinedEnum>(UserDefinedEnumerators)
2162   Объявляет — UBlueprint* InitBlueprint = InitBlueprints[0];
2165   Объявляет — EBlueprintStatus OldStatus = InitBlueprint->Status;
2166   Вызывает EnsureBlueprintIsUpToDate(InitBlueprint)
2167   Объявляет — UPackage* BpPackage = InitBlueprint->GetOutermost();
2168   Записывает в bBlueprintModifiedOnOpen значение (InitBlueprint->Status != OldStatus) && !BpPackage->HasAnyPackageFlags(PKG_NewlyCreated)
2171   Записывает в InitBlueprint->bIsNewlyCreated значение false
2174   Вызывает InitBlueprint->OnChanged().AddSP(this, &FBlueprintEditor::OnBlueprintChanged)
2175   Вызывает InitBlueprint->OnCompiled().AddSP(this, &FBlueprintEditor::OnBlueprintCompiled)
2176   Вызывает InitBlueprint->OnSetObjectBeingDebugged().AddSP(this, &FBlueprintEditor::HandleSetObjectBeingDebugged)
2179 Записывает в bWasOpenedInDefaultsMode значение bShouldOpenInDefaultsMode
2181 Вызывает CreateDefaultTabContents(InitBlueprints)
2184 Если (!IsWorldCentricAssetEditor())
2186   Объявляет — const TSharedPtr<IToolkitHost> PinnedToolkitHost = ToolkitHost.Pin();
2187   Если (ensure(PinnedToolkitHost.IsValid()))
2189     Объявляет — TUniquePtr<FComponentElementSubobjectEditorCommonActionsCustomization> ComponentCustomization = MakeUnique<FComponentElementSubobjectEditorCommonActionsCustomization>();
2190     Вызывает ComponentCustomization->SetSubobjectEditor(GetSubobjectEditor())
2192     Вызывает PinnedToolkitHost->GetCommonActions()->RegisterInterfaceCustomizationByTypeName(NAME_Components, MoveTemp(ComponentCustomization))
2196 Вызывает FCoreUObjectDelegates::OnPreObjectPropertyChanged.AddSP(this, &FBlueprintEditor::OnPreObjectPropertyChanged)
2197 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddSP(this, &FBlueprintEditor::OnPostObjectPropertyChanged)
2199 Вызывает FKismetEditorUtilities::OnBlueprintUnloaded.AddSP(this, &FBlueprintEditor::OnBlueprintUnloaded)
```

<a id="sym-1042930"></a>

## FBlueprintEditor::LoadLibrariesFromAssetRegistry

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 2202 · function

```
void FBlueprintEditor::LoadLibrariesFromAssetRegistry()
```

AST · строки 2202–2315

```
2204 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBlueprintEditor::LoadLibrariesFromAssetRegistry)
2206 Если (EnableAutomaticLibraryAssetLoading == 0)
2208   Завершает вызов без значения
2211 Если (UBlueprint* BP = GetBlueprintObj())
2213   Объявляет — const FString UserDeveloperPath = FPackageName::FilenameToLongPackageName( FPaths::GameUserDeveloperDir());
2214   Объявляет — const FString DeveloperPath = FPackageName::FilenameToLongPackageName( FPaths::GameDevelopersDir() );
2217   Если (BP->BlueprintType != BPTYPE_Interface)
2220     Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
2223     Объявляет — TArray<FAssetData> AssetData;
2224     Вызывает AssetRegistryModule.Get().GetAssetsByClass(UBlueprint::StaticClass()->GetClassPathName(), AssetData)
2226     Объявляет — const FName BPTypeName(GET_MEMBER_NAME_STRING_CHECKED(UBlueprint, BlueprintType));
2227     Объявляет — TArray<const FAssetData*> RelevantAssets;
2228     Объявляет — const TCHAR* BPMacroTypeStr = TEXT("BPTYPE_MacroLibrary");
2229     Объявляет — const TCHAR* BPFunctionTypeStr = TEXT("BPTYPE_FunctionLibrary");
2230     Перебор — for (const FAssetData& AssetEntry : AssetData)
2232       Объявляет — const FString AssetBPType = AssetEntry.GetTagValueRef<FString>(BPTypeName);
2235       Если ((AssetBPType == BPMacroTypeStr) || (AssetBPType == BPFunctionTypeStr))
2237         Вызывает RelevantAssets.Add(&AssetEntry)
2241     Объявляет — FScopedSlowTask LoadingMacrosAndFunctions(RelevantAssets.Num(), LOCTEXT("LoadingBlueprintAssetData", "Loading Blueprint Asset Data"));
2242     Записывает в LoadingMacrosAndFunctions.Visibility значение ESlowTaskVisibility::Important
2243     Объявляет — const FName BPNamespaceName(GET_MEMBER_NAME_STRING_CHECKED(UBlueprint, BlueprintNamespace));
2245     Операция — struct FExpensiveObjectRecord { FExpensiveObjectRecord() : Seconds(0.0) {} FExpensiveObjectRecord(double InSeconds, const FName InPath) : Seconds(InSeconds), Path(InPath) {} double Seconds; FName Path; }
2253     Объявляет — TArray<FExpensiveObjectRecord> ExpensiveObjects;
2254     Объявляет — const double MinSecondsToReportExpensiveObject = 0.2;
2255     Объявляет — const int32 MaxExpensiveObjectsToList = 100;
2256     Объявляет — int32 NumLibariesLoaded = 0;
2258     Объявляет — const double StartTimeAll = FPlatformTime::Seconds();
2259     Перебор — for (const FAssetData* AssetEntryPtr : RelevantAssets)
2261       Объявляет — const FAssetData& AssetEntry = *AssetEntryPtr;
2262       Объявляет — const FString BlueprintPath = AssetEntry.GetSoftObjectPath().ToString();
2265       Объявляет — bool bAllowLoadBP = !ImportedNamespaceHelper.IsValid() || ImportedNamespaceHelper->IsImportedAsset(AssetEntry);
2268       Если (bAllowLoadBP)
2270         Если (BlueprintPath.StartsWith(DeveloperPath) && !BlueprintPath.StartsWith(UserDeveloperPath))
2273           Записывает в bAllowLoadBP значение false
2277       Если (bAllowLoadBP)
2279         Вызывает LoadingMacrosAndFunctions.EnterProgressFrame(1.f, FText::Format(LOCTEXT("LoadingFuncMacroLib", "Loading Function or Macro library: {0}"), FText::FromName(AssetEntry.AssetName)))
2282         Операция — ++NumLibariesLoaded
2283         Объявляет — const double StartTime = FPlatformTime::Seconds();
2286         Объявляет — UBlueprint* BlueprintLibPtr = LoadObject<UBlueprint>(nullptr, *BlueprintPath, nullptr, 0, nullptr);
2287         Если (BlueprintLibPtr)
2289           Вызывает StandardLibraries.AddUnique(BlueprintLibPtr)
2292         Объявляет — const double ElapsedTime = FPlatformTime::Seconds() - StartTime;
2293         Если (ElapsedTime > MinSecondsToReportExpensiveObject)
2295           Вызывает ExpensiveObjects.Add(FExpensiveObjectRecord(ElapsedTime, AssetEntry.PackageName))
2300     Если (ExpensiveObjects.Num() > 0)
2302       Объявляет — const double TotalSeconds = FPlatformTime::Seconds() - StartTimeAll;
2303       Вызывает UE_LOGF(LogBlueprintEditor, Log, "Perf: %.1f total seconds to load all %d blueprint libraries in project. Avoid references to content in blueprint libraries to shorten this time.", TotalSeconds, NumLibariesLoaded)
2306       Вызывает Algo::Sort(ExpensiveObjects, [](FExpensiveObjectRecord& A, FExpensiveObjectRecord& B) { return A.Seconds > B.Seconds; })
2307       Цикл — for (int32 i=0; i < ExpensiveObjects.Num() && i < MaxExpensiveObjectsToList; ++i)
2309         Объявляет — FExpensiveObjectRecord& ExpensiveObjectRecord = ExpensiveObjects[i];
2310         Вызывает UE_LOGF(LogBlueprintEditor, Log, "Perf: %.1f seconds loading: %ls", ExpensiveObjectRecord.Seconds, *ExpensiveObjectRecord.Path.ToString())
```

<a id="sym-1042931"></a>

## FBlueprintEditor::LoadLibrariesFromAssetRegistry::FExpensiveObjectRecord::FExpensiveObjectRecord

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 2247 · function

```
FBlueprintEditor::LoadLibrariesFromAssetRegistry::FExpensiveObjectRecord::FExpensiveObjectRecord()
```

AST · строки 2247–2247

```
2247 Инициализирует — : Seconds(0.0)
2247 Пустое тело функции.
```

<a id="sym-1042932"></a>

## FBlueprintEditor::LoadLibrariesFromAssetRegistry::FExpensiveObjectRecord::FExpensiveObjectRecord

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 2248 · function

```
FBlueprintEditor::LoadLibrariesFromAssetRegistry::FExpensiveObjectRecord::FExpensiveObjectRecord(double InSeconds,const FName InPath)
```

AST · строки 2248–2248

```
2248 Инициализирует — : Seconds(InSeconds), Path(InPath)
2248 Пустое тело функции.
```

<a id="sym-1042933"></a>

## FBlueprintEditor::LoadLibrariesFromAssetRegistry::__anone448290e0302

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 2306 · function

```
FBlueprintEditor::LoadLibrariesFromAssetRegistry::__anone448290e0302(FExpensiveObjectRecord& A, FExpensiveObjectRecord& B)
```

Лямбда AST · строки 2306–2306

```
2306 Захват лямбды — []
2306 Возвращает A.Seconds > B.Seconds
```

<a id="sym-1042934"></a>

## FBlueprintEditor::ImportNamespace

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 2317 · function

```
void FBlueprintEditor::ImportNamespace(const FString & InNamespace)
```

AST · строки 2317–2322

```
2319 Объявляет — FImportNamespaceExParameters Params;
2320 Вызывает Params.NamespacesToImport.Add(InNamespace)
2321 Вызывает ImportNamespaceEx(Params)
```

<a id="sym-1042935"></a>

## FBlueprintEditor::ImportNamespaceEx

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 2324 · function

```
void FBlueprintEditor::ImportNamespaceEx(const FImportNamespaceExParameters & InParams)
```

AST · строки 2324–2429

```
2327 Объявляет — const bool bIsAutoImportEnabled = GetDefault<UBlueprintEditorSettings>()->bEnableNamespaceImportingFeatures;
2328 Если (InParams.bIsAutoImport && !bIsAutoImportEnabled)
2330   Завершает вызов без значения
2334 Если (InParams.NamespacesToImport.IsEmpty())
2336   Завершает вызов без значения
2339 Объявляет — auto AddNamespaceToImportList = [](UBlueprint* InBlueprint, const FString& InNamespace) -> bool { // No need to include the global namespace (empty string) in the import list. if (!InNamespace.IsEmpty() && !InBlueprint->ImportedNamespaces.Contains(InNamespace)) { InBlueprint->Modify(); InBlueprint->ImportedNamespaces.Add(InNamespace); return true; } return false; };
2354 Объявляет — bool bWasAddedAsImport = false;
2355 Объявляет — const auto& EditingObjs = GetEditingObjects();
2356 Перебор — for (UObject* EditingObj : EditingObjs)
2358   Если (UBlueprint* BlueprintObj = Cast<UBlueprint>(EditingObj))
2361     Перебор — for (const FString& NamespaceToImport : InParams.NamespacesToImport)
2363       Обновляет bWasAddedAsImport операцией |= с AddNamespaceToImportList(BlueprintObj, NamespaceToImport)
2368 Объявляет — auto AddNamespaceToEditorContext = [](TSharedPtr<FBlueprintNamespaceHelper> ImportsHelper, const FString& InNamespace) -> bool { // Note: The global namespace (empty string) is implicitly included. if (!InNamespace.IsEmpty() && !ImportsHelper->IsIncludedInNamespaceList(InNamespace)) { ImportsHelper->AddNamespace(InNamespace); return true; } return false; };
2383 Объявляет — bool bWasAddedToEditorContext = false;
2384 Если (ImportedNamespaceHelper.IsValid())
2386   Перебор — for (const FString& NamespaceToImport : InParams.NamespacesToImport)
2388     Обновляет bWasAddedToEditorContext операцией |= с AddNamespaceToEditorContext(ImportedNamespaceHelper, NamespaceToImport)
2392 Если (bWasAddedAsImport || bWasAddedToEditorContext)
2396   Вызывает LoadLibrariesFromAssetRegistry()
2399   Если (InParams.bIsAutoImport && IsDetailsPanelEditingGlobalOptions())
2401     Вызывает RefreshInspector()
2405   Вызывает InParams.OnPostImportCallback.ExecuteIfBound()
2408   Если (InParams.bIsAutoImport && bWasAddedToEditorContext)
2410     Объявляет — const int32 ImportCount = InParams.NamespacesToImport.Num();
2412     Объявляет — FText NotificationText;
2413     Если (ImportCount > 1)
2415       Объявляет — FFormatNamedArguments FormatArgs;
2416       Вызывает FormatArgs.Add(TEXT("ImportCount"), ImportCount)
2417       Записывает в NotificationText значение FText::Format(LOCTEXT("AutoImportNotification_Multiple", "Imported {ImportCount} namespaces"), FormatArgs)
2419     Иначе
2421       Записывает в NotificationText значение FText::Format(LOCTEXT("AutoImportNotification_Single", "Imported namespace \"{0}\""), FText::FromString(InParams.NamespacesToImport.Array()[0]))
2424     Объявляет — FNotificationInfo Notification(NotificationText);
2425     Записывает в Notification.ExpireDuration значение 3.0f
2426     Вызывает FSlateNotificationManager::Get().AddNotification(Notification)
```

<a id="sym-1042936"></a>

## FBlueprintEditor::ImportNamespaceEx::__anone448290e0402

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 2340 · function

```
bool FBlueprintEditor::ImportNamespaceEx::__anone448290e0402(UBlueprint* InBlueprint, const FString& InNamespace)
```

Лямбда AST · строки 2340–2351

```
2339 Захват лямбды — []
2342 Если (!InNamespace.IsEmpty() && !InBlueprint->ImportedNamespaces.Contains(InNamespace))
2344   Вызывает InBlueprint->Modify()
2345   Вызывает InBlueprint->ImportedNamespaces.Add(InNamespace)
2347   Возвращает true
2350 Возвращает false
```

<a id="sym-1042937"></a>

## FBlueprintEditor::ImportNamespaceEx::__anone448290e0502

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 2369 · function

```
bool FBlueprintEditor::ImportNamespaceEx::__anone448290e0502(TSharedPtr<FBlueprintNamespaceHelper> ImportsHelper, const FString& InNamespace)
```

Лямбда AST · строки 2369–2378

```
2368 Захват лямбды — []
2371 Если (!InNamespace.IsEmpty() && !ImportsHelper->IsIncludedInNamespaceList(InNamespace))
2373   Вызывает ImportsHelper->AddNamespace(InNamespace)
2374   Возвращает true
2377 Возвращает false
```

<a id="sym-1042938"></a>

## FBlueprintEditor::RemoveNamespace

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 2431 · function

```
void FBlueprintEditor::RemoveNamespace(const FString & InNamespace)
```

AST · строки 2431–2461

```
2434 Если (InNamespace.IsEmpty())
2436   Завершает вызов без значения
2440 Объявляет — const auto& EditingObjs = GetEditingObjects();
2441 Перебор — for (UObject* EditingObj : EditingObjs)
2443   Если (UBlueprint* BlueprintObj = Cast<UBlueprint>(EditingObj))
2445     Если (BlueprintObj->ImportedNamespaces.Contains(InNamespace))
2447       Вызывает BlueprintObj->Modify()
2448       Вызывает BlueprintObj->ImportedNamespaces.Remove(InNamespace)
2454 Если (ImportedNamespaceHelper.IsValid())
2456   Если (ImportedNamespaceHelper->IsIncludedInNamespaceList(InNamespace))
2458     Вызывает ImportedNamespaceHelper->RemoveNamespace(InNamespace)
```

<a id="sym-1042939"></a>

## FBlueprintEditor::SelectAndDuplicateNode

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 2463 · function

```
void FBlueprintEditor::SelectAndDuplicateNode(UEdGraphNode * InNode)
```

AST · строки 2463–2470

```
2465 Вызывает check(InNode != nullptr)
2467 Вызывает ClearSelectionStateFor(CurrentUISelection)
2468 Вызывает AddToSelection(InNode)
2469 Вызывает DuplicateNodes()
```

<a id="sym-1042940"></a>

## FBlueprintEditor::RegisterTabSpawners

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 2472 · function

```
void FBlueprintEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 2472–2478

```
2475 Вызывает DocumentManager->SetTabManager(InTabManager)
2477 Вызывает FWorkflowCentricApplication::RegisterTabSpawners(InTabManager)
```

<a id="sym-1042941"></a>

## FBlueprintEditor::SetCurrentMode

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 2480 · function

```
void FBlueprintEditor::SetCurrentMode(FName NewMode)
```

AST · строки 2480–2487

```
2483 Вызывает SetUISelectionState(NAME_None)
2485 Вызывает OnModeSetData.Broadcast( NewMode )
2486 Вызывает FWorkflowCentricApplication::SetCurrentMode(NewMode)
```

<a id="sym-1042942"></a>

## FBlueprintEditor::InitBlueprintEditor

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 2489 · function

```
void FBlueprintEditor::InitBlueprintEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,const TArray<UBlueprint * > & InBlueprints,bool bShouldOpenInDefaultsMode,TSharedPtr<ISCSEditorUICustomization> InSCSEditorUICustomization)
```

AST · строки 2489–2607

```
2496 Вызывает check(InBlueprints.Num() == 1 || bShouldOpenInDefaultsMode)
2498 Записывает в SCSEditorUICustomization значение InSCSEditorUICustomization
2501 Объявляет — bool bNewlyCreated = InBlueprints.Num() == 1 && InBlueprints[0]->bIsNewlyCreated;
2504 Вызывает LoadEditorSettings()
2506 Объявляет — TArray< UObject* > Objects;
2507 Перебор — for (UBlueprint* Blueprint : InBlueprints)
2510   Записывает в Blueprint->bIsNewlyCreated значение false
2512   Вызывает Objects.Add( Blueprint )
2515 Если (!Toolbar.IsValid())
2517   Записывает в Toolbar значение MakeShareable(new FBlueprintEditorToolbar(SharedThis(this)))
2520 Вызывает GetToolkitCommands()->Append(FPlayWorldCommands::GlobalPlayWorldActions.ToSharedRef())
2522 Вызывает CreateDefaultCommands()
2524 Вызывает RegisterMenus()
2527 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
2528 Объявляет — const bool bCreateDefaultToolbar = true;
2529 Объявляет — const FName BlueprintEditorAppName = FName(TEXT("BlueprintEditorApp"));
2530 Вызывает InitAssetEditor(Mode, InitToolkitHost, BlueprintEditorAppName, FTabManager::FLayout::NullLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, Objects)
2531 Вызывает GetEditorModeManager().SetDefaultMode(UBlueprintEditorEdMode::Id)
2533 Если (UModeManagerInteractiveToolsContext* ToolsContext = GetEditorModeManager().GetInteractiveToolsContext())
2535   Вызывает ToolsContext->SetViewportInteractionsEnabled(true)
2538 Вызывает CommonInitialization(InBlueprints, bShouldOpenInDefaultsMode)
2540 Вызывает InitalizeExtenders()
2542 Вызывает RegenerateMenusAndToolbars()
2544 Вызывает RegisterApplicationModes(InBlueprints, bShouldOpenInDefaultsMode, bNewlyCreated)
2547 Вызывает PostLayoutBlueprintEditorInitialization()
2550 Вызывает FBlueprintEditorUtils::FindAndSetDebuggableBlueprintInstances()
2552 Если ( bNewlyCreated )
2554   Если ( UBlueprint* Blueprint = GetBlueprintObj() )
2556     Если ( Blueprint->BlueprintType == BPTYPE_MacroLibrary )
2558       Вызывает NewDocument_OnClick(CGT_NewMacroGraph)
2560     Иначе
2560       Если ( Blueprint->BlueprintType == BPTYPE_Interface )
2562         Вызывает NewDocument_OnClick(CGT_NewFunctionGraph)
2564       Иначе
2564         Если ( Blueprint->BlueprintType == BPTYPE_FunctionLibrary )
2566           Вызывает NewDocument_OnClick(CGT_NewFunctionGraph)
2571 Если ( UBlueprint* Blueprint = GetBlueprintObj() )
2573   Если ( Blueprint->GetClass() == UBlueprint::StaticClass() && Blueprint->BlueprintType == BPTYPE_Normal )
2575     Если ( !bShouldOpenInDefaultsMode )
2577       Вызывает GetToolkitCommands()->ExecuteAction(FFullBlueprintEditorCommands::Get().EditClassDefaults.ToSharedRef())
2582   Если (Blueprint->UpgradeNotesLog.IsValid())
2584     Вызывает DumpMessagesToCompilerLog(Blueprint->UpgradeNotesLog->Messages, true)
2589 Записывает в BlueprintEditorSettingsChangedHandle значение GetMutableDefault<UBlueprintEditorSettings>()->OnSettingChanged() .AddRaw(this, &FBlueprintEditor::OnBlueprintEditorPreferencesChanged)
2591 Записывает в BlueprintProjectSettingsChangedHandle значение GetMutableDefault<UBlueprintEditorProjectSettings>()->OnSettingChanged() .AddRaw(this, &FBlueprintEditor::OnBlueprintProjectSettingsChanged)
2594 Если (const TSharedPtr<SSCSEditorViewport> Viewport = GetSubobjectViewport())
2596   Записывает в ViewportSelectabilityBridge значение MakeUnique<FEditorViewportSelectabilityBridge>(Viewport->GetViewportClient())
2598   Если (const TSharedPtr<FEditorViewportClient>& ViewportClient = Viewport->GetViewportClient())
2600     Если (FEditorModeTools* const ModeTools = ViewportClient->GetModeTools())
2603       Вызывает ModeTools->SetSupportsViewportITF(true)
```

<a id="sym-1042943"></a>

## FBlueprintEditor::InitToolMenuContext

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 2609 · function

```
void FBlueprintEditor::InitToolMenuContext(FToolMenuContext & MenuContext)
```

AST · строки 2609–2616

```
2611 Вызывает FAssetEditorToolkit::InitToolMenuContext(MenuContext)
2613 Объявляет — UBlueprintEditorToolMenuContext* Context = NewObject<UBlueprintEditorToolMenuContext>();
2614 Записывает в Context->BlueprintEditor значение SharedThis(this)
2615 Вызывает MenuContext.AddObject(Context)
```

<a id="sym-1042944"></a>

## FBlueprintEditor::InitalizeExtenders

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 2618 · function

```
void FBlueprintEditor::InitalizeExtenders()
```

AST · строки 2618–2626

```
2620 Объявляет — FBlueprintEditorModule* BlueprintEditorModule = &FModuleManager::LoadModuleChecked<FBlueprintEditorModule>("Kismet");
2621 Объявляет — TSharedPtr<FExtender> CustomExtenders = BlueprintEditorModule->GetMenuExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects());
2622 Вызывает BlueprintEditorModule->OnGatherBlueprintMenuExtensions().Broadcast(CustomExtenders, GetBlueprintObj())
2624 Вызывает AddMenuExtender(CustomExtenders)
2625 Вызывает AddToolbarExtender(CustomExtenders)
```

<a id="sym-1042945"></a>

## FBlueprintEditor::RegisterMenus

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 2628 · function

```
void FBlueprintEditor::RegisterMenus()
```

AST · строки 2628–2635

```
2630 Объявляет — const FName MainMenuName = GetToolMenuName();
2631 Если (!UToolMenus::Get()->IsMenuRegistered(MainMenuName))
2633   Вызывает FKismet2Menu::SetupBlueprintEditorMenu(MainMenuName)
```

<a id="sym-1042946"></a>

## FBlueprintEditor::RegisterApplicationModes

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 2637 · function

```
void FBlueprintEditor::RegisterApplicationModes(const TArray<UBlueprint * > & InBlueprints,bool bShouldOpenInDefaultsMode,bool bNewlyCreated)
```

AST · строки 2637–2700

```
2640 Объявляет — bool bShouldOpenInComponentsMode = !bShouldOpenInDefaultsMode && bNewlyCreated;
2643 Если ( UBlueprint* SingleBP = GetBlueprintObj() )
2645   Если ( !bShouldOpenInDefaultsMode && FBlueprintEditorUtils::IsInterfaceBlueprint(SingleBP) )
2648     Вызывает AddApplicationMode( FBlueprintEditorApplicationModes::BlueprintInterfaceMode, MakeShareable(new FBlueprintInterfaceApplicationMode(SharedThis(this))))
2651     Вызывает SetCurrentMode(FBlueprintEditorApplicationModes::BlueprintInterfaceMode)
2653   Иначе
2653     Если ( SingleBP->BlueprintType == BPTYPE_MacroLibrary )
2656       Вызывает AddApplicationMode( FBlueprintEditorApplicationModes::BlueprintMacroMode, MakeShareable(new FBlueprintMacroApplicationMode(SharedThis(this))))
2659       Вызывает SetCurrentMode(FBlueprintEditorApplicationModes::BlueprintMacroMode)
2661     Иначе
2661       Если ( SingleBP->BlueprintType == BPTYPE_FunctionLibrary )
2663         Вызывает AddApplicationMode( FBlueprintEditorApplicationModes::StandardBlueprintEditorMode, MakeShareable(new FBlueprintEditorUnifiedMode(SharedThis(this), FBlueprintEditorApplicationModes::StandardBlueprintEditorMode, FBlueprintEditorApplicationModes::GetLocalizedMode, CanAccessComponentsMode())))
2666         Вызывает SetCurrentMode(FBlueprintEditorApplicationModes::StandardBlueprintEditorMode)
2668       Иначе
2670         Если ( bShouldOpenInDefaultsMode )
2673           Вызывает AddApplicationMode( FBlueprintEditorApplicationModes::BlueprintDefaultsMode, MakeShareable(new FBlueprintDefaultsApplicationMode(SharedThis(this))))
2676           Вызывает SetCurrentMode(FBlueprintEditorApplicationModes::BlueprintDefaultsMode)
2678         Иначе
2680           Вызывает AddApplicationMode( FBlueprintEditorApplicationModes::StandardBlueprintEditorMode, MakeShareable(new FBlueprintEditorUnifiedMode(SharedThis(this), FBlueprintEditorApplicationModes::StandardBlueprintEditorMode, FBlueprintEditorApplicationModes::GetLocalizedMode, CanAccessComponentsMode())))
2683           Вызывает SetCurrentMode(FBlueprintEditorApplicationModes::StandardBlueprintEditorMode)
2685           Если ( bShouldOpenInComponentsMode && CanAccessComponentsMode() )
2687             Вызывает TabManager->TryInvokeTab(FBlueprintEditorTabs::SCSViewportID)
2692 Иначе
2695   Вызывает AddApplicationMode( FBlueprintEditorApplicationModes::BlueprintDefaultsMode, MakeShareable(new FBlueprintDefaultsApplicationMode(SharedThis(this))))
2698   Вызывает SetCurrentMode(FBlueprintEditorApplicationModes::BlueprintDefaultsMode)
```

<a id="sym-1042947"></a>

## FBlueprintEditor::PostRegenerateMenusAndToolbars

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 2702 · function

```
void FBlueprintEditor::PostRegenerateMenusAndToolbars()
```

AST · строки 2702–2796

```
2704 Объявляет — UBlueprint* BluePrint = GetBlueprintObj();
2706 Если ( BluePrint && !FBlueprintEditorUtils::IsLevelScriptBlueprint( BluePrint ) )
2708   Объявляет — const FText NativeClassNameText = GetParentClassNativeNameText();
2711   Объявляет — TSharedRef<SHorizontalBox> MenuOverlayBox = SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity( FSlateColor::UseSubduedForeground() ) .ShadowOffset( FVector2D::UnitVector ) .Text(LOCTEXT("BlueprintEditor_ParentClass", "Parent class: ")) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SSpacer) .Size(FVector2D(2.0f,1.0f)) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .ShadowOffset(FVector2D::UnitVector) .Text(this, &FBlueprintEditor::GetParentClassNameText) .TextStyle(FAppStyle::Get(), "Common.InheritedFromBlueprintTextStyle") .ToolTipText(LOCTEXT("ParentClassToolTip", "The class that the current Blueprint is based on. The parent provides the base definition, which the current Blueprint extends.")) .Visibility(this, &FBlueprintEditor::GetParentClassNameVisibility) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .VAlign(VAlign_Center) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .OnClicked(this, &FBlueprintEditor::OnFindParentClassInContentBrowserClicked) .IsEnabled(this, &FBlueprintEditor::IsParentClassABlueprint) .Visibility(this, &FBlueprintEditor::GetFindParentClassVisibility) .ToolTipText(LOCTEXT("FindParentInCBToolTip", "Find parent in Content Browser")) .ContentPadding(4.0f) .ForegroundColor(FSlateColor::UseForeground()) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Search")) ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .VAlign(VAlign_Center) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .OnClicked(this, &FBlueprintEditor::OnEditParentClassClicked) .IsEnabled(this, &FBlueprintEditor::IsParentClassAnEditableBlueprint) .Visibility(this, &FBlueprintEditor::GetEditParentClassVisibility) .ToolTipText(LOCTEXT("EditParentClassToolTip", "Open parent in editor")) .ContentPadding(4.0f) .ForegroundColor(FSlateColor::UseForeground()) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Edit")) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SHyperlink) .Style(FAppStyle::Get(), "Common.GotoNativeCodeHyperlink") .IsEnabled(this, &FBlueprintEditor::IsNativeParentClassCodeLinkEnabled) .Visibility(this, &FBlueprintEditor::GetNativeParentClassButtonsVisibility) .OnNavigate(this, &FBlueprintEditor::OnEditParentClassNativeCodeClicked) .Text(this, &FBlueprintEditor::GetTextForNativeParentClassHeaderLink) .ToolTipText(FText::Format(LOCTEXT("GoToCode_ToolTip", "Click to open the source file for the underlying class ({0}) in {1}"), NativeClassNameText, FSourceCodeNavigation::GetSelectedSourceCodeIDE())) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SSpacer) .Size(FVector2D(8.0f, 1.0f)) ] ;
2794   Вызывает SetMenuOverlay( MenuOverlayBox )
```

<a id="sym-1042948"></a>

## FBlueprintEditor::GetParentClassNameText

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 2798 · function

```
FText FBlueprintEditor::GetParentClassNameText() const
```

AST · строки 2798–2802

```
2800 Объявляет — UClass* ParentClass = (GetBlueprintObj() != nullptr) ? *GetBlueprintObj()->ParentClass : nullptr;
2801 Возвращает (ParentClass != nullptr) ? ParentClass->GetDisplayNameText() : LOCTEXT("BlueprintEditor_NoParentClass", "None")
```

<a id="sym-1042949"></a>

## FBlueprintEditor::GetParentClassNativeNameText

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 2804 · function

```
FText FBlueprintEditor::GetParentClassNativeNameText() const
```

AST · строки 2804–2808

```
2806 Объявляет — UClass* ParentClass = (GetBlueprintObj() != nullptr) ? *GetBlueprintObj()->ParentClass : nullptr;
2807 Возвращает (ParentClass != nullptr) ? FText::FromName(ParentClass->GetFName()) : LOCTEXT("BlueprintEditor_NoParentClass", "None")
```

<a id="sym-1042950"></a>

## FBlueprintEditor::IsParentClassABlueprint

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 2810 · function

```
bool FBlueprintEditor::IsParentClassABlueprint() const
```

AST · строки 2810–2813

```
2812 Возвращает FBlueprintEditorUtils::IsParentClassABlueprint(GetBlueprintObj())
```

<a id="sym-1042951"></a>

## FBlueprintEditor::IsParentClassAnEditableBlueprint

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 2815 · function

```
bool FBlueprintEditor::IsParentClassAnEditableBlueprint() const
```

AST · строки 2815–2818

```
2817 Возвращает FBlueprintEditorUtils::IsParentClassAnEditableBlueprint(GetBlueprintObj())
```

<a id="sym-1042952"></a>

## FBlueprintEditor::GetFindParentClassVisibility

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 2820 · function

```
EVisibility FBlueprintEditor::GetFindParentClassVisibility() const
```

AST · строки 2820–2823

```
2822 Возвращает IsParentClassABlueprint() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1042953"></a>

## FBlueprintEditor::GetEditParentClassVisibility

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 2825 · function

```
EVisibility FBlueprintEditor::GetEditParentClassVisibility() const
```

AST · строки 2825–2828

```
2827 Возвращает IsParentClassAnEditableBlueprint() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1042954"></a>

## FBlueprintEditor::IsParentClassNative

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 2830 · function

```
bool FBlueprintEditor::IsParentClassNative() const
```

AST · строки 2830–2846

```
2832 Объявляет — const UBlueprint* Blueprint = GetBlueprintObj();
2833 Если (Blueprint != nullptr)
2835   Объявляет — UClass* ParentClass = Blueprint->ParentClass;
2836   Если (ParentClass != nullptr)
2838     Если (ParentClass->HasAllClassFlags(CLASS_Native))
2840       Возвращает true
2845 Возвращает false
```

<a id="sym-1042955"></a>

## FBlueprintEditor::IsNativeParentClassCodeLinkEnabled

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 2848 · function

```
bool FBlueprintEditor::IsNativeParentClassCodeLinkEnabled() const
```

AST · строки 2848–2852

```
2850 Объявляет — const UBlueprint* Blueprint = GetBlueprintObj();
2851 Возвращает Blueprint && FSourceCodeNavigation::CanNavigateToClass(Blueprint->ParentClass)
```

<a id="sym-1042956"></a>

## FBlueprintEditor::GetNativeParentClassButtonsVisibility

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 2854 · function

```
EVisibility FBlueprintEditor::GetNativeParentClassButtonsVisibility() const
```

AST · строки 2854–2857

```
2856 Возвращает IsNativeParentClassCodeLinkEnabled() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1042957"></a>

## FBlueprintEditor::GetParentClassNameVisibility

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 2859 · function

```
EVisibility FBlueprintEditor::GetParentClassNameVisibility() const
```

AST · строки 2859–2862

```
2861 Возвращает !IsNativeParentClassCodeLinkEnabled() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1042958"></a>

## FBlueprintEditor::OnEditParentClassNativeCodeClicked

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 2864 · function

```
void FBlueprintEditor::OnEditParentClassNativeCodeClicked()
```

AST · строки 2864–2871

```
2866 Объявляет — const UBlueprint* Blueprint = GetBlueprintObj();
2867 Если (Blueprint)
2869   Вызывает FSourceCodeNavigation::NavigateToClass(Blueprint->ParentClass)
```

<a id="sym-1042959"></a>

## FBlueprintEditor::GetTextForNativeParentClassHeaderLink

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 2873 · function

```
FText FBlueprintEditor::GetTextForNativeParentClassHeaderLink() const
```

Возвращает результат GetParentClassNameText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2873–2877

```
2876 Возвращает GetParentClassNameText()
```

<a id="sym-1042960"></a>

## FBlueprintEditor::OnFindParentClassInContentBrowserClicked

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 2879 · function

```
FReply FBlueprintEditor::OnFindParentClassInContentBrowserClicked()
```

AST · строки 2879–2905

```
2881 Объявляет — UBlueprint* Blueprint = GetBlueprintObj();
2882 Если (Blueprint)
2884   Объявляет — UObject* ParentClass = Blueprint->ParentClass;
2885   Если (ParentClass)
2887     Объявляет — UBlueprintGeneratedClass* ParentBlueprintGeneratedClass = Cast<UBlueprintGeneratedClass>( ParentClass );
2888     Если (ParentBlueprintGeneratedClass)
2890       Объявляет — TArray<UObject*> ParentObjectList;
2891       Если (ParentBlueprintGeneratedClass->ClassGeneratedBy)
2893         Вызывает ParentObjectList.Add(ParentBlueprintGeneratedClass->ClassGeneratedBy)
2895       Иначе
2897         Вызывает ParentObjectList.Add(ParentBlueprintGeneratedClass)
2899       Вызывает GEditor->SyncBrowserToObjects(ParentObjectList)
2904 Возвращает FReply::Handled()
```

<a id="sym-1042961"></a>

## FBlueprintEditor::OnEditParentClassClicked

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 2907 · function

```
FReply FBlueprintEditor::OnEditParentClassClicked()
```

AST · строки 2907–2932

```
2909 Объявляет — UBlueprint* Blueprint = GetBlueprintObj();
2910 Если (Blueprint)
2912   Объявляет — UObject* ParentClass = Blueprint->ParentClass;
2913   Если (ParentClass)
2915     Объявляет — UBlueprintGeneratedClass* ParentBlueprintGeneratedClass = Cast<UBlueprintGeneratedClass>( ParentClass );
2916     Если (ParentBlueprintGeneratedClass)
2918       Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(ParentBlueprintGeneratedClass->ClassGeneratedBy)
2920       Если (UObject* DebugObject = Blueprint->GetObjectBeingDebugged())
2922         Если (UBlueprint* ParentBlueprint = Cast<UBlueprint>(ParentBlueprintGeneratedClass->ClassGeneratedBy))
2924           Вызывает ParentBlueprint->SetObjectBeingDebugged(DebugObject)
2931 Возвращает FReply::Handled()
```

<a id="sym-1042962"></a>

## FBlueprintEditor::PostLayoutBlueprintEditorInitialization

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 2934 · function

```
void FBlueprintEditor::PostLayoutBlueprintEditorInitialization()
```

AST · строки 2934–2987

```
2936 Если (UBlueprint* Blueprint = GetBlueprintObj())
2939   Вызывает RefreshEditors()
2942   Если (bBlueprintModifiedOnOpen)
2944     Записывает в bBlueprintModifiedOnOpen значение false
2946     Если (FocusedGraphEdPtr.IsValid())
2948       Объявляет — FNotificationInfo Info( NSLOCTEXT("Kismet", "Blueprint Modified", "Blueprint requires updating. Please resave.") );
2949       Записывает в Info.Image значение FAppStyle::GetBrush(TEXT("Icons.Info"))
2950       Записывает в Info.bFireAndForget значение true
2951       Записывает в Info.bUseSuccessFailIcons значение false
2952       Записывает в Info.ExpireDuration значение 5.0f
2954       Вызывает FocusedGraphEdPtr.Pin()->AddNotification(Info, true)
2958     Объявляет — FString BlueprintName;
2959     Вызывает Blueprint->GetName(BlueprintName)
2961     Объявляет — FFormatNamedArguments Args;
2962     Вызывает Args.Add( TEXT("BlueprintName"), FText::FromString( BlueprintName ) )
2963     Вызывает LogSimpleMessage( FText::Format( LOCTEXT("Blueprint Modified Long", "Blueprint \"{BlueprintName}\" was updated to fix issues detected on load. Please resave."), Args ) )
2967   Объявляет — const bool bCanInvokeCompilerResultsTab = TabManager->HasTabSpawner(FBlueprintEditorTabs::CompilerResultsID);
2970   Объявляет — const bool bIsBlueprintInWarningOrErrorState = !Blueprint->IsUpToDate() || (Blueprint->Status == BS_UpToDateWithWarnings);
2971   Если (bIsBlueprintInWarningOrErrorState && bCanInvokeCompilerResultsTab)
2973     Вызывает TabManager->TryInvokeTab(FBlueprintEditorTabs::CompilerResultsID)
2975   Иначе
2980     Объявляет — TSharedPtr<SDockTab> TabPtr = TabManager->FindExistingLiveTab(FBlueprintEditorTabs::CompilerResultsID);
2981     Если (TabPtr.IsValid() && !bCanInvokeCompilerResultsTab)
2983       Вызывает TabPtr->RequestCloseTab()
```

<a id="sym-1042963"></a>

## FBlueprintEditor::SetupViewForBlueprintEditingMode

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 2989 · function

```
void FBlueprintEditor::SetupViewForBlueprintEditingMode()
```

AST · строки 2989–3010

```
2992 Вызывает StartEditingDefaults(/*bAutoFocus=*/ true)
2996 Вызывает TryInvokingDetailsTab()
2998 Объявляет — UBlueprint* Blueprint = GetBlueprintObj();
2999 Если ((Blueprint != nullptr) && (Blueprint->Status == EBlueprintStatus::BS_Error))
3001   Объявляет — UBlueprintEditorSettings const* BpEditorSettings = GetDefault<UBlueprintEditorSettings>();
3002   Если (BpEditorSettings->bJumpToNodeErrors)
3004     Если (UEdGraphNode* NodeWithError = BlueprintEditorImpl::FindNodeWithError(Blueprint))
3006       Вызывает JumpToNode(NodeWithError, /*bRequestRename =*/false)
```

<a id="sym-1042964"></a>

## FBlueprintEditor::~FBlueprintEditor

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 3012 · function

```
FBlueprintEditor::~FBlueprintEditor()
```

AST · строки 3012–3087

```
3015 Вызывает GetMutableDefault<UBlueprintEditorSettings>()->OnSettingChanged().Remove(BlueprintEditorSettingsChangedHandle)
3016 Вызывает GetMutableDefault<UBlueprintEditorProjectSettings>()->OnSettingChanged().Remove(BlueprintProjectSettingsChangedHandle)
3019 Вызывает DestroyPreview()
3022 Объявляет — UEditorEngine* Editor = (UEditorEngine*)GEngine;
3023 Если (Editor)
3025   Вызывает Editor->UnregisterForUndo(this)
3028 Вызывает CloseMergeTool()
3030 Если (GetBlueprintObj())
3032   Вызывает GetBlueprintObj()->OnChanged().RemoveAll(this)
3033   Вызывает GetBlueprintObj()->OnCompiled().RemoveAll(this)
3034   Вызывает GetBlueprintObj()->OnSetObjectBeingDebugged().RemoveAll(this)
3037 Если (USubobjectDataSubsystem* SubobjectDataSubsystem = USubobjectDataSubsystem::Get())
3039   Вызывает SubobjectDataSubsystem->OnNewSubobjectAdded().RemoveAll(this)
3042 Вызывает FCoreUObjectDelegates::OnPreObjectPropertyChanged.RemoveAll(this)
3043 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
3045 Вызывает FKismetEditorUtilities::OnBlueprintUnloaded.RemoveAll(this)
3047 Вызывает FGlobalTabmanager::Get()->OnActiveTabChanged_Unsubscribe(OnActiveTabChangedDelegateHandle)
3049 Если (FEngineAnalytics::IsAvailable())
3051   Объявляет — const UGeneralProjectSettings& ProjectSettings = *GetDefault<UGeneralProjectSettings>();
3052   Объявляет — FString ProjectID = ProjectSettings.ProjectID.ToString();
3054   Объявляет — TArray<FAnalyticsEventAttribute> BPEditorAttribs;
3055   Вызывает BPEditorAttribs.Add(FAnalyticsEventAttribute(TEXT("GraphActionMenusExecuted.NonContextSensitive"), AnalyticsStats.GraphActionMenusNonCtxtSensitiveExecCount))
3056   Вызывает BPEditorAttribs.Add(FAnalyticsEventAttribute(TEXT("GraphActionMenusExecuted.ContextSensitive"), AnalyticsStats.GraphActionMenusCtxtSensitiveExecCount))
3057   Вызывает BPEditorAttribs.Add(FAnalyticsEventAttribute(TEXT("GraphActionMenusClosed"), AnalyticsStats.GraphActionMenusCancelledCount))
3059   Вызывает BPEditorAttribs.Add(FAnalyticsEventAttribute(TEXT("MyBlueprintDragPlacedNodesCreated"), AnalyticsStats.MyBlueprintNodeDragPlacementCount))
3060   Вызывает BPEditorAttribs.Add(FAnalyticsEventAttribute(TEXT("BlueprintPaletteDragPlacedNodesCreated"), AnalyticsStats.PaletteNodeDragPlacementCount))
3061   Вызывает BPEditorAttribs.Add(FAnalyticsEventAttribute(TEXT("GraphContextNodesCreated" ), AnalyticsStats.NodeGraphContextCreateCount))
3062   Вызывает BPEditorAttribs.Add(FAnalyticsEventAttribute(TEXT("GraphPinContextNodesCreated" ), AnalyticsStats.NodePinContextCreateCount))
3063   Вызывает BPEditorAttribs.Add(FAnalyticsEventAttribute(TEXT("KeymapNodesCreated"), AnalyticsStats.NodeKeymapCreateCount))
3064   Вызывает BPEditorAttribs.Add(FAnalyticsEventAttribute(TEXT("PastedNodesCreated"), AnalyticsStats.NodePasteCreateCount))
3066   Вызывает BPEditorAttribs.Add(FAnalyticsEventAttribute(TEXT("ProjectId"), ProjectID))
3067   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.BlueprintEditorSummary"), BPEditorAttribs)
3069   Цикл — for (auto Iter = AnalyticsStats.GraphDisallowedPinConnections.CreateConstIterator(); Iter; ++Iter)
3071     Объявляет — TArray<FAnalyticsEventAttribute> BPEditorPinConnectAttribs;
3072     Вызывает BPEditorPinConnectAttribs.Add(FAnalyticsEventAttribute(TEXT("FromPin.Category"), Iter->PinTypeCategoryA))
3073     Вызывает BPEditorPinConnectAttribs.Add(FAnalyticsEventAttribute(TEXT("FromPin.IsArray"), Iter->bPinIsArrayA))
3074     Вызывает BPEditorPinConnectAttribs.Add(FAnalyticsEventAttribute(TEXT("FromPin.IsReference"), Iter->bPinIsReferenceA))
3075     Вызывает BPEditorPinConnectAttribs.Add(FAnalyticsEventAttribute(TEXT("FromPin.IsWeakPointer"), Iter->bPinIsWeakPointerA))
3076     Вызывает BPEditorPinConnectAttribs.Add(FAnalyticsEventAttribute(TEXT("ToPin.Category"), Iter->PinTypeCategoryB))
3077     Вызывает BPEditorPinConnectAttribs.Add(FAnalyticsEventAttribute(TEXT("ToPin.IsArray"), Iter->bPinIsArrayB))
3078     Вызывает BPEditorPinConnectAttribs.Add(FAnalyticsEventAttribute(TEXT("ToPin.IsReference"), Iter->bPinIsReferenceB))
3079     Вызывает BPEditorPinConnectAttribs.Add(FAnalyticsEventAttribute(TEXT("ToPin.IsWeakPointer"), Iter->bPinIsWeakPointerB))
3080     Вызывает BPEditorPinConnectAttribs.Add(FAnalyticsEventAttribute(TEXT("ProjectId"), ProjectID))
3082     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.BPDisallowedPinConnection"), BPEditorPinConnectAttribs)
3086 Вызывает SaveEditorSettings()
```

<a id="sym-1042965"></a>

## FBlueprintEditor::FocusInspectorOnGraphSelection

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 3089 · function

```
void FBlueprintEditor::FocusInspectorOnGraphSelection(const FGraphPanelSelectionSet & NewSelection,bool bForceRefresh)
```

AST · строки 3089–3101

```
3092 Если ( NewSelection.Num() > 0 || CurrentUISelection == FBlueprintEditor::SelectionState_Graph )
3094   Вызывает SetUISelectionState(FBlueprintEditor::SelectionState_Graph)
3096   Объявляет — SKismetInspector::FShowDetailsOptions ShowDetailsOptions;
3097   Записывает в ShowDetailsOptions.bForceRefresh значение bForceRefresh
3099   Вызывает Inspector->ShowDetailsForObjects(NewSelection.Array(), ShowDetailsOptions)
```

<a id="sym-1042966"></a>

## FBlueprintEditor::CreateDefaultTabContents

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 3103 · function

```
void FBlueprintEditor::CreateDefaultTabContents(const TArray<UBlueprint * > & InBlueprints)
```

AST · строки 3103–3161

```
3105 Объявляет — UBlueprint* InBlueprint = InBlueprints.Num() == 1 ? InBlueprints[0] : nullptr;
3108 Объявляет — const bool bIsInterface = (InBlueprint && InBlueprint->BlueprintType == BPTYPE_Interface);
3109 Объявляет — const bool bIsMacro = (InBlueprint && InBlueprint->BlueprintType == BPTYPE_MacroLibrary);
3111 Если (InBlueprint)
3113   Записывает в this->BookmarksWidget значение SNew(SBlueprintBookmarks) .EditorContext(SharedThis(this))
3118 Если (IsEditingSingleBlueprint())
3120   Записывает в this->MyBlueprintWidget значение SNew(SMyBlueprint, SharedThis(this))
3121   Записывает в this->ReplaceReferencesWidget значение SNew(SReplaceNodeReferences, SharedThis(this))
3124 Записывает в CompilerResultsListing значение FCompilerResultsLog::GetBlueprintMessageLog(InBlueprint)
3125 Вызывает CompilerResultsListing->OnMessageTokenClicked().AddSP(this, &FBlueprintEditor::OnLogTokenClicked)
3127 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
3128 Записывает в CompilerResults значение MessageLogModule.CreateLogListingWidget( CompilerResultsListing.ToSharedRef() )
3129 Записывает в FindResults значение SNew(SFindInBlueprints, SharedThis(this))
3131 Записывает в this->Inspector значение SNew(SKismetInspector) . HideNameArea(true) . ViewIdentifier(FName("BlueprintInspector")) . Kismet2(SharedThis(this)) . OnFinishedChangingProperties( FOnFinishedChangingProperties::FDelegate::CreateSP(this, &FBlueprintEditor::OnFinishedChangingProperties) )
3138 Если ( InBlueprints.Num() > 0 )
3141   Объявляет — const bool bHideNameArea = bWasOpenedInDefaultsMode;
3143   Записывает в this->DefaultEditor значение SNew(SKismetInspector) . Kismet2(SharedThis(this)) . ViewIdentifier(FName("BlueprintDefaults")) . IsEnabled(!bIsInterface) . ShowPublicViewControl(this, &FBlueprintEditor::ShouldShowPublicViewControl) . ShowTitleArea(false) . HideNameArea(bHideNameArea) . OnFinishedChangingProperties( FOnFinishedChangingProperties::FDelegate::CreateSP( this, &FBlueprintEditor::OnFinishedChangingProperties ) )
3154 Если (InBlueprint && InBlueprint->ParentClass && InBlueprint->ParentClass->IsChildOf(AActor::StaticClass()) && InBlueprint->SimpleConstructionScript )
3159   Вызывает CreateSubobjectEditors()
```

<a id="sym-1042967"></a>

## FBlueprintEditor::CreateSubobjectEditors

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 3163 · function

```
void FBlueprintEditor::CreateSubobjectEditors()
```

AST · строки 3163–3190

```
3165 Объявляет — TArray<TSharedRef<IClassViewerFilter>> ClassFilters;
3166 Если (ImportedClassViewerFilter.IsValid())
3168   Вызывает ClassFilters.Add(ImportedClassViewerFilter.ToSharedRef())
3171 Записывает в SubobjectEditor значение SAssignNew(SubobjectEditor, SSubobjectBlueprintEditor) .ObjectContext(this, &FBlueprintEditor::GetSubobjectEditorObjectContext) .PreviewActor(this, &FBlueprintEditor::GetPreviewActor) .AllowEditing(this, &FBlueprintEditor::InEditingMode) .OnSelectionUpdated(this, &FBlueprintEditor::OnSelectionUpdated) .OnItemDoubleClicked(this, &FBlueprintEditor::OnComponentDoubleClicked) .SubobjectClassListFilters(ClassFilters) .SCSEditorUICustomization(SCSEditorUICustomization)
3180 Вызывает LLM_SCOPE_BYNAME(TEXT("BPCreateSubobjectEditorViewportClient"))
3182 Записывает в SubobjectViewport значение SAssignNew(SubobjectViewport, SSCSEditorViewport) .BlueprintEditor(SharedThis(this)) .ModeTools(EditorModeManager)
3186 Если (USubobjectDataSubsystem* SubobjectDataSubsystem = USubobjectDataSubsystem::Get())
3188   Вызывает SubobjectDataSubsystem->OnNewSubobjectAdded().AddSP(this, &FBlueprintEditor::OnComponentAddedToBlueprint)
```

<a id="sym-1042968"></a>

## FBlueprintEditor::OnLogTokenClicked

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 3192 · function

```
void FBlueprintEditor::OnLogTokenClicked(const TSharedRef<IMessageToken> & Token)
```

AST · строки 3192–3216

```
3194 Если (Token->GetType() == EMessageToken::Object)
3196   Объявляет — const TSharedRef<FUObjectToken> UObjectToken = StaticCastSharedRef<FUObjectToken>(Token);
3197   Если (UObjectToken->GetObject().IsValid())
3199     Вызывает JumpToHyperlink(UObjectToken->GetObject().Get())
3202 Иначе
3202   Если (Token->GetType() == EMessageToken::EdGraph)
3204     Объявляет — const TSharedRef<FEdGraphToken> EdGraphToken = StaticCastSharedRef<FEdGraphToken>(Token);
3205     Объявляет — const UEdGraphPin* PinBeingReferenced = EdGraphToken->GetPin();
3206     Объявляет — const UObject* ObjectBeingReferenced = EdGraphToken->GetGraphObject();
3207     Если (PinBeingReferenced)
3209       Вызывает JumpToPin(PinBeingReferenced)
3211     Иначе
3211       Если (ObjectBeingReferenced)
3213         Вызывает JumpToHyperlink(ObjectBeingReferenced)
```

<a id="sym-1042969"></a>

## FBlueprintEditor::CreateDefaultCommands

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 3219 · function

```
void FBlueprintEditor::CreateDefaultCommands()
```

AST · строки 3219–3519

```
3224 Вызывает FGraphEditorCommands::Register()
3225 Вызывает FBlueprintEditorCommands::Register()
3226 Вызывает FFullBlueprintEditorCommands::Register()
3227 Вызывает FMyBlueprintCommands::Register()
3228 Вызывает FBlueprintSpawnNodeCommands::Register()
3230 Объявляет — static const FName BpEditorModuleName("Kismet");
3231 Объявляет — FBlueprintEditorModule& BlueprintEditorModule = FModuleManager::LoadModuleChecked<FBlueprintEditorModule>(BpEditorModuleName);
3232 Вызывает ToolkitCommands->Append(BlueprintEditorModule.GetsSharedBlueprintEditorCommands())
3234 Вызывает ToolkitCommands->MapAction( FFullBlueprintEditorCommands::Get().Compile, FExecuteAction::CreateSP(this, &FBlueprintEditor::Compile), FCanExecuteAction::CreateSP(this, &FBlueprintEditor::IsCompilingEnabled))
3239 Объявляет — TWeakPtr<FBlueprintEditor> WeakThisPtr = SharedThis(this);
3240 Вызывает ToolkitCommands->MapAction( FFullBlueprintEditorCommands::Get().SaveOnCompile_Never, FExecuteAction::CreateStatic(&BlueprintEditorImpl::SetSaveOnCompileSetting, (ESaveOnCompile)SoC_Never), FCanExecuteAction::CreateSP(this, &FBlueprintEditor::IsSaveOnCompileEnabled), FIsActionChecked::CreateStatic(&BlueprintEditorImpl::IsSaveOnCompileOptionSet, WeakThisPtr, (ESaveOnCompile)SoC_Never) )
3246 Вызывает ToolkitCommands->MapAction( FFullBlueprintEditorCommands::Get().SaveOnCompile_SuccessOnly, FExecuteAction::CreateStatic(&BlueprintEditorImpl::SetSaveOnCompileSetting, (ESaveOnCompile)SoC_SuccessOnly), FCanExecuteAction::CreateSP(this, &FBlueprintEditor::IsSaveOnCompileEnabled), FIsActionChecked::CreateStatic(&BlueprintEditorImpl::IsSaveOnCompileOptionSet, WeakThisPtr, (ESaveOnCompile)SoC_SuccessOnly) )
3252 Вызывает ToolkitCommands->MapAction( FFullBlueprintEditorCommands::Get().SaveOnCompile_Always, FExecuteAction::CreateStatic(&BlueprintEditorImpl::SetSaveOnCompileSetting, (ESaveOnCompile)SoC_Always), FCanExecuteAction::CreateSP(this, &FBlueprintEditor::IsSaveOnCompileEnabled), FIsActionChecked::CreateStatic(&BlueprintEditorImpl::IsSaveOnCompileOptionSet, WeakThisPtr, (ESaveOnCompile)SoC_Always) )
3259 Вызывает ToolkitCommands->MapAction( FFullBlueprintEditorCommands::Get().JumpToErrorNode, FExecuteAction::CreateStatic(&BlueprintEditorImpl::ToggleJumpToErrorNodeSetting), FCanExecuteAction(), FIsActionChecked::CreateStatic(&BlueprintEditorImpl::IsJumpToErrorNodeOptionSet) )
3266 Вызывает ToolkitCommands->MapAction( FFullBlueprintEditorCommands::Get().SwitchToScriptingMode, FExecuteAction::CreateSP(this, &FBlueprintEditor::SetCurrentMode, FBlueprintEditorApplicationModes::StandardBlueprintEditorMode), FCanExecuteAction::CreateSP(this, &FBlueprintEditor::IsEditingSingleBlueprint), FIsActionChecked::CreateSP(this, &FBlueprintEditor::IsModeCurrent, FBlueprintEditorApplicationModes::StandardBlueprintEditorMode))
3272 Вызывает ToolkitCommands->MapAction( FFullBlueprintEditorCommands::Get().SwitchToBlueprintDefaultsMode, FExecuteAction::CreateSP(this, &FBlueprintEditor::SetCurrentMode, FBlueprintEditorApplicationModes::BlueprintDefaultsMode), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FBlueprintEditor::IsModeCurrent, FBlueprintEditorApplicationModes::BlueprintDefaultsMode))
3278 Вызывает ToolkitCommands->MapAction( FFullBlueprintEditorCommands::Get().SwitchToComponentsMode, FExecuteAction::CreateSP(this, &FBlueprintEditor::SetCurrentMode, FBlueprintEditorApplicationModes::BlueprintComponentsMode), FCanExecuteAction::CreateSP(this, &FBlueprintEditor::CanAccessComponentsMode), FIsActionChecked::CreateSP(this, &FBlueprintEditor::IsModeCurrent, FBlueprintEditorApplicationModes::BlueprintComponentsMode))
3284 Вызывает ToolkitCommands->MapAction( FFullBlueprintEditorCommands::Get().EditGlobalOptions, FExecuteAction::CreateSP(this, &FBlueprintEditor::EditGlobalOptions_Clicked), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FBlueprintEditor::IsDetailsPanelEditingGlobalOptions))
3290 Вызывает ToolkitCommands->MapAction( FFullBlueprintEditorCommands::Get().EditClassDefaults, FExecuteAction::CreateSP(this, &FBlueprintEditor::EditClassDefaults_Clicked), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FBlueprintEditor::IsDetailsPanelEditingClassDefaults))
3297 Вызывает ToolkitCommands->MapAction( FBlueprintEditorCommands::Get().FindInBlueprint, FExecuteAction::CreateSP(this, &FBlueprintEditor::FindInBlueprint_Clicked), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::IsInAScriptingMode ) )
3302 Вызывает ToolkitCommands->MapAction( FBlueprintEditorCommands::Get().ReparentBlueprint, FExecuteAction::CreateSP(this, &FBlueprintEditor::ReparentBlueprint_Clicked), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &FBlueprintEditor::ReparentBlueprint_IsVisible) )
3309 Вызывает ToolkitCommands->MapAction( FGenericCommands::Get().Undo, FExecuteAction::CreateSP( this, &FBlueprintEditor::UndoGraphAction ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanUndoGraphAction ) )
3314 Вызывает ToolkitCommands->MapAction( FGenericCommands::Get().Redo, FExecuteAction::CreateSP( this, &FBlueprintEditor::RedoGraphAction ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanRedoGraphAction ) )
3321 Вызывает ToolkitCommands->MapAction( FBlueprintEditorCommands::Get().ZoomToWindow, FExecuteAction::CreateSP( this, &FBlueprintEditor::ZoomToWindow_Clicked ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanZoomToWindow ) )
3326 Вызывает ToolkitCommands->MapAction( FBlueprintEditorCommands::Get().ZoomToSelection, FExecuteAction::CreateSP( this, &FBlueprintEditor::ZoomToSelection_Clicked ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanZoomToSelection ) )
3331 Вызывает ToolkitCommands->MapAction( FBlueprintEditorCommands::Get().NavigateToParent, FExecuteAction::CreateSP( this, &FBlueprintEditor::NavigateToParentGraph ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanNavigateToParentGraph ) )
3336 Вызывает ToolkitCommands->MapAction( FBlueprintEditorCommands::Get().NavigateToParentBackspace, FExecuteAction::CreateSP( this, &FBlueprintEditor::NavigateToParentGraph ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanNavigateToParentGraph ) )
3341 Вызывает ToolkitCommands->MapAction( FBlueprintEditorCommands::Get().NavigateToChild, FExecuteAction::CreateSP( this, &FBlueprintEditor::NavigateToChildGraph ), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::CanNavigateToChildGraph ) )
3346 Вызывает ToolkitCommands->MapAction(FGraphEditorCommands::Get().ShowAllPins, FExecuteAction::CreateSP(this, &FBlueprintEditor::SetPinVisibility, SGraphEditor::Pin_Show), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FBlueprintEditor::GetPinVisibility, SGraphEditor::Pin_Show))
3351 Вызывает ToolkitCommands->MapAction(FGraphEditorCommands::Get().HideNoConnectionPins, FExecuteAction::CreateSP(this, &FBlueprintEditor::SetPinVisibility, SGraphEditor::Pin_HideNoConnection), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FBlueprintEditor::GetPinVisibility, SGraphEditor::Pin_HideNoConnection))
3356 Вызывает ToolkitCommands->MapAction(FGraphEditorCommands::Get().HideNoConnectionNoDefaultPins, FExecuteAction::CreateSP(this, &FBlueprintEditor::SetPinVisibility, SGraphEditor::Pin_HideNoConnectionNoDefault), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FBlueprintEditor::GetPinVisibility, SGraphEditor::Pin_HideNoConnectionNoDefault))
3362 Вызывает ToolkitCommands->MapAction( FBlueprintEditorCommands::Get().CompileBlueprint, FExecuteAction::CreateSP(this, &FBlueprintEditor::Compile), FCanExecuteAction::CreateSP(this, &FBlueprintEditor::IsCompilingEnabled) )
3367 Вызывает ToolkitCommands->MapAction( FBlueprintEditorCommands::Get().RefreshAllNodes, FExecuteAction::CreateSP(this, &FBlueprintEditor::RefreshAllNodes_OnClicked), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::IsInAScriptingMode ) )
3372 Вызывает ToolkitCommands->MapAction( FBlueprintEditorCommands::Get().DeleteUnusedVariables, FExecuteAction::CreateSP(this, &FBlueprintEditor::DeleteUnusedVariables_OnClicked), FCanExecuteAction::CreateSP( this, &FBlueprintEditor::IsInAScriptingMode ) )
3377 Вызывает ToolkitCommands->MapAction( FBlueprintEditorCommands::Get().FindInBlueprints, FExecuteAction::CreateSP(this, &FBlueprintEditor::FindInBlueprints_OnClicked) )
3382 Вызывает ToolkitCommands->MapAction( FBlueprintEditorCommands::Get().ClearAllBreakpoints, FExecuteAction::CreateSP(this, &FBlueprintEditor::ClearAllBreakpoints), FCanExecuteAction::CreateSP(this, &FBlueprintEditor::HasAnyBreakpoints) )
3387 Вызывает ToolkitCommands->MapAction( FBlueprintEditorCommands::Get().DisableAllBreakpoints, FExecuteAction::CreateSP(this, &FBlueprintEditor::DisableAllBreakpoints), FCanExecuteAction::CreateSP(this, &FBlueprintEditor::HasAnyEnabledBreakpoints) )
3392 Вызывает ToolkitCommands->MapAction( FBlueprintEditorCommands::Get().EnableAllBreakpoints, FExecuteAction::CreateSP(this, &FBlueprintEditor::EnableAllBreakpoints), FCanExecuteAction::CreateSP(this, &FBlueprintEditor::HasAnyDisabledBreakpoints) )
3397 Вызывает ToolkitCommands->MapAction( FBlueprintEditorCommands::Get().ClearAllWatches, FExecuteAction::CreateSP(this, &FBlueprintEditor::ClearAllWatches), FCanExecuteAction::CreateSP(this, &FBlueprintEditor::HasAnyWatches) )
3402 Вызывает ToolkitCommands->MapAction( FBlueprintEditorCommands::Get().OpenBlueprintDebugger, FExecuteAction::CreateSP(this, &FBlueprintEditor::OpenBlueprintDebugger), FCanExecuteAction::CreateSP(this, &FBlueprintEditor::CanOpenBlueprintDebugger) )
3408 Вызывает ToolkitCommands->MapAction( FBlueprintEditorCommands::Get().AddNewVariable, FExecuteAction::CreateSP(this, &FBlueprintEditor::OnAddNewVariable), FCanExecuteAction::CreateSP(this, &FBlueprintEditor::InEditingMode), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &FBlueprintEditor::NewDocument_IsVisibleForType, CGT_NewVariable))
3414 Вызывает ToolkitCommands->MapAction( FBlueprintEditorCommands::Get().AddNewLocalVariable, FExecuteAction::CreateSP(this, &FBlueprintEditor::OnAddNewLocalVariable), FCanExecuteAction::CreateSP(this, &FBlueprintEditor::CanAddNewLocalVariable), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &FBlueprintEditor::NewDocument_IsVisibleForType, CGT_NewLocalVariable))
3420 Вызывает ToolkitCommands->MapAction( FBlueprintEditorCommands::Get().AddNewFunction, FExecuteAction::CreateSP(this, &FBlueprintEditor::NewDocument_OnClicked, CGT_NewFunctionGraph), FCanExecuteAction::CreateSP(this, &FBlueprintEditor::InEditingMode), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &FBlueprintEditor::NewDocument_IsVisibleForType, CGT_NewFunctionGraph))
3426 Вызывает ToolkitCommands->MapAction( FBlueprintEditorCommands::Get().AddNewEventGraph, FExecuteAction::CreateSP(this, &FBlueprintEditor::NewDocument_OnClicked, CGT_NewEventGraph), FCanExecuteAction::CreateSP(this, &FBlueprintEditor::InEditingMode), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &FBlueprintEditor::NewDocument_IsVisibleForType, CGT_NewEventGraph))
3432 Вызывает ToolkitCommands->MapAction( FBlueprintEditorCommands::Get().AddNewMacroDeclaration, FExecuteAction::CreateSP(this, &FBlueprintEditor::NewDocument_OnClicked, CGT_NewMacroGraph), FCanExecuteAction::CreateSP(this, &FBlueprintEditor::InEditingMode), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &FBlueprintEditor::NewDocument_IsVisibleForType, CGT_NewMacroGraph))
3438 Вызывает ToolkitCommands->MapAction( FBlueprintEditorCommands::Get().AddNewDelegate, FExecuteAction::CreateSP(this, &FBlueprintEditor::OnAddNewDelegate), FCanExecuteAction::CreateSP(this, &FBlueprintEditor::InEditingMode), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &FBlueprintEditor::AddNewDelegateIsVisible))
3444 Вызывает ToolkitCommands->MapAction( FBlueprintEditorCommands::Get().FindReferencesFromClass, FExecuteAction::CreateSP(this, &FBlueprintEditor::OnListObjectsReferencedByClass), FCanExecuteAction())
3448 Вызывает ToolkitCommands->MapAction( FBlueprintEditorCommands::Get().FindReferencesFromBlueprint, FExecuteAction::CreateSP(this, &FBlueprintEditor::OnListObjectsReferencedByBlueprint), FCanExecuteAction())
3452 Вызывает ToolkitCommands->MapAction( FBlueprintEditorCommands::Get().RepairCorruptedBlueprint, FExecuteAction::CreateSP(this, &FBlueprintEditor::OnRepairCorruptedBlueprint), FCanExecuteAction())
3456 Вызывает ToolkitCommands->MapAction( FBlueprintEditorCommands::Get().AddNewAnimationLayer, FExecuteAction::CreateSP(this, &FBlueprintEditor::NewDocument_OnClicked, CGT_NewAnimationLayer), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &FBlueprintEditor::NewDocument_IsVisibleForType, CGT_NewAnimationLayer))
3462 Вызывает ToolkitCommands->MapAction(FBlueprintEditorCommands::Get().SaveIntermediateBuildProducts, FExecuteAction::CreateSP(this, &FBlueprintEditor::ToggleSaveIntermediateBuildProducts), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FBlueprintEditor::GetSaveIntermediateBuildProducts))
3467 Вызывает ToolkitCommands->MapAction(FBlueprintEditorCommands::Get().BeginBlueprintMerge, FExecuteAction::CreateSP(this, &FBlueprintEditor::CreateMergeToolTab), FCanExecuteAction())
3471 Вызывает ToolkitCommands->MapAction(FBlueprintEditorCommands::Get().GenerateSearchIndex, FExecuteAction::CreateSP(this, &FBlueprintEditor::OnGenerateSearchIndexForDebugging), FCanExecuteAction())
3475 Вызывает ToolkitCommands->MapAction(FBlueprintEditorCommands::Get().DumpCachedIndexData, FExecuteAction::CreateSP(this, &FBlueprintEditor::OnDumpCachedIndexDataForBlueprint), FCanExecuteAction())
3479 Вызывает ToolkitCommands->MapAction(FBlueprintEditorCommands::Get().ShowActionMenuItemSignatures, FExecuteAction::CreateLambda([]() { UBlueprintEditorSettings* Settings = GetMutableDefault<UBlueprintEditorSettings>(); Settings->bShowActionMenuItemSignatures = !Settings->bShowActionMenuItemSignatures; Settings->SaveConfig(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([]()->bool{ return GetDefault<UBlueprintEditorSettings>()->bShowActionMenuItemSignatures; }))
3489 Цикл — for (int32 QuickJumpIndex = 0; QuickJumpIndex < FGraphEditorCommands::Get().QuickJumpCommands.Num(); ++QuickJumpIndex)
3491   Вызывает ToolkitCommands->MapAction( FGraphEditorCommands::Get().QuickJumpCommands[QuickJumpIndex].QuickJump, FExecuteAction::CreateSP(this, &FBlueprintEditor::OnGraphEditorQuickJump, QuickJumpIndex) )
3496   Вызывает ToolkitCommands->MapAction( FGraphEditorCommands::Get().QuickJumpCommands[QuickJumpIndex].SetQuickJump, FExecuteAction::CreateSP(this, &FBlueprintEditor::SetGraphEditorQuickJump, QuickJumpIndex) )
3501   Вызывает ToolkitCommands->MapAction( FGraphEditorCommands::Get().QuickJumpCommands[QuickJumpIndex].ClearQuickJump, FExecuteAction::CreateSP(this, &FBlueprintEditor::ClearGraphEditorQuickJump, QuickJumpIndex) )
3507 Вызывает ToolkitCommands->MapAction( FGraphEditorCommands::Get().ClearAllQuickJumps, FExecuteAction::CreateSP(this, &FBlueprintEditor::ClearAllGraphEditorQuickJumps) )
3512 Вызывает ToolkitCommands->MapAction( FBlueprintEditorCommands::Get().ToggleHideUnrelatedNodes, FExecuteAction::CreateSP(this, &FBlueprintEditor::ToggleHideUnrelatedNodes), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FBlueprintEditor::IsToggleHideUnrelatedNodesChecked), FIsActionButtonVisible() )
```

<a id="sym-1042970"></a>

## FBlueprintEditor::CreateDefaultCommands::__anone448290e0602

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 3481 · function

```
FBlueprintEditor::CreateDefaultCommands::__anone448290e0602()
```

Лямбда AST · строки 3481–3485

```
3480 Захват лямбды — []
3482 Объявляет — UBlueprintEditorSettings* Settings = GetMutableDefault<UBlueprintEditorSettings>();
3483 Записывает в Settings->bShowActionMenuItemSignatures значение !Settings->bShowActionMenuItemSignatures
3484 Вызывает Settings->SaveConfig()
```

<a id="sym-1042971"></a>

## FBlueprintEditor::CreateDefaultCommands::__anone448290e0702

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 3487 · function

```
bool FBlueprintEditor::CreateDefaultCommands::__anone448290e0702()
```

Лямбда AST · строки 3487–3487

```
3487 Захват лямбды — []
3487 Возвращает GetDefault<UBlueprintEditorSettings>()->bShowActionMenuItemSignatures
```

<a id="sym-1042972"></a>

## FBlueprintEditor::OnGenerateSearchIndexForDebugging

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 3521 · function

```
void FBlueprintEditor::OnGenerateSearchIndexForDebugging()
```

AST · строки 3521–3541

```
3523 Объявляет — UBlueprint* Blueprint = GetBlueprintObj();
3524 Если (Blueprint)
3526   Объявляет — FString FileLocation = FPaths::ConvertRelativePathToFull(FPaths::ProjectIntermediateDir() + TEXT("BlueprintSearchTools"));
3527   Объявляет — FString FullPath = FString::Printf(TEXT("%s/%s.index.xml"), *FileLocation, *Blueprint->GetName());
3529   Объявляет — FArchive* DumpFile = IFileManager::Get().CreateFileWriter(*FullPath);
3530   Если (DumpFile)
3532     Объявляет — FString JsonOutput = FFindInBlueprintSearchManager::Get().GenerateSearchIndexForDebugging(Blueprint);
3533     Вызывает DumpFile->Serialize(TCHAR_TO_ANSI(*JsonOutput), JsonOutput.Len())
3535     Вызывает DumpFile->Close()
3536     Операция — delete DumpFile
3538     Вызывает UE_LOGF(LogFindInBlueprint, Log, "Wrote search index to %ls", *FullPath)
```

<a id="sym-1042973"></a>

## FBlueprintEditor::OnDumpCachedIndexDataForBlueprint

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 3543 · function

```
void FBlueprintEditor::OnDumpCachedIndexDataForBlueprint()
```

AST · строки 3543–3567

```
3545 Объявляет — UBlueprint* Blueprint = GetBlueprintObj();
3546 Если (Blueprint)
3548   Объявляет — FString FileLocation = FPaths::ConvertRelativePathToFull(FPaths::ProjectIntermediateDir() + TEXT("BlueprintSearchTools"));
3549   Объявляет — FString FullPath = FString::Printf(TEXT("%s/%s.cache.csv"), *FileLocation, *Blueprint->GetName());
3551   Объявляет — FArchive* DumpFile = IFileManager::Get().CreateFileWriter(*FullPath);
3552   Если (DumpFile)
3554     Объявляет — const FSoftObjectPath AssetPath(Blueprint);
3555     Объявляет — FSearchData SearchData = FFindInBlueprintSearchManager::Get().GetSearchDataForAssetPath(AssetPath);
3556     Если (SearchData.IsValid() && SearchData.ImaginaryBlueprint.IsValid())
3558       Вызывает SearchData.ImaginaryBlueprint->DumpParsedObject(*DumpFile)
3561     Вызывает DumpFile->Close()
3562     Операция — delete DumpFile
3564     Вызывает UE_LOGF(LogFindInBlueprint, Log, "Wrote cached index data to %ls", *FullPath)
```

<a id="sym-1042974"></a>

## FBlueprintEditor::FindInBlueprint_Clicked

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 3569 · function

```
void FBlueprintEditor::FindInBlueprint_Clicked()
```

Передаёт управление SummonSearchUI с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 3569–3572

```
3571 Вызывает SummonSearchUI(true)
```

<a id="sym-1042975"></a>

## FBlueprintEditor::ReparentBlueprint_Clicked

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 3574 · function

```
void FBlueprintEditor::ReparentBlueprint_Clicked()
```

AST · строки 3574–3591

```
3576 Если (!ReparentBlueprint_IsVisible())
3578   Завершает вызов без значения
3581 Объявляет — TArray<UBlueprint*> Blueprints;
3582 Цикл — for (int32 i = 0; i < GetEditingObjects().Num(); ++i)
3584   Объявляет — UBlueprint* Blueprint = Cast<UBlueprint>(GetEditingObjects()[i]);
3585   Если (Blueprint)
3587     Вызывает Blueprints.Add(Blueprint)
3590 Вызывает FBlueprintEditorUtils::OpenReparentBlueprintMenu(Blueprints, GetToolkitHost()->GetParentWidget(), FOnClassPicked::CreateSP(this, &FBlueprintEditor::ReparentBlueprint_NewParentChosen))
```

<a id="sym-1042976"></a>

## FBlueprintEditor::ReparentBlueprint_NewParentChosen

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 3593 · function

```
void FBlueprintEditor::ReparentBlueprint_NewParentChosen(UClass * ChosenClass)
```

AST · строки 3593–3714

```
3595 Объявляет — UBlueprint* BlueprintObj = GetBlueprintObj();
3597 Если ((BlueprintObj != nullptr) && (ChosenClass != nullptr) && (ChosenClass != BlueprintObj->ParentClass))
3600   Объявляет — bool bReparent = true;
3602   Объявляет — FString CommonInterfacesNames;
3603   Перебор — for (const FBPInterfaceDescription& InterdaceDesc : BlueprintObj->ImplementedInterfaces)
3605     Если (ChosenClass->ImplementsInterface(*InterdaceDesc.Interface))
3607       Обновляет CommonInterfacesNames операцией += с InterdaceDesc.Interface->GetName()
3608       Обновляет CommonInterfacesNames операцией += с TCHAR('\n')
3611   Если (!CommonInterfacesNames.IsEmpty())
3613     Объявляет — const FText Title = LOCTEXT("CommonInterfacesTitle", "Common interfaces");
3614     Объявляет — const FText Message = FText::Format( LOCTEXT("ReparentWarning_InterfacesImplemented", "Following interfaces are already implemented. Continue reparenting? \n {0}"), FText::FromString(CommonInterfacesNames));
3618     Объявляет — FSuppressableWarningDialog::FSetupInfo Info(Message, Title, "Warning_CommonInterfacesWhileReparenting");
3619     Записывает в Info.ConfirmText значение LOCTEXT("ReparentYesButton", "Reparent")
3620     Записывает в Info.CancelText значение LOCTEXT("ReparentNoButton", "Cancel")
3622     Объявляет — FSuppressableWarningDialog ReparentBlueprintDlg(Info);
3623     Если (ReparentBlueprintDlg.ShowModal() == FSuppressableWarningDialog::Cancel)
3625       Записывает в bReparent значение false
3631   Если (bReparent && (!BlueprintObj->ParentClass || !ChosenClass->GetDefaultObject()->IsA(BlueprintObj->ParentClass)))
3633     Объявляет — const FText Title = LOCTEXT("ReparentTitle", "Reparent Blueprint");
3634     Объявляет — const FText Message = LOCTEXT("ReparentWarning", "Reparenting this blueprint may cause data loss.  Continue reparenting?");
3637     Объявляет — FSuppressableWarningDialog::FSetupInfo Info( Message, Title, "Warning_ReparentTitle" );
3638     Записывает в Info.ConfirmText значение LOCTEXT("ReparentYesButton", "Reparent")
3639     Записывает в Info.CancelText значение LOCTEXT("ReparentNoButton", "Cancel")
3640     Записывает в Info.CheckBoxText значение FText::GetEmpty()
3642     Объявляет — FSuppressableWarningDialog ReparentBlueprintDlg( Info );
3643     Если ( ReparentBlueprintDlg.ShowModal() == FSuppressableWarningDialog::Cancel )
3645       Записывает в bReparent значение false
3649   Если ( bReparent )
3652     Объявляет — TGuardValue<bool> GuardValue(bIsReparentingBlueprint, true);
3654     Объявляет — const FScopedTransaction Transaction( LOCTEXT("ReparentBlueprint", "Reparent Blueprint") );
3655     Вызывает UE_LOGF(LogBlueprint, Warning, "Reparenting blueprint %ls from %ls to %ls...", *BlueprintObj->GetFullName(), BlueprintObj->ParentClass ? *BlueprintObj->ParentClass->GetName() : TEXT("[None]"), *ChosenClass->GetName())
3657     Вызывает BlueprintObj->Modify()
3658     Если (USimpleConstructionScript* SCS = BlueprintObj->SimpleConstructionScript)
3660       Вызывает SCS->Modify()
3662       Объявляет — const TArray<USCS_Node*>& AllNodes = SCS->GetAllNodes();
3663       Перебор — for(USCS_Node* Node : AllNodes )
3665         Вызывает Node->Modify()
3670     Объявляет — TSet<FString> OldDefaultImports;
3671     Вызывает FBlueprintNamespaceUtilities::GetDefaultImportsForObject(BlueprintObj, OldDefaultImports)
3673     Объявляет — UClass* OldParentClass = BlueprintObj->ParentClass;
3674     Записывает в BlueprintObj->ParentClass значение ChosenClass
3677     Объявляет — TSet<FString> NewDefaultImports;
3678     Вызывает FBlueprintNamespaceUtilities::GetDefaultImportsForObject(BlueprintObj, NewDefaultImports)
3681     Объявляет — FImportNamespaceExParameters Params;
3682     Записывает в Params.bIsAutoImport значение false
3683     Записывает в Params.NamespacesToImport значение OldDefaultImports.Difference(NewDefaultImports)
3684     Вызывает ImportNamespaceEx(Params)
3687     Вызывает EnsureBlueprintIsUpToDate(BlueprintObj)
3688     Вызывает FBlueprintEditorUtils::RefreshAllNodes(GetBlueprintObj())
3689     Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(BlueprintObj)
3693     Если (UBlueprintGeneratedClass* Class = Cast<UBlueprintGeneratedClass>(BlueprintObj->GeneratedClass))
3695       Вызывает Class->PrepareToConformSparseClassData(ChosenClass->GetSparseClassDataStruct())
3698     Вызывает Compile()
3701     Вызывает EnsureBlueprintIsUpToDate(BlueprintObj)
3703     Если (SubobjectEditor.IsValid())
3705       Вызывает SubobjectEditor->UpdateTree()
3711 Записывает в ModifyDuringPIEStatus значение ESafeToModifyDuringPIEStatus::Unknown
3713 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-1042977"></a>

## FBlueprintEditor::ReparentBlueprint_IsVisible

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 3716 · function

```
bool FBlueprintEditor::ReparentBlueprint_IsVisible() const
```

AST · строки 3716–3728

```
3718 Объявляет — UBlueprint* Blueprint = GetBlueprintObj();
3719 Если (Blueprint != nullptr)
3722   Возвращает !FBlueprintEditorUtils::IsInterfaceBlueprint(Blueprint) && InEditingMode() && (BPTYPE_FunctionLibrary != Blueprint->BlueprintType)
3724 Иначе
3726   Возвращает false
```

<a id="sym-1042978"></a>

## FBlueprintEditor::IsDetailsPanelEditingGlobalOptions

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 3730 · function

```
bool FBlueprintEditor::IsDetailsPanelEditingGlobalOptions() const
```

Результат определяет оператор == для левого операнда CurrentUISelection и правого операнда FBlueprintEditor::SelectionState_ClassSettings.

AST · строки 3730–3733

```
3732 Возвращает CurrentUISelection == FBlueprintEditor::SelectionState_ClassSettings
```

<a id="sym-1042979"></a>

## FBlueprintEditor::EditGlobalOptions_Clicked

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 3735 · function

```
void FBlueprintEditor::EditGlobalOptions_Clicked()
```

AST · строки 3735–3754

```
3737 Вызывает SetUISelectionState(FBlueprintEditor::SelectionState_ClassSettings)
3739 Если (bWasOpenedInDefaultsMode)
3741   Вызывает RefreshStandAloneDefaultsEditor()
3743 Иначе
3745   Объявляет — UBlueprint* Blueprint = GetBlueprintObj();
3746   Если (Blueprint != nullptr)
3749     Вызывает Inspector->ShowDetailsForSingleObject(Blueprint)
3751     Вызывает TryInvokingDetailsTab()
```

<a id="sym-1042980"></a>

## FBlueprintEditor::IsDetailsPanelEditingClassDefaults

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 3756 · function

```
bool FBlueprintEditor::IsDetailsPanelEditingClassDefaults() const
```

AST · строки 3756–3774

```
3758 Если (bWasOpenedInDefaultsMode)
3760   Возвращает !IsDetailsPanelEditingGlobalOptions()
3763 Объявляет — UBlueprint* Blueprint = GetBlueprintObj();
3764 Если ( Blueprint != nullptr )
3766   Если ( Blueprint->GeneratedClass != nullptr )
3768     Объявляет — UObject* DefaultObject = GetBlueprintObj()->GeneratedClass->GetDefaultObject();
3769     Возвращает Inspector->IsSelected(DefaultObject)
3773 Возвращает false
```

<a id="sym-1042981"></a>

## FBlueprintEditor::EditClassDefaults_Clicked

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 3776 · function

```
void FBlueprintEditor::EditClassDefaults_Clicked()
```

Передаёт управление StartEditingDefaults с аргументами true, true. Сам вызов записан как отдельная инструкция.

AST · строки 3776–3779

```
3778 Вызывает StartEditingDefaults(true, true)
```

<a id="sym-1042982"></a>

## FBlueprintEditor::ZoomToWindow_Clicked

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 3782 · function

```
void FBlueprintEditor::ZoomToWindow_Clicked()
```

AST · строки 3782–3788

```
3784 Если (SGraphEditor* GraphEd = FocusedGraphEdPtr.Pin().Get())
3786   Вызывает GraphEd->ZoomToFit(/*bOnlySelection=*/ false)
```

<a id="sym-1042983"></a>

## FBlueprintEditor::CanZoomToWindow

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 3790 · function

```
bool FBlueprintEditor::CanZoomToWindow() const
```

Возвращает результат FocusedGraphEdPtr.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3790–3793

```
3792 Возвращает FocusedGraphEdPtr.IsValid()
```

<a id="sym-1042984"></a>

## FBlueprintEditor::ZoomToSelection_Clicked

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 3796 · function

```
void FBlueprintEditor::ZoomToSelection_Clicked()
```

AST · строки 3796–3802

```
3798 Если (SGraphEditor* GraphEd = FocusedGraphEdPtr.Pin().Get())
3800   Вызывает GraphEd->ZoomToFit(/*bOnlySelection=*/ true)
```

<a id="sym-1042985"></a>

## FBlueprintEditor::CanZoomToSelection

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 3804 · function

```
bool FBlueprintEditor::CanZoomToSelection() const
```

Возвращает результат FocusedGraphEdPtr.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3804–3807

```
3806 Возвращает FocusedGraphEdPtr.IsValid()
```

<a id="sym-1042986"></a>

## FBlueprintEditor::NavigateToParentGraphByDoubleClick

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 3810 · function

```
void FBlueprintEditor::NavigateToParentGraphByDoubleClick()
```

AST · строки 3810–3817

```
3812 Объявляет — UBlueprintEditorSettings const* Settings = GetDefault<UBlueprintEditorSettings>();
3813 Если (Settings->bDoubleClickNavigatesToParent)
3815   Вызывает NavigateToParentGraph()
```

<a id="sym-1042987"></a>

## FBlueprintEditor::NavigateToParentGraph

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 3819 · function

```
void FBlueprintEditor::NavigateToParentGraph()
```

AST · строки 3819–3828

```
3821 Если (FocusedGraphEdPtr.IsValid())
3823   Если (UEdGraph* ParentGraph = UEdGraph::GetOuterGraph(FocusedGraphEdPtr.Pin()->GetCurrentGraph()))
3825     Вызывает JumpToHyperlink(ParentGraph, false)
```

<a id="sym-1042988"></a>

## FBlueprintEditor::CanNavigateToParentGraph

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 3830 · function

```
bool FBlueprintEditor::CanNavigateToParentGraph() const
```

AST · строки 3830–3833

```
3832 Возвращает FocusedGraphEdPtr.IsValid() && UEdGraph::GetOuterGraph(FocusedGraphEdPtr.Pin()->GetCurrentGraph())
```

<a id="sym-1042989"></a>

## FBlueprintEditor::NavigateToChildGraph

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 3835 · function

```
void FBlueprintEditor::NavigateToChildGraph()
```

AST · строки 3835–3901

```
3837 Если (FocusedGraphEdPtr.IsValid())
3839   Объявляет — UEdGraph* CurrentGraph = FocusedGraphEdPtr.Pin()->GetCurrentGraph();
3841   Если (CurrentGraph->Nodes.Num() > 0)
3844     Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
3845     Вызывает MenuBuilder.BeginSection("NavigateToGraph", LOCTEXT("ChildGraphPickerDesc", "Navigate to graph"))
3847     Объявляет — TArray<TObjectPtr<UEdGraphNode>> SortedGraphNodes = CurrentGraph->Nodes;
3848     Вызывает SortedGraphNodes.Sort([](UEdGraphNode& A, UEdGraphNode& B) { FText AName = A.GetNodeTitle(ENodeTitleType::ListView); FText BName = B.GetNodeTitle(ENodeTitleType::ListView); return AName.CompareToCaseIgnored(BName) < 0; })
3853     Объявляет — TObjectPtr<UEdGraphNode> SingleNode;
3854     Объявляет — int32 NumEntries = 0;
3856     Перебор — for (const TObjectPtr<UEdGraphNode>& Node : SortedGraphNodes)
3860       Объявляет — UObject* TargetObject = Node->GetJumpTargetForDoubleClick();
3861       Если (TargetObject && Node->CanJumpToDefinition())
3863         Операция — ++NumEntries
3864         Записывает в SingleNode значение Node
3865         Вызывает MenuBuilder.AddMenuEntry( Node->GetNodeTitle(ENodeTitleType::ListView), LOCTEXT("ChildGraphPickerTooltip", "Pick the graph to enter"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this, Node]() { if (Node->CanJumpToDefinition()) { Node->JumpToDefinition(); } // Note that setting the keyboard focus here doesn't work when navigating into a // blendspace (i.e. a UEdGraph). Neither does trying to set the focus to // Node->DEPRECATED_NodeWidget SetKeyboardFocus(); }), FCanExecuteAction()))
3885     Вызывает MenuBuilder.EndSection()
3887     Если (NumEntries > 0)
3891       Вызывает FSlateApplication::Get().PushMenu( GetToolkitHost()->GetParentWidget(), FWidgetPath(), MenuBuilder.MakeWidget(), FSlateApplication::Get().GetCursorPos(), // summon location FPopupTransitionEffect( FPopupTransitionEffect::TypeInPopup ) )
```

<a id="sym-1042990"></a>

## FBlueprintEditor::NavigateToChildGraph::__anone448290e0802

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 3848 · function

```
FBlueprintEditor::NavigateToChildGraph::__anone448290e0802(UEdGraphNode& A, UEdGraphNode& B)
```

Лямбда AST · строки 3848–3851

```
3848 Захват лямбды — []
3849 Объявляет — FText AName = A.GetNodeTitle(ENodeTitleType::ListView);
3850 Объявляет — FText BName = B.GetNodeTitle(ENodeTitleType::ListView);
3851 Возвращает AName.CompareToCaseIgnored(BName) < 0
```

<a id="sym-1042991"></a>

## FBlueprintEditor::NavigateToChildGraph::__anone448290e0902

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 3872 · function

```
FBlueprintEditor::NavigateToChildGraph::__anone448290e0902()
```

Лямбда AST · строки 3872–3881

```
3871 Захват лямбды — [this, Node]
3873 Если (Node->CanJumpToDefinition())
3875   Вызывает Node->JumpToDefinition()
3880 Вызывает SetKeyboardFocus()
```

<a id="sym-1042992"></a>

## FBlueprintEditor::CanNavigateToChildGraph

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 3903 · function

```
bool FBlueprintEditor::CanNavigateToChildGraph() const
```

AST · строки 3903–3918

```
3905 Если (FocusedGraphEdPtr.IsValid())
3907   Объявляет — UEdGraph* CurrentGraph = FocusedGraphEdPtr.Pin()->GetCurrentGraph();
3908   Перебор — for (const TObjectPtr<UEdGraphNode>& Node : CurrentGraph->Nodes)
3910     Объявляет — UObject* TargetObject = Node->GetJumpTargetForDoubleClick();
3911     Если (TargetObject && Node->CanJumpToDefinition())
3913       Возвращает true
3917 Возвращает false
```

<a id="sym-1042993"></a>

## FBlueprintEditor::SetKeyboardFocus

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 3920 · function

```
void FBlueprintEditor::SetKeyboardFocus()
```

AST · строки 3920–3923

```
3922 Вызывает FSlateApplication::Get().SetKeyboardFocus(GetMyBlueprintWidget())
```

<a id="sym-1042994"></a>

## FBlueprintEditor::GetPalette

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 3925 · function

```
TSharedRef<SBlueprintPalette> FBlueprintEditor::GetPalette()
```

AST · строки 3925–3936

```
3929 Если (!Palette.IsValid())
3931   Вызывает SAssignNew(Palette, SBlueprintPalette, SharedThis(this)) .IsEnabled(this, &FBlueprintEditor::IsFocusedGraphEditable)
3935 Возвращает Palette.ToSharedRef()
```

<a id="sym-1042995"></a>

## FBlueprintEditor::TransactionObjectAffectsBlueprint

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 3938 · function

```
bool FBlueprintEditor::TransactionObjectAffectsBlueprint(UObject * InTransactedObject)
```

AST · строки 3938–3946

```
3940 Вызывает check(InTransactedObject)
3942 Объявляет — UBlueprint* BlueprintObj = GetBlueprintObj();
3943 Вызывает check(BlueprintObj)
3945 Возвращает InTransactedObject->GetOutermost() == BlueprintObj->GetOutermost()
```

<a id="sym-1042996"></a>

## FBlueprintEditor::HandleUndoTransaction

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 3948 · function

```
void FBlueprintEditor::HandleUndoTransaction(const FTransaction * Transaction)
```

AST · строки 3948–3984

```
3950 Объявляет — UBlueprint* BlueprintObj = GetBlueprintObj();
3951 Если (BlueprintObj && Transaction)
3953   Объявляет — bool bAffectsBlueprint = false;
3954   Объявляет — const UPackage* BlueprintOutermost = BlueprintObj->GetOutermost();
3957   Объявляет — TArray<UObject*> TransactionObjects;
3958   Вызывает Transaction->GetTransactionObjects(TransactionObjects)
3960   Перебор — for (UObject* Object : TransactionObjects)
3962     Если (TransactionObjectAffectsBlueprint(Object))
3964       Записывает в bAffectsBlueprint значение true
3965       Выходит из ближайшего цикла или switch — break;
3970   Если (bAffectsBlueprint)
3974     Если (CurrentUISelection != SelectionState_Components)
3976       Вызывает SetUISelectionState(NAME_None)
3979     Вызывает RefreshEditors()
3981     Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-1042997"></a>

## FBlueprintEditor::PostUndo

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 3986 · function

```
void FBlueprintEditor::PostUndo(bool bSuccess)
```

AST · строки 3986–3993

```
3988 Если (bSuccess)
3990   Объявляет — const FTransaction* Transaction = GEditor->Trans->GetTransaction(GEditor->Trans->GetQueueLength() - GEditor->Trans->GetUndoCount());
3991   Вызывает HandleUndoTransaction(Transaction)
```

<a id="sym-1042998"></a>

## FBlueprintEditor::PostRedo

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 3995 · function

```
void FBlueprintEditor::PostRedo(bool bSuccess)
```

AST · строки 3995–4002

```
3997 Если (bSuccess)
3999   Объявляет — const FTransaction* Transaction = GEditor->Trans->GetTransaction(GEditor->Trans->GetQueueLength() - GEditor->Trans->GetUndoCount() - 1);
4000   Вызывает HandleUndoTransaction(Transaction)
```

<a id="sym-1042999"></a>

## FBlueprintEditor::UndoGraphAction

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4004 · function

```
void FBlueprintEditor::UndoGraphAction()
```

Передаёт управление GEditor->UndoTransaction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4004–4007

```
4006 Вызывает GEditor->UndoTransaction()
```

<a id="sym-1043000"></a>

## FBlueprintEditor::CanUndoGraphAction

Source/Editor/Kismet/Private/BlueprintEditor.cpp, строка 4009 · function

```
bool FBlueprintEditor::CanUndoGraphAction() const
```

AST · строки 4009–4013

```
4012 Возвращает !IsPlayInEditorActive()
```

