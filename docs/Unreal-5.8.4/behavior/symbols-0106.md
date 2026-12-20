# Записи 105001–106000

[По модулям](README.md) · [Предыдущий том](symbols-0105.md) · [Следующий том](symbols-0107.md)

<a id="sym-105001"></a>

## UBlueprintCameraDirectorEvaluator::ResolveCameraRigProxy

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/BlueprintCameraDirector.cpp, строка 274 · function

```
UCameraRigAsset * UBlueprintCameraDirectorEvaluator::ResolveCameraRigProxy(const UCameraRigProxyAsset * CameraRigProxy) const
```

AST · строки 274–289

```
276 Если (ensure(OwningDirectorEvaluator))
278   Объявляет — const UBlueprintCameraDirector* BlueprintCameraDirector = OwningDirectorEvaluator->GetCameraDirectorAs<UBlueprintCameraDirector>();
279   Если (ensure(BlueprintCameraDirector))
281     Объявляет — const FCameraRigProxyRedirectTable& ProxyTable = BlueprintCameraDirector->CameraRigProxyRedirectTable;
283     Объявляет — FCameraRigProxyResolveParams ResolveParams;
284     Записывает в ResolveParams.CameraRigProxy значение CameraRigProxy
285     Возвращает ProxyTable.ResolveProxy(ResolveParams)
288 Возвращает nullptr
```

<a id="sym-105002"></a>

## UBlueprintCameraDirectorEvaluator::FindEvaluationContextOwnerActor

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/BlueprintCameraDirector.cpp, строка 291 · function

```
AActor * UBlueprintCameraDirectorEvaluator::FindEvaluationContextOwnerActor(TSubclassOf<AActor> ActorClass) const
```

AST · строки 291–315

```
293 Если (EvaluationContext)
295   Если (UActorComponent* ContextOwnerAsComponent = Cast<UActorComponent>(EvaluationContext->GetOwner()))
297     Возвращает ContextOwnerAsComponent->GetOwner()
299   Иначе
299     Если (AActor* ContextOwnerAsActor = Cast<AActor>(EvaluationContext->GetOwner()))
301       Возвращает ContextOwnerAsActor
303     Иначе
305       Возвращает nullptr
308 Иначе
310   Вызывает FFrame::KismetExecutionMessage( TEXT("Can't access evaluation context outside of RunCameraDirector"), ELogVerbosity::Error)
313   Возвращает nullptr
```

<a id="sym-105003"></a>

## UBlueprintCameraDirectorEvaluator::GetInitialContextResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/BlueprintCameraDirector.cpp, строка 317 · function

```
FBlueprintCameraEvaluationDataRef UBlueprintCameraDirectorEvaluator::GetInitialContextResult() const
```

AST · строки 317–330

```
319 Если (EvaluationContext)
321   Возвращает FBlueprintCameraEvaluationDataRef::MakeExternalRef(&EvaluationContext->GetInitialResult())
323 Иначе
325   Вызывает FFrame::KismetExecutionMessage( TEXT("Can't access evaluation context's initial result outside of RunCameraDirector"), ELogVerbosity::Error)
328   Возвращает FBlueprintCameraEvaluationDataRef()
```

<a id="sym-105004"></a>

## UBlueprintCameraDirectorEvaluator::GetConditionalContextResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/BlueprintCameraDirector.cpp, строка 332 · function

```
FBlueprintCameraEvaluationDataRef UBlueprintCameraDirectorEvaluator::GetConditionalContextResult(ECameraEvaluationDataCondition Condition) const
```

AST · строки 332–345

```
334 Если (EvaluationContext)
336   Возвращает FBlueprintCameraEvaluationDataRef::MakeExternalRef(&EvaluationContext->GetOrAddConditionalResult(Condition))
338 Иначе
340   Вызывает FFrame::KismetExecutionMessage( TEXT("Can't access evaluation context's initial result outside of RunCameraDirector"), ELogVerbosity::Error)
343   Возвращает FBlueprintCameraEvaluationDataRef()
```

<a id="sym-105005"></a>

## UBlueprintCameraDirectorEvaluator::GetWorld

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/BlueprintCameraDirector.cpp, строка 347 · function

```
UWorld * UBlueprintCameraDirectorEvaluator::GetWorld() const
```

AST · строки 347–373

```
349 Если (UWorld* CachedWorld = WeakCachedWorld.Get())
351   Возвращает CachedWorld
354 Если (HasAllFlags(RF_ClassDefaultObject))
356   Возвращает nullptr
359 Объявляет — UObject* Outer = GetOuter();
360 Цикл с условием — while (Outer)
362   Объявляет — UWorld* World = Outer->GetWorld();
363   Если (World)
365     Записывает в WeakCachedWorld значение World
366     Возвращает World
369   Записывает в Outer значение Outer->GetOuter()
372 Возвращает nullptr
```

<a id="sym-105006"></a>

## UBlueprintCameraDirectorEvaluator::NativeInitializeCameraDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/BlueprintCameraDirector.cpp, строка 375 · function

```
void UBlueprintCameraDirectorEvaluator::NativeInitializeCameraDirector(UE::Cameras::FCameraDirectorEvaluator * InOwningDirectorEvaluator,const UE::Cameras::FCameraDirectorInitializeParams & Params)
```

AST · строки 375–382

```
377 Объявляет — using namespace UE::Cameras;
379 Вызывает ensure(OwningDirectorEvaluator == nullptr && InOwningDirectorEvaluator != nullptr)
380 Записывает в OwningDirectorEvaluator значение InOwningDirectorEvaluator
381 Записывает в EvaluationContext значение Params.OwnerContext
```

<a id="sym-105007"></a>

## UBlueprintCameraDirectorEvaluator::NativeAbandonCameraDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/BlueprintCameraDirector.cpp, строка 384 · function

```
void UBlueprintCameraDirectorEvaluator::NativeAbandonCameraDirector()
```

Выполняет присваивание OwningDirectorEvaluator из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 384–387

```
386 Записывает в OwningDirectorEvaluator значение nullptr
```

<a id="sym-105008"></a>

## UBlueprintCameraDirectorEvaluator::NativeActivateCameraDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/BlueprintCameraDirector.cpp, строка 389 · function

```
void UBlueprintCameraDirectorEvaluator::NativeActivateCameraDirector(const UE::Cameras::FCameraDirectorActivateParams & Params)
```

AST с фрагментами · строки 389–407

```
391 Объявляет — using namespace UE::Cameras;
393 Вызывает EvaluationResult.Reset()
395 Объявляет — UObject* EvaluationContextOwner = nullptr;
396 Если (EvaluationContext)
398   Записывает в EvaluationContextOwner значение EvaluationContext->GetOwner()
401 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FBlueprintCameraDirectorActivateParams OldParams;
403 Записывает в OldParams.EvaluationContextOwner значение EvaluationContextOwner
404 Вызывает ActivateCameraDirector(EvaluationContextOwner, OldParams)
405 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-105009"></a>

## UBlueprintCameraDirectorEvaluator::NativeDeactivateCameraDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/BlueprintCameraDirector.cpp, строка 409 · function

```
void UBlueprintCameraDirectorEvaluator::NativeDeactivateCameraDirector(const UE::Cameras::FCameraDirectorDeactivateParams & Params)
```

AST с фрагментами · строки 409–425

```
411 Вызывает EvaluationResult.Reset()
413 Объявляет — UObject* EvaluationContextOwner = nullptr;
414 Если (EvaluationContext)
416   Записывает в EvaluationContextOwner значение EvaluationContext->GetOwner()
419 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FBlueprintCameraDirectorDeactivateParams OldParams;
421 Записывает в OldParams.EvaluationContextOwner значение EvaluationContextOwner
422 Вызывает DeactivateCameraDirector(EvaluationContextOwner, OldParams)
423 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-105010"></a>

## UBlueprintCameraDirectorEvaluator::NativeRunCameraDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/BlueprintCameraDirector.cpp, строка 427 · function

```
void UBlueprintCameraDirectorEvaluator::NativeRunCameraDirector(const UE::Cameras::FCameraDirectorEvaluationParams & Params)
```

AST с фрагментами · строки 427–444

```
429 Вызывает EvaluationResult.Reset()
431 Объявляет — UObject* EvaluationContextOwner = nullptr;
432 Если (EvaluationContext)
434   Записывает в EvaluationContextOwner значение EvaluationContext->GetOwner()
437 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FBlueprintCameraDirectorEvaluationParams OldParams;
439 Записывает в OldParams.DeltaTime значение Params.DeltaTime
440 Записывает в OldParams.EvaluationContextOwner значение EvaluationContextOwner
441 Вызывает RunCameraDirector(Params.DeltaTime, EvaluationContextOwner, OldParams)
442 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-105011"></a>

## UBlueprintCameraDirectorEvaluator::NativeAddChildEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/BlueprintCameraDirector.cpp, строка 446 · function

```
bool UBlueprintCameraDirectorEvaluator::NativeAddChildEvaluationContext(UObject * ChildEvaluationContextOwner)
```

AST · строки 446–466

```
448 Объявляет — const FName ChildSlotName = AddChildEvaluationContext(ChildEvaluationContextOwner);
450 Если (!ChildSlotName.IsNone())
452   Объявляет — const int32 NewChildIndex = EvaluationContext->GetChildrenContexts().Num();
454   Вызывает ensure(!ChildrenContextSlotNames.IsValidIndex(NewChildIndex) || ChildrenContextSlotNames[NewChildIndex].IsNone())
455   Если (ChildrenContextSlotNames.Num() <= NewChildIndex)
457     Вызывает ChildrenContextSlotNames.SetNum(NewChildIndex + 1)
460   Записывает в ChildrenContextSlotNames[NewChildIndex] значение ChildSlotName
462   Возвращает true
465 Возвращает false
```

<a id="sym-105012"></a>

## UBlueprintCameraDirectorEvaluator::NativeRemoveChildEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/BlueprintCameraDirector.cpp, строка 468 · function

```
bool UBlueprintCameraDirectorEvaluator::NativeRemoveChildEvaluationContext(UObject * ChildEvaluationContextOwner)
```

AST · строки 468–495

```
470 Объявляет — const int32 ChildIndex = EvaluationContext->GetChildrenContexts().IndexOfByPredicate( [ChildEvaluationContextOwner](TSharedPtr<FCameraEvaluationContext> Item) { return Item->GetOwner() == ChildEvaluationContextOwner; });
475 Если (ChildIndex < 0)
477   Возвращает false
480 Если (!ensure(ChildrenContextSlotNames.IsValidIndex(ChildIndex) && !ChildrenContextSlotNames[ChildIndex].IsNone()))
482   Возвращает false
485 Объявляет — const FName ChildSlotName = ChildrenContextSlotNames[ChildIndex];
486 Объявляет — const bool bRemoved = RemoveChildEvaluationContext(ChildEvaluationContextOwner, ChildSlotName);
487 Если (bRemoved)
489   Записывает в ChildrenContextSlotNames[ChildIndex] значение NAME_None
491   Возвращает true
494 Возвращает false
```

<a id="sym-105013"></a>

## UBlueprintCameraDirectorEvaluator::NativeRemoveChildEvaluationContext::__anon1c6baf6a0102

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/BlueprintCameraDirector.cpp, строка 472 · function

```
UBlueprintCameraDirectorEvaluator::NativeRemoveChildEvaluationContext::__anon1c6baf6a0102(TSharedPtr<FCameraEvaluationContext> Item)
```

Лямбда AST · строки 472–474

```
471 Захват лямбды — [ChildEvaluationContextOwner]
473 Возвращает Item->GetOwner() == ChildEvaluationContextOwner
```

<a id="sym-105014"></a>

## UBlueprintCameraDirector::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/BlueprintCameraDirector.cpp, строка 497 · function

```
FCameraDirectorEvaluatorPtr UBlueprintCameraDirector::OnBuildEvaluator(FCameraDirectorEvaluatorBuilder & Builder) const
```

AST · строки 497–502

```
499 Объявляет — using namespace UE::Cameras;
501 Возвращает Builder.BuildEvaluator<FBlueprintCameraDirectorEvaluator>()
```

<a id="sym-105015"></a>

## UBlueprintCameraDirector::OnBuildCameraDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/BlueprintCameraDirector.cpp, строка 504 · function

```
void UBlueprintCameraDirector::OnBuildCameraDirector(UE::Cameras::FCameraBuildContext & BuildContext)
```

AST · строки 504–514

```
506 Объявляет — using namespace UE::Cameras;
509 Если (!CameraDirectorEvaluatorClass)
511   Вызывает BuildContext.BuildLog.AddMessage(EMessageSeverity::Error, LOCTEXT("MissingBlueprintClass", "No evaluator Blueprint class is set."))
512   Завершает вызов без значения
```

<a id="sym-105016"></a>

## UBlueprintCameraDirector::OnGatherRigUsageInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/BlueprintCameraDirector.cpp, строка 516 · function

```
void UBlueprintCameraDirector::OnGatherRigUsageInfo(FCameraDirectorRigUsageInfo & UsageInfo) const
```

AST · строки 516–544

```
518 Объявляет — using namespace UE::Cameras;
520 Если (!CameraDirectorEvaluatorClass)
522   Завершает вызов без значения
525 Ветка препроцессора — #if WITH_EDITORONLY_DATA
527   Объявляет — UBlueprint* EvaluatorBlueprint = Cast<UBlueprint>(CameraDirectorEvaluatorClass->ClassGeneratedBy);
528   Если (!ensure(EvaluatorBlueprint))
530     Завершает вызов без значения
533   Объявляет — TArray<UClass*> RefClasses { UCameraRigAsset::StaticClass(), UCameraRigProxyAsset::StaticClass() };
534   Объявляет — FOutgoingReferenceFinder ReferenceFinder(EvaluatorBlueprint, RefClasses);
535   Записывает в ReferenceFinder.MaxDistance значение GetDefault<UGameplayCamerasSettings>()->MaxUsageSearchDistance
538   Записывает в ReferenceFinder.ExcludeClasses значение RefClasses
539   Вызывает ReferenceFinder.CollectReferences()
540   Вызывает ReferenceFinder.GetReferencesOfClass<UCameraRigAsset>(UsageInfo.CameraRigs)
541   Вызывает ReferenceFinder.GetReferencesOfClass<UCameraRigProxyAsset>(UsageInfo.CameraRigProxies)
```

<a id="sym-105017"></a>

## UBlueprintCameraDirector::OnExtendAssetRegistryTags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/BlueprintCameraDirector.cpp, строка 546 · function

```
void UBlueprintCameraDirector::OnExtendAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 546–558

```
548 Ветка препроцессора — #if WITH_EDITORONLY_DATA
549   Если (CameraDirectorEvaluatorClass && CameraDirectorEvaluatorClass->ClassGeneratedBy)
551     Объявляет — FAssetRegistryTag ExternalDirectorTag;
552     Записывает в ExternalDirectorTag.Type значение FAssetRegistryTag::ETagType::TT_Hidden
553     Записывает в ExternalDirectorTag.Name значение TEXT("ExternalDirector")
554     Записывает в ExternalDirectorTag.Value значение CameraDirectorEvaluatorClass->ClassGeneratedBy->GetPathName()
555     Вызывает Context.AddTag(ExternalDirectorTag)
```

<a id="sym-105018"></a>

## UCameraDirectorStateTreeSchema::UCameraDirectorStateTreeSchema

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/CameraDirectorStateTreeSchema.cpp, строка 19 · function

```
UCameraDirectorStateTreeSchema::UCameraDirectorStateTreeSchema()
```

AST · строки 19–30

```
21 Объявляет — using namespace UE::Cameras;
23 Вызывает ContextDataDescs.Append({ // EvaluationContextOwner: {A474F4B3-A82F-45C2-9405-3535F711751B} FStateTreeExternalDataDesc( FStateTreeContextDataNames::ContextOwner, UObject::StaticClass(), FGuid(0xA474F4B3, 0xA82F45C2, 0x94053535, 0xF711751B)) })
```

<a id="sym-105019"></a>

## UCameraDirectorStateTreeSchema::IsStructAllowed

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/CameraDirectorStateTreeSchema.cpp, строка 32 · function

```
bool UCameraDirectorStateTreeSchema::IsStructAllowed(const UScriptStruct * InScriptStruct) const
```

AST · строки 32–44

```
34 Возвращает // Common structs. InScriptStruct->IsChildOf(FStateTreeConditionCommonBase::StaticStruct()) || InScriptStruct->IsChildOf(FStateTreeConsiderationCommonBase::StaticStruct()) || InScriptStruct->IsChildOf(FStateTreeEvaluatorCommonBase::StaticStruct()) || InScriptStruct->IsChildOf(FStateTreeTaskCommonBase::StaticStruct()) // GameplayCameras structs. || InScriptStruct->IsChildOf(FGameplayCamerasStateTreeTask::StaticStruct()) || InScriptStruct->IsChildOf(FGameplayCamerasStateTreeCondition::StaticStruct())
```

<a id="sym-105020"></a>

## UCameraDirectorStateTreeSchema::IsClassAllowed

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/CameraDirectorStateTreeSchema.cpp, строка 46 · function

```
bool UCameraDirectorStateTreeSchema::IsClassAllowed(const UClass * InClass) const
```

Возвращает результат IsChildOfBlueprintBase с аргументами InClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает IsChildOfBlueprintBase(InClass)
```

<a id="sym-105021"></a>

## UCameraDirectorStateTreeSchema::IsExternalItemAllowed

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/CameraDirectorStateTreeSchema.cpp, строка 51 · function

```
bool UCameraDirectorStateTreeSchema::IsExternalItemAllowed(const UStruct & InStruct) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–54

```
53 Возвращает true
```

<a id="sym-105022"></a>

## FCameraDirectorStateTreeEvaluationData::Reset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/CameraDirectorStateTreeSchema.cpp, строка 56 · function

```
void FCameraDirectorStateTreeEvaluationData::Reset()
```

AST · строки 56–60

```
58 Вызывает ActiveCameraRigs.Reset()
59 Вызывает ActiveCameraRigProxies.Reset()
```

<a id="sym-105023"></a>

## UE::Cameras::FPriorityQueueCameraDirectorEvaluator::FEntry::GetPriority

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/PriorityQueueCameraDirector.cpp, строка 13 · function

```
int32 UE::Cameras::FPriorityQueueCameraDirectorEvaluator::FEntry::GetPriority() const
```

Границы Ctags · строки 13–24

```
15 Выбор ветви — switch (PriorityGiver.GetIndex())
17   Ветка FPriorityGiver::IndexOfType<int32>()
18     Возвращает PriorityGiver.Get<int32>()
19   Ветка FPriorityGiver::IndexOfType<IPriorityQueueEntry*>()
20     Возвращает PriorityGiver.Get<IPriorityQueueEntry*>()->GetPriority()
21   Ветка default
22     Возвращает 0
```

<a id="sym-105024"></a>

## UE::Cameras::UE_DEFINE_CAMERA_DIRECTOR_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/PriorityQueueCameraDirector.cpp, строка 26 · function

```
UE::Cameras::UE_DEFINE_CAMERA_DIRECTOR_EVALUATOR(FPriorityQueueCameraDirectorEvaluator)
```

Границы Ctags · строки 26–32

```
30 Вызывает Super::AddChildEvaluationContext(InContext)
31 Записывает в Entries.Last().PriorityGiver значение FPriorityGiver(TInPlaceType<int32>(), Priority)
```

<a id="sym-105025"></a>

## UE::Cameras::FPriorityQueueCameraDirectorEvaluator::AddChildEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/PriorityQueueCameraDirector.cpp, строка 34 · function

```
void UE::Cameras::FPriorityQueueCameraDirectorEvaluator::AddChildEvaluationContext(TSharedRef<FCameraEvaluationContext> InContext,IPriorityQueueEntry * PriorityEntry)
```

AST · строки 34–38

```
36 Вызывает Super::AddChildEvaluationContext(InContext)
37 Записывает в Entries.Last().PriorityGiver значение FPriorityGiver(TInPlaceType<IPriorityQueueEntry*>(), PriorityEntry)
```

<a id="sym-105026"></a>

## UE::Cameras::FPriorityQueueCameraDirectorEvaluator::OnAddChildEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/PriorityQueueCameraDirector.cpp, строка 40 · function

```
void UE::Cameras::FPriorityQueueCameraDirectorEvaluator::OnAddChildEvaluationContext(const FChildContextManulationParams & Params,FChildContextManulationResult & Result)
```

AST · строки 40–44

```
42 Вызывает Entries.Add(FEntry{ Params.ChildContext, FPriorityGiver(TInPlaceType<int32>(), 0) })
43 Записывает в Result.Result значение EChildContextManipulationResult::Success
```

<a id="sym-105027"></a>

## UE::Cameras::FPriorityQueueCameraDirectorEvaluator::OnRemoveChildEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/PriorityQueueCameraDirector.cpp, строка 46 · function

```
void UE::Cameras::FPriorityQueueCameraDirectorEvaluator::OnRemoveChildEvaluationContext(const FChildContextManulationParams & Params,FChildContextManulationResult & Result)
```

AST · строки 46–59

```
48 Записывает в Result.Result значение EChildContextManipulationResult::Failure
50 Цикл — for (auto It = Entries.CreateIterator(); It; ++It)
52   Если (It->ChildContext == Params.ChildContext)
54     Вызывает It.RemoveCurrent()
55     Записывает в Result.Result значение EChildContextManipulationResult::Success
56     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-105028"></a>

## UE::Cameras::FPriorityQueueCameraDirectorEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/PriorityQueueCameraDirector.cpp, строка 61 · function

```
void UE::Cameras::FPriorityQueueCameraDirectorEvaluator::OnRun(const FCameraDirectorEvaluationParams & Params,FCameraDirectorEvaluationResult & OutResult)
```

AST · строки 61–83

```
63 Если (Entries.Num() > 0)
65   Объявляет — FEntryArray EntriesCopy(Entries);
66   Вызывает Algo::StableSortBy(EntriesCopy, &FEntry::GetPriority)
68   Объявляет — const FEntry& HighestPriorityEntry = EntriesCopy.Last();
69   Если (ensure(HighestPriorityEntry.ChildContext))
71     Если (FCameraDirectorEvaluator* DirectorEvaluator = HighestPriorityEntry.ChildContext->GetDirectorEvaluator())
73       Объявляет — FCameraDirectorEvaluationParams ChildParams(Params);
74       Вызывает DirectorEvaluator->Run(ChildParams, OutResult)
76       Если (OutResult.Requests.Num() > 0)
78         Завершает вызов без значения
```

<a id="sym-105029"></a>

## UPriorityQueueCameraDirector::UPriorityQueueCameraDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/PriorityQueueCameraDirector.cpp, строка 87 · function

```
UPriorityQueueCameraDirector::UPriorityQueueCameraDirector(const FObjectInitializer & ObjectInit)
```

AST · строки 87–90

```
88 Инициализирует — : Super(ObjectInit)
89 Пустое тело функции.
```

<a id="sym-105030"></a>

## UPriorityQueueCameraDirector::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/PriorityQueueCameraDirector.cpp, строка 92 · function

```
FCameraDirectorEvaluatorPtr UPriorityQueueCameraDirector::OnBuildEvaluator(FCameraDirectorEvaluatorBuilder & Builder) const
```

AST · строки 92–96

```
94 Объявляет — using namespace UE::Cameras;
95 Возвращает Builder.BuildEvaluator<FPriorityQueueCameraDirectorEvaluator>()
```

<a id="sym-105031"></a>

## UE::Cameras::FSingleCameraDirectorEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/SingleCameraDirector.cpp, строка 20 · function

```
void UE::Cameras::FSingleCameraDirectorEvaluator::OnRun(const FCameraDirectorEvaluationParams & Params,FCameraDirectorEvaluationResult & OutResult)
```

AST · строки 20–27

```
22 Объявляет — const USingleCameraDirector* SingleDirector = GetCameraDirectorAs<USingleCameraDirector>();
23 Если (SingleDirector->CameraRig)
25   Вызывает OutResult.Add(GetEvaluationContext(), SingleDirector->CameraRig)
```

<a id="sym-105032"></a>

## USingleCameraDirector::USingleCameraDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/SingleCameraDirector.cpp, строка 34 · function

```
USingleCameraDirector::USingleCameraDirector(const FObjectInitializer & ObjectInit)
```

AST · строки 34–37

```
35 Инициализирует — : Super(ObjectInit)
36 Пустое тело функции.
```

<a id="sym-105033"></a>

## USingleCameraDirector::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/SingleCameraDirector.cpp, строка 39 · function

```
FCameraDirectorEvaluatorPtr USingleCameraDirector::OnBuildEvaluator(FCameraDirectorEvaluatorBuilder & Builder) const
```

AST · строки 39–43

```
41 Объявляет — using namespace UE::Cameras;
42 Возвращает Builder.BuildEvaluator<FSingleCameraDirectorEvaluator>()
```

<a id="sym-105034"></a>

## USingleCameraDirector::OnBuildCameraDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/SingleCameraDirector.cpp, строка 45 · function

```
void USingleCameraDirector::OnBuildCameraDirector(UE::Cameras::FCameraBuildContext & BuildContext)
```

AST · строки 45–51

```
47 Если (!CameraRig)
49   Вызывает BuildContext.BuildLog.AddMessage(EMessageSeverity::Error, this, LOCTEXT("MissingCameraRig", "No camera rig is set."))
```

<a id="sym-105035"></a>

## USingleCameraDirector::OnGatherRigUsageInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/SingleCameraDirector.cpp, строка 53 · function

```
void USingleCameraDirector::OnGatherRigUsageInfo(FCameraDirectorRigUsageInfo & UsageInfo) const
```

AST · строки 53–59

```
55 Если (CameraRig)
57   Вызывает UsageInfo.CameraRigs.Add(CameraRig)
```

<a id="sym-105036"></a>

## UE::Cameras::FStateTreeCameraDirectorEvaluator::OnActivate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/StateTreeCameraDirector.cpp, строка 36 · prototype

```
void UE::Cameras::FStateTreeCameraDirectorEvaluator::OnActivate(const FCameraDirectorActivateParams & Params,FCameraDirectorEvaluationResult & OutResult)
```

Комментарий исходника

```
FCameraDirectorEvaluator interface.
```

<a id="sym-105037"></a>

## UE::Cameras::FStateTreeCameraDirectorEvaluator::OnDeactivate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/StateTreeCameraDirector.cpp, строка 37 · prototype

```
void UE::Cameras::FStateTreeCameraDirectorEvaluator::OnDeactivate(const FCameraDirectorDeactivateParams & Params,FCameraDirectorEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105042)

<a id="sym-105038"></a>

## UE::Cameras::FStateTreeCameraDirectorEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/StateTreeCameraDirector.cpp, строка 38 · prototype

```
void UE::Cameras::FStateTreeCameraDirectorEvaluator::OnRun(const FCameraDirectorEvaluationParams & Params,FCameraDirectorEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105043)

<a id="sym-105039"></a>

## UE::Cameras::FStateTreeCameraDirectorEvaluator::OnAddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/StateTreeCameraDirector.cpp, строка 39 · prototype

```
void UE::Cameras::FStateTreeCameraDirectorEvaluator::OnAddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0106.md#sym-105046)

<a id="sym-105040"></a>

## UE::Cameras::FStateTreeCameraDirectorEvaluator::SetContextRequirements

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/StateTreeCameraDirector.cpp, строка 43 · prototype

```
bool UE::Cameras::FStateTreeCameraDirectorEvaluator::SetContextRequirements(TSharedPtr<const FCameraEvaluationContext> OwnerContext,FStateTreeExecutionContext & StateTreeContext)
```

[Разбор связанной реализации](symbols-0106.md#sym-105044)

<a id="sym-105041"></a>

## UE::Cameras::UE_DEFINE_CAMERA_DIRECTOR_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/StateTreeCameraDirector.cpp, строка 52 · function

```
UE::Cameras::UE_DEFINE_CAMERA_DIRECTOR_EVALUATOR(FStateTreeCameraDirectorEvaluator)
```

Границы Ctags · строки 52–103

```
56 Объявляет — const UStateTreeCameraDirector* StateTreeDirector = GetCameraDirectorAs<UStateTreeCameraDirector>();
57 Объявляет — const FStateTreeReference& StateTreeReference = StateTreeDirector->StateTreeReference;
58 Объявляет — const UStateTree* StateTree = StateTreeReference.GetStateTree();
60 Если (!StateTree)
62   Вызывает UE_LOGF(LogCameraSystem, Error, "Can't activate camera director '%ls': it doesn't have a valid StateTree asset specified.", *GetNameSafe(StateTreeDirector))
65   Завершает вызов без значения
68 Объявляет — UObject* ContextOwner = GetEvaluationContext()->GetOwner();
69 Если (!ContextOwner)
71   Вызывает UE_LOGF(LogCameraSystem, Error, "Can't activate camera director '%ls': the evaluation context doesn't have a valid owner.", *GetNameSafe(StateTreeDirector))
74   Завершает вызов без значения
77 Объявляет — FStateTreeExecutionContext StateTreeContext(*ContextOwner, *StateTree, StateTreeInstanceData);
79 Если (!StateTreeContext.IsValid())
81   Вызывает UE_LOGF(LogCameraSystem, Error, "Can't activate camera director '%ls': initialization of execution context for StateTree asset '%ls' " "and context owner '%ls' failed.", *GetNameSafe(StateTreeDirector), *GetNameSafe(StateTree), *GetNameSafe(ContextOwner))
85   Завершает вызов без значения
90 Если (!SetContextRequirements(GetEvaluationContext(), StateTreeContext))
92   Вызывает UE_LOGF(LogCameraSystem, Error, "Can't activate camera director '%ls': failed to setup external data views for StateTree asset '%ls'.", *GetNameSafe(StateTreeDirector), *GetNameSafe(StateTree))
95   Завершает вызов без значения
98 Ветка препроцессора — #if UE_VERSION_NEWER_THAN_OR_EQUAL(5,8,0)
99   Вызывает StateTreeContext.Start(StateTreeReference.GetGlobalParameters())
100   Ветка препроцессора — #else
101     Вызывает StateTreeContext.Start(&StateTreeReference.GetParameters())
```

<a id="sym-105042"></a>

## UE::Cameras::FStateTreeCameraDirectorEvaluator::OnDeactivate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/StateTreeCameraDirector.cpp, строка 105 · function

```
void UE::Cameras::FStateTreeCameraDirectorEvaluator::OnDeactivate(const FCameraDirectorDeactivateParams & Params,FCameraDirectorEvaluationResult & OutResult)
```

AST · строки 105–134

```
107 Объявляет — const UStateTreeCameraDirector* StateTreeDirector = GetCameraDirectorAs<UStateTreeCameraDirector>();
108 Объявляет — const FStateTreeReference& StateTreeReference = StateTreeDirector->StateTreeReference;
109 Объявляет — const UStateTree* StateTree = StateTreeReference.GetStateTree();
111 Объявляет — UObject* ContextOwner = GetEvaluationContext()->GetOwner();
112 Если (!ContextOwner)
114   Вызывает UE_LOGF(LogCameraSystem, Error, "Can't deactivate camera director '%ls': the evaluation context doesn't have a valid owner.", *GetNameSafe(StateTreeDirector))
117   Завершает вызов без значения
120 Если (!StateTree)
122   Вызывает UE_LOGF(LogCameraSystem, Error, "Can't deactivate camera director '%ls': it doesn't have a valid StateTree asset specified.", *GetNameSafe(StateTreeDirector))
125   Завершает вызов без значения
128 Объявляет — FStateTreeExecutionContext StateTreeContext(*ContextOwner, *StateTree, StateTreeInstanceData);
130 Если (SetContextRequirements(GetEvaluationContext(), StateTreeContext))
132   Вызывает StateTreeContext.Stop()
```

<a id="sym-105043"></a>

## UE::Cameras::FStateTreeCameraDirectorEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/StateTreeCameraDirector.cpp, строка 136 · function

```
void UE::Cameras::FStateTreeCameraDirectorEvaluator::OnRun(const FCameraDirectorEvaluationParams & Params,FCameraDirectorEvaluationResult & OutResult)
```

AST · строки 136–183

```
138 Объявляет — const UStateTreeCameraDirector* StateTreeDirector = GetCameraDirectorAs<UStateTreeCameraDirector>();
139 Объявляет — const FStateTreeReference& StateTreeReference = StateTreeDirector->StateTreeReference;
140 Объявляет — const UStateTree* StateTree = StateTreeReference.GetStateTree();
142 Объявляет — UObject* ContextOwner = GetEvaluationContext()->GetOwner();
144 Если (!StateTree || !ContextOwner)
147   Завершает вызов без значения
150 Объявляет — FStateTreeExecutionContext StateTreeContext(*ContextOwner, *StateTree, StateTreeInstanceData);
152 Если (SetContextRequirements(GetEvaluationContext(), StateTreeContext))
154   Вызывает StateTreeContext.Tick(Params.DeltaTime)
156   Перебор — for (const UCameraRigAsset* ActiveCameraRig : EvaluationData.ActiveCameraRigs)
158     Если (ActiveCameraRig)
160       Вызывает OutResult.Add(GetEvaluationContext(), ActiveCameraRig)
162     Иначе
164       Вызывает UE_LOGF(LogCameraSystem, Error, "Null camera rig specified in camera director '%ls'.", *StateTree->GetPathName())
169   Перебор — for (const UCameraRigProxyAsset* ActiveCameraRigProxy : EvaluationData.ActiveCameraRigProxies)
171     Если (ActiveCameraRigProxy)
173       Вызывает OutResult.Add(GetEvaluationContext(), ActiveCameraRigProxy)
175     Иначе
177       Вызывает UE_LOGF(LogCameraSystem, Error, "Null camera rig proxy specified in camera director '%ls'.", *StateTree->GetPathName())
```

<a id="sym-105044"></a>

## UE::Cameras::FStateTreeCameraDirectorEvaluator::SetContextRequirements

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/StateTreeCameraDirector.cpp, строка 185 · function

```
bool UE::Cameras::FStateTreeCameraDirectorEvaluator::SetContextRequirements(TSharedPtr<const FCameraEvaluationContext> OwnerContext,FStateTreeExecutionContext & StateTreeContext)
```

AST · строки 185–210

```
187 Объявляет — UObject* ContextOwner = OwnerContext->GetOwner();
188 Вызывает StateTreeContext.SetContextDataByName( FStateTreeContextDataNames::ContextOwner, FStateTreeDataView(ContextOwner))
192 Вызывает EvaluationData.Reset()
194 Вызывает StateTreeContext.SetCollectExternalDataCallback(FOnCollectStateTreeExternalData::CreateLambda( [this](const FStateTreeExecutionContext& Context, const UStateTree* StateTree, TArrayView<const FStateTreeExternalDataDesc> ExternalDescs, TArrayView<FStateTreeDataView> OutDataViews) { for (int32 Index = 0; Index < ExternalDescs.Num(); Index++) { const FStateTreeExternalDataDesc& ExternalDesc(ExternalDescs[Index]); if (ExternalDesc.Struct == FCameraDirectorStateTreeEvaluationData::StaticStruct()) { OutDataViews[Index] = FStateTreeDataView(FStructView::Make(EvaluationData)); } } return true; }))
209 Возвращает true
```

<a id="sym-105045"></a>

## UE::Cameras::FStateTreeCameraDirectorEvaluator::SetContextRequirements::__anond31ced060102

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/StateTreeCameraDirector.cpp, строка 197 · function

```
UE::Cameras::FStateTreeCameraDirectorEvaluator::SetContextRequirements::__anond31ced060102(const FStateTreeExecutionContext& Context, const UStateTree* StateTree, TArrayView<const FStateTreeExternalDataDesc> ExternalDescs, TArrayView<FStateTreeDataView> OutDataViews)
```

Лямбда AST · строки 197–207

```
195 Захват лямбды — [this]
198 Цикл — for (int32 Index = 0; Index < ExternalDescs.Num(); Index++)
200   Объявляет — const FStateTreeExternalDataDesc& ExternalDesc(ExternalDescs[Index]);
201   Если (ExternalDesc.Struct == FCameraDirectorStateTreeEvaluationData::StaticStruct())
203     Записывает в OutDataViews[Index] значение FStateTreeDataView(FStructView::Make(EvaluationData))
206 Возвращает true
```

<a id="sym-105046"></a>

## UE::Cameras::FStateTreeCameraDirectorEvaluator::OnAddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/StateTreeCameraDirector.cpp, строка 212 · function

```
void UE::Cameras::FStateTreeCameraDirectorEvaluator::OnAddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление StateTreeInstanceData.AddStructReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 212–215

```
214 Вызывает StateTreeInstanceData.AddStructReferencedObjects(Collector)
```

<a id="sym-105047"></a>

## UStateTreeCameraDirector::UStateTreeCameraDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/StateTreeCameraDirector.cpp, строка 219 · function

```
UStateTreeCameraDirector::UStateTreeCameraDirector(const FObjectInitializer & ObjectInit)
```

AST · строки 219–222

```
220 Инициализирует — : Super(ObjectInit)
221 Пустое тело функции.
```

<a id="sym-105048"></a>

## UStateTreeCameraDirector::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/StateTreeCameraDirector.cpp, строка 224 · function

```
FCameraDirectorEvaluatorPtr UStateTreeCameraDirector::OnBuildEvaluator(FCameraDirectorEvaluatorBuilder & Builder) const
```

AST · строки 224–228

```
226 Объявляет — using namespace UE::Cameras;
227 Возвращает Builder.BuildEvaluator<FStateTreeCameraDirectorEvaluator>()
```

<a id="sym-105049"></a>

## UStateTreeCameraDirector::OnBuildCameraDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/StateTreeCameraDirector.cpp, строка 230 · function

```
void UStateTreeCameraDirector::OnBuildCameraDirector(UE::Cameras::FCameraBuildContext & BuildContext)
```

AST · строки 230–240

```
232 Объявляет — using namespace UE::Cameras;
235 Если (!StateTreeReference.IsValid())
237   Вызывает BuildContext.BuildLog.AddMessage(EMessageSeverity::Error, LOCTEXT("MissingStateTree", "No state tree reference is set."))
238   Завершает вызов без значения
```

<a id="sym-105050"></a>

## UStateTreeCameraDirector::OnGatherRigUsageInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/StateTreeCameraDirector.cpp, строка 242 · function

```
void UStateTreeCameraDirector::OnGatherRigUsageInfo(FCameraDirectorRigUsageInfo & UsageInfo) const
```

AST · строки 242–261

```
244 Объявляет — using namespace UE::Cameras;
246 Объявляет — const UStateTree* StateTree = StateTreeReference.GetStateTree();
247 Если (!StateTree)
249   Завершает вызов без значения
252 Объявляет — TArray<UClass*> RefClasses { UCameraRigAsset::StaticClass(), UCameraRigProxyAsset::StaticClass() };
253 Объявляет — FOutgoingReferenceFinder ReferenceFinder(const_cast<UStateTree*>(StateTree), RefClasses);
254 Записывает в ReferenceFinder.MaxDistance значение GetDefault<UGameplayCamerasSettings>()->MaxUsageSearchDistance
257 Записывает в ReferenceFinder.ExcludeClasses значение RefClasses
258 Вызывает ReferenceFinder.CollectReferences()
259 Вызывает ReferenceFinder.GetReferencesOfClass<UCameraRigAsset>(UsageInfo.CameraRigs)
260 Вызывает ReferenceFinder.GetReferencesOfClass<UCameraRigProxyAsset>(UsageInfo.CameraRigProxies)
```

<a id="sym-105051"></a>

## UStateTreeCameraDirector::OnExtendAssetRegistryTags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/StateTreeCameraDirector.cpp, строка 263 · function

```
void UStateTreeCameraDirector::OnExtendAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 263–273

```
265 Если (const UStateTree* StateTree = StateTreeReference.GetStateTree())
267   Объявляет — FAssetRegistryTag ExternalDirectorTag;
268   Записывает в ExternalDirectorTag.Type значение FAssetRegistryTag::ETagType::TT_Hidden
269   Записывает в ExternalDirectorTag.Name значение TEXT("ExternalDirector")
270   Записывает в ExternalDirectorTag.Value значение StateTree->GetPathName()
271   Вызывает Context.AddTag(ExternalDirectorTag)
```

<a id="sym-105052"></a>

## FGameplayCamerasActivateCameraRigTask::Link

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/StateTreeCameraDirectorTasks.cpp, строка 12 · function

```
bool FGameplayCamerasActivateCameraRigTask::Link(FStateTreeLinker & Linker)
```

AST · строки 12–16

```
14 Вызывает Linker.LinkExternalData(CameraDirectorEvaluationDataHandle)
15 Возвращает true
```

<a id="sym-105053"></a>

## FGameplayCamerasActivateCameraRigTask::EnterState

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/StateTreeCameraDirectorTasks.cpp, строка 18 · function

```
EStateTreeRunStatus FGameplayCamerasActivateCameraRigTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 18–25

```
20 Если (UpdateResult(Context))
22   Возвращает bRunOnce ? EStateTreeRunStatus::Succeeded : EStateTreeRunStatus::Running
24 Возвращает EStateTreeRunStatus::Failed
```

<a id="sym-105054"></a>

## FGameplayCamerasActivateCameraRigTask::Tick

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/StateTreeCameraDirectorTasks.cpp, строка 27 · function

```
EStateTreeRunStatus FGameplayCamerasActivateCameraRigTask::Tick(FStateTreeExecutionContext & Context,const float DeltaTime) const
```

AST · строки 27–32

```
29 Вызывает UpdateResult(Context)
31 Возвращает EStateTreeRunStatus::Running
```

<a id="sym-105055"></a>

## FGameplayCamerasActivateCameraRigTask::UpdateResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/StateTreeCameraDirectorTasks.cpp, строка 34 · function

```
bool FGameplayCamerasActivateCameraRigTask::UpdateResult(FStateTreeExecutionContext & Context) const
```

AST · строки 34–44

```
36 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
37 Если (InstanceData.CameraRig)
39   Объявляет — FCameraDirectorStateTreeEvaluationData& EvaluationData = Context.GetExternalData(CameraDirectorEvaluationDataHandle);
40   Вызывает EvaluationData.ActiveCameraRigs.Add(InstanceData.CameraRig)
41   Возвращает true
43 Возвращает false
```

<a id="sym-105056"></a>

## FGameplayCamerasActivateCameraRigViaProxyTask::Link

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/StateTreeCameraDirectorTasks.cpp, строка 46 · function

```
bool FGameplayCamerasActivateCameraRigViaProxyTask::Link(FStateTreeLinker & Linker)
```

AST · строки 46–50

```
48 Вызывает Linker.LinkExternalData(CameraDirectorEvaluationDataHandle)
49 Возвращает true
```

<a id="sym-105057"></a>

## FGameplayCamerasActivateCameraRigViaProxyTask::EnterState

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/StateTreeCameraDirectorTasks.cpp, строка 52 · function

```
EStateTreeRunStatus FGameplayCamerasActivateCameraRigViaProxyTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 52–59

```
54 Если (UpdateResult(Context))
56   Возвращает bRunOnce ? EStateTreeRunStatus::Succeeded : EStateTreeRunStatus::Running
58 Возвращает EStateTreeRunStatus::Failed
```

<a id="sym-105058"></a>

## FGameplayCamerasActivateCameraRigViaProxyTask::Tick

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/StateTreeCameraDirectorTasks.cpp, строка 61 · function

```
EStateTreeRunStatus FGameplayCamerasActivateCameraRigViaProxyTask::Tick(FStateTreeExecutionContext & Context,const float DeltaTime) const
```

AST · строки 61–66

```
63 Вызывает UpdateResult(Context)
65 Возвращает EStateTreeRunStatus::Running
```

<a id="sym-105059"></a>

## FGameplayCamerasActivateCameraRigViaProxyTask::UpdateResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Directors/StateTreeCameraDirectorTasks.cpp, строка 68 · function

```
bool FGameplayCamerasActivateCameraRigViaProxyTask::UpdateResult(FStateTreeExecutionContext & Context) const
```

AST · строки 68–78

```
70 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
71 Если (InstanceData.CameraRigProxy)
73   Объявляет — FCameraDirectorStateTreeEvaluationData& EvaluationData = Context.GetExternalData(CameraDirectorEvaluationDataHandle);
74   Вызывает EvaluationData.ActiveCameraRigProxies.Add(InstanceData.CameraRigProxy)
75   Возвращает true
77 Возвращает false
```

<a id="sym-105060"></a>

## UActivateCameraRigFunctions::ActivatePersistentBaseCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/ActivateCameraRigFunctions.cpp, строка 14 · function

```
void UActivateCameraRigFunctions::ActivatePersistentBaseCameraRig(UObject * WorldContextObject,APlayerController * PlayerController,UCameraRigAsset * CameraRig)
```

Передаёт управление ActivateCameraRigImpl с аргументами WorldContextObject, PlayerController, CameraRig, ECameraRigLayer::Base. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает ActivateCameraRigImpl(WorldContextObject, PlayerController, CameraRig, ECameraRigLayer::Base)
```

<a id="sym-105061"></a>

## UActivateCameraRigFunctions::ActivatePersistentGlobalCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/ActivateCameraRigFunctions.cpp, строка 19 · function

```
void UActivateCameraRigFunctions::ActivatePersistentGlobalCameraRig(UObject * WorldContextObject,APlayerController * PlayerController,UCameraRigAsset * CameraRig)
```

Передаёт управление ActivateCameraRigImpl с аргументами WorldContextObject, PlayerController, CameraRig, ECameraRigLayer::Global. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает ActivateCameraRigImpl(WorldContextObject, PlayerController, CameraRig, ECameraRigLayer::Global)
```

<a id="sym-105062"></a>

## UActivateCameraRigFunctions::ActivatePersistentVisualCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/ActivateCameraRigFunctions.cpp, строка 24 · function

```
void UActivateCameraRigFunctions::ActivatePersistentVisualCameraRig(UObject * WorldContextObject,APlayerController * PlayerController,UCameraRigAsset * CameraRig)
```

Передаёт управление ActivateCameraRigImpl с аргументами WorldContextObject, PlayerController, CameraRig, ECameraRigLayer::Visual. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает ActivateCameraRigImpl(WorldContextObject, PlayerController, CameraRig, ECameraRigLayer::Visual)
```

<a id="sym-105063"></a>

## UActivateCameraRigFunctions::ActivateCameraRigImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/ActivateCameraRigFunctions.cpp, строка 29 · function

```
void UActivateCameraRigFunctions::ActivateCameraRigImpl(UObject * WorldContextObject,APlayerController * PlayerController,UCameraRigAsset * CameraRig,ECameraRigLayer EvaluationLayer)
```

AST · строки 29–84

```
31 Объявляет — using namespace UE::Cameras;
33 Если (!PlayerController)
35   Вызывает FFrame::KismetExecutionMessage( TEXT("No player controller was given to activate a camera rig!"), ELogVerbosity::Error)
38   Завершает вызов без значения
41 Если (!CameraRig)
43   Вызывает FFrame::KismetExecutionMessage( TEXT("No camera rig was given to activate!"), ELogVerbosity::Error)
46   Завершает вызов без значения
51 Объявляет — UControllerGameplayCameraEvaluationComponent* CameraEvaluationComponent = nullptr;
52 Если (IGameplayCameraSystemHost* FoundHost = IGameplayCameraSystemHost::FindActiveHost(PlayerController))
54   Объявляет — UObject* FoundHostObject = FoundHost->GetAsObject();
55   Объявляет — AActor* HostOwningActor = Cast<AActor>(FoundHostObject);
56   Если (!HostOwningActor)
58     Записывает в HostOwningActor значение FoundHostObject->GetTypedOuter<AActor>()
60   Вызывает ensure(HostOwningActor)
62   Объявляет — bool bComponentCreated = false;
63   Записывает в CameraEvaluationComponent значение UControllerGameplayCameraEvaluationComponent::FindOrAddComponent(HostOwningActor, &bComponentCreated)
64   Если (bComponentCreated)
66     Вызывает CameraEvaluationComponent->Initialize(FoundHost->GetAsScriptInterface(), PlayerController)
70 Если (CameraEvaluationComponent)
72   Вызывает CameraEvaluationComponent->ActivateCameraRig(CameraRig, EvaluationLayer)
74 Иначе
76   Вызывает UE_LOGF(LogCameraSystem, Error, "Can't activate camera rig '%ls' on layer '%ls' because no camera system was found! " "Neither the player controller ('%ls') or the current view target ('%ls') have one.", *GetNameSafe(CameraRig), *UEnum::GetValueAsString(EvaluationLayer), *GetNameSafe(PlayerController), *GetNameSafe(PlayerController->GetViewTarget()))
```

<a id="sym-105064"></a>

## UE::Cameras::UE_DEFINE_CAMERA_EVALUATION_CONTEXT

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/ActorCameraEvaluationContext.cpp, строка 18 · function

```
UE::Cameras::UE_DEFINE_CAMERA_EVALUATION_CONTEXT(FActorCameraEvaluationContext)
```

Границы Ctags · строки 18–22

```
21 Пустое тело функции.
```

<a id="sym-105065"></a>

## UE::Cameras::FActorCameraEvaluationContext::FActorCameraEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/ActorCameraEvaluationContext.cpp, строка 24 · function

```
UE::Cameras::FActorCameraEvaluationContext::FActorCameraEvaluationContext(UCameraComponent * InCameraComponent)
```

AST · строки 24–30

```
26 Объявляет — FCameraEvaluationContextInitializeParams Params;
27 Записывает в Params.Owner значение InCameraComponent
28 Записывает в Params.CameraAsset значение MakeCameraComponentCameraAsset(InCameraComponent)
29 Вызывает Initialize(Params)
```

<a id="sym-105066"></a>

## UE::Cameras::FActorCameraEvaluationContext::FActorCameraEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/ActorCameraEvaluationContext.cpp, строка 32 · function

```
UE::Cameras::FActorCameraEvaluationContext::FActorCameraEvaluationContext(AActor * InActor)
```

AST · строки 32–38

```
34 Объявляет — FCameraEvaluationContextInitializeParams Params;
35 Записывает в Params.Owner значение InActor
36 Записывает в Params.CameraAsset значение MakeCalcCameraActorCameraAsset(InActor)
37 Вызывает Initialize(Params)
```

<a id="sym-105067"></a>

## UE::Cameras::FActorCameraEvaluationContext::MakeCameraComponentCameraAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/ActorCameraEvaluationContext.cpp, строка 40 · function

```
UCameraAsset * UE::Cameras::FActorCameraEvaluationContext::MakeCameraComponentCameraAsset(UObject * OuterObject)
```

AST · строки 40–44

```
42 Объявляет — UCameraComponentCameraNode* WrapperCameraNode = NewObject<UCameraComponentCameraNode>(OuterObject, NAME_None, RF_Transient);
43 Возвращает MakeSimpleCameraAsset(OuterObject, WrapperCameraNode)
```

<a id="sym-105068"></a>

## UE::Cameras::FActorCameraEvaluationContext::MakeCalcCameraActorCameraAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/ActorCameraEvaluationContext.cpp, строка 46 · function

```
UCameraAsset * UE::Cameras::FActorCameraEvaluationContext::MakeCalcCameraActorCameraAsset(UObject * OuterObject)
```

AST · строки 46–50

```
48 Объявляет — UCalcCameraActorCameraNode* WrapperCameraNode = NewObject<UCalcCameraActorCameraNode>(OuterObject, NAME_None, RF_Transient);
49 Возвращает MakeSimpleCameraAsset(OuterObject, WrapperCameraNode)
```

<a id="sym-105069"></a>

## UE::Cameras::FActorCameraEvaluationContext::MakeSimpleCameraAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/ActorCameraEvaluationContext.cpp, строка 52 · function

```
UCameraAsset * UE::Cameras::FActorCameraEvaluationContext::MakeSimpleCameraAsset(UObject * OuterObject,UCameraNode * RootNode)
```

AST · строки 52–64

```
54 Объявляет — UCameraRigAsset* CameraRig = NewObject<UCameraRigAsset>(OuterObject, NAME_None, RF_Transient);
55 Записывает в CameraRig->RootNode значение RootNode
57 Объявляет — USingleCameraDirector* SingleDirector = NewObject<USingleCameraDirector>(OuterObject, NAME_None, RF_Transient);
58 Записывает в SingleDirector->CameraRig значение CameraRig
60 Объявляет — UCameraAsset* CameraAsset = NewObject<UCameraAsset>(OuterObject, NAME_None, RF_Transient);
61 Вызывает CameraAsset->SetCameraDirector(SingleDirector)
63 Возвращает CameraAsset
```

<a id="sym-105070"></a>

## UE::Cameras::FActorCameraEvaluationContext::ApplyMinimalViewInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/ActorCameraEvaluationContext.cpp, строка 66 · function

```
void UE::Cameras::FActorCameraEvaluationContext::ApplyMinimalViewInfo(const FMinimalViewInfo & ViewInfo,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 66–82

```
68 Объявляет — FCameraPose& CameraPose = OutResult.CameraPose;
69 Вызывает CameraPose.SetLocation(ViewInfo.Location)
70 Вызывает CameraPose.SetRotation(ViewInfo.Rotation)
71 Вызывает CameraPose.SetFieldOfView(ViewInfo.FOV)
72 Вызывает CameraPose.SetFocalLength(-1.f)
73 Вызывает CameraPose.SetNearClippingPlane(ViewInfo.PerspectiveNearClipPlane)
74 Вызывает CameraPose.SetSensorWidth(CameraPose.GetSensorHeight() * ViewInfo.AspectRatio)
75 Вызывает CameraPose.SetAspectRatioAxisConstraint(ViewInfo.AspectRatioAxisConstraint.Get(CameraPose.GetAspectRatioAxisConstraint()))
76 Вызывает CameraPose.SetConstrainAspectRatio(ViewInfo.bConstrainAspectRatio)
78 Если (ViewInfo.PostProcessBlendWeight > 0.f)
80   Вызывает OutResult.PostProcessSettings.LerpAll(ViewInfo.PostProcessSettings, ViewInfo.PostProcessBlendWeight)
```

<a id="sym-105071"></a>

## UE::Cameras::FCameraComponentCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/ActorCameraEvaluationContext.cpp, строка 91 · prototype

```
void UE::Cameras::FCameraComponentCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-105072"></a>

## UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/ActorCameraEvaluationContext.cpp, строка 94 · function

```
UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR(FCameraComponentCameraNodeEvaluator)
```

Границы Ctags · строки 94–106

```
98 Объявляет — UCameraComponent* CameraComponent = Cast<UCameraComponent>(Params.EvaluationContext->GetOwner());
100 Если (CameraComponent)
102   Объявляет — FMinimalViewInfo CameraView;
103   Вызывает CameraComponent->GetCameraView(Params.DeltaTime, CameraView)
104   Вызывает FActorCameraEvaluationContext::ApplyMinimalViewInfo(CameraView, OutResult)
```

<a id="sym-105073"></a>

## UE::Cameras::FCalcCameraActorCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/ActorCameraEvaluationContext.cpp, строка 115 · prototype

```
void UE::Cameras::FCalcCameraActorCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-105074"></a>

## UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/ActorCameraEvaluationContext.cpp, строка 118 · function

```
UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR(FCalcCameraActorCameraNodeEvaluator)
```

Границы Ctags · строки 118–130

```
122 Объявляет — AActor* Actor = Cast<AActor>(Params.EvaluationContext->GetOwner());
124 Если (Actor)
126   Объявляет — FMinimalViewInfo CameraView;
127   Вызывает Actor->CalcCamera(Params.DeltaTime, CameraView)
128   Вызывает FActorCameraEvaluationContext::ApplyMinimalViewInfo(CameraView, OutResult)
```

<a id="sym-105075"></a>

## UCameraComponentCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/ActorCameraEvaluationContext.cpp, строка 134 · function

```
FCameraNodeEvaluatorPtr UCameraComponentCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 134–138

```
136 Объявляет — using namespace UE::Cameras;
137 Возвращает Builder.BuildEvaluator<FCameraComponentCameraNodeEvaluator>()
```

<a id="sym-105076"></a>

## UCalcCameraActorCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/ActorCameraEvaluationContext.cpp, строка 140 · function

```
FCameraNodeEvaluatorPtr UCalcCameraActorCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 140–144

```
142 Объявляет — using namespace UE::Cameras;
143 Возвращает Builder.BuildEvaluator<FCalcCameraActorCameraNodeEvaluator>()
```

<a id="sym-105077"></a>

## FBlueprintCameraEvaluationDataRef::MakeExternalRef

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraEvaluationDataRef.cpp, строка 12 · function

```
FBlueprintCameraEvaluationDataRef FBlueprintCameraEvaluationDataRef::MakeExternalRef(FCameraNodeEvaluationResult * InResult)
```

AST · строки 12–17

```
14 Объявляет — FBlueprintCameraEvaluationDataRef Ref;
15 Записывает в Ref.Result значение InResult
16 Возвращает Ref
```

<a id="sym-105078"></a>

## FBlueprintCameraEvaluationDataRef::MakeOwningRef

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraEvaluationDataRef.cpp, строка 19 · function

```
FBlueprintCameraEvaluationDataRef FBlueprintCameraEvaluationDataRef::MakeOwningRef()
```

AST · строки 19–25

```
21 Объявляет — FBlueprintCameraEvaluationDataRef Ref;
22 Записывает в Ref.SharedResult значение MakeShared<FCameraNodeEvaluationResult>()
23 Записывает в Ref.Result значение Ref.SharedResult.Get()
24 Возвращает Ref
```

<a id="sym-105079"></a>

## FBlueprintCameraEvaluationDataRef::FBlueprintCameraEvaluationDataRef

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraEvaluationDataRef.cpp, строка 27 · function

```
FBlueprintCameraEvaluationDataRef::FBlueprintCameraEvaluationDataRef()
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-105080"></a>

## UBlueprintCameraEvaluationDataFunctionLibrary::MakeCameraEvaluationData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraEvaluationDataRef.cpp, строка 31 · function

```
FBlueprintCameraEvaluationDataRef UBlueprintCameraEvaluationDataFunctionLibrary::MakeCameraEvaluationData()
```

Возвращает результат FBlueprintCameraEvaluationDataRef::MakeOwningRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает FBlueprintCameraEvaluationDataRef::MakeOwningRef()
```

<a id="sym-105081"></a>

## UBlueprintCameraEvaluationDataFunctionLibrary::GetCameraPose

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraEvaluationDataRef.cpp, строка 36 · function

```
FBlueprintCameraPose UBlueprintCameraEvaluationDataFunctionLibrary::GetCameraPose(const FBlueprintCameraEvaluationDataRef & CameraData)
```

AST · строки 36–46

```
38 Объявляет — using namespace UE::Cameras;
40 Если (const FCameraNodeEvaluationResult* Result = CameraData.GetResult())
42   Возвращает FBlueprintCameraPose::FromCameraPose(Result->CameraPose)
45 Возвращает FBlueprintCameraPose()
```

<a id="sym-105082"></a>

## UBlueprintCameraEvaluationDataFunctionLibrary::SetCameraPose

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraEvaluationDataRef.cpp, строка 48 · function

```
void UBlueprintCameraEvaluationDataFunctionLibrary::SetCameraPose(const FBlueprintCameraEvaluationDataRef & CameraData,const FBlueprintCameraPose & CameraPose)
```

AST · строки 48–56

```
50 Объявляет — using namespace UE::Cameras;
52 Если (FCameraNodeEvaluationResult* Result = CameraData.GetResult())
54   Вызывает CameraPose.ApplyTo(Result->CameraPose)
```

<a id="sym-105083"></a>

## UBlueprintCameraEvaluationDataFunctionLibrary::BlendCameraEvaluationData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraEvaluationDataRef.cpp, строка 58 · function

```
void UBlueprintCameraEvaluationDataFunctionLibrary::BlendCameraEvaluationData(const FBlueprintCameraEvaluationDataRef & FromCameraData,const FBlueprintCameraEvaluationDataRef & ToCameraData,float Factor)
```

AST · строки 58–68

```
60 Объявляет — using namespace UE::Cameras;
62 Объявляет — FCameraNodeEvaluationResult* FromResult = FromCameraData.GetResult();
63 Объявляет — const FCameraNodeEvaluationResult* ToResult = ToCameraData.GetResult();
64 Если (FromResult && ToResult)
66   Вызывает FromResult->LerpAll(*ToResult, Factor, true)
```

<a id="sym-105084"></a>

## UBlueprintCameraEvaluationDataFunctionLibrary::SetDefaultCameraRigParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraEvaluationDataRef.cpp, строка 70 · function

```
void UBlueprintCameraEvaluationDataFunctionLibrary::SetDefaultCameraRigParameters(const FBlueprintCameraEvaluationDataRef & CameraData,const UCameraRigAsset * CameraRig)
```

AST · строки 70–79

```
72 Объявляет — using namespace UE::Cameras;
74 Если (FCameraNodeEvaluationResult* Result = CameraData.GetResult())
76   Объявляет — FCameraObjectInterfaceParameterOverrideHelper Helper(*Result);
77   Вызывает Helper.ApplyParameterDefaults(CameraRig)
```

<a id="sym-105085"></a>

## UBlueprintCameraVariableTableFunctionLibrary::GetBooleanCameraVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraEvaluationDataRef.cpp, строка 106 · function

```
bool UBlueprintCameraVariableTableFunctionLibrary::GetBooleanCameraVariable(const FBlueprintCameraEvaluationDataRef & CameraData,UBooleanCameraVariable * Variable)
```

AST · строки 106–109

```
108 Объявляет — UE_PRIVATE_BLUEPRINT_CAMERA_VARIABLE_TABLE_GET_VARIABLE(bool);
```

<a id="sym-105086"></a>

## UBlueprintCameraVariableTableFunctionLibrary::GetInteger32CameraVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraEvaluationDataRef.cpp, строка 111 · function

```
int32 UBlueprintCameraVariableTableFunctionLibrary::GetInteger32CameraVariable(const FBlueprintCameraEvaluationDataRef & CameraData,UInteger32CameraVariable * Variable)
```

Передаёт управление UE_PRIVATE_BLUEPRINT_CAMERA_VARIABLE_TABLE_GET_VARIABLE с аргументами int32. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает UE_PRIVATE_BLUEPRINT_CAMERA_VARIABLE_TABLE_GET_VARIABLE(int32)
```

<a id="sym-105087"></a>

## UBlueprintCameraVariableTableFunctionLibrary::GetFloatCameraVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraEvaluationDataRef.cpp, строка 116 · function

```
float UBlueprintCameraVariableTableFunctionLibrary::GetFloatCameraVariable(const FBlueprintCameraEvaluationDataRef & CameraData,UFloatCameraVariable * Variable)
```

AST · строки 116–119

```
118 Объявляет — UE_PRIVATE_BLUEPRINT_CAMERA_VARIABLE_TABLE_GET_VARIABLE(float);
```

<a id="sym-105088"></a>

## UBlueprintCameraVariableTableFunctionLibrary::GetDoubleCameraVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraEvaluationDataRef.cpp, строка 121 · function

```
double UBlueprintCameraVariableTableFunctionLibrary::GetDoubleCameraVariable(const FBlueprintCameraEvaluationDataRef & CameraData,UDoubleCameraVariable * Variable)
```

AST · строки 121–124

```
123 Объявляет — UE_PRIVATE_BLUEPRINT_CAMERA_VARIABLE_TABLE_GET_VARIABLE(double);
```

<a id="sym-105089"></a>

## UBlueprintCameraVariableTableFunctionLibrary::GetVector2CameraVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraEvaluationDataRef.cpp, строка 126 · function

```
FVector2D UBlueprintCameraVariableTableFunctionLibrary::GetVector2CameraVariable(const FBlueprintCameraEvaluationDataRef & CameraData,UVector2dCameraVariable * Variable)
```

Передаёт управление UE_PRIVATE_BLUEPRINT_CAMERA_VARIABLE_TABLE_GET_VARIABLE с аргументами FVector2d. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает UE_PRIVATE_BLUEPRINT_CAMERA_VARIABLE_TABLE_GET_VARIABLE(FVector2d)
```

<a id="sym-105090"></a>

## UBlueprintCameraVariableTableFunctionLibrary::GetVector3CameraVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraEvaluationDataRef.cpp, строка 131 · function

```
FVector UBlueprintCameraVariableTableFunctionLibrary::GetVector3CameraVariable(const FBlueprintCameraEvaluationDataRef & CameraData,UVector3dCameraVariable * Variable)
```

Передаёт управление UE_PRIVATE_BLUEPRINT_CAMERA_VARIABLE_TABLE_GET_VARIABLE с аргументами FVector3d. Сам вызов записан как отдельная инструкция.

AST · строки 131–134

```
133 Вызывает UE_PRIVATE_BLUEPRINT_CAMERA_VARIABLE_TABLE_GET_VARIABLE(FVector3d)
```

<a id="sym-105091"></a>

## UBlueprintCameraVariableTableFunctionLibrary::GetVector4CameraVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraEvaluationDataRef.cpp, строка 136 · function

```
FVector4 UBlueprintCameraVariableTableFunctionLibrary::GetVector4CameraVariable(const FBlueprintCameraEvaluationDataRef & CameraData,UVector4dCameraVariable * Variable)
```

Передаёт управление UE_PRIVATE_BLUEPRINT_CAMERA_VARIABLE_TABLE_GET_VARIABLE с аргументами FVector4d. Сам вызов записан как отдельная инструкция.

AST · строки 136–139

```
138 Вызывает UE_PRIVATE_BLUEPRINT_CAMERA_VARIABLE_TABLE_GET_VARIABLE(FVector4d)
```

<a id="sym-105092"></a>

## UBlueprintCameraVariableTableFunctionLibrary::GetRotatorCameraVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraEvaluationDataRef.cpp, строка 141 · function

```
FRotator UBlueprintCameraVariableTableFunctionLibrary::GetRotatorCameraVariable(const FBlueprintCameraEvaluationDataRef & CameraData,URotator3dCameraVariable * Variable)
```

Передаёт управление UE_PRIVATE_BLUEPRINT_CAMERA_VARIABLE_TABLE_GET_VARIABLE с аргументами FRotator3d. Сам вызов записан как отдельная инструкция.

AST · строки 141–144

```
143 Вызывает UE_PRIVATE_BLUEPRINT_CAMERA_VARIABLE_TABLE_GET_VARIABLE(FRotator3d)
```

<a id="sym-105093"></a>

## UBlueprintCameraVariableTableFunctionLibrary::GetTransformCameraVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraEvaluationDataRef.cpp, строка 146 · function

```
FTransform UBlueprintCameraVariableTableFunctionLibrary::GetTransformCameraVariable(const FBlueprintCameraEvaluationDataRef & CameraData,UTransform3dCameraVariable * Variable)
```

Передаёт управление UE_PRIVATE_BLUEPRINT_CAMERA_VARIABLE_TABLE_GET_VARIABLE с аргументами FTransform3d. Сам вызов записан как отдельная инструкция.

AST · строки 146–149

```
148 Вызывает UE_PRIVATE_BLUEPRINT_CAMERA_VARIABLE_TABLE_GET_VARIABLE(FTransform3d)
```

<a id="sym-105094"></a>

## UBlueprintCameraVariableTableFunctionLibrary::SetBooleanCameraVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraEvaluationDataRef.cpp, строка 151 · function

```
void UBlueprintCameraVariableTableFunctionLibrary::SetBooleanCameraVariable(const FBlueprintCameraEvaluationDataRef & CameraData,UBooleanCameraVariable * Variable,bool Value)
```

AST · строки 151–154

```
153 Объявляет — UE_PRIVATE_BLUEPRINT_CAMERA_VARIABLE_TABLE_SET_VARIABLE(bool);
```

<a id="sym-105095"></a>

## UBlueprintCameraVariableTableFunctionLibrary::SetInteger32CameraVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraEvaluationDataRef.cpp, строка 156 · function

```
void UBlueprintCameraVariableTableFunctionLibrary::SetInteger32CameraVariable(const FBlueprintCameraEvaluationDataRef & CameraData,UInteger32CameraVariable * Variable,int32 Value)
```

Передаёт управление UE_PRIVATE_BLUEPRINT_CAMERA_VARIABLE_TABLE_SET_VARIABLE с аргументами int32. Сам вызов записан как отдельная инструкция.

AST · строки 156–159

```
158 Вызывает UE_PRIVATE_BLUEPRINT_CAMERA_VARIABLE_TABLE_SET_VARIABLE(int32)
```

<a id="sym-105096"></a>

## UBlueprintCameraVariableTableFunctionLibrary::SetFloatCameraVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraEvaluationDataRef.cpp, строка 161 · function

```
void UBlueprintCameraVariableTableFunctionLibrary::SetFloatCameraVariable(const FBlueprintCameraEvaluationDataRef & CameraData,UFloatCameraVariable * Variable,float Value)
```

AST · строки 161–164

```
163 Объявляет — UE_PRIVATE_BLUEPRINT_CAMERA_VARIABLE_TABLE_SET_VARIABLE(float);
```

<a id="sym-105097"></a>

## UBlueprintCameraVariableTableFunctionLibrary::SetDoubleCameraVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraEvaluationDataRef.cpp, строка 166 · function

```
void UBlueprintCameraVariableTableFunctionLibrary::SetDoubleCameraVariable(const FBlueprintCameraEvaluationDataRef & CameraData,UDoubleCameraVariable * Variable,double Value)
```

AST · строки 166–169

```
168 Объявляет — UE_PRIVATE_BLUEPRINT_CAMERA_VARIABLE_TABLE_SET_VARIABLE(double);
```

<a id="sym-105098"></a>

## UBlueprintCameraVariableTableFunctionLibrary::SetVector2CameraVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraEvaluationDataRef.cpp, строка 171 · function

```
void UBlueprintCameraVariableTableFunctionLibrary::SetVector2CameraVariable(const FBlueprintCameraEvaluationDataRef & CameraData,UVector2dCameraVariable * Variable,const FVector2D & Value)
```

Передаёт управление UE_PRIVATE_BLUEPRINT_CAMERA_VARIABLE_TABLE_SET_VARIABLE с аргументами FVector2d. Сам вызов записан как отдельная инструкция.

AST · строки 171–174

```
173 Вызывает UE_PRIVATE_BLUEPRINT_CAMERA_VARIABLE_TABLE_SET_VARIABLE(FVector2d)
```

<a id="sym-105099"></a>

## UBlueprintCameraVariableTableFunctionLibrary::SetVector3CameraVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraEvaluationDataRef.cpp, строка 176 · function

```
void UBlueprintCameraVariableTableFunctionLibrary::SetVector3CameraVariable(const FBlueprintCameraEvaluationDataRef & CameraData,UVector3dCameraVariable * Variable,const FVector & Value)
```

Передаёт управление UE_PRIVATE_BLUEPRINT_CAMERA_VARIABLE_TABLE_SET_VARIABLE с аргументами FVector3d. Сам вызов записан как отдельная инструкция.

AST · строки 176–179

```
178 Вызывает UE_PRIVATE_BLUEPRINT_CAMERA_VARIABLE_TABLE_SET_VARIABLE(FVector3d)
```

<a id="sym-105100"></a>

## UBlueprintCameraVariableTableFunctionLibrary::SetVector4CameraVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraEvaluationDataRef.cpp, строка 181 · function

```
void UBlueprintCameraVariableTableFunctionLibrary::SetVector4CameraVariable(const FBlueprintCameraEvaluationDataRef & CameraData,UVector4dCameraVariable * Variable,const FVector4 & Value)
```

Передаёт управление UE_PRIVATE_BLUEPRINT_CAMERA_VARIABLE_TABLE_SET_VARIABLE с аргументами FVector4d. Сам вызов записан как отдельная инструкция.

AST · строки 181–184

```
183 Вызывает UE_PRIVATE_BLUEPRINT_CAMERA_VARIABLE_TABLE_SET_VARIABLE(FVector4d)
```

<a id="sym-105101"></a>

## UBlueprintCameraVariableTableFunctionLibrary::SetRotatorCameraVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraEvaluationDataRef.cpp, строка 186 · function

```
void UBlueprintCameraVariableTableFunctionLibrary::SetRotatorCameraVariable(const FBlueprintCameraEvaluationDataRef & CameraData,URotator3dCameraVariable * Variable,const FRotator & Value)
```

Передаёт управление UE_PRIVATE_BLUEPRINT_CAMERA_VARIABLE_TABLE_SET_VARIABLE с аргументами FRotator3d. Сам вызов записан как отдельная инструкция.

AST · строки 186–189

```
188 Вызывает UE_PRIVATE_BLUEPRINT_CAMERA_VARIABLE_TABLE_SET_VARIABLE(FRotator3d)
```

<a id="sym-105102"></a>

## UBlueprintCameraVariableTableFunctionLibrary::SetTransformCameraVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraEvaluationDataRef.cpp, строка 191 · function

```
void UBlueprintCameraVariableTableFunctionLibrary::SetTransformCameraVariable(const FBlueprintCameraEvaluationDataRef & CameraData,UTransform3dCameraVariable * Variable,const FTransform & Value)
```

Передаёт управление UE_PRIVATE_BLUEPRINT_CAMERA_VARIABLE_TABLE_SET_VARIABLE с аргументами FTransform3d. Сам вызов записан как отдельная инструкция.

AST · строки 191–194

```
193 Вызывает UE_PRIVATE_BLUEPRINT_CAMERA_VARIABLE_TABLE_SET_VARIABLE(FTransform3d)
```

<a id="sym-105103"></a>

## UBlueprintCameraContextDataTableFunctionLibrary::GetNameData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraEvaluationDataRef.cpp, строка 214 · function

```
FName UBlueprintCameraContextDataTableFunctionLibrary::GetNameData(const FBlueprintCameraEvaluationDataRef & CameraData,FCameraContextDataID DataID)
```

AST · строки 214–219

```
216 Вызывает UE_PRIVATE_BLUEPRINT_CAMERA_CONTEXT_DATA_TABLE_VALIDATE(NAME_None)
217 Объявляет — const FCameraContextDataTable& ActualTable = CameraData.GetResult()->ContextDataTable;
218 Возвращает ActualTable.GetNameData(DataID)
```

<a id="sym-105104"></a>

## UBlueprintCameraContextDataTableFunctionLibrary::GetStringData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraEvaluationDataRef.cpp, строка 221 · function

```
FString UBlueprintCameraContextDataTableFunctionLibrary::GetStringData(const FBlueprintCameraEvaluationDataRef & CameraData,FCameraContextDataID DataID)
```

AST · строки 221–226

```
223 Вызывает UE_PRIVATE_BLUEPRINT_CAMERA_CONTEXT_DATA_TABLE_VALIDATE(FString())
224 Объявляет — const FCameraContextDataTable& ActualTable = CameraData.GetResult()->ContextDataTable;
225 Возвращает ActualTable.GetStringData(DataID)
```

<a id="sym-105105"></a>

## UBlueprintCameraContextDataTableFunctionLibrary::GetEnumData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraEvaluationDataRef.cpp, строка 228 · function

```
uint8 UBlueprintCameraContextDataTableFunctionLibrary::GetEnumData(const FBlueprintCameraEvaluationDataRef & CameraData,FCameraContextDataID DataID,const UEnum * EnumType)
```

AST · строки 228–233

```
230 Вызывает UE_PRIVATE_BLUEPRINT_CAMERA_CONTEXT_DATA_TABLE_VALIDATE(0)
231 Объявляет — const FCameraContextDataTable& ActualTable = CameraData.GetResult()->ContextDataTable;
232 Возвращает ActualTable.GetEnumData(DataID, EnumType)
```

<a id="sym-105106"></a>

## UBlueprintCameraContextDataTableFunctionLibrary::GetStructData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraEvaluationDataRef.cpp, строка 235 · function

```
FInstancedStruct UBlueprintCameraContextDataTableFunctionLibrary::GetStructData(const FBlueprintCameraEvaluationDataRef & CameraData,FCameraContextDataID DataID,const UScriptStruct * DataStructType)
```

AST · строки 235–240

```
237 Вызывает UE_PRIVATE_BLUEPRINT_CAMERA_CONTEXT_DATA_TABLE_VALIDATE(FInstancedStruct())
238 Объявляет — const FCameraContextDataTable& ActualTable = CameraData.GetResult()->ContextDataTable;
239 Возвращает ActualTable.GetInstancedStructData(DataID, DataStructType)
```

<a id="sym-105107"></a>

## UBlueprintCameraContextDataTableFunctionLibrary::GetObjectData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraEvaluationDataRef.cpp, строка 242 · function

```
UObject * UBlueprintCameraContextDataTableFunctionLibrary::GetObjectData(const FBlueprintCameraEvaluationDataRef & CameraData,FCameraContextDataID DataID)
```

AST · строки 242–247

```
244 Вызывает UE_PRIVATE_BLUEPRINT_CAMERA_CONTEXT_DATA_TABLE_VALIDATE(nullptr)
245 Объявляет — const FCameraContextDataTable& ActualTable = CameraData.GetResult()->ContextDataTable;
246 Возвращает ActualTable.GetObjectData(DataID)
```

<a id="sym-105108"></a>

## UBlueprintCameraContextDataTableFunctionLibrary::GetClassData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraEvaluationDataRef.cpp, строка 249 · function

```
UClass * UBlueprintCameraContextDataTableFunctionLibrary::GetClassData(const FBlueprintCameraEvaluationDataRef & CameraData,FCameraContextDataID DataID)
```

AST · строки 249–254

```
251 Вызывает UE_PRIVATE_BLUEPRINT_CAMERA_CONTEXT_DATA_TABLE_VALIDATE(nullptr)
252 Объявляет — const FCameraContextDataTable& ActualTable = CameraData.GetResult()->ContextDataTable;
253 Возвращает ActualTable.GetClassData(DataID)
```

<a id="sym-105109"></a>

## UBlueprintCameraContextDataTableFunctionLibrary::SetNameData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraEvaluationDataRef.cpp, строка 256 · function

```
bool UBlueprintCameraContextDataTableFunctionLibrary::SetNameData(const FBlueprintCameraEvaluationDataRef & CameraData,FCameraContextDataID DataID,const FName & Data)
```

AST · строки 256–262

```
258 Вызывает UE_PRIVATE_BLUEPRINT_CAMERA_CONTEXT_DATA_TABLE_VALIDATE(false)
259 Объявляет — FCameraContextDataTable& ActualTable = CameraData.GetResult()->ContextDataTable;
260 Вызывает ActualTable.SetNameData(DataID, Data)
261 Возвращает true
```

<a id="sym-105110"></a>

## UBlueprintCameraContextDataTableFunctionLibrary::SetStringData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraEvaluationDataRef.cpp, строка 264 · function

```
bool UBlueprintCameraContextDataTableFunctionLibrary::SetStringData(const FBlueprintCameraEvaluationDataRef & CameraData,FCameraContextDataID DataID,const FString & Data)
```

AST · строки 264–270

```
266 Вызывает UE_PRIVATE_BLUEPRINT_CAMERA_CONTEXT_DATA_TABLE_VALIDATE(false)
267 Объявляет — FCameraContextDataTable& ActualTable = CameraData.GetResult()->ContextDataTable;
268 Вызывает ActualTable.SetStringData(DataID, Data)
269 Возвращает true
```

<a id="sym-105111"></a>

## UBlueprintCameraContextDataTableFunctionLibrary::SetEnumData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraEvaluationDataRef.cpp, строка 272 · function

```
bool UBlueprintCameraContextDataTableFunctionLibrary::SetEnumData(const FBlueprintCameraEvaluationDataRef & CameraData,FCameraContextDataID DataID,const UEnum * EnumType,uint8 Data)
```

AST · строки 272–278

```
274 Вызывает UE_PRIVATE_BLUEPRINT_CAMERA_CONTEXT_DATA_TABLE_VALIDATE(false)
275 Объявляет — FCameraContextDataTable& ActualTable = CameraData.GetResult()->ContextDataTable;
276 Вызывает ActualTable.SetEnumData(DataID, EnumType, Data)
277 Возвращает true
```

<a id="sym-105112"></a>

## UBlueprintCameraContextDataTableFunctionLibrary::SetStructData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraEvaluationDataRef.cpp, строка 280 · function

```
bool UBlueprintCameraContextDataTableFunctionLibrary::SetStructData(const FBlueprintCameraEvaluationDataRef & CameraData,FCameraContextDataID DataID,const FInstancedStruct & Data)
```

AST · строки 280–286

```
282 Вызывает UE_PRIVATE_BLUEPRINT_CAMERA_CONTEXT_DATA_TABLE_VALIDATE(false)
283 Объявляет — FCameraContextDataTable& ActualTable = CameraData.GetResult()->ContextDataTable;
284 Вызывает ActualTable.SetInstancedStructData(DataID, Data)
285 Возвращает true
```

<a id="sym-105113"></a>

## UBlueprintCameraContextDataTableFunctionLibrary::SetObjectData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraEvaluationDataRef.cpp, строка 288 · function

```
bool UBlueprintCameraContextDataTableFunctionLibrary::SetObjectData(const FBlueprintCameraEvaluationDataRef & CameraData,FCameraContextDataID DataID,UObject * Data)
```

AST · строки 288–294

```
290 Вызывает UE_PRIVATE_BLUEPRINT_CAMERA_CONTEXT_DATA_TABLE_VALIDATE(false)
291 Объявляет — FCameraContextDataTable& ActualTable = CameraData.GetResult()->ContextDataTable;
292 Вызывает ActualTable.SetObjectData(DataID, Data)
293 Возвращает true
```

<a id="sym-105114"></a>

## UBlueprintCameraContextDataTableFunctionLibrary::SetClassData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraEvaluationDataRef.cpp, строка 296 · function

```
bool UBlueprintCameraContextDataTableFunctionLibrary::SetClassData(const FBlueprintCameraEvaluationDataRef & CameraData,FCameraContextDataID DataID,UClass * Data)
```

AST · строки 296–302

```
298 Вызывает UE_PRIVATE_BLUEPRINT_CAMERA_CONTEXT_DATA_TABLE_VALIDATE(false)
299 Объявляет — FCameraContextDataTable& ActualTable = CameraData.GetResult()->ContextDataTable;
300 Вызывает ActualTable.SetClassData(DataID, Data)
301 Возвращает true
```

<a id="sym-105115"></a>

## UBlueprintPostProcessSettingsCollectionFunctionLibrary::GetPostProcessSettings

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraEvaluationDataRef.cpp, строка 314 · function

```
void UBlueprintPostProcessSettingsCollectionFunctionLibrary::GetPostProcessSettings(const FBlueprintCameraEvaluationDataRef & CameraData,FPostProcessSettings & OutPostProcessSettings)
```

AST с фрагментами · строки 314–318

```
316 Вызывает UE_PRIVATE_BLUEPRINT_CAMERA_CONTEXT_POST_PROCESS_VALIDATE()
317 Записывает в OutPostProcessSettings значение CameraData.GetResult()->PostProcessSettings.Get()
```

<a id="sym-105116"></a>

## UBlueprintPostProcessSettingsCollectionFunctionLibrary::SetPostProcessSettings

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraEvaluationDataRef.cpp, строка 320 · function

```
void UBlueprintPostProcessSettingsCollectionFunctionLibrary::SetPostProcessSettings(const FBlueprintCameraEvaluationDataRef & CameraData,const FPostProcessSettings & PostProcessSettings)
```

AST с фрагментами · строки 320–324

```
322 Вызывает UE_PRIVATE_BLUEPRINT_CAMERA_CONTEXT_POST_PROCESS_VALIDATE()
323 Записывает в CameraData.GetResult()->PostProcessSettings.Get() значение PostProcessSettings
```

<a id="sym-105117"></a>

## UBlueprintPostProcessSettingsCollectionFunctionLibrary::OverrideChangedPostProcessSettings

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraEvaluationDataRef.cpp, строка 326 · function

```
void UBlueprintPostProcessSettingsCollectionFunctionLibrary::OverrideChangedPostProcessSettings(const FBlueprintCameraEvaluationDataRef & CameraData,const FPostProcessSettings & PostProcessSettings)
```

AST с фрагментами · строки 326–330

```
328 Вызывает UE_PRIVATE_BLUEPRINT_CAMERA_CONTEXT_POST_PROCESS_VALIDATE()
329 Вызывает CameraData.GetResult()->PostProcessSettings.OverrideChanged(PostProcessSettings)
```

<a id="sym-105118"></a>

## UBlueprintPostProcessSettingsCollectionFunctionLibrary::LerpPostProcessSettings

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraEvaluationDataRef.cpp, строка 332 · function

```
void UBlueprintPostProcessSettingsCollectionFunctionLibrary::LerpPostProcessSettings(const FBlueprintCameraEvaluationDataRef & CameraData,const FPostProcessSettings & PostProcessSettings,float BlendFactor)
```

AST с фрагментами · строки 332–336

```
334 Вызывает UE_PRIVATE_BLUEPRINT_CAMERA_CONTEXT_POST_PROCESS_VALIDATE()
335 Вызывает CameraData.GetResult()->PostProcessSettings.LerpAll(PostProcessSettings, BlendFactor)
```

<a id="sym-105119"></a>

## FBlueprintCameraPose::FromCameraPose

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraPose.cpp, строка 10 · function

```
FBlueprintCameraPose FBlueprintCameraPose::FromCameraPose(const FCameraPose & InCameraPose)
```

AST с фрагментами · строки 10–18

```
12 Объявляет — FBlueprintCameraPose Result;
13 Операция — #define UE_CAMERA_POSE_FOR_PROPERTY(PropType, PropName)\ Result.PropName = InCameraPose.Get##PropName();
15 Вызывает UE_CAMERA_POSE_FOR_ALL_PROPERTIES()
16 Операция — #undef UE_CAMERA_POSE_FOR_PROPERTY
17 Возвращает Result
```

<a id="sym-105120"></a>

## FBlueprintCameraPose::ApplyTo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraPose.cpp, строка 20 · function

```
void FBlueprintCameraPose::ApplyTo(FCameraPose & OutCameraPose) const
```

AST с фрагментами · строки 20–26

```
22 Операция — #define UE_CAMERA_POSE_FOR_PROPERTY(PropType, PropName)\ OutCameraPose.Set##PropName(PropName, false);
24 Вызывает UE_CAMERA_POSE_FOR_ALL_PROPERTIES()
25 Операция — #undef UE_CAMERA_POSE_FOR_PROPERTY
```

<a id="sym-105121"></a>

## UBlueprintCameraPoseFunctionLibrary::GetTransform

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraPose.cpp, строка 28 · function

```
FTransform UBlueprintCameraPoseFunctionLibrary::GetTransform(const FBlueprintCameraPose & CameraPose)
```

AST · строки 28–34

```
30 Объявляет — FTransform Transform;
31 Вызывает Transform.SetLocation(CameraPose.Location)
32 Вызывает Transform.SetRotation(CameraPose.Rotation.Quaternion())
33 Возвращает Transform
```

<a id="sym-105122"></a>

## UBlueprintCameraPoseFunctionLibrary::GetEffectiveFieldOfView

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraPose.cpp, строка 36 · function

```
double UBlueprintCameraPoseFunctionLibrary::GetEffectiveFieldOfView(const FBlueprintCameraPose & CameraPose)
```

Возвращает результат FCameraPose::GetEffectiveFieldOfView с аргументами  CameraPose.FocalLength, CameraPose.FieldOfView, CameraPose.SensorWidth, CameraPose.SensorHeight, CameraPose.SqueezeFactor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–44

```
38 Возвращает FCameraPose::GetEffectiveFieldOfView( CameraPose.FocalLength, CameraPose.FieldOfView, CameraPose.SensorWidth, CameraPose.SensorHeight, CameraPose.SqueezeFactor)
```

<a id="sym-105123"></a>

## UBlueprintCameraPoseFunctionLibrary::GetSensorAspectRatio

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraPose.cpp, строка 46 · function

```
double UBlueprintCameraPoseFunctionLibrary::GetSensorAspectRatio(const FBlueprintCameraPose & CameraPose)
```

Возвращает результат FCameraPose::GetSensorAspectRatio с аргументами  CameraPose.SensorWidth, CameraPose.SensorHeight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–51

```
48 Возвращает FCameraPose::GetSensorAspectRatio( CameraPose.SensorWidth, CameraPose.SensorHeight)
```

<a id="sym-105124"></a>

## UBlueprintCameraPoseFunctionLibrary::GetAimRay

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraPose.cpp, строка 53 · function

```
FRay UBlueprintCameraPoseFunctionLibrary::GetAimRay(const FBlueprintCameraPose & CameraPose)
```

AST · строки 53–58

```
55 Объявляет — const bool bDirectionIsNormalized = true;
56 Объявляет — const FVector TargetDir{ 1, 0, 0 };
57 Возвращает FRay(CameraPose.Location, CameraPose.Rotation.RotateVector(TargetDir), bDirectionIsNormalized)
```

<a id="sym-105125"></a>

## UBlueprintCameraPoseFunctionLibrary::GetAimDir

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraPose.cpp, строка 60 · function

```
FVector UBlueprintCameraPoseFunctionLibrary::GetAimDir(const FBlueprintCameraPose & CameraPose)
```

Возвращает результат CameraPose.Rotation.RotateVector с аргументами FVector{ 1, 0, 0 }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает CameraPose.Rotation.RotateVector(FVector{ 1, 0, 0 })
```

<a id="sym-105126"></a>

## UBlueprintCameraPoseFunctionLibrary::GetTarget

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraPose.cpp, строка 65 · function

```
FVector UBlueprintCameraPoseFunctionLibrary::GetTarget(const FBlueprintCameraPose & CameraPose)
```

AST · строки 65–68

```
67 Возвращает CameraPose.Location + CameraPose.TargetDistance * GetAimDir(CameraPose)
```

<a id="sym-105127"></a>

## UBlueprintCameraPoseFunctionLibrary::GetTargetAtDistance

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraPose.cpp, строка 70 · function

```
FVector UBlueprintCameraPoseFunctionLibrary::GetTargetAtDistance(const FBlueprintCameraPose & CameraPose,double TargetDistance)
```

AST · строки 70–73

```
72 Возвращает CameraPose.Location + TargetDistance * GetAimDir(CameraPose)
```

<a id="sym-105128"></a>

## UBlueprintCameraPoseFunctionLibrary::SetTransform

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraPose.cpp, строка 75 · function

```
FBlueprintCameraPose UBlueprintCameraPoseFunctionLibrary::SetTransform(const FBlueprintCameraPose & CameraPose,const FTransform & Transform)
```

AST · строки 75–81

```
77 Объявляет — FBlueprintCameraPose Result(CameraPose);
78 Записывает в Result.Location значение Transform.GetLocation()
79 Записывает в Result.Rotation значение Transform.GetRotation().Rotator()
80 Возвращает Result
```

<a id="sym-105129"></a>

## UBlueprintCameraPoseFunctionLibrary::MakeCameraPoseFromCameraComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraPose.cpp, строка 83 · function

```
FBlueprintCameraPose UBlueprintCameraPoseFunctionLibrary::MakeCameraPoseFromCameraComponent(const UCameraComponent * CameraComponent)
```

AST · строки 83–107

```
85 Объявляет — FBlueprintCameraPose Result;
86 Если (CameraComponent)
88   Объявляет — const FTransform& CameraComponentTransform = CameraComponent->GetComponentTransform();
90   Объявляет — FTransform AdditiveTransform;
91   Объявляет — float AdditiveFOV;
92   Вызывает CameraComponent->GetAdditiveOffset(AdditiveTransform, AdditiveFOV)
94   Записывает в Result.Location значение CameraComponentTransform.GetLocation() + AdditiveTransform.GetLocation()
95   Записывает в Result.Rotation значение (AdditiveTransform.GetRotation() * CameraComponentTransform.GetRotation()).Rotator()
96   Записывает в Result.FieldOfView значение CameraComponent->FieldOfView + AdditiveFOV
97   Записывает в Result.ConstrainAspectRatio значение CameraComponent->bConstrainAspectRatio
98   Записывает в Result.OverrideAspectRatioAxisConstraint значение CameraComponent->bOverrideAspectRatioAxisConstraint
99   Записывает в Result.AspectRatioAxisConstraint значение CameraComponent->AspectRatioAxisConstraint
100   Записывает в Result.SensorWidth значение CameraComponent->AspectRatio * Result.SensorHeight
102 Иначе
104   Вызывает FFrame::KismetExecutionMessage(TEXT("Invalid camera component was given"), ELogVerbosity::Error)
106 Возвращает Result
```

<a id="sym-105130"></a>

## UBlueprintCameraPoseFunctionLibrary::MakeCameraPoseFromCineCameraComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraPose.cpp, строка 109 · function

```
FBlueprintCameraPose UBlueprintCameraPoseFunctionLibrary::MakeCameraPoseFromCineCameraComponent(const UCineCameraComponent * CameraComponent)
```

AST · строки 109–124

```
111 Объявляет — FBlueprintCameraPose Result = MakeCameraPoseFromCameraComponent(CameraComponent);
112 Если (CameraComponent)
114   Записывает в Result.TargetDistance значение CameraComponent->CurrentFocusDistance
115   Записывает в Result.FieldOfView значение -1.f
116   Записывает в Result.FocalLength значение CameraComponent->CurrentFocalLength
117   Записывает в Result.Aperture значение CameraComponent->CurrentAperture
118   Записывает в Result.SensorWidth значение CameraComponent->Filmback.SensorWidth
119   Записывает в Result.SensorHeight значение CameraComponent->Filmback.SensorHeight
120   Записывает в Result.SqueezeFactor значение CameraComponent->LensSettings.SqueezeFactor
123 Возвращает Result
```

<a id="sym-105131"></a>

## UBlueprintCameraPoseFunctionLibrary::SetLocation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraPose.cpp, строка 128 · function

```
FBlueprintCameraPose UBlueprintCameraPoseFunctionLibrary::SetLocation(const FBlueprintCameraPose & CameraPose,const FVector & Location)
```

AST · строки 128–133

```
130 Объявляет — FBlueprintCameraPose Result(CameraPose);
131 Записывает в Result.Location значение Location
132 Возвращает Result
```

<a id="sym-105132"></a>

## UBlueprintCameraPoseFunctionLibrary::SetRotation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraPose.cpp, строка 135 · function

```
FBlueprintCameraPose UBlueprintCameraPoseFunctionLibrary::SetRotation(const FBlueprintCameraPose & CameraPose,const FRotator & Rotation)
```

AST · строки 135–140

```
137 Объявляет — FBlueprintCameraPose Result(CameraPose);
138 Записывает в Result.Rotation значение Rotation
139 Возвращает Result
```

<a id="sym-105133"></a>

## UBlueprintCameraPoseFunctionLibrary::SetTargetDistance

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraPose.cpp, строка 142 · function

```
FBlueprintCameraPose UBlueprintCameraPoseFunctionLibrary::SetTargetDistance(const FBlueprintCameraPose & CameraPose,double TargetDistance)
```

AST · строки 142–147

```
144 Объявляет — FBlueprintCameraPose Result(CameraPose);
145 Записывает в Result.TargetDistance значение TargetDistance
146 Возвращает Result
```

<a id="sym-105134"></a>

## UBlueprintCameraPoseFunctionLibrary::SetFieldOfView

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraPose.cpp, строка 149 · function

```
FBlueprintCameraPose UBlueprintCameraPoseFunctionLibrary::SetFieldOfView(const FBlueprintCameraPose & CameraPose,float FieldOfView)
```

AST · строки 149–154

```
151 Объявляет — FBlueprintCameraPose Result(CameraPose);
152 Записывает в Result.FieldOfView значение FieldOfView
153 Возвращает Result
```

<a id="sym-105135"></a>

## UBlueprintCameraPoseFunctionLibrary::SetFocalLength

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/BlueprintCameraPose.cpp, строка 156 · function

```
FBlueprintCameraPose UBlueprintCameraPoseFunctionLibrary::SetFocalLength(const FBlueprintCameraPose & CameraPose,float FocalLength)
```

AST · строки 156–161

```
158 Объявляет — FBlueprintCameraPose Result(CameraPose);
159 Записывает в Result.FocalLength значение FocalLength
160 Возвращает Result
```

<a id="sym-105136"></a>

## UCameraRigParameterInterop::UCameraRigParameterInterop

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/CameraRigParameterInterop.cpp, строка 16 · function

```
UCameraRigParameterInterop::UCameraRigParameterInterop(const FObjectInitializer & ObjectInit)
```

AST · строки 16–19

```
17 Инициализирует — : Super(ObjectInit)
18 Пустое тело функции.
```

<a id="sym-105137"></a>

## UCameraRigParameterInterop::GetCameraParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/CameraRigParameterInterop.cpp, строка 21 · function

```
void UCameraRigParameterInterop::GetCameraParameter(const FBlueprintCameraEvaluationDataRef & CameraData,UCameraRigAsset * CameraRig,FName ParameterName,int32 & ReturnValue)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает checkNoEntry()
```

<a id="sym-105138"></a>

## UCameraRigParameterInterop::SetCameraParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/CameraRigParameterInterop.cpp, строка 26 · function

```
void UCameraRigParameterInterop::SetCameraParameter(const FBlueprintCameraEvaluationDataRef & CameraData,UCameraRigAsset * CameraRig,FName ParameterName,const int32 & NewValue)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает checkNoEntry()
```

<a id="sym-105139"></a>

## DEFINE_FUNCTION

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/CameraRigParameterInterop.cpp, строка 31 · function

```
DEFINE_FUNCTION(UCameraRigParameterInterop::execGetCameraParameter)
```

AST с фрагментами · строки 31–133

```
33 Вызывает P_GET_STRUCT_REF(FBlueprintCameraEvaluationDataRef, CameraData)
34 Вызывает P_GET_OBJECT(UCameraRigAsset, CameraRig)
35 Вызывает P_GET_PROPERTY(FNameProperty, ParameterName)
38 Записывает в Stack.MostRecentPropertyAddress значение nullptr
39 Записывает в Stack.MostRecentPropertyContainer значение nullptr
40 Вызывает Stack.StepCompiledIn<FProperty>(nullptr)
42 Объявляет — const FProperty* TargetProperty = Stack.MostRecentProperty;
43 Объявляет — void* TargetPtr = Stack.MostRecentPropertyAddress;
45 Операция — P_FINISH
47 Если (TargetProperty == nullptr || TargetPtr == nullptr)
49   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AbortExecution, LOCTEXT("InvalidGetCameraParameterReturnValue", "Failed to resolve ReturnValue for GetCameraParameter") );
53   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
55 Иначе
57   Объявляет — P_NATIVE_BEGIN using namespace UE::Cameras;
61   Объявляет — const FCameraObjectInterfaceParameterDefinition* ParameterDefinition = CameraRig->GetParameterDefinitions() .FindByPredicate( [ParameterName](const FCameraObjectInterfaceParameterDefinition& Item) { return Item.ParameterName == ParameterName; });
67   Если (!ParameterDefinition)
69     Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::NonFatalError, FText::Format(LOCTEXT("ParameterDefinitionNotFound", "No such camera parameter: {0}"), FText::FromName(ParameterName)) );
73     Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
75   Иначе
75     Если (!CameraData.IsValid())
77       Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::NonFatalError, LOCTEXT("InvalidCameraData", "CameraData is an invalid reference") );
81       Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
83     Иначе
85       Объявляет — bool bGotValue = false;
87       Если (ParameterDefinition->ParameterType == ECameraObjectInterfaceParameterType::Blendable)
89         Объявляет — const FCameraVariableTable& VariableTable = CameraData.GetResult()->VariableTable;
90         Объявляет — const uint8* RawValue = VariableTable.TryGetValue(ParameterDefinition->VariableID, ParameterDefinition->VariableType, ParameterDefinition->BlendableStructType);
91         Если (RawValue)
93           Вызывает TargetProperty->CopyCompleteValue(TargetPtr, RawValue)
94           Записывает в bGotValue значение true
97       Иначе
97         Если (ParameterDefinition->ParameterType == ECameraObjectInterfaceParameterType::Data)
99           Объявляет — const FCameraContextDataTable& ContextDataTable = CameraData.GetResult()->ContextDataTable;
100           Объявляет — const uint8* RawValue = ContextDataTable.TryGetRawDataPtr(ParameterDefinition->DataID, ParameterDefinition->DataType, ParameterDefinition->DataTypeObject);
101           Если (RawValue)
103             Вызывает TargetProperty->CopyCompleteValue(TargetPtr, RawValue)
104             Записывает в bGotValue значение true
108       Если (!bGotValue)
110         Объявляет — const FInstancedPropertyBag& DefaultParameters = CameraRig->GetDefaultParameters();
111         Объявляет — const UPropertyBag* DefaultParametersStruct = DefaultParameters.GetPropertyBagStruct();
112         Объявляет — const FPropertyBagPropertyDesc* PropertyDesc = DefaultParametersStruct->FindPropertyDescByID(ParameterDefinition->ParameterGuid);
113         Если (PropertyDesc && PropertyDesc->CachedProperty)
115           Объявляет — const void* RawDefaultValue = PropertyDesc->CachedProperty->ContainerPtrToValuePtr<void>((const void*)DefaultParameters.GetValue().GetMemory());
116           Вызывает TargetProperty->CopyCompleteValue(TargetPtr, RawDefaultValue)
117           Записывает в bGotValue значение true
121       Если (!bGotValue)
123         Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::NonFatalError, FText::Format(LOCTEXT("NoDefaultValueFound", "Parameter {0} does not exist on camera rig {1}"), FText::FromName(ParameterName), FText::FromName(CameraRig->GetFName())) );
127         Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
131   Операция — P_NATIVE_END
```

<a id="sym-105140"></a>

## DEFINE_FUNCTION::__anone9e505d60102

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/CameraRigParameterInterop.cpp, строка 64 · function

```
DEFINE_FUNCTION::__anone9e505d60102(const FCameraObjectInterfaceParameterDefinition& Item)
```

Лямбда AST · строки 64–66

```
63 Захват лямбды — [ParameterName]
65 Возвращает Item.ParameterName == ParameterName
```

<a id="sym-105141"></a>

## DEFINE_FUNCTION

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/CameraRigParameterInterop.cpp, строка 135 · function

```
DEFINE_FUNCTION(UCameraRigParameterInterop::execSetCameraParameter)
```

AST с фрагментами · строки 135–234

```
137 Вызывает P_GET_STRUCT_REF(FBlueprintCameraEvaluationDataRef, CameraData)
138 Вызывает P_GET_OBJECT(UCameraRigAsset, CameraRig)
139 Вызывает P_GET_PROPERTY(FNameProperty, ParameterName)
142 Записывает в Stack.MostRecentPropertyAddress значение nullptr
143 Записывает в Stack.MostRecentPropertyContainer значение nullptr
144 Вызывает Stack.StepCompiledIn<FProperty>(nullptr)
146 Объявляет — const FProperty* SourceProperty = Stack.MostRecentProperty;
147 Объявляет — const uint8* SourcePtr = Stack.MostRecentPropertyAddress;
149 Операция — P_FINISH
151 Если (SourceProperty == nullptr || SourcePtr == nullptr)
153   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AbortExecution, LOCTEXT("InvalidSetCameraParameterNewValue", "Failed to resolve NewValue for SetCameraParameter") );
157   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
159 Иначе
161   Объявляет — P_NATIVE_BEGIN using namespace UE::Cameras;
165   Объявляет — const FCameraObjectInterfaceParameterDefinition* ParameterDefinition = CameraRig->GetParameterDefinitions() .FindByPredicate( [ParameterName](const FCameraObjectInterfaceParameterDefinition& Item) { return Item.ParameterName == ParameterName; });
171   Если (!ParameterDefinition)
173     Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::NonFatalError, FText::Format(LOCTEXT("ParameterDefinitionNotFound", "No such camera parameter: {0}"), FText::FromName(ParameterName)) );
177     Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
179   Иначе
179     Если (!CameraData.IsValid())
181       Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::NonFatalError, LOCTEXT("InvalidCameraData", "CameraData is an invalid reference") );
185       Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
187     Иначе
189       Если (ParameterDefinition->ParameterType == ECameraObjectInterfaceParameterType::Blendable)
191         Объявляет — FCameraVariableTable& VariableTable = CameraData.GetResult()->VariableTable;
192         Объявляет — const bool bDidSet = VariableTable.TrySetValue(ParameterDefinition->VariableID, ParameterDefinition->VariableType, ParameterDefinition->BlendableStructType, SourcePtr);
193         Если (!bDidSet)
195           Объявляет — UCameraObjectInterfaceBlendableParameter* BlendableParameter = CameraRig->Interface.FindBlendableParameterByGuid(ParameterDefinition->ParameterGuid);
196           Если (ensureMsgf( BlendableParameter, TEXT("Can't find parameter '%s' on camera rig '%s', was it changed since it was last built?"), *ParameterDefinition->ParameterName.ToString(), *GetNameSafe(CameraRig)))
201             Объявляет — FCameraVariableDefinition VariableDefinition = BlendableParameter->GetVariableDefinition();
202             Записывает в VariableDefinition.bIsPrivate значение false
203             Вызывает VariableTable.AddVariable(VariableDefinition)
204             Вызывает VariableTable.SetValue(ParameterDefinition->VariableID, ParameterDefinition->VariableType, ParameterDefinition->BlendableStructType, SourcePtr)
208       Иначе
208         Если (ParameterDefinition->ParameterType == ECameraObjectInterfaceParameterType::Data)
210           Объявляет — FCameraContextDataTable& ContextDataTable = CameraData.GetResult()->ContextDataTable;
211           Объявляет — uint8* RawValue = ContextDataTable.TryGetMutableRawDataPtr(ParameterDefinition->DataID, ParameterDefinition->DataType, ParameterDefinition->DataTypeObject);
212           Если (!RawValue)
214             Объявляет — UCameraObjectInterfaceDataParameter* DataParameter = CameraRig->Interface.FindDataParameterByGuid(ParameterDefinition->ParameterGuid);
215             Если (ensureMsgf( DataParameter, TEXT("Can't find parameter '%s' on camera rig '%s', was it changed since it was last built?"), *ParameterDefinition->ParameterName.ToString(), *GetNameSafe(CameraRig)))
220               Объявляет — FCameraContextDataDefinition DataDefinition = DataParameter->GetDataDefinition();
221               Вызывает ContextDataTable.AddData(DataDefinition)
222               Записывает в RawValue значение ContextDataTable.TryGetMutableRawDataPtr(ParameterDefinition->DataID, ParameterDefinition->DataType, ParameterDefinition->DataTypeObject)
225           Если (RawValue)
227             Вызывает SourceProperty->CopyCompleteValue(RawValue, SourcePtr)
232   Операция — P_NATIVE_END
```

<a id="sym-105142"></a>

## DEFINE_FUNCTION::__anone9e505d60202

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/CameraRigParameterInterop.cpp, строка 168 · function

```
DEFINE_FUNCTION::__anone9e505d60202(const FCameraObjectInterfaceParameterDefinition& Item)
```

Лямбда AST · строки 168–170

```
167 Захват лямбды — [ParameterName]
169 Возвращает Item.ParameterName == ParameterName
```

<a id="sym-105143"></a>

## UCameraRigParameterInteropLibrary::MakeLiteralVector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/CameraRigParameterInterop.cpp, строка 236 · function

```
FVector UCameraRigParameterInteropLibrary::MakeLiteralVector(FVector Value)
```

AST · строки 236–239

```
238 Возвращает Value
```

<a id="sym-105144"></a>

## UCameraRigParameterInteropLibrary::MakeLiteralVector3f

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/CameraRigParameterInterop.cpp, строка 241 · function

```
FVector3f UCameraRigParameterInteropLibrary::MakeLiteralVector3f(FVector3f Value)
```

AST · строки 241–244

```
243 Возвращает Value
```

<a id="sym-105145"></a>

## UCameraRigParameterInteropLibrary::MakeLiteralVector2D

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/CameraRigParameterInterop.cpp, строка 246 · function

```
FVector2D UCameraRigParameterInteropLibrary::MakeLiteralVector2D(FVector2D Value)
```

AST · строки 246–249

```
248 Возвращает Value
```

<a id="sym-105146"></a>

## UCameraRigParameterInteropLibrary::MakeLiteralRotator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/CameraRigParameterInterop.cpp, строка 251 · function

```
FRotator UCameraRigParameterInteropLibrary::MakeLiteralRotator(FRotator Value)
```

AST · строки 251–254

```
253 Возвращает Value
```

<a id="sym-105147"></a>

## UCameraRigParameterInteropLibrary::MakeLiteralLinearColor

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/CameraRigParameterInterop.cpp, строка 256 · function

```
FLinearColor UCameraRigParameterInteropLibrary::MakeLiteralLinearColor(FLinearColor Value)
```

AST · строки 256–259

```
258 Возвращает Value
```

<a id="sym-105148"></a>

## UControllerGameplayCameraEvaluationComponent::UControllerGameplayCameraEvaluationComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/ControllerGameplayCameraEvaluationComponent.cpp, строка 14 · function

```
UControllerGameplayCameraEvaluationComponent::UControllerGameplayCameraEvaluationComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–18

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в bAutoActivate значение true
```

<a id="sym-105149"></a>

## UControllerGameplayCameraEvaluationComponent::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/ControllerGameplayCameraEvaluationComponent.cpp, строка 20 · function

```
void UControllerGameplayCameraEvaluationComponent::Initialize(TScriptInterface<IGameplayCameraSystemHost> InCameraSystemHost,APlayerController * InPlayerController)
```

AST · строки 20–47

```
22 Объявляет — using namespace UE::Cameras;
24 Если (!ensureMsgf( CameraSystemHost == nullptr, TEXT("This component has already been initialized!")))
28   Завершает вызов без значения
31 Вызывает ensure(InCameraSystemHost)
32 Записывает в CameraSystemHost значение InCameraSystemHost
34 Объявляет — APlayerController* PlayerController = InPlayerController;
35 Если (!PlayerController)
37   Записывает в PlayerController значение GetOwner<APlayerController>()
40 Объявляет — FCameraEvaluationContextInitializeParams InitParams;
41 Записывает в InitParams.Owner значение this
42 Записывает в InitParams.PlayerController значение PlayerController
43 Записывает в EvaluationContext значение MakeShared<FCameraEvaluationContext>(InitParams)
44 Записывает в EvaluationContext->GetInitialResult().bIsValid значение true
46 Вызывает RegisterComponent()
```

<a id="sym-105150"></a>

## UControllerGameplayCameraEvaluationComponent::ActivateCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/ControllerGameplayCameraEvaluationComponent.cpp, строка 49 · function

```
void UControllerGameplayCameraEvaluationComponent::ActivateCameraRig(UCameraRigAsset * CameraRig,ECameraRigLayer EvaluationLayer)
```

AST · строки 49–61

```
51 Объявляет — FCameraRigInfo NewCameraRigInfo;
52 Записывает в NewCameraRigInfo.CameraRig значение CameraRig
53 Записывает в NewCameraRigInfo.EvaluationLayer значение EvaluationLayer
54 Записывает в NewCameraRigInfo.bActivated значение false
55 Вызывает CameraRigInfos.Add(NewCameraRigInfo)
57 Если (IsActive())
59   Вызывает ActivateCameraRigs()
```

<a id="sym-105151"></a>

## UControllerGameplayCameraEvaluationComponent::BeginPlay

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/ControllerGameplayCameraEvaluationComponent.cpp, строка 63 · function

```
void UControllerGameplayCameraEvaluationComponent::BeginPlay()
```

AST · строки 63–68

```
65 Вызывает Super::BeginPlay()
67 Вызывает ActivateCameraRigs()
```

<a id="sym-105152"></a>

## UControllerGameplayCameraEvaluationComponent::EndPlay

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/ControllerGameplayCameraEvaluationComponent.cpp, строка 70 · function

```
void UControllerGameplayCameraEvaluationComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 70–76

```
72 Вызывает CameraRigInfos.Reset()
73 Вызывает EvaluationContext.Reset()
75 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-105153"></a>

## UControllerGameplayCameraEvaluationComponent::ActivateCameraRigs

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/ControllerGameplayCameraEvaluationComponent.cpp, строка 78 · function

```
void UControllerGameplayCameraEvaluationComponent::ActivateCameraRigs()
```

AST · строки 78–105

```
80 Объявляет — using namespace UE::Cameras;
82 Если (!ensureMsgf( CameraSystemHost && EvaluationContext, TEXT("This component hasn't been initialized!")))
86   Завершает вызов без значения
89 Объявляет — TSharedPtr<FCameraSystemEvaluator> SystemEvaluator = CameraSystemHost->GetCameraSystemEvaluator();
90 Объявляет — FRootCameraNodeEvaluator* RootNodeEvaluator = SystemEvaluator->GetRootNodeEvaluator();
92 Перебор — for (FCameraRigInfo& CameraRigInfo : CameraRigInfos)
94   Если (!CameraRigInfo.bActivated)
96     Объявляет — FActivateCameraRigParams Params;
97     Записывает в Params.CameraRig значение CameraRigInfo.CameraRig
98     Записывает в Params.EvaluationContext значение EvaluationContext
99     Записывает в Params.Layer значение CameraRigInfo.EvaluationLayer
100     Вызывает RootNodeEvaluator->ActivateCameraRig(Params)
102     Записывает в CameraRigInfo.bActivated значение true
```

<a id="sym-105154"></a>

## UControllerGameplayCameraEvaluationComponent::FindComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/ControllerGameplayCameraEvaluationComponent.cpp, строка 107 · function

```
UControllerGameplayCameraEvaluationComponent * UControllerGameplayCameraEvaluationComponent::FindComponent(AActor * OwnerActor)
```

AST · строки 107–110

```
109 Возвращает OwnerActor->FindComponentByClass<UControllerGameplayCameraEvaluationComponent>()
```

<a id="sym-105155"></a>

## UControllerGameplayCameraEvaluationComponent::FindOrAddComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/ControllerGameplayCameraEvaluationComponent.cpp, строка 112 · function

```
UControllerGameplayCameraEvaluationComponent * UControllerGameplayCameraEvaluationComponent::FindOrAddComponent(AActor * OwnerActor,bool * bOutCreated)
```

AST · строки 112–125

```
114 Объявляет — UControllerGameplayCameraEvaluationComponent* ControllerComponent = FindComponent(OwnerActor);
115 Если (!ControllerComponent)
117   Записывает в ControllerComponent значение NewObject<UControllerGameplayCameraEvaluationComponent>( OwnerActor, TEXT("ControllerGameplayCameraEvaluationComponent"), RF_Transient)
119   Если (bOutCreated)
121     Записывает в *bOutCreated значение true
124 Возвращает ControllerComponent
```

<a id="sym-105156"></a>

## AGameplayCameraActor::AGameplayCameraActor

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraActor.cpp, строка 15 · function

```
AGameplayCameraActor::AGameplayCameraActor(const FObjectInitializer & ObjectInit)
```

AST · строки 15–23

```
16 Инициализирует — : Super(ObjectInit)
18 Записывает в CameraComponent значение CreateDefaultSubobject<UGameplayCameraComponent>(TEXT("CameraComponent"))
19 Записывает в RootComponent значение CameraComponent
21 Записывает в OutputCameraComponent значение CreateDefaultSubobject<UCineCameraComponent>(TEXT("OutputCameraComponent"), true)
22 Вызывает OutputCameraComponent->SetupAttachment(CameraComponent)
```

<a id="sym-105157"></a>

## AGameplayCameraActor::GetDefaultAttachComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraActor.cpp, строка 25 · function

```
USceneComponent * AGameplayCameraActor::GetDefaultAttachComponent() const
```

AST · строки 25–28

```
27 Возвращает CameraComponent
```

<a id="sym-105158"></a>

## AGameplayCameraActor::GetCameraComponentBase

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraActor.cpp, строка 30 · function

```
UGameplayCameraComponentBase * AGameplayCameraActor::GetCameraComponentBase() const
```

AST · строки 30–33

```
32 Возвращает CameraComponent
```

<a id="sym-105159"></a>

## AGameplayCameraActorBase::AGameplayCameraActorBase

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraActorBase.cpp, строка 12 · function

```
AGameplayCameraActorBase::AGameplayCameraActorBase(const FObjectInitializer & ObjectInit)
```

AST · строки 12–15

```
13 Инициализирует — : Super(ObjectInit)
14 Пустое тело функции.
```

<a id="sym-105160"></a>

## AGameplayCameraActorBase::CalcCamera

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraActorBase.cpp, строка 17 · function

```
void AGameplayCameraActorBase::CalcCamera(float DeltaTime,FMinimalViewInfo & OutResult)
```

Передаёт управление Super::CalcCamera с аргументами DeltaTime, OutResult. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает Super::CalcCamera(DeltaTime, OutResult)
```

<a id="sym-105161"></a>

## UGameplayCameraComponent::UGameplayCameraComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponent.cpp, строка 16 · function

```
UGameplayCameraComponent::UGameplayCameraComponent(const FObjectInitializer & ObjectInit)
```

AST · строки 16–19

```
17 Инициализирует — : Super(ObjectInit)
18 Пустое тело функции.
```

<a id="sym-105162"></a>

## UGameplayCameraComponent::PostLoad

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponent.cpp, строка 21 · function

```
void UGameplayCameraComponent::PostLoad()
```

AST · строки 21–30

```
23 Вызывает Super::PostLoad()
25 Если (Camera_DEPRECATED)
27   Вызывает CameraReference.SetCameraAsset(Camera_DEPRECATED)
28   Записывает в Camera_DEPRECATED значение nullptr
```

<a id="sym-105163"></a>

## UGameplayCameraComponent::PreSave

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponent.cpp, строка 32 · function

```
void UGameplayCameraComponent::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 32–47

```
34 Ветка препроцессора — #if WITH_EDITOR
35   Если (!HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
38     Объявляет — const ITargetPlatform* TargetPlatform = ObjectSaveContext.GetTargetPlatform();
39     Если (TargetPlatform && TargetPlatform->RequiresCookedData())
41       Вызывает CameraReference.RebuildParametersIfNeeded()
46 Вызывает Super::PreSave(ObjectSaveContext)
```

<a id="sym-105164"></a>

## UGameplayCameraComponent::OnRegister

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponent.cpp, строка 49 · function

```
void UGameplayCameraComponent::OnRegister()
```

AST · строки 49–60

```
51 Объявляет — using namespace UE::Cameras;
53 Вызывает Super::OnRegister()
55 Ветка препроцессора — #if WITH_EDITOR
56   Вызывает FGameplayCamerasDelegates::OnCameraAssetBuilt().AddUObject(this, &UGameplayCameraComponent::OnCameraAssetBuilt)
58   Вызывает Super::CreateCameraSpriteComponent(TEXT("/GameplayCameras/Textures/S_GameplayCamera.S_GameplayCamera"))
```

<a id="sym-105165"></a>

## UGameplayCameraComponent::OnUnregister

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponent.cpp, строка 62 · function

```
void UGameplayCameraComponent::OnUnregister()
```

AST · строки 62–71

```
64 Объявляет — using namespace UE::Cameras;
66 Ветка препроцессора — #if WITH_EDITOR
67   Вызывает FGameplayCamerasDelegates::OnCameraAssetBuilt().RemoveAll(this)
70 Вызывает Super::OnUnregister()
```

<a id="sym-105166"></a>

## UGameplayCameraComponent::OnCreateEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponent.cpp, строка 73 · function

```
UCameraAsset * UGameplayCameraComponent::OnCreateEvaluationContext()
```

AST · строки 73–80

```
75 Ветка препроцессора — #if WITH_EDITOR
76   Вызывает CameraReference.RebuildParametersIfNeeded()
79 Возвращает CameraReference.GetCameraAsset()
```

<a id="sym-105167"></a>

## UGameplayCameraComponent::OnUpdateEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponent.cpp, строка 82 · function

```
void UGameplayCameraComponent::OnUpdateEvaluationContext(bool bForceApplyParameterOverrides)
```

AST с фрагментами · строки 82–100

```
84 Объявляет — using namespace UE::Cameras;
86 Объявляет — FCameraNodeEvaluationResult& InitialResult = GetEvaluationContext()->GetInitialResult();
88 Если (bForceApplyParameterOverrides)
90   Вызывает CameraReference.ApplyParameterOverrides(InitialResult, false)
92 Ветка препроцессора — #if UE_VERSION_OLDER_THAN(5,7,0)
95   Операция — else { ApplyChangedParameterOverrides(); }
```

<a id="sym-105168"></a>

## UGameplayCameraComponent::NotifyChangeCameraReference

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponent.cpp, строка 102 · function

```
void UGameplayCameraComponent::NotifyChangeCameraReference()
```

Передаёт управление ApplyChangedParameterOverrides без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 102–109

```
108 Вызывает ApplyChangedParameterOverrides()
```

<a id="sym-105169"></a>

## UGameplayCameraComponent::ApplyChangedParameterOverrides

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponent.cpp, строка 111 · function

```
void UGameplayCameraComponent::ApplyChangedParameterOverrides()
```

AST · строки 111–134

```
113 Объявляет — using namespace UE::Cameras;
115 Объявляет — const UCameraAsset* CameraAsset = CameraReference.GetCameraAsset();
116 Если (CameraAsset && HasEvaluationContext())
118   Объявляет — FCameraNodeEvaluationResult& InitialResult = GetEvaluationContext()->GetInitialResult();
120   Объявляет — TArray<FGuid> ChangedParameterGuids;
121   Объявляет — FCameraObjectInterfaceParameterOverrideHelper Helper(InitialResult);
122   Вызывает GetChangedParameterOverrides(CameraReference.GetParameters(), CachedParameterOverrides, ChangedParameterGuids)
123   Вызывает Helper.ApplyFilteredParameters( CameraAsset, CameraAsset->GetParameterDefinitions(), CameraReference.GetParameters(), [ChangedParameterGuids](const FCameraObjectInterfaceParameterDefinition& Definition) -> bool { return ChangedParameterGuids.Contains(Definition.ParameterGuid); })
132   Записывает в CachedParameterOverrides значение CameraReference.GetParameters()
```

<a id="sym-105170"></a>

## UGameplayCameraComponent::ApplyChangedParameterOverrides::__anon558442550102

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponent.cpp, строка 128 · function

```
bool UGameplayCameraComponent::ApplyChangedParameterOverrides::__anon558442550102(const FCameraObjectInterfaceParameterDefinition& Definition)
```

Лямбда AST · строки 128–130

```
127 Захват лямбды — [ChangedParameterGuids]
129 Возвращает ChangedParameterGuids.Contains(Definition.ParameterGuid)
```

<a id="sym-105171"></a>

## UGameplayCameraComponent::OnCameraAssetBuilt

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponent.cpp, строка 138 · function

```
void UGameplayCameraComponent::OnCameraAssetBuilt(const UCameraAsset * InCameraAsset)
```

AST · строки 138–160

```
140 Объявляет — using namespace UE::Cameras;
142 Если (InCameraAsset != CameraReference.GetCameraAsset())
144   Завершает вызов без значения
149 Если (CameraReference.NeedsRebuildParameters())
151   Вызывает Modify()
152   Вызывает CameraReference.RebuildParameters()
153   Если (HasEvaluationContext())
155     Объявляет — const FCameraAssetAllocationInfo& AllocationInfo = InCameraAsset->GetAllocationInfo();
156     Вызывает ReinitializeEvaluationContext(AllocationInfo.VariableTableInfo, AllocationInfo.ContextDataTableInfo)
157     Вызывает UpdateEvaluationContext(true)
```

<a id="sym-105172"></a>

## UGameplayCameraComponent::PostEditChangeProperty

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponent.cpp, строка 162 · function

```
void UGameplayCameraComponent::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 162–185

```
164 Объявляет — using namespace UE::Cameras;
166 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
168 Объявляет — const FName MemberPropertyName = PropertyChangedEvent.GetMemberPropertyName();
169 Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UGameplayCameraComponent, CameraReference))
171   Если (HasEvaluationContext())
173     Если (PropertyChangedEvent.GetPropertyName() == TEXT("CameraAsset"))
176       Вызывает RecreateEditorWorldEvaluationContext()
178     Иначе
181       Вызывает UpdateEvaluationContext(true)
```

<a id="sym-105173"></a>

## UGameplayCameraComponentBase::UGameplayCameraComponentBase

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 43 · function

```
UGameplayCameraComponentBase::UGameplayCameraComponentBase(const FObjectInitializer & ObjectInit)
```

AST · строки 43–52

```
44 Инициализирует — : Super(ObjectInit)
46 Записывает в bAutoActivate значение true
47 Записывает в bTickInEditor значение true
48 Записывает в bWantsOnUpdateTransform значение true
50 Записывает в PrimaryComponentTick.bCanEverTick значение true
51 Записывает в PrimaryComponentTick.TickGroup значение TG_PostPhysics
```

<a id="sym-105174"></a>

## UGameplayCameraComponentBase::BeginDestroy

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 54 · function

```
void UGameplayCameraComponentBase::BeginDestroy()
```

AST · строки 54–60

```
56 Вызывает DestroyCameraSystemHost()
57 Вызывает DestroyEvaluationContext()
59 Вызывает Super::BeginDestroy()
```

<a id="sym-105175"></a>

## UGameplayCameraComponentBase::AddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 62 · function

```
void UGameplayCameraComponentBase::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 62–72

```
64 Вызывает Super::AddReferencedObjects(InThis, Collector)
66 Объявляет — UGameplayCameraComponentBase* This = CastChecked<UGameplayCameraComponentBase>(InThis);
67 Вызывает This->OnAddReferencedObjects(Collector)
68 Если (This->EvaluationContext.IsValid())
70   Вызывает This->EvaluationContext->AddReferencedObjects(Collector)
```

<a id="sym-105176"></a>

## UGameplayCameraComponentBase::GetEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 74 · function

```
TSharedPtr<const UE::Cameras::FCameraEvaluationContext> UGameplayCameraComponentBase::GetEvaluationContext() const
```

AST · строки 74–77

```
76 Возвращает EvaluationContext
```

<a id="sym-105177"></a>

## UGameplayCameraComponentBase::GetEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 79 · function

```
TSharedPtr<UE::Cameras::FCameraEvaluationContext> UGameplayCameraComponentBase::GetEvaluationContext()
```

AST · строки 79–82

```
81 Возвращает EvaluationContext
```

<a id="sym-105178"></a>

## UGameplayCameraComponentBase::ActivateCameraForPlayerIndex

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 84 · function

```
void UGameplayCameraComponentBase::ActivateCameraForPlayerIndex(int32 PlayerIndex,bool bSetAsViewTarget)
```

AST · строки 84–88

```
86 Объявляет — APlayerController* PlayerController = UGameplayStatics::GetPlayerController(this, PlayerIndex);
87 Вызывает ActivateCameraForPlayerController(PlayerController, bSetAsViewTarget)
```

<a id="sym-105179"></a>

## UGameplayCameraComponentBase::ActivateCameraForPlayerController

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 90 · function

```
void UGameplayCameraComponentBase::ActivateCameraForPlayerController(APlayerController * PlayerController,bool bSetAsViewTarget)
```

AST · строки 90–123

```
92 Объявляет — using namespace UE::Cameras;
96 Вызывает Super::Activate(false)
98 Если (!PlayerController && DefaultPlayer != EAutoReceiveInput::Disabled)
100   Объявляет — const int32 PlayerIndex = DefaultPlayer.GetIntValue() - 1;
101   Записывает в PlayerController значение UGameplayStatics::GetPlayerController(this, PlayerIndex)
104 Вызывает EnsureEvaluationContext(PlayerController)
105 Вызывает EnsureCameraSystemHostIfNeeded()
107 Если (bSetAsViewTarget)
109   Если (PlayerController)
111     Объявляет — AActor* OwnerActor = GetOwner();
112     Вызывает PlayerController->SetViewTarget(OwnerActor)
114   Иначе
116     Вызывает FFrame::KismetExecutionMessage( *FString::Format( TEXT("Gameplay Camera component '{0}.{1}' cannot set itself as view target because no player controller was provided."), { *GetNameSafe(GetOwner()), *GetNameSafe(this) }), ELogVerbosity::Error)
```

<a id="sym-105180"></a>

## UGameplayCameraComponentBase::CanRunCameraSystem

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 125 · function

```
bool UGameplayCameraComponentBase::CanRunCameraSystem() const
```

AST · строки 125–140

```
127 Объявляет — using namespace UE::Cameras;
129 Ветка препроцессора — #if WITH_EDITOR
130   Объявляет — IGameplayCamerasModule& GameplayCamerasModule = IGameplayCamerasModule::Get();
131   Если (TSharedPtr<IGameplayCamerasLiveEditManager> LiveEditManager = GameplayCamerasModule.GetLiveEditManager())
133     Объявляет — const bool bCanRunInEditor = bRunInEditor && GameplayCamerasModule.GetLiveEditManager()->CanRunInEditor();
134     Возвращает (!bIsEditorWorld || bCanRunInEditor)
136   Возвращает !bIsEditorWorld
137   Ветка препроцессора — #else
138     Возвращает true
```

<a id="sym-105181"></a>

## UGameplayCameraComponentBase::EnsureCameraSystemHostIfNeeded

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 142 · function

```
bool UGameplayCameraComponentBase::EnsureCameraSystemHostIfNeeded()
```

AST · строки 142–216

```
144 Объявляет — using namespace UE::Cameras;
146 Если (!bRunStandaloneCameraSystem)
148   Возвращает false
151 Если (!CanRunCameraSystem())
153   Возвращает false
157 Объявляет — const bool bHadCameraSystem = HasCameraSystem();
158 Если (!bHadCameraSystem)
160   Объявляет — AActor* OwnerActor = GetOwner();
161   Вызывает UE_LOGF(LogCameraSystem, Log, "Creating camera system host for gameplay camera '%ls'.", *GetNameSafe(OwnerActor))
165   Объявляет — FCameraSystemEvaluatorCreateParams Params;
166   Записывает в Params.Owner значение this
167   Ветка препроцессора — #if WITH_EDITOR
168     Если (bIsEditorWorld)
170       Записывает в Params.Role значение ECameraSystemEvaluatorRole::EditorPreview
173   Вызывает InitializeCameraSystem(Params)
177 Если (!ensureMsgf( EvaluationContext.IsValid(), TEXT("Can't activate Gameplay Camera component '%s.%s': failed to create evaluation context!"), *GetNameSafe(GetOwner()), *GetNameSafe(this)))
182   Возвращает false
188 Если (!ensureMsgf( bHadCameraSystem || !EvaluationContext->IsActive(), TEXT("Can't activate Gameplay Camera component '%s.%s': it is already active!"), *GetNameSafe(GetOwner()), *GetNameSafe(this)))
193   Возвращает false
196 Объявляет — TSharedPtr<FCameraSystemEvaluator> HostedEvaluator = GetCameraSystemEvaluator();
197 Если (ensure(HostedEvaluator.IsValid()))
199   Если (!EvaluationContext->IsActive())
201     Вызывает UE_LOGF(LogCameraSystem, Log, "Activating gameplay camera '%ls.%ls' with its hosted camera system.", *GetNameSafe(GetOwner()), *GetNameSafe(this))
205     Объявляет — FCameraEvaluationContextStack& ContextStack = HostedEvaluator->GetEvaluationContextStack();
206     Вызывает ContextStack.PushContext(EvaluationContext.ToSharedRef())
209   Вызывает ensureMsgf( EvaluationContext->GetCameraSystemEvaluator() == HostedEvaluator, TEXT("Gameplay Camera Component '%s.%s' has a mismatch between evaluation context and camera system!"), *GetNameSafe(GetOwner()), *GetNameSafe(this))
215 Возвращает true
```

<a id="sym-105182"></a>

## UGameplayCameraComponentBase::DestroyCameraSystemHost

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 218 · function

```
void UGameplayCameraComponentBase::DestroyCameraSystemHost()
```

AST · строки 218–227

```
221 Если (OutputCameraComponent)
223   Вызывает OutputCameraComponent->SetRelativeTransform(FTransform())
226 Вызывает DestroyCameraSystem()
```

<a id="sym-105183"></a>

## UGameplayCameraComponentBase::EnsureEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 229 · function

```
void UGameplayCameraComponentBase::EnsureEvaluationContext(APlayerController * PlayerController)
```

AST · строки 229–285

```
231 Объявляет — using namespace UE::Cameras;
233 Если (EvaluationContext.IsValid() && EvaluationContext->GetPlayerController() != PlayerController)
235   Вызывает FFrame::KismetExecutionMessage( *FString::Format( TEXT("Trying to create an evaluation context for Player Controller '{0}' on Gameplay Camera component '{1}.{2}' " "but it was already created for Player Controller '{3}'. The evaluation context will be re-created."), { *GetNameSafe(PlayerController), *GetNameSafe(GetOwner()), *GetNameSafe(this), *GetNameSafe(EvaluationContext->GetPlayerController()) }), ELogVerbosity::Warning)
247   Вызывает DestroyEvaluationContext()
250 Если (!EvaluationContext.IsValid())
252   Объявляет — UCameraAsset* CameraAsset = OnCreateEvaluationContext();
255   Если (!CameraAsset)
257     Вызывает UE_LOGF(LogCameraSystem, Warning, "No camera asset specified on Gameplay Camera component '%ls.%ls', using a placeholder one.", *GetNameSafe(this), *GetNameSafe(GetOwner()))
261     Объявляет — UCameraRigAsset* PlaceholderCameraRig = NewObject<UCameraRigAsset>();
263     Объявляет — USingleCameraDirector* PlaceholderCameraDirector = NewObject<USingleCameraDirector>();
264     Записывает в PlaceholderCameraDirector->CameraRig значение PlaceholderCameraRig
266     Объявляет — UCameraAsset* PlaceholderCameraAsset = NewObject<UCameraAsset>();
267     Вызывает PlaceholderCameraAsset->SetCameraDirector(PlaceholderCameraDirector)
269     Записывает в CameraAsset значение PlaceholderCameraAsset
272   Записывает в EvaluationContext значение MakeShared<FGameplayCameraComponentEvaluationContext>()
274   Объявляет — FCameraEvaluationContextInitializeParams InitParams;
275   Записывает в InitParams.Owner значение this
276   Записывает в InitParams.CameraAsset значение CameraAsset
277   Записывает в InitParams.PlayerController значение PlayerController
278   Вызывает EvaluationContext->Initialize(InitParams)
280   Объявляет — const bool bForceApplyParameterOverrides = true;
281   Вызывает UpdateEvaluationContext(bForceApplyParameterOverrides)
284 Вызывает ensure(EvaluationContext.IsValid())
```

<a id="sym-105184"></a>

## UGameplayCameraComponentBase::DestroyEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 287 · function

```
void UGameplayCameraComponentBase::DestroyEvaluationContext()
```

Выполняет присваивание EvaluationContext из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 287–290

```
289 Записывает в EvaluationContext значение nullptr
```

<a id="sym-105185"></a>

## UGameplayCameraComponentBase::GetInitialResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 299 · function

```
FBlueprintCameraEvaluationDataRef UGameplayCameraComponentBase::GetInitialResult() const
```

AST · строки 299–310

```
301 Если (EvaluationContext)
303   Возвращает FBlueprintCameraEvaluationDataRef::MakeExternalRef(&EvaluationContext->GetInitialResult())
305 Иначе
307   Вызывает UE_PRIVATE_GAMEPLAY_CAMERA_COMPONENT_ERROR_MESSAGE("Can't get shared camera data")
308   Возвращает FBlueprintCameraEvaluationDataRef()
```

<a id="sym-105186"></a>

## UGameplayCameraComponentBase::GetConditionalResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 312 · function

```
FBlueprintCameraEvaluationDataRef UGameplayCameraComponentBase::GetConditionalResult(ECameraEvaluationDataCondition Condition) const
```

AST · строки 312–323

```
314 Если (EvaluationContext)
316   Возвращает FBlueprintCameraEvaluationDataRef::MakeExternalRef(&EvaluationContext->GetOrAddConditionalResult(Condition))
318 Иначе
320   Вызывает UE_PRIVATE_GAMEPLAY_CAMERA_COMPONENT_ERROR_MESSAGE("Can't get conditional camera data")
321   Возвращает FBlueprintCameraEvaluationDataRef()
```

<a id="sym-105187"></a>

## UGameplayCameraComponentBase::ActivatePersistentBaseCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 325 · function

```
FCameraRigInstanceID UGameplayCameraComponentBase::ActivatePersistentBaseCameraRig(UCameraRigAsset * CameraRig)
```

AST · строки 325–336

```
327 Если (HasCameraSystem() && ensure(EvaluationContext))
329   Возвращает IGameplayCameraSystemHost::ActivateCameraRig(CameraRig, EvaluationContext, ECameraRigLayer::Base)
331 Иначе
333   Вызывает UE_PRIVATE_GAMEPLAY_CAMERA_COMPONENT_ERROR_MESSAGE("Can't activate base camera rig")
334   Возвращает FCameraRigInstanceID()
```

<a id="sym-105188"></a>

## UGameplayCameraComponentBase::ActivatePersistentGlobalCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 338 · function

```
FCameraRigInstanceID UGameplayCameraComponentBase::ActivatePersistentGlobalCameraRig(UCameraRigAsset * CameraRig)
```

AST · строки 338–349

```
340 Если (HasCameraSystem() && ensure(EvaluationContext))
342   Возвращает IGameplayCameraSystemHost::ActivateCameraRig(CameraRig, EvaluationContext, ECameraRigLayer::Global)
344 Иначе
346   Вызывает UE_PRIVATE_GAMEPLAY_CAMERA_COMPONENT_ERROR_MESSAGE("Can't activate global camera rig")
347   Возвращает FCameraRigInstanceID()
```

<a id="sym-105189"></a>

## UGameplayCameraComponentBase::ActivatePersistentVisualCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 351 · function

```
FCameraRigInstanceID UGameplayCameraComponentBase::ActivatePersistentVisualCameraRig(UCameraRigAsset * CameraRig)
```

AST · строки 351–362

```
353 Если (HasCameraSystem() && ensure(EvaluationContext))
355   Возвращает IGameplayCameraSystemHost::ActivateCameraRig(CameraRig, EvaluationContext, ECameraRigLayer::Visual)
357 Иначе
359   Вызывает UE_PRIVATE_GAMEPLAY_CAMERA_COMPONENT_ERROR_MESSAGE("Can't activate visual camera rig")
360   Возвращает FCameraRigInstanceID()
```

<a id="sym-105190"></a>

## UGameplayCameraComponentBase::DeactivateCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 364 · function

```
void UGameplayCameraComponentBase::DeactivateCameraRig(FCameraRigInstanceID InstanceID,bool bImmediately)
```

AST · строки 364–374

```
366 Если (HasCameraSystem())
368   Вызывает IGameplayCameraSystemHost::DeactivateCameraRig(InstanceID, bImmediately)
370 Иначе
372   Вызывает UE_PRIVATE_GAMEPLAY_CAMERA_COMPONENT_ERROR_MESSAGE("Can't deactivate camera rig")
```

<a id="sym-105191"></a>

## UGameplayCameraComponentBase::StartGlobalCameraModifierRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 376 · function

```
FCameraRigInstanceID UGameplayCameraComponentBase::StartGlobalCameraModifierRig(const UCameraRigAsset * CameraRig,int32 OrderKey)
```

AST · строки 376–387

```
378 Если (HasCameraSystem() && ensure(EvaluationContext))
380   Возвращает IGameplayCameraSystemHost::StartCameraModifierRig(CameraRig, EvaluationContext, ECameraRigLayer::Global, OrderKey)
382 Иначе
384   Вызывает UE_PRIVATE_GAMEPLAY_CAMERA_COMPONENT_ERROR_MESSAGE("Can't start global camera modifier rig")
385   Возвращает FCameraRigInstanceID()
```

<a id="sym-105192"></a>

## UGameplayCameraComponentBase::StartVisualCameraModifierRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 389 · function

```
FCameraRigInstanceID UGameplayCameraComponentBase::StartVisualCameraModifierRig(const UCameraRigAsset * CameraRig,int32 OrderKey)
```

AST · строки 389–400

```
391 Если (HasCameraSystem() && ensure(EvaluationContext))
393   Возвращает IGameplayCameraSystemHost::StartCameraModifierRig(CameraRig, EvaluationContext, ECameraRigLayer::Visual, OrderKey)
395 Иначе
397   Вызывает UE_PRIVATE_GAMEPLAY_CAMERA_COMPONENT_ERROR_MESSAGE("Can't start visual camera modifier rig")
398   Возвращает FCameraRigInstanceID()
```

<a id="sym-105193"></a>

## UGameplayCameraComponentBase::StopCameraModifierRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 402 · function

```
void UGameplayCameraComponentBase::StopCameraModifierRig(FCameraRigInstanceID InstanceID,bool bImmediately)
```

AST · строки 402–412

```
404 Если (HasCameraSystem())
406   Вызывает IGameplayCameraSystemHost::StopCameraModifierRig(InstanceID, bImmediately)
408 Иначе
410   Вызывает UE_PRIVATE_GAMEPLAY_CAMERA_COMPONENT_ERROR_MESSAGE("Can't stop camera modifier rig")
```

<a id="sym-105194"></a>

## UGameplayCameraComponentBase::StartCameraShakeAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 414 · function

```
FCameraShakeInstanceID UGameplayCameraComponentBase::StartCameraShakeAsset(const UCameraShakeAsset * CameraShake,float ShakeScale,ECameraShakePlaySpace PlaySpace,FRotator UserPlaySpaceRotation)
```

AST · строки 414–425

```
416 Если (HasCameraSystem())
418   Возвращает IGameplayCameraSystemHost::StartCameraShake(CameraShake, ShakeScale, PlaySpace, UserPlaySpaceRotation)
420 Иначе
422   Вызывает UE_PRIVATE_GAMEPLAY_CAMERA_COMPONENT_ERROR_MESSAGE("Can't start camera shake")
423   Возвращает FCameraShakeInstanceID()
```

<a id="sym-105195"></a>

## UGameplayCameraComponentBase::IsCameraShakeAssetPlaying

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 427 · function

```
bool UGameplayCameraComponentBase::IsCameraShakeAssetPlaying(FCameraShakeInstanceID InInstanceID) const
```

AST · строки 427–434

```
429 Если (HasCameraSystem())
431   Возвращает IGameplayCameraSystemHost::IsCameraShakePlaying(InInstanceID)
433 Возвращает false
```

<a id="sym-105196"></a>

## UGameplayCameraComponentBase::StopCameraShakeAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 436 · function

```
bool UGameplayCameraComponentBase::StopCameraShakeAsset(FCameraShakeInstanceID InInstanceID,bool bImmediately)
```

AST · строки 436–447

```
438 Если (HasCameraSystem())
440   Возвращает IGameplayCameraSystemHost::StopCameraShake(InInstanceID, bImmediately)
442 Иначе
444   Вызывает UE_PRIVATE_GAMEPLAY_CAMERA_COMPONENT_ERROR_MESSAGE("Can't stop camera shake")
445   Возвращает false
```

<a id="sym-105197"></a>

## UGameplayCameraComponentBase::StartAction

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 449 · function

```
FCameraActionInstanceID UGameplayCameraComponentBase::StartAction(const UCameraAction * CameraAction)
```

AST · строки 449–460

```
451 Если (HasCameraSystem())
453   Возвращает IGameplayCameraSystemHost::StartAction(CameraAction)
455 Иначе
457   Вызывает UE_PRIVATE_GAMEPLAY_CAMERA_COMPONENT_ERROR_MESSAGE("Can't start action")
458   Возвращает FCameraActionInstanceID()
```

<a id="sym-105198"></a>

## UGameplayCameraComponentBase::IsActionRunning

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 462 · function

```
bool UGameplayCameraComponentBase::IsActionRunning(FCameraActionInstanceID InInstanceID)
```

AST · строки 462–469

```
464 Если (HasCameraSystem())
466   Возвращает IGameplayCameraSystemHost::IsActionRunning(InInstanceID)
468 Возвращает false
```

<a id="sym-105199"></a>

## UGameplayCameraComponentBase::StopAction

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 471 · function

```
bool UGameplayCameraComponentBase::StopAction(FCameraActionInstanceID InInstanceID)
```

AST · строки 471–482

```
473 Если (HasCameraSystem())
475   Возвращает IGameplayCameraSystemHost::StopAction(InInstanceID)
477 Иначе
479   Вызывает UE_PRIVATE_GAMEPLAY_CAMERA_COMPONENT_ERROR_MESSAGE("Can't stop action")
480   Возвращает false
```

<a id="sym-105200"></a>

## UGameplayCameraComponentBase::StopAllActionsOfClass

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 484 · function

```
bool UGameplayCameraComponentBase::StopAllActionsOfClass(TSubclassOf<UCameraAction> InActionClass)
```

AST · строки 484–495

```
486 Если (HasCameraSystem())
488   Возвращает IGameplayCameraSystemHost::StopAllActionsOfClass(InActionClass)
490 Иначе
492   Вызывает UE_PRIVATE_GAMEPLAY_CAMERA_COMPONENT_ERROR_MESSAGE("Can't stop actions")
493   Возвращает false
```

<a id="sym-105201"></a>

## UGameplayCameraComponentBase::GetEvaluatedCameraRotation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 499 · function

```
FRotator UGameplayCameraComponentBase::GetEvaluatedCameraRotation() const
```

AST · строки 499–509

```
501 Объявляет — using namespace UE::Cameras;
503 Если (CameraSystemEvaluator.IsValid())
505   Объявляет — const FCameraSystemEvaluationResult& Result = CameraSystemEvaluator->GetEvaluatedResult();
506   Возвращает Result.CameraPose.GetRotation()
508 Возвращает FRotator()
```

<a id="sym-105202"></a>

## UGameplayCameraComponentBase::OnRegister

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 511 · function

```
void UGameplayCameraComponentBase::OnRegister()
```

AST · строки 511–526

```
513 Объявляет — using namespace UE::Cameras;
515 Вызывает Super::OnRegister()
517 Ветка препроцессора — #if WITH_EDITOR
519   Объявляет — UWorld* World = GetWorld();
520   Записывает в bIsEditorWorld значение (World && (World->WorldType == EWorldType::Editor || World->WorldType == EWorldType::EditorPreview))
522   Объявляет — const TCHAR* ShowFlagName = TEXT("GameplayCameras");
523   Записывает в CustomShowFlag значение FEngineShowFlags::FindIndexByName(ShowFlagName)
```

<a id="sym-105203"></a>

## UGameplayCameraComponentBase::CreateCameraSpriteComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 530 · function

```
void UGameplayCameraComponentBase::CreateCameraSpriteComponent(const FString & SpriteTexturePath)
```

AST · строки 530–549

```
532 Объявляет — UTexture2D* EditorSpriteTexture = nullptr;
534 Объявляет — FCookLoadScope EditorOnlyScope(ECookLoadType::EditorOnly);
535 Записывает в EditorSpriteTexture значение LoadObject<UTexture2D>(nullptr, SpriteTexturePath)
538 Если (EditorSpriteTexture)
540   Записывает в bVisualizeComponent значение true
541   Вызывает CreateSpriteComponent(EditorSpriteTexture)
544 Если (SpriteComponent)
546   Записывает в SpriteComponent->SpriteInfo.Category значение TEXT("Cameras")
547   Записывает в SpriteComponent->SpriteInfo.DisplayName значение NSLOCTEXT("SpriteCategory", "Cameras", "Cameras")
```

<a id="sym-105204"></a>

## UGameplayCameraComponentBase::BeginPlay

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 553 · function

```
void UGameplayCameraComponentBase::BeginPlay()
```

AST · строки 553–569

```
555 Объявляет — using namespace UE::Cameras;
557 Вызывает Super::BeginPlay()
565 Если (IsActive() && !EvaluationContext && GetNetMode() != NM_DedicatedServer)
567   Вызывает ActivateCameraForPlayerController(nullptr, false)
```

<a id="sym-105205"></a>

## UGameplayCameraComponentBase::EndPlay

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 571 · function

```
void UGameplayCameraComponentBase::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 571–577

```
573 Вызывает DestroyCameraSystemHost()
574 Вызывает DestroyEvaluationContext()
576 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-105206"></a>

## UGameplayCameraComponentBase::OnComponentDestroyed

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 579 · function

```
void UGameplayCameraComponentBase::OnComponentDestroyed(bool bDestroyingHierarchy)
```

AST · строки 579–587

```
581 Если (OutputCameraComponent && bIsOwnedOutputCameraComponent)
583   Вызывает OutputCameraComponent->DestroyComponent()
586 Вызывает Super::OnComponentDestroyed(bDestroyingHierarchy)
```

<a id="sym-105207"></a>

## UGameplayCameraComponentBase::Activate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 589 · function

```
void UGameplayCameraComponentBase::Activate(bool bReset)
```

AST · строки 589–607

```
593 Объявляет — const bool bDoActivate = (bReset || ShouldActivate()) && HasBegunPlay();
595 Вызывает Super::Activate(bReset)
597 Если (bDoActivate)
599   Вызывает EnsureEvaluationContext(nullptr)
600   Вызывает EnsureCameraSystemHostIfNeeded()
602   Если (OutputCameraComponent && bIsOwnedOutputCameraComponent)
604     Вызывает OutputCameraComponent->Activate(bReset)
```

<a id="sym-105208"></a>

## UGameplayCameraComponentBase::Deactivate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 609 · function

```
void UGameplayCameraComponentBase::Deactivate()
```

AST · строки 609–620

```
611 Вызывает DestroyCameraSystemHost()
612 Вызывает DestroyEvaluationContext()
614 Если (OutputCameraComponent && bIsOwnedOutputCameraComponent)
616   Вызывает OutputCameraComponent->Deactivate()
619 Вызывает Super::Deactivate()
```

<a id="sym-105209"></a>

## UGameplayCameraComponentBase::TickComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 622 · function

```
void UGameplayCameraComponentBase::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 622–658

```
624 Объявляет — using namespace UE::Cameras;
626 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
628 Ветка препроцессора — #if WITH_EDITOR
630   Вызывает AutoManageEditorPreviewEvaluator()
633 Вызывает UpdateEvaluationContext(false)
635 Ветка препроцессора — #if WITH_EDITOR
636   Если (bIsEditorWorld)
638     Вызывает UpdateCameraSystemForEditorPreview(DeltaTime)
640   Иначе
640     Если (bRunStandaloneCameraSystem)
642       Вызывает UpdateCameraSystem(DeltaTime)
643       Вызывает UpdateControlRotationIfNeeded()
645   Ветка препроцессора — #else
646     Если (bRunStandaloneCameraSystem)
648       Вызывает UpdateCameraSystem(DeltaTime)
649       Вызывает UpdateControlRotationIfNeeded()
653 Вызывает UpdateOutputCameraComponent()
655 Ветка препроцессора — #if WITH_EDITOR
656   Вызывает UpdateCameraSpriteComponent()
```

<a id="sym-105210"></a>

## UGameplayCameraComponentBase::UpdateEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 660 · function

```
void UGameplayCameraComponentBase::UpdateEvaluationContext(bool bForceApplyParameterOverrides)
```

AST · строки 660–685

```
662 Объявляет — using namespace UE::Cameras;
664 Если (EvaluationContext)
666   Объявляет — FCameraNodeEvaluationResult& InitialResult = EvaluationContext->GetInitialResult();
668   Объявляет — const FTransform& OwnerTransform = GetComponentTransform();
669   Вызывает InitialResult.CameraPose.SetTransform(OwnerTransform, true)
670   Записывает в InitialResult.bIsCameraCut значение false
671   Записывает в InitialResult.bIsValid значение true
673   Если (bIsCameraCutNextFrame)
675     Записывает в InitialResult.bIsCameraCut значение true
676     Записывает в bIsCameraCutNextFrame значение false
679   Вызывает OnUpdateEvaluationContext(bForceApplyParameterOverrides)
681   Ветка препроцессора — #if WITH_EDITOR
682     Вызывает EvaluationContext->UpdateForEditorPreview()
```

<a id="sym-105211"></a>

## UGameplayCameraComponentBase::GetChangedParameterOverrides

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 687 · function

```
void UGameplayCameraComponentBase::GetChangedParameterOverrides(const FInstancedPropertyBag & InParameterOverrides,FInstancedPropertyBag & InOutCachedParameterOverrides,TArray<FGuid> & OutChangedParameterGuids)
```

AST · строки 687–730

```
692 Объявляет — const UPropertyBag* ParameterStruct = InParameterOverrides.GetPropertyBagStruct();
693 Объявляет — const UPropertyBag* CachedParameterStruct = InOutCachedParameterOverrides.GetPropertyBagStruct();
694 Объявляет — const uint8* ParametersContainer = InParameterOverrides.GetValue().GetMemory();
695 Объявляет — const uint8* CachedParameterContainer = InOutCachedParameterOverrides.GetValue().GetMemory();
696 Если (!ParameterStruct || !ParametersContainer)
698   Вызывает InOutCachedParameterOverrides.Reset()
699   Завершает вызов без значения
701 Если (!CachedParameterStruct || CachedParameterStruct != ParameterStruct || !CachedParameterContainer)
703   Перебор — for (const FPropertyBagPropertyDesc& PropertyDesc : ParameterStruct->GetPropertyDescs())
705     Вызывает OutChangedParameterGuids.Add(PropertyDesc.ID)
707   Записывает в InOutCachedParameterOverrides значение InParameterOverrides
708   Завершает вызов без значения
711 Перебор — for (const FPropertyBagPropertyDesc& PropertyDesc : ParameterStruct->GetPropertyDescs())
713   Если (!PropertyDesc.CachedProperty)
715     Переходит к следующей итерации — continue;
718   Объявляет — const void* ValuePtr = PropertyDesc.CachedProperty->ContainerPtrToValuePtr<void>(ParametersContainer);
719   Объявляет — const void* CachedValuePtr = PropertyDesc.CachedProperty->ContainerPtrToValuePtr<void>(CachedParameterContainer);
720   Если (!ValuePtr || !CachedValuePtr)
722     Переходит к следующей итерации — continue;
725   Если (!PropertyDesc.CachedProperty->Identical(ValuePtr, CachedValuePtr))
727     Вызывает OutChangedParameterGuids.Add(PropertyDesc.ID)
```

<a id="sym-105212"></a>

## UGameplayCameraComponentBase::UpdateControlRotationIfNeeded

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 732 · function

```
void UGameplayCameraComponentBase::UpdateControlRotationIfNeeded()
```

AST · строки 732–762

```
734 Объявляет — using namespace UE::Cameras;
736 Если (!HasCameraSystem() || !HasEvaluationContext() || !bSetControlRotationWhenViewTarget)
738   Завершает вызов без значения
741 Объявляет — APlayerController* PlayerController = EvaluationContext->GetPlayerController();
742 Если (!PlayerController)
744   Завершает вызов без значения
749 Если (IGameplayCameraSystemHost* CameraManagerHost = Cast<IGameplayCameraSystemHost>(PlayerController->PlayerCameraManager))
751   Завершает вызов без значения
755 Объявляет — AActor* OwnerActor = GetOwner();
756 Если (CameraSystemEvaluator && OwnerActor && PlayerController->GetViewTarget() == OwnerActor)
758   Объявляет — const FCameraSystemEvaluationResult& Result = CameraSystemEvaluator->GetPreVisualLayerEvaluatedResult();
759   Объявляет — const FRotator3d& ControlRotation = Result.CameraPose.GetRotation();
760   Вызывает PlayerController->SetControlRotation(ControlRotation)
```

<a id="sym-105213"></a>

## UGameplayCameraComponentBase::IsEditorWorld

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 764 · function

```
bool UGameplayCameraComponentBase::IsEditorWorld() const
```

AST · строки 764–771

```
766 Ветка препроцессора — #if WITH_EDITOR
767   Возвращает bIsEditorWorld
768   Ветка препроцессора — #else
769     Возвращает false
```

<a id="sym-105214"></a>

## UGameplayCameraComponentBase::ReinitializeEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 775 · function

```
void UGameplayCameraComponentBase::ReinitializeEvaluationContext(const FCameraVariableTableAllocationInfo & VariableTableAllocationInfo,const FCameraContextDataTableAllocationInfo & ContextDataTableAllocationInfo)
```

AST · строки 775–795

```
779 Объявляет — using namespace UE::Cameras;
781 Если (EvaluationContext)
783   Объявляет — FCameraNodeEvaluationResult& InitialResult = EvaluationContext->GetInitialResult();
784   Вызывает InitialResult.VariableTable.Initialize(VariableTableAllocationInfo)
785   Вызывает InitialResult.ContextDataTable.Initialize(ContextDataTableAllocationInfo)
789   Если (TSharedPtr<FCameraSystemEvaluator> HostEvaluator = EvaluationContext->GetCameraSystemEvaluator())
791     Объявляет — FRootCameraNodeEvaluator* RootEvaluator = HostEvaluator->GetRootNodeEvaluator();
792     Вызывает RootEvaluator->DeactivateAllCameraRigs(EvaluationContext, true)
```

<a id="sym-105215"></a>

## UGameplayCameraComponentBase::RecreateEditorWorldEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 797 · function

```
void UGameplayCameraComponentBase::RecreateEditorWorldEvaluationContext()
```

AST · строки 797–835

```
799 Объявляет — using namespace UE::Cameras;
801 Если (!bIsEditorWorld)
803   Завершает вызов без значения
808 Если (EvaluationContext && CameraSystemEvaluator)
810   Вызывает ensure(CameraSystemEvaluator->GetRole() == ECameraSystemEvaluatorRole::EditorPreview)
812   Объявляет — FCameraEvaluationContextStack& ContextStack = CameraSystemEvaluator->GetEvaluationContextStack();
813   Объявляет — TArray<TSharedPtr<FCameraEvaluationContext>> AllContexts;
814   Вызывает ContextStack.GetAllContexts(AllContexts)
815   Вызывает ensure(AllContexts.Num() == 1 && AllContexts[0] == EvaluationContext)
819 Если (EvaluationContext)
821   Если (CameraSystemEvaluator)
823     Объявляет — FRootCameraNodeEvaluator* RootEvaluator = CameraSystemEvaluator->GetRootNodeEvaluator();
824     Вызывает RootEvaluator->DeactivateAllCameraRigs(EvaluationContext.ToSharedRef(), true)
825     Вызывает CameraSystemEvaluator->RemoveEvaluationContext(EvaluationContext.ToSharedRef())
827   Записывает в EvaluationContext значение nullptr
829   Вызывает EnsureEvaluationContext(nullptr)
830   Если (CameraSystemEvaluator)
832     Вызывает CameraSystemEvaluator->PushEvaluationContext(EvaluationContext.ToSharedRef())
```

<a id="sym-105216"></a>

## UGameplayCameraComponentBase::EnsureOutputCameraComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 839 · function

```
void UGameplayCameraComponentBase::EnsureOutputCameraComponent()
```

AST · строки 839–877

```
841 Если (OutputCameraComponent)
843   Завершает вызов без значения
848 Перебор — for (USceneComponent* AttachChild : GetAttachChildren())
850   Если (UCineCameraComponent* ChildCamera = Cast<UCineCameraComponent>(AttachChild))
852     Записывает в OutputCameraComponent значение ChildCamera
853     Записывает в bIsOwnedOutputCameraComponent значение false
854     Выходит из ближайшего цикла или switch — break;
861 Если (OutputCameraComponent == nullptr)
863   Записывает в OutputCameraComponent значение NewObject<UCineCameraComponent>(this, TEXT("OutputCameraComponent"), RF_Transient)
864   Вызывает OutputCameraComponent->SetAutoActivate(false)
865   Вызывает OutputCameraComponent->SetupAttachment(this)
866   Записывает в OutputCameraComponent->CreationMethod значение CreationMethod
867   Вызывает OutputCameraComponent->RegisterComponentWithWorld(GetWorld())
869   Записывает в bIsOwnedOutputCameraComponent значение true
873 Если (ensure(OutputCameraComponent))
875   Вызывает OutputCameraComponent->Activate()
```

<a id="sym-105217"></a>

## UGameplayCameraComponentBase::UpdateOutputCameraComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 879 · function

```
void UGameplayCameraComponentBase::UpdateOutputCameraComponent()
```

AST · строки 879–961

```
881 Объявляет — using namespace UE::Cameras;
888 Вызывает EnsureOutputCameraComponent()
890 Если (!OutputCameraComponent || bPlaybackMode)
892   Завершает вызов без значения
895 Объявляет — bool bGotValidTransform = false;
896 Если (CameraSystemEvaluator)
898   Объявляет — FRootCameraNodeEvaluator* RootNodeEvaluator = CameraSystemEvaluator->GetRootNodeEvaluator();
899   Если (RootNodeEvaluator && RootNodeEvaluator->HasAnyActiveCameraRig())
901     Объявляет — const FCameraSystemEvaluationResult& Result = CameraSystemEvaluator->GetEvaluatedResult();
903     Вызывает OutputCameraComponent->SetWorldTransform(Result.CameraPose.GetTransform())
904     Вызывает OutputCameraComponent->SetFieldOfView(Result.CameraPose.GetEffectiveFieldOfView())
905     Записывает в OutputCameraComponent->CurrentAperture значение Result.CameraPose.GetAperture()
907     Записывает в OutputCameraComponent->Filmback.SensorWidth значение Result.CameraPose.GetSensorWidth()
908     Записывает в OutputCameraComponent->Filmback.SensorHeight значение Result.CameraPose.GetSensorHeight()
909     Записывает в OutputCameraComponent->Filmback.SensorHorizontalOffset значение Result.CameraPose.GetSensorHorizontalOffset()
910     Записывает в OutputCameraComponent->Filmback.SensorVerticalOffset значение Result.CameraPose.GetSensorVerticalOffset()
912     Записывает в OutputCameraComponent->Overscan значение Result.CameraPose.GetOverscan()
913     Записывает в OutputCameraComponent->bConstrainAspectRatio значение Result.CameraPose.GetConstrainAspectRatio()
914     Записывает в OutputCameraComponent->bOverrideAspectRatioAxisConstraint значение Result.CameraPose.GetOverrideAspectRatioAxisConstraint()
915     Записывает в OutputCameraComponent->AspectRatioAxisConstraint значение Result.CameraPose.GetAspectRatioAxisConstraint()
917     Записывает в OutputCameraComponent->FocusSettings.ManualFocusDistance значение Result.CameraPose.GetFocusDistance()
918     Записывает в OutputCameraComponent->FocusSettings.FocusMethod значение ( (Result.CameraPose.GetEnablePhysicalCamera() && Result.CameraPose.GetFocusDistance() > 0.f) ? ECameraFocusMethod::Manual : ECameraFocusMethod::DoNotOverride)
923     Ветка препроцессора — #if UE_VERSION_NEWER_THAN_OR_EQUAL(5,7,0)
924       Записывает в OutputCameraComponent->ExposureMethod значение (Result.CameraPose.GetEnablePhysicalCamera() ? ECameraExposureMethod::Enabled : ECameraExposureMethod::DoNotOverride)
927     Записывает в OutputCameraComponent->ProjectionMode значение Result.CameraPose.GetProjectionMode()
928     Записывает в OutputCameraComponent->OrthoWidth значение Result.CameraPose.GetOrthographicWidth()
930     Записывает в OutputCameraComponent->PostProcessSettings значение Result.PostProcessSettings.Get()
931     Записывает в OutputCameraComponent->PostProcessBlendWeight значение 1.f
933     Если (Result.CameraPose.GetEnableFirstPerson())
935       Объявляет — const float FirstPersonFieldOfView = Result.CameraPose.GetFirstPersonFieldOfView();
936       Объявляет — const float FirstPersonScale = Result.CameraPose.GetFirstPersonScale();
938       Записывает в OutputCameraComponent->bEnableFirstPersonFieldOfView значение (FirstPersonFieldOfView > 0.f)
939       Записывает в OutputCameraComponent->bEnableFirstPersonScale значение (FirstPersonScale > 0.f)
940       Записывает в OutputCameraComponent->FirstPersonFieldOfView значение ( FirstPersonFieldOfView > 0.f ? FirstPersonFieldOfView : OutputCameraComponent->FieldOfView)
942       Записывает в OutputCameraComponent->FirstPersonScale значение ( FirstPersonScale > 0.f ? FirstPersonScale : 1.f)
945     Иначе
947       Записывает в OutputCameraComponent->bEnableFirstPersonFieldOfView значение false
948       Записывает в OutputCameraComponent->bEnableFirstPersonScale значение false
949       Записывает в OutputCameraComponent->FirstPersonFieldOfView значение OutputCameraComponent->FieldOfView
950       Записывает в OutputCameraComponent->FirstPersonScale значение 1.f
953     Записывает в bGotValidTransform значение true
957 Если (!bGotValidTransform)
959   Вызывает OutputCameraComponent->SetRelativeTransform(FTransform())
```

<a id="sym-105218"></a>

## UGameplayCameraComponentBase::UpdateCameraSpriteComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 965 · function

```
void UGameplayCameraComponentBase::UpdateCameraSpriteComponent()
```

AST · строки 965–983

```
967 Если (SpriteComponent)
969   Если (OutputCameraComponent)
971     Объявляет — const FVector3d RootLocation = GetComponentLocation();
972     Объявляет — const FVector3d OutputLocation = OutputCameraComponent->GetComponentLocation();
973     Объявляет — const double RootToOutputDistance = FVector3d::Distance(RootLocation, OutputLocation);
975     Объявляет — const bool bShouldBeVisible = (RootToOutputDistance > EditorSpriteHiddenWhenOutputCameraWithinDistance);
976     Вызывает SpriteComponent->SetIsTemporarilyHiddenInEditor(!bShouldBeVisible)
978   Иначе
980     Вызывает SpriteComponent->SetIsTemporarilyHiddenInEditor(false)
```

<a id="sym-105219"></a>

## UGameplayCameraComponentBase::OnUpdateTransform

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 987 · function

```
void UGameplayCameraComponentBase::OnUpdateTransform(EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

AST · строки 987–1004

```
989 Вызывает Super::OnUpdateTransform(UpdateTransformFlags, Teleport)
991 Если (EvaluationContext && Teleport != ETeleportType::None)
993   Записывает в bIsCameraCutNextFrame значение true
996 Ветка препроцессора — #if WITH_EDITOR
998   Если (bIsEditorWorld && EvaluationContext)
1000     Вызывает UpdateEvaluationContext(false)
```

<a id="sym-105220"></a>

## UGameplayCameraComponentBase::AutoManageEditorPreviewEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 1008 · function

```
void UGameplayCameraComponentBase::AutoManageEditorPreviewEvaluator()
```

AST · строки 1008–1038

```
1010 Объявляет — using namespace UE::Cameras;
1012 Если (!bIsEditorWorld)
1014   Завершает вызов без значения
1017 Объявляет — const bool bCanRun = CanRunCameraSystem();
1018 Если (bCanRun && !(CameraSystemEvaluator && EvaluationContext))
1022   Вызывает EnsureEvaluationContext(nullptr)
1023   Вызывает EnsureCameraSystemHostIfNeeded()
1025   Если (ensure(EvaluationContext))
1027     Вызывает EvaluationContext->SetEditorPreviewCameraRigIndex(EditorPreviewCameraRigIndex)
1032 Иначе
1032   Если (!bCanRun && (CameraSystemEvaluator || EvaluationContext))
1035     Вызывает DestroyCameraSystemHost()
1036     Вызывает DestroyEvaluationContext()
```

<a id="sym-105221"></a>

## UGameplayCameraComponentBase::OnEditorPreviewCameraRigIndexChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 1040 · function

```
void UGameplayCameraComponentBase::OnEditorPreviewCameraRigIndexChanged()
```

AST · строки 1040–1050

```
1042 Если (bIsEditorWorld)
1044   Объявляет — const bool bCanRun = CanRunCameraSystem();
1045   Если (bCanRun && CameraSystemEvaluator && EvaluationContext)
1047     Вызывает EvaluationContext->SetEditorPreviewCameraRigIndex(EditorPreviewCameraRigIndex)
```

<a id="sym-105222"></a>

## UGameplayCameraComponentBase::GetEditorPreviewInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 1052 · function

```
bool UGameplayCameraComponentBase::GetEditorPreviewInfo(float DeltaTime,FMinimalViewInfo & ViewOut)
```

AST · строки 1052–1060

```
1054 Если (OutputCameraComponent)
1056   Вызывает OutputCameraComponent->GetEditorPreviewInfo(DeltaTime, ViewOut)
1057   Возвращает true
1059 Возвращает false
```

<a id="sym-105223"></a>

## UGameplayCameraComponentBase::OnDrawVisualizationHUD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 1062 · function

```
void UGameplayCameraComponentBase::OnDrawVisualizationHUD(const FViewport * Viewport,const FSceneView * SceneView,FCanvas * Canvas) const
```

AST · строки 1062–1087

```
1064 Объявляет — using namespace UE::Cameras;
1066 Объявляет — const bool bCanRun = CanRunCameraSystem();
1067 Объявляет — const bool bHasShowFlag = SceneView->Family->EngineShowFlags.GetSingleFlag(CustomShowFlag);
1068 Если (bCanRun && bHasShowFlag && CameraSystemEvaluator && EvaluationContext)
1070   Объявляет — const AActor* OwnerActor = GetOwner();
1072   Ветка препроцессора — #if UE_VERSION_NEWER_THAN_OR_EQUAL(5,6,0)
1073     Объявляет — const AActor* ViewActor = SceneView->ViewActor.Get();
1074     Ветка препроцессора — #else
1075       Объявляет — const AActor* ViewActor = SceneView->ViewActor;
1077   Объявляет — const bool bIsLockedToCamera = (ViewActor == OwnerActor);
1079   Объявляет — FCameraSystemEditorPreviewParams Params;
1080   Записывает в Params.Canvas значение Canvas
1081   Записывает в Params.SceneView значение SceneView
1082   Записывает в Params.bIsLockedToCamera значение bIsLockedToCamera
1083   Записывает в Params.bDrawWorldDebug значение false
1085   Вызывает CameraSystemEvaluator->DrawEditorPreview(Params)
```

<a id="sym-105224"></a>

## UGameplayCameraComponentBase::PostEditChangeProperty

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 1089 · function

```
void UGameplayCameraComponentBase::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1089–1104

```
1091 Объявляет — using namespace UE::Cameras;
1093 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
1095 Объявляет — const FName MemberPropertyName = PropertyChangedEvent.GetMemberPropertyName();
1096 Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UGameplayCameraComponentBase, bRunInEditor))
1098   Вызывает AutoManageEditorPreviewEvaluator()
1100 Иначе
1100   Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UGameplayCameraComponentBase, EditorPreviewCameraRigIndex))
1102     Вызывает OnEditorPreviewCameraRigIndexChanged()
```

<a id="sym-105225"></a>

## UE::Cameras::UE_DEFINE_CAMERA_EVALUATION_CONTEXT

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraComponentBase.cpp, строка 1111 · function

```
UE::Cameras::UE_DEFINE_CAMERA_EVALUATION_CONTEXT(FGameplayCameraComponentEvaluationContext)
```

Границы Ctags · строки 1111–1130

```
1117 Объявляет — FCameraSystemEvaluator* ActiveEvaluator = GetPrivateCameraSystemEvaluator();
1118 Если (ActiveEvaluator && ActiveEvaluator->GetRole() == ECameraSystemEvaluatorRole::EditorPreview)
1120   Если (GCurrentLevelEditingViewportClient && GCurrentLevelEditingViewportClient->Viewport)
1122     Объявляет — FIntPoint ViewportSize = GCurrentLevelEditingViewportClient->Viewport->GetSizeXY();
1123     Записывает в OverrideViewportSize значение ViewportSize
1125   Иначе
1127     Вызывает OverrideViewportSize.Reset()
```

<a id="sym-105226"></a>

## UGameplayCameraParameterSetterComponent::UGameplayCameraParameterSetterComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraParameterSetterComponent.cpp, строка 17 · function

```
UGameplayCameraParameterSetterComponent::UGameplayCameraParameterSetterComponent(const FObjectInitializer & ObjInit)
```

AST · строки 17–20

```
18 Инициализирует — : Super(ObjInit)
19 Пустое тело функции.
```

<a id="sym-105227"></a>

## UGameplayCameraParameterSetterComponent::BeginPlay

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraParameterSetterComponent.cpp, строка 22 · function

```
void UGameplayCameraParameterSetterComponent::BeginPlay()
```

AST · строки 22–31

```
24 Вызывает Super::BeginPlay()
26 Если (AActor* OwnerActor = GetOwner())
28   Вызывает OwnerActor->OnActorBeginOverlap.AddDynamic(this, &UGameplayCameraParameterSetterComponent::OnActorBeginOverlap)
29   Вызывает OwnerActor->OnActorEndOverlap.AddDynamic(this, &UGameplayCameraParameterSetterComponent::OnActorEndOverlap)
```

<a id="sym-105228"></a>

## UGameplayCameraParameterSetterComponent::EndPlay

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraParameterSetterComponent.cpp, строка 33 · function

```
void UGameplayCameraParameterSetterComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 33–42

```
35 Если (AActor* OwnerActor = GetOwner())
37   Вызывает OwnerActor->OnActorBeginOverlap.RemoveAll(this)
38   Вызывает OwnerActor->OnActorEndOverlap.RemoveAll(this)
41 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-105229"></a>

## UGameplayCameraParameterSetterComponent::OnActorBeginOverlap

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraParameterSetterComponent.cpp, строка 44 · function

```
void UGameplayCameraParameterSetterComponent::OnActorBeginOverlap(AActor * OverlappedActor,AActor * OtherActor)
```

Передаёт управление StartParameterSetters без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает StartParameterSetters()
```

<a id="sym-105230"></a>

## UGameplayCameraParameterSetterComponent::OnActorEndOverlap

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraParameterSetterComponent.cpp, строка 49 · function

```
void UGameplayCameraParameterSetterComponent::OnActorEndOverlap(AActor * OverlappedActor,AActor * OtherActor)
```

Передаёт управление StopParameterSetters с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает StopParameterSetters(false)
```

<a id="sym-105231"></a>

## UGameplayCameraParameterSetterComponent::GetParameterSetterService

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraParameterSetterComponent.cpp, строка 54 · function

```
TSharedPtr<UE::Cameras::FCameraParameterSetterService> UGameplayCameraParameterSetterComponent::GetParameterSetterService()
```

AST · строки 54–81

```
56 Объявляет — using namespace UE::Cameras;
59 Объявляет — APlayerController* PlayerController = UGameplayStatics::GetPlayerController(this, 0);
60 Если (!PlayerController)
62   Вызывает UE_LOGF(LogCameraSystem, Error, "Can't set camera parameters: no player controller found!")
63   Возвращает nullptr
66 Объявляет — IGameplayCameraSystemHost* CameraSystemHost = IGameplayCameraSystemHost::FindActiveHost(PlayerController);
67 Если (!CameraSystemHost)
69   Вызывает UE_LOGF(LogCameraSystem, Error, "Can't set camera parameters: no camera system found under the player controller!")
70   Возвращает nullptr
73 Объявляет — TSharedPtr<FCameraSystemEvaluator> SystemEvaluator = CameraSystemHost->GetCameraSystemEvaluator();
74 Если (!SystemEvaluator)
76   Вызывает UE_LOGF(LogCameraSystem, Error, "Can't set camera parameters: no camera system is active!")
77   Возвращает nullptr
80 Возвращает SystemEvaluator->FindEvaluationService<FCameraParameterSetterService>()
```

<a id="sym-105232"></a>

## UGameplayCameraParameterSetterComponent::StartParameterSetters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraParameterSetterComponent.cpp, строка 83 · function

```
void UGameplayCameraParameterSetterComponent::StartParameterSetters()
```

AST с фрагментами · строки 83–145

```
85 Объявляет — using namespace UE::Cameras;
87 Если (!CameraRigReference.GetCameraRig())
89   Завершает вызов без значения
92 Объявляет — TSharedPtr<FCameraParameterSetterService> ParameterSetterService = GetParameterSetterService();
93 Если (!ParameterSetterService)
95   Завершает вызов без значения
98 Объявляет — const UCameraRigAsset* CameraRig = CameraRigReference.GetCameraRig();
99 Объявляет — const FInstancedOverridablePropertyBag& ParameterValues = CameraRigReference.GetParameters();
100 Объявляет — const uint8* ParameterValuesPtr = ParameterValues.GetValue().GetMemory();
102 Перебор — for (const FCameraObjectInterfaceParameterDefinition& ParameterDefinition : CameraRig->GetParameterDefinitions())
104   Если (ParameterDefinition.ParameterType != ECameraObjectInterfaceParameterType::Blendable)
106     Переходит к следующей итерации — continue;
109   Если (!ParameterValues.IsPropertyOverriden(ParameterDefinition.ParameterGuid))
111     Переходит к следующей итерации — continue;
114   Объявляет — const FPropertyBagPropertyDesc* PropertyDesc = ParameterValues.FindPropertyDescByID(ParameterDefinition.ParameterGuid);
115   Если (!PropertyDesc || !PropertyDesc->CachedProperty)
117     Переходит к следующей итерации — continue;
120   Объявляет — FCameraVariableSetterHandle SetterHandle;
121   Объявляет — const void* RawValue = PropertyDesc->CachedProperty->ContainerPtrToValuePtr<void>(ParameterValuesPtr);
123   Выбор ветви — switch (ParameterDefinition.VariableType)
125     Операция — #define UE_CAMERA_VARIABLE_FOR_TYPE(VariableType, VariableName)\ case ECameraVariableType::VariableName:\ {\ TCameraVariableSetter<VariableType> Setter(\ ParameterDefinition.VariableID, *reinterpret_cast<const VariableType*>(RawValue));\ InitializeParameterSetter(Setter);\ SetterHandle = ParameterSetterService->AddCameraVariableSetter(Setter);\ }\ break;
134     Вызывает UE_CAMERA_VARIABLE_FOR_ALL_TYPES()
135     Операция — #undef UE_CAMERA_VARIABLE_FOR_TYPE
136     Ветка default
137       Выходит из ближайшего цикла или switch — break;
140   Если (SetterHandle.IsValid())
142     Вызывает SetterHandles.Add(SetterHandle)
```

<a id="sym-105233"></a>

## UGameplayCameraParameterSetterComponent::InitializeParameterSetter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraParameterSetterComponent.cpp, строка 147 · function

```
void UGameplayCameraParameterSetterComponent::InitializeParameterSetter(UE::Cameras::FCameraVariableSetter & VariableSetter)
```

AST · строки 147–152

```
149 Записывает в VariableSetter.BlendInTime значение BlendInTime
150 Записывает в VariableSetter.BlendOutTime значение BlendOutTime
151 Записывает в VariableSetter.BlendType значение BlendType
```

<a id="sym-105234"></a>

## UGameplayCameraParameterSetterComponent::StopParameterSetters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraParameterSetterComponent.cpp, строка 154 · function

```
void UGameplayCameraParameterSetterComponent::StopParameterSetters(bool bImmediately)
```

AST · строки 154–168

```
156 Объявляет — using namespace UE::Cameras;
158 Объявляет — TSharedPtr<FCameraParameterSetterService> ParameterSetterService = GetParameterSetterService();
159 Если (!ParameterSetterService)
161   Завершает вызов без значения
164 Перебор — for (FCameraVariableSetterHandle Handle : SetterHandles)
166   Вызывает ParameterSetterService->StopCameraVariableSetter(Handle, bImmediately)
```

<a id="sym-105235"></a>

## AGameplayCameraRigActor::AGameplayCameraRigActor

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraRigActor.cpp, строка 15 · function

```
AGameplayCameraRigActor::AGameplayCameraRigActor(const FObjectInitializer & ObjectInit)
```

AST · строки 15–23

```
16 Инициализирует — : Super(ObjectInit)
18 Записывает в CameraRigComponent значение CreateDefaultSubobject<UGameplayCameraRigComponent>(TEXT("CameraRigComponent"))
19 Записывает в RootComponent значение CameraRigComponent
21 Записывает в OutputCameraComponent значение CreateDefaultSubobject<UCineCameraComponent>(TEXT("OutputCameraComponent"), true)
22 Вызывает OutputCameraComponent->SetupAttachment(CameraRigComponent)
```

<a id="sym-105236"></a>

## AGameplayCameraRigActor::GetDefaultAttachComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraRigActor.cpp, строка 25 · function

```
USceneComponent * AGameplayCameraRigActor::GetDefaultAttachComponent() const
```

AST · строки 25–28

```
27 Возвращает CameraRigComponent
```

<a id="sym-105237"></a>

## AGameplayCameraRigActor::GetCameraComponentBase

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraRigActor.cpp, строка 30 · function

```
UGameplayCameraComponentBase * AGameplayCameraRigActor::GetCameraComponentBase() const
```

AST · строки 30–33

```
32 Возвращает CameraRigComponent
```

<a id="sym-105238"></a>

## UGameplayCameraRigComponent::UGameplayCameraRigComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraRigComponent.cpp, строка 19 · function

```
UGameplayCameraRigComponent::UGameplayCameraRigComponent(const FObjectInitializer & ObjectInit)
```

AST · строки 19–22

```
20 Инициализирует — : Super(ObjectInit)
21 Пустое тело функции.
```

<a id="sym-105239"></a>

## UGameplayCameraRigComponent::PreSave

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraRigComponent.cpp, строка 24 · function

```
void UGameplayCameraRigComponent::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 24–39

```
26 Ветка препроцессора — #if WITH_EDITOR
27   Если (!HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
30     Объявляет — const ITargetPlatform* TargetPlatform = ObjectSaveContext.GetTargetPlatform();
31     Если (TargetPlatform && TargetPlatform->RequiresCookedData())
33       Вызывает CameraRigReference.RebuildParametersIfNeeded()
38 Вызывает Super::PreSave(ObjectSaveContext)
```

<a id="sym-105240"></a>

## UGameplayCameraRigComponent::OnRegister

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraRigComponent.cpp, строка 41 · function

```
void UGameplayCameraRigComponent::OnRegister()
```

AST · строки 41–52

```
43 Объявляет — using namespace UE::Cameras;
45 Вызывает Super::OnRegister()
47 Ветка препроцессора — #if WITH_EDITOR
48   Вызывает FGameplayCamerasDelegates::OnCameraRigAssetBuilt().AddUObject(this, &UGameplayCameraRigComponent::OnCameraRigAssetBuilt)
50   Вызывает Super::CreateCameraSpriteComponent(TEXT("/GameplayCameras/Textures/S_GameplayCameraRig.S_GameplayCameraRig"))
```

<a id="sym-105241"></a>

## UGameplayCameraRigComponent::OnUnregister

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraRigComponent.cpp, строка 54 · function

```
void UGameplayCameraRigComponent::OnUnregister()
```

AST · строки 54–63

```
56 Объявляет — using namespace UE::Cameras;
58 Ветка препроцессора — #if WITH_EDITOR
59   Вызывает FGameplayCamerasDelegates::OnCameraRigAssetBuilt().RemoveAll(this)
62 Вызывает Super::OnUnregister()
```

<a id="sym-105242"></a>

## UGameplayCameraRigComponent::OnCreateEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraRigComponent.cpp, строка 65 · function

```
UCameraAsset * UGameplayCameraRigComponent::OnCreateEvaluationContext()
```

AST · строки 65–85

```
67 Ветка препроцессора — #if WITH_EDITOR
68   Вызывает CameraRigReference.RebuildParametersIfNeeded()
71 Если (!GeneratedCameraAsset && CameraRigReference.GetCameraRig())
73   Объявляет — USingleCameraDirector* SingleDirector = NewObject<USingleCameraDirector>(this, TEXT("GeneratedCameraDirector"), RF_Transient);
74   Записывает в SingleDirector->CameraRig значение CameraRigReference.GetCameraRig()
76   Записывает в GeneratedCameraAsset значение NewObject<UCameraAsset>(this, TEXT("GeneratedCameraAsset"), RF_Transient)
77   Вызывает GeneratedCameraAsset->SetCameraDirector(SingleDirector)
79   Вызывает ensure(!bIsBuildingGeneratedCameraAsset)
80   Вызывает BuildGeneratedCamera()
81   Вызывает OnCameraRigAssetBuiltImpl()
84 Возвращает GeneratedCameraAsset
```

<a id="sym-105243"></a>

## UGameplayCameraRigComponent::BuildGeneratedCamera

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraRigComponent.cpp, строка 87 · function

```
void UGameplayCameraRigComponent::BuildGeneratedCamera()
```

AST · строки 87–111

```
89 Объявляет — using namespace UE::Cameras;
91 Если (GeneratedCameraAsset)
93   Объявляет — TGuardValue<bool> ReentrancyGuard(bIsBuildingGeneratedCameraAsset, true);
98   Объявляет — const bool bBuildReferencedAssets = false;
100   Объявляет — FCameraBuildLog BuildLog;
101   Вызывает BuildLog.SetForwardMessagesToLogging(true)
107   Объявляет — FCameraBuildContext BuildContext(BuildLog, ECameraBuildReason::Cooking);
108   Объявляет — FCameraAssetBuilder Builder(BuildContext);
109   Вызывает Builder.BuildCamera(GeneratedCameraAsset, bBuildReferencedAssets)
```

<a id="sym-105244"></a>

## UGameplayCameraRigComponent::OnCameraRigAssetBuiltImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraRigComponent.cpp, строка 113 · function

```
void UGameplayCameraRigComponent::OnCameraRigAssetBuiltImpl()
```

AST · строки 113–129

```
115 Объявляет — using namespace UE::Cameras;
117 Вызывает CameraRigReference.RebuildParametersIfNeeded()
119 Если (HasEvaluationContext())
121   Ветка препроцессора — #if WITH_EDITOR
122     Объявляет — const UCameraRigAsset* CameraRigAsset = CameraRigReference.GetCameraRig();
123     Объявляет — const FCameraObjectAllocationInfo& AllocationInfo = CameraRigAsset->AllocationInfo;
124     Вызывает ReinitializeEvaluationContext(AllocationInfo.VariableTableInfo, AllocationInfo.ContextDataTableInfo)
127   Вызывает UpdateEvaluationContext(true)
```

<a id="sym-105245"></a>

## UGameplayCameraRigComponent::OnUpdateEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraRigComponent.cpp, строка 131 · function

```
void UGameplayCameraRigComponent::OnUpdateEvaluationContext(bool bForceApplyParameterOverrides)
```

AST с фрагментами · строки 131–149

```
133 Объявляет — using namespace UE::Cameras;
135 Объявляет — FCameraNodeEvaluationResult& InitialResult = GetEvaluationContext()->GetInitialResult();
137 Если (bForceApplyParameterOverrides)
139   Вызывает CameraRigReference.ApplyParameterOverrides(InitialResult, false)
141 Ветка препроцессора — #if UE_VERSION_OLDER_THAN(5,7,0)
144   Операция — else { ApplyChangedParameterOverrides(); }
```

<a id="sym-105246"></a>

## UGameplayCameraRigComponent::NotifyChangeCameraRigReference

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraRigComponent.cpp, строка 151 · function

```
void UGameplayCameraRigComponent::NotifyChangeCameraRigReference()
```

Передаёт управление ApplyChangedParameterOverrides без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 151–158

```
157 Вызывает ApplyChangedParameterOverrides()
```

<a id="sym-105247"></a>

## UGameplayCameraRigComponent::ApplyChangedParameterOverrides

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraRigComponent.cpp, строка 160 · function

```
void UGameplayCameraRigComponent::ApplyChangedParameterOverrides()
```

AST · строки 160–183

```
162 Объявляет — using namespace UE::Cameras;
164 Объявляет — const UCameraRigAsset* CameraRigAsset = CameraRigReference.GetCameraRig();
165 Если (CameraRigAsset && HasEvaluationContext())
167   Объявляет — FCameraNodeEvaluationResult& InitialResult = GetEvaluationContext()->GetInitialResult();
169   Объявляет — TArray<FGuid> ChangedParameterGuids;
170   Объявляет — FCameraObjectInterfaceParameterOverrideHelper Helper(InitialResult);
171   Вызывает GetChangedParameterOverrides(CameraRigReference.GetParameters(), CachedParameterOverrides, ChangedParameterGuids)
172   Вызывает Helper.ApplyFilteredParameters( CameraRigAsset, CameraRigAsset->GetParameterDefinitions(), CameraRigReference.GetParameters(), [ChangedParameterGuids](const FCameraObjectInterfaceParameterDefinition& Definition) -> bool { return ChangedParameterGuids.Contains(Definition.ParameterGuid); })
181   Записывает в CachedParameterOverrides значение CameraRigReference.GetParameters()
```

<a id="sym-105248"></a>

## UGameplayCameraRigComponent::ApplyChangedParameterOverrides::__anon7d38eab70102

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraRigComponent.cpp, строка 177 · function

```
bool UGameplayCameraRigComponent::ApplyChangedParameterOverrides::__anon7d38eab70102(const FCameraObjectInterfaceParameterDefinition& Definition)
```

Лямбда AST · строки 177–179

```
176 Захват лямбды — [ChangedParameterGuids]
178 Возвращает ChangedParameterGuids.Contains(Definition.ParameterGuid)
```

<a id="sym-105249"></a>

## UGameplayCameraRigComponent::OnCameraRigAssetBuilt

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraRigComponent.cpp, строка 187 · function

```
void UGameplayCameraRigComponent::OnCameraRigAssetBuilt(const UCameraRigAsset * InCameraRigAsset)
```

AST · строки 187–201

```
189 Объявляет — using namespace UE::Cameras;
191 Если (InCameraRigAsset != CameraRigReference.GetCameraRig() || bIsBuildingGeneratedCameraAsset)
193   Завершает вызов без значения
198 Вызывает BuildGeneratedCamera()
200 Вызывает OnCameraRigAssetBuiltImpl()
```

<a id="sym-105250"></a>

## UGameplayCameraRigComponent::PostEditChangeProperty

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraRigComponent.cpp, строка 203 · function

```
void UGameplayCameraRigComponent::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 203–227

```
205 Объявляет — using namespace UE::Cameras;
207 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
209 Объявляет — const FName MemberPropertyName = PropertyChangedEvent.GetMemberPropertyName();
210 Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UGameplayCameraRigComponent, CameraRigReference))
212   Если (HasEvaluationContext())
214     Если (PropertyChangedEvent.GetPropertyName() == TEXT("CameraRig"))
217       Записывает в GeneratedCameraAsset значение nullptr
218       Вызывает RecreateEditorWorldEvaluationContext()
220     Иначе
223       Вызывает UpdateEvaluationContext(true)
```

<a id="sym-105251"></a>

## AGameplayCameraSystemActor::AGameplayCameraSystemActor

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraSystemActor.cpp, строка 11 · function

```
AGameplayCameraSystemActor::AGameplayCameraSystemActor(const FObjectInitializer & ObjectInit)
```

AST · строки 11–16

```
12 Инициализирует — : Super(ObjectInit)
14 Записывает в CameraSystemComponent значение CreateDefaultSubobject<UGameplayCameraSystemComponent>(TEXT("CameraSystemComponent"))
15 Записывает в RootComponent значение CameraSystemComponent
```

<a id="sym-105252"></a>

## AGameplayCameraSystemActor::CalcCamera

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraSystemActor.cpp, строка 18 · function

```
void AGameplayCameraSystemActor::CalcCamera(float DeltaTime,struct FMinimalViewInfo & OutResult)
```

Передаёт управление CameraSystemComponent->GetCameraView с аргументами DeltaTime, OutResult. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает CameraSystemComponent->GetCameraView(DeltaTime, OutResult)
```

<a id="sym-105253"></a>

## UGameplayCameraSystemComponent::UGameplayCameraSystemComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraSystemComponent.cpp, строка 23 · function

```
UGameplayCameraSystemComponent::UGameplayCameraSystemComponent(const FObjectInitializer & ObjectInit)
```

AST · строки 23–26

```
24 Инициализирует — : Super(ObjectInit)
25 Пустое тело функции.
```

<a id="sym-105254"></a>

## UGameplayCameraSystemComponent::GetCameraView

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraSystemComponent.cpp, строка 28 · function

```
void UGameplayCameraSystemComponent::GetCameraView(float DeltaTime,FMinimalViewInfo & DesiredView)
```

AST · строки 28–48

```
30 Объявляет — using namespace UE::Cameras;
32 Если (CameraSystemEvaluator.IsValid())
34   Объявляет — FCameraSystemEvaluationParams UpdateParams;
35   Записывает в UpdateParams.DeltaTime значение DeltaTime
36   Вызывает CameraSystemEvaluator->Update(UpdateParams)
38   Вызывает CameraSystemEvaluator->GetEvaluatedCameraView(DesiredView)
40   Если (bSetPlayerControllerRotation)
42     Если (APlayerController* PlayerController = WeakPlayerController.Get())
44       Вызывает PlayerController->SetControlRotation(CameraSystemEvaluator->GetEvaluatedResult().CameraPose.GetRotation())
```

<a id="sym-105255"></a>

## UGameplayCameraSystemComponent::OnRegister

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraSystemComponent.cpp, строка 50 · function

```
void UGameplayCameraSystemComponent::OnRegister()
```

AST · строки 50–59

```
52 Объявляет — using namespace UE::Cameras;
54 Вызывает Super::OnRegister()
56 Ветка препроцессора — #if WITH_EDITOR
57   Вызывает CreateCameraSystemSpriteComponent()
```

<a id="sym-105256"></a>

## UGameplayCameraSystemComponent::CreateCameraSystemSpriteComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraSystemComponent.cpp, строка 63 · function

```
void UGameplayCameraSystemComponent::CreateCameraSystemSpriteComponent()
```

AST · строки 63–85

```
65 Объявляет — UTexture2D* EditorSpriteTexture = nullptr;
67 Объявляет — FCookLoadScope EditorOnlyScope(ECookLoadType::EditorOnly);
68 Записывает в EditorSpriteTexture значение LoadObject<UTexture2D>( nullptr, TEXT("/GameplayCameras/Textures/S_GameplayCameraSystem.S_GameplayCameraSystem"))
73 Если (EditorSpriteTexture)
75   Записывает в bVisualizeComponent значение true
76   Вызывает CreateSpriteComponent(EditorSpriteTexture)
79 Если (SpriteComponent)
81   Записывает в SpriteComponent->SpriteInfo.Category значение TEXT("Cameras")
82   Записывает в SpriteComponent->SpriteInfo.DisplayName значение NSLOCTEXT("SpriteCategory", "Cameras", "Cameras")
83   Вызывает SpriteComponent->SetRelativeScale3D(FVector3d(EditorSpriteTextureScale))
```

<a id="sym-105257"></a>

## UGameplayCameraSystemComponent::ActivateCameraSystemForPlayerIndex

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraSystemComponent.cpp, строка 90 · function

```
void UGameplayCameraSystemComponent::ActivateCameraSystemForPlayerIndex(int32 PlayerIndex)
```

AST · строки 90–102

```
92 Объявляет — APlayerController* PlayerController = UGameplayStatics::GetPlayerController(this, PlayerIndex);
93 Если (!PlayerController)
95   Вызывает FFrame::KismetExecutionMessage( TEXT("Can't activate gameplay camera system: no player controller found!"), ELogVerbosity::Error)
98   Завершает вызов без значения
101 Вызывает ActivateCameraSystemForPlayerController(PlayerController)
```

<a id="sym-105258"></a>

## UGameplayCameraSystemComponent::ActivateCameraSystemForPlayerController

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraSystemComponent.cpp, строка 104 · function

```
void UGameplayCameraSystemComponent::ActivateCameraSystemForPlayerController(APlayerController * PlayerController)
```

AST · строки 104–140

```
106 Объявляет — using namespace UE::Cameras;
108 Если (!PlayerController)
110   Вызывает FFrame::KismetExecutionMessage( TEXT("Can't activate gameplay camera system: invalid player controller given!"), ELogVerbosity::Error)
113   Завершает вызов без значения
116 Если (APlayerController* ActivePlayerController = WeakPlayerController.Get())
118   Если (ActivePlayerController != PlayerController)
120     Вызывает DeactivateCameraSystem()
124 Вызывает EnsureCameraSystemInitialized()
126 Объявляет — AActor* OwningActor = GetOwner();
127 Если (!OwningActor)
129   Вызывает FFrame::KismetExecutionMessage( TEXT("Can't activate gameplay camera system: no owning actor found!"), ELogVerbosity::Error)
132   Завершает вызов без значения
135 Вызывает PlayerController->SetViewTarget(OwningActor)
136 Записывает в WeakPlayerController значение PlayerController
139 Вызывает Activate()
```

<a id="sym-105259"></a>

## UGameplayCameraSystemComponent::IsCameraSystemActiveForPlayController

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraSystemComponent.cpp, строка 142 · function

```
bool UGameplayCameraSystemComponent::IsCameraSystemActiveForPlayController(APlayerController * PlayerController) const
```

AST · строки 142–167

```
144 Объявляет — APlayerController* ActivatedPlayerController = WeakPlayerController.Get();
145 Если (!ActivatedPlayerController || ActivatedPlayerController != PlayerController)
147   Возвращает false
150 Объявляет — AActor* OwningActor = GetOwner();
151 Если (!OwningActor)
153   Возвращает false
156 Если (!HasCameraSystem())
158   Возвращает false
161 Если (!ActivatedPlayerController->PlayerCameraManager)
163   Возвращает false
166 Возвращает ActivatedPlayerController->PlayerCameraManager->GetViewTarget() == OwningActor
```

<a id="sym-105260"></a>

## UGameplayCameraSystemComponent::DeactivateCameraSystem

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraSystemComponent.cpp, строка 169 · function

```
void UGameplayCameraSystemComponent::DeactivateCameraSystem(AActor * NextViewTarget)
```

AST · строки 169–179

```
171 Объявляет — APlayerController* PlayerController = WeakPlayerController.Get();
172 Если (!PlayerController)
174   Завершает вызов без значения
177 Вызывает PlayerController->SetViewTarget(NextViewTarget)
178 Вызывает WeakPlayerController.Reset()
```

<a id="sym-105261"></a>

## UGameplayCameraSystemComponent::BeginPlay

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraSystemComponent.cpp, строка 181 · function

```
void UGameplayCameraSystemComponent::BeginPlay()
```

AST · строки 181–190

```
183 Вызывает Super::BeginPlay()
185 Если (IsActive() && AutoActivateForPlayer != EAutoReceiveInput::Disabled && GetNetMode() != NM_DedicatedServer)
187   Объявляет — const int32 PlayerIndex = AutoActivateForPlayer.GetIntValue() - 1;
188   Вызывает ActivateCameraSystemForPlayerIndex(PlayerIndex)
```

<a id="sym-105262"></a>

## UGameplayCameraSystemComponent::EndPlay

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraSystemComponent.cpp, строка 192 · function

```
void UGameplayCameraSystemComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 192–197

```
194 Вызывает DeactivateCameraSystem()
196 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-105263"></a>

## UGameplayCameraSystemComponent::StartGlobalCameraModifierRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraSystemComponent.cpp, строка 199 · function

```
FCameraRigInstanceID UGameplayCameraSystemComponent::StartGlobalCameraModifierRig(const UCameraRigAsset * CameraRig,int32 OrderKey)
```

AST · строки 199–210

```
201 Объявляет — using namespace UE::Cameras;
203 Если (CameraSystemEvaluator)
205   Объявляет — TSharedPtr<FCameraModifierService> CameraModifierService = CameraSystemEvaluator->FindEvaluationService<FCameraModifierService>();
206   Возвращает CameraModifierService->StartCameraModifierRig(CameraRig, ECameraRigLayer::Global, OrderKey)
209 Возвращает FCameraRigInstanceID()
```

<a id="sym-105264"></a>

## UGameplayCameraSystemComponent::StartVisualCameraModifierRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraSystemComponent.cpp, строка 212 · function

```
FCameraRigInstanceID UGameplayCameraSystemComponent::StartVisualCameraModifierRig(const UCameraRigAsset * CameraRig,int32 OrderKey)
```

AST · строки 212–223

```
214 Объявляет — using namespace UE::Cameras;
216 Если (CameraSystemEvaluator)
218   Объявляет — TSharedPtr<FCameraModifierService> CameraModifierService = CameraSystemEvaluator->FindEvaluationService<FCameraModifierService>();
219   Возвращает CameraModifierService->StartCameraModifierRig(CameraRig, ECameraRigLayer::Visual)
222 Возвращает FCameraRigInstanceID()
```

<a id="sym-105265"></a>

## UGameplayCameraSystemComponent::StopCameraModifierRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCameraSystemComponent.cpp, строка 225 · function

```
void UGameplayCameraSystemComponent::StopCameraModifierRig(FCameraRigInstanceID InstanceID,bool bImmediately)
```

AST · строки 225–234

```
227 Объявляет — using namespace UE::Cameras;
229 Если (CameraSystemEvaluator)
231   Объявляет — TSharedPtr<FCameraModifierService> CameraModifierService = CameraSystemEvaluator->FindEvaluationService<FCameraModifierService>();
232   Вызывает CameraModifierService->StopCameraModifierRig(InstanceID, bImmediately)
```

<a id="sym-105266"></a>

## AGameplayCamerasPlayerCameraManager::AGameplayCamerasPlayerCameraManager

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCamerasPlayerCameraManager.cpp, строка 28 · function

```
AGameplayCamerasPlayerCameraManager::AGameplayCamerasPlayerCameraManager(const FObjectInitializer & ObjectInitializer)
```

AST · строки 28–31

```
29 Инициализирует — : Super(ObjectInitializer)
30 Пустое тело функции.
```

<a id="sym-105267"></a>

## AGameplayCamerasPlayerCameraManager::BeginDestroy

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCamerasPlayerCameraManager.cpp, строка 33 · function

```
void AGameplayCamerasPlayerCameraManager::BeginDestroy()
```

AST · строки 33–38

```
35 Вызывает DestroyCameraSystem()
37 Вызывает Super::BeginDestroy()
```

<a id="sym-105268"></a>

## AGameplayCamerasPlayerCameraManager::AddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCamerasPlayerCameraManager.cpp, строка 40 · function

```
void AGameplayCamerasPlayerCameraManager::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 40–46

```
42 Вызывает Super::AddReferencedObjects(InThis, Collector)
44 Объявляет — AGameplayCamerasPlayerCameraManager* This = CastChecked<AGameplayCamerasPlayerCameraManager>(InThis);
45 Вызывает This->IGameplayCameraSystemHost::OnAddReferencedObjects(Collector)
```

<a id="sym-105269"></a>

## AGameplayCamerasPlayerCameraManager::StealPlayerController

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCamerasPlayerCameraManager.cpp, строка 48 · function

```
void AGameplayCamerasPlayerCameraManager::StealPlayerController(APlayerController * PlayerController)
```

AST · строки 48–64

```
50 Объявляет — using namespace UE::Cameras;
52 Если (!ensure(PlayerController->PlayerCameraManager != this))
54   Завершает вызов без значения
57 Записывает в OriginalCameraManager значение PlayerController->PlayerCameraManager
58 Объявляет — AActor* OriginalViewTarget = OriginalCameraManager->GetViewTarget();
60 Записывает в PlayerController->PlayerCameraManager значение this
61 Вызывает InitializeFor(PlayerController)
63 Вызывает SetViewTarget(OriginalViewTarget)
```

<a id="sym-105270"></a>

## AGameplayCamerasPlayerCameraManager::ReleasePlayerController

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCamerasPlayerCameraManager.cpp, строка 66 · function

```
void AGameplayCamerasPlayerCameraManager::ReleasePlayerController()
```

AST · строки 66–82

```
68 Если (!ensure(PCOwner && PCOwner->PlayerCameraManager == this))
70   Завершает вызов без значения
73 Записывает в PCOwner->PlayerCameraManager значение OriginalCameraManager
75 Записывает в ViewTarget.Target значение nullptr
77 Записывает в OriginalCameraManager значение nullptr
79 Вызывает DestroyCameraSystem()
81 Записывает в PCOwner значение nullptr
```

<a id="sym-105271"></a>

## AGameplayCamerasPlayerCameraManager::ActivateGameplayCamera

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCamerasPlayerCameraManager.cpp, строка 84 · function

```
void AGameplayCamerasPlayerCameraManager::ActivateGameplayCamera(UGameplayCameraComponentBase * GameplayCamera,EGameplayCameraComponentActivationMode ActivationMode)
```

AST · строки 84–170

```
86 Объявляет — using namespace UE::Cameras;
88 Если (!GameplayCamera)
90   Вызывает UE_LOGF(LogCameraSystem, Error, "Can't activate a null Gameplay Camera!")
91   Завершает вызов без значения
94 Если (GameplayCamera->bRunStandaloneCameraSystem)
96   Вызывает UE_LOGF(LogCameraSystem, Error, "Can't activate Gameplay Camera '%ls.%ls': it is set to run in 'standalone' mode. Please disable 'Run Standalone Camera System' on it.", *GetNameSafe(GameplayCamera->GetOwner()), *GetNameSafe(GameplayCamera))
99   Завершает вызов без значения
103 Объявляет — FCameraEvaluationContextStack& ContextStack = CameraSystemEvaluator->GetEvaluationContextStack();
104 Объявляет — TSharedPtr<FCameraEvaluationContext> GameplayCameraContext = ContextStack.FindContextByOwner(GameplayCamera);
105 Объявляет — const bool bFoundExistingContext = GameplayCameraContext.IsValid();
106 Если (!GameplayCameraContext)
109   Объявляет — APlayerController* PlayerController = GetOwningPlayerController();
110   Вызывает GameplayCamera->ActivateCameraForPlayerController(PlayerController, false)
111   Записывает в GameplayCameraContext значение GameplayCamera->GetEvaluationContext()
113 Если (!GameplayCameraContext.IsValid())
115   Вызывает UE_LOGF(LogCameraSystem, Error, "Can't activate Gameplay Camera '%ls.%ls': can't create an evaluation context!", *GetNameSafe(GameplayCamera->GetOwner()), *GetNameSafe(GameplayCamera))
118   Завершает вызов без значения
120 Если (GameplayCameraContext->IsActive())
122   Вызывает UE_LOGF(LogCameraSystem, Error, "Can't activate Gameplay Camera '%ls.%ls': its evaluation context is already active!", *GetNameSafe(GameplayCamera->GetOwner()), *GetNameSafe(GameplayCamera))
125   Завершает вызов без значения
128 Выбор ветви — switch (ActivationMode)
130   Ветка EGameplayCameraComponentActivationMode::Push
134     Вызывает ContextStack.PushContext(GameplayCameraContext.ToSharedRef())
136     Выходит из ближайшего цикла или switch — break;
137   Ветка EGameplayCameraComponentActivationMode::InsertOrPush
142     Если (TSharedPtr<FCameraEvaluationContext> ActiveContext = ContextStack.GetActiveContext())
144       Если (bFoundExistingContext)
146         Вызывает ContextStack.RemoveContext(GameplayCameraContext.ToSharedRef())
149       Объявляет — const bool bSuccess = ActiveContext->AddChildContext(GameplayCameraContext.ToSharedRef());
150       Если (!bSuccess)
152         Объявляет — UObject* ActiveContextOwner = ActiveContext->GetOwner();
153         Вызывает UE_LOGF(LogCameraSystem, Error, "Couldn't insert camera director for '%ls.%ls' inside camera director for '%ls'. " "Activation failed.", *GetNameSafe(GameplayCamera->GetOwner()), *GetNameSafe(GameplayCamera), *GetNameSafe(ActiveContextOwner))
160     Иначе
162       Вызывает ContextStack.PushContext(GameplayCameraContext.ToSharedRef())
165     Выходит из ближайшего цикла или switch — break;
166   Ветка default
167     Вызывает ensureMsgf(false, TEXT("Unknown activation mode: %s"), *UEnum::GetValueAsString(ActivationMode))
168     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-105272"></a>

## AGameplayCamerasPlayerCameraManager::DeactivateGameplayCamera

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCamerasPlayerCameraManager.cpp, строка 172 · function

```
void AGameplayCamerasPlayerCameraManager::DeactivateGameplayCamera(UGameplayCameraComponentBase * GameplayCamera,bool bDeactivateAllCameraRigs)
```

AST · строки 172–188

```
174 Объявляет — using namespace UE::Cameras;
176 Объявляет — FCameraEvaluationContextStack& ContextStack = CameraSystemEvaluator->GetEvaluationContextStack();
177 Объявляет — TSharedPtr<FCameraEvaluationContext> ExistingContext = ContextStack.FindContextByOwner(GameplayCamera);
178 Если (ExistingContext)
180   Если (bDeactivateAllCameraRigs)
182     Объявляет — FRootCameraNodeEvaluator* RootEvaluator = CameraSystemEvaluator->GetRootNodeEvaluator();
183     Вызывает RootEvaluator->DeactivateAllCameraRigs(ExistingContext, true)
186   Вызывает ContextStack.RemoveContext(ExistingContext.ToSharedRef())
```

<a id="sym-105273"></a>

## AGameplayCamerasPlayerCameraManager::ActivatePersistentBaseCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCamerasPlayerCameraManager.cpp, строка 190 · function

```
FCameraRigInstanceID AGameplayCamerasPlayerCameraManager::ActivatePersistentBaseCameraRig(UCameraRigAsset * CameraRig)
```

AST · строки 190–194

```
192 Вызывает EnsureNullContext()
193 Возвращает IGameplayCameraSystemHost::ActivateCameraRig(CameraRig, NullContext, ECameraRigLayer::Base)
```

<a id="sym-105274"></a>

## AGameplayCamerasPlayerCameraManager::ActivatePersistentGlobalCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCamerasPlayerCameraManager.cpp, строка 196 · function

```
FCameraRigInstanceID AGameplayCamerasPlayerCameraManager::ActivatePersistentGlobalCameraRig(UCameraRigAsset * CameraRig)
```

AST · строки 196–200

```
198 Вызывает EnsureNullContext()
199 Возвращает IGameplayCameraSystemHost::ActivateCameraRig(CameraRig, NullContext, ECameraRigLayer::Global)
```

<a id="sym-105275"></a>

## AGameplayCamerasPlayerCameraManager::ActivatePersistentVisualCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCamerasPlayerCameraManager.cpp, строка 202 · function

```
FCameraRigInstanceID AGameplayCamerasPlayerCameraManager::ActivatePersistentVisualCameraRig(UCameraRigAsset * CameraRig)
```

AST · строки 202–206

```
204 Вызывает EnsureNullContext()
205 Возвращает IGameplayCameraSystemHost::ActivateCameraRig(CameraRig, NullContext, ECameraRigLayer::Visual)
```

<a id="sym-105276"></a>

## AGameplayCamerasPlayerCameraManager::DeactivateCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCamerasPlayerCameraManager.cpp, строка 208 · function

```
void AGameplayCamerasPlayerCameraManager::DeactivateCameraRig(FCameraRigInstanceID InstanceID,bool bImmediately)
```

AST · строки 208–212

```
210 Вызывает EnsureNullContext()
211 Вызывает IGameplayCameraSystemHost::DeactivateCameraRig(InstanceID, bImmediately)
```

<a id="sym-105277"></a>

## AGameplayCamerasPlayerCameraManager::StartGlobalCameraModifierRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCamerasPlayerCameraManager.cpp, строка 214 · function

```
FCameraRigInstanceID AGameplayCamerasPlayerCameraManager::StartGlobalCameraModifierRig(const UCameraRigAsset * CameraRig,int32 OrderKey)
```

AST · строки 214–218

```
216 Вызывает EnsureNullContext()
217 Возвращает IGameplayCameraSystemHost::StartCameraModifierRig(CameraRig, NullContext, ECameraRigLayer::Global, OrderKey)
```

<a id="sym-105278"></a>

## AGameplayCamerasPlayerCameraManager::StartVisualCameraModifierRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCamerasPlayerCameraManager.cpp, строка 220 · function

```
FCameraRigInstanceID AGameplayCamerasPlayerCameraManager::StartVisualCameraModifierRig(const UCameraRigAsset * CameraRig,int32 OrderKey)
```

AST · строки 220–224

```
222 Вызывает EnsureNullContext()
223 Возвращает IGameplayCameraSystemHost::StartCameraModifierRig(CameraRig, NullContext, ECameraRigLayer::Visual, OrderKey)
```

<a id="sym-105279"></a>

## AGameplayCamerasPlayerCameraManager::StopCameraModifierRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCamerasPlayerCameraManager.cpp, строка 226 · function

```
void AGameplayCamerasPlayerCameraManager::StopCameraModifierRig(FCameraRigInstanceID InstanceID,bool bImmediately)
```

Передаёт управление IGameplayCameraSystemHost::StopCameraModifierRig с аргументами InstanceID, bImmediately. Сам вызов записан как отдельная инструкция.

AST · строки 226–229

```
228 Вызывает IGameplayCameraSystemHost::StopCameraModifierRig(InstanceID, bImmediately)
```

<a id="sym-105280"></a>

## AGameplayCamerasPlayerCameraManager::StartCameraShakeAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCamerasPlayerCameraManager.cpp, строка 231 · function

```
FCameraShakeInstanceID AGameplayCamerasPlayerCameraManager::StartCameraShakeAsset(const UCameraShakeAsset * CameraShake,float ShakeScale,ECameraShakePlaySpace PlaySpace,FRotator UserPlaySpaceRotation)
```

Возвращает результат IGameplayCameraSystemHost::StartCameraShake с аргументами CameraShake, ShakeScale, PlaySpace, UserPlaySpaceRotation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–234

```
233 Возвращает IGameplayCameraSystemHost::StartCameraShake(CameraShake, ShakeScale, PlaySpace, UserPlaySpaceRotation)
```

<a id="sym-105281"></a>

## AGameplayCamerasPlayerCameraManager::IsCameraShakeAssetPlaying

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCamerasPlayerCameraManager.cpp, строка 236 · function

```
bool AGameplayCamerasPlayerCameraManager::IsCameraShakeAssetPlaying(FCameraShakeInstanceID InInstanceID) const
```

Возвращает результат IGameplayCameraSystemHost::IsCameraShakePlaying с аргументами InInstanceID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–239

```
238 Возвращает IGameplayCameraSystemHost::IsCameraShakePlaying(InInstanceID)
```

<a id="sym-105282"></a>

## AGameplayCamerasPlayerCameraManager::StopCameraShakeAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCamerasPlayerCameraManager.cpp, строка 241 · function

```
bool AGameplayCamerasPlayerCameraManager::StopCameraShakeAsset(FCameraShakeInstanceID InInstanceID,bool bImmediately)
```

Возвращает результат IGameplayCameraSystemHost::StopCameraShake с аргументами InInstanceID, bImmediately. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–244

```
243 Возвращает IGameplayCameraSystemHost::StopCameraShake(InInstanceID, bImmediately)
```

<a id="sym-105283"></a>

## AGameplayCamerasPlayerCameraManager::EnsureNullContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCamerasPlayerCameraManager.cpp, строка 246 · function

```
void AGameplayCamerasPlayerCameraManager::EnsureNullContext()
```

AST · строки 246–257

```
248 Объявляет — using namespace UE::Cameras;
250 Если (!NullContext)
252   Объявляет — FCameraEvaluationContextInitializeParams InitParams;
253   Записывает в InitParams.Owner значение this
254   Записывает в InitParams.PlayerController значение GetOwningPlayerController()
255   Записывает в NullContext значение MakeShared<FCameraEvaluationContext>(InitParams)
```

<a id="sym-105284"></a>

## AGameplayCamerasPlayerCameraManager::InitializeFor

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCamerasPlayerCameraManager.cpp, строка 259 · function

```
void AGameplayCamerasPlayerCameraManager::InitializeFor(APlayerController * PlayerController)
```

AST · строки 259–277

```
261 Объявляет — using namespace UE::Cameras;
263 Если (!bOverrideViewRotationMode)
265   Объявляет — const UGameplayCamerasSettings* Settings = GetDefault<UGameplayCamerasSettings>();
266   Записывает в ViewRotationMode значение Settings->DefaultViewRotationMode
269 Вызывает EnsureCameraSystemInitialized()
270 Если (ensure(CameraSystemEvaluator))
272   Объявляет — FCameraEvaluationContextStack& ContextStack = CameraSystemEvaluator->GetEvaluationContextStack();
273   Вызывает ContextStack.OnStackChanged().AddUObject(this, &AGameplayCamerasPlayerCameraManager::OnContextStackChanged)
276 Вызывает Super::InitializeFor(PlayerController)
```

<a id="sym-105285"></a>

## AGameplayCamerasPlayerCameraManager::SetViewTarget

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCamerasPlayerCameraManager.cpp, строка 279 · function

```
void AGameplayCamerasPlayerCameraManager::SetViewTarget(AActor * NewViewTarget,FViewTargetTransitionParams TransitionParams)
```

AST · строки 279–361

```
281 Объявляет — using namespace UE::Cameras;
287 Вызывает ensure(bIsSettingNewViewTarget == false)
288 Объявляет — TGuardValue<bool> ReentrancyGuard(bIsSettingNewViewTarget, true);
289 Объявляет — FCameraEvaluationContextStack& ContextStack = CameraSystemEvaluator->GetEvaluationContextStack();
293 Если (NewViewTarget == nullptr)
295   Вызывает ContextStack.PopContext()
297   Если (TSharedPtr<FCameraEvaluationContext> NewActiveContext = ContextStack.GetActiveContext())
299     Если (UObject* NewActiveContextOwner = NewActiveContext->GetOwner())
301       Записывает в NewViewTarget значение Cast<AActor>(NewActiveContextOwner)
302       Если (!NewViewTarget)
304         Записывает в NewViewTarget значение NewActiveContextOwner->GetTypedOuter<AActor>()
311 Вызывает Super::SetViewTarget(NewViewTarget, FViewTargetTransitionParams())
313 Если (!NewViewTarget)
315   Завершает вызов без значения
320 Объявляет — TSharedPtr<FCameraEvaluationContext> ExistingContext = ContextStack.FindContextByPredicate( [NewViewTarget](TSharedRef<FCameraEvaluationContext> Item) { UObject* Owner = Item->GetOwner(); return Owner && (Owner == NewViewTarget || Owner->GetTypedOuter<AActor>() == NewViewTarget); });
326 Если (ExistingContext)
329   Вызывает ContextStack.PushContext(ExistingContext.ToSharedRef())
331 Иначе
334   Если (UCameraComponent* CameraComponent = NewViewTarget->FindComponentByClass<UCameraComponent>())
336     Объявляет — TSharedRef<FActorCameraEvaluationContext> NewContext = MakeShared<FActorCameraEvaluationContext>(CameraComponent);
337     Вызывает CameraSystemEvaluator->PushEvaluationContext(NewContext)
338     Вызывает ViewTargetContexts.Add(NewContext)
340   Иначе
342     Объявляет — TSharedRef<FActorCameraEvaluationContext> NewContext = MakeShared<FActorCameraEvaluationContext>(NewViewTarget);
343     Вызывает CameraSystemEvaluator->PushEvaluationContext(NewContext)
344     Вызывает ViewTargetContexts.Add(NewContext)
349 Объявляет — TSharedPtr<FCameraEvaluationContext> NextContext = CameraSystemEvaluator->GetEvaluationContextStack().GetActiveContext();
350 Если (NextContext && TransitionParams.BlendTime > 0.f)
352   Объявляет — UViewTargetTransitionParamsBlendCameraNode* BlendNode = NewObject<UViewTargetTransitionParamsBlendCameraNode>(GetTransientPackage());
353   Записывает в BlendNode->TransitionParams значение TransitionParams
355   Объявляет — UCameraRigTransition* Transition = NewObject<UCameraRigTransition>(GetTransientPackage());
356   Записывает в Transition->Blend значение BlendNode
358   Объявляет — FCameraDirectorEvaluator* DirectorEvaluator = NextContext->GetDirectorEvaluator();
359   Вызывает DirectorEvaluator->OverrideNextActivationTransition(Transition)
```

<a id="sym-105286"></a>

## AGameplayCamerasPlayerCameraManager::SetViewTarget::__anon847c63060102

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCamerasPlayerCameraManager.cpp, строка 322 · function

```
AGameplayCamerasPlayerCameraManager::SetViewTarget::__anon847c63060102(TSharedRef<FCameraEvaluationContext> Item)
```

Лямбда AST · строки 322–325

```
321 Захват лямбды — [NewViewTarget]
323 Объявляет — UObject* Owner = Item->GetOwner();
324 Возвращает Owner && (Owner == NewViewTarget || Owner->GetTypedOuter<AActor>() == NewViewTarget)
```

<a id="sym-105287"></a>

## AGameplayCamerasPlayerCameraManager::ProcessViewRotation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCamerasPlayerCameraManager.cpp, строка 363 · function

```
void AGameplayCamerasPlayerCameraManager::ProcessViewRotation(float DeltaTime,FRotator & OutViewRotation,FRotator & OutDeltaRot)
```

AST · строки 363–373

```
365 Выбор ветви — switch (ViewRotationMode)
367   Ветка EGameplayCamerasViewRotationMode::PreviewUpdate
368     Вызывает RunViewRotationPreviewUpdate(DeltaTime, OutViewRotation, OutDeltaRot)
369     Выходит из ближайшего цикла или switch — break;
372 Вызывает Super::ProcessViewRotation(DeltaTime, OutViewRotation, OutDeltaRot)
```

<a id="sym-105288"></a>

## AGameplayCamerasPlayerCameraManager::RunViewRotationPreviewUpdate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCamerasPlayerCameraManager.cpp, строка 375 · function

```
void AGameplayCamerasPlayerCameraManager::RunViewRotationPreviewUpdate(float DeltaTime,FRotator & OutViewRotation,FRotator & OutDeltaRot)
```

AST · строки 375–393

```
377 Объявляет — using namespace UE::Cameras;
379 Если (HasCameraSystem())
381   Объявляет — FCameraSystemEvaluationParams Params;
382   Записывает в Params.DeltaTime значение DeltaTime
384   Объявляет — FCameraSystemViewRotationEvaluationResult Result;
385   Записывает в Result.ViewRotation значение OutViewRotation
386   Записывает в Result.DeltaRotation значение OutDeltaRot
388   Вызывает CameraSystemEvaluator->ViewRotationPreviewUpdate(Params, Result)
390   Записывает в OutViewRotation значение Result.ViewRotation
391   Записывает в OutDeltaRot значение Result.DeltaRotation
```

<a id="sym-105289"></a>

## AGameplayCamerasPlayerCameraManager::DoUpdateCamera

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCamerasPlayerCameraManager.cpp, строка 395 · function

```
void AGameplayCamerasPlayerCameraManager::DoUpdateCamera(float DeltaTime)
```

AST · строки 395–462

```
397 Объявляет — using namespace UE::Cameras;
412 Если (bEnableColorScaleInterp)
414   Объявляет — float BlendPct = FMath::Clamp((GetWorld()->TimeSeconds - ColorScaleInterpStartTime) / ColorScaleInterpDuration, 0.f, 1.0f);
415   Записывает в ColorScale значение FMath::Lerp(OriginalColorScale, DesiredColorScale, BlendPct)
416   Если (BlendPct == 1.0f)
418     Записывает в bEnableColorScaleInterp значение false
422 Если (bEnableFading)
424   Если (bAutoAnimateFade)
426     Записывает в FadeTimeRemaining значение FMath::Max(FadeTimeRemaining - DeltaTime, 0.0f)
427     Если (FadeTime > 0.0f)
429       Записывает в FadeAmount значение FadeAlpha.X + ((1.f - FadeTimeRemaining / FadeTime) * (FadeAlpha.Y - FadeAlpha.X))
432     Если ((bHoldFadeWhenFinished == false) && (FadeTimeRemaining <= 0.f))
435       Вызывает StopCameraFade()
439   Если (bFadeAudio)
441     Вызывает ApplyAudioFade()
445 Если (CameraSystemEvaluator.IsValid())
447   Объявляет — FCameraSystemEvaluationParams UpdateParams;
448   Записывает в UpdateParams.DeltaTime значение DeltaTime
449   Вызывает CameraSystemEvaluator->Update(UpdateParams)
451   Объявляет — FMinimalViewInfo DesiredView;
452   Вызывает CameraSystemEvaluator->GetEvaluatedCameraView(DesiredView)
454   Вызывает ApplyCameraModifiers(DeltaTime, DesiredView)
456   Вызывает FillCameraCache(DesiredView)
458   Вызывает CleanUpViewTargetContexts()
460   Вызывает SetActorLocationAndRotation(DesiredView.Location, DesiredView.Rotation, false)
```

<a id="sym-105290"></a>

## AGameplayCamerasPlayerCameraManager::OnContextStackChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCamerasPlayerCameraManager.cpp, строка 464 · function

```
void AGameplayCamerasPlayerCameraManager::OnContextStackChanged()
```

AST · строки 464–492

```
466 Объявляет — using namespace UE::Cameras;
474 Если (ensure(CameraSystemEvaluator) && !bIsSettingNewViewTarget)
476   Объявляет — TGuardValue<bool> ReentrancyGuard(bIsSettingNewViewTarget, true);
478   Объявляет — AActor* NewViewTarget = nullptr;
479   Объявляет — FCameraEvaluationContextStack& ContextStack = CameraSystemEvaluator->GetEvaluationContextStack();
480   Если (TSharedPtr<FCameraEvaluationContext> ActiveContext = ContextStack.GetActiveContext())
482     Объявляет — UObject* ActiveContextOwner = ActiveContext->GetOwner();
483     Если (ActiveContextOwner)
485       Записывает в NewViewTarget значение ActiveContextOwner->GetTypedOuter<AActor>()
488   Вызывает ViewTarget.SetNewTarget(NewViewTarget)
489   Вызывает ViewTarget.CheckViewTarget(PCOwner)
490   Записывает в BlendParams значение FViewTargetTransitionParams()
```

<a id="sym-105291"></a>

## AGameplayCamerasPlayerCameraManager::CleanUpViewTargetContexts

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCamerasPlayerCameraManager.cpp, строка 494 · function

```
void AGameplayCamerasPlayerCameraManager::CleanUpViewTargetContexts()
```

AST · строки 494–508

```
496 Объявляет — using namespace UE::Cameras;
498 Объявляет — FRootCameraNodeEvaluator* RootEvaluator = CameraSystemEvaluator->GetRootNodeEvaluator();
500 Цикл — for (auto It = ViewTargetContexts.CreateIterator(); It; ++It)
502   Объявляет — TSharedRef<FCameraEvaluationContext> Context(*It);
503   Если (!RootEvaluator->HasAnyRunningCameraRig(Context))
505     Вызывает It.RemoveCurrent()
```

<a id="sym-105292"></a>

## AGameplayCamerasPlayerCameraManager::DisplayDebug

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayCamerasPlayerCameraManager.cpp, строка 510 · function

```
void AGameplayCamerasPlayerCameraManager::DisplayDebug(UCanvas * Canvas,const FDebugDisplayInfo & DebugDisplay,float & YL,float & YPos)
```

AST · строки 510–525

```
512 Объявляет — int Indentation = 1;
513 Объявляет — int LineNumber = FMath::CeilToInt(YPos / YL);
515 Объявляет — UFont* DrawFont = GEngine->GetSmallFont();
516 Вызывает Canvas->SetDrawColor(FColor::Yellow)
517 Вызывает Canvas->DrawText( DrawFont, FString::Printf(TEXT("Please use the Camera Debugger panel to inspect '%s'."), *GetNameSafe(this)), Indentation * YL, (LineNumber++) * YL)
522 Записывает в YPos значение LineNumber * YL
524 Вызывает Super::DisplayDebug(Canvas, DebugDisplay, YL, YPos)
```

<a id="sym-105293"></a>

## UGameplayControlRotationComponent::UGameplayControlRotationComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayControlRotationComponent.cpp, строка 23 · function

```
UGameplayControlRotationComponent::UGameplayControlRotationComponent(const FObjectInitializer & ObjectInit)
```

AST · строки 23–28

```
24 Инициализирует — : Super(ObjectInit)
26 Записывает в bAutoActivate значение true
27 Записывает в PrimaryComponentTick.bCanEverTick значение true
```

<a id="sym-105294"></a>

## UGameplayControlRotationComponent::BeginPlay

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayControlRotationComponent.cpp, строка 30 · function

```
void UGameplayControlRotationComponent::BeginPlay()
```

AST · строки 30–39

```
32 Вызывает Super::BeginPlay()
34 Если (IsActive() && AutoActivateForPlayer != EAutoReceiveInput::Disabled && GetNetMode() != NM_DedicatedServer)
36   Объявляет — const int32 PlayerIndex = AutoActivateForPlayer.GetIntValue() - 1;
37   Вызывает ActivateControlRotationManagementForPlayerIndex(PlayerIndex)
```

<a id="sym-105295"></a>

## UGameplayControlRotationComponent::EndPlay

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayControlRotationComponent.cpp, строка 41 · function

```
void UGameplayControlRotationComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 41–48

```
43 Объявляет — using namespace UE::Cameras;
45 Вызывает TeardownControlRotationService(true)
47 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-105296"></a>

## UGameplayControlRotationComponent::TickComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayControlRotationComponent.cpp, строка 50 · function

```
void UGameplayControlRotationComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 50–61

```
52 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
54 Если (PlayerController && ControlRotationService)
59   Вызывает PlayerController->SetControlRotation(ControlRotationService->GetCurrentControlRotation())
```

<a id="sym-105297"></a>

## UGameplayControlRotationComponent::ActivateControlRotationManagementForPlayerIndex

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayControlRotationComponent.cpp, строка 63 · function

```
void UGameplayControlRotationComponent::ActivateControlRotationManagementForPlayerIndex(int32 PlayerIndex)
```

AST · строки 63–67

```
65 Объявляет — APlayerController* ForPlayerController = UGameplayStatics::GetPlayerController(this, PlayerIndex);
66 Вызывает ActivateControlRotationManagementForPlayerController(ForPlayerController)
```

<a id="sym-105298"></a>

## UGameplayControlRotationComponent::ActivateControlRotationManagementForPlayerController

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayControlRotationComponent.cpp, строка 69 · function

```
void UGameplayControlRotationComponent::ActivateControlRotationManagementForPlayerController(APlayerController * InPlayerController)
```

Передаёт управление InitializeControlRotationService с аргументами InPlayerController. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает InitializeControlRotationService(InPlayerController)
```

<a id="sym-105299"></a>

## UGameplayControlRotationComponent::DeactivateControlRotationManagement

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayControlRotationComponent.cpp, строка 74 · function

```
void UGameplayControlRotationComponent::DeactivateControlRotationManagement()
```

Передаёт управление TeardownControlRotationService с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает TeardownControlRotationService(false)
```

<a id="sym-105300"></a>

## UGameplayControlRotationComponent::InitializeControlRotationService

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayControlRotationComponent.cpp, строка 79 · function

```
void UGameplayControlRotationComponent::InitializeControlRotationService(APlayerController * InPlayerController)
```

AST · строки 79–123

```
81 Объявляет — using namespace UE::Cameras;
83 Если (ControlRotationService)
85   Вызывает UE_LOGF(LogCameraSystem, Error, "GameplayControlRotationComponent '%ls' has already been activated", *GetNameSafe(this))
88   Завершает вызов без значения
91 Если (!InPlayerController)
93   Вызывает UE_LOGF(LogCameraSystem, Error, "GameplayControlRotationComponent '%ls' can't activate: no player controller given or found!", *GetNameSafe(this))
96   Завершает вызов без значения
99 Объявляет — IGameplayCameraSystemHost* FoundHost = IGameplayCameraSystemHost::FindActiveHost(InPlayerController);
100 Если (!FoundHost)
102   Вызывает UE_LOGF(LogCameraSystem, Error, "Can't find camera system host on the player controller. " "UGameplayControlRotationComponent requires using AGameplayCamerasPlayerCameraManager, or similar, as a camera manager.")
105   Завершает вызов без значения
108 Записывает в PlayerController значение InPlayerController
109 Записывает в CameraSystemHost значение FoundHost->GetAsScriptInterface()
112 Объявляет — FPlayerControlRotationParams ServiceParams;
113 Записывает в ServiceParams.AxisActionAngularSpeedThreshold значение AxisActionAngularSpeedThreshold
114 Записывает в ServiceParams.AxisActionMagnitudeThreshold значение AxisActionMagnitudeThreshold
115 Записывает в ServiceParams.AxisActions значение AxisActions
117 Записывает в ServiceParams.bApplyControlRotation значение false
119 Записывает в ControlRotationService значение MakeShared<FPlayerControlRotationEvaluationService>(ServiceParams)
121 Объявляет — TSharedPtr<FCameraSystemEvaluator> CameraSystem = CameraSystemHost->GetCameraSystemEvaluator();
122 Вызывает CameraSystem->RegisterEvaluationService(ControlRotationService.ToSharedRef())
```

<a id="sym-105301"></a>

## UGameplayControlRotationComponent::TeardownControlRotationService

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/GameplayControlRotationComponent.cpp, строка 125 · function

```
void UGameplayControlRotationComponent::TeardownControlRotationService(bool bAllowUninitialized)
```

AST · строки 125–146

```
127 Объявляет — using namespace UE::Cameras;
129 Если (!ControlRotationService || !CameraSystemHost)
131   Если (!bAllowUninitialized)
133     Вызывает UE_LOGF(LogCameraSystem, Error, "GameplayCameraComponent '%ls' isn't active", *GetNameSafe(this))
137   Завершает вызов без значения
140 Объявляет — TSharedPtr<FCameraSystemEvaluator> CameraSystem = CameraSystemHost->GetCameraSystemEvaluator();
141 Вызывает CameraSystem->UnregisterEvaluationService(ControlRotationService.ToSharedRef())
143 Записывает в ControlRotationService значение nullptr
144 Записывает в CameraSystemHost значение nullptr
145 Записывает в PlayerController значение nullptr
```

<a id="sym-105302"></a>

## IGameplayCameraSystemHost::InitializeCameraSystem

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/IGameplayCameraSystemHost.cpp, строка 32 · function

```
void IGameplayCameraSystemHost::InitializeCameraSystem()
```

AST · строки 32–39

```
34 Объявляет — using namespace UE::Cameras;
36 Объявляет — FCameraSystemEvaluatorCreateParams Params;
37 Записывает в Params.Owner значение GetAsObject()
38 Вызывает InitializeCameraSystem(Params)
```

<a id="sym-105303"></a>

## IGameplayCameraSystemHost::InitializeCameraSystem

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/IGameplayCameraSystemHost.cpp, строка 41 · function

```
void IGameplayCameraSystemHost::InitializeCameraSystem(const UE::Cameras::FCameraSystemEvaluatorCreateParams & Params)
```

AST · строки 41–58

```
43 Вызывает ensure(!CameraSystemEvaluator.IsValid())
44 Вызывает ensure(Params.Owner != nullptr && Params.Owner == GetAsObject())
46 Записывает в CameraSystemEvaluator значение MakeShared<FCameraSystemEvaluator>()
47 Вызывает CameraSystemEvaluator->Initialize(Params)
49 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
50   Вызывает ensure(!DebugDrawDelegateHandle.IsValid())
51   Объявляет — UWorld* World = Params.Owner->GetWorld();
52   Если (World && World->IsGameWorld())
54     Записывает в DebugDrawDelegateHandle значение UDebugDrawService::Register( TEXT("Game"), FDebugDrawDelegate::CreateRaw(this, &IGameplayCameraSystemHost::DebugDraw))
```

<a id="sym-105304"></a>

## IGameplayCameraSystemHost::GetAsScriptInterface

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/IGameplayCameraSystemHost.cpp, строка 60 · function

```
TScriptInterface<IGameplayCameraSystemHost> IGameplayCameraSystemHost::GetAsScriptInterface()
```

AST · строки 60–65

```
62 Объявляет — TScriptInterface<IGameplayCameraSystemHost> Result(GetAsObject());
63 Вызывает checkSlow(Result.GetInterface() != nullptr)
64 Возвращает Result
```

<a id="sym-105305"></a>

## IGameplayCameraSystemHost::ActivateCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/IGameplayCameraSystemHost.cpp, строка 67 · function

```
FCameraRigInstanceID IGameplayCameraSystemHost::ActivateCameraRig(const UCameraRigAsset * CameraRig,TSharedPtr<FCameraEvaluationContext> EvaluationContext,ECameraRigLayer EvaluationLayer)
```

AST · строки 67–104

```
72 Объявляет — using namespace UE::Cameras;
74 Если (!CameraRig)
76   Вызывает FFrame::KismetExecutionMessage( *FString::Printf(TEXT("Can't activate camera rig on '%s': no camera rig given!"), *GetNameSafe(GetAsObject())), ELogVerbosity::Error)
79   Возвращает FCameraRigInstanceID()
82 Если (!EvaluationContext)
84   Вызывает FFrame::KismetExecutionMessage( *FString::Printf( TEXT("Can't activate camera rig '%s' on '%s': invalid evaluation context given!"), *GetNameSafe(CameraRig), *GetNameSafe(GetAsObject())), ELogVerbosity::Error)
89   Возвращает FCameraRigInstanceID()
92 Если (ensure(CameraSystemEvaluator))
94   Объявляет — FActivateCameraRigParams Params;
95   Записывает в Params.CameraRig значение CameraRig
96   Записывает в Params.EvaluationContext значение EvaluationContext
97   Записывает в Params.Layer значение EvaluationLayer
99   Объявляет — FRootCameraNodeEvaluator* RootNodeEvaluator = CameraSystemEvaluator->GetRootNodeEvaluator();
100   Возвращает RootNodeEvaluator->ActivateCameraRig(Params)
103 Возвращает FCameraRigInstanceID()
```

<a id="sym-105306"></a>

## IGameplayCameraSystemHost::DeactivateCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/IGameplayCameraSystemHost.cpp, строка 106 · function

```
void IGameplayCameraSystemHost::DeactivateCameraRig(FCameraRigInstanceID InInstanceID,bool bImmediately)
```

AST · строки 106–119

```
108 Объявляет — using namespace UE::Cameras;
110 Если (InInstanceID.IsValid())
112   Объявляет — FDeactivateCameraRigParams Params;
113   Записывает в Params.InstanceID значение InInstanceID
114   Записывает в Params.bDeactiveImmediately значение bImmediately
116   Объявляет — FRootCameraNodeEvaluator* RootNodeEvaluator = CameraSystemEvaluator->GetRootNodeEvaluator();
117   Вызывает RootNodeEvaluator->DeactivateCameraRig(Params)
```

<a id="sym-105307"></a>

## IGameplayCameraSystemHost::StartCameraModifierRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/IGameplayCameraSystemHost.cpp, строка 121 · function

```
FCameraRigInstanceID IGameplayCameraSystemHost::StartCameraModifierRig(const UCameraRigAsset * CameraRig,TSharedPtr<FCameraEvaluationContext> EvaluationContext,ECameraRigLayer EvaluationLayer,int32 OrderKey)
```

AST · строки 121–139

```
127 Объявляет — using namespace UE::Cameras;
129 Если (ensure(CameraSystemEvaluator))
131   Объявляет — TSharedPtr<FCameraModifierService> CameraModifierService = CameraSystemEvaluator->FindEvaluationService<FCameraModifierService>();
132   Если (ensure(CameraModifierService))
134     Возвращает CameraModifierService->StartCameraModifierRig(CameraRig, EvaluationContext.ToSharedRef(), EvaluationLayer, OrderKey)
138 Возвращает FCameraRigInstanceID()
```

<a id="sym-105308"></a>

## IGameplayCameraSystemHost::StopCameraModifierRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/IGameplayCameraSystemHost.cpp, строка 141 · function

```
void IGameplayCameraSystemHost::StopCameraModifierRig(FCameraRigInstanceID InstanceID,bool bImmediately)
```

AST · строки 141–150

```
143 Объявляет — using namespace UE::Cameras;
145 Если (ensure(CameraSystemEvaluator))
147   Объявляет — TSharedPtr<FCameraModifierService> CameraModifierService = CameraSystemEvaluator->FindEvaluationService<FCameraModifierService>();
148   Вызывает CameraModifierService->StopCameraModifierRig(InstanceID, bImmediately)
```

<a id="sym-105309"></a>

## IGameplayCameraSystemHost::StartCameraShake

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/IGameplayCameraSystemHost.cpp, строка 152 · function

```
FCameraShakeInstanceID IGameplayCameraSystemHost::StartCameraShake(const UCameraShakeAsset * CameraShake,float ShakeScale,ECameraShakePlaySpace PlaySpace,FRotator UserPlaySpaceRotation)
```

AST · строки 152–169

```
154 Объявляет — using namespace UE::Cameras;
156 Если (ensure(CameraSystemEvaluator))
158   Объявляет — FStartCameraShakeParams Params;
159   Записывает в Params.CameraShake значение CameraShake
160   Записывает в Params.ShakeScale значение ShakeScale
161   Записывает в Params.PlaySpace значение PlaySpace
162   Записывает в Params.UserPlaySpaceRotation значение UserPlaySpaceRotation
164   Объявляет — TSharedPtr<FCameraShakeService> CameraShakeService = CameraSystemEvaluator->FindEvaluationService<FCameraShakeService>();
165   Возвращает CameraShakeService->StartCameraShake(Params)
168 Возвращает FCameraShakeInstanceID()
```

<a id="sym-105310"></a>

## IGameplayCameraSystemHost::IsCameraShakePlaying

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/IGameplayCameraSystemHost.cpp, строка 171 · function

```
bool IGameplayCameraSystemHost::IsCameraShakePlaying(FCameraShakeInstanceID InInstanceID) const
```

AST · строки 171–181

```
173 Объявляет — using namespace UE::Cameras;
175 Если (ensure(CameraSystemEvaluator))
177   Объявляет — TSharedPtr<FCameraShakeService> CameraShakeService = CameraSystemEvaluator->FindEvaluationService<FCameraShakeService>();
178   Возвращает CameraShakeService->IsCameraShakePlaying(InInstanceID)
180 Возвращает false
```

<a id="sym-105311"></a>

## IGameplayCameraSystemHost::StopCameraShake

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/IGameplayCameraSystemHost.cpp, строка 183 · function

```
bool IGameplayCameraSystemHost::StopCameraShake(FCameraShakeInstanceID InInstanceID,bool bImmediately)
```

AST · строки 183–193

```
185 Объявляет — using namespace UE::Cameras;
187 Если (ensure(CameraSystemEvaluator))
189   Объявляет — TSharedPtr<FCameraShakeService> CameraShakeService = CameraSystemEvaluator->FindEvaluationService<FCameraShakeService>();
190   Возвращает CameraShakeService->StopCameraShake(InInstanceID, bImmediately)
192 Возвращает false
```

<a id="sym-105312"></a>

## IGameplayCameraSystemHost::StartAction

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/IGameplayCameraSystemHost.cpp, строка 195 · function

```
FCameraActionInstanceID IGameplayCameraSystemHost::StartAction(const UCameraAction * CameraAction)
```

AST · строки 195–205

```
197 Объявляет — using namespace UE::Cameras;
199 Если (ensure(CameraSystemEvaluator))
201   Объявляет — TSharedPtr<FCameraActionService> CameraActionService = CameraSystemEvaluator->FindEvaluationService<FCameraActionService>();
202   Возвращает CameraActionService->StartAction(CameraAction)
204 Возвращает FCameraActionInstanceID()
```

<a id="sym-105313"></a>

## IGameplayCameraSystemHost::IsActionRunning

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/IGameplayCameraSystemHost.cpp, строка 207 · function

```
bool IGameplayCameraSystemHost::IsActionRunning(const FCameraActionInstanceID InInstanceID) const
```

AST · строки 207–217

```
209 Объявляет — using namespace UE::Cameras;
211 Если (ensure(CameraSystemEvaluator))
213   Объявляет — TSharedPtr<FCameraActionService> CameraActionService = CameraSystemEvaluator->FindEvaluationService<FCameraActionService>();
214   Возвращает CameraActionService->IsActionRunning(InInstanceID)
216 Возвращает false
```

<a id="sym-105314"></a>

## IGameplayCameraSystemHost::StopAction

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/IGameplayCameraSystemHost.cpp, строка 219 · function

```
bool IGameplayCameraSystemHost::StopAction(const FCameraActionInstanceID InInstanceID)
```

AST · строки 219–229

```
221 Объявляет — using namespace UE::Cameras;
223 Если (ensure(CameraSystemEvaluator))
225   Объявляет — TSharedPtr<FCameraActionService> CameraActionService = CameraSystemEvaluator->FindEvaluationService<FCameraActionService>();
226   Возвращает CameraActionService->StopAction(InInstanceID)
228 Возвращает false
```

<a id="sym-105315"></a>

## IGameplayCameraSystemHost::StopAllActionsOfClass

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/IGameplayCameraSystemHost.cpp, строка 231 · function

```
bool IGameplayCameraSystemHost::StopAllActionsOfClass(TSubclassOf<UCameraAction> InActionClass)
```

AST · строки 231–241

```
233 Объявляет — using namespace UE::Cameras;
235 Если (ensure(CameraSystemEvaluator))
237   Объявляет — TSharedPtr<FCameraActionService> CameraActionService = CameraSystemEvaluator->FindEvaluationService<FCameraActionService>();
238   Возвращает CameraActionService->StopAllActionsOfClass(InActionClass)
240 Возвращает false
```

<a id="sym-105316"></a>

## IGameplayCameraSystemHost::FindActiveHost

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/IGameplayCameraSystemHost.cpp, строка 243 · function

```
IGameplayCameraSystemHost * IGameplayCameraSystemHost::FindActiveHost(APlayerController * PlayerController)
```

AST · строки 243–263

```
245 Если (PlayerController)
247   Если (PlayerController->PlayerCameraManager)
249     Если (IGameplayCameraSystemHost* CameraManagerHost = Cast<IGameplayCameraSystemHost>(PlayerController->PlayerCameraManager))
251       Возвращает CameraManagerHost
254   Если (AActor* ViewTarget = PlayerController->GetViewTarget())
256     Если (IGameplayCameraSystemHost* ViewTargetHost = ViewTarget->FindComponentByInterface<IGameplayCameraSystemHost>())
258       Возвращает ViewTargetHost
262 Возвращает nullptr
```

<a id="sym-105317"></a>

## IGameplayCameraSystemHost::EnsureCameraSystemInitialized

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/IGameplayCameraSystemHost.cpp, строка 265 · function

```
void IGameplayCameraSystemHost::EnsureCameraSystemInitialized()
```

AST · строки 265–271

```
267 Если (!CameraSystemEvaluator.IsValid())
269   Вызывает InitializeCameraSystem()
```

<a id="sym-105318"></a>

## IGameplayCameraSystemHost::DestroyCameraSystem

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/IGameplayCameraSystemHost.cpp, строка 273 · function

```
void IGameplayCameraSystemHost::DestroyCameraSystem()
```

AST · строки 273–284

```
275 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
276   Если (DebugDrawDelegateHandle.IsValid())
278     Вызывает UDebugDrawService::Unregister(DebugDrawDelegateHandle)
279     Вызывает DebugDrawDelegateHandle.Reset()
283 Вызывает CameraSystemEvaluator.Reset()
```

<a id="sym-105319"></a>

## IGameplayCameraSystemHost::OnAddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/IGameplayCameraSystemHost.cpp, строка 286 · function

```
void IGameplayCameraSystemHost::OnAddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 286–292

```
288 Если (CameraSystemEvaluator.IsValid())
290   Вызывает CameraSystemEvaluator->AddReferencedObjects(Collector)
```

<a id="sym-105320"></a>

## IGameplayCameraSystemHost::UpdateCameraSystem

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/IGameplayCameraSystemHost.cpp, строка 294 · function

```
void IGameplayCameraSystemHost::UpdateCameraSystem(float DeltaTime)
```

AST · строки 294–304

```
296 Объявляет — using namespace UE::Cameras;
298 Если (CameraSystemEvaluator.IsValid())
300   Объявляет — FCameraSystemEvaluationParams Params;
301   Записывает в Params.DeltaTime значение DeltaTime
302   Вызывает CameraSystemEvaluator->Update(Params)
```

<a id="sym-105321"></a>

## IGameplayCameraSystemHost::UpdateCameraSystemForEditorPreview

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/IGameplayCameraSystemHost.cpp, строка 308 · function

```
void IGameplayCameraSystemHost::UpdateCameraSystemForEditorPreview(float DeltaTime)
```

AST · строки 308–318

```
310 Объявляет — using namespace UE::Cameras;
312 Если (CameraSystemEvaluator.IsValid())
314   Объявляет — FCameraSystemEvaluationParams Params;
315   Записывает в Params.DeltaTime значение DeltaTime
316   Вызывает CameraSystemEvaluator->EditorPreviewUpdate(Params)
```

<a id="sym-105322"></a>

## IGameplayCameraSystemHost::GetCameraSystemEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/IGameplayCameraSystemHost.cpp, строка 322 · function

```
TSharedPtr<UE::Cameras::FCameraSystemEvaluator> IGameplayCameraSystemHost::GetCameraSystemEvaluator()
```

AST · строки 322–325

```
324 Возвращает CameraSystemEvaluator
```

<a id="sym-105323"></a>

## IGameplayCameraSystemHost::DebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/IGameplayCameraSystemHost.cpp, строка 329 · function

```
void IGameplayCameraSystemHost::DebugDraw(UCanvas * Canvas,APlayerController * PlayerController)
```

AST · строки 329–379

```
331 Объявляет — using namespace UE::Cameras;
333 Если (CameraSystemEvaluator.IsValid())
335   Объявляет — UWorld* OwnerWorld = nullptr;
336   Если (UObject* CameraSystemOwner = CameraSystemEvaluator->GetOwner())
338     Записывает в OwnerWorld значение CameraSystemOwner->GetWorld()
342   Объявляет — APlayerController* ActualPlayerController = PlayerController;
343   Если (!ActualPlayerController)
345     Объявляет — const FCameraEvaluationContextStack& ContextStack = CameraSystemEvaluator->GetEvaluationContextStack();
346     Если (TSharedPtr<FCameraEvaluationContext> ActiveContext = ContextStack.GetActiveContext())
348       Записывает в ActualPlayerController значение ActiveContext->GetPlayerController()
352   Если (!ActualPlayerController && OwnerWorld)
354     Записывает в ActualPlayerController значение OwnerWorld->GetFirstPlayerController()
357   Объявляет — const UObject* ThisAsObject = GetAsObject();
358   Объявляет — const AActor* ViewTarget = ActualPlayerController ? ActualPlayerController->GetViewTarget() : nullptr;
359   Объявляет — const bool bThisIsCameraManager = (ActualPlayerController && ThisAsObject == ActualPlayerController->PlayerCameraManager);
360   Объявляет — const bool bThisIsViewTarget = (ThisAsObject && ViewTarget && ThisAsObject->GetTypedOuter<AActor>() == ViewTarget);
361   Объявляет — const bool bHasCameraManager = (ActualPlayerController && ActualPlayerController->PlayerCameraManager->IsA<AGameplayCamerasPlayerCameraManager>());
365   Объявляет — const bool bIsDebugCameraEnabled = ( (!bThisIsCameraManager && !bThisIsViewTarget) || !ActualPlayerController || !ActualPlayerController->Player);
371   Объявляет — const bool bIsDefaultCameraSystem = (bThisIsCameraManager || (bThisIsViewTarget && !bHasCameraManager));
373   Объявляет — FCameraSystemDebugUpdateParams DebugUpdateParams;
374   Записывает в DebugUpdateParams.CanvasObject значение Canvas
375   Записывает в DebugUpdateParams.bIsDebugCameraEnabled значение bIsDebugCameraEnabled
376   Записывает в DebugUpdateParams.bIsDefaultCameraSystem значение bIsDefaultCameraSystem
377   Вызывает CameraSystemEvaluator->DebugUpdate(DebugUpdateParams)
```

<a id="sym-105324"></a>

## UE::Cameras::FViewTargetTransitionParamsBlendCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/ViewTargetTransitionParamsBlendNode.cpp, строка 21 · prototype

```
void UE::Cameras::FViewTargetTransitionParamsBlendCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105327)

Комментарий исходника

```
FSimpleBlendCameraNodeEvaluator interface.
```

<a id="sym-105325"></a>

## UE::Cameras::FViewTargetTransitionParamsBlendCameraNodeEvaluator::OnComputeBlendFactor

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/ViewTargetTransitionParamsBlendNode.cpp, строка 22 · prototype

```
void UE::Cameras::FViewTargetTransitionParamsBlendCameraNodeEvaluator::OnComputeBlendFactor(const FCameraNodeEvaluationParams & Params,FSimpleBlendCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105328)

<a id="sym-105326"></a>

## UE::Cameras::FViewTargetTransitionParamsBlendCameraNodeEvaluator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/ViewTargetTransitionParamsBlendNode.cpp, строка 23 · prototype

```
void UE::Cameras::FViewTargetTransitionParamsBlendCameraNodeEvaluator::OnSerialize(const FCameraNodeEvaluatorSerializeParams & Params,FArchive & Ar)
```

[Разбор связанной реализации](symbols-0106.md#sym-105329)

<a id="sym-105327"></a>

## UE::Cameras::FViewTargetTransitionParamsBlendCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/ViewTargetTransitionParamsBlendNode.cpp, строка 30 · function

```
void UE::Cameras::FViewTargetTransitionParamsBlendCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 30–41

```
32 Объявляет — const UViewTargetTransitionParamsBlendCameraNode* TransitionParamsNode = GetCameraNodeAs<UViewTargetTransitionParamsBlendCameraNode>();
33 Обновляет CurrentTime операцией += с Params.DeltaTime
34 Если (CurrentTime >= TransitionParamsNode->TransitionParams.BlendTime)
36   Записывает в CurrentTime значение TransitionParamsNode->TransitionParams.BlendTime
37   Вызывает SetBlendFinished()
40 Вызывает FSimpleBlendCameraNodeEvaluator::OnRun(Params, OutResult)
```

<a id="sym-105328"></a>

## UE::Cameras::FViewTargetTransitionParamsBlendCameraNodeEvaluator::OnComputeBlendFactor

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/ViewTargetTransitionParamsBlendNode.cpp, строка 43 · function

```
void UE::Cameras::FViewTargetTransitionParamsBlendCameraNodeEvaluator::OnComputeBlendFactor(const FCameraNodeEvaluationParams & Params,FSimpleBlendCameraNodeEvaluationResult & OutResult)
```

AST · строки 43–52

```
45 Объявляет — const UViewTargetTransitionParamsBlendCameraNode* TransitionParamsNode = GetCameraNodeAs<UViewTargetTransitionParamsBlendCameraNode>();
46 Объявляет — float TimeFactor = 1.f;
47 Если (TransitionParamsNode->TransitionParams.BlendTime > 0.f)
49   Записывает в TimeFactor значение CurrentTime / TransitionParamsNode->TransitionParams.BlendTime
51 Записывает в OutResult.BlendFactor значение TransitionParamsNode->TransitionParams.GetBlendAlpha(TimeFactor)
```

<a id="sym-105329"></a>

## UE::Cameras::FViewTargetTransitionParamsBlendCameraNodeEvaluator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/ViewTargetTransitionParamsBlendNode.cpp, строка 54 · function

```
void UE::Cameras::FViewTargetTransitionParamsBlendCameraNodeEvaluator::OnSerialize(const FCameraNodeEvaluatorSerializeParams & Params,FArchive & Ar)
```

AST · строки 54–59

```
56 Вызывает Super::OnSerialize(Params, Ar)
58 Операция — Ar << CurrentTime
```

<a id="sym-105330"></a>

## UViewTargetTransitionParamsBlendCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/ViewTargetTransitionParamsBlendNode.cpp, строка 65 · function

```
FCameraNodeEvaluatorPtr UViewTargetTransitionParamsBlendCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 65–69

```
67 Объявляет — using namespace UE::Cameras;
68 Возвращает Builder.BuildEvaluator<FViewTargetTransitionParamsBlendCameraNodeEvaluator>()
```

<a id="sym-105331"></a>

## UViewTargetTransitionParamsBlendCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameFramework/ViewTargetTransitionParamsBlendNode.h, строка 27 · prototype

```
FCameraNodeEvaluatorPtr UViewTargetTransitionParamsBlendCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105330)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-105332"></a>

## DEFINE_LOG_CATEGORY

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameplayCamerasModule.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY(LogCameraSystem)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-105333"></a>

## UE::Cameras::FCameraSystemRewindDebuggerRuntimeExtension::RecordingStarted

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameplayCamerasModule.cpp, строка 34 · function

```
void UE::Cameras::FCameraSystemRewindDebuggerRuntimeExtension::RecordingStarted()
```

Передаёт управление Trace::ToggleChannel с аргументами *FCameraSystemTrace::ChannelName, true. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает Trace::ToggleChannel(*FCameraSystemTrace::ChannelName, true)
```

<a id="sym-105334"></a>

## UE::Cameras::FCameraSystemRewindDebuggerRuntimeExtension::RecordingStopped

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameplayCamerasModule.cpp, строка 39 · function

```
void UE::Cameras::FCameraSystemRewindDebuggerRuntimeExtension::RecordingStopped()
```

Передаёт управление Trace::ToggleChannel с аргументами *FCameraSystemTrace::ChannelName, false. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает Trace::ToggleChannel(*FCameraSystemTrace::ChannelName, false)
```

<a id="sym-105335"></a>

## IGameplayCamerasModule::Get

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameplayCamerasModule.cpp, строка 48 · function

```
IGameplayCamerasModule & IGameplayCamerasModule::Get()
```

Границы Ctags · строки 48–51

```
50 Возвращает FModuleManager::LoadModuleChecked<IGameplayCamerasModule>("GameplayCameras")
```

<a id="sym-105336"></a>

## FGameplayCamerasModule::StartupModule

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameplayCamerasModule.cpp, строка 58 · function

```
void FGameplayCamerasModule::StartupModule()
```

AST · строки 58–74

```
60 Вызывает RegisterBuiltInBlendableStructs()
62 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
63   Вызывает UE::Cameras::FCameraDebugColors::RegisterBuiltinColorSchemes()
66 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_TRACE
67   Объявляет — using namespace UE::Cameras;
69   Записывает в RewindDebuggerRuntimeExtension значение MakeShared<FCameraSystemRewindDebuggerRuntimeExtension>()
71   Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
72   Вызывает ModularFeatures.RegisterModularFeature(IRewindDebuggerRuntimeExtension::ModularFeatureName, RewindDebuggerRuntimeExtension.Get())
```

<a id="sym-105337"></a>

## FGameplayCamerasModule::ShutdownModule

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameplayCamerasModule.cpp, строка 76 · function

```
void FGameplayCamerasModule::ShutdownModule()
```

AST · строки 76–83

```
78 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_TRACE
79   Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
80   Вызывает ModularFeatures.UnregisterModularFeature(IRewindDebuggerRuntimeExtension::ModularFeatureName, RewindDebuggerRuntimeExtension.Get())
82 Вызывает UnregisterBuiltInBlendableStructs()
```

<a id="sym-105338"></a>

## FGameplayCamerasModule::RegisterBlendableStruct

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameplayCamerasModule.cpp, строка 88 · function

```
void FGameplayCamerasModule::RegisterBlendableStruct(const UScriptStruct * StructType,UE::Cameras::FBlendableStructTypeErasedInterpolator Interpolator)
```

AST · строки 88–107

```
90 Объявляет — using namespace UE::Cameras;
92 Если (!ensure(EnumHasAllFlags(StructType->StructFlags, STRUCT_IsPlainOldData)))
94   Завершает вызов без значения
97 Объявляет — const bool bAlreadyRegistered = BlendableStructs.ContainsByPredicate([StructType](const FBlendableStructInfo& Item) { return Item.StructType == StructType; });
101 Если (ensure(!bAlreadyRegistered))
103   Объявляет — FBlendableStructInfo& NewInfo = BlendableStructs.Emplace_GetRef();
104   Записывает в NewInfo.StructType значение StructType
105   Записывает в NewInfo.Interpolator значение Interpolator
```

<a id="sym-105339"></a>

## FGameplayCamerasModule::RegisterBlendableStruct::__anon4f045d440102

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameplayCamerasModule.cpp, строка 98 · function

```
FGameplayCamerasModule::RegisterBlendableStruct::__anon4f045d440102(const FBlendableStructInfo& Item)
```

Лямбда AST · строки 98–100

```
97 Захват лямбды — [StructType]
99 Возвращает Item.StructType == StructType
```

<a id="sym-105340"></a>

## FGameplayCamerasModule::GetBlendableStructs

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameplayCamerasModule.cpp, строка 109 · function

```
TConstArrayView<UE::Cameras::FBlendableStructInfo> FGameplayCamerasModule::GetBlendableStructs() const
```

AST · строки 109–112

```
111 Возвращает BlendableStructs
```

<a id="sym-105341"></a>

## FGameplayCamerasModule::UnregisterBlendableStruct

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameplayCamerasModule.cpp, строка 114 · function

```
void FGameplayCamerasModule::UnregisterBlendableStruct(const UScriptStruct * StructType)
```

AST · строки 114–122

```
116 Объявляет — using namespace UE::Cameras;
118 Вызывает BlendableStructs.RemoveAll([StructType](const FBlendableStructInfo& Item) { return Item.StructType == StructType; })
```

<a id="sym-105342"></a>

## FGameplayCamerasModule::UnregisterBlendableStruct::__anon4f045d440202

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameplayCamerasModule.cpp, строка 119 · function

```
FGameplayCamerasModule::UnregisterBlendableStruct::__anon4f045d440202(const FBlendableStructInfo& Item)
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — [StructType]
120 Возвращает Item.StructType == StructType
```

<a id="sym-105343"></a>

## FGameplayCamerasModule::GetLiveEditManager

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameplayCamerasModule.cpp, строка 125 · function

```
TSharedPtr<IGameplayCamerasLiveEditManager> FGameplayCamerasModule::GetLiveEditManager() const
```

AST · строки 125–128

```
127 Возвращает LiveEditManager
```

<a id="sym-105344"></a>

## FGameplayCamerasModule::SetLiveEditManager

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameplayCamerasModule.cpp, строка 130 · function

```
void FGameplayCamerasModule::SetLiveEditManager(TSharedPtr<IGameplayCamerasLiveEditManager> InLiveEditManager)
```

Выполняет присваивание LiveEditManager из InLiveEditManager. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 130–133

```
132 Записывает в LiveEditManager значение InLiveEditManager
```

<a id="sym-105345"></a>

## FGameplayCamerasModule::RegisterBuiltInBlendableStructs

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameplayCamerasModule.cpp, строка 138 · function

```
void FGameplayCamerasModule::RegisterBuiltInBlendableStructs()
```

AST · строки 138–143

```
140 Объявляет — using namespace UE::Cameras;
142 Вызывает RegisterBlendableStruct(FCameraFramingZone::StaticStruct(), &FCameraFramingZone::TypeErasedInterpolate)
```

<a id="sym-105346"></a>

## FGameplayCamerasModule::UnregisterBuiltInBlendableStructs

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameplayCamerasModule.cpp, строка 145 · function

```
void FGameplayCamerasModule::UnregisterBuiltInBlendableStructs()
```

AST · строки 145–153

```
147 Объявляет — using namespace UE::Cameras;
149 Если (UObjectInitialized())
151   Вызывает UnregisterBlendableStruct(FCameraFramingZone::StaticStruct())
```

<a id="sym-105347"></a>

## IMPLEMENT_MODULE

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameplayCamerasModule.cpp, строка 172 · prototype

```
IMPLEMENT_MODULE(FGameplayCamerasModule,GameplayCameras)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-105348"></a>

## UGameplayCamerasSettings::UGameplayCamerasSettings

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/GameplayCamerasSettings.cpp, строка 7 · function

```
UGameplayCamerasSettings::UGameplayCamerasSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–11

```
8 Инициализирует — : Super(ObjectInitializer)
10 Записывает в CategoryName значение TEXT("Plugins")
```

<a id="sym-105349"></a>

## UE::Cameras::Internal::ApplyBlendableParameterOverride

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/CameraObjectInterfaceParameterOverrideHelper.cpp, строка 22 · function

```
void UE::Cameras::Internal::ApplyBlendableParameterOverride(const FCameraObjectInterfaceParameterDefinition & ParameterDefinition,const ParameterType & ParameterValue,FCameraVariableTable & VariableTable,bool bDrivenOnly)
```

AST · строки 22–54

```
28 Операция — using ValueType = typename ParameterType::ValueType;
30 Объявляет — const FCameraVariableID ParameterVariableID(ParameterDefinition.VariableID);
31 Если (ParameterValue.VariableID.IsValid())
35   Объявляет — ValueType OverrideValue;
36   Если (VariableTable.TryGetValue<ValueType>(ParameterValue.VariableID, OverrideValue))
38     Вызывает VariableTable.SetValue<ValueType>(ParameterVariableID, OverrideValue)
40   Иначе
40     Если (ParameterValue.Variable)
42       Вызывает VariableTable.SetValue<ValueType>(ParameterVariableID, ParameterValue.Variable->GetDefaultValue())
44     Иначе
46       Вызывает VariableTable.SetValue<ValueType>(ParameterVariableID, ParameterValue.Value)
49 Иначе
49   Если (!bDrivenOnly)
52     Вызывает VariableTable.SetValue<ValueType>(ParameterVariableID, ParameterValue.Value)
```

<a id="sym-105350"></a>

## UE::Cameras::Internal::ApplyBlendableParameterOverride

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/CameraObjectInterfaceParameterOverrideHelper.cpp, строка 56 · function

```
void UE::Cameras::Internal::ApplyBlendableParameterOverride(const UObject * CameraObject,const FCameraObjectInterfaceParameterDefinition & ParameterDefinition,const FInstancedPropertyBag & PropertyBag,const FPropertyBagPropertyDesc & PropertyBagPropertyDesc,FCameraVariableTable & VariableTable,bool bDrivenOnly)
```

AST с фрагментами · строки 56–119

```
64 Вызывает ensure(ParameterDefinition.ParameterType == ECameraObjectInterfaceParameterType::Blendable)
66 Если (!ParameterDefinition.VariableID)
72   Ветка препроцессора — #if !WITH_EDITOR
73     Вызывает UE_LOGF(LogCameraSystem, Error, "Invalid blendable parameter override '%ls' in camera rig '%ls'. Was it built/cooked?", *ParameterDefinition.ParameterName.ToString(), *GetPathNameSafe(CameraObject))
78   Завершает вызов без значения
81 Ветка препроцессора — #if UE_VERSION_NEWER_THAN_OR_EQUAL(5,6,0)
82   Объявляет — TValueOrError<FStructView, EPropertyBagResult> ParameterValueOrError = PropertyBag.GetValueStruct(PropertyBagPropertyDesc);
83   Ветка препроцессора — #else
84     Объявляет — TValueOrError<FStructView, EPropertyBagResult> ParameterValueOrError = PropertyBag.GetValueStruct(PropertyBagPropertyDesc.Name);
86 Если (!ensureMsgf( ParameterValueOrError.HasValue() && !ParameterValueOrError.HasError(), TEXT("Camera parameter has no valid value! Error: %s"), *UEnum::GetValueAsString(ParameterValueOrError.GetError())))
91   Завершает вызов без значения
94 Объявляет — const FStructView& ParameterValue = ParameterValueOrError.GetValue();
95 Объявляет — const UScriptStruct* ParameterType = ParameterValue.GetScriptStruct();
97 Выбор ветви — switch (ParameterDefinition.VariableType)
99   Операция — #define UE_CAMERA_VARIABLE_FOR_TYPE(ValueType, ValueName)\ case ECameraVariableType::ValueName:\ {\ check(ParameterType == F##ValueName##CameraParameter::StaticStruct());\ const F##ValueName##CameraParameter& TypedParameterValue = ParameterValue.Get<F##ValueName##CameraParameter>();\ ApplyBlendableParameterOverride(ParameterDefinition, TypedParameterValue, VariableTable, bDrivenOnly);\ }\ break;
107   Вызывает UE_CAMERA_VARIABLE_FOR_ALL_TYPES()
108   Операция — #undef UE_CAMERA_VARIABLE_FOR_TYPE
109   Ветка ECameraVariableType::BlendableStruct
111     Объявляет — const uint8* RawValuePtr = ParameterValue.GetMemory();
112     Вызывает VariableTable.SetValue(ParameterDefinition.VariableID, ParameterDefinition.VariableType, ParameterDefinition.BlendableStructType, RawValuePtr)
114     Выходит из ближайшего цикла или switch — break;
115   Ветка default
116     Вызывает ensure(false)
117     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-105351"></a>

## UE::Cameras::Internal::OverrideContextDataTableEntry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/CameraObjectInterfaceParameterOverrideHelper.cpp, строка 122 · function

```
void UE::Cameras::Internal::OverrideContextDataTableEntry(const FCameraObjectInterfaceParameterDefinition & ParameterDefinition,const ParameterType & ParameterValue,FCameraContextDataTable & ContextDataTable)
```

AST · строки 122–129

```
127 Объявляет — const uint8* RawParameterValue = reinterpret_cast<const uint8*>(&ParameterValue);
128 Вызывает ContextDataTable.TrySetData(ParameterDefinition.DataID, ParameterDefinition.DataType, ParameterDefinition.DataTypeObject, RawParameterValue)
```

<a id="sym-105352"></a>

## UE::Cameras::Internal::OverrideContextDataTableEntry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/CameraObjectInterfaceParameterOverrideHelper.cpp, строка 132 · function

```
void UE::Cameras::Internal::OverrideContextDataTableEntry(const FCameraObjectInterfaceParameterDefinition & ParameterDefinition,const FStructView & ParameterValue,FCameraContextDataTable & ContextDataTable)
```

AST · строки 132–139

```
137 Объявляет — const uint8* RawParameterValue = ParameterValue.GetMemory();
138 Вызывает ContextDataTable.TrySetData(ParameterDefinition.DataID, ParameterDefinition.DataType, ParameterDefinition.DataTypeObject, RawParameterValue)
```

<a id="sym-105353"></a>

## UE::Cameras::Internal::OverrideContextDataTableEntryElement

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/CameraObjectInterfaceParameterOverrideHelper.cpp, строка 142 · function

```
void UE::Cameras::Internal::OverrideContextDataTableEntryElement(const FCameraObjectInterfaceParameterDefinition & ParameterDefinition,int32 Index,const ParameterType & ParameterValue,FCameraContextDataTable & ContextDataTable)
```

AST · строки 142–150

```
148 Объявляет — const uint8* RawParameterValue = reinterpret_cast<const uint8*>(&ParameterValue);
149 Вызывает ContextDataTable.TrySetArrayData(ParameterDefinition.DataID, ParameterDefinition.DataType, ParameterDefinition.DataTypeObject, Index, RawParameterValue)
```

<a id="sym-105354"></a>

## UE::Cameras::Internal::OverrideContextDataTableEntryElement

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/CameraObjectInterfaceParameterOverrideHelper.cpp, строка 153 · function

```
void UE::Cameras::Internal::OverrideContextDataTableEntryElement(const FCameraObjectInterfaceParameterDefinition & ParameterDefinition,int32 Index,const FStructView & ParameterValue,FCameraContextDataTable & ContextDataTable)
```

AST · строки 153–161

```
159 Объявляет — const uint8* RawParameterValue = ParameterValue.GetMemory();
160 Вызывает ContextDataTable.TrySetArrayData(ParameterDefinition.DataID, ParameterDefinition.DataType, ParameterDefinition.DataTypeObject, Index, RawParameterValue)
```

<a id="sym-105355"></a>

## UE::Cameras::Internal::ApplyDataParameterOverride

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/CameraObjectInterfaceParameterOverrideHelper.cpp, строка 164 · function

```
void UE::Cameras::Internal::ApplyDataParameterOverride(const FCameraObjectInterfaceParameterDefinition & ParameterDefinition,const TValueOrError<ParameterType,EPropertyBagResult> & ParameterValueOrError,FCameraContextDataTable & ContextDataTable)
```

AST · строки 164–180

```
169 Если (!ensureMsgf( ParameterValueOrError.HasValue() && !ParameterValueOrError.HasError(), TEXT("Camera parameter has no valid value! Error: %s"), *UEnum::GetValueAsString(ParameterValueOrError.GetError())))
174   Завершает вызов без значения
178 Объявляет — const ParameterType& ParameterValue = ParameterValueOrError.GetValue();
179 Вызывает OverrideContextDataTableEntry<ParameterType>(ParameterDefinition, ParameterValue, ContextDataTable)
```

<a id="sym-105356"></a>

## UE::Cameras::Internal::ApplyDataParameterElementOverride

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/CameraObjectInterfaceParameterOverrideHelper.cpp, строка 183 · function

```
void UE::Cameras::Internal::ApplyDataParameterElementOverride(const FCameraObjectInterfaceParameterDefinition & ParameterDefinition,const TValueOrError<ParameterType,EPropertyBagResult> & ElementValueOrError,int32 Index,FCameraContextDataTable & ContextDataTable)
```

AST · строки 183–200

```
189 Если (!ensureMsgf( ElementValueOrError.HasValue() && !ElementValueOrError.HasError(), TEXT("Camera parameter has no valid value! Error: %s"), *UEnum::GetValueAsString(ElementValueOrError.GetError())))
194   Завершает вызов без значения
198 Объявляет — const ParameterType& ParameterValue = ElementValueOrError.GetValue();
199 Вызывает OverrideContextDataTableEntryElement<ParameterType>(ParameterDefinition, Index, ParameterValue, ContextDataTable)
```

<a id="sym-105357"></a>

## UE::Cameras::Internal::ApplyDataParameterSingleOverride

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/CameraObjectInterfaceParameterOverrideHelper.cpp, строка 202 · function

```
void UE::Cameras::Internal::ApplyDataParameterSingleOverride(const UObject * CameraObject,const FCameraObjectInterfaceParameterDefinition & ParameterDefinition,const FInstancedPropertyBag & PropertyBag,const FPropertyBagPropertyDesc & PropertyBagPropertyDesc,FCameraContextDataTable & ContextDataTable)
```

AST · строки 202–283

```
209 Выбор ветви — switch (ParameterDefinition.DataType)
211   Ветка ECameraContextDataType::Name
213     Ветка препроцессора — #if UE_VERSION_NEWER_THAN_OR_EQUAL(5,6,0)
214       Объявляет — TValueOrError<FName, EPropertyBagResult> ParameterValueOrError = PropertyBag.GetValueName(PropertyBagPropertyDesc);
215       Ветка препроцессора — #else
216         Объявляет — TValueOrError<FName, EPropertyBagResult> ParameterValueOrError = PropertyBag.GetValueName(PropertyBagPropertyDesc.Name);
218     Вызывает ApplyDataParameterOverride(ParameterDefinition, ParameterValueOrError, ContextDataTable)
220     Выходит из ближайшего цикла или switch — break;
221   Ветка ECameraContextDataType::String
223     Ветка препроцессора — #if UE_VERSION_NEWER_THAN_OR_EQUAL(5,6,0)
224       Объявляет — TValueOrError<FString, EPropertyBagResult> ParameterValueOrError = PropertyBag.GetValueString(PropertyBagPropertyDesc);
225       Ветка препроцессора — #else
226         Объявляет — TValueOrError<FString, EPropertyBagResult> ParameterValueOrError = PropertyBag.GetValueString(PropertyBagPropertyDesc.Name);
228     Вызывает ApplyDataParameterOverride(ParameterDefinition, ParameterValueOrError, ContextDataTable)
230     Выходит из ближайшего цикла или switch — break;
231   Ветка ECameraContextDataType::Enum
233     Объявляет — const UEnum* EnumType = Cast<const UEnum>(ParameterDefinition.DataTypeObject);
234     Если (ensure(EnumType))
236       Ветка препроцессора — #if UE_VERSION_NEWER_THAN_OR_EQUAL(5,6,0)
237         Объявляет — TValueOrError<uint8, EPropertyBagResult> ParameterValueOrError = PropertyBag.GetValueEnum(PropertyBagPropertyDesc, EnumType);
238         Ветка препроцессора — #else
239           Объявляет — TValueOrError<uint8, EPropertyBagResult> ParameterValueOrError = PropertyBag.GetValueEnum(PropertyBagPropertyDesc.Name, EnumType);
241       Вызывает ApplyDataParameterOverride(ParameterDefinition, ParameterValueOrError, ContextDataTable)
244     Выходит из ближайшего цикла или switch — break;
245   Ветка ECameraContextDataType::Struct
247     Объявляет — const UScriptStruct* StructType = Cast<const UScriptStruct>(ParameterDefinition.DataTypeObject);
248     Если (ensure(StructType))
250       Ветка препроцессора — #if UE_VERSION_NEWER_THAN_OR_EQUAL(5,6,0)
251         Объявляет — TValueOrError<FStructView, EPropertyBagResult> ParameterValueOrError = PropertyBag.GetValueStruct(PropertyBagPropertyDesc, StructType);
252         Ветка препроцессора — #else
253           Объявляет — TValueOrError<FStructView, EPropertyBagResult> ParameterValueOrError = PropertyBag.GetValueStruct(PropertyBagPropertyDesc.Name, StructType);
255       Вызывает ApplyDataParameterOverride(ParameterDefinition, ParameterValueOrError, ContextDataTable)
258     Выходит из ближайшего цикла или switch — break;
259   Ветка ECameraContextDataType::Object
261     Ветка препроцессора — #if UE_VERSION_NEWER_THAN_OR_EQUAL(5,6,0)
262       Объявляет — TValueOrError<UObject*, EPropertyBagResult> ParameterValueOrError = PropertyBag.GetValueObject(PropertyBagPropertyDesc);
263       Ветка препроцессора — #else
264         Объявляет — TValueOrError<UObject*, EPropertyBagResult> ParameterValueOrError = PropertyBag.GetValueObject(PropertyBagPropertyDesc.Name);
266     Вызывает ApplyDataParameterOverride(ParameterDefinition, ParameterValueOrError, ContextDataTable)
268     Выходит из ближайшего цикла или switch — break;
269   Ветка ECameraContextDataType::Class
271     Ветка препроцессора — #if UE_VERSION_NEWER_THAN_OR_EQUAL(5,6,0)
272       Объявляет — TValueOrError<UClass*, EPropertyBagResult> ParameterValueOrError = PropertyBag.GetValueClass(PropertyBagPropertyDesc);
273       Ветка препроцессора — #else
274         Объявляет — TValueOrError<UClass*, EPropertyBagResult> ParameterValueOrError = PropertyBag.GetValueClass(PropertyBagPropertyDesc.Name);
276     Вызывает ApplyDataParameterOverride(ParameterDefinition, ParameterValueOrError, ContextDataTable)
278     Выходит из ближайшего цикла или switch — break;
279   Ветка default
280     Вызывает ensure(false)
281     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-105358"></a>

## UE::Cameras::Internal::ApplyDataParameterArrayOverride

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/CameraObjectInterfaceParameterOverrideHelper.cpp, строка 285 · function

```
void UE::Cameras::Internal::ApplyDataParameterArrayOverride(const UObject * CameraObject,const FCameraObjectInterfaceParameterDefinition & ParameterDefinition,const FInstancedPropertyBag & PropertyBag,const FPropertyBagPropertyDesc & PropertyBagPropertyDesc,FCameraContextDataTable & ContextDataTable)
```

AST · строки 285–370

```
292 Ветка препроцессора — #if UE_VERSION_NEWER_THAN_OR_EQUAL(5,6,0)
293   Объявляет — TValueOrError<const FPropertyBagArrayRef, EPropertyBagResult> ArrayOrError = PropertyBag.GetArrayRef(PropertyBagPropertyDesc);
294   Ветка препроцессора — #else
295     Объявляет — TValueOrError<const FPropertyBagArrayRef, EPropertyBagResult> ArrayOrError = PropertyBag.GetArrayRef(PropertyBagPropertyDesc.Name);
297 Если (!ensureMsgf( ArrayOrError.HasValue() && !ArrayOrError.HasError(), TEXT("Camera parameter has no valid value! Error: %s"), *UEnum::GetValueAsString(ArrayOrError.GetError())))
302   Завершает вызов без значения
305 Объявляет — const FPropertyBagArrayRef& ArrayRef = ArrayOrError.GetValue();
306 Объявляет — const int32 ArrayNum = ArrayRef.Num();
308 Объявляет — const bool bSetNumSuccess = ContextDataTable.TrySetArrayDataNum(ParameterDefinition.DataID, ArrayNum);
309 Если (!ensureMsgf(bSetNumSuccess, TEXT("Camera parameter array '%s' can't be resized!"), *ParameterDefinition.ParameterName.ToString()))
311   Завершает вызов без значения
314 Выбор ветви — switch (ParameterDefinition.DataType)
316   Ветка ECameraContextDataType::Name
317     Цикл — for (int32 Index = 0; Index < ArrayNum; ++Index)
319       Объявляет — TValueOrError<FName, EPropertyBagResult> ElementValueOrError = ArrayRef.GetValueName(Index);
320       Вызывает ApplyDataParameterElementOverride(ParameterDefinition, ElementValueOrError, Index, ContextDataTable)
322     Выходит из ближайшего цикла или switch — break;
323   Ветка ECameraContextDataType::String
324     Цикл — for (int32 Index = 0; Index < ArrayNum; ++Index)
326       Объявляет — TValueOrError<FString, EPropertyBagResult> ParameterValueOrError = ArrayRef.GetValueString(Index);
327       Вызывает ApplyDataParameterElementOverride(ParameterDefinition, ParameterValueOrError, Index, ContextDataTable)
329     Выходит из ближайшего цикла или switch — break;
330   Ветка ECameraContextDataType::Enum
331     Цикл — for (int32 Index = 0; Index < ArrayNum; ++Index)
333       Объявляет — const UEnum* EnumType = Cast<const UEnum>(ParameterDefinition.DataTypeObject);
334       Если (ensure(EnumType))
336         Объявляет — TValueOrError<uint8, EPropertyBagResult> ParameterValueOrError = ArrayRef.GetValueEnum(Index, EnumType);
337         Вызывает ApplyDataParameterElementOverride(ParameterDefinition, ParameterValueOrError, Index, ContextDataTable)
340     Выходит из ближайшего цикла или switch — break;
341   Ветка ECameraContextDataType::Struct
342     Цикл — for (int32 Index = 0; Index < ArrayNum; ++Index)
344       Объявляет — const UScriptStruct* StructType = Cast<const UScriptStruct>(ParameterDefinition.DataTypeObject);
345       Если (ensure(StructType))
347         Объявляет — TValueOrError<FStructView, EPropertyBagResult> ParameterValueOrError = ArrayRef.GetValueStruct(Index, StructType);
348         Вызывает ApplyDataParameterElementOverride(ParameterDefinition, ParameterValueOrError, Index, ContextDataTable)
351     Выходит из ближайшего цикла или switch — break;
352   Ветка ECameraContextDataType::Object
353     Цикл — for (int32 Index = 0; Index < ArrayNum; ++Index)
355       Объявляет — TValueOrError<UObject*, EPropertyBagResult> ParameterValueOrError = ArrayRef.GetValueObject(Index);
356       Вызывает ApplyDataParameterElementOverride(ParameterDefinition, ParameterValueOrError, Index, ContextDataTable)
358     Выходит из ближайшего цикла или switch — break;
359   Ветка ECameraContextDataType::Class
360     Цикл — for (int32 Index = 0; Index < ArrayNum; ++Index)
362       Объявляет — TValueOrError<UClass*, EPropertyBagResult> ParameterValueOrError = ArrayRef.GetValueClass(Index);
363       Вызывает ApplyDataParameterElementOverride(ParameterDefinition, ParameterValueOrError, Index, ContextDataTable)
365     Выходит из ближайшего цикла или switch — break;
366   Ветка default
367     Вызывает ensure(false)
368     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-105359"></a>

## UE::Cameras::Internal::ApplyDataParameterOverride

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/CameraObjectInterfaceParameterOverrideHelper.cpp, строка 372 · function

```
void UE::Cameras::Internal::ApplyDataParameterOverride(const UObject * CameraObject,const FCameraObjectInterfaceParameterDefinition & ParameterDefinition,const FInstancedPropertyBag & PropertyBag,const FPropertyBagPropertyDesc & PropertyBagPropertyDesc,FCameraContextDataTable & ContextDataTable)
```

AST · строки 372–401

```
379 Вызывает ensure(ParameterDefinition.ParameterType == ECameraObjectInterfaceParameterType::Data)
381 Если (!ParameterDefinition.DataID)
383   Ветка препроцессора — #if !WITH_EDITOR
384     Вызывает UE_LOGF(LogCameraSystem, Error, "Invalid data parameter override '%ls' in camera rig '%ls'. Was it built/cooked?", *ParameterDefinition.ParameterName.ToString(), *GetPathNameSafe(CameraObject))
388     Завершает вызов без значения
392 Если (ParameterDefinition.DataContainerType == ECameraContextDataContainerType::None)
394   Вызывает ApplyDataParameterSingleOverride(CameraObject, ParameterDefinition, PropertyBag, PropertyBagPropertyDesc, ContextDataTable)
396 Иначе
396   Если (ParameterDefinition.DataContainerType == ECameraContextDataContainerType::Array)
398     Вызывает ApplyDataParameterArrayOverride(CameraObject, ParameterDefinition, PropertyBag, PropertyBagPropertyDesc, ContextDataTable)
```

<a id="sym-105360"></a>

## UE::Cameras::FCameraObjectInterfaceParameterOverrideHelper::FCameraObjectInterfaceParameterOverrideHelper

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/CameraObjectInterfaceParameterOverrideHelper.cpp, строка 405 · function

```
UE::Cameras::FCameraObjectInterfaceParameterOverrideHelper::FCameraObjectInterfaceParameterOverrideHelper(FCameraVariableTable * OutVariableTable,FCameraContextDataTable * OutContextDataTable)
```

AST · строки 405–409

```
406 Инициализирует — : VariableTable(OutVariableTable) , ContextDataTable(OutContextDataTable)
408 Пустое тело функции.
```

<a id="sym-105361"></a>

## UE::Cameras::FCameraObjectInterfaceParameterOverrideHelper::FCameraObjectInterfaceParameterOverrideHelper

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/CameraObjectInterfaceParameterOverrideHelper.cpp, строка 411 · function

```
UE::Cameras::FCameraObjectInterfaceParameterOverrideHelper::FCameraObjectInterfaceParameterOverrideHelper(FCameraNodeEvaluationResult & OutResult)
```

AST · строки 411–415

```
412 Инициализирует — : VariableTable(&OutResult.VariableTable) , ContextDataTable(&OutResult.ContextDataTable)
414 Пустое тело функции.
```

<a id="sym-105362"></a>

## UE::Cameras::FCameraObjectInterfaceParameterOverrideHelper::ApplyFilteredParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/CameraObjectInterfaceParameterOverrideHelper.cpp, строка 417 · function

```
void UE::Cameras::FCameraObjectInterfaceParameterOverrideHelper::ApplyFilteredParameters(const UObject * CameraObject,TConstArrayView<FCameraObjectInterfaceParameterDefinition> ParameterDefinitions,const FInstancedPropertyBag & ParameterOverrides,TFunctionRef<bool (const FCameraObjectInterfaceParameterDefinition &)> ParameterFilter)
```

AST · строки 417–453

```
423 Объявляет — using namespace Internal;
425 Объявляет — const UPropertyBag* ParameterOverridesStruct = ParameterOverrides.GetPropertyBagStruct();
426 Объявляет — const uint8* ParameterOverridesMemory = ParameterOverrides.GetValue().GetMemory();
427 Если (!CameraObject || !ParameterOverridesStruct || !ParameterOverridesMemory)
429   Завершает вызов без значения
432 Перебор — for (const FCameraObjectInterfaceParameterDefinition& Definition : ParameterDefinitions)
434   Если ((!VariableTable && Definition.ParameterType == ECameraObjectInterfaceParameterType::Blendable) || (!ContextDataTable && Definition.ParameterType == ECameraObjectInterfaceParameterType::Data))
437     Переходит к следующей итерации — continue;
440   Если (!ParameterFilter(Definition))
442     Переходит к следующей итерации — continue;
445   Объявляет — const FPropertyBagPropertyDesc* PropertyDesc = ParameterOverridesStruct->FindPropertyDescByID(Definition.ParameterGuid);
446   Если (!ensure(PropertyDesc))
448     Переходит к следующей итерации — continue;
451   Вызывает ApplyParameterValue(CameraObject, Definition, ParameterOverrides, *PropertyDesc)
```

<a id="sym-105363"></a>

## UE::Cameras::FCameraObjectInterfaceParameterOverrideHelper::ApplyParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/CameraObjectInterfaceParameterOverrideHelper.cpp, строка 455 · function

```
void UE::Cameras::FCameraObjectInterfaceParameterOverrideHelper::ApplyParameters(const UBaseCameraObject * CameraObject,const FInstancedPropertyBag & Parameters)
```

AST · строки 455–468

```
460 Вызывает ApplyFilteredParameters( CameraObject, CameraObject->GetParameterDefinitions(), Parameters, [](const FCameraObjectInterfaceParameterDefinition& Definition) -> bool { return true; })
```

<a id="sym-105364"></a>

## UE::Cameras::FCameraObjectInterfaceParameterOverrideHelper::ApplyParameters::__anon90c1aae60102

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/CameraObjectInterfaceParameterOverrideHelper.cpp, строка 465 · function

```
bool UE::Cameras::FCameraObjectInterfaceParameterOverrideHelper::ApplyParameters::__anon90c1aae60102(const FCameraObjectInterfaceParameterDefinition& Definition)
```

Лямбда AST · строки 465–467

```
464 Захват лямбды — []
466 Возвращает true
```

<a id="sym-105365"></a>

## UE::Cameras::FCameraObjectInterfaceParameterOverrideHelper::ApplyParameterOverrides

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/CameraObjectInterfaceParameterOverrideHelper.cpp, строка 470 · function

```
void UE::Cameras::FCameraObjectInterfaceParameterOverrideHelper::ApplyParameterOverrides(const UBaseCameraObject * CameraObject,const FInstancedOverridablePropertyBag & ParameterOverrides)
```

AST · строки 470–483

```
475 Вызывает ApplyFilteredParameters( CameraObject, CameraObject->GetParameterDefinitions(), ParameterOverrides, [ParameterOverrides](const FCameraObjectInterfaceParameterDefinition& Definition) -> bool { return ParameterOverrides.IsPropertyOverriden(Definition.ParameterGuid); })
```

<a id="sym-105366"></a>

## UE::Cameras::FCameraObjectInterfaceParameterOverrideHelper::ApplyParameterOverrides::__anon90c1aae60202

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/CameraObjectInterfaceParameterOverrideHelper.cpp, строка 480 · function

```
bool UE::Cameras::FCameraObjectInterfaceParameterOverrideHelper::ApplyParameterOverrides::__anon90c1aae60202(const FCameraObjectInterfaceParameterDefinition& Definition)
```

Лямбда AST · строки 480–482

```
479 Захват лямбды — [ParameterOverrides]
481 Возвращает ParameterOverrides.IsPropertyOverriden(Definition.ParameterGuid)
```

<a id="sym-105367"></a>

## UE::Cameras::FCameraObjectInterfaceParameterOverrideHelper::ApplyParameterDefaults

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/CameraObjectInterfaceParameterOverrideHelper.cpp, строка 485 · function

```
void UE::Cameras::FCameraObjectInterfaceParameterOverrideHelper::ApplyParameterDefaults(const UBaseCameraObject * CameraObject,bool bUnwrittenOnly)
```

AST · строки 485–508

```
488 Вызывает ApplyFilteredParameters( CameraObject, CameraObject->GetParameterDefinitions(), CameraObject->GetDefaultParameters(), [this, bUnwrittenOnly](const FCameraObjectInterfaceParameterDefinition& Definition) -> bool { if (bUnwrittenOnly) { if (Definition.ParameterType == ECameraObjectInterfaceParameterType::Blendable) { return Definition.VariableID.IsValid() && !VariableTable->IsValueWritten(Definition.VariableID); } else if (Definition.ParameterType == ECameraObjectInterfaceParameterType::Data) { return Definition.DataID.IsValid() && !ContextDataTable->IsValueWritten(Definition.DataID); } return false; } return true; })
```

<a id="sym-105368"></a>

## UE::Cameras::FCameraObjectInterfaceParameterOverrideHelper::ApplyParameterDefaults::__anon90c1aae60302

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/CameraObjectInterfaceParameterOverrideHelper.cpp, строка 493 · function

```
bool UE::Cameras::FCameraObjectInterfaceParameterOverrideHelper::ApplyParameterDefaults::__anon90c1aae60302(const FCameraObjectInterfaceParameterDefinition& Definition)
```

Лямбда AST · строки 493–507

```
492 Захват лямбды — [this, bUnwrittenOnly]
494 Если (bUnwrittenOnly)
496   Если (Definition.ParameterType == ECameraObjectInterfaceParameterType::Blendable)
498     Возвращает Definition.VariableID.IsValid() && !VariableTable->IsValueWritten(Definition.VariableID)
500   Иначе
500     Если (Definition.ParameterType == ECameraObjectInterfaceParameterType::Data)
502       Возвращает Definition.DataID.IsValid() && !ContextDataTable->IsValueWritten(Definition.DataID)
504   Возвращает false
506 Возвращает true
```

<a id="sym-105369"></a>

## UE::Cameras::FCameraObjectInterfaceParameterOverrideHelper::ApplyParameterValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/CameraObjectInterfaceParameterOverrideHelper.cpp, строка 510 · function

```
void UE::Cameras::FCameraObjectInterfaceParameterOverrideHelper::ApplyParameterValue(const UObject * CameraObject,const FCameraObjectInterfaceParameterDefinition & ParameterDefinition,const FInstancedPropertyBag & PropertyBag,const FPropertyBagPropertyDesc & PropertyBagPropertyDesc)
```

AST · строки 510–548

```
516 Объявляет — using namespace Internal;
518 Вызывает ensure(ParameterDefinition.ParameterGuid == PropertyBagPropertyDesc.ID)
520 Выбор ветви — switch (ParameterDefinition.ParameterType)
522   Ветка ECameraObjectInterfaceParameterType::Blendable
524     Если (ensure(VariableTable))
526       Вызывает ApplyBlendableParameterOverride( CameraObject, ParameterDefinition, PropertyBag, PropertyBagPropertyDesc, *VariableTable, bDrivenOnly)
534     Выходит из ближайшего цикла или switch — break;
535   Ветка ECameraObjectInterfaceParameterType::Data
537     Если (ensure(ContextDataTable) && !bDrivenOnly)
539       Вызывает ApplyDataParameterOverride( CameraObject, ParameterDefinition, PropertyBag, PropertyBagPropertyDesc, *ContextDataTable)
546     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-105370"></a>

## UE::Cameras::FCameraObjectInterfaceParameterOverrideHelper::FCameraObjectInterfaceParameterOverrideHelper

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/CameraObjectInterfaceParameterOverrideHelper.h, строка 39 · prototype

```
UE::Cameras::FCameraObjectInterfaceParameterOverrideHelper::FCameraObjectInterfaceParameterOverrideHelper(FCameraVariableTable * OutVariableTable,FCameraContextDataTable * OutContextDataTable)
```

[Разбор связанной реализации](symbols-0106.md#sym-105360)

Комментарий исходника

```
Creates a new helper instance.

The given variable or context data tables can be null, in which case blendable or data
interface parameters will be skipped.
```

<a id="sym-105371"></a>

## UE::Cameras::FCameraObjectInterfaceParameterOverrideHelper::FCameraObjectInterfaceParameterOverrideHelper

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/CameraObjectInterfaceParameterOverrideHelper.h, строка 42 · prototype

```
UE::Cameras::FCameraObjectInterfaceParameterOverrideHelper::FCameraObjectInterfaceParameterOverrideHelper(FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105361)

Комментарий исходника

```
Creates a new helper instance.
```

<a id="sym-105372"></a>

## UE::Cameras::FCameraObjectInterfaceParameterOverrideHelper::ApplyParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/CameraObjectInterfaceParameterOverrideHelper.h, строка 47 · prototype

```
void UE::Cameras::FCameraObjectInterfaceParameterOverrideHelper::ApplyParameters(const UBaseCameraObject * CameraObject,const FInstancedPropertyBag & Parameters)
```

[Разбор связанной реализации](symbols-0106.md#sym-105363)

Комментарий исходника

```
Sets all values of interface parameters in the given variable and context data tables.
```

<a id="sym-105373"></a>

## UE::Cameras::FCameraObjectInterfaceParameterOverrideHelper::ApplyParameterOverrides

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/CameraObjectInterfaceParameterOverrideHelper.h, строка 52 · prototype

```
void UE::Cameras::FCameraObjectInterfaceParameterOverrideHelper::ApplyParameterOverrides(const UBaseCameraObject * CameraObject,const FInstancedOverridablePropertyBag & ParameterOverrides)
```

[Разбор связанной реализации](symbols-0106.md#sym-105365)

Комментарий исходника

```
Sets overriden values of interface parameters in the given variable and context data tables.
```

<a id="sym-105374"></a>

## UE::Cameras::FCameraObjectInterfaceParameterOverrideHelper::ApplyParameterDefaults

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/CameraObjectInterfaceParameterOverrideHelper.h, строка 57 · prototype

```
void UE::Cameras::FCameraObjectInterfaceParameterOverrideHelper::ApplyParameterDefaults(const UBaseCameraObject * CameraObject,bool bUnwrittenOnly=true)
```

[Разбор связанной реализации](symbols-0106.md#sym-105367)

Комментарий исходника

```
Sets all of the given object's default parameter values in the given variable and context data tables.
```

<a id="sym-105375"></a>

## UE::Cameras::FCameraObjectInterfaceParameterOverrideHelper::ApplyFilteredParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/CameraObjectInterfaceParameterOverrideHelper.h, строка 64 · prototype

```
void UE::Cameras::FCameraObjectInterfaceParameterOverrideHelper::ApplyFilteredParameters(const UObject * CameraObject,TConstArrayView<FCameraObjectInterfaceParameterDefinition> ParameterDefinitions,const FInstancedPropertyBag & ParameterOverrides,TFunctionRef<bool (const FCameraObjectInterfaceParameterDefinition &)> ParameterFilter)
```

[Разбор связанной реализации](symbols-0106.md#sym-105362)

Комментарий исходника

```
Sets the parameter values for those that pass the given filter.
```

<a id="sym-105376"></a>

## UE::Cameras::FCameraObjectInterfaceParameterOverrideHelper::ApplyParameterValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/CameraObjectInterfaceParameterOverrideHelper.h, строка 72 · prototype

```
void UE::Cameras::FCameraObjectInterfaceParameterOverrideHelper::ApplyParameterValue(const UObject * CameraObject,const FCameraObjectInterfaceParameterDefinition & ParameterDefinition,const FInstancedPropertyBag & PropertyBag,const FPropertyBagPropertyDesc & PropertyBagPropertyDesc)
```

[Разбор связанной реализации](symbols-0106.md#sym-105369)

<a id="sym-105377"></a>

## UE::Cameras::FCameraRigTransitionFinder::FindTransition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/CameraRigTransitionFinder.cpp, строка 12 · function

```
const UCameraRigTransition * UE::Cameras::FCameraRigTransitionFinder::FindTransition(TArrayView<const TObjectPtr<UCameraRigTransition>> Transitions,TSharedPtr<const FCameraEvaluationContext> FromEvaluationContext,const UCameraRigAsset * FromCameraRig,const UCameraAsset * FromCameraAsset,bool bFromFrozen,TSharedPtr<const FCameraEvaluationContext> ToEvaluationContext,const UCameraRigAsset * ToCameraRig,const UCameraAsset * ToCameraAsset)
```

AST · строки 12–41

```
19 Объявляет — FCameraRigTransitionConditionMatchParams MatchParams;
20 Записывает в MatchParams.FromEvaluationContext значение FromEvaluationContext
21 Записывает в MatchParams.FromCameraRig значение FromCameraRig
22 Записывает в MatchParams.FromCameraAsset значение FromCameraAsset
23 Записывает в MatchParams.ToEvaluationContext значение ToEvaluationContext
24 Записывает в MatchParams.ToCameraRig значение ToCameraRig
25 Записывает в MatchParams.ToCameraAsset значение ToCameraAsset
28 Перебор — for (TObjectPtr<const UCameraRigTransition> Transition : Transitions)
30   Если (Transition)
32     Объявляет — const bool bConditionsPass = Transition->AllConditionsMatch(MatchParams);
33     Если (bConditionsPass)
35       Возвращает Transition
40 Возвращает nullptr
```

<a id="sym-105378"></a>

## UE::Cameras::FCameraRigTransitionFinder::FindTransition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/CameraRigTransitionFinder.h, строка 23 · prototype

```
const UCameraRigTransition * UE::Cameras::FCameraRigTransitionFinder::FindTransition(TArrayView<const TObjectPtr<UCameraRigTransition>> Transitions,TSharedPtr<const FCameraEvaluationContext> FromEvaluationContext,const UCameraRigAsset * FromCameraRig,const UCameraAsset * FromCameraAsset,bool bFromFrozen,TSharedPtr<const FCameraEvaluationContext> ToEvaluationContext,const UCameraRigAsset * ToCameraRig,const UCameraAsset * ToCameraAsset)
```

[Разбор связанной реализации](symbols-0106.md#sym-105377)

<a id="sym-105379"></a>

## UE::Cameras::FObjectReferenceFinder::FObjectReferenceFinder

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/ObjectReferenceFinder.cpp, строка 11 · function

```
UE::Cameras::FObjectReferenceFinder::FObjectReferenceFinder(UObject * InRootObject,TArrayView<UObject * > InReferencedObjects)
```

AST · строки 11–16

```
13 Вызывает Initialize(InRootObject)
15 Записывает в TargetObjects значение TSet<UObject*>(InReferencedObjects)
```

<a id="sym-105380"></a>

## UE::Cameras::FObjectReferenceFinder::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/ObjectReferenceFinder.cpp, строка 18 · function

```
void UE::Cameras::FObjectReferenceFinder::Initialize(UObject * InRootObject)
```

AST · строки 18–29

```
20 Записывает в RootObject значение InRootObject
21 Записывает в PackageScope значение InRootObject->GetOutermost()
23 Вызывает SetIsPersistent(true)
24 Вызывает SetIsSaving(true)
25 Вызывает SetFilterEditorOnly(false)
27 Записывает в ArIsObjectReferenceCollector значение true
28 Записывает в ArShouldSkipBulkData значение true
```

<a id="sym-105381"></a>

## UE::Cameras::FObjectReferenceFinder::CollectReferences

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/ObjectReferenceFinder.cpp, строка 31 · function

```
void UE::Cameras::FObjectReferenceFinder::CollectReferences()
```

AST · строки 31–46

```
33 Вызывает ObjectsToVisit.Reset()
34 Вызывает VisitedObjects.Reset()
36 Вызывает ObjectsToVisit.Add(RootObject)
37 Цикл с условием — while (ObjectsToVisit.Num() > 0)
39   Объявляет — UObject* CurObj = ObjectsToVisit.Pop(EAllowShrinking::No);
40   Если (!VisitedObjects.Contains(CurObj))
42     Вызывает VisitedObjects.Add(CurObj)
43     Вызывает CurObj->Serialize(*this)
```

<a id="sym-105382"></a>

## UE::Cameras::FObjectReferenceFinder::HasAnyObjectReference

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/ObjectReferenceFinder.cpp, строка 48 · function

```
bool UE::Cameras::FObjectReferenceFinder::HasAnyObjectReference() const
```

AST · строки 48–58

```
50 Перебор — for (TPair<UObject*, int32> Pair : ObjectReferenceCounts)
52   Если (Pair.Value > 0)
54     Возвращает true
57 Возвращает false
```

<a id="sym-105383"></a>

## UE::Cameras::FObjectReferenceFinder::GetObjectReferenceCount

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/ObjectReferenceFinder.cpp, строка 60 · function

```
int32 UE::Cameras::FObjectReferenceFinder::GetObjectReferenceCount(UObject * InObject) const
```

AST · строки 60–67

```
62 Если (const int32* RefCount = ObjectReferenceCounts.Find(InObject))
64   Возвращает *RefCount
66 Возвращает 0
```

<a id="sym-105384"></a>

## UE::Cameras::FObjectReferenceFinder::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/ObjectReferenceFinder.cpp, строка 69 · function

```
FArchive & UE::Cameras::FObjectReferenceFinder::operator <<(UObject * & ObjRef)
```

Границы Ctags · строки 69–85

```
71 Если (ObjRef != nullptr)
73   Если (TargetObjects.Contains(ObjRef))
75     Объявляет — int32& RefCount = ObjectReferenceCounts.FindOrAdd(ObjRef, 0);
76     Операция — ++RefCount
79   Если (ObjRef->IsIn(PackageScope) && !VisitedObjects.Contains(ObjRef))
81     Вызывает ObjectsToVisit.Add(ObjRef)
84 Возвращает *this
```

<a id="sym-105385"></a>

## UE::Cameras::FOutgoingReferenceFinder::FOutgoingReferenceFinder

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/OutgoingReferenceFinder.cpp, строка 12 · function

```
UE::Cameras::FOutgoingReferenceFinder::FOutgoingReferenceFinder(UObject * InRootObject,UClass * InReferencedObjectClass)
```

AST · строки 12–17

```
14 Вызывает Initialize(InRootObject)
16 Вызывает TargetObjectClasses.Add(InReferencedObjectClass)
```

<a id="sym-105386"></a>

## UE::Cameras::FOutgoingReferenceFinder::FOutgoingReferenceFinder

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/OutgoingReferenceFinder.cpp, строка 19 · function

```
UE::Cameras::FOutgoingReferenceFinder::FOutgoingReferenceFinder(UObject * InRootObject,TArrayView<UClass * > InReferencedObjectClasses)
```

AST · строки 19–24

```
21 Вызывает Initialize(InRootObject)
23 Вызывает TargetObjectClasses.Append(InReferencedObjectClasses)
```

<a id="sym-105387"></a>

## UE::Cameras::FOutgoingReferenceFinder::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/OutgoingReferenceFinder.cpp, строка 26 · function

```
void UE::Cameras::FOutgoingReferenceFinder::Initialize(UObject * InRootObject)
```

AST · строки 26–40

```
29 Обновляет ExcludePackageFlags операцией |= с PKG_CompiledIn
31 Записывает в RootObject значение InRootObject
32 Записывает в PackageScope значение InRootObject->GetOutermost()
34 Вызывает SetIsPersistent(true)
35 Вызывает SetIsSaving(true)
36 Вызывает SetFilterEditorOnly(false)
38 Записывает в ArIsObjectReferenceCollector значение true
39 Записывает в ArShouldSkipBulkData значение true
```

<a id="sym-105388"></a>

## UE::Cameras::FOutgoingReferenceFinder::CollectReferences

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/OutgoingReferenceFinder.cpp, строка 42 · function

```
void UE::Cameras::FOutgoingReferenceFinder::CollectReferences()
```

AST · строки 42–62

```
44 Записывает в ValidMaxDistance значение FMath::Clamp(MaxDistance, 0, 5)
46 Вызывает ObjectsToVisit.Reset()
47 Вызывает VisitedObjects.Reset()
49 Вызывает ObjectsToVisit.Add({ RootObject, PackageScope, 0 })
50 Цикл с условием — while (ObjectsToVisit.Num() > 0)
52   Объявляет — FObjectToVisit CurObj = ObjectsToVisit.Pop(EAllowShrinking::No);
53   Если (!VisitedObjects.Contains(CurObj.Obj))
55     Вызывает VisitedObjects.Add(CurObj.Obj)
57     Записывает в SerializeState значение { CurObj.Obj, CurObj.Package, CurObj.Distance }
58     Вызывает CurObj.Obj->Serialize(*this)
59     Записывает в SerializeState значение FSerializeState()
```

<a id="sym-105389"></a>

## UE::Cameras::FOutgoingReferenceFinder::GetAllReferences

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/OutgoingReferenceFinder.cpp, строка 64 · function

```
bool UE::Cameras::FOutgoingReferenceFinder::GetAllReferences(TArray<UObject * > & OutReferencedObjects) const
```

AST · строки 64–76

```
66 Объявляет — bool bHasAnyReference = false;
67 Перебор — for (TPair<UClass*, TSet<UObject*>> Pair : ReferencedObjects)
69   Перебор — for (UObject* Obj : Pair.Value)
71     Вызывает OutReferencedObjects.Add(Obj)
73   Обновляет bHasAnyReference операцией |= с (!Pair.Value.IsEmpty())
75 Возвращает bHasAnyReference
```

<a id="sym-105390"></a>

## UE::Cameras::FOutgoingReferenceFinder::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/OutgoingReferenceFinder.cpp, строка 78 · function

```
FArchive & UE::Cameras::FOutgoingReferenceFinder::operator <<(UObject * & ObjRef)
```

Границы Ctags · строки 78–107

```
80 Если (ObjRef != nullptr)
82   Объявляет — UClass* ObjClass = ObjRef->GetClass();
83   Если (MatchesAnyTargetClass(ObjClass))
85     Объявляет — TSet<UObject*>& ReferencesOfClass = ReferencedObjects.FindOrAdd(ObjClass);
86     Вызывает ReferencesOfClass.Add(ObjRef)
89   Если (!VisitedObjects.Contains(ObjRef))
91     Объявляет — UPackage* ObjRefPackage = ObjRef->GetOutermost();
96     Объявляет — const int32 AddOneDistance = (ObjRefPackage == SerializeState.CurrentPackage ? 0 : 1);
97     Объявляет — const int32 ObjRefDistance = SerializeState.CurrentDistance + AddOneDistance;
98     Объявляет — const bool bExcludePackage = ((ObjRefPackage->GetPackageFlags() & ExcludePackageFlags) != 0);
99     Объявляет — const bool bExcludeObject = IsIgnoredClass(ObjClass);
100     Если (ObjRefDistance <= ValidMaxDistance && !bExcludePackage && !bExcludeObject)
102       Вызывает ObjectsToVisit.Add({ ObjRef, ObjRefPackage, ObjRefDistance })
106 Возвращает *this
```

<a id="sym-105391"></a>

## UE::Cameras::FOutgoingReferenceFinder::MatchesAnyTargetClass

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/OutgoingReferenceFinder.cpp, строка 109 · function

```
bool UE::Cameras::FOutgoingReferenceFinder::MatchesAnyTargetClass(UClass * InObjClass) const
```

AST · строки 109–120

```
111 Перебор — for (UClass* TargetObjectClass : TargetObjectClasses)
113   Если (InObjClass->IsChildOf(TargetObjectClass))
115     Возвращает true
119 Возвращает false
```

<a id="sym-105392"></a>

## UE::Cameras::FOutgoingReferenceFinder::IsIgnoredClass

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/OutgoingReferenceFinder.cpp, строка 122 · function

```
bool UE::Cameras::FOutgoingReferenceFinder::IsIgnoredClass(UClass * InObjClass) const
```

AST · строки 122–129

```
124 Возвращает ExcludeClasses.ContainsByPredicate( [InObjClass](UClass* ExcludeClass) { return ExcludeClass ? InObjClass->IsChildOf(ExcludeClass) : false; })
```

<a id="sym-105393"></a>

## UE::Cameras::FOutgoingReferenceFinder::IsIgnoredClass::__anon67b42b670102

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Helpers/OutgoingReferenceFinder.cpp, строка 126 · function

```
UE::Cameras::FOutgoingReferenceFinder::IsIgnoredClass::__anon67b42b670102(UClass* ExcludeClass)
```

Лямбда AST · строки 126–128

```
125 Захват лямбды — [InObjClass]
127 Возвращает ExcludeClass ? InObjClass->IsChildOf(ExcludeClass) : false
```

<a id="sym-105394"></a>

## UE::Cameras::FCameraAimingMath::ComputeCorrection

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraAimingMath.cpp, строка 13 · function

```
ECameraAimingResult UE::Cameras::FCameraAimingMath::ComputeCorrection(const FCameraNodeEvaluationResult & Result,const FVector3d & DesiredTarget,FRotator3d & OutCorrection)
```

AST с фрагментами · строки 13–22

```
15 Если (const FCameraRigJoint* FoundItem = FindPivotJoint(Result))
17   Объявляет — const FCameraRigJoint& PivotJoint(*FoundItem);
18   Объявляет — const bool bGotCorrection = ComputeTwoBonesCorrection(Result.CameraPose, PivotJoint.Transform.GetLocation(), DesiredTarget, OutCorrection);
19   Возвращает bGotCorrection ? ECameraAimingResult::Success : ECameraAimingResult::NoSolution
21 Возвращает ECameraAimingResult::NoSolver
```

<a id="sym-105395"></a>

## UE::Cameras::FCameraAimingMath::ComputeTwoBonesCorrection

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraAimingMath.cpp, строка 24 · function

```
bool UE::Cameras::FCameraAimingMath::ComputeTwoBonesCorrection(const FCameraPose & CurrentPose,const FVector3d & PivotLocation,const FVector3d & DesiredTarget,FRotator3d & OutCorrection)
```

AST · строки 24–79

```
56 Объявляет — const FVector3d PivotToDesiredTarget = (DesiredTarget - PivotLocation);
57 Объявляет — const double SphereRadius = PivotToDesiredTarget.Length();
60 Объявляет — const FVector3d CameraLocation = CurrentPose.GetLocation();
61 Объявляет — const FVector3d CameraAim = CurrentPose.GetAimDir();
63 Объявляет — double DistanceToX = 0.0;
64 Объявляет — const bool bGotX = RaySphereIntersectExit(CameraLocation, CameraAim, PivotLocation, SphereRadius, DistanceToX);
65 Если (!bGotX)
67   Возвращает false
71 Объявляет — const FVector3d X = CameraLocation + CameraAim * DistanceToX;
72 Объявляет — const FVector3d PX = (X - PivotLocation);
73 Объявляет — const FVector3d PD = (DesiredTarget - PivotLocation);
75 Объявляет — const FRotator3d RotPX = PX.ToOrientationRotator();
76 Объявляет — const FRotator3d RotPD = PD.ToOrientationRotator();
77 Записывает в OutCorrection значение RotPD - RotPX
78 Возвращает true
```

<a id="sym-105396"></a>

## UE::Cameras::FCameraAimingMath::ComputeTwoBonesCorrection

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraAimingMath.cpp, строка 81 · function

```
bool UE::Cameras::FCameraAimingMath::ComputeTwoBonesCorrection(const FCameraPose & CurrentPose,const FRotator3d & AimOffsetAngles,const FVector3d & PivotLocation,const FVector3d & DesiredTarget,FRotator3d & OutCorrection)
```

AST · строки 81–105

```
84 Объявляет — const FVector3d PivotToDesiredTarget = (DesiredTarget - PivotLocation);
85 Объявляет — const double SphereRadius = PivotToDesiredTarget.Length();
87 Объявляет — const FVector3d CameraLocation = CurrentPose.GetLocation();
88 Объявляет — const FRotator3d CameraRotation = CurrentPose.GetRotation();
89 Объявляет — const FVector3d OffsetCameraAim = CameraRotation.RotateVector(AimOffsetAngles.RotateVector(FVector3d::ForwardVector));
91 Объявляет — double DistanceToX = 0.0;
92 Объявляет — const bool bGotX = RaySphereIntersectExit(CameraLocation, OffsetCameraAim, PivotLocation, SphereRadius, DistanceToX);
93 Если (!bGotX)
95   Возвращает false
98 Объявляет — const FVector3d X = CameraLocation + OffsetCameraAim * DistanceToX;
99 Объявляет — const FVector3d PX = (X - PivotLocation);
100 Объявляет — const FVector3d PD = (DesiredTarget - PivotLocation);
101 Объявляет — const FRotator3d RotPX = PX.ToOrientationRotator();
102 Объявляет — const FRotator3d RotPD = PD.ToOrientationRotator();
103 Записывает в OutCorrection значение RotPD - RotPX
104 Возвращает true
```

<a id="sym-105397"></a>

## UE::Cameras::FCameraAimingMath::ComputeTwoBonesCorrection

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraAimingMath.cpp, строка 107 · function

```
bool UE::Cameras::FCameraAimingMath::ComputeTwoBonesCorrection(const FCameraPose & CurrentPose,const FVector3d & CustomAim,const FVector3d & PivotLocation,const FVector3d & DesiredTarget,FRotator3d & OutCorrection)
```

AST · строки 107–130

```
110 Объявляет — const FVector3d PivotToDesiredTarget = (DesiredTarget - PivotLocation);
111 Объявляет — const double SphereRadius = PivotToDesiredTarget.Length();
113 Объявляет — const FVector3d CameraLocation = CurrentPose.GetLocation();
114 Объявляет — const FVector3d NormalizedCustomAim = CustomAim.GetUnsafeNormal();
116 Объявляет — double DistanceToX = 0.0;
117 Объявляет — const bool bGotX = RaySphereIntersectExit(CameraLocation, NormalizedCustomAim, PivotLocation, SphereRadius, DistanceToX);
118 Если (!bGotX)
120   Возвращает false
123 Объявляет — const FVector3d X = CameraLocation + NormalizedCustomAim * DistanceToX;
124 Объявляет — const FVector3d PX = (X - PivotLocation);
125 Объявляет — const FVector3d PD = (DesiredTarget - PivotLocation);
126 Объявляет — const FRotator3d RotPX = PX.ToOrientationRotator();
127 Объявляет — const FRotator3d RotPD = PD.ToOrientationRotator();
128 Записывает в OutCorrection значение RotPD - RotPX
129 Возвращает true
```

<a id="sym-105398"></a>

## UE::Cameras::FCameraAimingMath::FindPivotJoint

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraAimingMath.cpp, строка 132 · function

```
const FCameraRigJoint * UE::Cameras::FCameraAimingMath::FindPivotJoint(const FCameraNodeEvaluationResult & Result)
```

Возвращает результат FindPivotJoint с аргументами Result.CameraRigJoints. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает FindPivotJoint(Result.CameraRigJoints)
```

<a id="sym-105399"></a>

## UE::Cameras::FCameraAimingMath::FindPivotJoint

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraAimingMath.cpp, строка 137 · function

```
const FCameraRigJoint * UE::Cameras::FCameraAimingMath::FindPivotJoint(const FCameraRigJoints & CameraRigJoints)
```

AST · строки 137–146

```
139 Объявляет — const FCameraVariableDefinition& YawPitchDefinition = FBuiltInCameraVariables::Get().YawPitchDefinition;
140 Объявляет — const FCameraRigJoint* FoundItem = CameraRigJoints.GetJoints().FindByPredicate( [&YawPitchDefinition](const FCameraRigJoint& Item) { return Item.VariableID == YawPitchDefinition.VariableID; });
145 Возвращает FoundItem
```

<a id="sym-105400"></a>

## UE::Cameras::FCameraAimingMath::FindPivotJoint::__anon0fe0fff30102

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraAimingMath.cpp, строка 142 · function

```
UE::Cameras::FCameraAimingMath::FindPivotJoint::__anon0fe0fff30102(const FCameraRigJoint& Item)
```

Лямбда AST · строки 142–144

```
141 Захват лямбды — [&YawPitchDefinition]
143 Возвращает Item.VariableID == YawPitchDefinition.VariableID
```

<a id="sym-105401"></a>

## UE::Cameras::FCameraAimingMath::RaySphereIntersectExit

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraAimingMath.cpp, строка 148 · function

```
bool UE::Cameras::FCameraAimingMath::RaySphereIntersectExit(const FRay3d & Ray,const FVector3d & SphereOrigin,double SphereRadius,double & OutRayIntersectDistance)
```

Возвращает результат RaySphereIntersectExit с аргументами Ray.Origin, Ray.Direction, SphereOrigin, SphereRadius, OutRayIntersectDistance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает RaySphereIntersectExit(Ray.Origin, Ray.Direction, SphereOrigin, SphereRadius, OutRayIntersectDistance)
```

<a id="sym-105402"></a>

## UE::Cameras::FCameraAimingMath::RaySphereIntersectExit

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraAimingMath.cpp, строка 153 · function

```
bool UE::Cameras::FCameraAimingMath::RaySphereIntersectExit(const FVector3d & RayStart,const FVector3d & RayDir,const FVector3d & SphereOrigin,double SphereRadius,double & OutRayIntersectDistance)
```

AST · строки 153–252

```
216 Объявляет — const FVector3d F = (RayStart - SphereOrigin);
217 Объявляет — const double dxd = RayDir.SizeSquared();
218 Объявляет — const double FxF = F.SizeSquared();
219 Объявляет — const double dxF = FVector3d::DotProduct(RayDir, F);
221 Объявляет — const double a = dxd;
222 Объявляет — const double b = 2.0 * dxF;
223 Объявляет — const double c = FxF - SphereRadius * SphereRadius;
225 Объявляет — const double D = b * b - 4.0 * a * c;
227 Если (D > 0.0)
229   Объявляет — const double SqrtD = FMath::Sqrt(D);
230   Объявляет — const double two_a = 2.0 * a;
232   Объявляет — const double L1 = (-b + SqrtD) / two_a;
233   Объявляет — const double L2 = (-b - SqrtD) / two_a;
235   Записывает в OutRayIntersectDistance значение FMath::Max(L1, L2)
236   Возвращает true
239 Если (D == 0.0)
241   Объявляет — const double SqrtD = FMath::Sqrt(D);
242   Объявляет — const double two_a = 2.0 * a;
244   Объявляет — const double L = (-b / two_a);
246   Записывает в OutRayIntersectDistance значение L
247   Возвращает L >= 0.0
251 Возвращает false
```

<a id="sym-105403"></a>

## UE::Cameras::FCameraAimingMath::GetAngleBetween

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraAimingMath.cpp, строка 254 · function

```
double UE::Cameras::FCameraAimingMath::GetAngleBetween(const FVector3d & AimA,const FVector3d & AimB)
```

AST · строки 254–258

```
256 Объявляет — const FQuat4d Quat = FQuat4d::FindBetweenVectors(AimA, AimB);
257 Возвращает Quat.GetAngle()
```

<a id="sym-105404"></a>

## UE::Cameras::FCameraAimingMath::GetRotationBetween

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraAimingMath.cpp, строка 260 · function

```
FRotator3d UE::Cameras::FCameraAimingMath::GetRotationBetween(const FVector3d & AimA,const FVector3d & AimB)
```

AST · строки 260–264

```
262 Объявляет — const FQuat4d Quat = FQuat4d::FindBetweenVectors(AimA, AimB);
263 Возвращает Quat.Rotator()
```

<a id="sym-105405"></a>

## UE::Cameras::FCameraAimingMath::GetNoRollRotationBetween

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraAimingMath.cpp, строка 266 · function

```
FRotator3d UE::Cameras::FCameraAimingMath::GetNoRollRotationBetween(const FVector3d & AimA,const FVector3d & AimB)
```

AST · строки 266–281

```
268 Объявляет — const double SqLenA = AimA.SquaredLength();
269 Объявляет — const double SqLenB = AimB.SquaredLength();
270 Если (SqLenA > UE_DOUBLE_SMALL_NUMBER && SqLenB > UE_DOUBLE_SMALL_NUMBER)
272   Объявляет — const FRotator3d RotationA = AimA.ToOrientationRotator();
273   Объявляет — const FRotator3d RotationB = AimB.ToOrientationRotator();
274   Вызывает ensure(RotationA.Roll == 0.0 && RotationB.Roll == 0.0)
275   Возвращает (RotationB - RotationA)
277 Иначе
279   Возвращает FRotator3d::ZeroRotator
```

<a id="sym-105406"></a>

## UE::Cameras::FFramingZone::FromScreenMargins

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraFramingZoneMath.cpp, строка 11 · function

```
FFramingZone UE::Cameras::FFramingZone::FromScreenMargins(const FCameraFramingZone & Margins)
```

AST · строки 11–23

```
13 Объявляет — FFramingZone NewZone;
15 Записывает в NewZone.LeftBound значение Margins.Left
16 Записывает в NewZone.TopBound значение Margins.Top
17 Записывает в NewZone.RightBound значение 1.0 - Margins.Right
18 Записывает в NewZone.BottomBound значение 1.0 - Margins.Bottom
20 Вызывает NewZone.ClampBounds()
22 Возвращает NewZone
```

<a id="sym-105407"></a>

## UE::Cameras::FFramingZone::FromRelativeMargins

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraFramingZoneMath.cpp, строка 25 · function

```
FFramingZone UE::Cameras::FFramingZone::FromRelativeMargins(const FVector2d & ScreenLocation,const FCameraFramingZone & Margins)
```

AST · строки 25–37

```
27 Объявляет — FFramingZone NewZone;
29 Записывает в NewZone.LeftBound значение ScreenLocation.X - Margins.Left
30 Записывает в NewZone.TopBound значение ScreenLocation.Y - Margins.Top
31 Записывает в NewZone.RightBound значение ScreenLocation.X + Margins.Right
32 Записывает в NewZone.BottomBound значение ScreenLocation.Y + Margins.Bottom
34 Вызывает NewZone.ClampBounds()
36 Возвращает NewZone
```

<a id="sym-105408"></a>

## UE::Cameras::FFramingZone::FromPoints

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraFramingZoneMath.cpp, строка 39 · function

```
FFramingZone UE::Cameras::FFramingZone::FromPoints(TConstArrayView<FVector2d> ScreenPoints)
```

AST · строки 39–64

```
41 Объявляет — FFramingZone NewZone;
43 Если (!ensure(ScreenPoints.Num() > 0))
45   Возвращает NewZone
48 Объявляет — const FVector2d& FirstPoint = ScreenPoints[0];
49 Записывает в NewZone.LeftBound значение FirstPoint.X
50 Записывает в NewZone.TopBound значение FirstPoint.Y
51 Записывает в NewZone.RightBound значение FirstPoint.X
52 Записывает в NewZone.BottomBound значение FirstPoint.Y
54 Цикл — for (int32 Index = 1; Index < ScreenPoints.Num(); ++Index)
56   Объявляет — const FVector2d& Point(ScreenPoints[Index]);
57   Записывает в NewZone.LeftBound значение FMath::Min(NewZone.LeftBound, Point.X)
58   Записывает в NewZone.TopBound значение FMath::Min(NewZone.TopBound, Point.Y)
59   Записывает в NewZone.RightBound значение FMath::Max(NewZone.RightBound, Point.X)
60   Записывает в NewZone.BottomBound значение FMath::Max(NewZone.BottomBound, Point.Y)
63 Возвращает NewZone
```

<a id="sym-105409"></a>

## UE::Cameras::FFramingZone::FFramingZone

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraFramingZoneMath.cpp, строка 66 · function

```
UE::Cameras::FFramingZone::FFramingZone()
```

AST · строки 66–72

```
68 Записывает в LeftBound значение 0
69 Записывает в TopBound значение 0
70 Записывает в RightBound значение 1
71 Записывает в BottomBound значение 1
```

<a id="sym-105410"></a>

## UE::Cameras::FFramingZone::IsValid

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraFramingZoneMath.cpp, строка 74 · function

```
bool UE::Cameras::FFramingZone::IsValid() const
```

AST · строки 74–82

```
76 Возвращает LeftBound >= 0 && LeftBound <= 1 && TopBound >= 0 && TopBound <= 1 && RightBound >= 0 && RightBound <= 1 && BottomBound >= 0 && BottomBound <= 1 && LeftBound <= RightBound && TopBound <= BottomBound
```

<a id="sym-105411"></a>

## UE::Cameras::FFramingZone::ClampBounds

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraFramingZoneMath.cpp, строка 84 · function

```
void UE::Cameras::FFramingZone::ClampBounds()
```

AST · строки 84–93

```
86 Записывает в LeftBound значение FMath::Clamp(LeftBound, 0.0, 1.0)
87 Записывает в TopBound значение FMath::Clamp(TopBound, 0.0, 1.0)
88 Записывает в RightBound значение FMath::Clamp(RightBound, 0.0, 1.0)
89 Записывает в BottomBound значение FMath::Clamp(BottomBound, 0.0, 1.0)
91 Записывает в RightBound значение FMath::Max(LeftBound, RightBound)
92 Записывает в BottomBound значение FMath::Max(TopBound, BottomBound)
```

<a id="sym-105412"></a>

## UE::Cameras::FFramingZone::ClampBounds

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraFramingZoneMath.cpp, строка 95 · function

```
void UE::Cameras::FFramingZone::ClampBounds(const FVector2d & MustContain)
```

AST · строки 95–101

```
97 Записывает в LeftBound значение FMath::Clamp(LeftBound, 0.0, MustContain.X)
98 Записывает в TopBound значение FMath::Clamp(TopBound, 0.0, MustContain.Y)
99 Записывает в RightBound значение FMath::Clamp(RightBound, MustContain.X, 1.0)
100 Записывает в BottomBound значение FMath::Clamp(BottomBound, MustContain.Y, 1.0)
```

<a id="sym-105413"></a>

## UE::Cameras::FFramingZone::ClampBounds

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraFramingZoneMath.cpp, строка 103 · function

```
void UE::Cameras::FFramingZone::ClampBounds(const FVector2d & MustContain,double Margin)
```

AST · строки 103–109

```
105 Записывает в LeftBound значение FMath::Clamp(LeftBound, 0.0, MustContain.X - Margin)
106 Записывает в TopBound значение FMath::Clamp(TopBound, 0.0, MustContain.Y - Margin)
107 Записывает в RightBound значение FMath::Clamp(RightBound, MustContain.X + Margin, 1.0)
108 Записывает в BottomBound значение FMath::Clamp(BottomBound, MustContain.Y + Margin, 1.0)
```

<a id="sym-105414"></a>

## UE::Cameras::FFramingZone::ClampBounds

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraFramingZoneMath.cpp, строка 111 · function

```
void UE::Cameras::FFramingZone::ClampBounds(const FFramingZone & MustContain)
```

AST · строки 111–117

```
113 Записывает в LeftBound значение FMath::Clamp(LeftBound, 0.0, MustContain.LeftBound)
114 Записывает в TopBound значение FMath::Clamp(TopBound, 0.0, MustContain.TopBound)
115 Записывает в RightBound значение FMath::Clamp(RightBound, MustContain.RightBound, 1.0)
116 Записывает в BottomBound значение FMath::Clamp(BottomBound, MustContain.BottomBound, 1.0)
```

<a id="sym-105415"></a>

## UE::Cameras::FFramingZone::Add

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraFramingZoneMath.cpp, строка 119 · function

```
void UE::Cameras::FFramingZone::Add(const FFramingZone & Other)
```

AST · строки 119–125

```
121 Записывает в LeftBound значение FMath::Min(LeftBound, Other.LeftBound)
122 Записывает в TopBound значение FMath::Min(TopBound, Other.TopBound)
123 Записывает в RightBound значение FMath::Max(RightBound, Other.RightBound)
124 Записывает в BottomBound значение FMath::Max(BottomBound, Other.BottomBound)
```

<a id="sym-105416"></a>

## UE::Cameras::FFramingZone::Contains

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraFramingZoneMath.cpp, строка 127 · function

```
bool UE::Cameras::FFramingZone::Contains(const FVector2d & Point) const
```

AST · строки 127–131

```
129 Возвращает Point.X >= LeftBound && Point.X <= RightBound && Point.Y >= TopBound && Point.Y <= BottomBound
```

<a id="sym-105417"></a>

## UE::Cameras::FFramingZone::ComputeClosestIntersection

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraFramingZoneMath.cpp, строка 133 · function

```
FVector2d UE::Cameras::FFramingZone::ComputeClosestIntersection(const FVector2d & Origin,const FVector2d & LineDir,bool bLineDirIsNormalized) const
```

AST · строки 133–222

```
155 Объявляет — TArray<FVector2d, TInlineAllocator<2>> Intersections;
156 Объявляет — const FVector2d Dir = bLineDirIsNormalized ? LineDir : LineDir.GetSafeNormal();
159 Если (Dir.Y != 0)
161   Объявляет — const double Slope = (Dir.X / Dir.Y);
164   Объявляет — FVector2d Intersection(0, TopBound);
165   Записывает в Intersection.X значение Origin.X + (TopBound - Origin.Y) * Slope
166   Если (Intersection.X >= LeftBound && Intersection.X <= RightBound)
168     Вызывает Intersections.Add(Intersection)
173   Объявляет — FVector2d Intersection(0, BottomBound);
174   Записывает в Intersection.X значение Origin.X + (BottomBound - Origin.Y) * Slope
175   Если (Intersection.X >= LeftBound && Intersection.X <= RightBound)
177     Вызывает Intersections.Add(Intersection)
182 Если (Dir.X != 0)
184   Объявляет — const double Slope = (Dir.Y / Dir.X);
187   Объявляет — FVector2d Intersection(LeftBound, 0);
188   Записывает в Intersection.Y значение Origin.Y + (LeftBound - Origin.X) * Slope
189   Если (Intersection.Y >= TopBound && Intersection.Y <= BottomBound)
191     Вызывает Intersections.Add(Intersection)
196   Объявляет — FVector2d Intersection(RightBound, 0);
197   Записывает в Intersection.Y значение Origin.Y + (RightBound - Origin.X) * Slope
198   Если (Intersection.Y >= TopBound && Intersection.Y <= BottomBound)
200     Вызывает Intersections.Add(Intersection)
205 Объявляет — const int32 NumIntersections = Intersections.Num();
206 Вызывает ensure(NumIntersections > 0 && NumIntersections <= 2)
207 Если (NumIntersections > 0)
209   Если (NumIntersections > 1)
211     Вызывает Algo::SortBy(Intersections, [Origin](const FVector2d& Intersection) { return FVector2d::DistSquared(Origin, Intersection); })
216   Возвращает Intersections[0]
218 Иначе
220   Возвращает FVector2d::ZeroVector
```

<a id="sym-105418"></a>

## UE::Cameras::FFramingZone::ComputeClosestIntersection::__anon13d6c73e0102

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraFramingZoneMath.cpp, строка 212 · function

```
UE::Cameras::FFramingZone::ComputeClosestIntersection::__anon13d6c73e0102(const FVector2d& Intersection)
```

Лямбда AST · строки 212–214

```
211 Захват лямбды — [Origin]
213 Возвращает FVector2d::DistSquared(Origin, Intersection)
```

<a id="sym-105419"></a>

## UE::Cameras::FFramingZone::GetNormalizedBounds

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraFramingZoneMath.cpp, строка 224 · function

```
FVector4d UE::Cameras::FFramingZone::GetNormalizedBounds() const
```

AST · строки 224–233

```
228 Возвращает FVector4d( GetNormalizedBound(LeftBound), GetNormalizedBound(TopBound), GetNormalizedBound(RightBound), GetNormalizedBound(BottomBound))
```

<a id="sym-105420"></a>

## UE::Cameras::FFramingZone::GetNormalizedBound

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraFramingZoneMath.cpp, строка 235 · function

```
double UE::Cameras::FFramingZone::GetNormalizedBound(double Bound)
```

AST · строки 235–238

```
237 Возвращает (Bound - 0.5) * 2.0
```

<a id="sym-105421"></a>

## UE::Cameras::FFramingZone::GetCanvasPosition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraFramingZoneMath.cpp, строка 240 · function

```
FVector2d UE::Cameras::FFramingZone::GetCanvasPosition(const FVector2d & CanvasSize) const
```

Возвращает результат FVector2d с аргументами LeftBound * CanvasSize.X, TopBound * CanvasSize.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–243

```
242 Возвращает FVector2d(LeftBound * CanvasSize.X, TopBound * CanvasSize.Y)
```

<a id="sym-105422"></a>

## UE::Cameras::FFramingZone::GetCanvasSize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraFramingZoneMath.cpp, строка 245 · function

```
FVector2d UE::Cameras::FFramingZone::GetCanvasSize(const FVector2d & CanvasSize) const
```

AST · строки 245–248

```
247 Возвращает FVector2d((RightBound - LeftBound) * CanvasSize.X, (BottomBound - TopBound) * CanvasSize.Y)
```

<a id="sym-105423"></a>

## UE::Cameras::FFramingZone::Serialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraFramingZoneMath.cpp, строка 250 · function

```
void UE::Cameras::FFramingZone::Serialize(FArchive & Ar)
```

AST · строки 250–256

```
252 Операция — Ar << LeftBound
253 Операция — Ar << TopBound
254 Операция — Ar << RightBound
255 Операция — Ar << BottomBound
```

<a id="sym-105424"></a>

## UE::Cameras::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraFramingZoneMath.cpp, строка 258 · function

```
FArchive & UE::Cameras::operator <<(FArchive & Ar,FFramingZone & FramingZone)
```

Границы Ctags · строки 258–262

```
260 Вызывает FramingZone.Serialize(Ar)
261 Возвращает Ar
```

<a id="sym-105425"></a>

## UE::Cameras::FCameraNodeSpaceParams::FCameraNodeSpaceParams

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraNodeSpaceMath.cpp, строка 19 · function

```
UE::Cameras::FCameraNodeSpaceParams::FCameraNodeSpaceParams(const FCameraNodeEvaluationParams & InEvaluationParams,const FCameraNodeEvaluationResult & InEvaluationResult)
```

AST · строки 19–23

```
20 Инициализирует — : EvaluationParams(InEvaluationParams) , EvaluationResult(InEvaluationResult)
22 Пустое тело функции.
```

<a id="sym-105426"></a>

## UE::Cameras::FCameraNodeSpaceParams::GetActiveContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraNodeSpaceMath.cpp, строка 25 · function

```
TSharedPtr<const FCameraEvaluationContext> UE::Cameras::FCameraNodeSpaceParams::GetActiveContext() const
```

AST · строки 25–33

```
27 Если (ensure(EvaluationParams.Evaluator))
29   Объявляет — const FCameraEvaluationContextStack& ContextStack = EvaluationParams.Evaluator->GetEvaluationContextStack();
30   Возвращает ContextStack.GetActiveContext()
32 Возвращает nullptr
```

<a id="sym-105427"></a>

## UE::Cameras::FCameraNodeSpaceParams::GetOwningContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraNodeSpaceMath.cpp, строка 35 · function

```
TSharedPtr<const FCameraEvaluationContext> UE::Cameras::FCameraNodeSpaceParams::GetOwningContext() const
```

AST · строки 35–38

```
37 Возвращает EvaluationParams.EvaluationContext
```

<a id="sym-105428"></a>

## UE::Cameras::FCameraNodeSpaceParams::FindPivotTransform

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraNodeSpaceMath.cpp, строка 40 · function

```
bool UE::Cameras::FCameraNodeSpaceParams::FindPivotTransform(FTransform3d & OutPivotTransform) const
```

AST · строки 40–54

```
42 Объявляет — const FBuiltInCameraVariables& BuiltInVariables = FBuiltInCameraVariables::Get();
43 Объявляет — TArrayView<const FCameraRigJoint> Joints = EvaluationResult.CameraRigJoints.GetJoints();
44 Объявляет — const FCameraRigJoint* PivotJoint = Joints.FindByPredicate([&BuiltInVariables](const FCameraRigJoint& Joint) { return Joint.VariableID == BuiltInVariables.YawPitchDefinition; });
48 Если (PivotJoint)
50   Записывает в OutPivotTransform значение PivotJoint->Transform
51   Возвращает true
53 Возвращает false
```

<a id="sym-105429"></a>

## UE::Cameras::FCameraNodeSpaceParams::FindPivotTransform::__anonaf7386900102

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraNodeSpaceMath.cpp, строка 45 · function

```
UE::Cameras::FCameraNodeSpaceParams::FindPivotTransform::__anonaf7386900102(const FCameraRigJoint& Joint)
```

Лямбда AST · строки 45–47

```
44 Захват лямбды — [&BuiltInVariables]
46 Возвращает Joint.VariableID == BuiltInVariables.YawPitchDefinition
```

<a id="sym-105430"></a>

## UE::Cameras::FCameraNodeSpaceMath::GetCameraNodeOriginPosition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraNodeSpaceMath.cpp, строка 56 · function

```
bool UE::Cameras::FCameraNodeSpaceMath::GetCameraNodeOriginPosition(const FCameraNodeEvaluationParams & Params,const FCameraNodeEvaluationResult & Result,ECameraNodeOriginPosition InOriginPosition,FVector3d & OutOrigin)
```

AST · строки 56–60

```
58 Объявляет — FCameraNodeSpaceParams SpaceParams(Params, Result);
59 Возвращает GetCameraNodeOriginPosition(SpaceParams, InOriginPosition, OutOrigin)
```

<a id="sym-105431"></a>

## UE::Cameras::FCameraNodeSpaceMath::GetCameraNodeOriginPosition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraNodeSpaceMath.cpp, строка 62 · function

```
bool UE::Cameras::FCameraNodeSpaceMath::GetCameraNodeOriginPosition(const FCameraNodeSpaceParams & Params,ECameraNodeOriginPosition InOriginPosition,FVector3d & OutOrigin)
```

AST · строки 62–122

```
64 Выбор ветви — switch (InOriginPosition)
66   Ветка ECameraNodeOriginPosition::CameraPose
68     Записывает в OutOrigin значение Params.EvaluationResult.CameraPose.GetLocation()
69     Возвращает true
71   Ветка ECameraNodeOriginPosition::ActiveContext
72     Если (TSharedPtr<const FCameraEvaluationContext> ActiveContext = Params.GetActiveContext())
74       Объявляет — const FCameraNodeEvaluationResult& InitialResult = ActiveContext->GetInitialResult();
75       Записывает в OutOrigin значение InitialResult.CameraPose.GetLocation()
76       Возвращает true
78     Выходит из ближайшего цикла или switch — break;
79   Ветка ECameraNodeOriginPosition::OwningContext
80     Если (TSharedPtr<const FCameraEvaluationContext> OwningContext = Params.GetOwningContext())
82       Объявляет — const FCameraNodeEvaluationResult& InitialResult = OwningContext->GetInitialResult();
83       Записывает в OutOrigin значение InitialResult.CameraPose.GetLocation()
84       Возвращает true
86     Выходит из ближайшего цикла или switch — break;
87   Ветка ECameraNodeOriginPosition::Pivot
89     Объявляет — FTransform PivotTransform;
90     Если (Params.FindPivotTransform(PivotTransform))
92       Записывает в OutOrigin значение PivotTransform.GetLocation()
93       Возвращает true
95     Иначе
95       Если (TSharedPtr<const FCameraEvaluationContext> ActiveContext = Params.GetActiveContext())
97         Объявляет — const FCameraNodeEvaluationResult& InitialResult = ActiveContext->GetInitialResult();
98         Записывает в OutOrigin значение InitialResult.CameraPose.GetLocation()
99         Возвращает true
102     Выходит из ближайшего цикла или switch — break;
103   Ветка ECameraNodeOriginPosition::Pawn
104     Если (TSharedPtr<const FCameraEvaluationContext> ActiveContext = Params.GetActiveContext())
106       Если (APlayerController* PlayerController = ActiveContext->GetPlayerController())
108         Если (APawn* Pawn = PlayerController->GetPawnOrSpectator())
110           Записывает в OutOrigin значение Pawn->GetActorTransform().GetLocation()
111           Возвращает true
115     Выходит из ближайшего цикла или switch — break;
116   Ветка default
117     Вызывает ensureMsgf(false, TEXT("Unsupported camera node space."))
118     Выходит из ближайшего цикла или switch — break;
121 Возвращает false
```

<a id="sym-105432"></a>

## UE::Cameras::FCameraNodeSpaceMath::GetCameraNodeSpaceTransform

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraNodeSpaceMath.cpp, строка 124 · function

```
bool UE::Cameras::FCameraNodeSpaceMath::GetCameraNodeSpaceTransform(const FCameraNodeEvaluationParams & Params,const FCameraNodeEvaluationResult & Result,ECameraNodeSpace InSpace,FTransform3d & OutTransform)
```

AST · строки 124–128

```
126 Объявляет — FCameraNodeSpaceParams SpaceParams(Params, Result);
127 Возвращает GetCameraNodeSpaceTransform(SpaceParams, InSpace, OutTransform)
```

<a id="sym-105433"></a>

## UE::Cameras::FCameraNodeSpaceMath::GetCameraNodeSpaceTransform

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraNodeSpaceMath.cpp, строка 130 · function

```
bool UE::Cameras::FCameraNodeSpaceMath::GetCameraNodeSpaceTransform(const FCameraNodeSpaceParams & Params,ECameraNodeSpace InSpace,FTransform3d & OutTransform)
```

AST · строки 130–195

```
132 Выбор ветви — switch (InSpace)
134   Ветка ECameraNodeSpace::CameraPose
136     Записывает в OutTransform значение Params.EvaluationResult.CameraPose.GetTransform()
137     Возвращает true
139   Ветка ECameraNodeSpace::ActiveContext
140     Если (TSharedPtr<const FCameraEvaluationContext> ActiveContext = Params.GetActiveContext())
142       Объявляет — const FCameraNodeEvaluationResult& InitialResult = ActiveContext->GetInitialResult();
143       Записывает в OutTransform значение InitialResult.CameraPose.GetTransform()
144       Возвращает true
146     Выходит из ближайшего цикла или switch — break;
147   Ветка ECameraNodeSpace::OwningContext
148     Если (TSharedPtr<const FCameraEvaluationContext> OwningContext = Params.GetOwningContext())
150       Объявляет — const FCameraNodeEvaluationResult& InitialResult = OwningContext->GetInitialResult();
151       Записывает в OutTransform значение InitialResult.CameraPose.GetTransform()
152       Возвращает true
154     Выходит из ближайшего цикла или switch — break;
155   Ветка ECameraNodeSpace::Pivot
157     Объявляет — FTransform PivotTransform;
158     Если (Params.FindPivotTransform(PivotTransform))
160       Записывает в OutTransform значение PivotTransform
161       Возвращает true
163     Иначе
163       Если (TSharedPtr<const FCameraEvaluationContext> ActiveContext = Params.GetActiveContext())
165         Объявляет — const FCameraNodeEvaluationResult& InitialResult = ActiveContext->GetInitialResult();
166         Записывает в OutTransform значение InitialResult.CameraPose.GetTransform()
167         Возвращает true
170     Выходит из ближайшего цикла или switch — break;
171   Ветка ECameraNodeSpace::Pawn
172     Если (TSharedPtr<const FCameraEvaluationContext> ActiveContext = Params.GetActiveContext())
174       Если (APlayerController* PlayerController = ActiveContext->GetPlayerController())
176         Если (APawn* Pawn = PlayerController->GetPawnOrSpectator())
178           Записывает в OutTransform значение Pawn->GetActorTransform()
179           Возвращает true
183     Выходит из ближайшего цикла или switch — break;
184   Ветка ECameraNodeSpace::World
186     Записывает в OutTransform значение FTransform3d::Identity
187     Возвращает true
189   Ветка default
190     Вызывает ensureMsgf(false, TEXT("Unsupported camera node space."))
191     Выходит из ближайшего цикла или switch — break;
194 Возвращает false
```

<a id="sym-105434"></a>

## UE::Cameras::FCameraNodeSpaceMath::OffsetCameraNodeSpacePosition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraNodeSpaceMath.cpp, строка 197 · function

```
bool UE::Cameras::FCameraNodeSpaceMath::OffsetCameraNodeSpacePosition(const FCameraNodeEvaluationParams & Params,const FCameraNodeEvaluationResult & Result,const FVector3d & InPosition,const FVector3d & InOffset,ECameraNodeSpace InSpace,FVector3d & OutPosition)
```

AST · строки 197–201

```
199 Объявляет — FCameraNodeSpaceParams SpaceParams(Params, Result);
200 Возвращает OffsetCameraNodeSpacePosition(SpaceParams, InPosition, InOffset, InSpace, OutPosition)
```

<a id="sym-105435"></a>

## UE::Cameras::FCameraNodeSpaceMath::OffsetCameraNodeSpacePosition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraNodeSpaceMath.cpp, строка 203 · function

```
bool UE::Cameras::FCameraNodeSpaceMath::OffsetCameraNodeSpacePosition(const FCameraNodeSpaceParams & Params,const FVector3d & InPosition,const FVector3d & InOffset,ECameraNodeSpace InSpace,FVector3d & OutPosition)
```

AST · строки 203–279

```
205 Объявляет — FVector3d WorldOffset = FVector3d::ZeroVector;
206 Объявляет — bool bGotWorldOffset = false;
208 Выбор ветви — switch (InSpace)
210   Ветка ECameraNodeSpace::CameraPose
212     Записывает в WorldOffset значение Params.EvaluationResult.CameraPose.GetRotation().RotateVector(InOffset)
213     Записывает в bGotWorldOffset значение true
215     Выходит из ближайшего цикла или switch — break;
216   Ветка ECameraNodeSpace::ActiveContext
217     Если (TSharedPtr<const FCameraEvaluationContext> ActiveContext = Params.GetActiveContext())
219       Объявляет — const FCameraNodeEvaluationResult& InitialResult = ActiveContext->GetInitialResult();
220       Записывает в WorldOffset значение InitialResult.CameraPose.GetRotation().RotateVector(InOffset)
221       Записывает в bGotWorldOffset значение true
223     Выходит из ближайшего цикла или switch — break;
224   Ветка ECameraNodeSpace::OwningContext
225     Если (TSharedPtr<const FCameraEvaluationContext> OwningContext = Params.GetOwningContext())
227       Объявляет — const FCameraNodeEvaluationResult& InitialResult = OwningContext->GetInitialResult();
228       Записывает в WorldOffset значение InitialResult.CameraPose.GetRotation().RotateVector(InOffset)
229       Записывает в bGotWorldOffset значение true
231     Выходит из ближайшего цикла или switch — break;
232   Ветка ECameraNodeSpace::Pivot
234     Объявляет — FTransform PivotTransform;
235     Если (Params.FindPivotTransform(PivotTransform))
237       Записывает в WorldOffset значение PivotTransform.TransformVectorNoScale(InOffset)
238       Записывает в bGotWorldOffset значение true
240     Иначе
240       Если (TSharedPtr<const FCameraEvaluationContext> ActiveContext = Params.GetActiveContext())
242         Объявляет — const FCameraNodeEvaluationResult& InitialResult = ActiveContext->GetInitialResult();
243         Записывает в WorldOffset значение InitialResult.CameraPose.GetRotation().RotateVector(InOffset)
244         Записывает в bGotWorldOffset значение true
247     Выходит из ближайшего цикла или switch — break;
248   Ветка ECameraNodeSpace::Pawn
249     Если (TSharedPtr<const FCameraEvaluationContext> ActiveContext = Params.GetActiveContext())
251       Если (APlayerController* PlayerController = ActiveContext->GetPlayerController())
253         Если (APawn* Pawn = PlayerController->GetPawnOrSpectator())
255           Объявляет — const FTransform3d& PawnTransform = Pawn->GetActorTransform();
256           Записывает в WorldOffset значение PawnTransform.TransformVectorNoScale(InOffset)
257           Записывает в bGotWorldOffset значение true
261     Выходит из ближайшего цикла или switch — break;
262   Ветка ECameraNodeSpace::World
264     Записывает в WorldOffset значение InOffset
265     Записывает в bGotWorldOffset значение true
267     Выходит из ближайшего цикла или switch — break;
268   Ветка default
269     Вызывает ensureMsgf(false, TEXT("Unsupported camera node space."))
270     Выходит из ближайшего цикла или switch — break;
273 Если (bGotWorldOffset)
275   Записывает в OutPosition значение InPosition + WorldOffset
278 Возвращает bGotWorldOffset
```

<a id="sym-105436"></a>

## UE::Cameras::FCameraNodeSpaceMath::OffsetCameraNodeSpaceTransform

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraNodeSpaceMath.cpp, строка 281 · function

```
bool UE::Cameras::FCameraNodeSpaceMath::OffsetCameraNodeSpaceTransform(const FCameraNodeSpaceParams & Params,const FTransform3d & InTransform,const FVector3d & InLocationOffset,const FRotator3d & InRotationOffset,ECameraNodeSpace InSpace,FTransform3d & OutTransform)
```

AST · строки 281–358

```
283 Объявляет — FTransform3d LocalSpace;
284 Объявляет — bool bApplyLocalSpaceTransform = true;
285 Объявляет — bool bIsValid = false;
287 Выбор ветви — switch (InSpace)
289   Ветка ECameraNodeSpace::CameraPose
290   Ветка default
292     Записывает в OutTransform значение FTransform3d(InRotationOffset, InLocationOffset) * InTransform
293     Записывает в bApplyLocalSpaceTransform значение false
294     Записывает в bIsValid значение true
296     Выходит из ближайшего цикла или switch — break;
297   Ветка ECameraNodeSpace::ActiveContext
298     Если (TSharedPtr<const FCameraEvaluationContext> ActiveContext = Params.GetActiveContext())
300       Объявляет — const FCameraNodeEvaluationResult& InitialResult = ActiveContext->GetInitialResult();
301       Записывает в LocalSpace значение InitialResult.CameraPose.GetTransform()
302       Записывает в bIsValid значение true
304     Выходит из ближайшего цикла или switch — break;
305   Ветка ECameraNodeSpace::OwningContext
306     Если (TSharedPtr<const FCameraEvaluationContext> OwningContext = Params.GetOwningContext())
308       Объявляет — const FCameraNodeEvaluationResult& InitialResult = OwningContext->GetInitialResult();
309       Записывает в LocalSpace значение InitialResult.CameraPose.GetTransform()
310       Записывает в bIsValid значение true
312     Выходит из ближайшего цикла или switch — break;
313   Ветка ECameraNodeSpace::Pivot
315     Объявляет — FTransform PivotTransform;
316     Если (Params.FindPivotTransform(PivotTransform))
318       Записывает в LocalSpace значение PivotTransform
319       Записывает в bIsValid значение true
321     Иначе
321       Если (TSharedPtr<const FCameraEvaluationContext> ActiveContext = Params.GetActiveContext())
323         Объявляет — const FCameraNodeEvaluationResult& InitialResult = ActiveContext->GetInitialResult();
324         Записывает в LocalSpace значение InitialResult.CameraPose.GetTransform()
325         Записывает в bIsValid значение true
328     Выходит из ближайшего цикла или switch — break;
329   Ветка ECameraNodeSpace::World
331     Записывает в OutTransform значение InTransform
332     Вызывает OutTransform.SetTranslation(InLocationOffset + InTransform.GetTranslation())
333     Вызывает OutTransform.SetRotation(InRotationOffset.Quaternion() * InTransform.GetRotation())
334     Записывает в bApplyLocalSpaceTransform значение false
335     Записывает в bIsValid значение true
337     Выходит из ближайшего цикла или switch — break;
340 Если (bIsValid && bApplyLocalSpaceTransform)
342   Объявляет — const FVector3d WorldTranslationOffset = LocalSpace.TransformVector(InLocationOffset);
344   Объявляет — const FVector3d ContextForward = LocalSpace.GetUnitAxis(EAxis::X);
345   Объявляет — const FVector3d ContextRight = LocalSpace.GetUnitAxis(EAxis::Y);
346   Объявляет — const FVector3d ContextUp = LocalSpace.GetUnitAxis(EAxis::Z);
347   Объявляет — const FQuat WorldRotationOffset = FQuat(ContextUp, FMath::DegreesToRadians(InRotationOffset.Yaw)) * FQuat(ContextRight, -FMath::DegreesToRadians(InRotationOffset.Pitch)) * FQuat(ContextForward, -FMath::DegreesToRadians(InRotationOffset.Roll));
352   Записывает в OutTransform значение InTransform
353   Вызывает OutTransform.SetTranslation(WorldTranslationOffset + InTransform.GetTranslation())
354   Вызывает OutTransform.SetRotation(WorldRotationOffset * InTransform.GetRotation())
357 Возвращает bIsValid
```

<a id="sym-105437"></a>

## UE::Cameras::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraPoseMath.cpp, строка 18 · function

```
FArchive & UE::Cameras::operator <<(FArchive & Ar,FCameraFieldsOfView & FieldsOfView)
```

Границы Ctags · строки 18–23

```
20 Операция — Ar << FieldsOfView.HorizontalFieldOfView
21 Операция — Ar << FieldsOfView.VerticalFieldOfView
22 Возвращает Ar
```

<a id="sym-105438"></a>

## UE::Cameras::FCameraPoseMath::GetEffectiveFieldsOfView

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraPoseMath.cpp, строка 25 · function

```
FCameraFieldsOfView UE::Cameras::FCameraPoseMath::GetEffectiveFieldsOfView(const FCameraPose & CameraPose)
```

AST · строки 25–28

```
27 Возвращает GetEffectiveFieldsOfView(CameraPose, CameraPose.GetSensorAspectRatio(), CameraPose.GetEffectiveAspectRatioAxisConstraint())
```

<a id="sym-105439"></a>

## UE::Cameras::FCameraPoseMath::GetEffectiveFieldsOfView

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraPoseMath.cpp, строка 30 · function

```
FCameraFieldsOfView UE::Cameras::FCameraPoseMath::GetEffectiveFieldsOfView(const FCameraPose & CameraPose,TSharedPtr<const FCameraEvaluationContext> EvaluationContext)
```

AST · строки 30–35

```
32 Объявляет — const double AspectRatio = GetEffectiveAspectRatio(CameraPose, EvaluationContext);
33 Объявляет — EAspectRatioAxisConstraint DefaultAspectRatioAxisConstraint = GetDefaultAspectRatioAxisConstraint(EvaluationContext);
34 Возвращает GetEffectiveFieldsOfView(CameraPose, AspectRatio, DefaultAspectRatioAxisConstraint)
```

<a id="sym-105440"></a>

## UE::Cameras::FCameraPoseMath::GetEffectiveFieldsOfView

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraPoseMath.cpp, строка 37 · function

```
FCameraFieldsOfView UE::Cameras::FCameraPoseMath::GetEffectiveFieldsOfView(const FCameraPose & CameraPose,double ActualAspectRatio,EAspectRatioAxisConstraint DefaultAspectRatioAxisConstraint)
```

AST · строки 37–94

```
39 Объявляет — const double HorizontalFOV = CameraPose.GetEffectiveFieldOfView();
40 Объявляет — const double IdealAspectRatio = CameraPose.GetSensorAspectRatio();
43 Объявляет — const EAspectRatioAxisConstraint Constraint(CameraPose.GetEffectiveAspectRatioAxisConstraint(DefaultAspectRatioAxisConstraint));
44 Если (Constraint == AspectRatio_MaintainYFOV || (Constraint == AspectRatio_MajorAxisFOV && ActualAspectRatio < 1.0))
46   Объявляет — FCameraFieldsOfView FOVs;
73   Объявляет — const double TanHorizontalHalfFOV = FMath::Tan(FMath::DegreesToRadians(HorizontalFOV / 2.0));
74   Объявляет — const double TanVerticalHalfFOV = TanHorizontalHalfFOV / IdealAspectRatio;
75   Объявляет — const double VerticalHalfFOV = FMath::Atan(TanVerticalHalfFOV);
76   Объявляет — const double HorizontalHalfFOV = FMath::Atan(TanVerticalHalfFOV * ActualAspectRatio);
78   Записывает в FOVs.HorizontalFieldOfView значение FMath::RadiansToDegrees(2.0 * HorizontalHalfFOV)
79   Записывает в FOVs.VerticalFieldOfView значение FMath::RadiansToDegrees(2.0 * VerticalHalfFOV)
81   Возвращает FOVs
83 Иначе
86   Объявляет — FCameraFieldsOfView FOVs;
88   Записывает в FOVs.HorizontalFieldOfView значение HorizontalFOV
89   Записывает в FOVs.VerticalFieldOfView значение FMath::RadiansToDegrees(2.0 * FMath::Atan( FMath::Tan(FMath::DegreesToRadians(HorizontalFOV / 2.0)) / ActualAspectRatio))
92   Возвращает FOVs
```

<a id="sym-105441"></a>

## UE::Cameras::FCameraPoseMath::GetEffectiveAspectRatio

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraPoseMath.cpp, строка 96 · function

```
double UE::Cameras::FCameraPoseMath::GetEffectiveAspectRatio(const FCameraPose & CameraPose,TSharedPtr<const FCameraEvaluationContext> EvaluationContext)
```

AST · строки 96–114

```
98 Если (CameraPose.GetConstrainAspectRatio() || !EvaluationContext)
100   Возвращает CameraPose.GetSensorAspectRatio()
102 Иначе
104   Объявляет — FIntPoint ViewportSize = EvaluationContext->GetViewportSize();
105   Если (ViewportSize.X > 0 && ViewportSize.Y > 0)
107     Возвращает (double)ViewportSize.X / (double)ViewportSize.Y
109   Иначе
111     Возвращает CameraPose.GetSensorAspectRatio()
```

<a id="sym-105442"></a>

## UE::Cameras::FCameraPoseMath::GetDefaultAspectRatioAxisConstraint

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraPoseMath.cpp, строка 116 · function

```
EAspectRatioAxisConstraint UE::Cameras::FCameraPoseMath::GetDefaultAspectRatioAxisConstraint(TSharedPtr<const FCameraEvaluationContext> EvaluationContext)
```

AST · строки 116–130

```
118 Если (EvaluationContext)
120   Если (APlayerController* PlayerController = EvaluationContext->GetPlayerController())
122     Если (ULocalPlayer* LocalPlayer = PlayerController->GetLocalPlayer())
124       Возвращает LocalPlayer->AspectRatioAxisConstraint
129 Возвращает EAspectRatioAxisConstraint::AspectRatio_MaintainXFOV
```

<a id="sym-105443"></a>

## UE::Cameras::FCameraPoseMath::BuildProjectionData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraPoseMath.cpp, строка 132 · function

```
void UE::Cameras::FCameraPoseMath::BuildProjectionData(const FCameraPose & CameraPose,TSharedPtr<const FCameraEvaluationContext> EvaluationContext,FSceneViewProjectionData & OutProjectionData)
```

AST · строки 132–160

```
138 Объявляет — static const FIntPoint DefaultViewportSize(1920, 1080);
139 Объявляет — EAspectRatioAxisConstraint DefaultAspectRatioAxisConstraint = AspectRatio_MaintainXFOV;
141 Объявляет — FIntPoint ViewportSize(EForceInit::ForceInit);
142 Если (EvaluationContext)
144   Записывает в ViewportSize значение EvaluationContext->GetViewportSize()
146   Если (APlayerController* PlayerController = EvaluationContext->GetPlayerController())
148     Если (ULocalPlayer* LocalPlayer = PlayerController->GetLocalPlayer())
150       Записывает в DefaultAspectRatioAxisConstraint значение LocalPlayer->AspectRatioAxisConstraint
154 Если (ViewportSize.X == 0 || ViewportSize.Y == 0)
156   Записывает в ViewportSize значение DefaultViewportSize
159 Вызывает BuildProjectionData(CameraPose, ViewportSize, DefaultAspectRatioAxisConstraint, OutProjectionData)
```

<a id="sym-105444"></a>

## UE::Cameras::FCameraPoseMath::BuildProjectionData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraPoseMath.cpp, строка 162 · function

```
void UE::Cameras::FCameraPoseMath::BuildProjectionData(const FCameraPose & CameraPose,const FIntPoint & ViewportSize,EAspectRatioAxisConstraint DefaultAspectRatioAxisConstraint,FSceneViewProjectionData & OutProjectionData)
```

AST · строки 162–185

```
168 Объявляет — FMinimalViewInfo ViewInfo;
169 Вызывает CameraPose.GetViewInfo(ViewInfo)
171 Объявляет — const FIntRect ViewportRect(FIntPoint::ZeroValue, ViewportSize);
172 Вызывает OutProjectionData.SetViewRectangle(ViewportRect)
174 Записывает в OutProjectionData.ViewOrigin значение ViewInfo.Location
175 Записывает в OutProjectionData.ViewRotationMatrix значение FInverseRotationMatrix(ViewInfo.Rotation) * FMatrix( FPlane(0, 0, 1, 0), FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, 0, 1))
180 Вызывает FMinimalViewInfo::CalculateProjectionMatrixGivenViewRectangle( ViewInfo, DefaultAspectRatioAxisConstraint, ViewportRect, OutProjectionData)
183 Вызывает ensure(!OutProjectionData.ProjectionMatrix.ContainsNaN())
184 Вызывает ensure(!OutProjectionData.ViewRotationMatrix.ContainsNaN())
```

<a id="sym-105445"></a>

## UE::Cameras::FCameraPoseMath::BuildProjectionMatrix

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraPoseMath.cpp, строка 187 · function

```
FMatrix UE::Cameras::FCameraPoseMath::BuildProjectionMatrix(const FCameraPose & CameraPose,TSharedPtr<const FCameraEvaluationContext> EvaluationContext)
```

AST · строки 187–194

```
191 Объявляет — FSceneViewProjectionData ProjectionData;
192 Вызывает BuildProjectionData(CameraPose, EvaluationContext, ProjectionData)
193 Возвращает ProjectionData.ProjectionMatrix
```

<a id="sym-105446"></a>

## UE::Cameras::FCameraPoseMath::BuildViewProjectionMatrix

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraPoseMath.cpp, строка 196 · function

```
FMatrix UE::Cameras::FCameraPoseMath::BuildViewProjectionMatrix(const FCameraPose & CameraPose,TSharedPtr<const FCameraEvaluationContext> EvaluationContext)
```

AST · строки 196–203

```
200 Объявляет — FSceneViewProjectionData ProjectionData;
201 Вызывает BuildProjectionData(CameraPose, EvaluationContext, ProjectionData)
202 Возвращает ProjectionData.ComputeViewProjectionMatrix()
```

<a id="sym-105447"></a>

## UE::Cameras::FCameraPoseMath::BuildLocalViewProjectionMatrix

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraPoseMath.cpp, строка 205 · function

```
FMatrix UE::Cameras::FCameraPoseMath::BuildLocalViewProjectionMatrix(const FCameraPose & CameraPose,TSharedPtr<const FCameraEvaluationContext> EvaluationContext)
```

AST · строки 205–216

```
209 Объявляет — FCameraPose IdentityPose(CameraPose);
210 Вызывает IdentityPose.SetLocation(FVector3d::ZeroVector)
211 Вызывает IdentityPose.SetRotation(FRotator3d::ZeroRotator)
213 Объявляет — FSceneViewProjectionData ProjectionData;
214 Вызывает BuildProjectionData(IdentityPose, EvaluationContext, ProjectionData)
215 Возвращает ProjectionData.ComputeViewProjectionMatrix()
```

<a id="sym-105448"></a>

## UE::Cameras::FCameraPoseMath::ProjectWorldToScreen

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraPoseMath.cpp, строка 218 · function

```
TOptional<FVector2d> UE::Cameras::FCameraPoseMath::ProjectWorldToScreen(const FCameraPose & CameraPose,TSharedPtr<const FCameraEvaluationContext> EvaluationContext,const FVector3d & WorldLocation,bool bForceLocationInsideFrustum)
```

AST · строки 218–225

```
223 Объявляет — const FMatrix ViewProjectionMatrix = BuildViewProjectionMatrix(CameraPose, EvaluationContext);
224 Возвращает ProjectToScreen(ViewProjectionMatrix, WorldLocation, bForceLocationInsideFrustum)
```

<a id="sym-105449"></a>

## UE::Cameras::FCameraPoseMath::ProjectCameraToScreen

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraPoseMath.cpp, строка 227 · function

```
TOptional<FVector2d> UE::Cameras::FCameraPoseMath::ProjectCameraToScreen(const FCameraPose & CameraPose,TSharedPtr<const FCameraEvaluationContext> EvaluationContext,const FVector3d & CameraSpaceLocation,bool bForceLocationInsideFrustum)
```

AST · строки 227–234

```
232 Объявляет — const FMatrix ProjectionMatrix = BuildProjectionMatrix(CameraPose, EvaluationContext);
233 Возвращает ProjectToScreen(ProjectionMatrix, CameraSpaceLocation, bForceLocationInsideFrustum)
```

<a id="sym-105450"></a>

## UE::Cameras::FCameraPoseMath::ProjectToScreen

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraPoseMath.cpp, строка 236 · function

```
TOptional<FVector2d> UE::Cameras::FCameraPoseMath::ProjectToScreen(const FMatrix & ViewProjectionMatrix,const FVector3d & Location,bool bForceLocationInsideFrustum)
```

AST · строки 236–267

```
239 Объявляет — const FVector4d ProjectedLocation = ViewProjectionMatrix.TransformFVector4(FVector4(Location, 1.0));
242 Объявляет — const bool bIsInsideFrustum = (ProjectedLocation.W > 0);
243 Объявляет — double W = ProjectedLocation.W;
244 Если (!bIsInsideFrustum)
246   Если (!bForceLocationInsideFrustum)
248     Возвращает TOptional<FVector2d>()
251   Записывает в W значение FMath::Abs(W)
255 Объявляет — const double RHW = 1.0 / W;
256 Объявляет — const FVector4d ScreenSpaceLocation( ProjectedLocation.X * RHW, ProjectedLocation.Y * RHW, ProjectedLocation.Z * RHW, ProjectedLocation.W);
263 Объявляет — const double ScreenSpaceX = (ScreenSpaceLocation.X / 2.0) + 0.5;
264 Объявляет — const double ScreenSpaceY = 1.0 - (ScreenSpaceLocation.Y / 2.0) - 0.5;
266 Возвращает FVector2d(ScreenSpaceX, ScreenSpaceY)
```

<a id="sym-105451"></a>

## UE::Cameras::FCameraPoseMath::UnprojectScreenToCamera

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraPoseMath.cpp, строка 269 · function

```
FRay3d UE::Cameras::FCameraPoseMath::UnprojectScreenToCamera(const FCameraPose & CameraPose,TSharedPtr<const FCameraEvaluationContext> EvaluationContext,const FVector2D & ScreenSpacePoint)
```

AST · строки 269–277

```
274 Объявляет — const FMatrix ProjectionMatrix = BuildProjectionMatrix(CameraPose, EvaluationContext);
275 Объявляет — const FMatrix InvProjectionMatrix = ProjectionMatrix.InverseFast();
276 Возвращает UnprojectFromScreen(InvProjectionMatrix, ScreenSpacePoint)
```

<a id="sym-105452"></a>

## UE::Cameras::FCameraPoseMath::UnprojectScreenToCamera

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraPoseMath.cpp, строка 279 · function

```
FVector3d UE::Cameras::FCameraPoseMath::UnprojectScreenToCamera(const FCameraPose & CameraPose,TSharedPtr<const FCameraEvaluationContext> EvaluationContext,const FVector2D & ScreenSpacePoint,double PredictedDistance)
```

AST · строки 279–288

```
285 Объявляет — const FRay3d UnprojectedRay = UnprojectScreenToCamera(CameraPose, EvaluationContext, ScreenSpacePoint);
286 Объявляет — const FVector3d WorldPoint = UnprojectedRay.PointAt(PredictedDistance);
287 Возвращает WorldPoint
```

<a id="sym-105453"></a>

## UE::Cameras::FCameraPoseMath::UnprojectScreenToWorld

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraPoseMath.cpp, строка 290 · function

```
FRay3d UE::Cameras::FCameraPoseMath::UnprojectScreenToWorld(const FCameraPose & CameraPose,TSharedPtr<const FCameraEvaluationContext> EvaluationContext,const FVector2D & ScreenSpacePoint)
```

AST · строки 290–298

```
295 Объявляет — const FMatrix ViewProjectionMatrix = BuildViewProjectionMatrix(CameraPose, EvaluationContext);
296 Объявляет — const FMatrix InvViewProjectionMatrix = ViewProjectionMatrix.InverseFast();
297 Возвращает UnprojectFromScreen(InvViewProjectionMatrix, ScreenSpacePoint)
```

<a id="sym-105454"></a>

## UE::Cameras::FCameraPoseMath::UnprojectScreenToWorld

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraPoseMath.cpp, строка 300 · function

```
FVector3d UE::Cameras::FCameraPoseMath::UnprojectScreenToWorld(const FCameraPose & CameraPose,TSharedPtr<const FCameraEvaluationContext> EvaluationContext,const FVector2D & ScreenSpacePoint,double PredictedDistance)
```

AST · строки 300–309

```
306 Объявляет — const FRay3d UnprojectedRay = UnprojectScreenToWorld(CameraPose, EvaluationContext, ScreenSpacePoint);
307 Объявляет — const FVector3d WorldPoint = UnprojectedRay.PointAt(PredictedDistance);
308 Возвращает WorldPoint
```

<a id="sym-105455"></a>

## UE::Cameras::FCameraPoseMath::UnprojectFromScreen

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraPoseMath.cpp, строка 311 · function

```
FRay3d UE::Cameras::FCameraPoseMath::UnprojectFromScreen(const FMatrix & InverseViewProjectionMatrix,const FVector2D & ScreenSpacePoint)
```

AST · строки 311–341

```
314 Объявляет — const double ScreenSpaceX = (ScreenSpacePoint.X - 0.5) * 2.0;
315 Объявляет — const double ScreenSpaceY = ((1.0 - ScreenSpacePoint.Y) - 0.5) * 2.0;
319 Объявляет — const FVector4 RayStartProjectionSpace = FVector4(ScreenSpaceX, ScreenSpaceY, 1.0, 1.0);
320 Объявляет — const FVector4 RayEndProjectionSpace = FVector4(ScreenSpaceX, ScreenSpaceY, 0.01, 1.0);
323 Объявляет — const FVector4 RayStartProjected = InverseViewProjectionMatrix.TransformFVector4(RayStartProjectionSpace);
324 Объявляет — const FVector4 RayEndProjected = InverseViewProjectionMatrix.TransformFVector4(RayEndProjectionSpace);
326 Объявляет — FVector RayStartWorldSpace(RayStartProjected.X, RayStartProjected.Y, RayStartProjected.Z);
327 Если (RayStartProjected.W != 0)
329   Обновляет RayStartWorldSpace операцией /= с RayStartProjected.W
331 Объявляет — FVector RayEndWorldSpace(RayEndProjected.X, RayEndProjected.Y, RayEndProjected.Z);
332 Если (RayEndProjected.W != 0)
334   Обновляет RayEndWorldSpace операцией /= с RayEndProjected.W
338 Объявляет — const bool bDirectionIsNormalized = true;
339 Объявляет — const FVector RayDirWorldSpace = (RayEndWorldSpace - RayStartWorldSpace).GetSafeNormal();
340 Возвращает FRay3d(RayStartWorldSpace, RayDirWorldSpace, bDirectionIsNormalized)
```

<a id="sym-105456"></a>

## UE::Cameras::FCameraPoseMath::UnprojectFromScreen

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraPoseMath.cpp, строка 343 · function

```
FVector3d UE::Cameras::FCameraPoseMath::UnprojectFromScreen(const FMatrix & InverseViewProjectionMatrix,const FVector2D & ScreenSpacePoint,double PredictedDistance)
```

AST · строки 343–348

```
345 Объявляет — const FRay3d UnprojectedRay = UnprojectFromScreen(InverseViewProjectionMatrix, ScreenSpacePoint);
346 Объявляет — const FVector3d WorldPoint = UnprojectedRay.PointAt(PredictedDistance);
347 Возвращает WorldPoint
```

<a id="sym-105457"></a>

## UE::Cameras::FCameraPoseMath::InverseProjectionMatrix

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CameraPoseMath.cpp, строка 350 · function

```
FMatrix UE::Cameras::FCameraPoseMath::InverseProjectionMatrix(const FMatrix & ProjectionMatrix)
```

AST · строки 350–382

```
353 Если (ProjectionMatrix.M[1][0] == 0.0f && ProjectionMatrix.M[3][0] == 0.0f && ProjectionMatrix.M[0][1] == 0.0f && ProjectionMatrix.M[3][1] == 0.0f && ProjectionMatrix.M[0][2] == 0.0f && ProjectionMatrix.M[1][2] == 0.0f && ProjectionMatrix.M[0][3] == 0.0f && ProjectionMatrix.M[1][3] == 0.0f && ProjectionMatrix.M[2][3] == 1.0f && ProjectionMatrix.M[3][3] == 0.0f)
364   Объявляет — double a = ProjectionMatrix.M[0][0];
365   Объявляет — double b = ProjectionMatrix.M[1][1];
366   Объявляет — double c = ProjectionMatrix.M[2][2];
367   Объявляет — double d = ProjectionMatrix.M[3][2];
368   Объявляет — double s = ProjectionMatrix.M[2][0];
369   Объявляет — double t = ProjectionMatrix.M[2][1];
371   Возвращает FMatrix( FPlane(1.0 / a, 0.0f, 0.0f, 0.0f), FPlane(0.0f, 1.0 / b, 0.0f, 0.0f), FPlane(0.0f, 0.0f, 0.0f, 1.0 / d), FPlane(-s/a, -t/b, 1.0f, -c/d) )
378 Иначе
380   Возвращает ProjectionMatrix.Inverse()
```

<a id="sym-105458"></a>

## UE::Cameras::FCriticalDamper::FCriticalDamper

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CriticalDamper.cpp, строка 18 · function

```
UE::Cameras::FCriticalDamper::FCriticalDamper()
```

AST · строки 18–22

```
20 Вызывает Reset(0, 0)
21 Вызывает SetW0(-1)
```

<a id="sym-105459"></a>

## UE::Cameras::FCriticalDamper::FCriticalDamper

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CriticalDamper.cpp, строка 24 · function

```
UE::Cameras::FCriticalDamper::FCriticalDamper(float InW0)
```

AST · строки 24–28

```
26 Вызывает Reset(0, 0)
27 Вызывает SetW0(InW0)
```

<a id="sym-105460"></a>

## UE::Cameras::FCriticalDamper::Reset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CriticalDamper.cpp, строка 30 · function

```
void UE::Cameras::FCriticalDamper::Reset(float InX0,float InX0Derivative)
```

AST · строки 30–34

```
32 Записывает в X0 значение InX0
33 Записывает в X0Derivative значение InX0Derivative
```

<a id="sym-105461"></a>

## UE::Cameras::FCriticalDamper::Update

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CriticalDamper.cpp, строка 36 · function

```
float UE::Cameras::FCriticalDamper::Update(float DeltaTime)
```

Возвращает результат Update с аргументами X0, DeltaTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает Update(X0, DeltaTime)
```

<a id="sym-105462"></a>

## UE::Cameras::FCriticalDamper::Update

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CriticalDamper.cpp, строка 41 · function

```
float UE::Cameras::FCriticalDamper::Update(float X,float DeltaTime)
```

AST · строки 41–51

```
43 Если (DeltaTime != 0.f)
47   Объявляет — const float ForcedMovement = (X - X0);
48   Вызывает InternalUpdate(ForcedMovement, DeltaTime)
50 Возвращает X0
```

<a id="sym-105463"></a>

## UE::Cameras::FCriticalDamper::Update

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CriticalDamper.cpp, строка 53 · function

```
float UE::Cameras::FCriticalDamper::Update(float PreviousDamped,float NextTarget,float DeltaTime)
```

AST · строки 53–59

```
55 Объявляет — const float X = (NextTarget - PreviousDamped);
56 Вызывает Update(X, DeltaTime)
58 Возвращает NextTarget - X0
```

<a id="sym-105464"></a>

## UE::Cameras::FCriticalDamper::InternalUpdate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CriticalDamper.cpp, строка 61 · function

```
void UE::Cameras::FCriticalDamper::InternalUpdate(float ForcedMovement,float DeltaTime)
```

AST · строки 61–256

```
63 Вызывает ensure(DeltaTime != 0.f)
64 Если (W0 > 0.f)
215   Объявляет — const float Dv = (ForcedMovement != 0.f) ? (ForcedMovement / DeltaTime) : 0.f;
217   Объявляет — const float P0 = 2.f * Dv / W0;
218   Объявляет — const float P1 = -Dv;
220   Объявляет — const float ExpMinusW0Dt = FMath::Exp(-W0 * DeltaTime);
221   Объявляет — const float A = X0 - P0;
222   Объявляет — const float B = X0Derivative + W0 * A - P1;
224   Объявляет — const float Xt = (A + B * DeltaTime) * ExpMinusW0Dt + P0 + P1 * DeltaTime;
225   Объявляет — const float XtDerivative = (-W0 * A + B - W0 * B * DeltaTime) * ExpMinusW0Dt + P1;
235   Записывает в X0 значение Xt + ForcedMovement
236   Записывает в X0Derivative значение XtDerivative
243   Если (FMath::Abs(X0) <= GGameplayCamerasCriticalDamperStabilizationThreshold && FMath::Abs(X0Derivative) <= GGameplayCamerasCriticalDamperStabilizationThreshold)
246     Записывает в X0 значение 0
247     Записывает в X0Derivative значение 0
250 Иначе
250   Если (W0 <= 0.f)
253     Записывает в X0 значение 0
254     Записывает в X0Derivative значение 0
```

<a id="sym-105465"></a>

## UE::Cameras::FCriticalDamper::Serialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CriticalDamper.cpp, строка 258 · function

```
void UE::Cameras::FCriticalDamper::Serialize(FArchive & Ar)
```

AST · строки 258–263

```
260 Операция — Ar << W0
261 Операция — Ar << X0
262 Операция — Ar << X0Derivative
```

<a id="sym-105466"></a>

## UE::Cameras::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/CriticalDamper.cpp, строка 265 · function

```
FArchive & UE::Cameras::operator <<(FArchive & Ar,FCriticalDamper & Damper)
```

Границы Ctags · строки 265–269

```
267 Вызывает Damper.Serialize(Ar)
268 Возвращает Ar
```

<a id="sym-105467"></a>

## UE::Cameras::FPerlinNoise::FPerlinNoise

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/PerlinNoise.cpp, строка 27 · function

```
UE::Cameras::FPerlinNoise::FPerlinNoise()
```

Передаёт управление Initialize с аргументами 1.f. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает Initialize(1.f)
```

<a id="sym-105468"></a>

## UE::Cameras::FPerlinNoise::FPerlinNoise

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/PerlinNoise.cpp, строка 32 · function

```
UE::Cameras::FPerlinNoise::FPerlinNoise(const FPerlinNoiseData & InData,uint8 InOctaves)
```

AST · строки 32–37

```
33 Инициализирует — : Amplitude(InData.Amplitude) , NumOctaves(FMath::Clamp(InOctaves, 1, MAX_OCTAVES))
36 Вызывает Initialize(1.f)
```

<a id="sym-105469"></a>

## UE::Cameras::FPerlinNoise::FPerlinNoise

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/PerlinNoise.cpp, строка 39 · function

```
UE::Cameras::FPerlinNoise::FPerlinNoise(float InAmplitude,float InFrequency,uint8 InOctaves)
```

AST · строки 39–44

```
40 Инициализирует — : Amplitude(InAmplitude) , NumOctaves(FMath::Clamp(InOctaves, 1, MAX_OCTAVES))
43 Вызывает Initialize(InFrequency)
```

<a id="sym-105470"></a>

## UE::Cameras::FPerlinNoise::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/PerlinNoise.cpp, строка 46 · function

```
void UE::Cameras::FPerlinNoise::Initialize(float InFrequency)
```

AST · строки 46–61

```
48 Объявляет — float OctaveFrequency = InFrequency;
50 Цикл — for (int32 Index = 0; Index < NumOctaves; ++Index)
52   Объявляет — FSinglePerlinNoise& Octave(Octaves[Index]);
53   Записывает в Octave.Frequency значение OctaveFrequency
54   Записывает в Octave.SecondPrev значение FMath::FRandRange(-1.f, 1.f)
55   Записывает в Octave.Prev значение FMath::FRandRange(-1.f, 1.f)
56   Записывает в Octave.Next значение FMath::FRandRange(-1.f, 1.f)
57   Записывает в Octave.SecondNext значение FMath::FRandRange(-1.f, 1.f)
59   Обновляет OctaveFrequency операцией *= с Lacunarity
```

<a id="sym-105471"></a>

## UE::Cameras::FPerlinNoise::ComputeTangent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/PerlinNoise.cpp, строка 63 · function

```
FVector2f UE::Cameras::FPerlinNoise::ComputeTangent(float InPrev,float InNext,float Interval,float Tension)
```

AST · строки 63–66

```
65 Возвращает (1.f - Tension) * (FVector2f(Interval, InNext) - FVector2f(-Interval, InPrev)) / (2.f * Interval)
```

<a id="sym-105472"></a>

## UE::Cameras::FPerlinNoise::SetFrequency

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/PerlinNoise.cpp, строка 68 · function

```
void UE::Cameras::FPerlinNoise::SetFrequency(float InFrequency)
```

AST · строки 68–97

```
70 Если (InFrequency == Octaves[0].Frequency)
72   Завершает вызов без значения
81 Объявляет — float NewOctaveFrequency = InFrequency;
83 Цикл — for (int32 Index = 0; Index < NumOctaves; ++Index)
85   Объявляет — FSinglePerlinNoise& Octave(Octaves[Index]);
87   Объявляет — const float OldInterval = (Octave.Frequency > 0 ? 1.f / Octave.Frequency : 1.f);
88   Объявляет — const float OldIntervalFactor = FMath::Fractional(Octave.CurTime / OldInterval);
90   Записывает в Octave.Frequency значение NewOctaveFrequency
92   Объявляет — const float NewInterval = (Octave.Frequency > 0 ? 1.f / Octave.Frequency : 1.f);
93   Записывает в Octave.CurTime значение NewInterval * OldIntervalFactor
95   Обновляет NewOctaveFrequency операцией *= с Lacunarity
```

<a id="sym-105473"></a>

## UE::Cameras::FPerlinNoise::SetNumOctaves

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/PerlinNoise.cpp, строка 99 · function

```
void UE::Cameras::FPerlinNoise::SetNumOctaves(uint8 InNumOctaves)
```

AST · строки 99–125

```
101 Записывает в InNumOctaves значение FMath::Clamp(InNumOctaves, 1, MAX_OCTAVES)
102 Если (InNumOctaves < NumOctaves)
104   Записывает в NumOctaves значение InNumOctaves
106 Иначе
106   Если (InNumOctaves > NumOctaves)
108     Объявляет — float OctaveFrequency = Octaves[NumOctaves - 1].Frequency * Lacunarity;
110     Цикл — for (int32 Index = NumOctaves; Index < InNumOctaves; ++Index)
112       Объявляет — FSinglePerlinNoise& Octave(Octaves[Index]);
113       Записывает в Octave.Frequency значение OctaveFrequency
114       Записывает в Octave.CurTime значение 0.f
115       Записывает в Octave.SecondPrev значение FMath::FRandRange(-1.f, 1.f)
116       Записывает в Octave.Prev значение FMath::FRandRange(-1.f, 1.f)
117       Записывает в Octave.Next значение FMath::FRandRange(-1.f, 1.f)
118       Записывает в Octave.SecondNext значение FMath::FRandRange(-1.f, 1.f)
120       Обновляет OctaveFrequency операцией *= с Lacunarity
123     Записывает в NumOctaves значение InNumOctaves
```

<a id="sym-105474"></a>

## UE::Cameras::FPerlinNoise::GenerateValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/PerlinNoise.cpp, строка 127 · function

```
float UE::Cameras::FPerlinNoise::GenerateValue(float DeltaTime)
```

AST · строки 127–179

```
129 Объявляет — float Value = 0.f;
130 Объявляет — float OctaveAmplitude = Amplitude;
132 Объявляет — const float Tension = FMath::Clamp(GCubicPerlinNoiseTension, 0.f, 1.f);
134 Цикл — for (int32 Index = 0; Index < NumOctaves; ++Index)
136   Объявляет — FSinglePerlinNoise& Octave(Octaves[Index]);
138   Объявляет — const float Interval = (Octave.Frequency > 0 ? 1.f / Octave.Frequency : 1.f);
140   Объявляет — const float PrevNumIntervals = (Octave.CurTime / Interval);
141   Объявляет — const float NextNumIntervals = ((Octave.CurTime + DeltaTime) / Interval);
147   Если ((int32)NextNumIntervals > (int32)PrevNumIntervals)
149     Записывает в Octave.SecondPrev значение Octave.Prev
150     Записывает в Octave.Prev значение Octave.Next
151     Записывает в Octave.Next значение Octave.SecondNext
152     Записывает в Octave.SecondNext значение FMath::FRandRange(-1.f, 1.f)
155   Обновляет Octave.CurTime операцией += с DeltaTime
157   Объявляет — const float IntervalFactor = (NextNumIntervals - FMath::TruncToFloat(NextNumIntervals));
158   Если (GCubicPerlinNoise)
160     Объявляет — const FVector2f PrevTangent = ComputeTangent(Octave.SecondPrev, Octave.Next, Interval, Tension);
161     Объявляет — const FVector2f NextTangent = ComputeTangent(Octave.Prev, Octave.SecondNext, Interval, Tension);
163     Объявляет — const FVector2f InterpPoint = FMath::CubicInterp( FVector2f(0.f, Octave.Prev), PrevTangent, FVector2f(Interval, Octave.Next), NextTangent, IntervalFactor);
167     Обновляет Value операцией += с OctaveAmplitude * InterpPoint.Y
169   Иначе
171     Объявляет — const float InterpFactor = SmoothStep(IntervalFactor);
172     Обновляет Value операцией += с OctaveAmplitude * FMath::Lerp(Octave.Prev, Octave.Next, InterpFactor)
175   Обновляет OctaveAmplitude операцией *= с OctaveGain
178 Возвращает Value
```

<a id="sym-105475"></a>

## UE::Cameras::FPerlinNoise::Serialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Math/PerlinNoise.cpp, строка 181 · function

```
void UE::Cameras::FPerlinNoise::Serialize(FArchive & Ar)
```

AST · строки 181–194

```
183 Операция — Ar << Amplitude
184 Операция — Ar << Lacunarity
185 Операция — Ar << OctaveGain
187 Операция — Ar << NumOctaves
189 Цикл — for (int32 Index = 0; Index < NumOctaves; ++Index)
191   Объявляет — FSinglePerlinNoise& Octave(Octaves[Index]);
192   Вызывает Ar.Serialize(static_cast<void*>(&Octave), sizeof(FSinglePerlinNoise))
```

<a id="sym-105476"></a>

## UMovieSceneCameraFramingZonePropertySystem::UMovieSceneCameraFramingZonePropertySystem

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/MovieScene/MovieSceneCameraFramingZonePropertySystem.cpp, строка 11 · function

```
UMovieSceneCameraFramingZonePropertySystem::UMovieSceneCameraFramingZonePropertySystem(const FObjectInitializer & ObjInit)
```

AST · строки 11–21

```
12 Инициализирует — : Super(ObjInit)
14 Вызывает BindToProperty(UE::Cameras::FMovieSceneGameplayCamerasComponentTypes::Get()->CameraFramingZone)
16 Если (HasAnyFlags(RF_ClassDefaultObject))
18   Вызывает DefineImplicitPrerequisite(UMovieScenePiecewiseDoubleBlenderSystem::StaticClass(), GetClass())
19   Вызывает DefineImplicitPrerequisite(UDoubleChannelEvaluatorSystem::StaticClass(), GetClass())
```

<a id="sym-105477"></a>

## UMovieSceneCameraFramingZonePropertySystem::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/MovieScene/MovieSceneCameraFramingZonePropertySystem.cpp, строка 23 · function

```
void UMovieSceneCameraFramingZonePropertySystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

Передаёт управление Super::OnRun с аргументами InPrerequisites, Subsequents. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает Super::OnRun(InPrerequisites, Subsequents)
```

<a id="sym-105478"></a>

## Expose_TNameOf

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/MovieScene/MovieSceneCameraFramingZonePropertySystem.h, строка 10 · prototype

```
Expose_TNameOf(FCameraFramingZone)
```

[Одноимённые определения макроса](macros.md#macro-532)

<a id="sym-105479"></a>

## UMovieSceneCameraFramingZonePropertySystem::UMovieSceneCameraFramingZonePropertySystem

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/MovieScene/MovieSceneCameraFramingZonePropertySystem.h, строка 19 · prototype

```
UMovieSceneCameraFramingZonePropertySystem::UMovieSceneCameraFramingZonePropertySystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0106.md#sym-105476)

<a id="sym-105480"></a>

## UMovieSceneCameraFramingZonePropertySystem::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/MovieScene/MovieSceneCameraFramingZonePropertySystem.h, строка 21 · prototype

```
void UMovieSceneCameraFramingZonePropertySystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-0106.md#sym-105477)

<a id="sym-105481"></a>

## FCameraFramingZoneSectionEditorData::FCameraFramingZoneSectionEditorData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/MovieScene/MovieSceneCameraFramingZoneSection.cpp, строка 22 · function

```
FCameraFramingZoneSectionEditorData::FCameraFramingZoneSectionEditorData()
```

AST · строки 22–48

```
24 Вызывает MetaData[0].SetIdentifiers("Left", LOCTEXT("LeftText", "Left"))
25 Записывает в MetaData[0].SubPropertyPath значение MetaData[0].Name
26 Записывает в MetaData[0].SortOrder значение 0
27 Записывает в MetaData[0].bCanCollapseToTrack значение false
29 Вызывает MetaData[1].SetIdentifiers("Top", LOCTEXT("TopText", "Top"))
30 Записывает в MetaData[1].SubPropertyPath значение MetaData[1].Name
31 Записывает в MetaData[1].SortOrder значение 1
32 Записывает в MetaData[1].bCanCollapseToTrack значение false
34 Вызывает MetaData[2].SetIdentifiers("Right", LOCTEXT("RightText", "Right"))
35 Записывает в MetaData[2].SubPropertyPath значение MetaData[2].Name
36 Записывает в MetaData[2].SortOrder значение 2
37 Записывает в MetaData[2].bCanCollapseToTrack значение false
39 Вызывает MetaData[3].SetIdentifiers("Bottom", LOCTEXT("BottomText", "Bottom"))
40 Записывает в MetaData[3].SubPropertyPath значение MetaData[3].Name
41 Записывает в MetaData[3].SortOrder значение 3
42 Записывает в MetaData[3].bCanCollapseToTrack значение false
44 Записывает в ExternalValues[0].OnGetExternalValue значение ExtractLeftChannel
45 Записывает в ExternalValues[1].OnGetExternalValue значение ExtractTopChannel
46 Записывает в ExternalValues[2].OnGetExternalValue значение ExtractRightChannel
47 Записывает в ExternalValues[3].OnGetExternalValue значение ExtractBottomChannel
```

<a id="sym-105482"></a>

## FCameraFramingZoneSectionEditorData::ExtractLeftChannel

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/MovieScene/MovieSceneCameraFramingZoneSection.cpp, строка 50 · function

```
TOptional<double> FCameraFramingZoneSectionEditorData::ExtractLeftChannel(UObject & InObject,FTrackInstancePropertyBindings * Bindings)
```

AST · строки 50–53

```
52 Возвращает Bindings ? Bindings->GetCurrentValue<FCameraFramingZone>(InObject).Left : TOptional<double>()
```

<a id="sym-105483"></a>

## FCameraFramingZoneSectionEditorData::ExtractTopChannel

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/MovieScene/MovieSceneCameraFramingZoneSection.cpp, строка 54 · function

```
TOptional<double> FCameraFramingZoneSectionEditorData::ExtractTopChannel(UObject & InObject,FTrackInstancePropertyBindings * Bindings)
```

AST · строки 54–57

```
56 Возвращает Bindings ? Bindings->GetCurrentValue<FCameraFramingZone>(InObject).Top : TOptional<double>()
```

<a id="sym-105484"></a>

## FCameraFramingZoneSectionEditorData::ExtractRightChannel

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/MovieScene/MovieSceneCameraFramingZoneSection.cpp, строка 58 · function

```
TOptional<double> FCameraFramingZoneSectionEditorData::ExtractRightChannel(UObject & InObject,FTrackInstancePropertyBindings * Bindings)
```

AST · строки 58–61

```
60 Возвращает Bindings ? Bindings->GetCurrentValue<FCameraFramingZone>(InObject).Right : TOptional<double>()
```

<a id="sym-105485"></a>

## FCameraFramingZoneSectionEditorData::ExtractBottomChannel

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/MovieScene/MovieSceneCameraFramingZoneSection.cpp, строка 62 · function

```
TOptional<double> FCameraFramingZoneSectionEditorData::ExtractBottomChannel(UObject & InObject,FTrackInstancePropertyBindings * Bindings)
```

AST · строки 62–65

```
64 Возвращает Bindings ? Bindings->GetCurrentValue<FCameraFramingZone>(InObject).Bottom : TOptional<double>()
```

<a id="sym-105486"></a>

## UMovieSceneCameraFramingZoneSection::UMovieSceneCameraFramingZoneSection

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/MovieScene/MovieSceneCameraFramingZoneSection.cpp, строка 73 · function

```
UMovieSceneCameraFramingZoneSection::UMovieSceneCameraFramingZoneSection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 73–101

```
74 Инициализирует — : Super(ObjectInitializer)
76 Вызывает EvalOptions.EnableAndSetCompletionMode(EMovieSceneCompletionMode::ProjectDefault)
78 Записывает в BlendType значение EMovieSceneBlendType::Absolute
80 Объявляет — FMovieSceneChannelProxyData Channels;
81 Записывает в bSupportsInfiniteRange значение true
83 Ветка препроцессора — #if WITH_EDITOR
85   Объявляет — static const FCameraFramingZoneSectionEditorData EditorData;
86   Вызывает Channels.Add(LeftMarginCurve, EditorData.MetaData[0], EditorData.ExternalValues[0])
87   Вызывает Channels.Add(TopMarginCurve, EditorData.MetaData[1], EditorData.ExternalValues[1])
88   Вызывает Channels.Add(RightMarginCurve, EditorData.MetaData[2], EditorData.ExternalValues[2])
89   Вызывает Channels.Add(BottomMarginCurve, EditorData.MetaData[3], EditorData.ExternalValues[3])
91   Ветка препроцессора — #else
93     Вызывает Channels.Add(LeftMarginCurve)
94     Вызывает Channels.Add(TopMarginCurve)
95     Вызывает Channels.Add(RightMarginCurve)
96     Вызывает Channels.Add(BottomMarginCurve)
100 Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(MoveTemp(Channels))
```

<a id="sym-105487"></a>

## UMovieSceneCameraFramingZoneSection::PopulateEvaluationFieldImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/MovieScene/MovieSceneCameraFramingZoneSection.cpp, строка 103 · function

```
bool UMovieSceneCameraFramingZoneSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

AST · строки 103–107

```
105 Вызывает FMovieScenePropertyTrackEntityImportHelper::PopulateEvaluationField(*this, EffectiveRange, InMetaData, OutFieldBuilder)
106 Возвращает true
```

<a id="sym-105488"></a>

## UMovieSceneCameraFramingZoneSection::ImportEntityImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/MovieScene/MovieSceneCameraFramingZoneSection.cpp, строка 109 · function

```
void UMovieSceneCameraFramingZoneSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 109–123

```
111 Объявляет — using namespace UE::Cameras;
112 Объявляет — using namespace UE::MovieScene;
114 Объявляет — const FBuiltInComponentTypes* Components = FBuiltInComponentTypes::Get();
115 Объявляет — const FMovieSceneGameplayCamerasComponentTypes* GameplayCamerasComponents = FMovieSceneGameplayCamerasComponentTypes::Get();
117 Вызывает FPropertyTrackEntityImportHelper(GameplayCamerasComponents->CameraFramingZone) .AddConditional(Components->DoubleChannel[0], &LeftMarginCurve, LeftMarginCurve.HasAnyData()) .AddConditional(Components->DoubleChannel[1], &TopMarginCurve, TopMarginCurve.HasAnyData()) .AddConditional(Components->DoubleChannel[2], &RightMarginCurve, RightMarginCurve.HasAnyData()) .AddConditional(Components->DoubleChannel[3], &BottomMarginCurve, BottomMarginCurve.HasAnyData()) .Commit(this, Params, OutImportedEntity)
```

<a id="sym-105489"></a>

## UMovieSceneCameraFramingZoneTrack::UMovieSceneCameraFramingZoneTrack

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/MovieScene/MovieSceneCameraFramingZoneTrack.cpp, строка 8 · function

```
UMovieSceneCameraFramingZoneTrack::UMovieSceneCameraFramingZoneTrack(const FObjectInitializer & Init)
```

AST · строки 8–13

```
9 Инициализирует — : Super(Init)
11 Записывает в EvalOptions.bEvaluateNearestSection_DEPRECATED значение EvalOptions.bCanEvaluateNearestSection = true
12 Записывает в SupportedBlendTypes значение FMovieSceneBlendTypeField::All()
```

<a id="sym-105490"></a>

## UMovieSceneCameraFramingZoneTrack::SupportsType

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/MovieScene/MovieSceneCameraFramingZoneTrack.cpp, строка 15 · function

```
bool UMovieSceneCameraFramingZoneTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 15–18

```
17 Возвращает SectionClass == UMovieSceneCameraFramingZoneSection::StaticClass()
```

<a id="sym-105491"></a>

## UMovieSceneCameraFramingZoneTrack::CreateNewSection

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/MovieScene/MovieSceneCameraFramingZoneTrack.cpp, строка 20 · function

```
UMovieSceneSection * UMovieSceneCameraFramingZoneTrack::CreateNewSection()
```

AST · строки 20–23

```
22 Возвращает NewObject<UMovieSceneCameraFramingZoneSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-105492"></a>

## UE::MovieScene::UnpackChannelsFromOperational

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/MovieScene/MovieSceneGameplayCamerasComponentTypes.cpp, строка 17 · function

```
void UE::MovieScene::UnpackChannelsFromOperational(FCameraFramingZone InZone,const FProperty & Property,FUnpackedChannelValues & OutUnpackedValues)
```

AST · строки 17–23

```
19 Вызывает OutUnpackedValues.Add(UE_MOVIESCENE_UNPACKED_MEMBER(FMovieSceneDoubleChannel, 0, InZone, Left))
20 Вызывает OutUnpackedValues.Add(UE_MOVIESCENE_UNPACKED_MEMBER(FMovieSceneDoubleChannel, 1, InZone, Top))
21 Вызывает OutUnpackedValues.Add(UE_MOVIESCENE_UNPACKED_MEMBER(FMovieSceneDoubleChannel, 2, InZone, Right))
22 Вызывает OutUnpackedValues.Add(UE_MOVIESCENE_UNPACKED_MEMBER(FMovieSceneDoubleChannel, 3, InZone, Bottom))
```

<a id="sym-105493"></a>

## UE::Cameras::FMovieSceneGameplayCamerasComponentTypes::FMovieSceneGameplayCamerasComponentTypes

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/MovieScene/MovieSceneGameplayCamerasComponentTypes.cpp, строка 34 · function

```
UE::Cameras::FMovieSceneGameplayCamerasComponentTypes::FMovieSceneGameplayCamerasComponentTypes()
```

AST · строки 34–53

```
36 Объявляет — using namespace UE::MovieScene;
38 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
39 Объявляет — FComponentRegistry* ComponentRegistry = UMovieSceneEntitySystemLinker::GetComponents();
41 Записывает в CameraParameterOverrideID значение ComponentRegistry->NewComponentType<FGuid>(TEXT("Camera Parameter ID"), EComponentTypeFlags::CopyToChildren)
43 Вызывает ComponentRegistry->NewPropertyType(CameraFramingZone, TEXT("Camera Framing Zone"))
45 Вызывает BuiltInComponents->PropertyRegistry.DefineCompositeProperty(CameraFramingZone, TEXT("Apply FCameraFramingZone Properties")) .AddComposite(BuiltInComponents->DoubleResult[0], &FCameraFramingZone::Left) .AddComposite(BuiltInComponents->DoubleResult[1], &FCameraFramingZone::Top) .AddComposite(BuiltInComponents->DoubleResult[2], &FCameraFramingZone::Right) .AddComposite(BuiltInComponents->DoubleResult[3], &FCameraFramingZone::Bottom) .SetBlenderSystem<UMovieScenePiecewiseDoubleBlenderSystem>() .SetCustomAccessors(&CustomCameraFramingZoneAccessors) .Commit()
```

<a id="sym-105494"></a>

## UE::Cameras::FMovieSceneGameplayCamerasComponentTypes::~FMovieSceneGameplayCamerasComponentTypes

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/MovieScene/MovieSceneGameplayCamerasComponentTypes.cpp, строка 55 · function

```
UE::Cameras::FMovieSceneGameplayCamerasComponentTypes::~FMovieSceneGameplayCamerasComponentTypes()
```

AST · строки 55–57

```
56 Пустое тело функции.
```

<a id="sym-105495"></a>

## UE::Cameras::FMovieSceneGameplayCamerasComponentTypes::Destroy

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/MovieScene/MovieSceneGameplayCamerasComponentTypes.cpp, строка 59 · function

```
void UE::Cameras::FMovieSceneGameplayCamerasComponentTypes::Destroy()
```

AST · строки 59–63

```
61 Вызывает GGameplayCamerasComponentTypes.Reset()
62 Записывает в GGameplayCamerasComponentTypesDestroyed значение true
```

<a id="sym-105496"></a>

## UE::Cameras::FMovieSceneGameplayCamerasComponentTypes::Get

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/MovieScene/MovieSceneGameplayCamerasComponentTypes.cpp, строка 65 · function

```
FMovieSceneGameplayCamerasComponentTypes * UE::Cameras::FMovieSceneGameplayCamerasComponentTypes::Get()
```

AST · строки 65–73

```
67 Если (!GGameplayCamerasComponentTypes.IsValid())
69   Вызывает check(!GGameplayCamerasComponentTypesDestroyed)
70   Вызывает GGameplayCamerasComponentTypes.Reset(new FMovieSceneGameplayCamerasComponentTypes)
72 Возвращает GGameplayCamerasComponentTypes.Get()
```

<a id="sym-105497"></a>

## UE::MovieScene::UnpackChannelsFromOperational

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/MovieScene/MovieSceneGameplayCamerasComponentTypes.h, строка 21 · prototype

```
void UE::MovieScene::UnpackChannelsFromOperational(FCameraFramingZone InZone,const FProperty & Property,FUnpackedChannelValues & OutUnpackedValues)
```

[Разбор связанной реализации](symbols-0106.md#sym-105492)

<a id="sym-105498"></a>

## UE::Cameras::FMovieSceneGameplayCamerasComponentTypes::~FMovieSceneGameplayCamerasComponentTypes

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/MovieScene/MovieSceneGameplayCamerasComponentTypes.h, строка 33 · prototype

```
UE::Cameras::FMovieSceneGameplayCamerasComponentTypes::~FMovieSceneGameplayCamerasComponentTypes()
```

[Разбор связанной реализации](symbols-0106.md#sym-105494)

<a id="sym-105499"></a>

## UE::Cameras::FMovieSceneGameplayCamerasComponentTypes::Destroy

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/MovieScene/MovieSceneGameplayCamerasComponentTypes.h, строка 41 · prototype

```
void UE::Cameras::FMovieSceneGameplayCamerasComponentTypes::Destroy()
```

[Разбор связанной реализации](symbols-0106.md#sym-105495)

<a id="sym-105500"></a>

## UE::Cameras::FMovieSceneGameplayCamerasComponentTypes::Get

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/MovieScene/MovieSceneGameplayCamerasComponentTypes.h, строка 43 · prototype

```
FMovieSceneGameplayCamerasComponentTypes * UE::Cameras::FMovieSceneGameplayCamerasComponentTypes::Get()
```

[Разбор связанной реализации](symbols-0106.md#sym-105496)

<a id="sym-105501"></a>

## UE::Cameras::FMovieSceneGameplayCamerasComponentTypes::FMovieSceneGameplayCamerasComponentTypes

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/MovieScene/MovieSceneGameplayCamerasComponentTypes.h, строка 47 · prototype

```
UE::Cameras::FMovieSceneGameplayCamerasComponentTypes::FMovieSceneGameplayCamerasComponentTypes()
```

[Разбор связанной реализации](symbols-0106.md#sym-105493)

<a id="sym-105502"></a>

## UE::Cameras::FAttachToActorCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Attach/AttachToActorCameraNode.cpp, строка 21 · prototype

```
void UE::Cameras::FAttachToActorCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-105503"></a>

## UE::Cameras::FAttachToActorCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Attach/AttachToActorCameraNode.cpp, строка 22 · prototype

```
void UE::Cameras::FAttachToActorCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105509)

<a id="sym-105504"></a>

## UE::Cameras::FAttachToActorCameraNodeEvaluator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Attach/AttachToActorCameraNode.cpp, строка 23 · prototype

```
void UE::Cameras::FAttachToActorCameraNodeEvaluator::OnSerialize(const FCameraNodeEvaluatorSerializeParams & Params,FArchive & Ar)
```

[Разбор связанной реализации](symbols-0106.md#sym-105510)

<a id="sym-105505"></a>

## UE::Cameras::FAttachToActorCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Attach/AttachToActorCameraNode.cpp, строка 26 · prototype

```
void UE::Cameras::FAttachToActorCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

[Разбор связанной реализации](symbols-0106.md#sym-105511)

<a id="sym-105506"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Attach/AttachToActorCameraNode.cpp, строка 42 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(FTransform3d,AttachTransform)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105507"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Attach/AttachToActorCameraNode.cpp, строка 43 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(FString,AttachInfo)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105508"></a>

## UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK_WITH_FIELDS

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Attach/AttachToActorCameraNode.cpp, строка 46 · function

```
UE_DECLARE_CAMERA_DEBUG_BLOCK_END () UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK_WITH_FIELDS(FAttachToActorCameraDebugBlock)
```

Границы Ctags · строки 46–56

```
50 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::NeedsSerialize)
52 Объявляет — const UAttachToActorCameraNode* AttachNode = GetCameraNodeAs<UAttachToActorCameraNode>();
53 Вызывает AttachmentReader.Initialize(AttachNode->Attachment, AttachNode->AttachmentDataID)
54 Вызывает AttachToLocationReader.Initialize(AttachNode->AttachToLocation)
55 Вызывает AttachToRotationReader.Initialize(AttachNode->AttachToRotation)
```

<a id="sym-105509"></a>

## UE::Cameras::FAttachToActorCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Attach/AttachToActorCameraNode.cpp, строка 58 · function

```
void UE::Cameras::FAttachToActorCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 58–102

```
60 Объявляет — FTransform3d AttachTransform;
61 Объявляет — const bool bWasAttachValid = bIsAttachValid;
62 Записывает в bIsAttachValid значение AttachmentReader.GetAttachmentTransform(OutResult.ContextDataTable, AttachTransform)
63 Если (!bIsAttachValid)
66   Если (bWasAttachValid)
68     Вызывает UE_LOGF(LogCameraSystem, Warning, "AttachToActorCameraNode: Couldn't resolve attachment! The camera will stay in place.")
73   Если (LastAttachTransform.IsSet())
75     Записывает в AttachTransform значение LastAttachTransform.GetValue()
77   Иначе
79     Завершает вызов без значения
83 Объявляет — const bool bAttachToLocation = AttachToLocationReader.Get(OutResult.VariableTable);
84 Объявляет — const bool bAttachToRotation = AttachToRotationReader.Get(OutResult.VariableTable);
86 Если (bAttachToLocation)
88   Объявляет — const FVector3d AttachLocation = AttachTransform.GetLocation();
89   Вызывает OutResult.CameraPose.SetLocation(AttachLocation)
92 Если (bAttachToRotation)
94   Объявляет — const FRotator3d AttachRotation = AttachTransform.GetRotation().Rotator();
95   Вызывает OutResult.CameraPose.SetRotation(AttachRotation)
98 Если (bIsAttachValid)
100   Записывает в LastAttachTransform значение AttachTransform
```

<a id="sym-105510"></a>

## UE::Cameras::FAttachToActorCameraNodeEvaluator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Attach/AttachToActorCameraNode.cpp, строка 104 · function

```
void UE::Cameras::FAttachToActorCameraNodeEvaluator::OnSerialize(const FCameraNodeEvaluatorSerializeParams & Params,FArchive & Ar)
```

AST · строки 104–108

```
106 Операция — Ar << LastAttachTransform
107 Операция — Ar << bIsAttachValid
```

<a id="sym-105511"></a>

## UE::Cameras::FAttachToActorCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Attach/AttachToActorCameraNode.cpp, строка 112 · function

```
void UE::Cameras::FAttachToActorCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

AST · строки 112–117

```
114 Объявляет — FAttachToActorCameraDebugBlock& DebugBlock = Builder.AttachDebugBlock<FAttachToActorCameraDebugBlock>();
115 Записывает в DebugBlock.AttachTransform значение LastAttachTransform.Get(FTransform3d::Identity)
116 Записывает в DebugBlock.AttachInfo значение AttachmentReader.RenderAttachmentInfo()
```

<a id="sym-105512"></a>

## UE::Cameras::FAttachToActorCameraDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Attach/AttachToActorCameraNode.cpp, строка 119 · function

```
void UE::Cameras::FAttachToActorCameraDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 119–127

```
121 Вызывает Renderer.AddText(AttachInfo)
123 Если (Renderer.IsExternalRendering())
125   Вызывает Renderer.DrawPoint(AttachTransform.GetLocation(), 2.f, FColorList::NeonBlue, 2.f)
```

<a id="sym-105513"></a>

## UAttachToActorCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Attach/AttachToActorCameraNode.cpp, строка 133 · function

```
FCameraNodeEvaluatorPtr UAttachToActorCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 133–137

```
135 Объявляет — using namespace UE::Cameras;
136 Возвращает Builder.BuildEvaluator<FAttachToActorCameraNodeEvaluator>()
```

<a id="sym-105514"></a>

## UE::Cameras::FAttachToActorGroupCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Attach/AttachToActorGroupCameraNode.cpp, строка 16 · prototype

```
void UE::Cameras::FAttachToActorGroupCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-105515"></a>

## UE::Cameras::FAttachToActorGroupCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Attach/AttachToActorGroupCameraNode.cpp, строка 17 · prototype

```
void UE::Cameras::FAttachToActorGroupCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105518)

<a id="sym-105516"></a>

## UE::Cameras::FAttachToActorGroupCameraNodeEvaluator::UpdateAttachmentReaders

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Attach/AttachToActorGroupCameraNode.cpp, строка 22 · prototype

```
void UE::Cameras::FAttachToActorGroupCameraNodeEvaluator::UpdateAttachmentReaders()
```

[Разбор связанной реализации](symbols-0106.md#sym-105519)

<a id="sym-105517"></a>

## UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Attach/AttachToActorGroupCameraNode.cpp, строка 30 · function

```
UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR(FAttachToActorGroupCameraNodeEvaluator)
```

Границы Ctags · строки 30–38

```
34 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::None)
36 Объявляет — const UAttachToActorGroupCameraNode* AttachNode = GetCameraNodeAs<UAttachToActorGroupCameraNode>();
37 Вызывает AttachmentsReader.Initialize(AttachNode->Attachments, AttachNode->AttachmentsDataID)
```

<a id="sym-105518"></a>

## UE::Cameras::FAttachToActorGroupCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Attach/AttachToActorGroupCameraNode.cpp, строка 40 · function

```
void UE::Cameras::FAttachToActorGroupCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 40–52

```
42 Ветка препроцессора — #if WITH_EDITOR
43   Вызывает UpdateAttachmentReaders()
46 Объявляет — FTransform3d AttachTransform;
47 Если (AttachmentsReader.GetAttachmentTransform(OutResult.ContextDataTable, AttachTransform))
49   Объявляет — const FVector3d AttachLocation = AttachTransform.GetLocation();
50   Вызывает OutResult.CameraPose.SetLocation(AttachLocation)
```

<a id="sym-105519"></a>

## UE::Cameras::FAttachToActorGroupCameraNodeEvaluator::UpdateAttachmentReaders

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Attach/AttachToActorGroupCameraNode.cpp, строка 56 · function

```
void UE::Cameras::FAttachToActorGroupCameraNodeEvaluator::UpdateAttachmentReaders()
```

AST · строки 56–76

```
57 Пустое тело функции.
```

<a id="sym-105520"></a>

## UAttachToActorGroupCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Attach/AttachToActorGroupCameraNode.cpp, строка 82 · function

```
FCameraNodeEvaluatorPtr UAttachToActorGroupCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 82–86

```
84 Объявляет — using namespace UE::Cameras;
85 Возвращает Builder.BuildEvaluator<FAttachToActorGroupCameraNodeEvaluator>()
```

<a id="sym-105521"></a>

## UE::Cameras::FAttachToPlayerPawnCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Attach/AttachToPlayerPawnCameraNode.cpp, строка 24 · prototype

```
void UE::Cameras::FAttachToPlayerPawnCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-105522"></a>

## UE::Cameras::FAttachToPlayerPawnCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Attach/AttachToPlayerPawnCameraNode.cpp, строка 25 · prototype

```
void UE::Cameras::FAttachToPlayerPawnCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105524)

<a id="sym-105523"></a>

## UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Attach/AttachToPlayerPawnCameraNode.cpp, строка 38 · function

```
UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR(FAttachToPlayerPawnCameraNodeEvaluator)
```

Границы Ctags · строки 38–83

```
42 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::None)
44 Объявляет — const UAttachToPlayerPawnCameraNode* AttachNode = GetCameraNodeAs<UAttachToPlayerPawnCameraNode>();
45 Вызывает AttachToLocationReader.Initialize(AttachNode->AttachToLocation)
46 Вызывает AttachToRotationReader.Initialize(AttachNode->AttachToRotation)
48 Объявляет — APlayerController* PlayerController = Params.EvaluationContext->GetPlayerController();
49 Если (!PlayerController)
51   Если (Params.Evaluator->GetRole() == ECameraSystemEvaluatorRole::Game)
53     Вызывает UE_LOGF(LogCameraSystem, Error, "Can't run AttatchToPlayerPawn camera node because no player controller was found on the context.")
56   Записывает в bHasValidPlayerController значение false
57   Завершает вызов без значения
60 Объявляет — APawn* Pawn = PlayerController->GetPawnOrSpectator();
61 Если (!Pawn)
63   Вызывает UE_LOGF(LogCameraSystem, Error, "Can't run AttatchToPlayerPawn camera node because the player controller has no pawn.")
65   Записывает в bHasValidPlayerController значение false
66   Завершает вызов без значения
69 Если (!AttachNode->SocketName.IsNone() || !AttachNode->BoneName.IsNone())
71   Записывает в CachedSkeletalMeshComponent значение Pawn->FindComponentByClass<USkeletalMeshComponent>()
74 Записывает в CachedBoneName значение NAME_None
75 Если (CachedSkeletalMeshComponent)
77   Записывает в CachedBoneName значение AttachNode->BoneName
78   Если (!AttachNode->SocketName.IsNone())
80     Записывает в CachedBoneName значение CachedSkeletalMeshComponent->GetSocketBoneName(AttachNode->SocketName)
```

<a id="sym-105524"></a>

## UE::Cameras::FAttachToPlayerPawnCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Attach/AttachToPlayerPawnCameraNode.cpp, строка 85 · function

```
void UE::Cameras::FAttachToPlayerPawnCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 85–131

```
87 Ветка препроцессора — #if WITH_EDITOR
88   Если (Params.Evaluator && Params.Evaluator->GetRole() == ECameraSystemEvaluatorRole::EditorPreview)
91     Завершает вызов без значения
95 Если (!bHasValidPlayerController)
97   Завершает вызов без значения
100 Объявляет — APlayerController* PlayerController = Params.EvaluationContext->GetPlayerController();
101 Если (!ensure(PlayerController))
103   Записывает в bHasValidPlayerController значение false
104   Завершает вызов без значения
107 Объявляет — const APawn* Pawn = PlayerController->GetPawnOrSpectator();
108 Если (!ensure(Pawn))
110   Завершает вызов без значения
113 Объявляет — const bool bAttachToLocation = AttachToLocationReader.Get(OutResult.VariableTable);
114 Объявляет — const bool bAttachToRotation = AttachToRotationReader.Get(OutResult.VariableTable);
116 Объявляет — FTransform3d AttachTransform = Pawn->GetActorTransform();
117 Если (CachedSkeletalMeshComponent && !CachedBoneName.IsNone())
119   Записывает в AttachTransform значение CachedSkeletalMeshComponent->GetBoneTransform(CachedBoneName)
122 Если (bAttachToLocation)
124   Вызывает OutResult.CameraPose.SetLocation(AttachTransform.GetLocation())
127 Если (bAttachToRotation)
129   Вызывает OutResult.CameraPose.SetRotation(AttachTransform.GetRotation().Rotator())
```

<a id="sym-105525"></a>

## UAttachToPlayerPawnCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Attach/AttachToPlayerPawnCameraNode.cpp, строка 135 · function

```
FCameraNodeEvaluatorPtr UAttachToPlayerPawnCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 135–139

```
137 Объявляет — using namespace UE::Cameras;
138 Возвращает Builder.BuildEvaluator<FAttachToPlayerPawnCameraNodeEvaluator>()
```

<a id="sym-105526"></a>

## UE::Cameras::FCameraActorAttachmentInfoReader::FCameraActorAttachmentInfoReader

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Attach/CameraActorAttachmentInfo.cpp, строка 15 · function

```
UE::Cameras::FCameraActorAttachmentInfoReader::FCameraActorAttachmentInfoReader(const FCameraActorAttachmentInfo & InAttachmentInfo,FCameraContextDataID InDataID)
```

Передаёт управление Initialize с аргументами InAttachmentInfo, InDataID. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает Initialize(InAttachmentInfo, InDataID)
```

<a id="sym-105527"></a>

## UE::Cameras::FCameraActorAttachmentInfoReader::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Attach/CameraActorAttachmentInfo.cpp, строка 20 · function

```
void UE::Cameras::FCameraActorAttachmentInfoReader::Initialize(const FCameraActorAttachmentInfo & InAttachmentInfo,FCameraContextDataID InDataID)
```

AST · строки 20–26

```
22 Записывает в DefaultAttachmentInfo значение InAttachmentInfo
23 Записывает в DataID значение InDataID
25 Вызывает CacheAttachmentInfo(DefaultAttachmentInfo)
```

<a id="sym-105528"></a>

## UE::Cameras::FCameraActorAttachmentInfoReader::CacheAttachmentInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Attach/CameraActorAttachmentInfo.cpp, строка 28 · function

```
void UE::Cameras::FCameraActorAttachmentInfoReader::CacheAttachmentInfo(const FCameraActorAttachmentInfo & InAttachmentInfo)
```

AST · строки 28–50

```
30 Если (CachedAttachmentInfo != InAttachmentInfo)
32   Записывает в CachedAttachmentInfo значение InAttachmentInfo
34   Записывает в CachedSkeletalMeshComponent значение nullptr
35   Если (InAttachmentInfo.Actor && (!InAttachmentInfo.SocketName.IsNone() || !InAttachmentInfo.BoneName.IsNone()))
37     Записывает в CachedSkeletalMeshComponent значение InAttachmentInfo.Actor->FindComponentByClass<USkeletalMeshComponent>()
40   Записывает в CachedBoneName значение NAME_None
41   Если (CachedSkeletalMeshComponent)
43     Записывает в CachedBoneName значение InAttachmentInfo.BoneName
44     Если (!InAttachmentInfo.SocketName.IsNone())
46       Записывает в CachedBoneName значение CachedSkeletalMeshComponent->GetSocketBoneName(InAttachmentInfo.SocketName)
```

<a id="sym-105529"></a>

## UE::Cameras::FCameraActorAttachmentInfoReader::GetAttachmentTransform

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Attach/CameraActorAttachmentInfo.cpp, строка 52 · function

```
bool UE::Cameras::FCameraActorAttachmentInfoReader::GetAttachmentTransform(const FCameraContextDataTable & ContextDataTable,FTransform3d & OutTransform)
```

AST · строки 52–77

```
54 Если (DataID.IsValid())
56   Если (const FCameraActorAttachmentInfo* NewAttachmentInfo = ContextDataTable.TryGetData<FCameraActorAttachmentInfo>(DataID))
58     Вызывает CacheAttachmentInfo(*NewAttachmentInfo)
60   Иначе
62     Вызывает CacheAttachmentInfo(DefaultAttachmentInfo)
66 Если (CachedSkeletalMeshComponent && !CachedBoneName.IsNone())
68   Записывает в OutTransform значение CachedSkeletalMeshComponent->GetBoneTransform(CachedBoneName)
69   Возвращает true
71 Иначе
71   Если (CachedAttachmentInfo.Actor)
73     Записывает в OutTransform значение CachedAttachmentInfo.Actor->GetTransform()
74     Возвращает true
76 Возвращает false
```

<a id="sym-105530"></a>

## UE::Cameras::FCameraActorAttachmentInfoArrayReader::FCameraActorAttachmentInfoArrayReader

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Attach/CameraActorAttachmentInfo.cpp, строка 79 · function

```
UE::Cameras::FCameraActorAttachmentInfoArrayReader::FCameraActorAttachmentInfoArrayReader(TConstArrayView<FCameraActorAttachmentInfo> InAttachmentInfos,FCameraContextDataID InDataID)
```

Передаёт управление Initialize с аргументами InAttachmentInfos, InDataID. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает Initialize(InAttachmentInfos, InDataID)
```

<a id="sym-105531"></a>

## UE::Cameras::FCameraActorAttachmentInfoArrayReader::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Attach/CameraActorAttachmentInfo.cpp, строка 84 · function

```
void UE::Cameras::FCameraActorAttachmentInfoArrayReader::Initialize(TConstArrayView<FCameraActorAttachmentInfo> InAttachmentInfos,FCameraContextDataID InDataID)
```

AST · строки 84–89

```
86 Записывает в DataID значение InDataID
88 Вызывает CacheAttachmentInfos(InAttachmentInfos)
```

<a id="sym-105532"></a>

## UE::Cameras::FCameraActorAttachmentInfoArrayReader::CacheAttachmentInfos

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Attach/CameraActorAttachmentInfo.cpp, строка 91 · function

```
void UE::Cameras::FCameraActorAttachmentInfoArrayReader::CacheAttachmentInfos(TConstArrayView<FCameraActorAttachmentInfo> InAttachmentInfos)
```

AST · строки 91–99

```
93 Вызывает Readers.SetNum(InAttachmentInfos.Num())
95 Цикл — for (int32 Index = 0; Index < InAttachmentInfos.Num(); ++Index)
97   Вызывает Readers[Index].CacheAttachmentInfo(InAttachmentInfos[Index])
```

<a id="sym-105533"></a>

## UE::Cameras::FCameraActorAttachmentInfoArrayReader::GetAttachmentTransform

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Attach/CameraActorAttachmentInfo.cpp, строка 101 · function

```
bool UE::Cameras::FCameraActorAttachmentInfoArrayReader::GetAttachmentTransform(const FCameraContextDataTable & ContextDataTable,FTransform3d & OutTransform)
```

AST · строки 101–153

```
103 Если (DataID.IsValid())
105   Объявляет — TConstArrayView<FCameraActorAttachmentInfo> NewAttachmentInfos;
106   Если (ContextDataTable.TryGetArrayData<FCameraActorAttachmentInfo>(DataID, NewAttachmentInfos))
108     Вызывает CacheAttachmentInfos(NewAttachmentInfos)
112 Если (Readers.IsEmpty())
114   Возвращает false
117 Операция — struct FComputedAttachmentInfo { FTransform3d Transform; float Weight = 1.f; }
123 Объявляет — TArray<FComputedAttachmentInfo> ComputedAttachments;
124 Вызывает ComputedAttachments.SetNum(Readers.Num())
126 Цикл — for (int32 Index = 0; Index < Readers.Num(); ++Index)
128   Объявляет — FCameraActorAttachmentInfoReader& Reader(Readers[Index]);
129   Объявляет — FComputedAttachmentInfo& ComputedAttachment(ComputedAttachments[Index]);
130   Объявляет — const bool bGotAttachment = Reader.GetAttachmentTransform(ContextDataTable, ComputedAttachment.Transform);
131   Записывает в ComputedAttachment.Weight значение bGotAttachment ? Reader.CachedAttachmentInfo.Weight : 0.f
134 Объявляет — float TotalWeight = Algo::Accumulate( ComputedAttachments, 0.f, [](float Cur, const FComputedAttachmentInfo& Item) { return Cur + Item.Weight; });
138 Если (TotalWeight == 0.f)
140   Возвращает false
143 Записывает в OutTransform значение FTransform3d::Identity
144 Перебор — for (const FComputedAttachmentInfo& ComputedAttachment : ComputedAttachments)
146   Если (ComputedAttachment.Weight > 0.f)
148     Вызывает OutTransform.BlendWith(ComputedAttachment.Transform, ComputedAttachment.Weight / TotalWeight)
152 Возвращает true
```

<a id="sym-105534"></a>

## UE::Cameras::FCameraActorAttachmentInfoArrayReader::GetAttachmentTransform::__anon78679d950102

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Attach/CameraActorAttachmentInfo.cpp, строка 137 · function

```
UE::Cameras::FCameraActorAttachmentInfoArrayReader::GetAttachmentTransform::__anon78679d950102(float Cur, const FComputedAttachmentInfo& Item)
```

Лямбда AST · строки 137–137

```
137 Захват лямбды — []
137 Возвращает Cur + Item.Weight
```

<a id="sym-105535"></a>

## UE::Cameras::FCameraActorAttachmentInfoReader::RenderAttachmentInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Attach/CameraActorAttachmentInfo.cpp, строка 157 · function

```
FString UE::Cameras::FCameraActorAttachmentInfoReader::RenderAttachmentInfo() const
```

AST · строки 157–160

```
159 Возвращает FString::Printf(TEXT("Actor '%s' (Bone '%s')"), *GetNameSafe(CachedAttachmentInfo.Actor), *CachedBoneName.ToString())
```

<a id="sym-105536"></a>

## UE::Cameras::Internal::SinOut

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/EasingBlendCameraNode.cpp, строка 16 · function

```
float UE::Cameras::Internal::SinOut(float InTime)
```

Возвращает результат FMath::Sin с аргументами .5f * UE_PI * InTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает FMath::Sin(.5f * UE_PI * InTime)
```

<a id="sym-105537"></a>

## UE::Cameras::Internal::SinIn

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/EasingBlendCameraNode.cpp, строка 21 · function

```
float UE::Cameras::Internal::SinIn(float InTime)
```

AST · строки 21–24

```
23 Возвращает 1.f - SinOut(1.f - InTime)
```

<a id="sym-105538"></a>

## UE::Cameras::Internal::PowIn

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/EasingBlendCameraNode.cpp, строка 26 · function

```
float UE::Cameras::Internal::PowIn(float InTime,float Power)
```

Возвращает результат FMath::Pow с аргументами InTime, Power. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает FMath::Pow(InTime, Power)
```

<a id="sym-105539"></a>

## UE::Cameras::Internal::PowOut

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/EasingBlendCameraNode.cpp, строка 31 · function

```
float UE::Cameras::Internal::PowOut(float InTime,float Power)
```

AST · строки 31–34

```
33 Возвращает 1.f - FMath::Pow(1.f - InTime, Power)
```

<a id="sym-105540"></a>

## UE::Cameras::Internal::ExpIn

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/EasingBlendCameraNode.cpp, строка 36 · function

```
float UE::Cameras::Internal::ExpIn(float InTime)
```

AST · строки 36–39

```
38 Возвращает FMath::Pow(2, 10*(InTime - 1.f))
```

<a id="sym-105541"></a>

## UE::Cameras::Internal::ExpOut

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/EasingBlendCameraNode.cpp, строка 41 · function

```
float UE::Cameras::Internal::ExpOut(float InTime)
```

AST · строки 41–44

```
43 Возвращает 1.f - ExpIn(1.f - InTime)
```

<a id="sym-105542"></a>

## UE::Cameras::Internal::CircIn

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/EasingBlendCameraNode.cpp, строка 46 · function

```
float UE::Cameras::Internal::CircIn(float InTime)
```

AST · строки 46–49

```
48 Возвращает 1.f - FMath::Sqrt(1-InTime*InTime)
```

<a id="sym-105543"></a>

## UE::Cameras::Internal::CircOut

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/EasingBlendCameraNode.cpp, строка 51 · function

```
float UE::Cameras::Internal::CircOut(float InTime)
```

AST · строки 51–54

```
53 Возвращает 1.f - CircIn(1.f - InTime)
```

<a id="sym-105544"></a>

## UE::Cameras::Internal::EvaluateEasing

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/EasingBlendCameraNode.cpp, строка 56 · function

```
float UE::Cameras::Internal::EvaluateEasing(EEasingCameraBlendType BlendType,float Factor)
```

AST · строки 56–122

```
59 Объявляет — const float InTime = Factor * 2.f;
60 Объявляет — const float OutTime = (Factor - .5f) * 2.f;
62 Выбор ветви — switch (BlendType)
64   Ветка EEasingCameraBlendType::SinIn
65     Возвращает SinIn(Factor)
66   Ветка EEasingCameraBlendType::SinOut
67     Возвращает SinOut(Factor)
68   Ветка EEasingCameraBlendType::SinInOut
69     Возвращает InTime < 1.f ? .5f * SinIn(InTime) : .5f + .5f * SinOut(OutTime)
71   Ветка EEasingCameraBlendType::QuadIn
72     Возвращает PowIn(Factor,2)
73   Ветка EEasingCameraBlendType::QuadOut
74     Возвращает PowOut(Factor,2)
75   Ветка EEasingCameraBlendType::QuadInOut
76     Возвращает InTime < 1.f ? .5f * PowIn(InTime, 2) : .5f + .5f * PowOut(OutTime, 2)
78   Ветка EEasingCameraBlendType::Cubic
79     Возвращает FMath::Clamp<float>(FMath::CubicInterp<float>(0.f, 0.f, 1.f, 0.f, Factor), 0.f, 1.f)
80   Ветка EEasingCameraBlendType::CubicIn
81     Возвращает PowIn(Factor,3)
82   Ветка EEasingCameraBlendType::CubicOut
83     Возвращает PowOut(Factor,3)
84   Ветка EEasingCameraBlendType::CubicInOut
85     Возвращает InTime < 1.f ? .5f * PowIn(InTime,3) : .5f + .5f * PowOut(OutTime, 3)
87   Ветка EEasingCameraBlendType::HermiteCubicInOut
88     Возвращает FMath::Clamp<float>(FMath::SmoothStep(0.0f, 1.0f, Factor), 0.0f, 1.0f)
90   Ветка EEasingCameraBlendType::QuartIn
91     Возвращает PowIn(Factor, 4)
92   Ветка EEasingCameraBlendType::QuartOut
93     Возвращает PowOut(Factor, 4)
94   Ветка EEasingCameraBlendType::QuartInOut
95     Возвращает InTime < 1.f ? .5f * PowIn(InTime, 4) : .5f + .5f * PowOut(OutTime, 4)
97   Ветка EEasingCameraBlendType::QuintIn
98     Возвращает PowIn(Factor,5)
99   Ветка EEasingCameraBlendType::QuintOut
100     Возвращает PowOut(Factor,5)
101   Ветка EEasingCameraBlendType::QuintInOut
102     Возвращает InTime < 1.f ? .5f * PowIn(InTime, 5) : .5f + .5f * PowOut(OutTime, 5)
104   Ветка EEasingCameraBlendType::ExpoIn
105     Возвращает ExpIn(Factor)
106   Ветка EEasingCameraBlendType::ExpoOut
107     Возвращает ExpOut(Factor)
108   Ветка EEasingCameraBlendType::ExpoInOut
109     Возвращает InTime < 1.f ? .5f * ExpIn(InTime) : .5f + .5f * ExpOut(OutTime)
111   Ветка EEasingCameraBlendType::CircIn
112     Возвращает CircIn(Factor)
113   Ветка EEasingCameraBlendType::CircOut
114     Возвращает CircOut(Factor)
115   Ветка EEasingCameraBlendType::CircInOut
116     Возвращает InTime < 1.f ? .5f * CircIn(InTime) : .5f + .5f * CircOut(OutTime)
118   Ветка EEasingCameraBlendType::Linear
119   Ветка default
120     Возвращает Factor
```

<a id="sym-105545"></a>

## UE::Cameras::FEasingBlendCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/EasingBlendCameraNode.cpp, строка 132 · prototype

```
void UE::Cameras::FEasingBlendCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-105546"></a>

## UE::Cameras::FEasingBlendCameraNodeEvaluator::OnComputeBlendFactor

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/EasingBlendCameraNode.cpp, строка 133 · prototype

```
void UE::Cameras::FEasingBlendCameraNodeEvaluator::OnComputeBlendFactor(const FCameraNodeEvaluationParams & Params,FSimpleBlendCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105548)

<a id="sym-105547"></a>

## UE::Cameras::UE_DEFINE_BLEND_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/EasingBlendCameraNode.cpp, строка 140 · function

```
UE::Cameras::UE_DEFINE_BLEND_CAMERA_NODE_EVALUATOR(FEasingBlendCameraNodeEvaluator)
```

Границы Ctags · строки 140–150

```
144 Вызывает Super::OnInitialize(Params, OutResult)
146 Объявляет — const UEasingBlendCameraNode* BlendNode = GetCameraNodeAs<UEasingBlendCameraNode>();
147 Объявляет — TCameraContextDataReader<EEasingCameraBlendType> BlendTypeReader;
148 Вызывает BlendTypeReader.Initialize(&BlendNode->BlendType, BlendNode->BlendTypeDataID)
149 Записывает в BlendType значение BlendTypeReader.Get(OutResult.ContextDataTable)
```

<a id="sym-105548"></a>

## UE::Cameras::FEasingBlendCameraNodeEvaluator::OnComputeBlendFactor

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/EasingBlendCameraNode.cpp, строка 152 · function

```
void UE::Cameras::FEasingBlendCameraNodeEvaluator::OnComputeBlendFactor(const FCameraNodeEvaluationParams & Params,FSimpleBlendCameraNodeEvaluationResult & OutResult)
```

AST · строки 152–158

```
154 Объявляет — using namespace UE::Cameras::Internal;
156 Объявляет — const float TimeFactor = GetTimeFactor();
157 Записывает в OutResult.BlendFactor значение EvaluateEasing(BlendType, TimeFactor)
```

<a id="sym-105549"></a>

## UEasingBlendCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/EasingBlendCameraNode.cpp, строка 162 · function

```
FCameraNodeEvaluatorPtr UEasingBlendCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 162–166

```
164 Объявляет — using namespace UE::Cameras;
165 Возвращает Builder.BuildEvaluator<FEasingBlendCameraNodeEvaluator>()
```

<a id="sym-105550"></a>

## UE::Cameras::UE_DEFINE_BLEND_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/InterruptedBlendCameraNode.cpp, строка 8 · function

```
UE::Cameras::UE_DEFINE_BLEND_CAMERA_NODE_EVALUATOR(FInterruptedBlendCameraNodeEvaluator)
```

Передаёт управление SetNodeEvaluatorFlags с аргументами ECameraNodeEvaluatorFlags::None. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 8–13

```
12 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::None)
```

<a id="sym-105551"></a>

## UE::Cameras::FInterruptedBlendCameraNodeEvaluator::FInterruptedBlendCameraNodeEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/InterruptedBlendCameraNode.cpp, строка 15 · function

```
UE::Cameras::FInterruptedBlendCameraNodeEvaluator::FInterruptedBlendCameraNodeEvaluator(FBlendCameraNodeEvaluator * InChildBlend,FBlendCameraNodeEvaluator * InFrozenBlend)
```

AST · строки 15–20

```
16 Инициализирует — : ChildBlend(InChildBlend) , FrozenBlend(InFrozenBlend)
19 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::None)
```

<a id="sym-105552"></a>

## UE::Cameras::FInterruptedBlendCameraNodeEvaluator::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/InterruptedBlendCameraNode.cpp, строка 22 · function

```
FCameraNodeEvaluatorChildrenView UE::Cameras::FInterruptedBlendCameraNodeEvaluator::OnGetChildren()
```

AST · строки 22–25

```
24 Возвращает FCameraNodeEvaluatorChildrenView{ ChildBlend, FrozenBlend }
```

<a id="sym-105553"></a>

## UE::Cameras::FInterruptedBlendCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/InterruptedBlendCameraNode.cpp, строка 27 · function

```
void UE::Cameras::FInterruptedBlendCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 27–34

```
29 Если (ChildBlend)
31   Вызывает ChildBlend->Run(Params, OutResult)
```

<a id="sym-105554"></a>

## UE::Cameras::FInterruptedBlendCameraNodeEvaluator::OnBlendParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/InterruptedBlendCameraNode.cpp, строка 36 · function

```
void UE::Cameras::FInterruptedBlendCameraNodeEvaluator::OnBlendParameters(const FCameraNodePreBlendParams & Params,FCameraNodePreBlendResult & OutResult)
```

AST · строки 36–50

```
38 Вызывает FrozenResult.VariableTable.OverrideAll(OutResult.VariableTable, true)
40 Если (FrozenBlend)
42   Объявляет — FCameraNodePreBlendResult FrozenPreBlendResult(FrozenResult.VariableTable);
43   Вызывает FrozenBlend->BlendParameters(Params, FrozenPreBlendResult)
45 Если (ChildBlend)
47   Объявляет — FCameraNodePreBlendParams FrozenPreBlendParams(Params.EvaluationParams, Params.LastCameraPose, FrozenResult.VariableTable);
48   Вызывает ChildBlend->BlendParameters(FrozenPreBlendParams, OutResult)
```

<a id="sym-105555"></a>

## UE::Cameras::FInterruptedBlendCameraNodeEvaluator::OnBlendResults

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/InterruptedBlendCameraNode.cpp, строка 52 · function

```
void UE::Cameras::FInterruptedBlendCameraNodeEvaluator::OnBlendResults(const FCameraNodeBlendParams & Params,FCameraNodeBlendResult & OutResult)
```

AST · строки 52–66

```
54 Вызывает FrozenResult.OverrideAll(OutResult.BlendedResult, true)
56 Если (FrozenBlend)
58   Объявляет — FCameraNodeBlendResult FrozenBlendResult(FrozenResult);
59   Вызывает FrozenBlend->BlendResults(Params, FrozenBlendResult)
61 Если (ChildBlend)
63   Объявляет — FCameraNodeBlendParams FrozenBlendParams(Params.ChildParams, FrozenResult);
64   Вызывает ChildBlend->BlendResults(FrozenBlendParams, OutResult)
```

<a id="sym-105556"></a>

## UE::Cameras::FLinearBlendCameraNodeEvaluator::OnComputeBlendFactor

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/LinearBlendCameraNode.cpp, строка 15 · prototype

```
void UE::Cameras::FLinearBlendCameraNodeEvaluator::OnComputeBlendFactor(const FCameraNodeEvaluationParams & Params,FSimpleBlendCameraNodeEvaluationResult & OutResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-105557"></a>

## UE::Cameras::UE_DEFINE_BLEND_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/LinearBlendCameraNode.cpp, строка 18 · function

```
UE::Cameras::UE_DEFINE_BLEND_CAMERA_NODE_EVALUATOR(FLinearBlendCameraNodeEvaluator)
```

Границы Ctags · строки 18–24

```
22 Объявляет — const ULinearBlendCameraNode* BlendNode = GetCameraNodeAs<ULinearBlendCameraNode>();
23 Записывает в OutResult.BlendFactor значение FMath::Lerp(0.f, 1.f, GetTimeFactor())
```

<a id="sym-105558"></a>

## ULinearBlendCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/LinearBlendCameraNode.cpp, строка 28 · function

```
FCameraNodeEvaluatorPtr ULinearBlendCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 28–32

```
30 Объявляет — using namespace UE::Cameras;
31 Возвращает Builder.BuildEvaluator<FLinearBlendCameraNodeEvaluator>()
```

<a id="sym-105559"></a>

## UE::Cameras::FLocationRotationBlendCameraNodeEvaluator::FLocationRotationBlendCameraNodeEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/LocationRotationBlendCameraNode.cpp, строка 21 · function

```
UE::Cameras::FLocationRotationBlendCameraNodeEvaluator::FLocationRotationBlendCameraNodeEvaluator()
```

Передаёт управление SetNodeEvaluatorFlags с аргументами ECameraNodeEvaluatorFlags::None. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::None)
```

<a id="sym-105560"></a>

## UE::Cameras::FLocationRotationBlendCameraNodeEvaluator::OnBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/LocationRotationBlendCameraNode.cpp, строка 29 · prototype

```
void UE::Cameras::FLocationRotationBlendCameraNodeEvaluator::OnBuild(const FCameraNodeEvaluatorBuildParams & Params)
```

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-105561"></a>

## UE::Cameras::FLocationRotationBlendCameraNodeEvaluator::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/LocationRotationBlendCameraNode.cpp, строка 30 · prototype

```
FCameraNodeEvaluatorChildrenView UE::Cameras::FLocationRotationBlendCameraNodeEvaluator::OnGetChildren()
```

[Разбор связанной реализации](symbols-0106.md#sym-105570)

<a id="sym-105562"></a>

## UE::Cameras::FLocationRotationBlendCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/LocationRotationBlendCameraNode.cpp, строка 31 · prototype

```
void UE::Cameras::FLocationRotationBlendCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105572)

<a id="sym-105563"></a>

## UE::Cameras::FLocationRotationBlendCameraNodeEvaluator::OnBlendParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/LocationRotationBlendCameraNode.cpp, строка 32 · prototype

```
void UE::Cameras::FLocationRotationBlendCameraNodeEvaluator::OnBlendParameters(const FCameraNodePreBlendParams & Params,FCameraNodePreBlendResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105571)

<a id="sym-105564"></a>

## UE::Cameras::FLocationRotationBlendCameraNodeEvaluator::OnBlendResults

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/LocationRotationBlendCameraNode.cpp, строка 33 · prototype

```
void UE::Cameras::FLocationRotationBlendCameraNodeEvaluator::OnBlendResults(const FCameraNodeBlendParams & Params,FCameraNodeBlendResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105573)

<a id="sym-105565"></a>

## UE::Cameras::FLocationRotationBlendCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/LocationRotationBlendCameraNode.cpp, строка 35 · prototype

```
void UE::Cameras::FLocationRotationBlendCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

[Разбор связанной реализации](symbols-0106.md#sym-105574)

<a id="sym-105566"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/LocationRotationBlendCameraNode.cpp, строка 48 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(float,LocationBlendFactor)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105567"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/LocationRotationBlendCameraNode.cpp, строка 49 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(float,RotationBlendFactor)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105568"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/LocationRotationBlendCameraNode.cpp, строка 50 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(float,OtherBlendFactor)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105569"></a>

## UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK_WITH_FIELDS

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/LocationRotationBlendCameraNode.cpp, строка 53 · function

```
UE_DECLARE_CAMERA_DEBUG_BLOCK_END () UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK_WITH_FIELDS(FLocationRotationBlendCameraDebugBlock)
```

Границы Ctags · строки 53–70

```
57 Объявляет — const ULocationRotationBlendCameraNode* LocationRotationBlend = GetCameraNodeAs<ULocationRotationBlendCameraNode>();
58 Если (LocationRotationBlend->LocationBlend)
60   Записывает в LocationBlendEvaluator значение Params.BuildEvaluatorAs<FSimpleBlendCameraNodeEvaluator>(LocationRotationBlend->LocationBlend)
62 Если (LocationRotationBlend->RotationBlend)
64   Записывает в RotationBlendEvaluator значение Params.BuildEvaluatorAs<FSimpleBlendCameraNodeEvaluator>(LocationRotationBlend->RotationBlend)
66 Если (LocationRotationBlend->OtherBlend)
68   Записывает в OtherBlendEvaluator значение Params.BuildEvaluatorAs<FSimpleBlendCameraNodeEvaluator>(LocationRotationBlend->OtherBlend)
```

<a id="sym-105570"></a>

## UE::Cameras::FLocationRotationBlendCameraNodeEvaluator::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/LocationRotationBlendCameraNode.cpp, строка 72 · function

```
FCameraNodeEvaluatorChildrenView UE::Cameras::FLocationRotationBlendCameraNodeEvaluator::OnGetChildren()
```

Возвращает результат FCameraNodeEvaluatorChildrenView с аргументами { LocationBlendEvaluator, RotationBlendEvaluator, OtherBlendEvaluator }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает FCameraNodeEvaluatorChildrenView({ LocationBlendEvaluator, RotationBlendEvaluator, OtherBlendEvaluator })
```

<a id="sym-105571"></a>

## UE::Cameras::FLocationRotationBlendCameraNodeEvaluator::OnBlendParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/LocationRotationBlendCameraNode.cpp, строка 77 · function

```
void UE::Cameras::FLocationRotationBlendCameraNodeEvaluator::OnBlendParameters(const FCameraNodePreBlendParams & Params,FCameraNodePreBlendResult & OutResult)
```

AST · строки 77–87

```
79 Если (OtherBlendEvaluator)
81   Вызывает OtherBlendEvaluator->BlendParameters(Params, OutResult)
83 Иначе
85   Вызывает FPopBlendCameraNodeHelper::PopParameters(Params, OutResult)
```

<a id="sym-105572"></a>

## UE::Cameras::FLocationRotationBlendCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/LocationRotationBlendCameraNode.cpp, строка 89 · function

```
void UE::Cameras::FLocationRotationBlendCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 89–103

```
91 Если (LocationBlendEvaluator)
93   Вызывает LocationBlendEvaluator->Run(Params, OutResult)
95 Если (RotationBlendEvaluator)
97   Вызывает RotationBlendEvaluator->Run(Params, OutResult)
99 Если (OtherBlendEvaluator)
101   Вызывает OtherBlendEvaluator->Run(Params, OutResult)
```

<a id="sym-105573"></a>

## UE::Cameras::FLocationRotationBlendCameraNodeEvaluator::OnBlendResults

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/LocationRotationBlendCameraNode.cpp, строка 105 · function

```
void UE::Cameras::FLocationRotationBlendCameraNodeEvaluator::OnBlendResults(const FCameraNodeBlendParams & Params,FCameraNodeBlendResult & OutResult)
```

AST с фрагментами · строки 105–157

```
107 Объявляет — const FCameraNodeEvaluationResult& ChildResult(Params.ChildResult);
108 Операция — FCameraNodeEvaluationResult& BlendedResult(OutResult.BlendedResult)
111 Объявляет — const FVector FromLocation = BlendedResult.CameraPose.GetLocation();
112 Объявляет — const FRotator FromRotation = BlendedResult.CameraPose.GetRotation();
115 Объявляет — bool bOtherBlendFull = true;
116 Объявляет — bool bOtherBlendFinished = true;
117 Если (OtherBlendEvaluator)
119   Вызывает OtherBlendEvaluator->BlendResults(Params, OutResult)
121   Записывает в bOtherBlendFull значение OutResult.bIsBlendFull
122   Записывает в bOtherBlendFinished значение OutResult.bIsBlendFinished
124 Иначе
126   Вызывает FPopBlendCameraNodeHelper::PopResults(Params, OutResult)
129 Объявляет — bool bLocationBlendFull = bOtherBlendFull;
130 Объявляет — bool bLocationBlendFinished = bOtherBlendFinished;
131 Если (LocationBlendEvaluator)
133   Объявляет — const float LocationBlendFactor = LocationBlendEvaluator->GetBlendFactor();
134   Объявляет — const FVector ToLocation = ChildResult.CameraPose.GetLocation();
135   Объявляет — const FVector BlendedLocation = FMath::Lerp(FromLocation, ToLocation, LocationBlendFactor);
136   Вызывает BlendedResult.CameraPose.SetLocation(BlendedLocation)
138   Записывает в bLocationBlendFull значение LocationBlendEvaluator->IsBlendFull()
139   Записывает в bLocationBlendFinished значение LocationBlendEvaluator->IsBlendFinished()
142 Объявляет — bool bRotationBlendFull = bOtherBlendFull;
143 Объявляет — bool bRotationBlendFinished = bOtherBlendFinished;
144 Если (RotationBlendEvaluator)
146   Объявляет — const float RotationBlendFactor = RotationBlendEvaluator->GetBlendFactor();
147   Объявляет — const FRotator ToRotation = ChildResult.CameraPose.GetRotation();
148   Объявляет — const FRotator BlendedRotation = FMath::Lerp(FromRotation, ToRotation, RotationBlendFactor);
149   Вызывает BlendedResult.CameraPose.SetRotation(BlendedRotation)
151   Записывает в bRotationBlendFull значение RotationBlendEvaluator->IsBlendFull()
152   Записывает в bRotationBlendFinished значение RotationBlendEvaluator->IsBlendFinished()
155 Записывает в OutResult.bIsBlendFull значение (bOtherBlendFull && bLocationBlendFull && bRotationBlendFull)
156 Записывает в OutResult.bIsBlendFinished значение (bOtherBlendFinished && bLocationBlendFinished && bRotationBlendFinished)
```

<a id="sym-105574"></a>

## UE::Cameras::FLocationRotationBlendCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/LocationRotationBlendCameraNode.cpp, строка 161 · function

```
void UE::Cameras::FLocationRotationBlendCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

AST · строки 161–167

```
163 Объявляет — FLocationRotationBlendCameraDebugBlock& DebugBlock = Builder.AttachDebugBlock<FLocationRotationBlendCameraDebugBlock>();
164 Записывает в DebugBlock.LocationBlendFactor значение LocationBlendEvaluator ? LocationBlendEvaluator->GetBlendFactor() : -1.f
165 Записывает в DebugBlock.RotationBlendFactor значение RotationBlendEvaluator ? RotationBlendEvaluator->GetBlendFactor() : -1.f
166 Записывает в DebugBlock.OtherBlendFactor значение OtherBlendEvaluator ? OtherBlendEvaluator->GetBlendFactor() : -1.f
```

<a id="sym-105575"></a>

## UE::Cameras::FLocationRotationBlendCameraDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/LocationRotationBlendCameraNode.cpp, строка 169 · function

```
void UE::Cameras::FLocationRotationBlendCameraDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 169–183

```
171 Если (LocationBlendFactor >= 0.f)
173   Вызывает Renderer.AddText(TEXT("location %.2f%% "), LocationBlendFactor * 100.f)
175 Если (RotationBlendFactor >= 0.f)
177   Вызывает Renderer.AddText(TEXT("rotation %.2f%% "), RotationBlendFactor * 100.f)
179 Если (OtherBlendFactor >= 0.f)
181   Вызывает Renderer.AddText(TEXT("other %.2f%% "), OtherBlendFactor * 100.f)
```

<a id="sym-105576"></a>

## ULocationRotationBlendCameraNode::ULocationRotationBlendCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/LocationRotationBlendCameraNode.cpp, строка 189 · function

```
ULocationRotationBlendCameraNode::ULocationRotationBlendCameraNode(const FObjectInitializer & ObjInit)
```

AST · строки 189–193

```
190 Инициализирует — : Super(ObjInit)
192 Вызывает AddNodeFlags(ECameraNodeFlags::CustomGetChildren)
```

<a id="sym-105577"></a>

## ULocationRotationBlendCameraNode::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/LocationRotationBlendCameraNode.cpp, строка 195 · function

```
FCameraNodeChildrenView ULocationRotationBlendCameraNode::OnGetChildren()
```

Возвращает результат FCameraNodeChildrenView с аргументами { LocationBlend, RotationBlend, OtherBlend }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает FCameraNodeChildrenView({ LocationBlend, RotationBlend, OtherBlend })
```

<a id="sym-105578"></a>

## ULocationRotationBlendCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/LocationRotationBlendCameraNode.cpp, строка 200 · function

```
FCameraNodeEvaluatorPtr ULocationRotationBlendCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 200–204

```
202 Объявляет — using namespace UE::Cameras;
203 Возвращает Builder.BuildEvaluator<FLocationRotationBlendCameraNodeEvaluator>()
```

<a id="sym-105579"></a>

## UE::Cameras::FOrbitBlendCameraNodeEvaluator::FOrbitBlendCameraNodeEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/OrbitBlendCameraNode.cpp, строка 29 · function

```
UE::Cameras::FOrbitBlendCameraNodeEvaluator::FOrbitBlendCameraNodeEvaluator()
```

Передаёт управление SetNodeEvaluatorFlags с аргументами ECameraNodeEvaluatorFlags::NeedsSerialize. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::NeedsSerialize)
```

<a id="sym-105580"></a>

## UE::Cameras::FOrbitBlendCameraNodeEvaluator::OnBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/OrbitBlendCameraNode.cpp, строка 37 · prototype

```
void UE::Cameras::FOrbitBlendCameraNodeEvaluator::OnBuild(const FCameraNodeEvaluatorBuildParams & Params)
```

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-105581"></a>

## UE::Cameras::FOrbitBlendCameraNodeEvaluator::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/OrbitBlendCameraNode.cpp, строка 38 · prototype

```
FCameraNodeEvaluatorChildrenView UE::Cameras::FOrbitBlendCameraNodeEvaluator::OnGetChildren()
```

[Разбор связанной реализации](symbols-0106.md#sym-105593)

<a id="sym-105582"></a>

## UE::Cameras::FOrbitBlendCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/OrbitBlendCameraNode.cpp, строка 39 · prototype

```
void UE::Cameras::FOrbitBlendCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105595)

<a id="sym-105583"></a>

## UE::Cameras::FOrbitBlendCameraNodeEvaluator::OnBlendParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/OrbitBlendCameraNode.cpp, строка 40 · prototype

```
void UE::Cameras::FOrbitBlendCameraNodeEvaluator::OnBlendParameters(const FCameraNodePreBlendParams & Params,FCameraNodePreBlendResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105594)

<a id="sym-105584"></a>

## UE::Cameras::FOrbitBlendCameraNodeEvaluator::OnBlendResults

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/OrbitBlendCameraNode.cpp, строка 41 · prototype

```
void UE::Cameras::FOrbitBlendCameraNodeEvaluator::OnBlendResults(const FCameraNodeBlendParams & Params,FCameraNodeBlendResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105596)

<a id="sym-105585"></a>

## UE::Cameras::FOrbitBlendCameraNodeEvaluator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/OrbitBlendCameraNode.cpp, строка 42 · prototype

```
void UE::Cameras::FOrbitBlendCameraNodeEvaluator::OnSerialize(const FCameraNodeEvaluatorSerializeParams & Params,FArchive & Ar)
```

[Разбор связанной реализации](symbols-0106.md#sym-105597)

<a id="sym-105586"></a>

## UE::Cameras::FOrbitBlendCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/OrbitBlendCameraNode.cpp, строка 44 · prototype

```
void UE::Cameras::FOrbitBlendCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

[Разбор связанной реализации](symbols-0106.md#sym-105598)

<a id="sym-105587"></a>

## UE::Cameras::FOrbitBlendCameraNodeEvaluator::ClosestPoints

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/OrbitBlendCameraNode.cpp, строка 47 · prototype

```
bool UE::Cameras::FOrbitBlendCameraNodeEvaluator::ClosestPoints(const FRay3d & A,const FRay3d & B,double & OutParameterA,double & OutParameterB)
```

[Разбор связанной реализации](symbols-0106.md#sym-105600)

<a id="sym-105588"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/OrbitBlendCameraNode.cpp, строка 69 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(FVector3d,DeltaLocation)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105589"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/OrbitBlendCameraNode.cpp, строка 70 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(FRotator3d,DeltaRotation)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105590"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/OrbitBlendCameraNode.cpp, строка 71 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(float,SmoothingTimeLeft)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105591"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/OrbitBlendCameraNode.cpp, строка 72 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(bool,bIsActive)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105592"></a>

## UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK_WITH_FIELDS

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/OrbitBlendCameraNode.cpp, строка 75 · function

```
UE_DECLARE_CAMERA_DEBUG_BLOCK_END () UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK_WITH_FIELDS(FOrbitBlendCameraDebugBlock)
```

Границы Ctags · строки 75–84

```
79 Объявляет — const UOrbitBlendCameraNode* OrbitBlend = GetCameraNodeAs<UOrbitBlendCameraNode>();
80 Если (OrbitBlend->DrivingBlend)
82   Записывает в DrivingBlendEvaluator значение Params.BuildEvaluatorAs<FSimpleBlendCameraNodeEvaluator>(OrbitBlend->DrivingBlend)
```

<a id="sym-105593"></a>

## UE::Cameras::FOrbitBlendCameraNodeEvaluator::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/OrbitBlendCameraNode.cpp, строка 86 · function

```
FCameraNodeEvaluatorChildrenView UE::Cameras::FOrbitBlendCameraNodeEvaluator::OnGetChildren()
```

Возвращает результат FCameraNodeEvaluatorChildrenView с аргументами { DrivingBlendEvaluator }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает FCameraNodeEvaluatorChildrenView({ DrivingBlendEvaluator })
```

<a id="sym-105594"></a>

## UE::Cameras::FOrbitBlendCameraNodeEvaluator::OnBlendParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/OrbitBlendCameraNode.cpp, строка 91 · function

```
void UE::Cameras::FOrbitBlendCameraNodeEvaluator::OnBlendParameters(const FCameraNodePreBlendParams & Params,FCameraNodePreBlendResult & OutResult)
```

AST с фрагментами · строки 91–105

```
93 Если (DrivingBlendEvaluator)
95   Вызывает DrivingBlendEvaluator->BlendParameters(Params, OutResult)
97 Иначе
99   Объявляет — const FCameraVariableTable& ChildVariableTable(Params.ChildVariableTable);
100   Вызывает OutResult.VariableTable.Override(ChildVariableTable, Params.VariableTableFilter)
102   Записывает в OutResult.bIsBlendFinished значение true
103   Записывает в OutResult.bIsBlendFull значение true
```

<a id="sym-105595"></a>

## UE::Cameras::FOrbitBlendCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/OrbitBlendCameraNode.cpp, строка 107 · function

```
void UE::Cameras::FOrbitBlendCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 107–113

```
109 Если (DrivingBlendEvaluator)
111   Вызывает DrivingBlendEvaluator->Run(Params, OutResult)
```

<a id="sym-105596"></a>

## UE::Cameras::FOrbitBlendCameraNodeEvaluator::OnBlendResults

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/OrbitBlendCameraNode.cpp, строка 115 · function

```
void UE::Cameras::FOrbitBlendCameraNodeEvaluator::OnBlendResults(const FCameraNodeBlendParams & Params,FCameraNodeBlendResult & OutResult)
```

AST с фрагментами · строки 115–247

```
117 Объявляет — const FCameraNodeEvaluationResult& ChildResult(Params.ChildResult);
118 Операция — FCameraNodeEvaluationResult& BlendedResult(OutResult.BlendedResult)
121 Если (!DrivingBlendEvaluator)
123   Вызывает BlendedResult.OverrideAll(ChildResult)
125   Записывает в BlendedResult.bIsCameraCut значение true
127   Записывает в OutResult.bIsBlendFinished значение true
128   Записывает в OutResult.bIsBlendFull значение true
130   Завершает вызов без значения
137 Объявляет — const FRay3d FromAim = BlendedResult.CameraPose.GetAimRay();
138 Объявляет — const FRay3d ToAim = ChildResult.CameraPose.GetAimRay();
140 Объявляет — const FVector3d FromLocation = BlendedResult.CameraPose.GetLocation();
141 Объявляет — const FVector3d ToLocation = ChildResult.CameraPose.GetLocation();
144 Вызывает DrivingBlendEvaluator->BlendResults(Params, OutResult)
147 Если (OutResult.bIsBlendFull)
149   Завершает вызов без значения
152 Если (State == FState::Active)
156   Объявляет — double FromClosestParam, ToClosestParam;
157   Объявляет — const bool bFoundClosestPoints = ClosestPoints(FromAim, ToAim, FromClosestParam, ToClosestParam);
164   Объявляет — const bool bDoOrbitBlend = bFoundClosestPoints && FromClosestParam > 0 && ToClosestParam > 0;
166   Если (bDoOrbitBlend)
168     Объявляет — const float Factor = DrivingBlendEvaluator->GetBlendFactor();
170     Объявляет — const FVector3d BlendedLocation = FMath::Lerp(FromLocation, ToLocation, Factor);
174     Объявляет — const FVector3d FromOrbitCenter = FromAim.PointAt(FromClosestParam);
175     Объявляет — const FVector3d ToOrbitCenter = ToAim.PointAt(ToClosestParam);
176     Объявляет — const FVector3d BlendedOrbitCenter = FMath::Lerp(FromOrbitCenter, ToOrbitCenter, Factor);
180     Объявляет — const FVector3d BlendedAimDir = (BlendedOrbitCenter - BlendedLocation).GetUnsafeNormal();
181     Объявляет — const FRotator3d BlendedRotationNoRoll = BlendedAimDir.ToOrientationRotator();
182     Объявляет — const float BlendedRoll = BlendedResult.CameraPose.GetRotation().Roll;
183     Объявляет — const FRotator3d BlendedRotation(BlendedRotationNoRoll.Pitch, BlendedRotationNoRoll.Yaw, BlendedRoll);
185     Объявляет — const double FromOrbitCenterDistance = FVector3d::Distance(FromLocation, FromOrbitCenter);
186     Объявляет — const double ToOrbitCenterDistance = FVector3d::Distance(ToLocation, ToOrbitCenter);
187     Объявляет — const double BlendedTargetDistance = FMath::Lerp(FromOrbitCenterDistance, ToOrbitCenterDistance, Factor);
193     Объявляет — const FRay3d BlendedReverseAim(BlendedOrbitCenter, -BlendedAimDir, true);
194     Объявляет — const FVector3d OrbitingLocation = BlendedReverseAim.PointAt(BlendedTargetDistance);
197     Записывает в DeltaLocation значение OrbitingLocation - BlendedResult.CameraPose.GetLocation()
198     Записывает в DeltaRotation значение BlendedRotation - BlendedResult.CameraPose.GetRotation()
201     Вызывает BlendedResult.CameraPose.SetLocation(OrbitingLocation)
202     Вызывает BlendedResult.CameraPose.SetRotation(BlendedRotation)
204   Иначе
209     Объявляет — const bool bHasDelta = (!DeltaLocation.IsZero() || !DeltaRotation.IsZero());
210     Записывает в State значение bHasDelta ? FState::SmoothingOut : FState::Inactive
212     Объявляет — const float SmoothingTime = FMath::Max(GOrbitBlendDeactivationSmoothingTime, GOrbitBlendDeactivationSmoothingMinTime);
213     Записывает в SmoothingTimeLeft значение SmoothingTime
219 Если (State == FState::SmoothingOut)
222   Обновляет SmoothingTimeLeft операцией -= с Params.ChildParams.DeltaTime
223   Если (SmoothingTimeLeft > 0.f)
226     Объявляет — const float SmoothingTime = FMath::Max(GOrbitBlendDeactivationSmoothingTime, GOrbitBlendDeactivationSmoothingMinTime);
227     Объявляет — const float Alpha = (SmoothingTime - SmoothingTimeLeft) / SmoothingTime;
228     Объявляет — const FVector3d CurDeltaLocation = FMath::Lerp(DeltaLocation, FVector3d::ZeroVector, Alpha);
229     Объявляет — const FRotator3d CurDeltaRotation = FMath::Lerp(DeltaRotation, FRotator3d::ZeroRotator, Alpha);
231     Вызывает BlendedResult.CameraPose.SetLocation(BlendedResult.CameraPose.GetLocation() + CurDeltaLocation)
232     Вызывает BlendedResult.CameraPose.SetRotation(BlendedResult.CameraPose.GetRotation() + CurDeltaRotation)
235     Записывает в OutResult.bIsBlendFull значение false
236     Записывает в OutResult.bIsBlendFinished значение false
238   Иначе
241     Записывает в DeltaLocation значение FVector3d::ZeroVector
242     Записывает в DeltaRotation значение FRotator3d::ZeroRotator
243     Записывает в SmoothingTimeLeft значение -1.f
244     Записывает в State значение FState::Inactive
```

<a id="sym-105597"></a>

## UE::Cameras::FOrbitBlendCameraNodeEvaluator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/OrbitBlendCameraNode.cpp, строка 249 · function

```
void UE::Cameras::FOrbitBlendCameraNodeEvaluator::OnSerialize(const FCameraNodeEvaluatorSerializeParams & Params,FArchive & Ar)
```

AST · строки 249–255

```
251 Операция — Ar << DeltaLocation
252 Операция — Ar << DeltaRotation
253 Операция — Ar << SmoothingTimeLeft
254 Операция — Ar << State
```

<a id="sym-105598"></a>

## UE::Cameras::FOrbitBlendCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/OrbitBlendCameraNode.cpp, строка 259 · function

```
void UE::Cameras::FOrbitBlendCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

AST · строки 259–266

```
261 Объявляет — FOrbitBlendCameraDebugBlock& DebugBlock = Builder.AttachDebugBlock<FOrbitBlendCameraDebugBlock>();
262 Записывает в DebugBlock.DeltaLocation значение DeltaLocation
263 Записывает в DebugBlock.DeltaRotation значение DeltaRotation
264 Записывает в DebugBlock.SmoothingTimeLeft значение SmoothingTimeLeft
265 Записывает в DebugBlock.bIsActive значение (State == FState::Active)
```

<a id="sym-105599"></a>

## UE::Cameras::FOrbitBlendCameraDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/OrbitBlendCameraNode.cpp, строка 268 · function

```
void UE::Cameras::FOrbitBlendCameraDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 268–278

```
270 Если (bIsActive)
272   Вызывает Renderer.AddText(TEXT("orbiting (delta = %s)"), *DeltaLocation.ToString())
274 Иначе
276   Вызывает Renderer.AddText(TEXT("INACTIVE (delta = %s  smoothing time %f)"), *DeltaLocation.ToString(), SmoothingTimeLeft)
```

<a id="sym-105600"></a>

## UE::Cameras::FOrbitBlendCameraNodeEvaluator::ClosestPoints

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/OrbitBlendCameraNode.cpp, строка 282 · function

```
bool UE::Cameras::FOrbitBlendCameraNodeEvaluator::ClosestPoints(const FRay3d & A,const FRay3d & B,double & OutParameterA,double & OutParameterB)
```

AST · строки 282–345

```
328 Объявляет — const FVector3d D = (B.Origin - A.Origin);
330 Объявляет — const FVector3d DirA = A.Direction.GetUnsafeNormal();
331 Объявляет — const FVector3d DirB = B.Direction.GetUnsafeNormal();
332 Объявляет — const double C = FVector3d::DotProduct(DirA, DirB);
334 Объявляет — const double OneMinusCC = (1.0 - C * C);
336 Если (OneMinusCC != 0.0)
338   Записывает в OutParameterA значение (D.Dot(DirA) - (D.Dot(DirB)*C)) / OneMinusCC
339   Записывает в OutParameterB значение ((D.Dot(DirA)*C) - D.Dot(DirB)) / OneMinusCC
341   Возвращает true
344 Возвращает false
```

<a id="sym-105601"></a>

## UOrbitBlendCameraNode::UOrbitBlendCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/OrbitBlendCameraNode.cpp, строка 349 · function

```
UOrbitBlendCameraNode::UOrbitBlendCameraNode(const FObjectInitializer & ObjInit)
```

AST · строки 349–353

```
350 Инициализирует — : Super(ObjInit)
352 Вызывает AddNodeFlags(ECameraNodeFlags::CustomGetChildren)
```

<a id="sym-105602"></a>

## UOrbitBlendCameraNode::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/OrbitBlendCameraNode.cpp, строка 355 · function

```
FCameraNodeChildrenView UOrbitBlendCameraNode::OnGetChildren()
```

Возвращает результат FCameraNodeChildrenView с аргументами { DrivingBlend }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 355–358

```
357 Возвращает FCameraNodeChildrenView({ DrivingBlend })
```

<a id="sym-105603"></a>

## UOrbitBlendCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/OrbitBlendCameraNode.cpp, строка 360 · function

```
FCameraNodeEvaluatorPtr UOrbitBlendCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 360–364

```
362 Объявляет — using namespace UE::Cameras;
363 Возвращает Builder.BuildEvaluator<FOrbitBlendCameraNodeEvaluator>()
```

<a id="sym-105604"></a>

## UE::Cameras::FPopBlendCameraNodeEvaluator::FPopBlendCameraNodeEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/PopBlendCameraNode.cpp, строка 16 · function

```
UE::Cameras::FPopBlendCameraNodeEvaluator::FPopBlendCameraNodeEvaluator()
```

Передаёт управление SetNodeEvaluatorFlags с аргументами ECameraNodeEvaluatorFlags::None. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::None)
```

<a id="sym-105605"></a>

## UE::Cameras::FPopBlendCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/PopBlendCameraNode.cpp, строка 23 · prototype

```
void UE::Cameras::FPopBlendCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-105606"></a>

## UE::Cameras::FPopBlendCameraNodeEvaluator::OnBlendParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/PopBlendCameraNode.cpp, строка 24 · prototype

```
void UE::Cameras::FPopBlendCameraNodeEvaluator::OnBlendParameters(const FCameraNodePreBlendParams & Params,FCameraNodePreBlendResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105609)

<a id="sym-105607"></a>

## UE::Cameras::FPopBlendCameraNodeEvaluator::OnBlendResults

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/PopBlendCameraNode.cpp, строка 25 · prototype

```
void UE::Cameras::FPopBlendCameraNodeEvaluator::OnBlendResults(const FCameraNodeBlendParams & Params,FCameraNodeBlendResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105610)

<a id="sym-105608"></a>

## UE::Cameras::UE_DEFINE_BLEND_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/PopBlendCameraNode.cpp, строка 28 · function

```
UE::Cameras::UE_DEFINE_BLEND_CAMERA_NODE_EVALUATOR(FPopBlendCameraNodeEvaluator)
```

Границы Ctags · строки 28–32

```
31 Пустое тело функции.
```

<a id="sym-105609"></a>

## UE::Cameras::FPopBlendCameraNodeEvaluator::OnBlendParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/PopBlendCameraNode.cpp, строка 34 · function

```
void UE::Cameras::FPopBlendCameraNodeEvaluator::OnBlendParameters(const FCameraNodePreBlendParams & Params,FCameraNodePreBlendResult & OutResult)
```

Передаёт управление FPopBlendCameraNodeHelper::PopParameters с аргументами Params, OutResult. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает FPopBlendCameraNodeHelper::PopParameters(Params, OutResult)
```

<a id="sym-105610"></a>

## UE::Cameras::FPopBlendCameraNodeEvaluator::OnBlendResults

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/PopBlendCameraNode.cpp, строка 39 · function

```
void UE::Cameras::FPopBlendCameraNodeEvaluator::OnBlendResults(const FCameraNodeBlendParams & Params,FCameraNodeBlendResult & OutResult)
```

Передаёт управление FPopBlendCameraNodeHelper::PopResults с аргументами Params, OutResult. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает FPopBlendCameraNodeHelper::PopResults(Params, OutResult)
```

<a id="sym-105611"></a>

## UE::Cameras::FPopBlendCameraNodeHelper::PopParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/PopBlendCameraNode.cpp, строка 44 · function

```
void UE::Cameras::FPopBlendCameraNodeHelper::PopParameters(const UE::Cameras::FCameraNodePreBlendParams & Params,FCameraNodePreBlendResult & OutResult)
```

AST с фрагментами · строки 44–51

```
46 Объявляет — const FCameraVariableTable& ChildVariableTable(Params.ChildVariableTable);
47 Вызывает OutResult.VariableTable.Override(ChildVariableTable, Params.VariableTableFilter)
49 Записывает в OutResult.bIsBlendFull значение true
50 Записывает в OutResult.bIsBlendFinished значение true
```

<a id="sym-105612"></a>

## UE::Cameras::FPopBlendCameraNodeHelper::PopResults

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/PopBlendCameraNode.cpp, строка 53 · function

```
void UE::Cameras::FPopBlendCameraNodeHelper::PopResults(const UE::Cameras::FCameraNodeBlendParams & Params,FCameraNodeBlendResult & OutResult)
```

AST с фрагментами · строки 53–67

```
55 Объявляет — const FCameraNodeEvaluationResult& ChildResult(Params.ChildResult);
56 Операция — FCameraNodeEvaluationResult& BlendedResult(OutResult.BlendedResult)
58 Вызывает BlendedResult.OverrideAll(ChildResult)
60 Если (ChildResult.bIsCameraCut || Params.ChildParams.bIsFirstFrame)
62   Записывает в BlendedResult.bIsCameraCut значение true
65 Записывает в OutResult.bIsBlendFull значение true
66 Записывает в OutResult.bIsBlendFinished значение true
```

<a id="sym-105613"></a>

## UPopBlendCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/PopBlendCameraNode.cpp, строка 71 · function

```
FCameraNodeEvaluatorPtr UPopBlendCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 71–75

```
73 Объявляет — using namespace UE::Cameras;
74 Возвращает Builder.BuildEvaluator<FPopBlendCameraNodeEvaluator>()
```

<a id="sym-105614"></a>

## UE::Cameras::UE_DEFINE_BLEND_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/ReverseBlendCameraNode.cpp, строка 8 · function

```
UE::Cameras::UE_DEFINE_BLEND_CAMERA_NODE_EVALUATOR(FReverseBlendCameraNodeEvaluator)
```

Передаёт управление SetNodeEvaluatorFlags с аргументами ECameraNodeEvaluatorFlags::None. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 8–13

```
12 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::None)
```

<a id="sym-105615"></a>

## UE::Cameras::FReverseBlendCameraNodeEvaluator::FReverseBlendCameraNodeEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/ReverseBlendCameraNode.cpp, строка 15 · function

```
UE::Cameras::FReverseBlendCameraNodeEvaluator::FReverseBlendCameraNodeEvaluator(FBlendCameraNodeEvaluator * InChildBlend)
```

AST · строки 15–19

```
16 Инициализирует — : ChildBlend(InChildBlend)
18 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::None)
```

<a id="sym-105616"></a>

## UE::Cameras::FReverseBlendCameraNodeEvaluator::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/ReverseBlendCameraNode.cpp, строка 21 · function

```
FCameraNodeEvaluatorChildrenView UE::Cameras::FReverseBlendCameraNodeEvaluator::OnGetChildren()
```

AST · строки 21–24

```
23 Возвращает FCameraNodeEvaluatorChildrenView{ ChildBlend }
```

<a id="sym-105617"></a>

## UE::Cameras::FReverseBlendCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/ReverseBlendCameraNode.cpp, строка 26 · function

```
void UE::Cameras::FReverseBlendCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 26–32

```
28 Если (ChildBlend)
30   Вызывает ChildBlend->Run(Params, OutResult)
```

<a id="sym-105618"></a>

## UE::Cameras::FReverseBlendCameraNodeEvaluator::OnBlendParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/ReverseBlendCameraNode.cpp, строка 34 · function

```
void UE::Cameras::FReverseBlendCameraNodeEvaluator::OnBlendParameters(const FCameraNodePreBlendParams & Params,FCameraNodePreBlendResult & OutResult)
```

AST · строки 34–42

```
36 Если (ChildBlend)
38   Объявляет — FCameraNodePreBlendParams ReversedParams(Params.EvaluationParams, Params.LastCameraPose, OutResult.VariableTable);
39   Объявляет — FCameraNodePreBlendResult ReversedResult(const_cast<FCameraVariableTable&>(Params.ChildVariableTable));
40   Вызывает ChildBlend->BlendParameters(ReversedParams, ReversedResult)
```

<a id="sym-105619"></a>

## UE::Cameras::FReverseBlendCameraNodeEvaluator::OnBlendResults

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/ReverseBlendCameraNode.cpp, строка 44 · function

```
void UE::Cameras::FReverseBlendCameraNodeEvaluator::OnBlendResults(const FCameraNodeBlendParams & Params,FCameraNodeBlendResult & OutResult)
```

AST · строки 44–52

```
46 Если (ChildBlend)
48   Объявляет — FCameraNodeBlendParams ReversedParams(Params.ChildParams, OutResult.BlendedResult);
49   Объявляет — FCameraNodeBlendResult ReversedResult(const_cast<FCameraNodeEvaluationResult&>(Params.ChildResult));
50   Вызывает ChildBlend->BlendResults(ReversedParams, ReversedResult)
```

<a id="sym-105620"></a>

## UE::Cameras::FReverseBlendCameraNodeEvaluator::OnInitializeFromInterruption

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/ReverseBlendCameraNode.cpp, строка 54 · function

```
bool UE::Cameras::FReverseBlendCameraNodeEvaluator::OnInitializeFromInterruption(const FCameraNodeBlendInterruptionParams & Params)
```

AST · строки 54–61

```
56 Если (ChildBlend)
58   Возвращает ChildBlend->InitializeFromInterruption(Params)
60 Возвращает true
```

<a id="sym-105621"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/SimpleBlendCameraNode.cpp, строка 17 · function

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(float,BlendFactor)
```

Передаёт управление SetNodeEvaluatorFlags с аргументами ECameraNodeEvaluatorFlags::NeedsSerialize. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 17–25

```
24 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::NeedsSerialize)
```

<a id="sym-105622"></a>

## UE::Cameras::FSimpleBlendCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/SimpleBlendCameraNode.cpp, строка 27 · function

```
void UE::Cameras::FSimpleBlendCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 27–36

```
29 Объявляет — FSimpleBlendCameraNodeEvaluationResult FactorResult;
30 Вызывает OnComputeBlendFactor(Params, FactorResult)
31 Записывает в BlendFactor значение FMath::Clamp(FactorResult.BlendFactor, 0.f, 1.f)
32 Если (bReverse)
34   Записывает в BlendFactor значение 1.f - BlendFactor
```

<a id="sym-105623"></a>

## UE::Cameras::FSimpleBlendCameraNodeEvaluator::OnBlendParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/SimpleBlendCameraNode.cpp, строка 38 · function

```
void UE::Cameras::FSimpleBlendCameraNodeEvaluator::OnBlendParameters(const FCameraNodePreBlendParams & Params,FCameraNodePreBlendResult & OutResult)
```

AST с фрагментами · строки 38–45

```
40 Объявляет — const FCameraVariableTable& ChildVariableTable(Params.ChildVariableTable);
41 Вызывает OutResult.VariableTable.Lerp(ChildVariableTable, Params.VariableTableFilter, BlendFactor)
43 Записывает в OutResult.bIsBlendFull значение (bReverse ? BlendFactor <= 0.f : BlendFactor >= 1.f)
44 Записывает в OutResult.bIsBlendFinished значение bIsBlendFinished
```

<a id="sym-105624"></a>

## UE::Cameras::FSimpleBlendCameraNodeEvaluator::OnBlendResults

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/SimpleBlendCameraNode.cpp, строка 47 · function

```
void UE::Cameras::FSimpleBlendCameraNodeEvaluator::OnBlendResults(const FCameraNodeBlendParams & Params,FCameraNodeBlendResult & OutResult)
```

AST с фрагментами · строки 47–56

```
49 Объявляет — const FCameraNodeEvaluationResult& ChildResult(Params.ChildResult);
50 Операция — FCameraNodeEvaluationResult& BlendedResult(OutResult.BlendedResult)
52 Вызывает BlendedResult.LerpAll(ChildResult, BlendFactor)
54 Записывает в OutResult.bIsBlendFull значение (bReverse ? BlendFactor <= 0.f : BlendFactor >= 1.f)
55 Записывает в OutResult.bIsBlendFinished значение bIsBlendFinished
```

<a id="sym-105625"></a>

## UE::Cameras::FSimpleBlendCameraNodeEvaluator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/SimpleBlendCameraNode.cpp, строка 58 · function

```
void UE::Cameras::FSimpleBlendCameraNodeEvaluator::OnSerialize(const FCameraNodeEvaluatorSerializeParams & Params,FArchive & Ar)
```

AST · строки 58–65

```
60 Вызывает Super::OnSerialize(Params, Ar)
62 Операция — Ar << BlendFactor
63 Операция — Ar << bIsBlendFinished
64 Операция — Ar << bReverse
```

<a id="sym-105626"></a>

## UE::Cameras::FSimpleBlendCameraNodeEvaluator::OnSetReversed

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/SimpleBlendCameraNode.cpp, строка 67 · function

```
bool UE::Cameras::FSimpleBlendCameraNodeEvaluator::OnSetReversed(bool bInReverse)
```

AST · строки 67–71

```
69 Записывает в bReverse значение bInReverse
70 Возвращает true
```

<a id="sym-105627"></a>

## UE::Cameras::FSimpleBlendCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/SimpleBlendCameraNode.cpp, строка 75 · function

```
void UE::Cameras::FSimpleBlendCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

AST · строки 75–79

```
77 Объявляет — FSimpleBlendCameraDebugBlock& DebugBlock = Builder.AttachDebugBlock<FSimpleBlendCameraDebugBlock>();
78 Записывает в DebugBlock.BlendFactor значение BlendFactor
```

<a id="sym-105628"></a>

## UE::Cameras::FSimpleBlendCameraDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/SimpleBlendCameraNode.cpp, строка 81 · function

```
void UE::Cameras::FSimpleBlendCameraDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 81–84

```
83 Вызывает Renderer.AddText(TEXT("blend %.2f%%"), BlendFactor * 100.f)
```

<a id="sym-105629"></a>

## UE::Cameras::UE_DEFINE_BLEND_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/SimpleBlendCameraNode.cpp, строка 88 · function

```
UE::Cameras::UE_DEFINE_BLEND_CAMERA_NODE_EVALUATOR(FSimpleFixedTimeBlendCameraNodeEvaluator)
```

Границы Ctags · строки 88–97

```
92 Вызывает Super::OnInitialize(Params, OutResult)
94 Объявляет — const USimpleFixedTimeBlendCameraNode* BlendNode = GetCameraNodeAs<USimpleFixedTimeBlendCameraNode>();
95 Вызывает BlendTimeReader.Initialize(BlendNode->BlendTime)
96 Записывает в TotalTime значение BlendTimeReader.Get(OutResult.VariableTable)
```

<a id="sym-105630"></a>

## UE::Cameras::FSimpleFixedTimeBlendCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/SimpleBlendCameraNode.cpp, строка 99 · function

```
void UE::Cameras::FSimpleFixedTimeBlendCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 99–109

```
101 Обновляет CurrentTime операцией += с Params.DeltaTime
102 Если (CurrentTime >= TotalTime)
104   Записывает в CurrentTime значение TotalTime
105   Вызывает SetBlendFinished()
108 Вызывает FSimpleBlendCameraNodeEvaluator::OnRun(Params, OutResult)
```

<a id="sym-105631"></a>

## UE::Cameras::FSimpleFixedTimeBlendCameraNodeEvaluator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/SimpleBlendCameraNode.cpp, строка 111 · function

```
void UE::Cameras::FSimpleFixedTimeBlendCameraNodeEvaluator::OnSerialize(const FCameraNodeEvaluatorSerializeParams & Params,FArchive & Ar)
```

AST · строки 111–116

```
113 Вызывает Super::OnSerialize(Params, Ar)
115 Операция — Ar << CurrentTime
```

<a id="sym-105632"></a>

## UE::Cameras::FSimpleFixedTimeBlendCameraNodeEvaluator::OnInitializeFromInterruption

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/SimpleBlendCameraNode.cpp, строка 118 · function

```
bool UE::Cameras::FSimpleFixedTimeBlendCameraNodeEvaluator::OnInitializeFromInterruption(const FCameraNodeBlendInterruptionParams & Params)
```

AST · строки 118–135

```
123 Если (Params.InterruptedBlend)
125   Объявляет — const FSimpleFixedTimeBlendCameraNodeEvaluator* InterruptedBlend = Params.InterruptedBlend->CastThis<FSimpleFixedTimeBlendCameraNodeEvaluator>();
126   Если (InterruptedBlend)
128     Объявляет — const float InterruptedTimeFactor = InterruptedBlend->GetTimeFactor();
129     Записывает в TotalTime значение TotalTime * InterruptedTimeFactor
134 Возвращает false
```

<a id="sym-105633"></a>

## UE::Cameras::FSimpleFixedTimeBlendCameraNodeEvaluator::GetTimeFactor

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/SimpleBlendCameraNode.cpp, строка 137 · function

```
float UE::Cameras::FSimpleFixedTimeBlendCameraNodeEvaluator::GetTimeFactor() const
```

AST · строки 137–144

```
139 Если (TotalTime > 0.f)
141   Возвращает CurrentTime / TotalTime
143 Возвращает 1.f
```

<a id="sym-105634"></a>

## UE::Cameras::FSmoothBlendCameraNodeEvaluator::OnComputeBlendFactor

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/SmoothBlendCameraNode.cpp, строка 17 · prototype

```
void UE::Cameras::FSmoothBlendCameraNodeEvaluator::OnComputeBlendFactor(const FCameraNodeEvaluationParams & Params,FSimpleBlendCameraNodeEvaluationResult & OutResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-105635"></a>

## UE::Cameras::UE_DEFINE_BLEND_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/SmoothBlendCameraNode.cpp, строка 20 · function

```
UE::Cameras::UE_DEFINE_BLEND_CAMERA_NODE_EVALUATOR(FSmoothBlendCameraNodeEvaluator)
```

Границы Ctags · строки 20–40

```
24 Объявляет — using namespace UE::Cameras;
26 Объявляет — const USmoothBlendCameraNode* BlendNode = GetCameraNodeAs<USmoothBlendCameraNode>();
27 Объявляет — const float t = GetTimeFactor();
28 Выбор ветви — switch (BlendNode->BlendType)
30   Ветка ESmoothCameraBlendType::SmoothStep
31     Записывает в OutResult.BlendFactor значение SmoothStep(t)
32     Выходит из ближайшего цикла или switch — break;
33   Ветка ESmoothCameraBlendType::SmootherStep
34     Записывает в OutResult.BlendFactor значение SmootherStep(t)
35     Выходит из ближайшего цикла или switch — break;
36   Ветка default
37     Записывает в OutResult.BlendFactor значение 1.f
38     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-105636"></a>

## USmoothBlendCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Blends/SmoothBlendCameraNode.cpp, строка 44 · function

```
FCameraNodeEvaluatorPtr USmoothBlendCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 44–48

```
46 Объявляет — using namespace UE::Cameras;
47 Возвращает Builder.BuildEvaluator<FSmoothBlendCameraNodeEvaluator>()
```

<a id="sym-105637"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Collision/CollisionPushCameraNode.cpp, строка 30 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(bool,bCollisionEnabled)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105638"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Collision/CollisionPushCameraNode.cpp, строка 36 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(float,DampedPushFactor)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105639"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Collision/CollisionPushCameraNode.cpp, строка 37 · function

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(bool,bIsPulling)
```

Границы Ctags · строки 37–63

```
47 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::None)
49 Объявляет — const UCollisionPushCameraNode* CollisionPushNode = GetCameraNodeAs<UCollisionPushCameraNode>();
51 Вызывает EnableCollisionReader.Initialize(CollisionPushNode->EnableCollision, true)
52 Вызывает CustomSafePositionReader.Initialize(CollisionPushNode->CustomSafePosition)
54 Вызывает CollisionSphereRadiusReader.Initialize(CollisionPushNode->CollisionSphereRadius)
55 Вызывает SafePositionOffsetReader.Initialize(CollisionPushNode->SafePositionOffset)
57 Записывает в PushInterpolator значение CollisionPushNode->PushInterpolator ? CollisionPushNode->PushInterpolator->BuildDoubleInterpolator() : MakeUnique<TPopValueInterpolator<double>>()
60 Записывает в PullInterpolator значение CollisionPushNode->PullInterpolator ? CollisionPushNode->PullInterpolator->BuildDoubleInterpolator() : MakeUnique<TPopValueInterpolator<double>>()
```

<a id="sym-105640"></a>

## UE::Cameras::FCollisionPushCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Collision/CollisionPushCameraNode.cpp, строка 65 · function

```
void UE::Cameras::FCollisionPushCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 65–113

```
67 Если (!ensure(Params.EvaluationContext))
69   Завершает вызов без значения
72 Объявляет — UWorld* World = Params.EvaluationContext->GetWorld();
73 Объявляет — APlayerController* PlayerController = Params.EvaluationContext->GetPlayerController();
74 Если (!World || !PlayerController)
76   Завершает вызов без значения
80 Объявляет — TOptional<FVector3d> SafePosition = GetFinalSafePosition(Params, OutResult);
81 Если (!SafePosition.IsSet())
83   Завершает вызов без значения
87 Объявляет — const bool bEnableCollision = EnableCollisionReader.Get(OutResult.VariableTable);
88 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
89   Записывает в bDebugCollisionEnabled значение bEnableCollision
91 Если (!bEnableCollision)
93   Вызывает HandleDisabledCollision(SafePosition.GetValue(), Params, OutResult)
94   Завершает вызов без значения
97 Если (Params.EvaluationType != ECameraNodeEvaluationType::Standard)
101   Если (SafePosition.IsSet())
103     Объявляет — const FVector3d CameraPoseLocation = OutResult.CameraPose.GetLocation();
104     Объявляет — const FVector3d PushedLocation = CameraPoseLocation + (SafePosition.GetValue() - CameraPoseLocation) * LastDampedPushFactor;
105     Вызывает OutResult.CameraPose.SetLocation(PushedLocation)
107   Завершает вызов без значения
111 Вызывает HandleAsyncCollisionTraceResult(World, SafePosition.GetValue(), Params, OutResult)
112 Вызывает RunCollisionTrace(World, PlayerController, SafePosition.GetValue(), Params, OutResult)
```

<a id="sym-105641"></a>

## UE::Cameras::FCollisionPushCameraNodeEvaluator::GetFinalSafePosition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Collision/CollisionPushCameraNode.cpp, строка 115 · function

```
TOptional<FVector3d> UE::Cameras::FCollisionPushCameraNodeEvaluator::GetFinalSafePosition(const FCameraNodeEvaluationParams & Params,const FCameraNodeEvaluationResult & OutResult)
```

AST · строки 115–174

```
117 Если (!ensure(Params.Evaluator))
119   Возвращает TOptional<FVector3d>()
122 Если (!ensure(Params.EvaluationContext))
124   Возвращает TOptional<FVector3d>()
128 Объявляет — TOptional<FVector3d> OptSafePosition = GetSafePosition(Params, OutResult);
129 Если (!OptSafePosition.IsSet())
131   Возвращает TOptional<FVector3d>()
135 Объявляет — FVector3d SafePosition = OptSafePosition.GetValue();
136 Объявляет — bool bGotSafePositionOffset = true;
137 Объявляет — const FVector3d SafePositionOffset = SafePositionOffsetReader.Get(OutResult.VariableTable);
138 Если (!SafePositionOffset.IsZero())
140   Объявляет — ECameraNodeSpace SafePositionOffsetSpace;
141   Объявляет — const UCollisionPushCameraNode* ThisNode = GetCameraNodeAs<UCollisionPushCameraNode>();
142   Выбор ветви — switch (ThisNode->SafePositionOffsetSpace)
144     Ветка ECollisionSafePositionOffsetSpace::ActiveContext
145       Записывает в SafePositionOffsetSpace значение ECameraNodeSpace::ActiveContext
146       Выходит из ближайшего цикла или switch — break;
147     Ветка ECollisionSafePositionOffsetSpace::OwningContext
148       Записывает в SafePositionOffsetSpace значение ECameraNodeSpace::OwningContext
149       Выходит из ближайшего цикла или switch — break;
150     Ветка ECollisionSafePositionOffsetSpace::Pivot
151       Записывает в SafePositionOffsetSpace значение ECameraNodeSpace::Pivot
152       Выходит из ближайшего цикла или switch — break;
153     Ветка ECollisionSafePositionOffsetSpace::CameraPose
154       Записывает в SafePositionOffsetSpace значение ECameraNodeSpace::CameraPose
155       Выходит из ближайшего цикла или switch — break;
156     Ветка ECollisionSafePositionOffsetSpace::Pawn
157       Записывает в SafePositionOffsetSpace значение ECameraNodeSpace::Pawn
158       Выходит из ближайшего цикла или switch — break;
159     Ветка default
160       Вызывает ensure(false)
161       Записывает в SafePositionOffsetSpace значение ECameraNodeSpace::Pivot
162       Выходит из ближайшего цикла или switch — break;
165   Записывает в bGotSafePositionOffset значение FCameraNodeSpaceMath::OffsetCameraNodeSpacePosition( Params, OutResult, SafePosition, SafePositionOffset, SafePositionOffsetSpace, SafePosition)
169 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
170   Записывает в bDebugGotSafePositionOffset значение bGotSafePositionOffset
173 Возвращает SafePosition
```

<a id="sym-105642"></a>

## UE::Cameras::FCollisionPushCameraNodeEvaluator::GetSafePosition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Collision/CollisionPushCameraNode.cpp, строка 176 · function

```
TOptional<FVector3d> UE::Cameras::FCollisionPushCameraNodeEvaluator::GetSafePosition(const FCameraNodeEvaluationParams & Params,const FCameraNodeEvaluationResult & OutResult)
```

AST · строки 176–229

```
178 Объявляет — const UCollisionPushCameraNode* ThisNode = GetCameraNodeAs<UCollisionPushCameraNode>();
180 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
181   Записывает в bDebugGotSafePosition значение false
185 Объявляет — FVector3d SafePosition;
186 Если (CustomSafePositionReader.TryGet(OutResult.VariableTable, SafePosition))
188   Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
189     Записывает в bDebugGotSafePosition значение false
191   Возвращает TOptional<FVector3d>(SafePosition)
195 Объявляет — ECameraNodeOriginPosition OriginPosition;
196 Выбор ветви — switch (ThisNode->SafePosition)
198   Ветка ECollisionSafePosition::ActiveContext
199     Записывает в OriginPosition значение ECameraNodeOriginPosition::ActiveContext
200     Выходит из ближайшего цикла или switch — break;
201   Ветка ECollisionSafePosition::OwningContext
202     Записывает в OriginPosition значение ECameraNodeOriginPosition::OwningContext
203     Выходит из ближайшего цикла или switch — break;
204   Ветка ECollisionSafePosition::Pivot
205     Записывает в OriginPosition значение ECameraNodeOriginPosition::Pivot
206     Выходит из ближайшего цикла или switch — break;
207   Ветка ECollisionSafePosition::Pawn
208     Записывает в OriginPosition значение ECameraNodeOriginPosition::Pawn
209     Выходит из ближайшего цикла или switch — break;
210   Ветка default
211     Вызывает ensure(false)
212     Записывает в OriginPosition значение ECameraNodeOriginPosition::Pivot
213     Выходит из ближайшего цикла или switch — break;
216 Объявляет — const bool bGotSafePosition = FCameraNodeSpaceMath::GetCameraNodeOriginPosition(Params, OutResult, OriginPosition, SafePosition);
218 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
219   Записывает в bDebugGotSafePosition значение bGotSafePosition
221 Если (bGotSafePosition)
223   Возвращает TOptional<FVector3d>(SafePosition)
225 Иначе
227   Возвращает TOptional<FVector3d>()
```

<a id="sym-105643"></a>

## UE::Cameras::FCollisionPushCameraNodeEvaluator::RunCollisionTrace

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Collision/CollisionPushCameraNode.cpp, строка 231 · function

```
void UE::Cameras::FCollisionPushCameraNodeEvaluator::RunCollisionTrace(UWorld * World,APlayerController * PlayerController,const FVector3d & SafePosition,const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 231–267

```
233 Объявляет — const UCollisionPushCameraNode* CollisionPushNode = GetCameraNodeAs<UCollisionPushCameraNode>();
234 Объявляет — ECollisionChannel CollisionChannel = CollisionPushNode->CollisionChannel;
236 Объявляет — const float CollisionSphereRadius = CollisionSphereRadiusReader.Get(OutResult.VariableTable);
237 Объявляет — const FVector3d SafePositionOffset = SafePositionOffsetReader.Get(OutResult.VariableTable);
239 Объявляет — const FVector3d TraceStart(SafePosition);
240 Объявляет — const FVector3d TraceEnd(OutResult.CameraPose.GetLocation());
242 Объявляет — double TraceLength = FVector3d::Distance(TraceStart, TraceEnd);
243 Если (TraceLength <= 0)
245   Завершает вызов без значения
248 Объявляет — FCollisionTraceParams TraceParams;
249 Записывает в TraceParams.World значение World
250 Записывает в TraceParams.Pawn значение PlayerController->GetPawn()
251 Записывает в TraceParams.SafePosition значение SafePosition
252 Записывает в TraceParams.TraceStart значение TraceStart
253 Записывает в TraceParams.TraceEnd значение TraceEnd
254 Записывает в TraceParams.CollisionSphereRadius значение CollisionSphereRadius
255 Записывает в TraceParams.CollisionChannel значение CollisionChannel
256 Записывает в TraceParams.bRequestedAsyncCollision значение CollisionPushNode->bRunAsyncCollision
258 Объявляет — FCollisionTraceResult TraceResult;
260 Вызывает RunCollisionTrace(Params, TraceParams, OutResult, TraceResult)
262 Записывает в CollisionTraceHandle значение TraceResult.AsyncTraceHandle
263 Если (!CollisionTraceHandle.IsValid())
265   Вызывает HandleCollisionTraceResult(World, TraceResult.HitResults, SafePosition, Params, OutResult)
```

<a id="sym-105644"></a>

## UE::Cameras::FCollisionPushCameraNodeEvaluator::RunCollisionTrace

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Collision/CollisionPushCameraNode.cpp, строка 269 · function

```
void UE::Cameras::FCollisionPushCameraNodeEvaluator::RunCollisionTrace(const FCameraNodeEvaluationParams & Params,const FCollisionTraceParams & TraceParams,FCameraNodeEvaluationResult & OutResult,FCollisionTraceResult & OutTraceResult)
```

AST · строки 269–300

```
271 Объявляет — static FName CollisionTraceTag(TEXT("CameraCollision"));
272 Объявляет — static FName CollisionTraceOwnerTag(TEXT("CollisionPushCameraNode"));
274 Объявляет — FCollisionShape SweepShape = FCollisionShape::MakeSphere(TraceParams.CollisionSphereRadius);
276 Объявляет — FCollisionQueryParams QueryParams(SCENE_QUERY_STAT(StartCollisionSweep), false, TraceParams.Pawn);
277 Записывает в QueryParams.TraceTag значение CollisionTraceTag
278 Записывает в QueryParams.OwnerTag значение CollisionTraceOwnerTag
280 Если (TraceParams.bRequestedAsyncCollision)
282   Записывает в OutTraceResult.AsyncTraceHandle значение TraceParams.World->AsyncSweepByChannel( EAsyncTraceType::Single, TraceParams.TraceStart, TraceParams.TraceEnd, FQuat::Identity, TraceParams.CollisionChannel, SweepShape, QueryParams, FCollisionResponseParams::DefaultResponseParam)
290 Иначе
292   Вызывает TraceParams.World->SweepMultiByChannel( OutTraceResult.HitResults, TraceParams.TraceStart, TraceParams.TraceEnd, FQuat::Identity, TraceParams.CollisionChannel, SweepShape, QueryParams, FCollisionResponseParams::DefaultResponseParam)
```

<a id="sym-105645"></a>

## UE::Cameras::FCollisionPushCameraNodeEvaluator::HandleAsyncCollisionTraceResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Collision/CollisionPushCameraNode.cpp, строка 302 · function

```
void UE::Cameras::FCollisionPushCameraNodeEvaluator::HandleAsyncCollisionTraceResult(UWorld * World,const FVector3d & SafePosition,const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 302–322

```
304 Объявляет — const UCollisionPushCameraNode* CollisionPushNode = GetCameraNodeAs<UCollisionPushCameraNode>();
305 Если (!CollisionPushNode->bRunAsyncCollision)
307   Завершает вызов без значения
310 Если (!CollisionTraceHandle.IsValid())
312   Завершает вызов без значения
315 Объявляет — FTraceDatum TraceDatum;
316 Если (!World->QueryTraceData(CollisionTraceHandle, TraceDatum))
318   Завершает вызов без значения
321 Вызывает HandleCollisionTraceResult(World, TraceDatum.OutHits, SafePosition, Params, OutResult)
```

<a id="sym-105646"></a>

## UE::Cameras::FCollisionPushCameraNodeEvaluator::HandleCollisionTraceResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Collision/CollisionPushCameraNode.cpp, строка 324 · function

```
void UE::Cameras::FCollisionPushCameraNodeEvaluator::HandleCollisionTraceResult(UWorld * World,TArrayView<const FHitResult> HitResults,const FVector3d & SafePosition,const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 324–363

```
327 Объявляет — bool bFoundHit = false;
328 Объявляет — float CurrentPushFactor = 0.f;
330 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
331   Вызывает DebugHitObjectName.Empty()
332   Записывает в DebugSafePosition значение SafePosition
335 Перебор — for (const FHitResult& Hit : HitResults)
337   Если (!Hit.bBlockingHit)
339     Переходит к следующей итерации — continue;
342   Объявляет — double TraceLength = FVector3d::Distance(Hit.TraceStart, Hit.TraceEnd);
343   Объявляет — double DistanceToHit = FVector3d::Distance(Hit.TraceEnd, Hit.Location);
344   Если (ensure(TraceLength > 0))
346     Записывает в CurrentPushFactor значение (float)(DistanceToHit / TraceLength)
347     Записывает в bFoundHit значение true
348     Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
349       Если (UObject* HitPhysicsObjectOwner = Hit.PhysicsObjectOwner.Get())
351         Записывает в DebugHitObjectName значение GetNameSafe(HitPhysicsObjectOwner)
353       Иначе
355         Записывает в DebugHitObjectName значение TEXT("<no physics object owner>")
358     Выходит из ближайшего цикла или switch — break;
362 Вызывает UpdatePushFactor(bFoundHit, CurrentPushFactor, SafePosition, Params, OutResult)
```

<a id="sym-105647"></a>

## UE::Cameras::FCollisionPushCameraNodeEvaluator::HandleDisabledCollision

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Collision/CollisionPushCameraNode.cpp, строка 365 · function

```
void UE::Cameras::FCollisionPushCameraNodeEvaluator::HandleDisabledCollision(const FVector3d & SafePosition,const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 365–373

```
367 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
368   Вызывает DebugHitObjectName.Empty()
369   Записывает в DebugSafePosition значение SafePosition
372 Вызывает UpdatePushFactor(false, 0.f, SafePosition, Params, OutResult)
```

<a id="sym-105648"></a>

## UE::Cameras::FCollisionPushCameraNodeEvaluator::UpdatePushFactor

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Collision/CollisionPushCameraNode.cpp, строка 375 · function

```
void UE::Cameras::FCollisionPushCameraNodeEvaluator::UpdatePushFactor(bool bFoundHit,float CurrentPushFactor,const FVector3d & SafePosition,const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 375–434

```
377 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
378   Записывает в bDebugFoundHit значение bFoundHit
383 Если (!bFoundHit && LastDampedPushFactor < UE_SMALL_NUMBER)
385   Записывает в LastDirection значение ECameraCollisionDirection::Pushing
386   Записывает в LastPushFactor значение 0
387   Записывает в LastDampedPushFactor значение 0
388   Завершает вызов без значения
393 Объявляет — ECameraCollisionDirection CurrentDirection = LastDirection;
394 Если (LastPushFactor < CurrentPushFactor)
396   Записывает в CurrentDirection значение ECameraCollisionDirection::Pushing
398 Иначе
398   Если (LastPushFactor > CurrentPushFactor)
400     Записывает в CurrentDirection значение ECameraCollisionDirection::Pulling
405 Объявляет — float CurrentDampedPushFactor = LastDampedPushFactor;
407 Объявляет — FCameraValueInterpolationParams InterpParams;
408 Записывает в InterpParams.bIsCameraCut значение Params.bIsFirstFrame
409 Записывает в InterpParams.DeltaTime значение Params.DeltaTime
410 Объявляет — FCameraValueInterpolationResult InterpResult(OutResult.VariableTable);
411 Выбор ветви — switch (CurrentDirection)
413   Ветка ECameraCollisionDirection::Pushing
414     Вызывает PushInterpolator->Reset(LastDampedPushFactor, CurrentPushFactor)
415     Записывает в CurrentDampedPushFactor значение PushInterpolator->Run(InterpParams, InterpResult)
416     Выходит из ближайшего цикла или switch — break;
417   Ветка ECameraCollisionDirection::Pulling
418     Вызывает PullInterpolator->Reset(LastDampedPushFactor, CurrentPushFactor)
419     Записывает в CurrentDampedPushFactor значение PullInterpolator->Run(InterpParams, InterpResult)
420     Выходит из ближайшего цикла или switch — break;
424 Если (CurrentDampedPushFactor > 0)
426   Объявляет — const FVector3d CameraPoseLocation = OutResult.CameraPose.GetLocation();
427   Объявляет — const FVector3d PushedLocation = CameraPoseLocation + (SafePosition - CameraPoseLocation) * CurrentDampedPushFactor;
428   Вызывает OutResult.CameraPose.SetLocation(PushedLocation)
431 Записывает в LastPushFactor значение CurrentPushFactor
432 Записывает в LastDampedPushFactor значение CurrentDampedPushFactor
433 Записывает в LastDirection значение CurrentDirection
```

<a id="sym-105649"></a>

## UE::Cameras::FCollisionPushCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Collision/CollisionPushCameraNode.cpp, строка 438 · function

```
void UE::Cameras::FCollisionPushCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

AST · строки 438–456

```
440 Объявляет — FCollisionPushCameraDebugBlock& DebugBlock = Builder.AttachDebugBlock<FCollisionPushCameraDebugBlock>();
442 Записывает в DebugBlock.bCollisionEnabled значение bDebugCollisionEnabled
444 Объявляет — const UCollisionPushCameraNode* ThisNode = GetCameraNodeAs<UCollisionPushCameraNode>();
445 Записывает в DebugBlock.bGotSafePosition значение bDebugGotSafePosition
446 Записывает в DebugBlock.bGotSafePositionOffset значение bDebugGotSafePositionOffset
447 Записывает в DebugBlock.SafePositionType значение ThisNode->SafePosition
448 Записывает в DebugBlock.SafePositionOffsetSpace значение ThisNode->SafePositionOffsetSpace
450 Записывает в DebugBlock.bFoundHit значение bDebugFoundHit
451 Записывает в DebugBlock.HitObjectName значение DebugHitObjectName
452 Записывает в DebugBlock.SafePosition значение DebugSafePosition
453 Записывает в DebugBlock.bIsPulling значение (LastDirection == ECameraCollisionDirection::Pulling)
454 Записывает в DebugBlock.PushFactor значение LastPushFactor
455 Записывает в DebugBlock.DampedPushFactor значение LastDampedPushFactor
```

<a id="sym-105650"></a>

## UE::Cameras::FCollisionPushCameraDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Collision/CollisionPushCameraNode.cpp, строка 458 · function

```
void UE::Cameras::FCollisionPushCameraDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 458–534

```
460 Если (!bCollisionEnabled)
462   Вызывает Renderer.AddText(TEXT("collision disabled"))
463   Завершает вызов без значения
466 Если (DampedPushFactor > 0)
468   Вызывает Renderer.AddText(TEXT("need to push by %.2f%%, currently %.2f%% [%s]"), PushFactor * 100.f, DampedPushFactor * 100.f, bIsPulling ? TEXT("pulling") : TEXT("pushing"))
471   Если (bFoundHit)
473     Вызывает Renderer.AddText(TEXT(" (colliding with '%s')"), *HitObjectName)
476 Иначе
478   Вызывает Renderer.AddText(TEXT("not pushing"))
481 Объявляет — const FCameraDebugColors& Colors = FCameraDebugColors::Get();
482 Если (!bGotSafePosition)
484   Вызывает Renderer.NewLine()
485   Вызывает Renderer.SetTextColor(Colors.Error)
486   Вызывает Renderer.AddText(TEXT("can't get safe position: "))
487   Выбор ветви — switch (SafePositionType)
489     Ветка ECollisionSafePosition::ActiveContext
490       Вызывает Renderer.AddText(TEXT("no active context"))
491       Выходит из ближайшего цикла или switch — break;
492     Ветка ECollisionSafePosition::Pivot
493       Вызывает Renderer.AddText(TEXT("no pivot nor active context"))
494       Выходит из ближайшего цикла или switch — break;
495     Ветка ECollisionSafePosition::Pawn
496       Вызывает Renderer.AddText(TEXT("no active context nor player controller"))
497       Выходит из ближайшего цикла или switch — break;
498     Ветка default
499       Вызывает Renderer.AddText(TEXT("unknown error"))
500       Выходит из ближайшего цикла или switch — break;
502   Вызывает Renderer.SetTextColor(Colors.Default)
505 Если (!bGotSafePositionOffset)
507   Вызывает Renderer.NewLine()
508   Вызывает Renderer.SetTextColor(Colors.Error)
509   Вызывает Renderer.AddText(TEXT("can't get safe position offset space: "))
510   Выбор ветви — switch (SafePositionOffsetSpace)
512     Ветка ECollisionSafePositionOffsetSpace::ActiveContext
513       Вызывает Renderer.AddText(TEXT("no active context"))
514       Выходит из ближайшего цикла или switch — break;
515     Ветка ECollisionSafePositionOffsetSpace::Pivot
516       Вызывает Renderer.AddText(TEXT("no pivot nor active context"))
517       Выходит из ближайшего цикла или switch — break;
518     Ветка ECollisionSafePositionOffsetSpace::Pawn
519       Вызывает Renderer.AddText(TEXT("no active context nor player controller"))
520       Выходит из ближайшего цикла или switch — break;
521     Ветка default
522       Вызывает Renderer.AddText(TEXT("unknown error"))
523       Выходит из ближайшего цикла или switch — break;
525   Вызывает Renderer.SetTextColor(Colors.Default)
528 Если (Renderer.IsExternalRendering() && bGotSafePosition)
530   Объявляет — const FVector2d TextOffset(-20, -20);
531   Вызывает Renderer.DrawPoint(SafePosition, 2.f, FLinearColor::Gray, 2.f)
532   Вызывает Renderer.DrawTextView(SafePosition, TextOffset, TEXT("Safe Position"), FLinearColor::Gray, GEngine->GetTinyFont())
```

<a id="sym-105651"></a>

## UCollisionPushCameraNode::UCollisionPushCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Collision/CollisionPushCameraNode.cpp, строка 540 · function

```
UCollisionPushCameraNode::UCollisionPushCameraNode(const FObjectInitializer & ObjectInit)
```

AST · строки 540–544

```
541 Инициализирует — : Super(ObjectInit)
543 Записывает в CollisionSphereRadius.Value значение 10.f
```

<a id="sym-105652"></a>

## UCollisionPushCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Collision/CollisionPushCameraNode.cpp, строка 546 · function

```
FCameraNodeEvaluatorPtr UCollisionPushCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 546–550

```
548 Объявляет — using namespace UE::Cameras;
549 Возвращает Builder.BuildEvaluator<FCollisionPushCameraNodeEvaluator>()
```

<a id="sym-105653"></a>

## UE::Cameras::FOcclusionMaterialCameraNodeEvaluator::~FOcclusionMaterialCameraNodeEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Collision/OcclusionMaterialCameraNode.cpp, строка 36 · prototype

```
UE::Cameras::FOcclusionMaterialCameraNodeEvaluator::~FOcclusionMaterialCameraNodeEvaluator()
```

Реализация для этой записи пока не установлена.

<a id="sym-105654"></a>

## UE::Cameras::FOcclusionMaterialCameraNodeEvaluator::OnAddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Collision/OcclusionMaterialCameraNode.cpp, строка 41 · prototype

```
void UE::Cameras::FOcclusionMaterialCameraNodeEvaluator::OnAddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0106.md#sym-105664)

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-105655"></a>

## UE::Cameras::FOcclusionMaterialCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Collision/OcclusionMaterialCameraNode.cpp, строка 42 · prototype

```
void UE::Cameras::FOcclusionMaterialCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105665)

<a id="sym-105656"></a>

## UE::Cameras::FOcclusionMaterialCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Collision/OcclusionMaterialCameraNode.cpp, строка 43 · prototype

```
void UE::Cameras::FOcclusionMaterialCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105666)

<a id="sym-105657"></a>

## UE::Cameras::FOcclusionMaterialCameraNodeEvaluator::RunOcclusionTrace

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Collision/OcclusionMaterialCameraNode.cpp, строка 47 · prototype

```
void UE::Cameras::FOcclusionMaterialCameraNodeEvaluator::RunOcclusionTrace(UWorld * World,const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105667)

<a id="sym-105658"></a>

## UE::Cameras::FOcclusionMaterialCameraNodeEvaluator::HandleOcclusionTraceResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Collision/OcclusionMaterialCameraNode.cpp, строка 48 · prototype

```
void UE::Cameras::FOcclusionMaterialCameraNodeEvaluator::HandleOcclusionTraceResult(UWorld * World)
```

[Разбор связанной реализации](symbols-0106.md#sym-105668)

<a id="sym-105659"></a>

## UE::Cameras::FOcclusionMaterialCameraNodeEvaluator::FindAllPrimitiveComponents

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Collision/OcclusionMaterialCameraNode.cpp, строка 50 · prototype

```
void UE::Cameras::FOcclusionMaterialCameraNodeEvaluator::FindAllPrimitiveComponents(UPrimitiveComponent * InPrimitiveComponent,TSet<UPrimitiveComponent * > & OutPrimitiveComponents)
```

[Разбор связанной реализации](symbols-0106.md#sym-105669)

<a id="sym-105660"></a>

## UE::Cameras::FOcclusionMaterialCameraNodeEvaluator::ApplyOcclusionMaterial

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Collision/OcclusionMaterialCameraNode.cpp, строка 52 · prototype

```
void UE::Cameras::FOcclusionMaterialCameraNodeEvaluator::ApplyOcclusionMaterial(TSet<UPrimitiveComponent * > PrimitiveComponents)
```

[Разбор связанной реализации](symbols-0106.md#sym-105670)

<a id="sym-105661"></a>

## UE::Cameras::FOcclusionMaterialCameraNodeEvaluator::RemoveOcclusionMaterial

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Collision/OcclusionMaterialCameraNode.cpp, строка 53 · prototype

```
void UE::Cameras::FOcclusionMaterialCameraNodeEvaluator::RemoveOcclusionMaterial(TSet<UPrimitiveComponent * > PrimitiveComponents)
```

[Разбор связанной реализации](symbols-0106.md#sym-105671)

<a id="sym-105662"></a>

## UE::Cameras::FOcclusionMaterialCameraNodeEvaluator::ResolveWeakPrimitiveComponents

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Collision/OcclusionMaterialCameraNode.cpp, строка 55 · prototype

```
void UE::Cameras::FOcclusionMaterialCameraNodeEvaluator::ResolveWeakPrimitiveComponents(TSet<TWeakObjectPtr<UPrimitiveComponent>> WeakPrimitiveComponents,TSet<UPrimitiveComponent * > & OutPrimitiveComponents)
```

[Разбор связанной реализации](symbols-0106.md#sym-105672)

<a id="sym-105663"></a>

## UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Collision/OcclusionMaterialCameraNode.cpp, строка 68 · function

```
UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR(FOcclusionMaterialCameraNodeEvaluator)
```

Границы Ctags · строки 68–76

```
73 Объявляет — TSet<UPrimitiveComponent*> PrimitiveComponents;
74 Вызывает ResolveWeakPrimitiveComponents(CurrentlyOccludedPrimitiveComponents, PrimitiveComponents)
75 Вызывает RemoveOcclusionMaterial(PrimitiveComponents)
```

<a id="sym-105664"></a>

## UE::Cameras::FOcclusionMaterialCameraNodeEvaluator::OnAddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Collision/OcclusionMaterialCameraNode.cpp, строка 78 · function

```
void UE::Cameras::FOcclusionMaterialCameraNodeEvaluator::OnAddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами OverrideMaterialInstance. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает Collector.AddReferencedObject(OverrideMaterialInstance)
```

<a id="sym-105665"></a>

## UE::Cameras::FOcclusionMaterialCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Collision/OcclusionMaterialCameraNode.cpp, строка 83 · function

```
void UE::Cameras::FOcclusionMaterialCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 83–102

```
85 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::None)
87 Объявляет — const UOcclusionMaterialCameraNode* OcclusionMaterialNode = GetCameraNodeAs<UOcclusionMaterialCameraNode>();
88 Вызывает OcclusionSphereRadiusReader.Initialize(OcclusionMaterialNode->OcclusionSphereRadius)
89 Вызывает OcclusionTargetOffsetReader.Initialize(OcclusionMaterialNode->OcclusionTargetOffset)
91 Если (OcclusionMaterialNode->OcclusionTransparencyMaterial)
93   Объявляет — UObject* OuterObject = Params.EvaluationContext->GetOwner();
94   Записывает в OverrideMaterialInstance значение UMaterialInstanceDynamic::Create(OcclusionMaterialNode->OcclusionTransparencyMaterial, OuterObject)
96 Иначе
98   Вызывает UE_LOGF(LogCameraSystem, Error, "OcclusionMaterialCameraNode: no occlusion transparency material set on '%ls'", *GetNameSafe(OcclusionMaterialNode))
```

<a id="sym-105666"></a>

## UE::Cameras::FOcclusionMaterialCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Collision/OcclusionMaterialCameraNode.cpp, строка 104 · function

```
void UE::Cameras::FOcclusionMaterialCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 104–125

```
106 Если (!ensure(Params.EvaluationContext))
108   Завершает вызов без значения
111 Если (Params.EvaluationType != ECameraNodeEvaluationType::Standard)
114   Завершает вызов без значения
117 Объявляет — UWorld* World = Params.EvaluationContext->GetWorld();
118 Если (!World)
120   Завершает вызов без значения
123 Вызывает HandleOcclusionTraceResult(World)
124 Вызывает RunOcclusionTrace(World, Params, OutResult)
```

<a id="sym-105667"></a>

## UE::Cameras::FOcclusionMaterialCameraNodeEvaluator::RunOcclusionTrace

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Collision/OcclusionMaterialCameraNode.cpp, строка 127 · function

```
void UE::Cameras::FOcclusionMaterialCameraNodeEvaluator::RunOcclusionTrace(UWorld * World,const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 127–182

```
129 Объявляет — static FName OcclusionTraceTag(TEXT("CameraOcclusion"));
130 Объявляет — static FName OcclusionTraceOwnerTag(TEXT("OcclusionMaterialCameraNode"));
132 Объявляет — const UOcclusionMaterialCameraNode* OcclusionMaterialNode = GetCameraNodeAs<UOcclusionMaterialCameraNode>();
134 Объявляет — const FCameraNodeSpaceParams SpaceParams(Params, OutResult);
136 Объявляет — FVector3d OcclusionTarget;
137 Объявляет — const bool bGotOcclusionTarget = FCameraNodeSpaceMath::GetCameraNodeOriginPosition( SpaceParams, OcclusionMaterialNode->OcclusionTargetPosition, OcclusionTarget);
139 Если (!bGotOcclusionTarget)
141   Завершает вызов без значения
144 Объявляет — const FVector3d OcclusionTargetOffset = OcclusionTargetOffsetReader.Get(OutResult.VariableTable);
145 Если (!OcclusionTargetOffset.IsZero())
147   Вызывает FCameraNodeSpaceMath::OffsetCameraNodeSpacePosition( SpaceParams, OcclusionTarget, OcclusionTargetOffset, OcclusionMaterialNode->OcclusionTargetOffsetSpace, OcclusionTarget)
153 Объявляет — ECollisionChannel OcclusionChannel = OcclusionMaterialNode->OcclusionChannel;
155 Объявляет — const float OcclusionSphereRadius = OcclusionSphereRadiusReader.Get(OutResult.VariableTable);
157 Объявляет — const FVector3d TraceStart(OutResult.CameraPose.GetLocation());
158 Объявляет — const FVector3d TraceEnd(OcclusionTarget);
161 Объявляет — APawn* Pawn = nullptr;
162 Если (TSharedPtr<const FCameraEvaluationContext> ActiveContext = SpaceParams.GetActiveContext())
164   Если (APlayerController* PlayerController = ActiveContext->GetPlayerController())
166     Записывает в Pawn значение PlayerController->GetPawn()
170 Объявляет — FCollisionShape SweepShape = FCollisionShape::MakeSphere(OcclusionSphereRadius);
171 Объявляет — FCollisionQueryParams QueryParams(SCENE_QUERY_STAT(StartOcclusionSweep), false, Pawn);
172 Записывает в QueryParams.TraceTag значение OcclusionTraceTag
173 Записывает в QueryParams.OwnerTag значение OcclusionTraceOwnerTag
175 Записывает в OcclusionTraceHandle значение World->AsyncSweepByChannel( EAsyncTraceType::Multi, TraceStart, TraceEnd, FQuat::Identity, OcclusionChannel, SweepShape, QueryParams, FCollisionResponseParams::DefaultResponseParam)
```

<a id="sym-105668"></a>

## UE::Cameras::FOcclusionMaterialCameraNodeEvaluator::HandleOcclusionTraceResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Collision/OcclusionMaterialCameraNode.cpp, строка 184 · function

```
void UE::Cameras::FOcclusionMaterialCameraNodeEvaluator::HandleOcclusionTraceResult(UWorld * World)
```

AST · строки 184–227

```
191 Если (!OcclusionTraceHandle.IsValid())
193   Завершает вызов без значения
196 Объявляет — FTraceDatum TraceDatum;
197 Если (!World->QueryTraceData(OcclusionTraceHandle, TraceDatum))
199   Завершает вызов без значения
204 Объявляет — TSet<UPrimitiveComponent*> PrimitiveComponents;
205 Перебор — for (const FHitResult& Hit : TraceDatum.OutHits)
207   Вызывает FindAllPrimitiveComponents(Hit.GetComponent(), PrimitiveComponents)
210 Объявляет — TSet<UPrimitiveComponent*> CurrentPrimitiveComponents;
211 Вызывает ResolveWeakPrimitiveComponents(CurrentlyOccludedPrimitiveComponents, CurrentPrimitiveComponents)
213 Объявляет — TSet<UPrimitiveComponent*> NewPrimitiveComponents = PrimitiveComponents.Difference(CurrentPrimitiveComponents);
214 Объявляет — TSet<UPrimitiveComponent*> OldPrimitiveComponents = CurrentPrimitiveComponents.Difference(PrimitiveComponents);
216 Вызывает CurrentlyOccludedPrimitiveComponents.Reset()
217 Перебор — for (UPrimitiveComponent* PrimitiveComponent : PrimitiveComponents)
219   Вызывает CurrentlyOccludedPrimitiveComponents.Add(PrimitiveComponent)
223 Вызывает ApplyOcclusionMaterial(NewPrimitiveComponents)
224 Вызывает RemoveOcclusionMaterial(OldPrimitiveComponents)
226 Вызывает OcclusionTraceHandle.Invalidate()
```

<a id="sym-105669"></a>

## UE::Cameras::FOcclusionMaterialCameraNodeEvaluator::FindAllPrimitiveComponents

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Collision/OcclusionMaterialCameraNode.cpp, строка 229 · function

```
void UE::Cameras::FOcclusionMaterialCameraNodeEvaluator::FindAllPrimitiveComponents(UPrimitiveComponent * InPrimitiveComponent,TSet<UPrimitiveComponent * > & OutPrimitiveComponents)
```

AST · строки 229–243

```
231 Если (InPrimitiveComponent)
233   Вызывает OutPrimitiveComponents.Add(InPrimitiveComponent)
235   Перебор — for (USceneComponent* AttachedChild : InPrimitiveComponent->GetAttachChildren())
237     Если (UPrimitiveComponent* AttachedPrimitiveComponent = Cast<UPrimitiveComponent>(AttachedChild))
239       Вызывает FindAllPrimitiveComponents(AttachedPrimitiveComponent, OutPrimitiveComponents)
```

<a id="sym-105670"></a>

## UE::Cameras::FOcclusionMaterialCameraNodeEvaluator::ApplyOcclusionMaterial

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Collision/OcclusionMaterialCameraNode.cpp, строка 245 · function

```
void UE::Cameras::FOcclusionMaterialCameraNodeEvaluator::ApplyOcclusionMaterial(TSet<UPrimitiveComponent * > PrimitiveComponents)
```

AST · строки 245–268

```
247 Если (!OverrideMaterialInstance)
249   Завершает вызов без значения
252 Перебор — for (UPrimitiveComponent* PrimitiveComponent : PrimitiveComponents)
254   Если (!PrimitiveComponent || AppliedMaterialOverrides.Contains(PrimitiveComponent))
256     Переходит к следующей итерации — continue;
259   Объявляет — FOcclusionMaterialOverrideInfo& MaterialOverride = AppliedMaterialOverrides.Add(PrimitiveComponent);
260   Объявляет — const int32 NumMaterials = PrimitiveComponent->GetNumMaterials();
261   Цикл — for (int32 MaterialIndex = 0; MaterialIndex < NumMaterials; ++MaterialIndex)
263     Объявляет — UMaterialInterface* OriginalMaterial = PrimitiveComponent->GetMaterial(MaterialIndex);
264     Вызывает MaterialOverride.OriginalMaterials.Add(OriginalMaterial)
265     Вызывает PrimitiveComponent->SetMaterial(MaterialIndex, OverrideMaterialInstance)
```

<a id="sym-105671"></a>

## UE::Cameras::FOcclusionMaterialCameraNodeEvaluator::RemoveOcclusionMaterial

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Collision/OcclusionMaterialCameraNode.cpp, строка 270 · function

```
void UE::Cameras::FOcclusionMaterialCameraNodeEvaluator::RemoveOcclusionMaterial(TSet<UPrimitiveComponent * > PrimitiveComponents)
```

AST · строки 270–290

```
272 Перебор — for (UPrimitiveComponent* PrimitiveComponent : PrimitiveComponents)
274   Если (!PrimitiveComponent)
276     Переходит к следующей итерации — continue;
279   Объявляет — FOcclusionMaterialOverrideInfo MaterialOverrides;
280   Объявляет — const bool bFoundEntry = AppliedMaterialOverrides.RemoveAndCopyValue(PrimitiveComponent, MaterialOverrides);
281   Если (bFoundEntry)
283     Объявляет — const int32 NumMaterials = MaterialOverrides.OriginalMaterials.Num();
284     Цикл — for (int32 MaterialIndex = 0; MaterialIndex < NumMaterials; ++MaterialIndex)
286       Вызывает PrimitiveComponent->SetMaterial(MaterialIndex, MaterialOverrides.OriginalMaterials[MaterialIndex])
```

<a id="sym-105672"></a>

## UE::Cameras::FOcclusionMaterialCameraNodeEvaluator::ResolveWeakPrimitiveComponents

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Collision/OcclusionMaterialCameraNode.cpp, строка 292 · function

```
void UE::Cameras::FOcclusionMaterialCameraNodeEvaluator::ResolveWeakPrimitiveComponents(TSet<TWeakObjectPtr<UPrimitiveComponent>> WeakPrimitiveComponents,TSet<UPrimitiveComponent * > & OutPrimitiveComponents)
```

AST · строки 292–301

```
294 Перебор — for (TWeakObjectPtr<UPrimitiveComponent> WeakPrimitiveComponent : WeakPrimitiveComponents)
296   Если (UPrimitiveComponent* PrimitiveComponent = WeakPrimitiveComponent.Get())
298     Вызывает OutPrimitiveComponents.Add(PrimitiveComponent)
```

<a id="sym-105673"></a>

## UOcclusionMaterialCameraNode::UOcclusionMaterialCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Collision/OcclusionMaterialCameraNode.cpp, строка 305 · function

```
UOcclusionMaterialCameraNode::UOcclusionMaterialCameraNode(const FObjectInitializer & ObjectInit)
```

AST · строки 305–309

```
306 Инициализирует — : Super(ObjectInit)
308 Записывает в OcclusionSphereRadius.Value значение 10.f
```

<a id="sym-105674"></a>

## UOcclusionMaterialCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Collision/OcclusionMaterialCameraNode.cpp, строка 311 · function

```
FCameraNodeEvaluatorPtr UOcclusionMaterialCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 311–315

```
313 Объявляет — using namespace UE::Cameras;
314 Возвращает Builder.BuildEvaluator<FOcclusionMaterialCameraNodeEvaluator>()
```

<a id="sym-105675"></a>

## UE::Cameras::FArrayCameraNodeEvaluator::FArrayCameraNodeEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/ArrayCameraNode.cpp, строка 18 · function

```
UE::Cameras::FArrayCameraNodeEvaluator::FArrayCameraNodeEvaluator()
```

Передаёт управление SetNodeEvaluatorFlags с аргументами ECameraNodeEvaluatorFlags::None. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::None)
```

<a id="sym-105676"></a>

## UE::Cameras::FArrayCameraNodeEvaluator::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/ArrayCameraNode.cpp, строка 26 · prototype

```
FCameraNodeEvaluatorChildrenView UE::Cameras::FArrayCameraNodeEvaluator::OnGetChildren()
```

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-105677"></a>

## UE::Cameras::FArrayCameraNodeEvaluator::OnBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/ArrayCameraNode.cpp, строка 27 · prototype

```
void UE::Cameras::FArrayCameraNodeEvaluator::OnBuild(const FCameraNodeEvaluatorBuildParams & Params)
```

[Разбор связанной реализации](symbols-0106.md#sym-105680)

<a id="sym-105678"></a>

## UE::Cameras::FArrayCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/ArrayCameraNode.cpp, строка 28 · prototype

```
void UE::Cameras::FArrayCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105681)

<a id="sym-105679"></a>

## UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/ArrayCameraNode.cpp, строка 35 · function

```
UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR(FArrayCameraNodeEvaluator)
```

Возвращает результат FCameraNodeEvaluatorChildrenView с аргументами Children. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 35–40

```
39 Возвращает FCameraNodeEvaluatorChildrenView(Children)
```

<a id="sym-105680"></a>

## UE::Cameras::FArrayCameraNodeEvaluator::OnBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/ArrayCameraNode.cpp, строка 42 · function

```
void UE::Cameras::FArrayCameraNodeEvaluator::OnBuild(const FCameraNodeEvaluatorBuildParams & Params)
```

AST · строки 42–53

```
44 Объявляет — const UArrayCameraNode* ArrayNode = GetCameraNodeAs<UArrayCameraNode>();
45 Перебор — for (const UCameraNode* Child : ArrayNode->Children)
47   Если (Child)
49     Объявляет — FCameraNodeEvaluator* ChildEvaluator = Params.BuildEvaluator(Child);
50     Вызывает Children.Add(ChildEvaluator)
```

<a id="sym-105681"></a>

## UE::Cameras::FArrayCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/ArrayCameraNode.cpp, строка 55 · function

```
void UE::Cameras::FArrayCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 55–64

```
57 Перебор — for (FCameraNodeEvaluator* Child : Children)
59   Если (Child)
61     Вызывает Child->Run(Params, OutResult)
```

<a id="sym-105682"></a>

## UArrayCameraNode::UArrayCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/ArrayCameraNode.cpp, строка 68 · function

```
UArrayCameraNode::UArrayCameraNode(const FObjectInitializer & ObjInit)
```

AST · строки 68–72

```
69 Инициализирует — : Super(ObjInit)
71 Вызывает AddNodeFlags(ECameraNodeFlags::CustomGetChildren)
```

<a id="sym-105683"></a>

## UArrayCameraNode::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/ArrayCameraNode.cpp, строка 74 · function

```
FCameraNodeChildrenView UArrayCameraNode::OnGetChildren()
```

Возвращает результат FCameraNodeChildrenView с аргументами Children. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает FCameraNodeChildrenView(Children)
```

<a id="sym-105684"></a>

## UArrayCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/ArrayCameraNode.cpp, строка 79 · function

```
FCameraNodeEvaluatorPtr UArrayCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 79–83

```
81 Объявляет — using namespace UE::Cameras;
82 Возвращает Builder.BuildEvaluator<FArrayCameraNodeEvaluator>()
```

<a id="sym-105685"></a>

## UArrayCameraNode::GetEvaluatorAllocationInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/ArrayCameraNode.cpp, строка 85 · function

```
TTuple<int32,int32> UArrayCameraNode::GetEvaluatorAllocationInfo()
```

AST · строки 85–89

```
87 Объявляет — using namespace UE::Cameras;
88 Возвращает { sizeof(FArrayCameraNodeEvaluator), alignof(FArrayCameraNodeEvaluator) }
```

<a id="sym-105686"></a>

## UE::Cameras::FAutoFocusCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/AutoFocusCameraNode.cpp, строка 25 · prototype

```
void UE::Cameras::FAutoFocusCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-105687"></a>

## UE::Cameras::FAutoFocusCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/AutoFocusCameraNode.cpp, строка 26 · prototype

```
void UE::Cameras::FAutoFocusCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105695)

<a id="sym-105688"></a>

## UE::Cameras::FAutoFocusCameraNodeEvaluator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/AutoFocusCameraNode.cpp, строка 27 · prototype

```
void UE::Cameras::FAutoFocusCameraNodeEvaluator::OnSerialize(const FCameraNodeEvaluatorSerializeParams & Params,FArchive & Ar)
```

[Разбор связанной реализации](symbols-0106.md#sym-105696)

<a id="sym-105689"></a>

## UE::Cameras::FAutoFocusCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/AutoFocusCameraNode.cpp, строка 30 · prototype

```
void UE::Cameras::FAutoFocusCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

[Разбор связанной реализации](symbols-0106.md#sym-105697)

<a id="sym-105690"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/AutoFocusCameraNode.cpp, строка 47 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(double,UndampedFocusDistance)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105691"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/AutoFocusCameraNode.cpp, строка 48 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(double,DampedFocusDistance)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105692"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/AutoFocusCameraNode.cpp, строка 49 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(float,AutoFocusDampingFactor)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105693"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/AutoFocusCameraNode.cpp, строка 50 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(bool,bEnableAutoFocus)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105694"></a>

## UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK_WITH_FIELDS

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/AutoFocusCameraNode.cpp, строка 53 · function

```
UE_DECLARE_CAMERA_DEBUG_BLOCK_END () UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK_WITH_FIELDS(FAutoFocusCameraDebugBlock)
```

Границы Ctags · строки 53–63

```
57 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::NeedsSerialize)
59 Объявляет — const UAutoFocusCameraNode* AutoFocusNode = GetCameraNodeAs<UAutoFocusCameraNode>();
61 Вызывает EnableAutoFocusReader.Initialize(AutoFocusNode->EnableAutoFocus)
62 Вызывает AutoFocusDampingFactorReader.Initialize(AutoFocusNode->AutoFocusDampingFactor)
```

<a id="sym-105695"></a>

## UE::Cameras::FAutoFocusCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/AutoFocusCameraNode.cpp, строка 65 · function

```
void UE::Cameras::FAutoFocusCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 65–94

```
67 Записывает в bLastEnableAutoFocus значение true
68 Если (EnableAutoFocusReader.IsDriven())
70   Записывает в bLastEnableAutoFocus значение EnableAutoFocusReader.Get(OutResult.VariableTable)
73 Если (bLastEnableAutoFocus)
75   Объявляет — const float AutoFocusDampingFactor = AutoFocusDampingFactorReader.Get(OutResult.VariableTable);
76   Вызывает AutoFocusDamper.SetW0(AutoFocusDampingFactor)
78   Объявляет — FCameraPose& OutCameraPose = OutResult.CameraPose;
79   Записывает в LastUndampedFocusDistance значение OutCameraPose.GetTargetDistance()
81   Если (Params.bIsFirstFrame)
83     Записывает в LastDampedFocusDistance значение LastUndampedFocusDistance
84     Вызывает OutCameraPose.SetFocusDistance(LastDampedFocusDistance)
86   Иначе
88     Объявляет — const double NewFocusDistance = AutoFocusDamper.Update( LastDampedFocusDistance, OutCameraPose.GetTargetDistance(), Params.DeltaTime);
90     Записывает в LastDampedFocusDistance значение NewFocusDistance
91     Вызывает OutCameraPose.SetFocusDistance(NewFocusDistance)
```

<a id="sym-105696"></a>

## UE::Cameras::FAutoFocusCameraNodeEvaluator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/AutoFocusCameraNode.cpp, строка 96 · function

```
void UE::Cameras::FAutoFocusCameraNodeEvaluator::OnSerialize(const FCameraNodeEvaluatorSerializeParams & Params,FArchive & Ar)
```

AST · строки 96–102

```
98 Операция — Ar << AutoFocusDamper
99 Операция — Ar << LastUndampedFocusDistance
100 Операция — Ar << LastDampedFocusDistance
101 Операция — Ar << bLastEnableAutoFocus
```

<a id="sym-105697"></a>

## UE::Cameras::FAutoFocusCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/AutoFocusCameraNode.cpp, строка 106 · function

```
void UE::Cameras::FAutoFocusCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

AST · строки 106–114

```
108 Объявляет — FAutoFocusCameraDebugBlock& DebugBlock = Builder.AttachDebugBlock<FAutoFocusCameraDebugBlock>();
110 Записывает в DebugBlock.bEnableAutoFocus значение bLastEnableAutoFocus
111 Записывает в DebugBlock.UndampedFocusDistance значение LastUndampedFocusDistance
112 Записывает в DebugBlock.DampedFocusDistance значение LastDampedFocusDistance
113 Записывает в DebugBlock.AutoFocusDampingFactor значение AutoFocusDamper.GetW0()
```

<a id="sym-105698"></a>

## UE::Cameras::FAutoFocusCameraDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/AutoFocusCameraNode.cpp, строка 116 · function

```
void UE::Cameras::FAutoFocusCameraDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 116–130

```
118 Если (bEnableAutoFocus)
120   Вызывает Renderer.AddText( TEXT("target distance: %.3f  focus distance: %.3f  (damping factor %.1f)"), UndampedFocusDistance, DampedFocusDistance, AutoFocusDampingFactor)
126 Иначе
128   Вызывает Renderer.AddText(TEXT("auto-focused DISABLED"))
```

<a id="sym-105699"></a>

## UAutoFocusCameraNode::UAutoFocusCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/AutoFocusCameraNode.cpp, строка 136 · function

```
UAutoFocusCameraNode::UAutoFocusCameraNode(const FObjectInitializer & ObjInit)
```

AST · строки 136–140

```
137 Инициализирует — : Super(ObjInit)
139 Записывает в AutoFocusDampingFactor.Value значение 0
```

<a id="sym-105700"></a>

## UAutoFocusCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/AutoFocusCameraNode.cpp, строка 142 · function

```
FCameraNodeEvaluatorPtr UAutoFocusCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 142–146

```
144 Объявляет — using namespace UE::Cameras;
145 Возвращает Builder.BuildEvaluator<FAutoFocusCameraNodeEvaluator>()
```

<a id="sym-105701"></a>

## UE::Cameras::FBodyParametersCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/BodyParametersCameraNode.cpp, строка 20 · prototype

```
void UE::Cameras::FBodyParametersCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-105702"></a>

## UE::Cameras::FBodyParametersCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/BodyParametersCameraNode.cpp, строка 21 · prototype

```
void UE::Cameras::FBodyParametersCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105704)

<a id="sym-105703"></a>

## UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/BodyParametersCameraNode.cpp, строка 29 · function

```
UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR(FBodyParametersCameraNodeEvaluator)
```

Границы Ctags · строки 29–38

```
33 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::None)
35 Объявляет — const UBodyParametersCameraNode* BodyParametersNode = GetCameraNodeAs<UBodyParametersCameraNode>();
36 Вызывает ShutterSpeedReader.Initialize(BodyParametersNode->ShutterSpeed)
37 Вызывает ISOReader.Initialize(BodyParametersNode->ISO)
```

<a id="sym-105704"></a>

## UE::Cameras::FBodyParametersCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/BodyParametersCameraNode.cpp, строка 40 · function

```
void UE::Cameras::FBodyParametersCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 40–54

```
42 Объявляет — FCameraPose& OutPose = OutResult.CameraPose;
44 Объявляет — float ShutterSpeed = ShutterSpeedReader.Get(OutResult.VariableTable);
45 Если (ShutterSpeed > 0)
47   Вызывает OutPose.SetShutterSpeed(ShutterSpeed)
49 Объявляет — float ISO = ISOReader.Get(OutResult.VariableTable);
50 Если (ISO > 0)
52   Вызывает OutPose.SetISO(ISO)
```

<a id="sym-105705"></a>

## UBodyParametersCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/BodyParametersCameraNode.cpp, строка 58 · function

```
FCameraNodeEvaluatorPtr UBodyParametersCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 58–62

```
60 Объявляет — using namespace UE::Cameras;
61 Возвращает Builder.BuildEvaluator<FBodyParametersCameraNodeEvaluator>()
```

<a id="sym-105706"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/BoomArmCameraNode.cpp, строка 21 · function

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(FVector2d,BoomYawPitch)
```

Границы Ctags · строки 21–45

```
31 Объявляет — const UBoomArmCameraNode* BoomArmNode = GetCameraNodeAs<UBoomArmCameraNode>();
32 Если (BoomArmNode->InputSlot)
34   Записывает в InputSlotEvaluator значение Params.BuildEvaluatorAs<FInput2DCameraNodeEvaluator>(BoomArmNode->InputSlot)
36 Иначе
38   Объявляет — const UDrivenControlRotationCameraNode* PlaceholderInput = NewObject<UDrivenControlRotationCameraNode>();
39   Записывает в InputSlotEvaluator значение Params.BuildEvaluatorAs<FInput2DCameraNodeEvaluator>(PlaceholderInput)
41 Если (BoomArmNode->BoomLengthInterpolator)
43   Записывает в BoomLengthInterpolator значение BoomArmNode->BoomLengthInterpolator->BuildDoubleInterpolator()
```

<a id="sym-105707"></a>

## UE::Cameras::FBoomArmCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/BoomArmCameraNode.cpp, строка 47 · function

```
void UE::Cameras::FBoomArmCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 47–58

```
49 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::NeedsSerialize)
51 Объявляет — const UBoomArmCameraNode* BoomArmNode = GetCameraNodeAs<UBoomArmCameraNode>();
52 Вызывает BoomOffsetReader.Initialize(BoomArmNode->BoomOffset)
53 Вызывает MaxForwardInterpolationFactorReader.Initialize(BoomArmNode->MaxForwardInterpolationFactor)
54 Вызывает MaxBackwardInterpolationFactorReader.Initialize(BoomArmNode->MaxBackwardInterpolationFactor)
56 Записывает в LastPivotLocation значение FVector3d::ZeroVector
57 Записывает в CumulativePull значение 0.0
```

<a id="sym-105708"></a>

## UE::Cameras::FBoomArmCameraNodeEvaluator::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/BoomArmCameraNode.cpp, строка 60 · function

```
FCameraNodeEvaluatorChildrenView UE::Cameras::FBoomArmCameraNodeEvaluator::OnGetChildren()
```

Возвращает результат FCameraNodeEvaluatorChildrenView с аргументами { InputSlotEvaluator }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает FCameraNodeEvaluatorChildrenView({ InputSlotEvaluator })
```

<a id="sym-105709"></a>

## UE::Cameras::FBoomArmCameraNodeEvaluator::ComputeBoomRotation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/BoomArmCameraNode.cpp, строка 65 · function

```
FRotator UE::Cameras::FBoomArmCameraNodeEvaluator::ComputeBoomRotation(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 65–75

```
67 Объявляет — FRotator3d BoomRotation = FRotator3d::ZeroRotator;
68 Если (ensure(InputSlotEvaluator))
70   Вызывает InputSlotEvaluator->Run(Params, OutResult)
71   Объявляет — const FVector2d YawPitch = InputSlotEvaluator->GetInputValue();
72   Записывает в BoomRotation значение FRotator3d(YawPitch.Y, YawPitch.X, 0)
74 Возвращает BoomRotation
```

<a id="sym-105710"></a>

## UE::Cameras::FBoomArmCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/BoomArmCameraNode.cpp, строка 77 · function

```
void UE::Cameras::FBoomArmCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 77–181

```
79 Объявляет — FRotator3d BoomRotation = ComputeBoomRotation(Params, OutResult);
81 Объявляет — const UBoomArmCameraNode* BoomArmNode = GetCameraNodeAs<UBoomArmCameraNode>();
82 Если (BoomArmNode->bAdditiveRotation)
84   Записывает в BoomRotation значение OutResult.CameraPose.GetRotation() + BoomRotation
94 Объявляет — const FTransform3d BoomPivot(BoomRotation, OutResult.CameraPose.GetLocation());
95 Объявляет — const FVector3d BoomOffset(BoomOffsetReader.Get(OutResult.VariableTable));
97 Объявляет — FTransform3d FinalTransform(FTransform3d(BoomOffset) * BoomPivot);
99 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
100   Записывает в DebugYawPitch значение FVector2d(BoomRotation.Yaw, BoomRotation.Pitch)
101   Записывает в bDebugDidClampPull значение false
109 Объявляет — const double DefaultBoomLength = BoomOffset.Length();
110 Если (BoomLengthInterpolator && DefaultBoomLength > 0)
112   Если (!Params.bIsFirstFrame && !OutResult.bIsCameraCut)
118     Объявляет — const FVector3d PivotMovement = BoomPivot.GetLocation() - LastPivotLocation;
119     Объявляет — const FVector3d ForwardBoomOrientation = BoomRotation.RotateVector(FVector3d::ForwardVector);
120     Объявляет — const double PullThisFrame = PivotMovement.Dot(ForwardBoomOrientation);
121     Обновляет CumulativePull операцией += с PullThisFrame
124     Вызывает BoomLengthInterpolator->Reset(CumulativePull, 0)
126     Объявляет — FCameraValueInterpolationParams InterpParams;
127     Записывает в InterpParams.DeltaTime значение Params.DeltaTime
128     Объявляет — FCameraValueInterpolationResult InterpResult(OutResult.VariableTable);
129     Объявляет — double NewCumulativePull = BoomLengthInterpolator->Run(InterpParams, InterpResult);
132     Объявляет — double ClampedPull = NewCumulativePull;
133     Если (ClampedPull < 0)
135       Объявляет — const double MaxForwardInterpolationFactor = MaxForwardInterpolationFactorReader.Get(OutResult.VariableTable);
136       Если (MaxForwardInterpolationFactor > 0)
138         Объявляет — const double MaxForwardPush = DefaultBoomLength * MaxForwardInterpolationFactor;
139         Записывает в ClampedPull значение FMath::Max(-MaxForwardPush, ClampedPull)
142     Иначе
142       Если (ClampedPull > 0)
144         Объявляет — const double MaxBackwardInterpolationFactor = MaxBackwardInterpolationFactorReader.Get(OutResult.VariableTable);
145         Если (MaxBackwardInterpolationFactor > 0)
147           Объявляет — const double MaxBackwardPull = DefaultBoomLength * MaxBackwardInterpolationFactor;
148           Записывает в ClampedPull значение FMath::Min(MaxBackwardPull, ClampedPull)
154     Вызывает FinalTransform.SetLocation(FinalTransform.GetLocation() - ForwardBoomOrientation * ClampedPull)
156     Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
157       Записывает в bDebugDidClampPull значение (ClampedPull != NewCumulativePull)
160     Записывает в CumulativePull значение ClampedPull
162   Иначе
162     Если (!Params.bIsFirstFrame && OutResult.bIsCameraCut)
165       Объявляет — const FVector3d ForwardBoomOrientation = BoomRotation.RotateVector(FVector3d::ForwardVector);
166       Вызывает FinalTransform.SetLocation(FinalTransform.GetLocation() - ForwardBoomOrientation * CumulativePull)
170     Иначе
170       Если (Params.bIsFirstFrame)
172         Записывает в CumulativePull значение 0.0
175   Записывает в LastPivotLocation значение BoomPivot.GetLocation()
178 Вызывает OutResult.CameraPose.SetTransform(FinalTransform)
180 Вызывает OutResult.CameraRigJoints.AddYawPitchJoint(BoomPivot)
```

<a id="sym-105711"></a>

## UE::Cameras::FBoomArmCameraNodeEvaluator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/BoomArmCameraNode.cpp, строка 183 · function

```
void UE::Cameras::FBoomArmCameraNodeEvaluator::OnSerialize(const FCameraNodeEvaluatorSerializeParams & Params,FArchive & Ar)
```

AST · строки 183–193

```
185 Если (BoomLengthInterpolator)
187   Объявляет — FCameraValueInterpolatorSerializeParams InterpolatorParams;
188   Вызывает BoomLengthInterpolator->Serialize(InterpolatorParams, Ar)
191 Операция — Ar << LastPivotLocation
192 Операция — Ar << CumulativePull
```

<a id="sym-105712"></a>

## UE::Cameras::FBoomArmCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/BoomArmCameraNode.cpp, строка 197 · function

```
void UE::Cameras::FBoomArmCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

AST · строки 197–205

```
199 Объявляет — FBoomArmCameraDebugBlock& DebugBlock = Builder.AttachDebugBlock<FBoomArmCameraDebugBlock>();
201 Записывает в DebugBlock.BoomYawPitch значение DebugYawPitch
202 Записывает в DebugBlock.CumulativePull значение CumulativePull
203 Записывает в DebugBlock.bDidClampPull значение bDebugDidClampPull
204 Записывает в DebugBlock.bHasBoomLengthInterpolator значение BoomLengthInterpolator.IsValid()
```

<a id="sym-105713"></a>

## UE::Cameras::FBoomArmCameraDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/BoomArmCameraNode.cpp, строка 207 · function

```
void UE::Cameras::FBoomArmCameraDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 207–219

```
209 Вызывает Renderer.AddText(TEXT("yaw: %.3f pitch: %.3f"), BoomYawPitch.X, BoomYawPitch.Y)
211 Если (bHasBoomLengthInterpolator)
213   Вызывает Renderer.AddText(TEXT(" (pull: %.3f)"), CumulativePull)
214   Если (bDidClampPull)
216     Вызывает Renderer.AddText(TEXT(" [CLAMPING]"))
```

<a id="sym-105714"></a>

## UBoomArmCameraNode::UBoomArmCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/BoomArmCameraNode.cpp, строка 225 · function

```
UBoomArmCameraNode::UBoomArmCameraNode(const FObjectInitializer & ObjInit)
```

AST · строки 225–229

```
226 Инициализирует — : Super(ObjInit)
228 Вызывает AddNodeFlags(ECameraNodeFlags::CustomGetChildren)
```

<a id="sym-105715"></a>

## UBoomArmCameraNode::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/BoomArmCameraNode.cpp, строка 231 · function

```
FCameraNodeChildrenView UBoomArmCameraNode::OnGetChildren()
```

Возвращает результат FCameraNodeChildrenView с аргументами { InputSlot }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–234

```
233 Возвращает FCameraNodeChildrenView({ InputSlot })
```

<a id="sym-105716"></a>

## UBoomArmCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/BoomArmCameraNode.cpp, строка 236 · function

```
FCameraNodeEvaluatorPtr UBoomArmCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 236–240

```
238 Объявляет — using namespace UE::Cameras;
239 Возвращает Builder.BuildEvaluator<FBoomArmCameraNodeEvaluator>()
```

<a id="sym-105717"></a>

## UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/CameraRigCameraNode.cpp, строка 20 · function

```
UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR(FCameraRigCameraNodeEvaluator)
```

Передаёт управление SetNodeEvaluatorFlags с аргументами ECameraNodeEvaluatorFlags::NeedsParameterUpdate. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 20–25

```
24 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::NeedsParameterUpdate)
```

<a id="sym-105718"></a>

## UE::Cameras::FCameraRigCameraNodeEvaluator::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/CameraRigCameraNode.cpp, строка 27 · function

```
FCameraNodeEvaluatorChildrenView UE::Cameras::FCameraRigCameraNodeEvaluator::OnGetChildren()
```

Возвращает результат FCameraNodeEvaluatorChildrenView с аргументами { CameraRigRootEvaluator }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает FCameraNodeEvaluatorChildrenView({ CameraRigRootEvaluator })
```

<a id="sym-105719"></a>

## UE::Cameras::FCameraRigCameraNodeEvaluator::OnBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/CameraRigCameraNode.cpp, строка 32 · function

```
void UE::Cameras::FCameraRigCameraNodeEvaluator::OnBuild(const FCameraNodeEvaluatorBuildParams & Params)
```

AST · строки 32–43

```
34 Объявляет — const UCameraRigCameraNode* CameraRigNode = GetCameraNodeAs<UCameraRigCameraNode>();
35 Объявляет — const UCameraRigAsset* OuterCameraRig = CameraRigNode->GetTypedOuter<UCameraRigAsset>();
36 Если (const UCameraRigAsset* CameraRig = CameraRigNode->CameraRigReference.GetCameraRig())
38   Если (CameraRig->RootNode && CameraRig != OuterCameraRig)
40     Записывает в CameraRigRootEvaluator значение Params.BuildEvaluator(CameraRig->RootNode)
```

<a id="sym-105720"></a>

## UE::Cameras::FCameraRigCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/CameraRigCameraNode.cpp, строка 45 · function

```
void UE::Cameras::FCameraRigCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 45–56

```
47 Объявляет — const UCameraRigCameraNode* PrefabNode = GetCameraNodeAs<UCameraRigCameraNode>();
52 Вызывает PrefabNode->CameraRigReference.EnsureAllocationInfo(OutResult)
55 Вызывает PrefabNode->CameraRigReference.ApplyParameterOverridesAndDefaults(OutResult)
```

<a id="sym-105721"></a>

## UE::Cameras::FCameraRigCameraNodeEvaluator::OnUpdateParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/CameraRigCameraNode.cpp, строка 58 · function

```
void UE::Cameras::FCameraRigCameraNodeEvaluator::OnUpdateParameters(const FCameraBlendedParameterUpdateParams & Params,FCameraBlendedParameterUpdateResult & OutResult)
```

AST · строки 58–63

```
61 Объявляет — const UCameraRigCameraNode* PrefabNode = GetCameraNodeAs<UCameraRigCameraNode>();
62 Вызывает PrefabNode->CameraRigReference.ApplyParameterOverrides(OutResult.VariableTable, false)
```

<a id="sym-105722"></a>

## UE::Cameras::FCameraRigCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/CameraRigCameraNode.cpp, строка 65 · function

```
void UE::Cameras::FCameraRigCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 65–71

```
67 Если (CameraRigRootEvaluator)
69   Вызывает CameraRigRootEvaluator->Run(Params, OutResult)
```

<a id="sym-105723"></a>

## UCameraRigCameraNode::OnPreBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/CameraRigCameraNode.cpp, строка 75 · function

```
void UCameraRigCameraNode::OnPreBuild(FCameraBuildContext & BuildContext)
```

AST · строки 75–91

```
79 Если (UCameraRigAsset* CameraRig = CameraRigReference.GetCameraRig())
81   Объявляет — const bool bNeedsBuild = CameraRig->BuildStatus == ECameraBuildStatus::Dirty;
82   Объявляет — const UCameraRigAsset* OuterCameraRig = GetTypedOuter<UCameraRigAsset>();
83   Если (OuterCameraRig != CameraRig && bNeedsBuild)
85     Вызывает CameraRig->BuildCameraRig(BuildContext)
90 Вызывает CameraRigReference.RebuildParametersIfNeeded()
```

<a id="sym-105724"></a>

## UCameraRigCameraNode::OnBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/CameraRigCameraNode.cpp, строка 93 · function

```
void UCameraRigCameraNode::OnBuild(FCameraObjectBuildContext & BuildContext)
```

AST · строки 93–126

```
95 Объявляет — using namespace UE::Cameras;
97 Объявляет — UCameraRigAsset* CameraRig = CameraRigReference.GetCameraRig();
98 Если (!CameraRig)
100   Вызывает BuildContext.BuildLog.AddMessage(EMessageSeverity::Warning, this, LOCTEXT("MissingCameraRig", "No camera rig specified on camera rig node."))
102   Завершает вызов без значения
105 Объявляет — const bool bDidModify = CameraRigReference.PostBuild();
106 Если (bDidModify)
108   Вызывает Modify()
111 Объявляет — const UCameraRigAsset* OuterCameraRig = GetTypedOuter<UCameraRigAsset>();
112 Если (OuterCameraRig != CameraRig)
114   Если (BuildContext.IsCooking())
118     Вызывает BuildContext.AllocationInfo.Append(CameraRig->AllocationInfo)
121 Иначе
123   Вызывает BuildContext.BuildLog.AddMessage(EMessageSeverity::Error, this, LOCTEXT("SelfReferenceError", "Circular camera rig references are forbidden."))
```

<a id="sym-105725"></a>

## UCameraRigCameraNode::GatherPackages

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/CameraRigCameraNode.cpp, строка 128 · function

```
void UCameraRigCameraNode::GatherPackages(FCameraRigPackages & OutPackages) const
```

AST · строки 128–140

```
130 Если (const UCameraRigAsset* CameraRig = CameraRigReference.GetCameraRig())
132   Объявляет — const UCameraRigAsset* OuterCameraRig = GetTypedOuter<UCameraRigAsset>();
133   Если (OuterCameraRig != CameraRig)
135     Ветка препроцессора — #if WITH_EDITOR
136       Вызывает CameraRig->GatherPackages(OutPackages)
```

<a id="sym-105726"></a>

## UCameraRigCameraNode::GetCustomCameraNodeParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/CameraRigCameraNode.cpp, строка 142 · function

```
void UCameraRigCameraNode::GetCustomCameraNodeParameters(FCameraNodeParameterInfos & OutParameterInfos)
```

Передаёт управление CameraRigReference.GetCustomCameraNodeParameters с аргументами OutParameterInfos. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает CameraRigReference.GetCustomCameraNodeParameters(OutParameterInfos)
```

<a id="sym-105727"></a>

## UCameraRigCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/CameraRigCameraNode.cpp, строка 147 · function

```
FCameraNodeEvaluatorPtr UCameraRigCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 147–151

```
149 Объявляет — using namespace UE::Cameras;
150 Возвращает Builder.BuildEvaluator<FCameraRigCameraNodeEvaluator>()
```

<a id="sym-105728"></a>

## UCameraRigCameraNode::PostEditChangeProperty

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/CameraRigCameraNode.cpp, строка 155 · function

```
void UCameraRigCameraNode::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 155–164

```
157 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
159 Если (PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(UCameraRigCameraNode, CameraRigReference) && PropertyChangedEvent.GetPropertyName() == TEXT("CameraRig"))
162   Вызывает OnCustomCameraNodeParametersChanged(this)
```

<a id="sym-105729"></a>

## UCameraRigCameraNode::GetSupportFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/CameraRigCameraNode.cpp, строка 166 · function

```
EObjectTreeGraphObjectSupportFlags UCameraRigCameraNode::GetSupportFlags(FName InGraphName) const
```

AST · строки 166–169

```
168 Возвращает (Super::GetSupportFlags(InGraphName) | EObjectTreeGraphObjectSupportFlags::CustomTitle)
```

<a id="sym-105730"></a>

## UCameraRigCameraNode::GetGraphNodeName

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/CameraRigCameraNode.cpp, строка 171 · function

```
void UCameraRigCameraNode::GetGraphNodeName(FName InGraphName,FText & OutName) const
```

AST · строки 171–176

```
173 Объявляет — const UCameraRigAsset* CameraRig = CameraRigReference.GetCameraRig();
174 Объявляет — const FText CameraRigName = CameraRig ? FText::FromString(CameraRig->GetName()) : LOCTEXT("None", "None");
175 Записывает в OutName значение FText::Format(LOCTEXT("GraphNodeNameFormat", "Camera Rig ({0})"), CameraRigName)
```

<a id="sym-105731"></a>

## UE::Cameras::FClippingPlanesCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/ClippingPlanesCameraNode.cpp, строка 21 · prototype

```
void UE::Cameras::FClippingPlanesCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-105732"></a>

## UE::Cameras::FClippingPlanesCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/ClippingPlanesCameraNode.cpp, строка 22 · prototype

```
void UE::Cameras::FClippingPlanesCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105734)

<a id="sym-105733"></a>

## UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/ClippingPlanesCameraNode.cpp, строка 30 · function

```
UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR(FClippingPlanesCameraNodeEvaluator)
```

Границы Ctags · строки 30–39

```
34 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::None)
36 Объявляет — const UClippingPlanesCameraNode* ClippingPlanesNode = GetCameraNodeAs<UClippingPlanesCameraNode>();
37 Вызывает NearPlaneReader.Initialize(ClippingPlanesNode->NearPlane)
38 Вызывает FarPlaneReader.Initialize(ClippingPlanesNode->FarPlane)
```

<a id="sym-105734"></a>

## UE::Cameras::FClippingPlanesCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/ClippingPlanesCameraNode.cpp, строка 41 · function

```
void UE::Cameras::FClippingPlanesCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 41–55

```
43 Объявляет — FCameraPose& OutPose = OutResult.CameraPose;
45 Объявляет — float NearPlane = NearPlaneReader.Get(OutResult.VariableTable);
46 Если (NearPlane > 0)
48   Вызывает OutPose.SetNearClippingPlane(NearPlane)
50 Объявляет — float FarPlane = FarPlaneReader.Get(OutResult.VariableTable);
51 Если (FarPlane > 0)
53   Вызывает OutPose.SetFarClippingPlane(FarPlane)
```

<a id="sym-105735"></a>

## UClippingPlanesCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/ClippingPlanesCameraNode.cpp, строка 59 · function

```
FCameraNodeEvaluatorPtr UClippingPlanesCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 59–63

```
61 Объявляет — using namespace UE::Cameras;
62 Возвращает Builder.BuildEvaluator<FClippingPlanesCameraNodeEvaluator>()
```

<a id="sym-105736"></a>

## UE::Cameras::FDampenPositionCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/DampenPositionCameraNode.cpp, строка 34 · prototype

```
void UE::Cameras::FDampenPositionCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-105737"></a>

## UE::Cameras::FDampenPositionCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/DampenPositionCameraNode.cpp, строка 35 · prototype

```
void UE::Cameras::FDampenPositionCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105751)

<a id="sym-105738"></a>

## UE::Cameras::FDampenPositionCameraNodeEvaluator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/DampenPositionCameraNode.cpp, строка 36 · prototype

```
void UE::Cameras::FDampenPositionCameraNodeEvaluator::OnSerialize(const FCameraNodeEvaluatorSerializeParams & Params,FArchive & Ar)
```

[Разбор связанной реализации](symbols-0106.md#sym-105753)

<a id="sym-105739"></a>

## UE::Cameras::FDampenPositionCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/DampenPositionCameraNode.cpp, строка 39 · prototype

```
void UE::Cameras::FDampenPositionCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

[Разбор связанной реализации](symbols-0106.md#sym-105754)

<a id="sym-105740"></a>

## UE::Cameras::FDampenPositionCameraNodeEvaluator::ComputeAxisDampers

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/DampenPositionCameraNode.cpp, строка 46 · prototype

```
void UE::Cameras::FDampenPositionCameraNodeEvaluator::ComputeAxisDampers(const FCameraNodeEvaluationParams & Params,const FCameraNodeEvaluationResult & OutResult,FAxisDampers & OutAxisDampers)
```

[Разбор связанной реализации](symbols-0106.md#sym-105752)

<a id="sym-105741"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/DampenPositionCameraNode.cpp, строка 71 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(float,ForwardX0)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105742"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/DampenPositionCameraNode.cpp, строка 72 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(float,LateralX0)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105743"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/DampenPositionCameraNode.cpp, строка 73 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(float,VerticalX0)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105744"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/DampenPositionCameraNode.cpp, строка 74 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(float,ForwardDampingFactor)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105745"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/DampenPositionCameraNode.cpp, строка 75 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(float,LateralDampingFactor)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105746"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/DampenPositionCameraNode.cpp, строка 76 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(float,VerticalDampingFactor)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105747"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/DampenPositionCameraNode.cpp, строка 77 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(FVector3d,UndampedPosition)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105748"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/DampenPositionCameraNode.cpp, строка 78 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(FVector3d,DampedPosition)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105749"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/DampenPositionCameraNode.cpp, строка 79 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(FRotator3d,DampingRotation)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105750"></a>

## UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK_WITH_FIELDS

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/DampenPositionCameraNode.cpp, строка 82 · function

```
UE_DECLARE_CAMERA_DEBUG_BLOCK_END () UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK_WITH_FIELDS(FDampenPositionCameraDebugBlock)
```

Границы Ctags · строки 82–105

```
86 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::NeedsSerialize)
88 Объявляет — const UDampenPositionCameraNode* DampenNode = GetCameraNodeAs<UDampenPositionCameraNode>();
90 Вызывает ForwardDampingFactorReader.Initialize(DampenNode->ForwardDampingFactor)
91 Вызывает LateralDampingFactorReader.Initialize(DampenNode->LateralDampingFactor)
92 Вызывает VerticalDampingFactorReader.Initialize(DampenNode->VerticalDampingFactor)
94 Вызывает ForwardDamper.SetW0(ForwardDampingFactorReader.Get(OutResult.VariableTable))
95 Вызывает ForwardDamper.Reset(0, 0)
97 Вызывает LateralDamper.SetW0(LateralDampingFactorReader.Get(OutResult.VariableTable))
98 Вызывает LateralDamper.Reset(0, 0)
100 Вызывает VerticalDamper.SetW0(VerticalDampingFactorReader.Get(OutResult.VariableTable))
101 Вызывает VerticalDamper.Reset(0, 0)
103 Объявляет — const FCameraNodeEvaluationResult& InitialResult = Params.EvaluationContext->GetInitialResult();
104 Записывает в PreviousLocation значение InitialResult.CameraPose.GetLocation()
```

<a id="sym-105751"></a>

## UE::Cameras::FDampenPositionCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/DampenPositionCameraNode.cpp, строка 107 · function

```
void UE::Cameras::FDampenPositionCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 107–188

```
112 Ветка препроцессора — #if WITH_EDITOR
113   Объявляет — const bool bUpdateForwardDampingFactor = true;
114   Объявляет — const bool bUpdateLateralDampingFactor = true;
115   Объявляет — const bool bUpdateVerticalDampingFactor = true;
116   Ветка препроцессора — #else
117     Объявляет — const bool bUpdateForwardDampingFactor = ForwardDampingFactorReader.IsDriven();
118     Объявляет — const bool bUpdateLateralDampingFactor = LateralDampingFactorReader.IsDriven();
119     Объявляет — const bool bUpdateVerticalDampingFactor = VerticalDampingFactorReader.IsDriven();
121 Если (bUpdateForwardDampingFactor)
123   Вызывает ForwardDamper.SetW0(ForwardDampingFactorReader.Get(OutResult.VariableTable))
125 Если (bUpdateLateralDampingFactor)
127   Вызывает LateralDamper.SetW0(LateralDampingFactorReader.Get(OutResult.VariableTable))
129 Если (bUpdateVerticalDampingFactor)
131   Вызывает VerticalDamper.SetW0(VerticalDampingFactorReader.Get(OutResult.VariableTable))
137 Объявляет — const FVector3d NextTarget = OutResult.CameraPose.GetLocation();
138 Объявляет — FVector3d NextLocation = NextTarget;
139 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
140   Записывает в DebugLastDampingRotation значение FRotator3d::ZeroRotator
144 Объявляет — FAxisDampers AxisDampers;
145 Вызывает ComputeAxisDampers(Params, OutResult, AxisDampers)
147 Если (!Params.bIsFirstFrame && !OutResult.bIsCameraCut)
151   Объявляет — const FVector3d NewLagVector = NextTarget - PreviousLocation;
154   Объявляет — FVector3d NewDampedLocation = PreviousLocation;
156   Перебор — for (FAxisDamper& AxisDamper : AxisDampers)
158     Объявляет — FVector3d Axis(AxisDamper.Key);
159     Операция — FCriticalDamper* Damper(AxisDamper.Value)
164     Объявляет — double NewLagDistance = FVector3d::DotProduct(NewLagVector, Axis);
166     Вызывает Damper->Update(NewLagDistance / 100.0, Params.DeltaTime)
167     Обновляет NewDampedLocation операцией += с Axis * (NewLagDistance - Damper->GetX0() * 100.0)
170   Записывает в NextLocation значение NewDampedLocation
171   Записывает в PreviousLagVector значение NextTarget - NextLocation
173 Иначе
173   Если (!Params.bIsFirstFrame && OutResult.bIsCameraCut)
177     Записывает в NextLocation значение NextTarget - PreviousLagVector
180 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
181   Записывает в DebugLastUndampedPosition значение NextTarget
182   Записывает в DebugLastDampedPosition значение NextLocation
185 Записывает в PreviousLocation значение NextLocation
187 Вызывает OutResult.CameraPose.SetLocation(NextLocation)
```

<a id="sym-105752"></a>

## UE::Cameras::FDampenPositionCameraNodeEvaluator::ComputeAxisDampers

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/DampenPositionCameraNode.cpp, строка 190 · function

```
void UE::Cameras::FDampenPositionCameraNodeEvaluator::ComputeAxisDampers(const FCameraNodeEvaluationParams & Params,const FCameraNodeEvaluationResult & Result,FAxisDampers & OutAxisDampers)
```

AST · строки 190–227

```
193 Объявляет — FRotator3d AxesRotation(EForceInit::ForceInit);
194 Объявляет — const UDampenPositionCameraNode* DampenNode = GetCameraNodeAs<UDampenPositionCameraNode>();
195 Выбор ветви — switch (DampenNode->DampenSpace)
197   Ветка ECameraNodeSpace::CameraPose
199     Объявляет — const FRotator3d CameraRotation = Result.CameraPose.GetRotation();
200     Записывает в AxesRotation значение CameraRotation
202     Выходит из ближайшего цикла или switch — break;
203   Ветка ECameraNodeSpace::OwningContext
204     Если (Params.EvaluationContext)
206       Объявляет — const FCameraNodeEvaluationResult& InitialResult = Params.EvaluationContext->GetInitialResult();
207       Объявляет — const FRotator3d ContextRotation = InitialResult.CameraPose.GetRotation();
208       Записывает в AxesRotation значение ContextRotation
210     Иначе
212       Вызывает UE_LOGF(LogCameraSystem, Error, "DampenPositionCameraNode: cannot dampen in context space when there is " "no current context set.")
216     Выходит из ближайшего цикла или switch — break;
217   Ветка ECameraNodeSpace::World
218     Выходит из ближайшего цикла или switch — break;
220 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
221   Записывает в DebugLastDampingRotation значение AxesRotation
224 Записывает в OutAxisDampers[0] значение { AxesRotation.RotateVector(FVector3d::ForwardVector), &ForwardDamper }
225 Записывает в OutAxisDampers[1] значение { AxesRotation.RotateVector(FVector3d::RightVector),& LateralDamper }
226 Записывает в OutAxisDampers[2] значение { AxesRotation.RotateVector(FVector3d::UpVector), &VerticalDamper }
```

<a id="sym-105753"></a>

## UE::Cameras::FDampenPositionCameraNodeEvaluator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/DampenPositionCameraNode.cpp, строка 229 · function

```
void UE::Cameras::FDampenPositionCameraNodeEvaluator::OnSerialize(const FCameraNodeEvaluatorSerializeParams & Params,FArchive & Ar)
```

AST · строки 229–242

```
231 Операция — Ar << ForwardDamper
232 Операция — Ar << LateralDamper
233 Операция — Ar << VerticalDamper
235 Операция — Ar << PreviousLocation
237 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
238   Операция — Ar << DebugLastUndampedPosition
239   Операция — Ar << DebugLastDampedPosition
240   Операция — Ar << DebugLastDampingRotation
```

<a id="sym-105754"></a>

## UE::Cameras::FDampenPositionCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/DampenPositionCameraNode.cpp, строка 246 · function

```
void UE::Cameras::FDampenPositionCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

AST · строки 246–261

```
248 Объявляет — FDampenPositionCameraDebugBlock& DebugBlock = Builder.AttachDebugBlock<FDampenPositionCameraDebugBlock>();
250 Записывает в DebugBlock.ForwardX0 значение ForwardDamper.GetX0()
251 Записывает в DebugBlock.LateralX0 значение LateralDamper.GetX0()
252 Записывает в DebugBlock.VerticalX0 значение VerticalDamper.GetX0()
254 Записывает в DebugBlock.ForwardDampingFactor значение ForwardDamper.GetW0()
255 Записывает в DebugBlock.LateralDampingFactor значение LateralDamper.GetW0()
256 Записывает в DebugBlock.VerticalDampingFactor значение VerticalDamper.GetW0()
258 Записывает в DebugBlock.UndampedPosition значение DebugLastUndampedPosition
259 Записывает в DebugBlock.DampedPosition значение DebugLastDampedPosition
260 Записывает в DebugBlock.DampingRotation значение DebugLastDampingRotation
```

<a id="sym-105755"></a>

## UE::Cameras::FDampenPositionCameraDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/DampenPositionCameraNode.cpp, строка 263 · function

```
void UE::Cameras::FDampenPositionCameraDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 263–292

```
265 Вызывает Renderer.AddText( TEXT("forward %.3f (factor %.3f)  lateral %.3f (factor %.3f)  vertical %.3f (factor %.3f)"), ForwardX0, ForwardDampingFactor, LateralX0, LateralDampingFactor, VerticalX0, VerticalDampingFactor)
271 Если (Renderer.IsExternalRendering())
273   Если (GGameplayCamerasDebugDampingShowLocalSpace)
275     Объявляет — const double DampingAxesLength = 100.f;
276     Вызывает Renderer.DrawLine( UndampedPosition, UndampedPosition + DampingRotation.RotateVector(FVector3d::ForwardVector * DampingAxesLength), FLinearColor::Red)
280     Вызывает Renderer.DrawLine( UndampedPosition, UndampedPosition + DampingRotation.RotateVector(FVector3d::RightVector * DampingAxesLength), FLinearColor::Green)
284     Вызывает Renderer.DrawLine( UndampedPosition, UndampedPosition + DampingRotation.RotateVector(FVector3d::UpVector * DampingAxesLength), FLinearColor::Blue)
290   Вызывает Renderer.DrawLine(UndampedPosition, DampedPosition, FLinearColor::Yellow)
```

<a id="sym-105756"></a>

## UDampenPositionCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/DampenPositionCameraNode.cpp, строка 298 · function

```
FCameraNodeEvaluatorPtr UDampenPositionCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 298–302

```
300 Объявляет — using namespace UE::Cameras;
301 Возвращает Builder.BuildEvaluator<FDampenPositionCameraNodeEvaluator>()
```

<a id="sym-105757"></a>

## UE::Cameras::FDampenRotationCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/DampenRotationCameraNode.cpp, строка 26 · prototype

```
void UE::Cameras::FDampenRotationCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-105758"></a>

## UE::Cameras::FDampenRotationCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/DampenRotationCameraNode.cpp, строка 27 · prototype

```
void UE::Cameras::FDampenRotationCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105770)

<a id="sym-105759"></a>

## UE::Cameras::FDampenRotationCameraNodeEvaluator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/DampenRotationCameraNode.cpp, строка 28 · prototype

```
void UE::Cameras::FDampenRotationCameraNodeEvaluator::OnSerialize(const FCameraNodeEvaluatorSerializeParams & Params,FArchive & Ar)
```

[Разбор связанной реализации](symbols-0106.md#sym-105771)

<a id="sym-105760"></a>

## UE::Cameras::FDampenRotationCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/DampenRotationCameraNode.cpp, строка 31 · prototype

```
void UE::Cameras::FDampenRotationCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

[Разбор связанной реализации](symbols-0106.md#sym-105772)

<a id="sym-105761"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/DampenRotationCameraNode.cpp, строка 55 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(float,YawX0)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105762"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/DampenRotationCameraNode.cpp, строка 56 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(float,PitchX0)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105763"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/DampenRotationCameraNode.cpp, строка 57 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(float,RollX0)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105764"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/DampenRotationCameraNode.cpp, строка 58 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(float,YawDampingFactor)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105765"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/DampenRotationCameraNode.cpp, строка 59 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(float,PitchDampingFactor)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105766"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/DampenRotationCameraNode.cpp, строка 60 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(float,RollDampingFactor)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105767"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/DampenRotationCameraNode.cpp, строка 61 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(FRotator3d,UndampedRotation)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105768"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/DampenRotationCameraNode.cpp, строка 62 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(FRotator3d,DampedRotation)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105769"></a>

## UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK_WITH_FIELDS

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/DampenRotationCameraNode.cpp, строка 65 · function

```
UE_DECLARE_CAMERA_DEBUG_BLOCK_END () UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK_WITH_FIELDS(FDampenRotationCameraDebugBlock)
```

Границы Ctags · строки 65–88

```
69 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::NeedsSerialize)
71 Объявляет — const UDampenRotationCameraNode* DampenNode = GetCameraNodeAs<UDampenRotationCameraNode>();
73 Вызывает YawDampingFactorReader.Initialize(DampenNode->YawDampingFactor)
74 Вызывает PitchDampingFactorReader.Initialize(DampenNode->PitchDampingFactor)
75 Вызывает RollDampingFactorReader.Initialize(DampenNode->RollDampingFactor)
77 Вызывает YawDamper.SetW0(YawDampingFactorReader.Get(OutResult.VariableTable))
78 Вызывает YawDamper.Reset(0, 0)
80 Вызывает PitchDamper.SetW0(PitchDampingFactorReader.Get(OutResult.VariableTable))
81 Вызывает PitchDamper.Reset(0, 0)
83 Вызывает RollDamper.SetW0(RollDampingFactorReader.Get(OutResult.VariableTable))
84 Вызывает RollDamper.Reset(0, 0)
86 Объявляет — const FCameraNodeEvaluationResult& InitialResult = Params.EvaluationContext->GetInitialResult();
87 Записывает в PreviousRotation значение InitialResult.CameraPose.GetRotation()
```

<a id="sym-105770"></a>

## UE::Cameras::FDampenRotationCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/DampenRotationCameraNode.cpp, строка 90 · function

```
void UE::Cameras::FDampenRotationCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 90–149

```
95 Ветка препроцессора — #if WITH_EDITOR
96   Объявляет — const bool bUpdateYawDampingFactor = true;
97   Объявляет — const bool bUpdatePitchDampingFactor = true;
98   Объявляет — const bool bUpdateRollDampingFactor = true;
99   Ветка препроцессора — #else
100     Объявляет — const bool bUpdateYawDampingFactor = YawDampingFactorReader.IsDriven();
101     Объявляет — const bool bUpdatePitchDampingFactor = PitchDampingFactorReader.IsDriven();
102     Объявляет — const bool bUpdateRollDampingFactor = RollDampingFactorReader.IsDriven();
104 Если (bUpdateYawDampingFactor)
106   Вызывает YawDamper.SetW0(YawDampingFactorReader.Get(OutResult.VariableTable))
108 Если (bUpdatePitchDampingFactor)
110   Вызывает PitchDamper.SetW0(PitchDampingFactorReader.Get(OutResult.VariableTable))
112 Если (bUpdateRollDampingFactor)
114   Вызывает RollDamper.SetW0(RollDampingFactorReader.Get(OutResult.VariableTable))
120 Объявляет — const FRotator3d NextIdealRotation = OutResult.CameraPose.GetRotation();
121 Объявляет — FRotator3d NextRotation = NextIdealRotation;
123 Если (!Params.bIsFirstFrame && !OutResult.bIsCameraCut)
127   Объявляет — const FRotator3d DeltaRotation = (PreviousRotation - NextIdealRotation).GetNormalized();
128   Вызывает YawDamper.Update(DeltaRotation.Yaw, Params.DeltaTime)
129   Вызывает PitchDamper.Update(DeltaRotation.Pitch, Params.DeltaTime)
130   Вызывает RollDamper.Update(DeltaRotation.Roll, Params.DeltaTime)
132   Записывает в NextRotation значение NextIdealRotation + FRotator3d(PitchDamper.GetX0(), YawDamper.GetX0(), RollDamper.GetX0())
134 Иначе
134   Если (!Params.bIsFirstFrame && OutResult.bIsCameraCut)
138     Записывает в NextRotation значение NextIdealRotation + FRotator3d(PitchDamper.GetX0(), YawDamper.GetX0(), RollDamper.GetX0())
141 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
142   Записывает в DebugLastUndampedRotation значение NextIdealRotation
143   Записывает в DebugLastDampedRotation значение NextRotation
146 Записывает в PreviousRotation значение NextRotation
148 Вызывает OutResult.CameraPose.SetRotation(NextRotation)
```

<a id="sym-105771"></a>

## UE::Cameras::FDampenRotationCameraNodeEvaluator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/DampenRotationCameraNode.cpp, строка 151 · function

```
void UE::Cameras::FDampenRotationCameraNodeEvaluator::OnSerialize(const FCameraNodeEvaluatorSerializeParams & Params,FArchive & Ar)
```

AST · строки 151–163

```
153 Операция — Ar << YawDamper
154 Операция — Ar << PitchDamper
155 Операция — Ar << RollDamper
157 Операция — Ar << PreviousRotation
159 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
160   Операция — Ar << DebugLastUndampedRotation
161   Операция — Ar << DebugLastDampedRotation
```

<a id="sym-105772"></a>

## UE::Cameras::FDampenRotationCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/DampenRotationCameraNode.cpp, строка 167 · function

```
void UE::Cameras::FDampenRotationCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

AST · строки 167–181

```
169 Объявляет — FDampenRotationCameraDebugBlock& DebugBlock = Builder.AttachDebugBlock<FDampenRotationCameraDebugBlock>();
171 Записывает в DebugBlock.YawX0 значение YawDamper.GetX0()
172 Записывает в DebugBlock.PitchX0 значение PitchDamper.GetX0()
173 Записывает в DebugBlock.RollX0 значение RollDamper.GetX0()
175 Записывает в DebugBlock.YawDampingFactor значение YawDamper.GetW0()
176 Записывает в DebugBlock.PitchDampingFactor значение PitchDamper.GetW0()
177 Записывает в DebugBlock.RollDampingFactor значение RollDamper.GetW0()
179 Записывает в DebugBlock.UndampedRotation значение DebugLastUndampedRotation
180 Записывает в DebugBlock.DampedRotation значение DebugLastDampedRotation
```

<a id="sym-105773"></a>

## UE::Cameras::FDampenRotationCameraDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/DampenRotationCameraNode.cpp, строка 183 · function

```
void UE::Cameras::FDampenRotationCameraDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 183–190

```
185 Вызывает Renderer.AddText( TEXT("yaw %.3f (factor %.3f)  pitch %.3f (factor %.3f)  roll %.3f (factor %.3f)"), YawX0, YawDampingFactor, PitchX0, PitchDampingFactor, RollX0, RollDampingFactor)
```

<a id="sym-105774"></a>

## UDampenRotationCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/DampenRotationCameraNode.cpp, строка 196 · function

```
FCameraNodeEvaluatorPtr UDampenRotationCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 196–200

```
198 Объявляет — using namespace UE::Cameras;
199 Возвращает Builder.BuildEvaluator<FDampenRotationCameraNodeEvaluator>()
```

<a id="sym-105775"></a>

## UE::Cameras::FFieldOfViewCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/FieldOfViewCameraNode.cpp, строка 21 · prototype

```
void UE::Cameras::FFieldOfViewCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-105776"></a>

## UE::Cameras::FFieldOfViewCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/FieldOfViewCameraNode.cpp, строка 22 · prototype

```
void UE::Cameras::FFieldOfViewCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105778)

<a id="sym-105777"></a>

## UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/FieldOfViewCameraNode.cpp, строка 29 · function

```
UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR(FFieldOfViewCameraNodeEvaluator)
```

Границы Ctags · строки 29–37

```
33 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::None)
35 Объявляет — const UFieldOfViewCameraNode* FieldOfViewNode = GetCameraNodeAs<UFieldOfViewCameraNode>();
36 Вызывает FieldOfViewReader.Initialize(FieldOfViewNode->FieldOfView)
```

<a id="sym-105778"></a>

## UE::Cameras::FFieldOfViewCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/FieldOfViewCameraNode.cpp, строка 39 · function

```
void UE::Cameras::FFieldOfViewCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 39–44

```
41 Объявляет — const float FieldOfView = FieldOfViewReader.Get(OutResult.VariableTable);
42 Вызывает OutResult.CameraPose.SetFieldOfView(FieldOfView)
43 Вызывает OutResult.CameraPose.SetFocalLength(-1)
```

<a id="sym-105779"></a>

## UFieldOfViewCameraNode::UFieldOfViewCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/FieldOfViewCameraNode.cpp, строка 48 · function

```
UFieldOfViewCameraNode::UFieldOfViewCameraNode(const FObjectInitializer & ObjectInit)
```

AST · строки 48–52

```
49 Инициализирует — : Super(ObjectInit)
51 Записывает в FieldOfView.Value значение 90.f
```

<a id="sym-105780"></a>

## UFieldOfViewCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/FieldOfViewCameraNode.cpp, строка 54 · function

```
FCameraNodeEvaluatorPtr UFieldOfViewCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 54–58

```
56 Объявляет — using namespace UE::Cameras;
57 Возвращает Builder.BuildEvaluator<FFieldOfViewCameraNodeEvaluator>()
```

<a id="sym-105781"></a>

## UE::Cameras::FFilmbackCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/FilmbackCameraNode.cpp, строка 20 · prototype

```
void UE::Cameras::FFilmbackCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-105782"></a>

## UE::Cameras::FFilmbackCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/FilmbackCameraNode.cpp, строка 21 · prototype

```
void UE::Cameras::FFilmbackCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105784)

<a id="sym-105783"></a>

## UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/FilmbackCameraNode.cpp, строка 34 · function

```
UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR(FFilmbackCameraNodeEvaluator)
```

Границы Ctags · строки 34–48

```
38 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::None)
40 Объявляет — const UFilmbackCameraNode* FilmbackNode = GetCameraNodeAs<UFilmbackCameraNode>();
41 Вызывает SensorWidthReader.Initialize(FilmbackNode->SensorWidth)
42 Вызывает SensorHeightReader.Initialize(FilmbackNode->SensorHeight)
43 Вызывает SensorHorizontalOffsetReader.Initialize(FilmbackNode->SensorHorizontalOffset)
44 Вызывает SensorVerticalOffsetReader.Initialize(FilmbackNode->SensorVerticalOffset)
45 Вызывает OverscanReader.Initialize(FilmbackNode->Overscan)
46 Вызывает ConstrainAspectRatioReader.Initialize(FilmbackNode->ConstrainAspectRatio)
47 Вызывает OverrideAspectRatioAxisConstraintReader.Initialize(FilmbackNode->OverrideAspectRatioAxisConstraint)
```

<a id="sym-105784"></a>

## UE::Cameras::FFilmbackCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/FilmbackCameraNode.cpp, строка 50 · function

```
void UE::Cameras::FFilmbackCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 50–83

```
52 Объявляет — FCameraPose& OutPose = OutResult.CameraPose;
54 Объявляет — float SensorWidth = SensorWidthReader.Get(OutResult.VariableTable);
55 Если (SensorWidth > 0)
57   Вызывает OutPose.SetSensorWidth(SensorWidth)
59 Объявляет — float SensorHeight = SensorHeightReader.Get(OutResult.VariableTable);
60 Если (SensorHeight > 0)
62   Вызывает OutPose.SetSensorHeight(SensorHeight)
64 Объявляет — float SensorHorizontalOffset = SensorHorizontalOffsetReader.Get(OutResult.VariableTable);
65 Если (SensorHorizontalOffset > 0)
67   Вызывает OutPose.SetSensorHorizontalOffset(SensorHorizontalOffset)
69 Объявляет — float SensorVerticalOffset = SensorVerticalOffsetReader.Get(OutResult.VariableTable);
70 Если (SensorVerticalOffset > 0)
72   Вызывает OutPose.SetSensorVerticalOffset(SensorVerticalOffset)
75 Вызывает OutPose.SetOverscan(OverscanReader.Get(OutResult.VariableTable))
77 Вызывает OutPose.SetConstrainAspectRatio(ConstrainAspectRatioReader.Get(OutResult.VariableTable))
78 Вызывает OutPose.SetOverrideAspectRatioAxisConstraint(OverrideAspectRatioAxisConstraintReader.Get(OutResult.VariableTable))
81 Объявляет — const UFilmbackCameraNode* FilmbackNode = GetCameraNodeAs<UFilmbackCameraNode>();
82 Вызывает OutPose.SetAspectRatioAxisConstraint(FilmbackNode->AspectRatioAxisConstraint)
```

<a id="sym-105785"></a>

## UFilmbackCameraNode::UFilmbackCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/FilmbackCameraNode.cpp, строка 87 · function

```
UFilmbackCameraNode::UFilmbackCameraNode(const FObjectInitializer & ObjectInitializer)
```

Передаёт управление FCameraPose::GetDefaultSensorSize с аргументами SensorWidth.Value, SensorHeight.Value. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает FCameraPose::GetDefaultSensorSize(SensorWidth.Value, SensorHeight.Value)
```

<a id="sym-105786"></a>

## UFilmbackCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/FilmbackCameraNode.cpp, строка 92 · function

```
FCameraNodeEvaluatorPtr UFilmbackCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 92–96

```
94 Объявляет — using namespace UE::Cameras;
95 Возвращает Builder.BuildEvaluator<FFilmbackCameraNodeEvaluator>()
```

<a id="sym-105787"></a>

## UE::Cameras::FFirstPersonCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/FirstPersonCameraNode.cpp, строка 19 · prototype

```
void UE::Cameras::FFirstPersonCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-105788"></a>

## UE::Cameras::FFirstPersonCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/FirstPersonCameraNode.cpp, строка 20 · prototype

```
void UE::Cameras::FFirstPersonCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105790)

<a id="sym-105789"></a>

## UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/FirstPersonCameraNode.cpp, строка 30 · function

```
UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR(FFirstPersonCameraNodeEvaluator)
```

Границы Ctags · строки 30–40

```
34 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::None)
36 Объявляет — const UFirstPersonCameraNode* FirstPersonCameraNode = GetCameraNodeAs<UFirstPersonCameraNode>();
37 Вызывает EnableFirstPersonReader.Initialize(FirstPersonCameraNode->EnableFirstPerson)
38 Вызывает FirstPersonFieldOfViewReader.Initialize(FirstPersonCameraNode->FirstPersonFieldOfView)
39 Вызывает FirstPersonScaleReader.Initialize(FirstPersonCameraNode->FirstPersonScale)
```

<a id="sym-105790"></a>

## UE::Cameras::FFirstPersonCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/FirstPersonCameraNode.cpp, строка 42 · function

```
void UE::Cameras::FFirstPersonCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 42–60

```
44 Объявляет — const UFirstPersonCameraNode* FirstPersonCameraNode = GetCameraNodeAs<UFirstPersonCameraNode>();
46 Объявляет — const bool bEnableFirstPerson = EnableFirstPersonReader.Get(OutResult.VariableTable);
47 Вызывает OutResult.CameraPose.SetEnableFirstPerson(bEnableFirstPerson)
49 Объявляет — const float FirstPersonFieldOfView = FirstPersonFieldOfViewReader.Get(OutResult.VariableTable);
50 Если (FirstPersonCameraNode->bEnableFirstPersonFieldOfView && FirstPersonFieldOfView > 0.f)
52   Вызывает OutResult.CameraPose.SetFirstPersonFieldOfView(FirstPersonFieldOfView)
55 Объявляет — const float FirstPersonScale = FirstPersonScaleReader.Get(OutResult.VariableTable);
56 Если (FirstPersonCameraNode->bEnableFirstPersonScale && FirstPersonScale > 0.f)
58   Вызывает OutResult.CameraPose.SetFirstPersonScale(FirstPersonScale)
```

<a id="sym-105791"></a>

## UFirstPersonCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/FirstPersonCameraNode.cpp, строка 64 · function

```
FCameraNodeEvaluatorPtr UFirstPersonCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 64–68

```
66 Объявляет — using namespace UE::Cameras;
67 Возвращает Builder.BuildEvaluator<FFirstPersonCameraNodeEvaluator>()
```

<a id="sym-105792"></a>

## UE::Cameras::FLensParametersCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/LensParametersCameraNode.cpp, строка 20 · prototype

```
void UE::Cameras::FLensParametersCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-105793"></a>

## UE::Cameras::FLensParametersCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/LensParametersCameraNode.cpp, строка 21 · prototype

```
void UE::Cameras::FLensParametersCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105795)

<a id="sym-105794"></a>

## UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/LensParametersCameraNode.cpp, строка 31 · function

```
UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR(FLensParametersCameraNodeEvaluator)
```

Границы Ctags · строки 31–42

```
35 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::None)
37 Объявляет — const ULensParametersCameraNode* LensParametersNode = GetCameraNodeAs<ULensParametersCameraNode>();
38 Вызывает FocalLengthReader.Initialize(LensParametersNode->FocalLength)
39 Вызывает ApertureReader.Initialize(LensParametersNode->Aperture)
40 Вызывает FocusDistanceReader.Initialize(LensParametersNode->FocusDistance)
41 Вызывает EnablePhysicalCameraReader.Initialize(LensParametersNode->EnablePhysicalCamera)
```

<a id="sym-105795"></a>

## UE::Cameras::FLensParametersCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/LensParametersCameraNode.cpp, строка 44 · function

```
void UE::Cameras::FLensParametersCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 44–69

```
46 Объявляет — const ULensParametersCameraNode* LensParametersNode = GetCameraNodeAs<ULensParametersCameraNode>();
47 Объявляет — FCameraPose& OutPose = OutResult.CameraPose;
49 Объявляет — float FocalLength = FocalLengthReader.Get(OutResult.VariableTable);
50 Если (LensParametersNode->bEnableFocalLength && FocalLength > 0)
52   Вызывает OutPose.SetFocalLength(FocalLength)
53   Вызывает OutPose.SetFieldOfView(-1)
55 Объявляет — float Aperture = ApertureReader.Get(OutResult.VariableTable);
56 Если (LensParametersNode->bEnableAperture && Aperture > 0)
58   Вызывает OutPose.SetAperture(Aperture)
60 Объявляет — float FocusDistance = FocusDistanceReader.Get(OutResult.VariableTable);
61 Если (LensParametersNode->bEnableFocusDistance && FocusDistance > 0)
63   Вызывает OutPose.SetFocusDistance(FocusDistance)
66 Объявляет — const bool bEnablePhysicalCamera = EnablePhysicalCameraReader.Get(OutResult.VariableTable);
67 Вызывает OutPose.SetEnablePhysicalCamera(bEnablePhysicalCamera)
68 Вызывает OutPose.SetPhysicalCameraBlendWeight(bEnablePhysicalCamera ? 1.f : 0.f)
```

<a id="sym-105796"></a>

## ULensParametersCameraNode::Serialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/LensParametersCameraNode.cpp, строка 73 · function

```
void ULensParametersCameraNode::Serialize(FArchive & Ar)
```

AST · строки 73–116

```
75 Вызывает Ar.UsingCustomVersion(FGameplayCamerasCustomVersion::GUID)
79 Объявляет — const bool bUpgradeParameterFlags = ( Ar.IsLoading() && Ar.CustomVer(FGameplayCamerasCustomVersion::GUID) < FGameplayCamerasCustomVersion::AddLensNodeParameterFlags);
82 Если (bUpgradeParameterFlags)
84   Записывает в FocalLength.Value значение 0
85   Записывает в Aperture.Value значение 0
86   Записывает в FocusDistance.Value значение 0
88   Записывает в bEnableFocalLength значение false
89   Записывает в bEnableAperture значение false
90   Записывает в bEnableFocusDistance значение false
93 Вызывает Super::Serialize(Ar)
97 Если (bUpgradeParameterFlags)
99   Записывает в bEnableFocalLength значение FocalLength.Value > 0.f || FocalLength.Variable || FocalLength.VariableID
100   Записывает в bEnableAperture значение Aperture.Value > 0.f || Aperture.Variable || Aperture.VariableID
101   Записывает в bEnableFocusDistance значение FocusDistance.Value > 0.f || FocusDistance.Variable || FocusDistance.VariableID
103   Если (FocalLength.Value <= 0.f)
105     Записывает в FocalLength.Value значение 35.f
107   Если (Aperture.Value <= 0.f)
109     Записывает в Aperture.Value значение 16.f
111   Если (FocusDistance.Value <= 0.f)
113     Записывает в FocusDistance.Value значение 1000.f
```

<a id="sym-105797"></a>

## ULensParametersCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/LensParametersCameraNode.cpp, строка 118 · function

```
FCameraNodeEvaluatorPtr ULensParametersCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 118–122

```
120 Объявляет — using namespace UE::Cameras;
121 Возвращает Builder.BuildEvaluator<FLensParametersCameraNodeEvaluator>()
```

<a id="sym-105798"></a>

## UE::Cameras::FOffsetCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/OffsetCameraNode.cpp, строка 20 · prototype

```
void UE::Cameras::FOffsetCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-105799"></a>

## UE::Cameras::FOffsetCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/OffsetCameraNode.cpp, строка 21 · prototype

```
void UE::Cameras::FOffsetCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105801)

<a id="sym-105800"></a>

## UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/OffsetCameraNode.cpp, строка 29 · function

```
UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR(FOffsetCameraNodeEvaluator)
```

Границы Ctags · строки 29–38

```
33 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::None)
35 Объявляет — const UOffsetCameraNode* OffsetNode = GetCameraNodeAs<UOffsetCameraNode>();
36 Вызывает TranslationReader.Initialize(OffsetNode->TranslationOffset)
37 Вызывает RotationReader.Initialize(OffsetNode->RotationOffset)
```

<a id="sym-105801"></a>

## UE::Cameras::FOffsetCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/OffsetCameraNode.cpp, строка 40 · function

```
void UE::Cameras::FOffsetCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 40–59

```
42 Объявляет — const FVector3d TranslationOffset = TranslationReader.Get(OutResult.VariableTable);
43 Объявляет — const FRotator3d RotationOffset = RotationReader.Get(OutResult.VariableTable);
45 Объявляет — const UOffsetCameraNode* OffsetNode = GetCameraNodeAs<UOffsetCameraNode>();
47 Объявляет — FTransform3d OutTransform;
48 Объявляет — const bool bSuccess = FCameraNodeSpaceMath::OffsetCameraNodeSpaceTransform( FCameraNodeSpaceParams(Params, OutResult), OutResult.CameraPose.GetTransform(), TranslationOffset, RotationOffset, OffsetNode->OffsetSpace, OutTransform);
55 Если (bSuccess)
57   Вызывает OutResult.CameraPose.SetTransform(OutTransform)
```

<a id="sym-105802"></a>

## UOffsetCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/OffsetCameraNode.cpp, строка 63 · function

```
FCameraNodeEvaluatorPtr UOffsetCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 63–67

```
65 Объявляет — using namespace UE::Cameras;
66 Возвращает Builder.BuildEvaluator<FOffsetCameraNodeEvaluator>()
```

<a id="sym-105803"></a>

## UOffsetCameraNode::GetEvaluatorAllocationInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/OffsetCameraNode.cpp, строка 69 · function

```
TTuple<int32,int32> UOffsetCameraNode::GetEvaluatorAllocationInfo()
```

AST · строки 69–73

```
71 Объявляет — using namespace UE::Cameras;
72 Возвращает { sizeof(FOffsetCameraNodeEvaluator), alignof(FOffsetCameraNodeEvaluator) }
```

<a id="sym-105804"></a>

## UE::Cameras::FOrthographicCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/OrthographicCameraMode.cpp, строка 22 · prototype

```
void UE::Cameras::FOrthographicCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-105805"></a>

## UE::Cameras::FOrthographicCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/OrthographicCameraMode.cpp, строка 23 · prototype

```
void UE::Cameras::FOrthographicCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105807)

<a id="sym-105806"></a>

## UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/OrthographicCameraMode.cpp, строка 31 · function

```
UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR(FOrthographicCameraNodeEvaluator)
```

Границы Ctags · строки 31–40

```
35 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::None)
37 Объявляет — const UOrthographicCameraNode* OrthographicNode = GetCameraNodeAs<UOrthographicCameraNode>();
38 Вызывает EnableOrthographicModeReader.Initialize(OrthographicNode->EnableOrthographicMode)
39 Вызывает OrthographicWidthReader.Initialize(OrthographicNode->OrthographicWidth)
```

<a id="sym-105807"></a>

## UE::Cameras::FOrthographicCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/OrthographicCameraMode.cpp, строка 42 · function

```
void UE::Cameras::FOrthographicCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 42–53

```
44 Объявляет — FCameraPose& OutPose = OutResult.CameraPose;
46 Если (EnableOrthographicModeReader.Get(OutResult.VariableTable))
48   Вызывает OutPose.SetProjectionMode(ECameraProjectionMode::Orthographic)
51 Объявляет — const float OrthographicWidth = OrthographicWidthReader.Get(OutResult.VariableTable);
52 Вызывает OutPose.SetOrthographicWidth(OrthographicWidth)
```

<a id="sym-105808"></a>

## UOrthographicCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/OrthographicCameraMode.cpp, строка 57 · function

```
FCameraNodeEvaluatorPtr UOrthographicCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 57–61

```
59 Объявляет — using namespace UE::Cameras;
60 Возвращает Builder.BuildEvaluator<FOrthographicCameraNodeEvaluator>()
```

<a id="sym-105809"></a>

## UE::Cameras::FPostProcessCameraNodeEvaluator::FPostProcessCameraNodeEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/PostProcessCameraNode.cpp, строка 19 · function

```
UE::Cameras::FPostProcessCameraNodeEvaluator::FPostProcessCameraNodeEvaluator()
```

Передаёт управление SetNodeEvaluatorFlags с аргументами ECameraNodeEvaluatorFlags::None. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::None)
```

<a id="sym-105810"></a>

## UE::Cameras::FPostProcessCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/PostProcessCameraNode.cpp, строка 27 · prototype

```
void UE::Cameras::FPostProcessCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-105811"></a>

## UE::Cameras::FPostProcessCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/PostProcessCameraNode.cpp, строка 28 · prototype

```
void UE::Cameras::FPostProcessCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105813)

<a id="sym-105812"></a>

## UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/PostProcessCameraNode.cpp, строка 35 · function

```
UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR(FPostProcessCameraNodeEvaluator)
```

Границы Ctags · строки 35–41

```
39 Объявляет — const UPostProcessCameraNode* PostProcessNode = GetCameraNodeAs<UPostProcessCameraNode>();
40 Вызывает PostProcessSettingsReader.Initialize(&PostProcessNode->PostProcessSettings, PostProcessNode->PostProcessSettingsDataID)
```

<a id="sym-105813"></a>

## UE::Cameras::FPostProcessCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/PostProcessCameraNode.cpp, строка 43 · function

```
void UE::Cameras::FPostProcessCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 43–49

```
45 Объявляет — FCameraPose& OutPose = OutResult.CameraPose;
47 Объявляет — const FPostProcessSettings& PostProcessSettings = PostProcessSettingsReader.GetRef(OutResult.ContextDataTable);
48 Вызывает OutResult.PostProcessSettings.OverrideChanged(PostProcessSettings)
```

<a id="sym-105814"></a>

## UPostProcessCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/PostProcessCameraNode.cpp, строка 53 · function

```
FCameraNodeEvaluatorPtr UPostProcessCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 53–57

```
55 Объявляет — using namespace UE::Cameras;
56 Возвращает Builder.BuildEvaluator<FPostProcessCameraNodeEvaluator>()
```

<a id="sym-105815"></a>

## UE::Cameras::FSetLocationCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/SetLocationCameraNode.cpp, строка 21 · prototype

```
void UE::Cameras::FSetLocationCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-105816"></a>

## UE::Cameras::FSetLocationCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/SetLocationCameraNode.cpp, строка 22 · prototype

```
void UE::Cameras::FSetLocationCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105818)

<a id="sym-105817"></a>

## UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/SetLocationCameraNode.cpp, строка 29 · function

```
UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR(FSetLocationCameraNodeEvaluator)
```

Границы Ctags · строки 29–37

```
33 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::None)
35 Объявляет — const USetLocationCameraNode* LocationNode = GetCameraNodeAs<USetLocationCameraNode>();
36 Вызывает LocationReader.Initialize(LocationNode->Location)
```

<a id="sym-105818"></a>

## UE::Cameras::FSetLocationCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/SetLocationCameraNode.cpp, строка 39 · function

```
void UE::Cameras::FSetLocationCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 39–82

```
41 Объявляет — const FVector3d NewLocation = LocationReader.Get(OutResult.VariableTable);
43 Объявляет — const USetLocationCameraNode* LocationNode = GetCameraNodeAs<USetLocationCameraNode>();
44 Выбор ветви — switch (LocationNode->OffsetSpace)
46   Ветка ECameraNodeSpace::CameraPose
47   Ветка default
49     Объявляет — FTransform3d Transform = OutResult.CameraPose.GetTransform();
50     Записывает в Transform значение FTransform3d(NewLocation) * Transform
51     Вызывает OutResult.CameraPose.SetTransform(Transform)
53     Выходит из ближайшего цикла или switch — break;
54   Ветка ECameraNodeSpace::OwningContext
55     Если (Params.EvaluationContext)
57       Объявляет — const FCameraNodeEvaluationResult& InitialResult = Params.EvaluationContext->GetInitialResult();
58       Объявляет — const FTransform3d ContextTransform = InitialResult.CameraPose.GetTransform();
60       Объявляет — const FVector3d WorldLocation = ContextTransform.TransformVector(NewLocation);
62       Объявляет — FTransform3d Transform = OutResult.CameraPose.GetTransform();
63       Вызывает Transform.SetLocation(WorldLocation)
64       Вызывает OutResult.CameraPose.SetTransform(Transform)
66     Иначе
68       Вызывает UE_LOGF(LogCameraSystem, Error, "SetLocationCameraNode: cannot offset in context space when there is " "no current context set.")
71       Завершает вызов без значения
73     Выходит из ближайшего цикла или switch — break;
74   Ветка ECameraNodeSpace::World
76     Объявляет — FTransform3d Transform = OutResult.CameraPose.GetTransform();
77     Вызывает Transform.SetLocation(NewLocation)
78     Вызывает OutResult.CameraPose.SetTransform(Transform)
80     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-105819"></a>

## USetLocationCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/SetLocationCameraNode.cpp, строка 86 · function

```
FCameraNodeEvaluatorPtr USetLocationCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 86–90

```
88 Объявляет — using namespace UE::Cameras;
89 Возвращает Builder.BuildEvaluator<FSetLocationCameraNodeEvaluator>()
```

<a id="sym-105820"></a>

## UE::Cameras::FSetRotationCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/SetRotationCameraNode.cpp, строка 21 · prototype

```
void UE::Cameras::FSetRotationCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-105821"></a>

## UE::Cameras::FSetRotationCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/SetRotationCameraNode.cpp, строка 22 · prototype

```
void UE::Cameras::FSetRotationCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105823)

<a id="sym-105822"></a>

## UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/SetRotationCameraNode.cpp, строка 29 · function

```
UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR(FSetRotationCameraNodeEvaluator)
```

Границы Ctags · строки 29–37

```
33 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::None)
35 Объявляет — const USetRotationCameraNode* RotationNode = GetCameraNodeAs<USetRotationCameraNode>();
36 Вызывает RotationReader.Initialize(RotationNode->Rotation)
```

<a id="sym-105823"></a>

## UE::Cameras::FSetRotationCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/SetRotationCameraNode.cpp, строка 39 · function

```
void UE::Cameras::FSetRotationCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 39–82

```
41 Объявляет — const FRotator3d NewRotation = RotationReader.Get(OutResult.VariableTable);
43 Объявляет — const USetRotationCameraNode* RotationNode = GetCameraNodeAs<USetRotationCameraNode>();
44 Выбор ветви — switch (RotationNode->OffsetSpace)
46   Ветка ECameraNodeSpace::CameraPose
47   Ветка default
49     Объявляет — FTransform3d Transform = OutResult.CameraPose.GetTransform();
50     Записывает в Transform значение FTransform3d(NewRotation) * Transform
51     Вызывает OutResult.CameraPose.SetTransform(Transform)
53     Выходит из ближайшего цикла или switch — break;
54   Ветка ECameraNodeSpace::OwningContext
55     Если (Params.EvaluationContext)
57       Объявляет — const FCameraNodeEvaluationResult& InitialResult = Params.EvaluationContext->GetInitialResult();
58       Объявляет — const FTransform3d ContextTransform = InitialResult.CameraPose.GetTransform();
60       Объявляет — const FQuat4d WorldRotation = ContextTransform.TransformRotation(NewRotation.Quaternion());
62       Объявляет — FTransform3d Transform = OutResult.CameraPose.GetTransform();
63       Вызывает Transform.SetRotation(WorldRotation)
64       Вызывает OutResult.CameraPose.SetTransform(Transform)
66     Иначе
68       Вызывает UE_LOGF(LogCameraSystem, Error, "SetRotationCameraNode: cannot offset in context space when there is " "no current context set.")
71       Завершает вызов без значения
73     Выходит из ближайшего цикла или switch — break;
74   Ветка ECameraNodeSpace::World
76     Объявляет — FTransform3d Transform = OutResult.CameraPose.GetTransform();
77     Вызывает Transform.SetRotation(NewRotation.Quaternion())
78     Вызывает OutResult.CameraPose.SetTransform(Transform)
80     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-105824"></a>

## USetRotationCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/SetRotationCameraNode.cpp, строка 86 · function

```
FCameraNodeEvaluatorPtr USetRotationCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 86–90

```
88 Объявляет — using namespace UE::Cameras;
89 Возвращает Builder.BuildEvaluator<FSetRotationCameraNodeEvaluator>()
```

<a id="sym-105825"></a>

## UE::Cameras::FSplineFieldOfViewCameraNodeEvaluator::~FSplineFieldOfViewCameraNodeEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/SplineFieldOfViewCameraNode.cpp, строка 27 · prototype

```
UE::Cameras::FSplineFieldOfViewCameraNodeEvaluator::~FSplineFieldOfViewCameraNodeEvaluator()
```

[Разбор связанной реализации](symbols-0106.md#sym-105830)

<a id="sym-105826"></a>

## UE::Cameras::FSplineFieldOfViewCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/SplineFieldOfViewCameraNode.cpp, строка 32 · prototype

```
void UE::Cameras::FSplineFieldOfViewCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-105827"></a>

## UE::Cameras::FSplineFieldOfViewCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/SplineFieldOfViewCameraNode.cpp, строка 33 · prototype

```
void UE::Cameras::FSplineFieldOfViewCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105832)

<a id="sym-105828"></a>

## UE::Cameras::FSplineFieldOfViewCameraNodeEvaluator::RebuildCurve

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/SplineFieldOfViewCameraNode.cpp, строка 37 · prototype

```
void UE::Cameras::FSplineFieldOfViewCameraNodeEvaluator::RebuildCurve()
```

[Разбор связанной реализации](symbols-0106.md#sym-105831)

<a id="sym-105829"></a>

## UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/SplineFieldOfViewCameraNode.cpp, строка 48 · function

```
UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR(FSplineFieldOfViewCameraNodeEvaluator)
```

Границы Ctags · строки 48–66

```
52 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::None)
54 Объявляет — const USplineFieldOfViewCameraNode* FieldOfViewNode = GetCameraNodeAs<USplineFieldOfViewCameraNode>();
55 Вызывает SplineInputReader.Initialize(FieldOfViewNode->SplineInput)
57 Вызывает RebuildCurve()
59 Ветка препроцессора — #if WITH_EDITOR
60   Объявляет — IGameplayCamerasModule& GameplayCamerasModule = IGameplayCamerasModule::Get();
61   Если (TSharedPtr<IGameplayCamerasLiveEditManager> LiveEditManager = GameplayCamerasModule.GetLiveEditManager())
63     Вызывает LiveEditManager->AddListener(GetCameraNode(), this)
```

<a id="sym-105830"></a>

## UE::Cameras::FSplineFieldOfViewCameraNodeEvaluator::~FSplineFieldOfViewCameraNodeEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/SplineFieldOfViewCameraNode.cpp, строка 68 · function

```
UE::Cameras::FSplineFieldOfViewCameraNodeEvaluator::~FSplineFieldOfViewCameraNodeEvaluator()
```

AST · строки 68–77

```
70 Ветка препроцессора — #if WITH_EDITOR
71   Объявляет — IGameplayCamerasModule& GameplayCamerasModule = IGameplayCamerasModule::Get();
72   Если (TSharedPtr<IGameplayCamerasLiveEditManager> LiveEditManager = GameplayCamerasModule.GetLiveEditManager())
74     Вызывает LiveEditManager->RemoveListener(this)
```

<a id="sym-105831"></a>

## UE::Cameras::FSplineFieldOfViewCameraNodeEvaluator::RebuildCurve

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/SplineFieldOfViewCameraNode.cpp, строка 79 · function

```
void UE::Cameras::FSplineFieldOfViewCameraNodeEvaluator::RebuildCurve()
```

AST · строки 79–86

```
81 Объявляет — const USplineFieldOfViewCameraNode* FieldOfViewNode = GetCameraNodeAs<USplineFieldOfViewCameraNode>();
83 Записывает в bHasAnyValues значение FieldOfViewNode->FieldOfViewSpline.HasAnyData()
85 Вызывает FieldOfViewNode->FieldOfViewSpline.Curve.CompressCurve(FieldOfViewSpline)
```

<a id="sym-105832"></a>

## UE::Cameras::FSplineFieldOfViewCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/SplineFieldOfViewCameraNode.cpp, строка 88 · function

```
void UE::Cameras::FSplineFieldOfViewCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 88–97

```
90 Если (bHasAnyValues)
92   Объявляет — const float SplineInput = SplineInputReader.Get(OutResult.VariableTable);
93   Объявляет — const float FieldOfView = FieldOfViewSpline.Eval(SplineInput);
94   Вызывает OutResult.CameraPose.SetFieldOfView(FieldOfView)
95   Вызывает OutResult.CameraPose.SetFocalLength(-1)
```

<a id="sym-105833"></a>

## USplineFieldOfViewCameraNode::USplineFieldOfViewCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/SplineFieldOfViewCameraNode.cpp, строка 101 · function

```
USplineFieldOfViewCameraNode::USplineFieldOfViewCameraNode(const FObjectInitializer & ObjectInit)
```

AST · строки 101–104

```
102 Инициализирует — : Super(ObjectInit)
103 Пустое тело функции.
```

<a id="sym-105834"></a>

## USplineFieldOfViewCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/SplineFieldOfViewCameraNode.cpp, строка 106 · function

```
FCameraNodeEvaluatorPtr USplineFieldOfViewCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 106–110

```
108 Объявляет — using namespace UE::Cameras;
109 Возвращает Builder.BuildEvaluator<FSplineFieldOfViewCameraNodeEvaluator>()
```

<a id="sym-105835"></a>

## UE::Cameras::FSplineOffsetCameraNodeEvaluator::~FSplineOffsetCameraNodeEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/SplineOffsetCameraNode.cpp, строка 26 · prototype

```
UE::Cameras::FSplineOffsetCameraNodeEvaluator::~FSplineOffsetCameraNodeEvaluator()
```

[Разбор связанной реализации](symbols-0106.md#sym-105841)

<a id="sym-105836"></a>

## UE::Cameras::FSplineOffsetCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/SplineOffsetCameraNode.cpp, строка 31 · prototype

```
void UE::Cameras::FSplineOffsetCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-105837"></a>

## UE::Cameras::FSplineOffsetCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/SplineOffsetCameraNode.cpp, строка 32 · prototype

```
void UE::Cameras::FSplineOffsetCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105843)

<a id="sym-105838"></a>

## UE::Cameras::FSplineOffsetCameraNodeEvaluator::OnPostEditChangeProperty

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/SplineOffsetCameraNode.cpp, строка 35 · prototype

```
void UE::Cameras::FSplineOffsetCameraNodeEvaluator::OnPostEditChangeProperty(const UCameraNode * InCameraNode,const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0106.md#sym-105844)

<a id="sym-105839"></a>

## UE::Cameras::FSplineOffsetCameraNodeEvaluator::RebuildCurves

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/SplineOffsetCameraNode.cpp, строка 40 · prototype

```
void UE::Cameras::FSplineOffsetCameraNodeEvaluator::RebuildCurves()
```

[Разбор связанной реализации](symbols-0106.md#sym-105842)

<a id="sym-105840"></a>

## UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/SplineOffsetCameraNode.cpp, строка 53 · function

```
UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR(FSplineOffsetCameraNodeEvaluator)
```

Границы Ctags · строки 53–71

```
57 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::None)
59 Объявляет — const USplineOffsetCameraNode* SplineOffsetNode = GetCameraNodeAs<USplineOffsetCameraNode>();
60 Вызывает SplineInputReader.Initialize(SplineOffsetNode->SplineInput)
62 Вызывает RebuildCurves()
64 Ветка препроцессора — #if WITH_EDITOR
65   Объявляет — IGameplayCamerasModule& GameplayCamerasModule = IGameplayCamerasModule::Get();
66   Если (TSharedPtr<IGameplayCamerasLiveEditManager> LiveEditManager = GameplayCamerasModule.GetLiveEditManager())
68     Вызывает LiveEditManager->AddListener(GetCameraNode(), this)
```

<a id="sym-105841"></a>

## UE::Cameras::FSplineOffsetCameraNodeEvaluator::~FSplineOffsetCameraNodeEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/SplineOffsetCameraNode.cpp, строка 73 · function

```
UE::Cameras::FSplineOffsetCameraNodeEvaluator::~FSplineOffsetCameraNodeEvaluator()
```

AST · строки 73–82

```
75 Ветка препроцессора — #if WITH_EDITOR
76   Объявляет — IGameplayCamerasModule& GameplayCamerasModule = IGameplayCamerasModule::Get();
77   Если (TSharedPtr<IGameplayCamerasLiveEditManager> LiveEditManager = GameplayCamerasModule.GetLiveEditManager())
79     Вызывает LiveEditManager->RemoveListener(this)
```

<a id="sym-105842"></a>

## UE::Cameras::FSplineOffsetCameraNodeEvaluator::RebuildCurves

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/SplineOffsetCameraNode.cpp, строка 84 · function

```
void UE::Cameras::FSplineOffsetCameraNodeEvaluator::RebuildCurves()
```

AST · строки 84–98

```
86 Объявляет — const USplineOffsetCameraNode* SplineOffsetNode = GetCameraNodeAs<USplineOffsetCameraNode>();
88 Записывает в bHasAnyLocationOffset значение SplineOffsetNode->TranslationOffsetSpline.HasAnyData()
89 Записывает в bHasAnyRotationOffset значение SplineOffsetNode->RotationOffsetSpline.HasAnyData()
91 Вызывает SplineOffsetNode->TranslationOffsetSpline.Curves[0].CompressCurve(LocationOffsetSpline[0])
92 Вызывает SplineOffsetNode->TranslationOffsetSpline.Curves[1].CompressCurve(LocationOffsetSpline[1])
93 Вызывает SplineOffsetNode->TranslationOffsetSpline.Curves[2].CompressCurve(LocationOffsetSpline[2])
95 Вызывает SplineOffsetNode->RotationOffsetSpline.Curves[0].CompressCurve(RotationOffsetSpline[0])
96 Вызывает SplineOffsetNode->RotationOffsetSpline.Curves[1].CompressCurve(RotationOffsetSpline[1])
97 Вызывает SplineOffsetNode->RotationOffsetSpline.Curves[2].CompressCurve(RotationOffsetSpline[2])
```

<a id="sym-105843"></a>

## UE::Cameras::FSplineOffsetCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/SplineOffsetCameraNode.cpp, строка 100 · function

```
void UE::Cameras::FSplineOffsetCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 100–134

```
102 Объявляет — const float SplineInput = SplineInputReader.Get(OutResult.VariableTable);
104 Объявляет — const FVector3d TranslationOffset = bHasAnyLocationOffset ? FVector3d( LocationOffsetSpline[0].Eval(SplineInput), LocationOffsetSpline[1].Eval(SplineInput), LocationOffsetSpline[2].Eval(SplineInput)) : FVector3d::ZeroVector;
112 Объявляет — const FRotator3d RotationOffset = bHasAnyRotationOffset ? FRotator3d( RotationOffsetSpline[0].Eval(SplineInput), RotationOffsetSpline[1].Eval(SplineInput), RotationOffsetSpline[2].Eval(SplineInput)) : FRotator3d::ZeroRotator;
120 Объявляет — const USplineOffsetCameraNode* OffsetNode = GetCameraNodeAs<USplineOffsetCameraNode>();
122 Объявляет — FTransform3d OutTransform;
123 Объявляет — const bool bSuccess = FCameraNodeSpaceMath::OffsetCameraNodeSpaceTransform( FCameraNodeSpaceParams(Params, OutResult), OutResult.CameraPose.GetTransform(), TranslationOffset, RotationOffset, OffsetNode->OffsetSpace, OutTransform);
130 Если (bSuccess)
132   Вызывает OutResult.CameraPose.SetTransform(OutTransform)
```

<a id="sym-105844"></a>

## UE::Cameras::FSplineOffsetCameraNodeEvaluator::OnPostEditChangeProperty

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/SplineOffsetCameraNode.cpp, строка 138 · function

```
void UE::Cameras::FSplineOffsetCameraNodeEvaluator::OnPostEditChangeProperty(const UCameraNode * InCameraNode,const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 138–146

```
140 Объявляет — const FName PropertyName = PropertyChangedEvent.GetMemberPropertyName();
141 Если (PropertyName == GET_MEMBER_NAME_CHECKED(USplineOffsetCameraNode, TranslationOffsetSpline) || PropertyName == GET_MEMBER_NAME_CHECKED(USplineOffsetCameraNode, RotationOffsetSpline))
144   Вызывает RebuildCurves()
```

<a id="sym-105845"></a>

## USplineOffsetCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/SplineOffsetCameraNode.cpp, строка 152 · function

```
FCameraNodeEvaluatorPtr USplineOffsetCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 152–156

```
154 Объявляет — using namespace UE::Cameras;
155 Возвращает Builder.BuildEvaluator<FSplineOffsetCameraNodeEvaluator>()
```

<a id="sym-105846"></a>

## UE::Cameras::FSplineOrbitCameraNodeEvaluator::~FSplineOrbitCameraNodeEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/SplineOrbitCameraNode.cpp, строка 46 · prototype

```
UE::Cameras::FSplineOrbitCameraNodeEvaluator::~FSplineOrbitCameraNodeEvaluator()
```

Реализация для этой записи пока не установлена.

<a id="sym-105847"></a>

## UE::Cameras::FSplineOrbitCameraNodeEvaluator::OnBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/SplineOrbitCameraNode.cpp, строка 51 · prototype

```
void UE::Cameras::FSplineOrbitCameraNodeEvaluator::OnBuild(const FCameraNodeEvaluatorBuildParams & Params)
```

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-105848"></a>

## UE::Cameras::FSplineOrbitCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/SplineOrbitCameraNode.cpp, строка 52 · prototype

```
void UE::Cameras::FSplineOrbitCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-105849"></a>

## UE::Cameras::FSplineOrbitCameraNodeEvaluator::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/SplineOrbitCameraNode.cpp, строка 53 · prototype

```
FCameraNodeEvaluatorChildrenView UE::Cameras::FSplineOrbitCameraNodeEvaluator::OnGetChildren()
```

Реализация для этой записи пока не установлена.

<a id="sym-105850"></a>

## UE::Cameras::FSplineOrbitCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/SplineOrbitCameraNode.cpp, строка 54 · prototype

```
void UE::Cameras::FSplineOrbitCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-105851"></a>

## UE::Cameras::FSplineOrbitCameraNodeEvaluator::OnPostEditChangeProperty

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/SplineOrbitCameraNode.cpp, строка 57 · prototype

```
void UE::Cameras::FSplineOrbitCameraNodeEvaluator::OnPostEditChangeProperty(const UCameraNode * InCameraNode,const FPropertyChangedEvent & PropertyChangedEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-105852"></a>

## UE::Cameras::FSplineOrbitCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/SplineOrbitCameraNode.cpp, строка 61 · prototype

```
void UE::Cameras::FSplineOrbitCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

Реализация для этой записи пока не установлена.

<a id="sym-105853"></a>

## UE::Cameras::FSplineOrbitCameraNodeEvaluator::RebuildCurves

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/SplineOrbitCameraNode.cpp, строка 66 · prototype

```
void UE::Cameras::FSplineOrbitCameraNodeEvaluator::RebuildCurves()
```

Реализация для этой записи пока не установлена.

<a id="sym-105854"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/SplineOrbitCameraNode.cpp, строка 93 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(FVector2d,OrbitYawPitch)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105855"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/SplineOrbitCameraNode.cpp, строка 94 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(FTransform3d,PivotTransform)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105856"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/SplineOrbitCameraNode.cpp, строка 95 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(FVector3d,LocationOffset)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105857"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/SplineOrbitCameraNode.cpp, строка 96 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(FVector3d,WorldTargetOffset)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105858"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/SplineOrbitCameraNode.cpp, строка 97 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(FRotator3d,RotationOffset)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105859"></a>

## UE::Cameras::FTargetRayCastCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/TargetRayCastCameraNode.cpp, строка 36 · prototype

```
void UE::Cameras::FTargetRayCastCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-105860"></a>

## UE::Cameras::FTargetRayCastCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/TargetRayCastCameraNode.cpp, строка 37 · prototype

```
void UE::Cameras::FTargetRayCastCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105868)

<a id="sym-105861"></a>

## UE::Cameras::FTargetRayCastCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/TargetRayCastCameraNode.cpp, строка 39 · prototype

```
void UE::Cameras::FTargetRayCastCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

[Разбор связанной реализации](symbols-0106.md#sym-105870)

<a id="sym-105862"></a>

## UE::Cameras::FTargetRayCastCameraNodeEvaluator::RunLineTrace

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/TargetRayCastCameraNode.cpp, строка 44 · prototype

```
void UE::Cameras::FTargetRayCastCameraNodeEvaluator::RunLineTrace(UWorld * World,APlayerController * PlayerController,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105869)

<a id="sym-105863"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/TargetRayCastCameraNode.cpp, строка 62 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(FVector3d,HitResultLocation)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105864"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/TargetRayCastCameraNode.cpp, строка 63 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(double,HitResultDistance)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105865"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/TargetRayCastCameraNode.cpp, строка 64 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(FString,HitResultName)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105866"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/TargetRayCastCameraNode.cpp, строка 65 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(bool,bGotHitResult)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105867"></a>

## UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK_WITH_FIELDS

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/TargetRayCastCameraNode.cpp, строка 68 · function

```
UE_DECLARE_CAMERA_DEBUG_BLOCK_END () UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK_WITH_FIELDS(FTargetRayCastCameraDebugBlock)
```

Границы Ctags · строки 68–76

```
72 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::None)
74 Объявляет — const UTargetRayCastCameraNode* RayCastNode = GetCameraNodeAs<UTargetRayCastCameraNode>();
75 Вызывает AutoFocusReader.Initialize(RayCastNode->AutoFocus)
```

<a id="sym-105868"></a>

## UE::Cameras::FTargetRayCastCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/TargetRayCastCameraNode.cpp, строка 78 · function

```
void UE::Cameras::FTargetRayCastCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 78–100

```
80 Если (!ensure(Params.EvaluationContext))
82   Завершает вызов без значения
85 Если (Params.EvaluationType != ECameraNodeEvaluationType::Standard)
88   Вызывает OutResult.CameraPose.SetTargetDistance(LastHitResultDistance)
89   Завершает вызов без значения
92 Объявляет — UWorld* World = Params.EvaluationContext->GetWorld();
93 Если (!ensure(World))
95   Завершает вызов без значения
98 Объявляет — APlayerController* PlayerController = Params.EvaluationContext->GetPlayerController();
99 Вызывает RunLineTrace(World, PlayerController, OutResult)
```

<a id="sym-105869"></a>

## UE::Cameras::FTargetRayCastCameraNodeEvaluator::RunLineTrace

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/TargetRayCastCameraNode.cpp, строка 102 · function

```
void UE::Cameras::FTargetRayCastCameraNodeEvaluator::RunLineTrace(UWorld * World,APlayerController * PlayerController,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 102–153

```
104 Объявляет — static FName LineTraceTag(TEXT("TargetRayCast"));
105 Объявляет — static FName LineTraceOwnerTag(TEXT("TargetRayCastCameraNode"));
107 Объявляет — APawn* Pawn = PlayerController ? PlayerController->GetPawn().Get() : nullptr;
109 Объявляет — FCameraPose& CameraPose = OutResult.CameraPose;
110 Объявляет — const FVector3d RayStart = CameraPose.GetLocation();
111 Объявляет — const FVector3d RayEnd = RayStart + CameraPose.GetAimDir() * GTargetRayCastLength;
113 Объявляет — const UTargetRayCastCameraNode* RayCastNode = GetCameraNodeAs<UTargetRayCastCameraNode>();
114 Объявляет — ECollisionChannel TraceChannel = RayCastNode->TraceChannel;
116 Объявляет — FHitResult HitResult;
119 Объявляет — FCollisionQueryParams QueryParams(SCENE_QUERY_STAT(TargetLineTrace), false, Pawn);
120 Записывает в QueryParams.TraceTag значение LineTraceTag
121 Записывает в QueryParams.OwnerTag значение LineTraceOwnerTag
123 Объявляет — const bool bGotHit = World->LineTraceSingleByChannel( HitResult, RayStart, RayEnd, TraceChannel, QueryParams);
129 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
130   Записывает в bGotLastHitResult значение bGotHit
133 Если (bGotHit)
135   Объявляет — const double TargetDistance = (HitResult.ImpactPoint - RayStart).Length();
136   Вызывает CameraPose.SetTargetDistance(TargetDistance)
137   Записывает в LastHitResultDistance значение TargetDistance
139   Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
140     Записывает в LastHitResultLocation значение HitResult.ImpactPoint
141     Записывает в LastHitResultName значение GetNameSafe(HitResult.GetActor())
144 Иначе
146   Вызывает CameraPose.SetTargetDistance(GTargetRayCastLength)
149 Если (AutoFocusReader.Get(OutResult.VariableTable))
151   Вызывает CameraPose.SetFocusDistance(CameraPose.GetTargetDistance())
```

<a id="sym-105870"></a>

## UE::Cameras::FTargetRayCastCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/TargetRayCastCameraNode.cpp, строка 157 · function

```
void UE::Cameras::FTargetRayCastCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

AST · строки 157–164

```
159 Объявляет — FTargetRayCastCameraDebugBlock& DebugBlock = Builder.AttachDebugBlock<FTargetRayCastCameraDebugBlock>();
160 Записывает в DebugBlock.HitResultLocation значение LastHitResultLocation
161 Записывает в DebugBlock.HitResultDistance значение LastHitResultDistance
162 Записывает в DebugBlock.HitResultName значение LastHitResultName
163 Записывает в DebugBlock.bGotHitResult значение bGotLastHitResult
```

<a id="sym-105871"></a>

## UE::Cameras::FTargetRayCastCameraDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/TargetRayCastCameraNode.cpp, строка 166 · function

```
void UE::Cameras::FTargetRayCastCameraDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 166–178

```
168 Если (bGotHitResult)
170   Вызывает Renderer.AddText(TEXT("hit '%s', distance %.3f"), *HitResultName, HitResultDistance)
172 Иначе
174   Вызывает Renderer.AddText(TEXT("no hit"))
177 Вызывает Renderer.DrawSphere(HitResultLocation, 1.f, 8, FLinearColor::Blue, 1.f)
```

<a id="sym-105872"></a>

## UTargetRayCastCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Common/TargetRayCastCameraNode.cpp, строка 184 · function

```
FCameraNodeEvaluatorPtr UTargetRayCastCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 184–188

```
186 Объявляет — using namespace UE::Cameras;
187 Возвращает Builder.BuildEvaluator<FTargetRayCastCameraNodeEvaluator>()
```

<a id="sym-105873"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/BaseFramingCameraNode.cpp, строка 63 · prototype

```
,FBaseFramingCameraDebugBlock UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(FBaseFramingCameraNodeEvaluator::FState,State)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105874"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/BaseFramingCameraNode.cpp, строка 64 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(FBaseFramingCameraNodeEvaluator::FDesired,Desired)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105875"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/BaseFramingCameraNode.cpp, строка 65 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(FBaseFramingCameraNodeEvaluator::FWorldTargetInfos,WorldTargets)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105876"></a>

## UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK_WITH_FIELDS

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/BaseFramingCameraNode.cpp, строка 68 · function

```
UE_DECLARE_CAMERA_DEBUG_BLOCK_END () UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK_WITH_FIELDS(FBaseFramingCameraDebugBlock)
```

Границы Ctags · строки 68–98

```
74 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::None)
76 Объявляет — const UBaseFramingCameraNode* BaseFramingNode = GetCameraNodeAs<UBaseFramingCameraNode>();
78 Вызывает Readers.TargetInfos.Initialize(BaseFramingNode->TargetInfos, BaseFramingNode->TargetInfosDataID)
80 Вызывает Readers.IdealFramingLocation.Initialize(BaseFramingNode->IdealFramingLocation)
81 Вызывает Readers.InitializeWithIdealFraming.Initialize(BaseFramingNode->InitializeWithIdealFraming)
82 Вызывает Readers.SetTargetDistance.Initialize(BaseFramingNode->SetTargetDistance)
84 Вызывает Readers.ReframeDampingFactor.Initialize(BaseFramingNode->ReframeDampingFactor)
85 Вызывает Readers.LowReframeDampingFactor.Initialize(BaseFramingNode->LowReframeDampingFactor)
86 Вызывает Readers.ReengageTime.Initialize(BaseFramingNode->ReengageTime)
87 Вызывает Readers.DisengageTime.Initialize(BaseFramingNode->DisengageTime)
88 Вызывает Readers.TargetMovementAnticipationTime.Initialize(BaseFramingNode->TargetMovementAnticipationTime)
90 Вызывает Readers.DeadZone.Initialize(BaseFramingNode->DeadZone)
91 Вызывает Readers.SoftZone.Initialize(BaseFramingNode->SoftZone)
93 Вызывает ScreenTargetHistory.History.Reserve(GFramingNumTargetMovementSamples)
95 Объявляет — TArray<FCameraActorComputedTargetInfo> AcquiredTargetInfos;
96 Объявляет — const bool bAcquireSuccess = AcquireTargetInfo(Params.EvaluationContext, OutResult, AcquiredTargetInfos);
97 Записывает в WorldTargets.TargetInfos значение AcquiredTargetInfos
```

<a id="sym-105877"></a>

## UE::Cameras::FBaseFramingCameraNodeEvaluator::GetInitialDesiredWorldTarget

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/BaseFramingCameraNode.cpp, строка 100 · function

```
TOptional<FVector3d> UE::Cameras::FBaseFramingCameraNodeEvaluator::GetInitialDesiredWorldTarget(const FCameraNodeEvaluationParams & Params,const FCameraNodeEvaluationResult & OutResult)
```

AST · строки 100–114

```
102 Если (Params.bIsFirstFrame && Readers.InitializeWithIdealFraming.Get(OutResult.VariableTable) && !WorldTargets.TargetInfos.IsEmpty())
106   Объявляет — FVector3d ApproximatedWorldTarget(EForceInit::ForceInitToZero);
107   Перебор — for (const FCameraActorComputedTargetInfo& TargetInfo : WorldTargets.TargetInfos)
109     Обновляет ApproximatedWorldTarget операцией += с TargetInfo.Transform.GetLocation() * TargetInfo.NormalizedWeight
111   Возвращает ApproximatedWorldTarget
113 Возвращает TOptional<FVector3d>()
```

<a id="sym-105878"></a>

## UE::Cameras::FBaseFramingCameraNodeEvaluator::UpdateFramingState

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/BaseFramingCameraNode.cpp, строка 116 · function

```
void UE::Cameras::FBaseFramingCameraNodeEvaluator::UpdateFramingState(const FCameraNodeEvaluationParams & Params,const FCameraNodeEvaluationResult & OutResult,const FTransform3d & LastFraming)
```

AST · строки 116–126

```
118 Объявляет — TArray<FCameraActorComputedTargetInfo> AcquiredTargetInfos;
119 Объявляет — const bool bAcquireSuccess = AcquireTargetInfo(Params.EvaluationContext, OutResult, AcquiredTargetInfos);
120 Записывает в WorldTargets.TargetInfos значение AcquiredTargetInfos
121 Если (bAcquireSuccess && AcquiredTargetInfos.Num() > 0)
123   Вызывает ComputeCurrentState(Params, OutResult, LastFraming)
124   Вызывает ComputeDesiredState(Params, OutResult)
```

<a id="sym-105879"></a>

## UE::Cameras::FBaseFramingCameraNodeEvaluator::EndFramingUpdate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/BaseFramingCameraNode.cpp, строка 128 · function

```
void UE::Cameras::FBaseFramingCameraNodeEvaluator::EndFramingUpdate(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 128–136

```
130 Если (Readers.SetTargetDistance.Get(OutResult.VariableTable))
132   Объявляет — FCameraPose& OutCameraPose = OutResult.CameraPose;
133   Объявляет — const double TargetDistance = FVector3d::Distance(State.WorldTarget, OutCameraPose.GetLocation());
134   Вызывает OutCameraPose.SetTargetDistance(TargetDistance)
```

<a id="sym-105880"></a>

## UE::Cameras::FBaseFramingCameraNodeEvaluator::AcquireTargetInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/BaseFramingCameraNode.cpp, строка 138 · function

```
bool UE::Cameras::FBaseFramingCameraNodeEvaluator::AcquireTargetInfo(TSharedPtr<const FCameraEvaluationContext> EvaluationContext,const FCameraNodeEvaluationResult & InResult,TArray<FCameraActorComputedTargetInfo> & OutInfos)
```

AST · строки 138–177

```
140 Объявляет — const UBaseFramingCameraNode* FramingNode = GetCameraNodeAs<UBaseFramingCameraNode>();
141 Если (FramingNode->TargetLocation.IsValid())
143   Объявляет — const FVector3d* TargetLocation = FramingNode->TargetLocation.GetValue(InResult.VariableTable);
144   Если (TargetLocation)
146     Объявляет — FCameraActorComputedTargetInfo OutInfo;
147     Записывает в OutInfo.Transform значение FTransform3d(*TargetLocation)
148     Записывает в OutInfo.LocalBounds значение FBoxSphereBounds3d(EForceInit::ForceInit)
149     Вызывает OutInfos.Add(OutInfo)
150     Возвращает true
153 Иначе
153   Если (FramingNode->TargetInfos.Num() > 0 || FramingNode->TargetInfosDataID.IsValid())
155     Если (Readers.TargetInfos.ComputeTargetInfos(InResult.ContextDataTable, OutInfos))
157       Возвращает true
160   Иначе
160     Если (APlayerController* PlayerController = EvaluationContext->GetPlayerController())
162       Если (APawn* Pawn = PlayerController->GetPawn())
164         Объявляет — FCameraActorComputedTargetInfo OutInfo;
165         Записывает в OutInfo.Transform значение FTransform3d(Pawn->GetActorLocation())
166         Записывает в OutInfo.LocalBounds значение FBoxSphereBounds3d(EForceInit::ForceInit)
167         Если (USceneComponent* RootComponent = Pawn->GetRootComponent())
169           Записывает в OutInfo.LocalBounds значение RootComponent->Bounds
171         Вызывает OutInfos.Add(OutInfo)
172         Возвращает true
176 Возвращает false
```

<a id="sym-105881"></a>

## UE::Cameras::FBaseFramingCameraNodeEvaluator::ComputeCurrentState

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/BaseFramingCameraNode.cpp, строка 179 · function

```
void UE::Cameras::FBaseFramingCameraNodeEvaluator::ComputeCurrentState(const FCameraNodeEvaluationParams & Params,const FCameraNodeEvaluationResult & OutResult,const FTransform3d & LastFraming)
```

AST · строки 179–360

```
182 Записывает в State.IdealTarget значение Readers.IdealFramingLocation.Get(OutResult.VariableTable)
185 Записывает в State.ReframeDampingFactor значение Readers.ReframeDampingFactor.Get(OutResult.VariableTable)
186 Записывает в State.LowReframeDampingFactor значение Readers.LowReframeDampingFactor.Get(OutResult.VariableTable)
187 Записывает в State.ReengageTime значение Readers.ReengageTime.Get(OutResult.VariableTable)
188 Записывает в State.DisengageTime значение Readers.DisengageTime.Get(OutResult.VariableTable)
189 Записывает в State.TargetMovementAnticipationTime значение Readers.TargetMovementAnticipationTime.Get(OutResult.VariableTable)
192 Объявляет — const FCameraFramingZone DeadZone = Readers.DeadZone.Get(OutResult.VariableTable);
193 Объявляет — const FCameraFramingZone SoftZone = Readers.SoftZone.Get(OutResult.VariableTable);
196 Записывает в State.DeadZone значение FFramingZone::FromRelativeMargins(State.IdealTarget, DeadZone)
197 Записывает в State.SoftZone значение FFramingZone::FromScreenMargins(SoftZone)
201 Вызывает State.DeadZone.ClampBounds(State.IdealTarget)
202 Вызывает State.SoftZone.ClampBounds(State.DeadZone)
206 Объявляет — FCameraPose TempPose(OutResult.CameraPose);
207 Вызывает TempPose.SetTransform(LastFraming)
208 Объявляет — const FMatrix TempPoseViewProjectionMatrix = FCameraPoseMath::BuildViewProjectionMatrix(TempPose, Params.EvaluationContext);
211 Объявляет — FVector2d NewScreenTarget;
212 Объявляет — FVector3d OldWorldTarget = State.WorldTarget;
213 Вызывает ComputeFinalTargetInfo(TempPose, TempPoseViewProjectionMatrix, State.WorldTarget, NewScreenTarget, State.ScreenTargetBounds)
216 Записывает в State.ScreenTarget значение ComputeAnticipatedScreenTarget(Params.DeltaTime, State.ScreenTarget, NewScreenTarget)
219 Записывает в State.TargetScreenSpaceSpeed значение ComputeScreenTargetSpeed(Params.DeltaTime, TempPoseViewProjectionMatrix, OldWorldTarget, State.WorldTarget)
223 Записывает в State.EffectiveDeadZone значение ComputeEffectiveDeadZone()
225 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
226   Записывает в State.DebugDeadZoneEdgePoint значение State.ScreenTarget
227   Записывает в State.DebugHardZoneEdgePoint значение State.ScreenTarget
231 Если (State.LowReframeDampingFactor <= 0)
234   Вызывает State.ReframeDamper.SetW0(State.ReframeDampingFactor)
235   Записывает в State.ReframeDampingFactorAlpha значение 1.f
237 Иначе
242   Объявляет — const FVector2d IdealToCurrent(State.ScreenTarget - State.IdealTarget);
243   Объявляет — const double IdealToCurrentDistance = IdealToCurrent.Length();
244   Если (IdealToCurrentDistance > 0.0)
246     Объявляет — const FVector2d IdealToCurrentNormalized = (IdealToCurrent / IdealToCurrentDistance);
247     Объявляет — const FVector2d DeadEdgePoint = State.DeadZone.ComputeClosestIntersection(State.IdealTarget, IdealToCurrentNormalized, true);
248     Объявляет — const FVector2d HardEdgePoint = State.SoftZone.ComputeClosestIntersection(State.IdealTarget, IdealToCurrentNormalized, true);
250     Объявляет — const double DeadToCurrent = FVector2d::Distance(DeadEdgePoint, State.ScreenTarget);
251     Объявляет — const double DeadToHardEdge = FVector2d::Distance(DeadEdgePoint, HardEdgePoint);
253     Объявляет — const double Alpha = FMath::Clamp(DeadToCurrent / DeadToHardEdge, 0.0, 1.0);
254     Записывает в State.ReframeDampingFactorAlpha значение Alpha
256     Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
257       Записывает в State.DebugDeadZoneEdgePoint значение DeadEdgePoint
258       Записывает в State.DebugHardZoneEdgePoint значение HardEdgePoint
261   Иначе
263     Записывает в State.ReframeDampingFactorAlpha значение 0.f
267 Объявляет — const bool bIsInSoftZone = State.SoftZone.Contains(State.ScreenTarget);
268 Объявляет — const bool bIsInDeadZone = State.EffectiveDeadZone.Contains(State.ScreenTarget);
269 Объявляет — const bool bTargetStillMoving = (State.TargetScreenSpaceSpeed > GFramingTargetRestEpsilon);
270 Если (!bIsInSoftZone)
274   Записывает в State.TargetFramingState значение ETargetFramingState::InHardZone
275   Записывает в State.ToggleEngageTimeLeft значение 0.f
276   Записывает в State.ToggleEngageAlpha значение 1.f
277   Записывает в State.bIsReframingTarget значение true
279 Иначе
279   Если (!bIsInDeadZone || bTargetStillMoving)
283     Объявляет — const bool bWasInDeadZone = (State.TargetFramingState == ETargetFramingState::InDeadZone);
284     Записывает в State.TargetFramingState значение ETargetFramingState::InSoftZone
288     Если (bWasInDeadZone)
290       Если (State.ToggleEngageTimeLeft > 0 && State.DisengageTime > 0.0)
294         Объявляет — const float PreviousAlpha = State.ToggleEngageAlpha;
295         Объявляет — const float TimeRatioLeft = FMath::Clamp(State.ToggleEngageTimeLeft / State.DisengageTime, 0.f, 1.f);
296         Записывает в State.ToggleEngageTimeLeft значение (1.f - TimeRatioLeft) * State.ReengageTime
297         Вызывает ensure(FMath::IsNearlyEqual(PreviousAlpha, 1.0f - State.ToggleEngageTimeLeft / State.ReengageTime, 1.e-4f))
299       Иначе
301         Записывает в State.ToggleEngageTimeLeft значение State.ReengageTime
307     Если (State.ToggleEngageTimeLeft > 0.0)
309       Записывает в State.ToggleEngageTimeLeft значение FMath::Max(0, State.ToggleEngageTimeLeft - Params.DeltaTime)
310       Записывает в State.ToggleEngageAlpha значение 1.0f - FMath::Clamp(State.ToggleEngageTimeLeft / State.ReengageTime, 0.f, 1.f)
312     Иначе
314       Записывает в State.ToggleEngageAlpha значение 1.f
318     Записывает в State.bIsReframingTarget значение true
320   Иначе
323     Объявляет — const bool bWasInSoftZone = (State.TargetFramingState == ETargetFramingState::InSoftZone);
324     Записывает в State.TargetFramingState значение ETargetFramingState::InDeadZone
328     Если (bWasInSoftZone)
330       Если (State.ToggleEngageTimeLeft > 0 && State.ReengageTime > 0.0)
334         Объявляет — const float PreviousAlpha = State.ToggleEngageAlpha;
335         Объявляет — const float TimeRatioLeft = FMath::Clamp(State.ToggleEngageTimeLeft / State.ReengageTime, 0.f, 1.f);
336         Записывает в State.ToggleEngageTimeLeft значение (1.f - TimeRatioLeft) * State.DisengageTime
337         Вызывает ensure(FMath::IsNearlyEqual(PreviousAlpha, State.ToggleEngageTimeLeft / State.DisengageTime, 1.e-4f))
339       Иначе
341         Записывает в State.ToggleEngageTimeLeft значение State.DisengageTime
347     Если (State.ToggleEngageTimeLeft > 0.0)
349       Записывает в State.ToggleEngageTimeLeft значение FMath::Max(0, State.ToggleEngageTimeLeft - Params.DeltaTime)
350       Записывает в State.ToggleEngageAlpha значение FMath::Clamp(State.ToggleEngageTimeLeft / State.DisengageTime, 0.f, 1.f)
352     Иначе
354       Записывает в State.ToggleEngageAlpha значение 0.f
358     Записывает в State.bIsReframingTarget значение (State.ToggleEngageAlpha > 0)
```

<a id="sym-105882"></a>

## UE::Cameras::FBaseFramingCameraNodeEvaluator::ComputeFinalTargetInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/BaseFramingCameraNode.cpp, строка 362 · function

```
bool UE::Cameras::FBaseFramingCameraNodeEvaluator::ComputeFinalTargetInfo(const FCameraPose & CameraPose,const FMatrix & ViewProjectionMatrix,FVector3d & OutWorldTarget,FVector2d & OutScreenTarget,FFramingZone & OutScreenBounds)
```

AST · строки 362–438

```
364 Объявляет — TConstArrayView<FCameraActorComputedTargetInfo> TargetInfos(WorldTargets.TargetInfos);
366 Если (TargetInfos.IsEmpty())
368   Возвращает false
372 Операция — struct FComputedTargetScreenInfo { FVector3d WorldTarget; FVector2d ScreenTarget; FFramingZone ScreenBounds; double WorldTargetDistance = 0.f; float NormalizedWeight = 1.f; }
381 Объявляет — TArray<FComputedTargetScreenInfo> TargetScreenInfos;
382 Вызывает TargetScreenInfos.SetNum(TargetInfos.Num())
383 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
384   Вызывает State.DebugAllScreenTargetBounds.SetNum(TargetInfos.Num())
387 Цикл — for (int32 Index = 0; Index < TargetInfos.Num(); ++Index)
389   Объявляет — const FCameraActorComputedTargetInfo& TargetInfo(TargetInfos[Index]);
390   Объявляет — FComputedTargetScreenInfo& TargetScreenInfo(TargetScreenInfos[Index]);
392   Объявляет — const FVector3d& WorldTarget = TargetInfo.Transform.GetLocation();
393   Объявляет — const TOptional<FVector2d> ScreenTarget = FCameraPoseMath::ProjectToScreen(ViewProjectionMatrix, WorldTarget, true);
395   Записывает в TargetScreenInfo.WorldTarget значение WorldTarget
396   Записывает в TargetScreenInfo.ScreenTarget значение ScreenTarget.Get(FVector2d(0.5, 0.5))
397   Записывает в TargetScreenInfo.ScreenBounds значение ComputeScreenTargetBounds(ViewProjectionMatrix, TargetInfo.Transform, TargetInfo.LocalBounds)
398   Записывает в TargetScreenInfo.WorldTargetDistance значение FVector3d::Distance(CameraPose.GetLocation(), WorldTarget)
399   Записывает в TargetScreenInfo.NormalizedWeight значение TargetInfo.NormalizedWeight
401   Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
402     Записывает в State.DebugAllScreenTargetBounds[Index] значение TargetScreenInfo.ScreenBounds
407 Если (TargetInfos.Num() == 1)
409   Объявляет — const FComputedTargetScreenInfo& TargetScreenInfo(TargetScreenInfos[0]);
410   Записывает в OutScreenTarget значение TargetScreenInfo.ScreenTarget
411   Записывает в OutScreenBounds значение TargetScreenInfo.ScreenBounds
412   Записывает в OutWorldTarget значение TargetScreenInfo.WorldTarget
413   Возвращает true
417 Объявляет — FVector2d FinalScreenTarget(EForceInit::ForceInit);
418 Объявляет — FFramingZone FinalScreenBounds(TargetScreenInfos[0].ScreenBounds);
419 Объявляет — double FinalWorldTargetDistance = 0.f;
420 Цикл — for (int32 Index = 0; Index < TargetScreenInfos.Num(); ++Index)
422   Объявляет — const FComputedTargetScreenInfo& TargetScreenInfo(TargetScreenInfos[Index]);
423   Обновляет FinalScreenTarget операцией += с TargetScreenInfo.ScreenTarget * TargetScreenInfo.NormalizedWeight
424   Вызывает FinalScreenBounds.Add(TargetScreenInfo.ScreenBounds)
425   Обновляет FinalWorldTargetDistance операцией += с TargetScreenInfo.WorldTargetDistance * TargetScreenInfo.NormalizedWeight
430 Объявляет — const FMatrix InvViewProjectionMatrix = ViewProjectionMatrix.InverseFast();
431 Объявляет — const FVector3d FinalWorldTarget = FCameraPoseMath::UnprojectFromScreen(InvViewProjectionMatrix, FinalScreenTarget, FinalWorldTargetDistance);
433 Записывает в OutScreenTarget значение FinalScreenTarget
434 Записывает в OutScreenBounds значение FinalScreenBounds
435 Записывает в OutWorldTarget значение FinalWorldTarget
437 Возвращает true
```

<a id="sym-105883"></a>

## UE::Cameras::FBaseFramingCameraNodeEvaluator::ComputeScreenTargetSpeed

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/BaseFramingCameraNode.cpp, строка 440 · function

```
float UE::Cameras::FBaseFramingCameraNodeEvaluator::ComputeScreenTargetSpeed(float DeltaTime,const FMatrix & ViewProjectionMatrix,const FVector3d & OldWorldTarget,const FVector3d & NewWorldTarget)
```

AST · строки 440–456

```
442 Если (DeltaTime <= 0.f)
445   Возвращает State.TargetScreenSpaceSpeed
448 Объявляет — TOptional<FVector2d> OldScreenTarget = FCameraPoseMath::ProjectToScreen(ViewProjectionMatrix, OldWorldTarget, true);
449 Объявляет — TOptional<FVector2d> NewScreenTarget = FCameraPoseMath::ProjectToScreen(ViewProjectionMatrix, NewWorldTarget, true);
450 Если (!OldScreenTarget.IsSet() || !NewScreenTarget.IsSet())
452   Возвращает State.TargetScreenSpaceSpeed
455 Возвращает (FVector2d::Distance(OldScreenTarget.GetValue(), NewScreenTarget.GetValue()) / DeltaTime)
```

<a id="sym-105884"></a>

## UE::Cameras::FBaseFramingCameraNodeEvaluator::ComputeAnticipatedScreenTarget

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/BaseFramingCameraNode.cpp, строка 458 · function

```
FVector2d UE::Cameras::FBaseFramingCameraNodeEvaluator::ComputeAnticipatedScreenTarget(float DeltaTime,const FVector2d & InPreviousAnticipatedScreenTarget,const FVector2d & InScreenTarget)
```

AST с фрагментами · строки 458–498

```
460 Если (State.TargetMovementAnticipationTime <= 0)
462   Возвращает InScreenTarget
464 Если (DeltaTime <= 0)
466   Возвращает InPreviousAnticipatedScreenTarget
469 Операция — using FHistoryEntry = TTuple<FVector2d, float>;
471 Объявляет — const int32 MaxNumSamples = ScreenTargetHistory.History.Max();
472 Если (ScreenTargetHistory.History.Num() == MaxNumSamples)
474   Вызывает ScreenTargetHistory.History.RemoveAt(0, EAllowShrinking::No)
476 Вызывает ScreenTargetHistory.History.Add({ InScreenTarget, DeltaTime })
478 Объявляет — FVector2d AverageMoveStep(EForceInit::ForceInit);
479 Цикл — for (int32 Index = 1; Index < ScreenTargetHistory.History.Num(); ++Index)
481   Объявляет — const FHistoryEntry& Entry(ScreenTargetHistory.History[Index]);
482   Объявляет — const FHistoryEntry& PrevEntry(ScreenTargetHistory.History[Index - 1]);
483   Объявляет — const FVector2d NormalizedMoveStep = ((Entry.Key - PrevEntry.Key) / Entry.Value);
484   Обновляет AverageMoveStep операцией += с NormalizedMoveStep
486 Обновляет AverageMoveStep операцией /= с ScreenTargetHistory.History.Num()
488 Если (AverageMoveStep.Length() >= GFramingExtrapolationEpsilon)
490   Объявляет — const FVector2d ExtrapolatedMovement = AverageMoveStep * State.TargetMovementAnticipationTime;
491   Объявляет — const FVector2d ExtrapolatedScreenTarget = InScreenTarget + ExtrapolatedMovement;
492   Возвращает ExtrapolatedScreenTarget
494 Иначе
496   Возвращает InScreenTarget
```

<a id="sym-105885"></a>

## UE::Cameras::FBaseFramingCameraNodeEvaluator::ComputeEffectiveDeadZone

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/BaseFramingCameraNode.cpp, строка 500 · function

```
FFramingZone UE::Cameras::FBaseFramingCameraNodeEvaluator::ComputeEffectiveDeadZone()
```

AST · строки 500–520

```
502 Объявляет — const FVector2d& CurTarget = State.ScreenTarget;
503 Объявляет — const FFramingZone& CurTargetBounds = State.ScreenTargetBounds;
505 Объявляет — FFramingZone RelativeTargetBounds;
506 Записывает в RelativeTargetBounds.LeftBound значение FMath::Max(0.0, CurTarget.X - CurTargetBounds.LeftBound)
507 Записывает в RelativeTargetBounds.TopBound значение FMath::Max(0.0, CurTarget.Y - CurTargetBounds.TopBound)
508 Записывает в RelativeTargetBounds.RightBound значение FMath::Max(0.0, CurTargetBounds.RightBound - CurTarget.X)
509 Записывает в RelativeTargetBounds.BottomBound значение FMath::Max(0.0, CurTargetBounds.BottomBound - CurTarget.Y)
511 Объявляет — FFramingZone EffectiveDeadZone = State.DeadZone;
512 Обновляет EffectiveDeadZone.LeftBound операцией += с RelativeTargetBounds.LeftBound
513 Обновляет EffectiveDeadZone.TopBound операцией += с RelativeTargetBounds.TopBound
514 Обновляет EffectiveDeadZone.RightBound операцией -= с RelativeTargetBounds.RightBound
515 Обновляет EffectiveDeadZone.BottomBound операцией -= с RelativeTargetBounds.BottomBound
517 Вызывает EffectiveDeadZone.ClampBounds(State.IdealTarget, UE_DOUBLE_KINDA_SMALL_NUMBER)
519 Возвращает EffectiveDeadZone
```

<a id="sym-105886"></a>

## UE::Cameras::FBaseFramingCameraNodeEvaluator::ComputeScreenTargetBounds

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/BaseFramingCameraNode.cpp, строка 522 · function

```
FFramingZone UE::Cameras::FBaseFramingCameraNodeEvaluator::ComputeScreenTargetBounds(const FMatrix & ViewProjectionMatrix,const FTransform3d & TargetTransform,const FBoxSphereBounds3d & LocalBounds)
```

AST · строки 522–543

```
524 Объявляет — const FVector3d BoxExtent = LocalBounds.BoxExtent;
525 Объявляет — FVector3d BoxCorners[8];
526 Записывает в BoxCorners[0] значение TargetTransform.TransformPositionNoScale({ BoxExtent.X, BoxExtent.Y, BoxExtent.Z })
527 Записывает в BoxCorners[1] значение TargetTransform.TransformPositionNoScale({ -BoxExtent.X, BoxExtent.Y, BoxExtent.Z })
528 Записывает в BoxCorners[2] значение TargetTransform.TransformPositionNoScale({ BoxExtent.X, -BoxExtent.Y, BoxExtent.Z })
529 Записывает в BoxCorners[3] значение TargetTransform.TransformPositionNoScale({ -BoxExtent.X, -BoxExtent.Y, BoxExtent.Z })
530 Записывает в BoxCorners[4] значение TargetTransform.TransformPositionNoScale({ BoxExtent.X, BoxExtent.Y, -BoxExtent.Z })
531 Записывает в BoxCorners[5] значение TargetTransform.TransformPositionNoScale({ -BoxExtent.X, BoxExtent.Y, -BoxExtent.Z })
532 Записывает в BoxCorners[6] значение TargetTransform.TransformPositionNoScale({ BoxExtent.X, -BoxExtent.Y, -BoxExtent.Z })
533 Записывает в BoxCorners[7] значение TargetTransform.TransformPositionNoScale({ -BoxExtent.X, -BoxExtent.Y, -BoxExtent.Z })
535 Объявляет — FVector2d ScreenBoxCorners[8];
536 Цикл — for (int32 Index = 0; Index < 8; ++Index)
538   Объявляет — TOptional<FVector2d> ScreenCorner = FCameraPoseMath::ProjectToScreen(ViewProjectionMatrix, BoxCorners[Index], true);
539   Записывает в ScreenBoxCorners[Index] значение ScreenCorner.GetValue()
542 Возвращает FFramingZone::FromPoints(ScreenBoxCorners)
```

<a id="sym-105887"></a>

## UE::Cameras::FBaseFramingCameraNodeEvaluator::ComputeDesiredState

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/BaseFramingCameraNode.cpp, строка 545 · function

```
void UE::Cameras::FBaseFramingCameraNodeEvaluator::ComputeDesiredState(const FCameraNodeEvaluationParams & Params,const FCameraNodeEvaluationResult & OutResult)
```

AST · строки 545–611

```
548 Объявляет — const double ReframingSpeed = FMath::Abs(State.ReframeDamper.GetX0Derivative());
549 Если (!State.bIsReframingTarget && (ReframingSpeed <= GFramingIdealReachedEpsilon || State.ToggleEngageAlpha <= 0))
551   Записывает в Desired.ScreenTarget значение State.ScreenTarget
552   Записывает в Desired.FramingCorrection значение FVector2d::ZeroVector
553   Записывает в Desired.bHasCorrection значение false
554   Завершает вызов без значения
558 Объявляет — bool bJumpToIdealFraming = false;
559 Если (Params.bIsFirstFrame && Readers.InitializeWithIdealFraming.Get(OutResult.VariableTable))
561   Записывает в Desired.ScreenTarget значение State.IdealTarget
562   Записывает в Desired.FramingCorrection значение Desired.ScreenTarget - State.ScreenTarget
563   Записывает в Desired.bHasCorrection значение true
564   Завершает вызов без значения
567 Объявляет — FVector2d IdealToTarget(State.ScreenTarget - State.IdealTarget);
568 Объявляет — double DistanceToGo = IdealToTarget.Length();
569 Если (State.TargetFramingState == ETargetFramingState::InHardZone)
573   Записывает в Desired.ScreenTarget значение GetHardReframeCoords()
575   Записывает в IdealToTarget значение (Desired.ScreenTarget - State.IdealTarget)
576   Записывает в DistanceToGo значение IdealToTarget.Length()
581 Объявляет — float EffectiveDampingFactor = State.ReframeDampingFactor;
582 Если (State.LowReframeDampingFactor > 0)
584   Записывает в EffectiveDampingFactor значение FMath::Lerp( State.LowReframeDampingFactor, State.ReframeDampingFactor, State.ReframeDampingFactorAlpha)
587 Записывает в EffectiveDampingFactor значение FMath::Max(GFramingMinDampingFactor, EffectiveDampingFactor)
588 Вызывает State.ReframeDamper.SetW0(EffectiveDampingFactor)
591 Объявляет — double NewDistanceToGo = State.ReframeDamper.Update(DistanceToGo, Params.DeltaTime);
595 Записывает в NewDistanceToGo значение FMath::Lerp(DistanceToGo, NewDistanceToGo, SmoothStep(State.ToggleEngageAlpha))
598 Если (DistanceToGo != 0.f)
600   Объявляет — const FVector2d InvReframeDir(IdealToTarget / DistanceToGo);
601   Объявляет — const FVector2d NewScreenTarget = State.IdealTarget + InvReframeDir * NewDistanceToGo;
602   Записывает в Desired.ScreenTarget значение NewScreenTarget
604 Иначе
606   Записывает в Desired.ScreenTarget значение State.IdealTarget
609 Записывает в Desired.FramingCorrection значение Desired.ScreenTarget - State.ScreenTarget
610 Записывает в Desired.bHasCorrection значение true
```

<a id="sym-105888"></a>

## UE::Cameras::FBaseFramingCameraNodeEvaluator::GetHardReframeCoords

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/BaseFramingCameraNode.cpp, строка 613 · function

```
FVector2d UE::Cameras::FBaseFramingCameraNodeEvaluator::GetHardReframeCoords() const
```

AST · строки 613–628

```
618 Объявляет — const FVector2d Diagonal(State.IdealTarget - State.ScreenTarget);
619 Если (Diagonal.IsZero())
623   Вызывает ensure(false)
624   Возвращает State.ScreenTarget
627 Возвращает State.SoftZone.ComputeClosestIntersection(State.ScreenTarget, Diagonal, false)
```

<a id="sym-105889"></a>

## UE::Cameras::FBaseFramingCameraNodeEvaluator::DrawFramingState

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/BaseFramingCameraNode.cpp, строка 632 · function

```
void UE::Cameras::FBaseFramingCameraNodeEvaluator::DrawFramingState(const FState & State,const FDesired & Desired,FCameraDebugRenderer & Renderer)
```

AST · строки 632–689

```
634 Если (!Renderer.IsExternalRendering() && Renderer.HasCanvas())
636   Объявляет — const FVector2D CanvasSize = Renderer.GetCanvasSize();
638   Вызывает Renderer.Draw2DBox( State.SoftZone.GetCanvasPosition(CanvasSize), State.SoftZone.GetCanvasSize(CanvasSize), FColorList::Red, 1.f)
643   Вызывает Renderer.Draw2DBox( State.DeadZone.GetCanvasPosition(CanvasSize), State.DeadZone.GetCanvasSize(CanvasSize), FColorList::Green, 1.f)
649   Вызывает Renderer.Draw2DBox( State.ScreenTargetBounds.GetCanvasPosition(CanvasSize), State.ScreenTargetBounds.GetCanvasSize(CanvasSize), FColorList::LightGrey, 1.f)
655   Если (State.DebugAllScreenTargetBounds.Num() > 1)
657     Перебор — for (const FFramingZone& SingleTargetBounds : State.DebugAllScreenTargetBounds)
659       Вызывает Renderer.Draw2DBox( SingleTargetBounds.GetCanvasPosition(CanvasSize), SingleTargetBounds.GetCanvasSize(CanvasSize), FColorList::LightGrey, 1.f)
667   Если (GFramingShowEffectiveDeadZone)
669     Вызывает Renderer.Draw2DBox( State.EffectiveDeadZone.GetCanvasPosition(CanvasSize), State.EffectiveDeadZone.GetCanvasSize(CanvasSize), FColorList::LightGrey, 1.f)
676   Если (State.LowReframeDampingFactor > 0)
678     Вызывает Renderer.Draw2DLine(State.DebugDeadZoneEdgePoint, State.DebugHardZoneEdgePoint, FLinearColor(FColorList::LightGrey), 1.f)
681   Объявляет — const FVector2D ScreenTarget(State.ScreenTarget.X * CanvasSize.X, State.ScreenTarget.Y * CanvasSize.Y);
682   Объявляет — const FVector2D NextScreenTarget(Desired.ScreenTarget.X * CanvasSize.X, Desired.ScreenTarget.Y * CanvasSize.Y);
683   Объявляет — const FVector2D IdealTarget(State.IdealTarget.X * CanvasSize.X, State.IdealTarget.Y * CanvasSize.Y);
685   Вызывает Renderer.Draw2DLine(ScreenTarget, NextScreenTarget, FLinearColor(FColorList::Salmon), 1.f)
686   Вызывает Renderer.Draw2DCircle(ScreenTarget, 2.f, FLinearColor(FColorList::Orange), 2.f)
687   Вызывает Renderer.Draw2DCircle(IdealTarget, 2.f, FLinearColor::Green, 2.f)
```

<a id="sym-105890"></a>

## UE::Cameras::FBaseFramingCameraNodeEvaluator::OnDrawEditorPreview

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/BaseFramingCameraNode.cpp, строка 695 · function

```
void UE::Cameras::FBaseFramingCameraNodeEvaluator::OnDrawEditorPreview(const FCameraEditorPreviewDrawParams & Params,FCameraDebugRenderer & Renderer)
```

Передаёт управление DrawFramingState с аргументами State, Desired, Renderer. Сам вызов записан как отдельная инструкция.

AST · строки 695–698

```
697 Вызывает DrawFramingState(State, Desired, Renderer)
```

<a id="sym-105891"></a>

## UE::Cameras::FBaseFramingCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/BaseFramingCameraNode.cpp, строка 704 · function

```
void UE::Cameras::FBaseFramingCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

AST · строки 704–711

```
706 Объявляет — FBaseFramingCameraDebugBlock& DebugBlock = Builder.AttachDebugBlock<FBaseFramingCameraDebugBlock>();
708 Записывает в DebugBlock.State значение State
709 Записывает в DebugBlock.Desired значение Desired
710 Записывает в DebugBlock.WorldTargets значение WorldTargets
```

<a id="sym-105892"></a>

## UE::Cameras::FBaseFramingCameraDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/BaseFramingCameraNode.cpp, строка 713 · function

```
void UE::Cameras::FBaseFramingCameraDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 713–767

```
715 Объявляет — FString StateString(TEXT("Unknown"));
716 Выбор ветви — switch (State.TargetFramingState)
718   Ветка FBaseFramingCameraNodeEvaluator::ETargetFramingState::InDeadZone
719     Записывает в StateString значение TEXT("Dead Zone")
720     Выходит из ближайшего цикла или switch — break;
721   Ветка FBaseFramingCameraNodeEvaluator::ETargetFramingState::InSoftZone
722     Записывает в StateString значение TEXT("Soft Zone")
723     Выходит из ближайшего цикла или switch — break;
724   Ветка FBaseFramingCameraNodeEvaluator::ETargetFramingState::InHardZone
725     Записывает в StateString значение TEXT("Hard Zone")
726     Выходит из ближайшего цикла или switch — break;
729 Вызывает Renderer.AddText(TEXT("state [%s]"), *StateString)
730 Если (State.bIsReframingTarget)
732   Вызывает Renderer.AddText(TEXT("[REFRAMING]"))
734 Вызывает Renderer.NewLine()
736 Вызывает Renderer.AddIndent()
738 Если (Renderer.HasCanvas())
740   Объявляет — const FVector2D CanvasSize = Renderer.GetCanvasSize();
742   Объявляет — const FVector2D FramingCorrection(Desired.FramingCorrection.X * CanvasSize.X, Desired.FramingCorrection.Y * CanvasSize.Y);
743   Вызывает Renderer.AddText(TEXT("correction (%0.1f ; %0.1f) "), State.ReframeDamper.GetX0(), FramingCorrection.X, FramingCorrection.Y)
747   Объявляет — const FVector2D ScreenTarget(State.ScreenTarget.X * CanvasSize.X, State.ScreenTarget.Y * CanvasSize.Y);
748   Вызывает Renderer.AddText(TEXT("target (%0.1f; %0.1f) "), ScreenTarget.X, ScreenTarget.Y)
751 Вызывает Renderer.AddText(TEXT("damping %0.3f (factor = %0.1f)\n"), State.ReframeDamper.GetX0(), State.ReframeDamper.GetW0())
753 Вызывает Renderer.AddText(TEXT("reengage/disengage time left %.3f (damping factor alpha = %.1f)\n"), State.ToggleEngageTimeLeft, State.ToggleEngageAlpha)
757 Вызывает Renderer.AddText(TEXT("interpolation = %.1f\n"), State.ReframeDampingFactorAlpha)
759 Вызывает Renderer.RemoveIndent()
761 Вызывает FBaseFramingCameraNodeEvaluator::DrawFramingState(State, Desired, Renderer)
763 Перебор — for (const FCameraActorComputedTargetInfo& TargetInfo : WorldTargets.TargetInfos)
765   Вызывает Renderer.DrawBox(TargetInfo.Transform, TargetInfo.LocalBounds.BoxExtent, FColorList::LightSteelBlue, 0.1f)
```

<a id="sym-105893"></a>

## UE::Cameras::FBaseFramingCameraNodeEvaluator::FState::Serialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/BaseFramingCameraNode.cpp, строка 771 · function

```
void UE::Cameras::FBaseFramingCameraNodeEvaluator::FState::Serialize(FArchive & Ar)
```

Границы Ctags · строки 771–795

```
773 Операция — Ar << IdealTarget
774 Операция — Ar << ReframeDampingFactor
775 Операция — Ar << LowReframeDampingFactor
776 Операция — Ar << ReframeDampingFactorAlpha
777 Операция — Ar << ReengageTime
778 Операция — Ar << DisengageTime
779 Операция — Ar << ToggleEngageTimeLeft
780 Операция — Ar << ToggleEngageAlpha
781 Операция — Ar << TargetMovementAnticipationTime
782 Операция — Ar << DeadZone
783 Операция — Ar << SoftZone
785 Операция — Ar << WorldTarget
786 Операция — Ar << ScreenTarget
787 Операция — Ar << ScreenTargetBounds
788 Операция — Ar << EffectiveDeadZone
790 Операция — Ar << TargetFramingState
791 Операция — Ar << TargetScreenSpaceSpeed
792 Операция — Ar << bIsReframingTarget
794 Операция — Ar << ReframeDamper
```

<a id="sym-105894"></a>

## UE::Cameras::FBaseFramingCameraNodeEvaluator::FDesired::Serialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/BaseFramingCameraNode.cpp, строка 797 · function

```
void UE::Cameras::FBaseFramingCameraNodeEvaluator::FDesired::Serialize(FArchive & Ar)
```

Границы Ctags · строки 797–802

```
799 Операция — Ar << ScreenTarget
800 Операция — Ar << FramingCorrection
801 Операция — Ar << bHasCorrection
```

<a id="sym-105895"></a>

## UE::Cameras::FBaseFramingCameraNodeEvaluator::FWorldTargetInfos::Serialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/BaseFramingCameraNode.cpp, строка 804 · function

```
void UE::Cameras::FBaseFramingCameraNodeEvaluator::FWorldTargetInfos::Serialize(FArchive & Ar)
```

Границы Ctags · строки 804–807

```
806 Операция — Ar << TargetInfos
```

<a id="sym-105896"></a>

## UE::Cameras::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/BaseFramingCameraNode.cpp, строка 809 · function

```
FArchive & UE::Cameras::operator <<(FArchive & Ar,FBaseFramingCameraNodeEvaluator::FState & State)
```

Границы Ctags · строки 809–813

```
811 Вызывает State.Serialize(Ar)
812 Возвращает Ar
```

<a id="sym-105897"></a>

## UE::Cameras::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/BaseFramingCameraNode.cpp, строка 815 · function

```
FArchive & UE::Cameras::operator <<(FArchive & Ar,FBaseFramingCameraNodeEvaluator::FDesired & Desired)
```

Границы Ctags · строки 815–819

```
817 Вызывает Desired.Serialize(Ar)
818 Возвращает Ar
```

<a id="sym-105898"></a>

## UE::Cameras::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/BaseFramingCameraNode.cpp, строка 821 · function

```
FArchive & UE::Cameras::operator <<(FArchive & Ar,FBaseFramingCameraNodeEvaluator::FWorldTargetInfos & WorldTargets)
```

Границы Ctags · строки 821–825

```
823 Вызывает WorldTargets.Serialize(Ar)
824 Возвращает Ar
```

<a id="sym-105899"></a>

## UBaseFramingCameraNode::UBaseFramingCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/BaseFramingCameraNode.cpp, строка 829 · function

```
UBaseFramingCameraNode::UBaseFramingCameraNode(const FObjectInitializer & ObjectInit)
```

AST · строки 829–840

```
830 Инициализирует — : Super(ObjectInit) , DeadZone(0.2) , SoftZone(0.05)
834 Записывает в SetTargetDistance.Value значение true
835 Записывает в IdealFramingLocation.Value значение FVector2d(0.5, 0.5)
836 Записывает в ReframeDampingFactor.Value значение 10.f
837 Записывает в LowReframeDampingFactor.Value значение -1.f
838 Записывает в ReengageTime.Value значение 1.f
839 Записывает в DisengageTime.Value значение 1.f
```

<a id="sym-105900"></a>

## UBaseFramingCameraNode::PostLoad

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/BaseFramingCameraNode.cpp, строка 842 · function

```
void UBaseFramingCameraNode::PostLoad()
```

AST · строки 842–851

```
844 Вызывает Super::PostLoad()
846 Если (TargetInfos.IsEmpty() && TargetInfo_DEPRECATED.IsValid())
848   Вызывает TargetInfos.Add(TargetInfo_DEPRECATED)
849   Записывает в TargetInfo_DEPRECATED значение FCameraActorTargetInfo()
```

<a id="sym-105901"></a>

## UBaseFramingCameraNode::GetCustomCameraNodeParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/BaseFramingCameraNode.cpp, строка 853 · function

```
void UBaseFramingCameraNode::GetCustomCameraNodeParameters(FCameraNodeParameterInfos & OutParameterInfos)
```

AST · строки 853–868

```
855 Вызывает OutParameterInfos.AddBlendableParameter( GET_MEMBER_NAME_CHECKED(UBaseFramingCameraNode, DeadZone), ECameraVariableType::BlendableStruct, FCameraFramingZone::StaticStruct(), reinterpret_cast<const uint8*>(&DeadZone.Value), &DeadZone.VariableID)
862 Вызывает OutParameterInfos.AddBlendableParameter( GET_MEMBER_NAME_CHECKED(UBaseFramingCameraNode, SoftZone), ECameraVariableType::BlendableStruct, FCameraFramingZone::StaticStruct(), reinterpret_cast<const uint8*>(&SoftZone.Value), &SoftZone.VariableID)
```

<a id="sym-105902"></a>

## UE::Cameras::FCameraActorTargetInfoReader::FCameraActorTargetInfoReader

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/CameraActorTargetInfo.cpp, строка 15 · function

```
UE::Cameras::FCameraActorTargetInfoReader::FCameraActorTargetInfoReader(const FCameraActorTargetInfo & InTargetInfo,FCameraContextDataID InDataID)
```

Передаёт управление Initialize с аргументами InTargetInfo, InDataID. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает Initialize(InTargetInfo, InDataID)
```

<a id="sym-105903"></a>

## UE::Cameras::FCameraActorTargetInfoReader::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/CameraActorTargetInfo.cpp, строка 20 · function

```
void UE::Cameras::FCameraActorTargetInfoReader::Initialize(const FCameraActorTargetInfo & InTargetInfo,FCameraContextDataID InDataID)
```

AST · строки 20–26

```
22 Записывает в DefaultTargetInfo значение InTargetInfo
23 Записывает в DataID значение InDataID
25 Вызывает CacheTargetInfo(DefaultTargetInfo)
```

<a id="sym-105904"></a>

## UE::Cameras::FCameraActorTargetInfoReader::CacheTargetInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/CameraActorTargetInfo.cpp, строка 28 · function

```
void UE::Cameras::FCameraActorTargetInfoReader::CacheTargetInfo(const FCameraActorTargetInfo & InTargetInfo)
```

AST · строки 28–56

```
30 Если (CachedTargetInfo != InTargetInfo)
32   Записывает в CachedTargetInfo значение InTargetInfo
34   Записывает в CachedSkeletalMeshComponent значение nullptr
35   Объявляет — AActor* TargetActor = InTargetInfo.Actor.Get();
36   Если (TargetActor && (!InTargetInfo.SocketName.IsNone() || !InTargetInfo.BoneName.IsNone()))
38     Записывает в CachedSkeletalMeshComponent значение TargetActor->FindComponentByClass<USkeletalMeshComponent>()
41   Записывает в CachedBoneName значение NAME_None
42   Записывает в CachedParentBoneName значение NAME_None
43   Если (CachedSkeletalMeshComponent)
45     Записывает в CachedBoneName значение InTargetInfo.BoneName
46     Если (!InTargetInfo.SocketName.IsNone())
48       Записывает в CachedBoneName значение CachedSkeletalMeshComponent->GetSocketBoneName(InTargetInfo.SocketName)
50     Если (!CachedBoneName.IsNone())
52       Записывает в CachedParentBoneName значение CachedSkeletalMeshComponent->GetParentBone(CachedBoneName)
```

<a id="sym-105905"></a>

## UE::Cameras::FCameraActorTargetInfoReader::GetTargetInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/CameraActorTargetInfo.cpp, строка 58 · function

```
bool UE::Cameras::FCameraActorTargetInfoReader::GetTargetInfo(const FCameraContextDataTable & ContextDataTable,FTransform3d & OutTransform,FBoxSphereBounds3d & OutBounds)
```

AST · строки 58–85

```
60 Если (DataID.IsValid())
62   Если (const FCameraActorTargetInfo* NewTargetInfo = ContextDataTable.TryGetData<FCameraActorTargetInfo>(DataID))
64     Вызывает CacheTargetInfo(*NewTargetInfo)
66   Иначе
68     Вызывает CacheTargetInfo(DefaultTargetInfo)
72 Если (CachedSkeletalMeshComponent && !CachedBoneName.IsNone())
74   Записывает в OutTransform значение CachedSkeletalMeshComponent->GetBoneTransform(CachedBoneName)
75   Вызывает ComputeTargetBounds(OutTransform.GetLocation(), OutBounds)
76   Возвращает true
78 Иначе
78   Если (AActor* TargetActor = CachedTargetInfo.Actor.Get())
80     Записывает в OutTransform значение TargetActor->GetTransform()
81     Вызывает ComputeTargetBounds(OutTransform.GetLocation(), OutBounds)
82     Возвращает true
84 Возвращает false
```

<a id="sym-105906"></a>

## UE::Cameras::FCameraActorTargetInfoReader::ComputeTargetBounds

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/CameraActorTargetInfo.cpp, строка 87 · function

```
void UE::Cameras::FCameraActorTargetInfoReader::ComputeTargetBounds(const FVector3d & TargetLocation,FBoxSphereBounds3d & OutBounds)
```

AST · строки 87–121

```
89 Выбор ветви — switch (CachedTargetInfo.TargetShape)
91   Ветка ECameraTargetShape::Point
92     Записывает в OutBounds значение FBoxSphereBounds3d(EForceInit::ForceInit)
93     Выходит из ближайшего цикла или switch — break;
94   Ветка ECameraTargetShape::AutomaticBounds
95     Если (CachedSkeletalMeshComponent && !CachedParentBoneName.IsNone())
97       Объявляет — const FVector3d ParentBoneLocation = CachedSkeletalMeshComponent->GetBoneLocation(CachedParentBoneName);
98       Объявляет — const FVector3d ParentToBone((TargetLocation - ParentBoneLocation).GetAbs());
99       Объявляет — const float ParentToBoneLength(ParentToBone.Length());
100       Записывает в OutBounds значение FBoxSphereBounds3d(FVector3d::ZeroVector, ParentToBone, ParentToBoneLength)
102     Иначе
104       Записывает в OutBounds значение FBoxSphereBounds3d(EForceInit::ForceInit)
105       Если (AActor* TargetActor = CachedTargetInfo.Actor.Get())
107         Если (USceneComponent* RootComponent = TargetActor->GetRootComponent())
109           Записывает в OutBounds значение RootComponent->Bounds
113     Выходит из ближайшего цикла или switch — break;
114   Ветка ECameraTargetShape::ManualBounds
116     Объявляет — float TargetSize = FMath::Max(0.f, CachedTargetInfo.TargetSize);
117     Записывает в OutBounds значение FBoxSphereBounds3d(FVector3d::ZeroVector, FVector3d(TargetSize), TargetSize)
119     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-105907"></a>

## UE::Cameras::FCameraActorTargetInfoArrayReader::FCameraActorTargetInfoArrayReader

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/CameraActorTargetInfo.cpp, строка 123 · function

```
UE::Cameras::FCameraActorTargetInfoArrayReader::FCameraActorTargetInfoArrayReader(TConstArrayView<FCameraActorTargetInfo> InTargetInfos,FCameraContextDataID InDataID)
```

Передаёт управление Initialize с аргументами InTargetInfos, InDataID. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает Initialize(InTargetInfos, InDataID)
```

<a id="sym-105908"></a>

## UE::Cameras::FCameraActorTargetInfoArrayReader::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/CameraActorTargetInfo.cpp, строка 128 · function

```
void UE::Cameras::FCameraActorTargetInfoArrayReader::Initialize(TConstArrayView<FCameraActorTargetInfo> InTargetInfos,FCameraContextDataID InDataID)
```

AST · строки 128–133

```
130 Записывает в DataID значение InDataID
132 Вызывает CacheTargetInfos(InTargetInfos)
```

<a id="sym-105909"></a>

## UE::Cameras::FCameraActorTargetInfoArrayReader::CacheTargetInfos

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/CameraActorTargetInfo.cpp, строка 135 · function

```
void UE::Cameras::FCameraActorTargetInfoArrayReader::CacheTargetInfos(TConstArrayView<FCameraActorTargetInfo> InTargetInfos)
```

AST · строки 135–143

```
137 Вызывает Readers.SetNum(InTargetInfos.Num())
139 Цикл — for (int32 Index = 0; Index < InTargetInfos.Num(); ++Index)
141   Вызывает Readers[Index].CacheTargetInfo(InTargetInfos[Index])
```

<a id="sym-105910"></a>

## UE::Cameras::FCameraActorTargetInfoArrayReader::ComputeTargetInfos

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/CameraActorTargetInfo.cpp, строка 145 · function

```
bool UE::Cameras::FCameraActorTargetInfoArrayReader::ComputeTargetInfos(const FCameraContextDataTable & ContextDataTable,TArray<FCameraActorComputedTargetInfo> & ComputedTargets)
```

AST · строки 145–187

```
147 Если (DataID.IsValid())
149   Объявляет — TConstArrayView<FCameraActorTargetInfo> NewTargetInfos;
150   Если (ContextDataTable.TryGetArrayData<FCameraActorTargetInfo>(DataID, NewTargetInfos))
152     Вызывает CacheTargetInfos(NewTargetInfos)
156 Если (Readers.IsEmpty())
158   Возвращает false
161 Вызывает ComputedTargets.SetNum(Readers.Num())
163 Цикл — for (int32 Index = 0; Index < Readers.Num(); ++Index)
165   Объявляет — FCameraActorTargetInfoReader& Reader(Readers[Index]);
166   Объявляет — FCameraActorComputedTargetInfo& ComputedTarget(ComputedTargets[Index]);
167   Вызывает Reader.GetTargetInfo(ContextDataTable, ComputedTarget.Transform, ComputedTarget.LocalBounds)
168   Записывает в ComputedTarget.NormalizedWeight значение Reader.CachedTargetInfo.Weight
171 Объявляет — float TotalWeight = Algo::Accumulate( ComputedTargets, 0.f, [](float Cur, const FCameraActorComputedTargetInfo& Item) { return Cur + Item.NormalizedWeight; });
175 Если (TotalWeight == 0.f)
177   Возвращает false
180 Цикл — for (int32 Index = 0; Index < Readers.Num(); ++Index)
182   Объявляет — FCameraActorComputedTargetInfo& ComputedTarget(ComputedTargets[Index]);
183   Обновляет ComputedTarget.NormalizedWeight операцией /= с TotalWeight
186 Возвращает true
```

<a id="sym-105911"></a>

## UE::Cameras::FCameraActorTargetInfoArrayReader::ComputeTargetInfos::__anone656b0220102

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/CameraActorTargetInfo.cpp, строка 174 · function

```
UE::Cameras::FCameraActorTargetInfoArrayReader::ComputeTargetInfos::__anone656b0220102(float Cur, const FCameraActorComputedTargetInfo& Item)
```

Лямбда AST · строки 174–174

```
174 Захват лямбды — []
174 Возвращает Cur + Item.NormalizedWeight
```

<a id="sym-105912"></a>

## UE::Cameras::FCameraActorTargetInfoArrayReader::Refresh

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/CameraActorTargetInfo.cpp, строка 191 · function

```
void UE::Cameras::FCameraActorTargetInfoArrayReader::Refresh(TConstArrayView<FCameraActorTargetInfo> InTargetInfos)
```

Передаёт управление CacheTargetInfos с аргументами InTargetInfos. Сам вызов записан как отдельная инструкция.

AST · строки 191–194

```
193 Вызывает CacheTargetInfos(InTargetInfos)
```

<a id="sym-105913"></a>

## UE::Cameras::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/CameraActorTargetInfo.cpp, строка 198 · function

```
FArchive & UE::Cameras::operator <<(FArchive & Ar,FCameraActorComputedTargetInfo & TargetInfo)
```

Границы Ctags · строки 198–204

```
200 Операция — Ar << TargetInfo.Transform
201 Операция — Ar << TargetInfo.LocalBounds
202 Операция — Ar << TargetInfo.NormalizedWeight
203 Возвращает Ar
```

<a id="sym-105914"></a>

## FCameraFramingZone::TypeErasedInterpolate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/CameraFramingZone.cpp, строка 7 · function

```
void FCameraFramingZone::TypeErasedInterpolate(uint8 * From,const uint8 * To,float Alpha)
```

AST · строки 7–16

```
9 Объявляет — FCameraFramingZone& FromZone = *reinterpret_cast<FCameraFramingZone*>(From);
10 Объявляет — const FCameraFramingZone& ToZone = *reinterpret_cast<const FCameraFramingZone*>(To);
12 Записывает в FromZone.Left значение FMath::Lerp(FromZone.Left, ToZone.Left, Alpha)
13 Записывает в FromZone.Top значение FMath::Lerp(FromZone.Top, ToZone.Top, Alpha)
14 Записывает в FromZone.Right значение FMath::Lerp(FromZone.Right, ToZone.Right, Alpha)
15 Записывает в FromZone.Bottom значение FMath::Lerp(FromZone.Bottom, ToZone.Bottom, Alpha)
```

<a id="sym-105915"></a>

## FCameraFramingZone::ToString

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/CameraFramingZone.cpp, строка 18 · function

```
FString FCameraFramingZone::ToString() const
```

AST · строки 18–21

```
20 Возвращает FString::Printf(TEXT("<< %f ^^ %f >> %f vv %f"), Left, Top, Right, Bottom)
```

<a id="sym-105916"></a>

## UE::Cameras::FDollyFramingCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/DollyFramingCameraNode.cpp, строка 25 · prototype

```
void UE::Cameras::FDollyFramingCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-105917"></a>

## UE::Cameras::FDollyFramingCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/DollyFramingCameraNode.cpp, строка 26 · prototype

```
void UE::Cameras::FDollyFramingCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105926)

<a id="sym-105918"></a>

## UE::Cameras::FDollyFramingCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/DollyFramingCameraNode.cpp, строка 29 · prototype

```
void UE::Cameras::FDollyFramingCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

[Разбор связанной реализации](symbols-0106.md#sym-105929)

<a id="sym-105919"></a>

## UE::Cameras::FDollyFramingCameraNodeEvaluator::BuildDollyShotTransform

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/DollyFramingCameraNode.cpp, строка 34 · prototype

```
FTransform3d UE::Cameras::FDollyFramingCameraNodeEvaluator::BuildDollyShotTransform(const FCameraPose & CameraPose) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105927)

<a id="sym-105920"></a>

## UE::Cameras::FDollyFramingCameraNodeEvaluator::ComputeFramingTranslation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/DollyFramingCameraNode.cpp, строка 35 · prototype

```
FVector3d UE::Cameras::FDollyFramingCameraNodeEvaluator::ComputeFramingTranslation(const FCameraPose & CameraPose,TSharedPtr<const FCameraEvaluationContext> EvaluationContext)
```

[Разбор связанной реализации](symbols-0106.md#sym-105928)

<a id="sym-105921"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/DollyFramingCameraNode.cpp, строка 53 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(FVector2d,DollyPosition)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105922"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/DollyFramingCameraNode.cpp, строка 54 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(FVector2d,DollyCorrection)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105923"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/DollyFramingCameraNode.cpp, строка 55 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(FVector3d,WorldTarget)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105924"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/DollyFramingCameraNode.cpp, строка 56 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(FVector3d,NextWorldTarget)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105925"></a>

## UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK_WITH_FIELDS

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/DollyFramingCameraNode.cpp, строка 59 · function

```
UE_DECLARE_CAMERA_DEBUG_BLOCK_END () UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK_WITH_FIELDS(FDollyFramingCameraDebugBlock)
```

Границы Ctags · строки 59–70

```
63 Вызывает Super::OnInitialize(Params, OutResult)
65 Объявляет — const UDollyFramingCameraNode* DollyNode = GetCameraNodeAs<UDollyFramingCameraNode>();
66 Вызывает CanMoveLaterallyReader.Initialize(DollyNode->CanMoveLaterally)
67 Вызывает CanMoveVerticallyReader.Initialize(DollyNode->CanMoveVertically)
69 Записывает в DollyPosition значение FVector2d::ZeroVector
```

<a id="sym-105926"></a>

## UE::Cameras::FDollyFramingCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/DollyFramingCameraNode.cpp, строка 72 · function

```
void UE::Cameras::FDollyFramingCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 72–130

```
75 Если (Params.bIsFirstFrame)
77   Объявляет — TOptional<FVector3d> ApproximatedWorldTarget = GetInitialDesiredWorldTarget(Params, OutResult);
78   Если (ApproximatedWorldTarget.IsSet())
80     Объявляет — const FTransform3d InitialPose = OutResult.CameraPose.GetTransform();
81     Объявляет — const FVector3d InitialLocalTarget = InitialPose.InverseTransformPositionNoScale(ApproximatedWorldTarget.GetValue());
82     Записывает в DollyPosition.X значение InitialLocalTarget.Y
83     Записывает в DollyPosition.Y значение InitialLocalTarget.Z
88 Объявляет — const FTransform3d LastShotTransform = BuildDollyShotTransform(OutResult.CameraPose);
89 Вызывает UpdateFramingState(Params, OutResult, LastShotTransform)
93 Если (Desired.bHasCorrection)
95   Объявляет — FCameraPose LastShotPose(OutResult.CameraPose);
96   Вызывает LastShotPose.SetTransform(LastShotTransform)
98   Объявляет — FVector3d DesiredLocalOffset = ComputeFramingTranslation(LastShotPose, Params.EvaluationContext);
101   Записывает в DesiredLocalOffset.X значение 0.f
103   Если (!CanMoveLaterallyReader.Get(OutResult.VariableTable))
105     Записывает в DesiredLocalOffset.Y значение 0.f
107   Если (!CanMoveVerticallyReader.Get(OutResult.VariableTable))
109     Записывает в DesiredLocalOffset.Z значение 0.f
112   Объявляет — const FVector2d DollyCorrection = FVector2d(DesiredLocalOffset.Y, DesiredLocalOffset.Z);
113   Обновляет DollyPosition операцией += с DollyCorrection
115   Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
116     Записывает в DebugDollyCorrection значение DollyCorrection
119 Иначе
121   Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
122     Записывает в DebugDollyCorrection значение FVector2d::ZeroVector
126 Объявляет — const FTransform3d NewShotTransform = BuildDollyShotTransform(OutResult.CameraPose);
127 Вызывает OutResult.CameraPose.SetTransform(NewShotTransform)
129 Вызывает EndFramingUpdate(Params, OutResult)
```

<a id="sym-105927"></a>

## UE::Cameras::FDollyFramingCameraNodeEvaluator::BuildDollyShotTransform

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/DollyFramingCameraNode.cpp, строка 132 · function

```
FTransform3d UE::Cameras::FDollyFramingCameraNodeEvaluator::BuildDollyShotTransform(const FCameraPose & CameraPose) const
```

AST · строки 132–137

```
134 Объявляет — FTransform3d Transform = CameraPose.GetTransform();
135 Записывает в Transform значение FTransform3d(FVector3d(0, DollyPosition.X, DollyPosition.Y)) * Transform
136 Возвращает Transform
```

<a id="sym-105928"></a>

## UE::Cameras::FDollyFramingCameraNodeEvaluator::ComputeFramingTranslation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/DollyFramingCameraNode.cpp, строка 139 · function

```
FVector3d UE::Cameras::FDollyFramingCameraNodeEvaluator::ComputeFramingTranslation(const FCameraPose & CameraPose,TSharedPtr<const FCameraEvaluationContext> EvaluationContext)
```

AST · строки 139–172

```
142 Объявляет — const FTransform3d InverseCameraTransform = CameraPose.GetTransform().Inverse();
143 Объявляет — const FVector3d TargetInCameraSpace = InverseCameraTransform.TransformPosition(State.WorldTarget);
146 Объявляет — const FMatrix LocalViewProjectionMatrix = FCameraPoseMath::BuildLocalViewProjectionMatrix(CameraPose, EvaluationContext);
147 Объявляет — const FMatrix InvLocalViewProjectionMatrix = LocalViewProjectionMatrix.InverseFast();
148 Объявляет — const FRay3d DesiredAim = FCameraPoseMath::UnprojectFromScreen(InvLocalViewProjectionMatrix, Desired.ScreenTarget);
157 Объявляет — const double CosAngle = FVector3d::DotProduct(DesiredAim.Direction, FVector3d::UnitX());
158 Вызывает ensure(CosAngle != 0.0)
159 Объявляет — const double DesiredAimLength = (CosAngle != 0) ? TargetInCameraSpace.X / CosAngle : TargetInCameraSpace.X;
160 Объявляет — const FVector3d DesiredInCameraSpace = DesiredAim.Direction * DesiredAimLength;
165 Объявляет — FVector3d DesiredLocalOffset = (TargetInCameraSpace - DesiredInCameraSpace);
167 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
168   Записывает в DebugNextDesiredTarget значение CameraPose.GetTransform().TransformPosition(DesiredInCameraSpace)
171 Возвращает DesiredLocalOffset
```

<a id="sym-105929"></a>

## UE::Cameras::FDollyFramingCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/DollyFramingCameraNode.cpp, строка 176 · function

```
void UE::Cameras::FDollyFramingCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

AST · строки 176–185

```
178 Вызывает Super::OnBuildDebugBlocks(Params, Builder)
180 Объявляет — FDollyFramingCameraDebugBlock& DebugBlock = Builder.AttachDebugBlock<FDollyFramingCameraDebugBlock>();
181 Записывает в DebugBlock.DollyPosition значение DollyPosition
182 Записывает в DebugBlock.DollyCorrection значение DebugDollyCorrection
183 Записывает в DebugBlock.WorldTarget значение State.WorldTarget
184 Записывает в DebugBlock.NextWorldTarget значение DebugNextDesiredTarget
```

<a id="sym-105930"></a>

## UE::Cameras::FDollyFramingCameraDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/DollyFramingCameraNode.cpp, строка 187 · function

```
void UE::Cameras::FDollyFramingCameraDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 187–195

```
189 Вызывает Renderer.AddText( TEXT("dolly position (%0.1f ; %0.1f)  correction (%0.1f ; %0.1f)"), DollyPosition.X, DollyPosition.Y, DollyCorrection.X, DollyCorrection.Y)
194 Вызывает Renderer.DrawLine(WorldTarget, NextWorldTarget, FLinearColor(FColorList::LightGrey), 1.f)
```

<a id="sym-105931"></a>

## UDollyFramingCameraNode::UDollyFramingCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/DollyFramingCameraNode.cpp, строка 201 · function

```
UDollyFramingCameraNode::UDollyFramingCameraNode(const FObjectInitializer & ObjectInit)
```

AST · строки 201–206

```
202 Инициализирует — : Super(ObjectInit)
204 Записывает в CanMoveLaterally.Value значение true
205 Записывает в CanMoveVertically.Value значение true
```

<a id="sym-105932"></a>

## UDollyFramingCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/DollyFramingCameraNode.cpp, строка 208 · function

```
FCameraNodeEvaluatorPtr UDollyFramingCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 208–212

```
210 Объявляет — using namespace UE::Cameras;
211 Возвращает Builder.BuildEvaluator<FDollyFramingCameraNodeEvaluator>()
```

<a id="sym-105933"></a>

## UE::Cameras::FPanningFramingCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/PanningFramingCameraNode.cpp, строка 27 · prototype

```
void UE::Cameras::FPanningFramingCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-105934"></a>

## UE::Cameras::FPanningFramingCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/PanningFramingCameraNode.cpp, строка 28 · prototype

```
void UE::Cameras::FPanningFramingCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105940)

<a id="sym-105935"></a>

## UE::Cameras::FPanningFramingCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/PanningFramingCameraNode.cpp, строка 31 · prototype

```
void UE::Cameras::FPanningFramingCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

[Разбор связанной реализации](symbols-0106.md#sym-105942)

<a id="sym-105936"></a>

## UE::Cameras::FPanningFramingCameraNodeEvaluator::BuildPanningShotTransform

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/PanningFramingCameraNode.cpp, строка 36 · prototype

```
FTransform3d UE::Cameras::FPanningFramingCameraNodeEvaluator::BuildPanningShotTransform(const FCameraPose & CameraPose) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105941)

<a id="sym-105937"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/PanningFramingCameraNode.cpp, строка 53 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(FRotator3d,PanningRotation)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105938"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/PanningFramingCameraNode.cpp, строка 54 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(FRotator3d,PanningCorrection)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105939"></a>

## UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK_WITH_FIELDS

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/PanningFramingCameraNode.cpp, строка 57 · function

```
UE_DECLARE_CAMERA_DEBUG_BLOCK_END () UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK_WITH_FIELDS(FPanningFramingCameraDebugBlock)
```

Границы Ctags · строки 57–68

```
61 Вызывает Super::OnInitialize(Params, OutResult)
63 Объявляет — const UPanningFramingCameraNode* DollyNode = GetCameraNodeAs<UPanningFramingCameraNode>();
64 Вызывает CanPanLaterallyReader.Initialize(DollyNode->CanPanLaterally)
65 Вызывает CanPanVerticallyReader.Initialize(DollyNode->CanPanVertically)
67 Записывает в PanningRotation значение FRotator3d::ZeroRotator
```

<a id="sym-105940"></a>

## UE::Cameras::FPanningFramingCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/PanningFramingCameraNode.cpp, строка 70 · function

```
void UE::Cameras::FPanningFramingCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 70–131

```
73 Если (Params.bIsFirstFrame)
75   Объявляет — TOptional<FVector3d> ApproximatedWorldTarget = GetInitialDesiredWorldTarget(Params, OutResult);
76   Если (ApproximatedWorldTarget.IsSet())
78     Объявляет — const FVector3d InitialDesiredAim = ApproximatedWorldTarget.GetValue() - OutResult.CameraPose.GetLocation();
79     Если (!InitialDesiredAim.IsNearlyZero())
81       Объявляет — const FVector3d InitialPoseAim = OutResult.CameraPose.GetAimDir();
82       Объявляет — const FRotator3d NewPanningRotation = InitialDesiredAim.Rotation() - InitialPoseAim.Rotation();
83       Если (ensure(!NewPanningRotation.ContainsNaN()))
85         Записывает в PanningRotation значение NewPanningRotation
92 Объявляет — const FTransform3d LastShotTransform = BuildPanningShotTransform(OutResult.CameraPose);
93 Вызывает UpdateFramingState(Params, OutResult, LastShotTransform)
97 Если (Desired.bHasCorrection)
99   Объявляет — FCameraPose LastShotPose(OutResult.CameraPose);
100   Вызывает LastShotPose.SetTransform(LastShotTransform)
101   Объявляет — const FMatrix LocalViewProjectionMatrix = FCameraPoseMath::BuildLocalViewProjectionMatrix(LastShotPose, Params.EvaluationContext);
102   Объявляет — const FMatrix InvLocalViewProjectionMatrix = LocalViewProjectionMatrix.InverseFast();
105   Объявляет — const FRay3d TargetAim = FCameraPoseMath::UnprojectFromScreen(InvLocalViewProjectionMatrix, State.ScreenTarget);
106   Объявляет — const FRay3d DesiredAim = FCameraPoseMath::UnprojectFromScreen(InvLocalViewProjectionMatrix, Desired.ScreenTarget);
110   Объявляет — const FRotator3d PanningCorrection = FCameraAimingMath::GetNoRollRotationBetween(DesiredAim.Direction, TargetAim.Direction);
111   Если (ensure(!PanningCorrection.ContainsNaN() && PanningCorrection.Roll == 0.0))
113     Обновляет PanningRotation операцией += с PanningCorrection
116   Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
117     Записывает в DebugPanningCorrection значение PanningCorrection
120 Иначе
122   Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
123     Записывает в DebugPanningCorrection значение FRotator3d::ZeroRotator
127 Объявляет — const FTransform3d NewShotTransform = BuildPanningShotTransform(OutResult.CameraPose);
128 Вызывает OutResult.CameraPose.SetTransform(NewShotTransform)
130 Вызывает EndFramingUpdate(Params, OutResult)
```

<a id="sym-105941"></a>

## UE::Cameras::FPanningFramingCameraNodeEvaluator::BuildPanningShotTransform

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/PanningFramingCameraNode.cpp, строка 133 · function

```
FTransform3d UE::Cameras::FPanningFramingCameraNodeEvaluator::BuildPanningShotTransform(const FCameraPose & CameraPose) const
```

AST · строки 133–138

```
135 Объявляет — FTransform3d Transform = CameraPose.GetTransform();
136 Записывает в Transform значение FTransform3d(PanningRotation) * Transform
137 Возвращает Transform
```

<a id="sym-105942"></a>

## UE::Cameras::FPanningFramingCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/PanningFramingCameraNode.cpp, строка 142 · function

```
void UE::Cameras::FPanningFramingCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

AST · строки 142–149

```
144 Вызывает Super::OnBuildDebugBlocks(Params, Builder)
146 Объявляет — FPanningFramingCameraDebugBlock& DebugBlock = Builder.AttachDebugBlock<FPanningFramingCameraDebugBlock>();
147 Записывает в DebugBlock.PanningRotation значение PanningRotation
148 Записывает в DebugBlock.PanningCorrection значение DebugPanningCorrection
```

<a id="sym-105943"></a>

## UE::Cameras::FPanningFramingCameraDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/PanningFramingCameraNode.cpp, строка 151 · function

```
void UE::Cameras::FPanningFramingCameraDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 151–157

```
153 Вызывает Renderer.AddText( TEXT("pan yaw/pitch (%0.1f ; %0.1f)  correction (%0.1f ; %0.1f)"), PanningRotation.Yaw, PanningRotation.Pitch, PanningCorrection.Yaw, PanningCorrection.Pitch)
```

<a id="sym-105944"></a>

## UPanningFramingCameraNode::UPanningFramingCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/PanningFramingCameraNode.cpp, строка 163 · function

```
UPanningFramingCameraNode::UPanningFramingCameraNode(const FObjectInitializer & ObjectInit)
```

AST · строки 163–168

```
164 Инициализирует — : Super(ObjectInit)
166 Записывает в CanPanLaterally.Value значение true
167 Записывает в CanPanVertically.Value значение true
```

<a id="sym-105945"></a>

## UPanningFramingCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Framing/PanningFramingCameraNode.cpp, строка 170 · function

```
FCameraNodeEvaluatorPtr UPanningFramingCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 170–174

```
172 Объявляет — using namespace UE::Cameras;
173 Возвращает Builder.BuildEvaluator<FPanningFramingCameraNodeEvaluator>()
```

<a id="sym-105946"></a>

## UE::Cameras::FAutoRotateInput2DCameraNodeEvaluator::FAutoRotateInput2DCameraNodeEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/AutoRotateInput2DCameraNode.cpp, строка 36 · prototype

```
UE::Cameras::FAutoRotateInput2DCameraNodeEvaluator::FAutoRotateInput2DCameraNodeEvaluator()
```

Реализация для этой записи пока не установлена.

<a id="sym-105947"></a>

## UE::Cameras::FAutoRotateInput2DCameraNodeEvaluator::OnBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/AutoRotateInput2DCameraNode.cpp, строка 41 · prototype

```
void UE::Cameras::FAutoRotateInput2DCameraNodeEvaluator::OnBuild(const FCameraNodeEvaluatorBuildParams & Params)
```

[Разбор связанной реализации](symbols-0106.md#sym-105959)

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-105948"></a>

## UE::Cameras::FAutoRotateInput2DCameraNodeEvaluator::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/AutoRotateInput2DCameraNode.cpp, строка 42 · prototype

```
FCameraNodeEvaluatorChildrenView UE::Cameras::FAutoRotateInput2DCameraNodeEvaluator::OnGetChildren()
```

[Разбор связанной реализации](symbols-0106.md#sym-105960)

<a id="sym-105949"></a>

## UE::Cameras::FAutoRotateInput2DCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/AutoRotateInput2DCameraNode.cpp, строка 43 · prototype

```
void UE::Cameras::FAutoRotateInput2DCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105961)

<a id="sym-105950"></a>

## UE::Cameras::FAutoRotateInput2DCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/AutoRotateInput2DCameraNode.cpp, строка 44 · prototype

```
void UE::Cameras::FAutoRotateInput2DCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105962)

<a id="sym-105951"></a>

## UE::Cameras::FAutoRotateInput2DCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/AutoRotateInput2DCameraNode.cpp, строка 47 · prototype

```
void UE::Cameras::FAutoRotateInput2DCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

[Разбор связанной реализации](symbols-0106.md#sym-105965)

<a id="sym-105952"></a>

## UE::Cameras::FAutoRotateInput2DCameraNodeEvaluator::DeactivateAutoRotate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/AutoRotateInput2DCameraNode.cpp, строка 52 · prototype

```
void UE::Cameras::FAutoRotateInput2DCameraNodeEvaluator::DeactivateAutoRotate(FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105963)

<a id="sym-105953"></a>

## UE::Cameras::FAutoRotateInput2DCameraNodeEvaluator::GetPlayerController

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/AutoRotateInput2DCameraNode.cpp, строка 53 · prototype

```
APlayerController * UE::Cameras::FAutoRotateInput2DCameraNodeEvaluator::GetPlayerController(TSharedPtr<const FCameraEvaluationContext> EvaluationContext) const
```

[Разбор связанной реализации](symbols-0106.md#sym-105964)

<a id="sym-105954"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/AutoRotateInput2DCameraNode.cpp, строка 80 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(double,RemainingWaitTime)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105955"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/AutoRotateInput2DCameraNode.cpp, строка 81 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(double,InterpolationFactor)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105956"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/AutoRotateInput2DCameraNode.cpp, строка 82 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(double,InterpolationTarget)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105957"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/AutoRotateInput2DCameraNode.cpp, строка 83 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(bool,bIsAutoRotating)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-105958"></a>

## UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK_WITH_FIELDS

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/AutoRotateInput2DCameraNode.cpp, строка 86 · function

```
UE_DECLARE_CAMERA_DEBUG_BLOCK_END () UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK_WITH_FIELDS(FAutoRotateInput2DCameraDebugBlock)
```

Границы Ctags · строки 86–90

```
89 Пустое тело функции.
```

<a id="sym-105959"></a>

## UE::Cameras::FAutoRotateInput2DCameraNodeEvaluator::OnBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/AutoRotateInput2DCameraNode.cpp, строка 92 · function

```
void UE::Cameras::FAutoRotateInput2DCameraNodeEvaluator::OnBuild(const FCameraNodeEvaluatorBuildParams & Params)
```

AST · строки 92–99

```
94 Объявляет — const UAutoRotateInput2DCameraNode* AutoRotateNode = GetCameraNodeAs<UAutoRotateInput2DCameraNode>();
95 Если (AutoRotateNode->InputNode)
97   Записывает в InputNodeEvaluator значение Params.BuildEvaluatorAs<FInput2DCameraNodeEvaluator>(AutoRotateNode->InputNode)
```

<a id="sym-105960"></a>

## UE::Cameras::FAutoRotateInput2DCameraNodeEvaluator::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/AutoRotateInput2DCameraNode.cpp, строка 101 · function

```
FCameraNodeEvaluatorChildrenView UE::Cameras::FAutoRotateInput2DCameraNodeEvaluator::OnGetChildren()
```

Возвращает результат FCameraNodeEvaluatorChildrenView с аргументами { InputNodeEvaluator }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает FCameraNodeEvaluatorChildrenView({ InputNodeEvaluator })
```

<a id="sym-105961"></a>

## UE::Cameras::FAutoRotateInput2DCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/AutoRotateInput2DCameraNode.cpp, строка 106 · function

```
void UE::Cameras::FAutoRotateInput2DCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 106–136

```
108 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::None)
110 Объявляет — const FCameraNodeEvaluationResult& InitialResult = Params.EvaluationContext->GetInitialResult();
111 Записывает в LastContextLocation значение InitialResult.CameraPose.GetLocation()
113 Записывает в LastInputValue значение FVector2d::ZeroVector
114 Если (InputNodeEvaluator)
116   Записывает в LastInputValue значение InputNodeEvaluator->GetInputValue()
118 Иначе
118   Если (APlayerController* PlayerController = GetPlayerController(Params.EvaluationContext))
120     Объявляет — const FRotator3d ControlRotation = PlayerController->GetControlRotation();
121     Записывает в LastInputValue значение FVector2d(ControlRotation.Yaw, ControlRotation.Pitch)
124 Объявляет — const UAutoRotateInput2DCameraNode* AutoRotateNode = GetCameraNodeAs<UAutoRotateInput2DCameraNode>();
126 Вызывает DirectionVectorReader.Initialize(AutoRotateNode->DirectionVector)
127 Вызывает WaitTimeReader.Initialize(AutoRotateNode->WaitTime)
128 Вызывает DeactivationThresholdReader.Initialize(AutoRotateNode->DeactivationThreshold)
129 Вызывает FreezeControlRotationReader.Initialize(AutoRotateNode->FreezeControlRotation)
130 Вызывает EnableAutoRotateReader.Initialize(AutoRotateNode->EnableAutoRotate)
131 Вызывает AutoRotateYawReader.Initialize(AutoRotateNode->AutoRotateYaw)
132 Вызывает AutoRotatePitchReader.Initialize(AutoRotateNode->AutoRotatePitch)
134 Записывает в RemainingWaitTime значение WaitTimeReader.Get(OutResult.VariableTable)
135 Записывает в bIsAutoRotating значение false
```

<a id="sym-105962"></a>

## UE::Cameras::FAutoRotateInput2DCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/AutoRotateInput2DCameraNode.cpp, строка 138 · function

```
void UE::Cameras::FAutoRotateInput2DCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 138–328

```
140 Объявляет — const UAutoRotateInput2DCameraNode* AutoRotateNode = GetCameraNodeAs<UAutoRotateInput2DCameraNode>();
143 Если (InputNodeEvaluator)
145   Вызывает InputNodeEvaluator->Run(Params, OutResult)
147   Записывает в InputValue значение InputNodeEvaluator->GetInputValue()
149 Иначе
149   Если (APlayerController* PlayerController = GetPlayerController(Params.EvaluationContext))
151     Объявляет — const FRotator3d ControlRotation = PlayerController->GetControlRotation();
152     Записывает в InputValue значение FVector2d(ControlRotation.Yaw, ControlRotation.Pitch)
156 Объявляет — const bool bAutoRotateEnabled = EnableAutoRotateReader.Get(OutResult.VariableTable);
157 Объявляет — const bool bAutoRotateYaw = AutoRotateYawReader.Get(OutResult.VariableTable);
158 Объявляет — const bool bAutoRotatePitch = AutoRotatePitchReader.Get(OutResult.VariableTable);
159 Если (!bAutoRotateEnabled || (!bAutoRotateYaw && !bAutoRotatePitch))
161   Вызывает DeactivateAutoRotate(OutResult)
162   Завершает вызов без значения
166 Объявляет — const FCameraNodeEvaluationResult& InitialResult = Params.EvaluationContext->GetInitialResult();
167 Объявляет — FVector3d ContextMovement = FVector3d::ZeroVector;
168 Объявляет — FVector3d CurrentContextLocation = InitialResult.CameraPose.GetLocation();
169 Если (!Params.bIsFirstFrame && Params.DeltaTime > 0)
171   Записывает в ContextMovement значение (CurrentContextLocation - LastContextLocation)
173 Записывает в LastContextLocation значение CurrentContextLocation
177 Объявляет — const double YawChange = FMath::Abs(InputValue.X - LastInputValue.X);
178 Объявляет — const double PitchChange = FMath::Abs(InputValue.Y - LastInputValue.Y);
179 Объявляет — const float DeactivationThreshold = DeactivationThresholdReader.Get(OutResult.VariableTable);
180 Записывает в LastInputValue значение InputValue
181 Если ((bAutoRotateYaw && YawChange >= DeactivationThreshold) || (bAutoRotatePitch && PitchChange >= DeactivationThreshold))
183   Вызывает DeactivateAutoRotate(OutResult)
184   Завершает вызов без значения
188 Объявляет — bool bHasAutoRotateDir = false;
189 Объявляет — const FVector3d ContextAimDir = InitialResult.CameraPose.GetAimDir();
190 Объявляет — FVector3d AutoRotateDir = ContextAimDir;
191 Если (DirectionVectorReader.IsDriven())
193   Записывает в bHasAutoRotateDir значение DirectionVectorReader.TryGet(OutResult.VariableTable, AutoRotateDir)
195 Иначе
197   Выбор ветви — switch (AutoRotateNode->Direction)
199     Ветка ECameraAutoRotateDirection::Facing
200     Ветка default
201       Записывает в bHasAutoRotateDir значение true
202       Выходит из ближайшего цикла или switch — break;
203     Ветка ECameraAutoRotateDirection::Movement
204       Если (!ContextMovement.IsNearlyZero())
206         Записывает в AutoRotateDir значение ContextMovement.GetSafeNormal(UE_SMALL_NUMBER, AutoRotateDir)
207         Записывает в bHasAutoRotateDir значение true
209       Выходит из ближайшего цикла или switch — break;
210     Ветка ECameraAutoRotateDirection::MovementOrFacing
211       Если (!ContextMovement.IsNearlyZero())
213         Записывает в AutoRotateDir значение ContextMovement.GetSafeNormal(UE_SMALL_NUMBER, AutoRotateDir)
215       Записывает в bHasAutoRotateDir значение true
216       Выходит из ближайшего цикла или switch — break;
217     Ветка ECameraAutoRotateDirection::Zero
218       Записывает в AutoRotateDir значение FVector3d(1, 0, 0)
219       Записывает в bHasAutoRotateDir значение true
220       Выходит из ближайшего цикла или switch — break;
223 Если (!bHasAutoRotateDir)
225   Вызывает DeactivateAutoRotate(OutResult)
226   Завершает вызов без значения
229 Объявляет — const FRotator3d AutoRotateRot = AutoRotateDir.ToOrientationRotator();
232 Объявляет — const double DeltaYaw = FRotator::NormalizeAxis(bAutoRotateYaw ? (AutoRotateRot.Yaw - InputValue.X) : 0.0);
233 Объявляет — const double DeltaPitch = FRotator::NormalizeAxis(bAutoRotatePitch ? (AutoRotateRot.Pitch - InputValue.Y) : 0.0);
234 Объявляет — const double DeltaThreshold = GGameplayCamerasAutoRotateSnapThreshold;
235 Если (FMath::Abs(DeltaYaw) < DeltaThreshold && FMath::Abs(DeltaPitch) < DeltaThreshold)
237   Вызывает DeactivateAutoRotate(OutResult)
238   Завершает вызов без значения
242 Если (RemainingWaitTime > 0.f)
244   Обновляет RemainingWaitTime операцией -= с Params.DeltaTime
245   Если (RemainingWaitTime > 0.f)
247     Завершает вызов без значения
253 Объявляет — const FVector2d DeltaVector = FVector2d(DeltaYaw, DeltaPitch);
254 Объявляет — const double DeltaMagnitude = DeltaVector.Length();
257 Если (!bIsAutoRotating)
259   Если (AutoRotateNode->Interpolator)
261     Записывает в Interpolator значение AutoRotateNode->Interpolator->BuildDoubleInterpolator()
263   Иначе
265     Записывает в Interpolator значение MakeUnique<TPopValueInterpolator<double>>()
268   Записывает в OriginalInputValue значение FVector2d::ZeroVector
269   Если (InputNodeEvaluator)
271     Записывает в OriginalInputValue значение InputNodeEvaluator->GetInputValue()
274   Записывает в bIsAutoRotating значение true
276 Вызывает check(Interpolator)
278 Вызывает Interpolator->Reset(DeltaMagnitude, 0)
280 Объявляет — FCameraValueInterpolationParams InterpParams;
281 Записывает в InterpParams.DeltaTime значение Params.DeltaTime
282 Объявляет — FCameraValueInterpolationResult InterpResult(OutResult.VariableTable);
283 Объявляет — const double NewDeltaMagnitude = Interpolator->Run(InterpParams, InterpResult);
286 Объявляет — const FVector2d NewDeltaVector = DeltaVector * (1.0 - NewDeltaMagnitude / DeltaMagnitude);
287 Объявляет — bool bDeactivateAutoRotate = false;
289 Если (InputNodeEvaluator)
291   Объявляет — FCameraOperationParams OperationParams;
292   Записывает в OperationParams.EvaluationContext значение Params.EvaluationContext
293   Записывает в OperationParams.Evaluator значение Params.Evaluator
295   Объявляет — FYawPitchCameraOperation YawPitchOperation;
296   Записывает в YawPitchOperation.Yaw значение FConsumableDouble::Delta(NewDeltaVector.X)
297   Записывает в YawPitchOperation.Pitch значение FConsumableDouble::Delta(NewDeltaVector.Y)
299   Вызывает InputNodeEvaluator->ExecuteOperation(OperationParams, YawPitchOperation)
300   Записывает в InputValue значение InputNodeEvaluator->GetInputValue()
301   Записывает в LastInputValue значение InputValue
303   Если (YawPitchOperation.Yaw.HasValue() || YawPitchOperation.Pitch.HasValue())
305     Записывает в bDeactivateAutoRotate значение true
308 Иначе
308   Если (APlayerController* PlayerController = GetPlayerController(Params.EvaluationContext))
310     Объявляет — const FVector2d NewInputValue(InputValue.X + NewDeltaVector.X, InputValue.Y + NewDeltaVector.Y);
311     Объявляет — const FRotator3d NewControlRotation(NewInputValue.Y, NewInputValue.X, 0.0);
312     Вызывает PlayerController->SetControlRotation(NewControlRotation)
314     Записывает в LastInputValue значение NewInputValue
317 Если (Interpolator->IsFinished() || bDeactivateAutoRotate)
319   Вызывает DeactivateAutoRotate(OutResult)
321 Иначе
321   Если (FreezeControlRotationReader.Get(OutResult.VariableTable))
323     Объявляет — const FBuiltInCameraVariables& BuiltInVariables = FBuiltInCameraVariables::Get();
324     Объявляет — const FRotator3d OriginalControlRotation(OriginalInputValue.Y, OriginalInputValue.X, 0.0);
325     Вызывает OutResult.VariableTable.SetValue<FRotator3d>(BuiltInVariables.ControlRotationDefinition, OriginalControlRotation)
326     Вызывает OutResult.VariableTable.SetValue<bool>(BuiltInVariables.FreezeControlRotationDefinition, true)
```

<a id="sym-105963"></a>

## UE::Cameras::FAutoRotateInput2DCameraNodeEvaluator::DeactivateAutoRotate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/AutoRotateInput2DCameraNode.cpp, строка 330 · function

```
void UE::Cameras::FAutoRotateInput2DCameraNodeEvaluator::DeactivateAutoRotate(FCameraNodeEvaluationResult & OutResult)
```

AST · строки 330–345

```
332 Если (bIsAutoRotating)
334   Записывает в bIsAutoRotating значение false
335   Вызывает Interpolator.Reset()
336   Записывает в RemainingWaitTime значение WaitTimeReader.Get(OutResult.VariableTable)
338   Если (FreezeControlRotationReader.Get(OutResult.VariableTable))
341     Объявляет — const FBuiltInCameraVariables& BuiltInVariables = FBuiltInCameraVariables::Get();
342     Вызывает OutResult.VariableTable.SetValue<bool>(BuiltInVariables.FreezeControlRotationDefinition, false)
```

<a id="sym-105964"></a>

## UE::Cameras::FAutoRotateInput2DCameraNodeEvaluator::GetPlayerController

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/AutoRotateInput2DCameraNode.cpp, строка 347 · function

```
APlayerController * UE::Cameras::FAutoRotateInput2DCameraNodeEvaluator::GetPlayerController(TSharedPtr<const FCameraEvaluationContext> EvaluationContext) const
```

AST · строки 347–354

```
349 Если (EvaluationContext)
351   Возвращает EvaluationContext->GetPlayerController()
353 Возвращает nullptr
```

<a id="sym-105965"></a>

## UE::Cameras::FAutoRotateInput2DCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/AutoRotateInput2DCameraNode.cpp, строка 358 · function

```
void UE::Cameras::FAutoRotateInput2DCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

AST · строки 358–366

```
360 Объявляет — FAutoRotateInput2DCameraDebugBlock& DebugBlock = Builder.AttachDebugBlock<FAutoRotateInput2DCameraDebugBlock>();
362 Записывает в DebugBlock.RemainingWaitTime значение RemainingWaitTime
363 Записывает в DebugBlock.bIsAutoRotating значение bIsAutoRotating
364 Записывает в DebugBlock.InterpolationFactor значение Interpolator ? Interpolator->GetCurrentValue() : 0.0f
365 Записывает в DebugBlock.InterpolationTarget значение Interpolator ? Interpolator->GetTargetValue() : 0.0f
```

<a id="sym-105966"></a>

## UE::Cameras::FAutoRotateInput2DCameraDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/AutoRotateInput2DCameraNode.cpp, строка 368 · function

```
void UE::Cameras::FAutoRotateInput2DCameraDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 368–378

```
370 Если (bIsAutoRotating)
372   Вызывает Renderer.AddText(TEXT("rotating: %.3f -> %.3f"), InterpolationFactor, InterpolationTarget)
374 Иначе
376   Вызывает Renderer.AddText(TEXT("waiting: %.3fsec"), RemainingWaitTime)
```

<a id="sym-105967"></a>

## UAutoRotateInput2DCameraNode::UAutoRotateInput2DCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/AutoRotateInput2DCameraNode.cpp, строка 384 · function

```
UAutoRotateInput2DCameraNode::UAutoRotateInput2DCameraNode(const FObjectInitializer & ObjInit)
```

AST · строки 384–392

```
385 Инициализирует — : Super(ObjInit)
387 Вызывает AddNodeFlags(ECameraNodeFlags::CustomGetChildren)
389 Объявляет — UCriticalDamperValueInterpolator* DefaultInterpolator = ObjInit.CreateDefaultSubobject<UCriticalDamperValueInterpolator>(this, "Interpolator");
390 Записывает в DefaultInterpolator->DampingFactor значение 10.f
391 Записывает в Interpolator значение DefaultInterpolator
```

<a id="sym-105968"></a>

## UAutoRotateInput2DCameraNode::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/AutoRotateInput2DCameraNode.cpp, строка 394 · function

```
FCameraNodeChildrenView UAutoRotateInput2DCameraNode::OnGetChildren()
```

Возвращает результат FCameraNodeChildrenView с аргументами { InputNode }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 394–397

```
396 Возвращает FCameraNodeChildrenView({ InputNode })
```

<a id="sym-105969"></a>

## UAutoRotateInput2DCameraNode::OnBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/AutoRotateInput2DCameraNode.cpp, строка 399 · function

```
void UAutoRotateInput2DCameraNode::OnBuild(FCameraObjectBuildContext & BuildContext)
```

AST · строки 399–405

```
401 Объявляет — using namespace UE::Cameras;
402 Объявляет — const FBuiltInCameraVariables& BuiltInVariables = FBuiltInCameraVariables::Get();
403 Вызывает BuildContext.AllocationInfo.VariableTableInfo.VariableDefinitions.Add(BuiltInVariables.ControlRotationDefinition)
404 Вызывает BuildContext.AllocationInfo.VariableTableInfo.VariableDefinitions.Add(BuiltInVariables.FreezeControlRotationDefinition)
```

<a id="sym-105970"></a>

## UAutoRotateInput2DCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/AutoRotateInput2DCameraNode.cpp, строка 407 · function

```
FCameraNodeEvaluatorPtr UAutoRotateInput2DCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 407–411

```
409 Объявляет — using namespace UE::Cameras;
410 Возвращает Builder.BuildEvaluator<FAutoRotateInput2DCameraNodeEvaluator>()
```

<a id="sym-105971"></a>

## UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/CameraRigInput1DSlot.cpp, строка 20 · function

```
UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR(FCameraRigInput1DSlotEvaluator)
```

Передаёт управление SetNodeEvaluatorFlags с аргументами  ECameraNodeEvaluatorFlags::NeedsParameterUpdate | ECameraNodeEvaluatorFlags::NeedsSerialize | ECameraNodeEvaluatorFlags::SupportsOperations. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 20–28

```
24 Вызывает SetNodeEvaluatorFlags( ECameraNodeEvaluatorFlags::NeedsParameterUpdate | ECameraNodeEvaluatorFlags::NeedsSerialize | ECameraNodeEvaluatorFlags::SupportsOperations)
```

<a id="sym-105972"></a>

## UE::Cameras::FCameraRigInput1DSlotEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/CameraRigInput1DSlot.cpp, строка 30 · function

```
void UE::Cameras::FCameraRigInput1DSlotEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 30–45

```
32 Объявляет — const UCameraRigInput1DSlot* SlotNode = GetCameraNodeAs<UCameraRigInput1DSlot>();
34 Вызывает RevertAxisReader.Initialize(SlotNode->RevertAxis)
35 Вызывает SpeedReader.Initialize(SlotNode->Speed)
37 Записывает в DeltaInputValue значение 0.f
38 Записывает в InputValue значение 0.f
40 Если (SlotNode->GetVariableID().IsValid() && Params.LastActiveCameraRigInfo.LastResult)
42   Объявляет — const FCameraVariableTable& LastActiveRigVariableTable = Params.LastActiveCameraRigInfo.LastResult->VariableTable;
43   Вызывает LastActiveRigVariableTable.TryGetValue<double>(SlotNode->GetVariableID(), InputValue)
```

<a id="sym-105973"></a>

## UE::Cameras::FCameraRigInput1DSlotEvaluator::OnUpdateParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/CameraRigInput1DSlot.cpp, строка 47 · function

```
void UE::Cameras::FCameraRigInput1DSlotEvaluator::OnUpdateParameters(const FCameraBlendedParameterUpdateParams & Params,FCameraBlendedParameterUpdateResult & OutResult)
```

AST · строки 47–55

```
49 Объявляет — const UCameraRigInput1DSlot* SlotNode = GetCameraNodeAs<UCameraRigInput1DSlot>();
50 Если (SlotNode->bIsPreBlended)
52   Объявляет — const double Speed = SpeedReader.Get(OutResult.VariableTable);
53   Вызывает OutResult.VariableTable.SetValue<double>(SlotNode->GetSpeedVariableID(), Speed)
```

<a id="sym-105974"></a>

## UE::Cameras::FCameraRigInput1DSlotEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/CameraRigInput1DSlot.cpp, строка 57 · function

```
void UE::Cameras::FCameraRigInput1DSlotEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 57–87

```
59 Объявляет — const UCameraRigInput1DSlot* SlotNode = GetCameraNodeAs<UCameraRigInput1DSlot>();
61 Если (!bIsLockedThisFrame)
63   Объявляет — const double Speed = SlotNode->bIsPreBlended ? OutResult.VariableTable.GetValue<double>(SlotNode->GetSpeedVariableID()) : SpeedReader.Get(OutResult.VariableTable);
68   Объявляет — double FinalDelta(DeltaInputValue * Speed * Params.DeltaTime);
70   Если (bIsAccumulated)
72     Обновляет InputValue операцией += с FinalDelta
74   Иначе
76     Записывает в InputValue значение FinalDelta
79   Записывает в InputValue значение SlotNode->Normalize.NormalizeValue(InputValue)
81   Записывает в InputValue значение SlotNode->Clamp.ClampValue(InputValue)
84 Вызывает OutResult.VariableTable.SetValue<double>(SlotNode->GetVariableID(), InputValue)
86 Записывает в bIsLockedThisFrame значение false
```

<a id="sym-105975"></a>

## UE::Cameras::FCameraRigInput1DSlotEvaluator::OnExecuteOperation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/CameraRigInput1DSlot.cpp, строка 89 · function

```
void UE::Cameras::FCameraRigInput1DSlotEvaluator::OnExecuteOperation(const FCameraOperationParams & Params,FCameraOperation & Operation)
```

AST · строки 89–104

```
91 Если (FSingleValueCameraOperation* YawPitchOp = Operation.CastOperation<FSingleValueCameraOperation>())
93   Объявляет — const UCameraRigInput1DSlot* SlotNode = GetCameraNodeAs<UCameraRigInput1DSlot>();
95   Объявляет — double MinValue, MaxValue;
96   Вызывает SlotNode->Clamp.GetEffectiveClamping(MinValue, MaxValue)
98   Записывает в InputValue значение YawPitchOp->Value.Apply(InputValue, MinValue, MaxValue)
100 Иначе
100   Если (FLockUserInputCameraOperation* LockOp = Operation.CastOperation<FLockUserInputCameraOperation>())
102     Записывает в bIsLockedThisFrame значение LockOp->bLockThisFrame
```

<a id="sym-105976"></a>

## UE::Cameras::FCameraRigInput1DSlotEvaluator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/CameraRigInput1DSlot.cpp, строка 106 · function

```
void UE::Cameras::FCameraRigInput1DSlotEvaluator::OnSerialize(const FCameraNodeEvaluatorSerializeParams & Params,FArchive & Ar)
```

AST · строки 106–111

```
108 Вызывает Super::OnSerialize(Params, Ar)
110 Операция — Ar << DeltaInputValue
```

<a id="sym-105977"></a>

## UCameraRigInput1DSlot::PostLoad

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/CameraRigInput1DSlot.cpp, строка 115 · function

```
void UCameraRigInput1DSlot::PostLoad()
```

AST · строки 115–124

```
117 Если (!InputSlotParameters_DEPRECATED.bIsPreBlended)
119   Записывает в InputSlotParameters_DEPRECATED.bIsPreBlended значение true
120   Записывает в bIsPreBlended значение false
123 Вызывает Super::PostLoad()
```

<a id="sym-105978"></a>

## UCameraRigInput1DSlot::OnBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/CameraRigInput1DSlot.cpp, строка 126 · function

```
void UCameraRigInput1DSlot::OnBuild(FCameraObjectBuildContext & BuildContext)
```

AST · строки 126–163

```
128 Объявляет — using namespace UE::Cameras;
130 Объявляет — FCameraVariableDefinition VariableDefinition;
132 Если (BuiltInVariable != EBuiltInDoubleCameraVariable::None)
134   Записывает в VariableDefinition значение FBuiltInCameraVariables::Get().GetDefinition(BuiltInVariable)
136 Иначе
136   Если (CustomVariable.HasVariable())
138     Записывает в VariableDefinition значение CustomVariable.Variable->GetVariableDefinition()
140   Иначе
140     Если (bIsPreBlended)
142       Вызывает BuildContext.BuildLog.AddMessage( EMessageSeverity::Error, this, LOCTEXT("PreBlendedInputSlotRequiresVariable", "An input slot with pre-blend enabled must specify a variable (built-in or custom) " "to blend with other input slots"))
150 Если (VariableDefinition.IsValid())
152   Записывает в VariableDefinition.bIsInput значение true
154   Объявляет — FCameraVariableTableAllocationInfo& VariableTableInfo = BuildContext.AllocationInfo.VariableTableInfo;
155   Вызывает VariableTableInfo.VariableDefinitions.Add(VariableDefinition)
157   Объявляет — FCameraVariableDefinition SpeedVariableDefinition = VariableDefinition.CreateVariant(TEXT("Speed"));
158   Вызывает VariableTableInfo.VariableDefinitions.Add(SpeedVariableDefinition)
160   Записывает в VariableID значение VariableDefinition.VariableID
161   Записывает в SpeedVariableID значение SpeedVariableDefinition.VariableID
```

<a id="sym-105979"></a>

## UCameraRigInput1DSlot::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/CameraRigInput1DSlot.cpp, строка 165 · function

```
FCameraNodeEvaluatorPtr UCameraRigInput1DSlot::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 165–168

```
167 Возвращает Builder.BuildEvaluator<UE::Cameras::FCameraRigInput1DSlotEvaluator>()
```

<a id="sym-105980"></a>

## UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/CameraRigInput2DSlot.cpp, строка 20 · function

```
UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR(FCameraRigInput2DSlotEvaluator)
```

Передаёт управление SetNodeEvaluatorFlags с аргументами  ECameraNodeEvaluatorFlags::NeedsParameterUpdate | ECameraNodeEvaluatorFlags::NeedsSerialize | ECameraNodeEvaluatorFlags::SupportsOperations. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 20–28

```
24 Вызывает SetNodeEvaluatorFlags( ECameraNodeEvaluatorFlags::NeedsParameterUpdate | ECameraNodeEvaluatorFlags::NeedsSerialize | ECameraNodeEvaluatorFlags::SupportsOperations)
```

<a id="sym-105981"></a>

## UE::Cameras::FCameraRigInput2DSlotEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/CameraRigInput2DSlot.cpp, строка 30 · function

```
void UE::Cameras::FCameraRigInput2DSlotEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 30–46

```
32 Объявляет — const UCameraRigInput2DSlot* SlotNode = GetCameraNodeAs<UCameraRigInput2DSlot>();
34 Вызывает RevertAxisXReader.Initialize(SlotNode->RevertAxisX)
35 Вызывает RevertAxisYReader.Initialize(SlotNode->RevertAxisY)
36 Вызывает SpeedReader.Initialize(SlotNode->Speed)
38 Записывает в DeltaInputValue значение FVector2d::ZeroVector
39 Записывает в InputValue значение FVector2d::ZeroVector
41 Если (SlotNode->GetVariableID().IsValid() && Params.LastActiveCameraRigInfo.LastResult)
43   Объявляет — const FCameraVariableTable& LastActiveRigVariableTable = Params.LastActiveCameraRigInfo.LastResult->VariableTable;
44   Вызывает LastActiveRigVariableTable.TryGetValue<FVector2d>(SlotNode->GetVariableID(), InputValue)
```

<a id="sym-105982"></a>

## UE::Cameras::FCameraRigInput2DSlotEvaluator::OnUpdateParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/CameraRigInput2DSlot.cpp, строка 48 · function

```
void UE::Cameras::FCameraRigInput2DSlotEvaluator::OnUpdateParameters(const FCameraBlendedParameterUpdateParams & Params,FCameraBlendedParameterUpdateResult & OutResult)
```

AST · строки 48–56

```
50 Объявляет — const UCameraRigInput2DSlot* SlotNode = GetCameraNodeAs<UCameraRigInput2DSlot>();
51 Если (SlotNode->bIsPreBlended)
53   Объявляет — const FVector2d Speed = SpeedReader.Get(OutResult.VariableTable);
54   Вызывает OutResult.VariableTable.SetValue<FVector2d>(SlotNode->GetSpeedVariableID(), Speed)
```

<a id="sym-105983"></a>

## UE::Cameras::FCameraRigInput2DSlotEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/CameraRigInput2DSlot.cpp, строка 58 · function

```
void UE::Cameras::FCameraRigInput2DSlotEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 58–99

```
60 Объявляет — const UCameraRigInput2DSlot* SlotNode = GetCameraNodeAs<UCameraRigInput2DSlot>();
62 Если (!bIsLockedThisFrame)
64   Объявляет — const FVector2d Speed = SlotNode->bIsPreBlended ? OutResult.VariableTable.GetValue<FVector2d>(SlotNode->GetSpeedVariableID()) : SpeedReader.Get(OutResult.VariableTable);
69   Объявляет — FVector2d FinalDelta(DeltaInputValue.X * Speed.X * Params.DeltaTime, DeltaInputValue.Y * Speed.Y * Params.DeltaTime);
71   Если (RevertAxisXReader.Get(OutResult.VariableTable))
73     Записывает в FinalDelta.X значение -FinalDelta.X
75   Если (RevertAxisYReader.Get(OutResult.VariableTable))
77     Записывает в FinalDelta.Y значение -FinalDelta.Y
80   Если (bIsAccumulated)
82     Обновляет InputValue операцией += с FinalDelta
84   Иначе
86     Записывает в InputValue значение FinalDelta
89   Записывает в InputValue.X значение SlotNode->NormalizeX.NormalizeValue(InputValue.X)
90   Записывает в InputValue.Y значение SlotNode->NormalizeY.NormalizeValue(InputValue.Y)
92   Записывает в InputValue.X значение SlotNode->ClampX.ClampValue(InputValue.X)
93   Записывает в InputValue.Y значение SlotNode->ClampY.ClampValue(InputValue.Y)
96 Вызывает OutResult.VariableTable.SetValue<FVector2d>(SlotNode->GetVariableID(), InputValue)
98 Записывает в bIsLockedThisFrame значение false
```

<a id="sym-105984"></a>

## UE::Cameras::FCameraRigInput2DSlotEvaluator::OnExecuteOperation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/CameraRigInput2DSlot.cpp, строка 101 · function

```
void UE::Cameras::FCameraRigInput2DSlotEvaluator::OnExecuteOperation(const FCameraOperationParams & Params,FCameraOperation & Operation)
```

AST · строки 101–120

```
103 Если (FYawPitchCameraOperation* YawPitchOp = Operation.CastOperation<FYawPitchCameraOperation>())
105   Объявляет — const UCameraRigInput2DSlot* SlotNode = GetCameraNodeAs<UCameraRigInput2DSlot>();
107   Объявляет — double MinValueX, MaxValueX;
108   Вызывает SlotNode->ClampX.GetEffectiveClamping(MinValueX, MaxValueX)
110   Объявляет — double MinValueY, MaxValueY;
111   Вызывает SlotNode->ClampY.GetEffectiveClamping(MinValueY, MaxValueY)
113   Записывает в InputValue.X значение YawPitchOp->Yaw.Apply(InputValue.X, MinValueX, MaxValueX)
114   Записывает в InputValue.Y значение YawPitchOp->Pitch.Apply(InputValue.Y, MinValueY, MaxValueY)
116 Иначе
116   Если (FLockUserInputCameraOperation* LockOp = Operation.CastOperation<FLockUserInputCameraOperation>())
118     Записывает в bIsLockedThisFrame значение LockOp->bLockThisFrame
```

<a id="sym-105985"></a>

## UE::Cameras::FCameraRigInput2DSlotEvaluator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/CameraRigInput2DSlot.cpp, строка 122 · function

```
void UE::Cameras::FCameraRigInput2DSlotEvaluator::OnSerialize(const FCameraNodeEvaluatorSerializeParams & Params,FArchive & Ar)
```

AST · строки 122–127

```
124 Вызывает Super::OnSerialize(Params, Ar)
126 Операция — Ar << DeltaInputValue
```

<a id="sym-105986"></a>

## UCameraRigInput2DSlot::PostLoad

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/CameraRigInput2DSlot.cpp, строка 131 · function

```
void UCameraRigInput2DSlot::PostLoad()
```

AST · строки 131–140

```
133 Если (!InputSlotParameters_DEPRECATED.bIsPreBlended)
135   Записывает в InputSlotParameters_DEPRECATED.bIsPreBlended значение true
136   Записывает в bIsPreBlended значение false
139 Вызывает Super::PostLoad()
```

<a id="sym-105987"></a>

## UCameraRigInput2DSlot::OnBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/CameraRigInput2DSlot.cpp, строка 142 · function

```
void UCameraRigInput2DSlot::OnBuild(FCameraObjectBuildContext & BuildContext)
```

AST · строки 142–179

```
144 Объявляет — using namespace UE::Cameras;
146 Объявляет — FCameraVariableDefinition VariableDefinition;
148 Если (BuiltInVariable != EBuiltInVector2dCameraVariable::None)
150   Записывает в VariableDefinition значение FBuiltInCameraVariables::Get().GetDefinition(BuiltInVariable)
152 Иначе
152   Если (CustomVariable.HasVariable())
154     Записывает в VariableDefinition значение CustomVariable.Variable->GetVariableDefinition()
156   Иначе
156     Если (bIsPreBlended)
158       Вызывает BuildContext.BuildLog.AddMessage( EMessageSeverity::Error, this, LOCTEXT("PreBlendedInputSlotRequiresVariable", "An input slot with pre-blend enabled must specify a variable (built-in or custom) " "to blend with other input slots"))
166 Если (VariableDefinition.IsValid())
168   Записывает в VariableDefinition.bIsInput значение true
170   Объявляет — FCameraVariableTableAllocationInfo& VariableTableInfo = BuildContext.AllocationInfo.VariableTableInfo;
171   Вызывает VariableTableInfo.VariableDefinitions.Add(VariableDefinition)
173   Объявляет — FCameraVariableDefinition SpeedVariableDefinition = VariableDefinition.CreateVariant(TEXT("Speed"));
174   Вызывает VariableTableInfo.VariableDefinitions.Add(SpeedVariableDefinition)
176   Записывает в VariableID значение VariableDefinition.VariableID
177   Записывает в SpeedVariableID значение SpeedVariableDefinition.VariableID
```

<a id="sym-105988"></a>

## UCameraRigInput2DSlot::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/CameraRigInput2DSlot.cpp, строка 181 · function

```
FCameraNodeEvaluatorPtr UCameraRigInput2DSlot::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 181–184

```
183 Возвращает Builder.BuildEvaluator<UE::Cameras::FCameraRigInput2DSlotEvaluator>()
```

<a id="sym-105989"></a>

## FCameraParameterClamping::ClampValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/CameraRigInputSlotTypes.cpp, строка 9 · function

```
double FCameraParameterClamping::ClampValue(double Value) const
```

AST · строки 9–20

```
11 Если (bClampMin && Value < MinValue)
13   Записывает в Value значение MinValue
15 Если (bClampMax && Value > MaxValue)
17   Записывает в Value значение MaxValue
19 Возвращает Value
```

<a id="sym-105990"></a>

## FCameraParameterClamping::GetEffectiveClamping

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/CameraRigInputSlotTypes.cpp, строка 22 · function

```
void FCameraParameterClamping::GetEffectiveClamping(double & OutMinValue,double & OutMaxValue) const
```

AST · строки 22–26

```
24 Записывает в OutMinValue значение bClampMin ? MinValue : TNumericLimits<double>::Lowest()
25 Записывает в OutMaxValue значение bClampMax ? MaxValue : TNumericLimits<double>::Max()
```

<a id="sym-105991"></a>

## FCameraParameterNormalization::NormalizeValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/CameraRigInputSlotTypes.cpp, строка 28 · function

```
double FCameraParameterNormalization::NormalizeValue(double Value) const
```

AST · строки 28–39

```
30 Если (bNormalize)
32   Записывает в Value значение FMath::Fmod(Value, MaxValue)
33   Если (Value < 0.0)
35     Обновляет Value операцией += с MaxValue
38 Возвращает Value
```

<a id="sym-105992"></a>

## UE::Cameras::FDrivenControlRotationHelperService::AddMonitoredContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/DrivenControlRotationCameraNode.cpp, строка 26 · prototype

```
void UE::Cameras::FDrivenControlRotationHelperService::AddMonitoredContext(TSharedPtr<const FCameraEvaluationContext> InContext)
```

[Разбор связанной реализации](symbols-0106.md#sym-106000)

<a id="sym-105993"></a>

## UE::Cameras::FDrivenControlRotationHelperService::RemoveMonitoredContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/DrivenControlRotationCameraNode.cpp, строка 27 · prototype

```
void UE::Cameras::FDrivenControlRotationHelperService::RemoveMonitoredContext(TSharedPtr<const FCameraEvaluationContext> InContext)
```

[Разбор связанной реализации](symbols-0107.md#sym-106001)

<a id="sym-105994"></a>

## UE::Cameras::FDrivenControlRotationHelperService::GetCachedControlRotation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/DrivenControlRotationCameraNode.cpp, строка 29 · prototype

```
FRotator3d UE::Cameras::FDrivenControlRotationHelperService::GetCachedControlRotation(TSharedPtr<const FCameraEvaluationContext> InContext) const
```

[Разбор связанной реализации](symbols-0107.md#sym-106002)

<a id="sym-105995"></a>

## UE::Cameras::FDrivenControlRotationHelperService::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/DrivenControlRotationCameraNode.cpp, строка 34 · prototype

```
void UE::Cameras::FDrivenControlRotationHelperService::OnInitialize(const FCameraEvaluationServiceInitializeParams & Params)
```

Комментарий исходника

```
FCameraEvaluationService interface.
```

<a id="sym-105996"></a>

## UE::Cameras::FDrivenControlRotationHelperService::OnPreUpdate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/DrivenControlRotationCameraNode.cpp, строка 35 · prototype

```
void UE::Cameras::FDrivenControlRotationHelperService::OnPreUpdate(const FCameraEvaluationServiceUpdateParams & Params,FCameraEvaluationServiceUpdateResult & OutResult)
```

[Разбор связанной реализации](symbols-0106.md#sym-105999)

<a id="sym-105997"></a>

## UE::Cameras::FDrivenControlRotationHelperService::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/DrivenControlRotationCameraNode.cpp, строка 38 · prototype

```
void UE::Cameras::FDrivenControlRotationHelperService::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

Реализация для этой записи пока не установлена.

<a id="sym-105998"></a>

## UE::Cameras::UE_DEFINE_CAMERA_EVALUATION_SERVICE

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/DrivenControlRotationCameraNode.cpp, строка 54 · function

```
UE::Cameras::UE_DEFINE_CAMERA_EVALUATION_SERVICE(FDrivenControlRotationHelperService)
```

Передаёт управление SetEvaluationServiceFlags с аргументами ECameraEvaluationServiceFlags::NeedsPreUpdate. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 54–59

```
58 Вызывает SetEvaluationServiceFlags(ECameraEvaluationServiceFlags::NeedsPreUpdate)
```

<a id="sym-105999"></a>

## UE::Cameras::FDrivenControlRotationHelperService::OnPreUpdate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/DrivenControlRotationCameraNode.cpp, строка 61 · function

```
void UE::Cameras::FDrivenControlRotationHelperService::OnPreUpdate(const FCameraEvaluationServiceUpdateParams & Params,FCameraEvaluationServiceUpdateResult & OutResult)
```

AST · строки 61–75

```
63 Цикл — for (auto It = MonitoredContexts.CreateIterator(); It; ++It)
65   Операция — FMonitoredContext& MonitoredContext(It->Value)
66   Если (APlayerController* PlayerController = MonitoredContext.WeakPlayerController.Get())
68     Записывает в MonitoredContext.CachedControlRotation значение PlayerController->GetControlRotation()
70   Иначе
72     Вызывает It.RemoveCurrent()
```

<a id="sym-106000"></a>

## UE::Cameras::FDrivenControlRotationHelperService::AddMonitoredContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/DrivenControlRotationCameraNode.cpp, строка 77 · function

```
void UE::Cameras::FDrivenControlRotationHelperService::AddMonitoredContext(TSharedPtr<const FCameraEvaluationContext> InContext)
```

AST · строки 77–92

```
79 Если (FMonitoredContext* ExistingEntry = MonitoredContexts.Find(InContext))
81   Операция — ++ExistingEntry->MonitoringRequests
82   Завершает вызов без значения
85 Если (APlayerController* PlayerController = InContext->GetPlayerController())
87   Объявляет — FMonitoredContext& NewEntry = MonitoredContexts.Add(InContext);
88   Записывает в NewEntry.WeakPlayerController значение PlayerController
89   Записывает в NewEntry.CachedControlRotation значение PlayerController->GetControlRotation()
90   Записывает в NewEntry.MonitoringRequests значение 1
```

