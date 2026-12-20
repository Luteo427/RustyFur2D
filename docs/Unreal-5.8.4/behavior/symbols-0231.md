# Записи 230001–231000

[По модулям](README.md) · [Предыдущий том](symbols-0230.md) · [Следующий том](symbols-0232.md)

<a id="sym-230001"></a>

## UDaySequence::IsFilterSupportedImpl

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequence.cpp, строка 206 · function

```
bool UDaySequence::IsFilterSupportedImpl(const FString & InFilterName) const
```

AST · строки 206–213

```
208 Объявляет — static const TArray<FString> SupportedFilters = { TEXT("Audio"), TEXT("Folder") };
212 Возвращает SupportedFilters.Contains(InFilterName)
```

<a id="sym-230002"></a>

## UDaySequence::GetAssetRegistryTags

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequence.cpp, строка 215 · function

```
void UDaySequence::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 215–225

```
217 Ветка препроцессора — #if WITH_EDITORONLY_DATA
218   Если (DirectorBlueprint)
220     Вызывает DirectorBlueprint->GetAssetRegistryTags(Context)
224 Вызывает Super::GetAssetRegistryTags(Context)
```

<a id="sym-230003"></a>

## UDaySequence::PostDuplicate

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequence.cpp, строка 228 · function

```
void UDaySequence::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 228–253

```
230 Вызывает Super::PostDuplicate(bDuplicateForPIE)
232 Ветка препроцессора — #if WITH_EDITORONLY_DATA
233   Если (DirectorBlueprint)
235     Записывает в DirectorClass значение DirectorBlueprint->GeneratedClass.Get()
238     Вызывает DirectorBlueprint->OnCompiled().RemoveAll(this)
239     Вызывает DirectorBlueprint->OnCompiled().AddUObject(this, &UDaySequence::OnDirectorRecompiled)
241   Иначе
243     Записывает в DirectorClass значение nullptr
247 Ветка препроцессора — #if WITH_EDITOR
248   Если (PostDuplicateEvent.IsBound())
250     Вызывает PostDuplicateEvent.Execute(this)
```

<a id="sym-230004"></a>

## UDaySequence::PostLoad

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequence.cpp, строка 255 · function

```
void UDaySequence::PostLoad()
```

AST · строки 255–313

```
257 Вызывает Super::PostLoad()
259 Ветка препроцессора — #if WITH_EDITORONLY_DATA
260   Вызывает BindingReferences.PerformLegacyFixup()
263 Ветка препроцессора — #if WITH_EDITOR
264   Если (!DirectorBlueprint)
266     Объявляет — UBlueprint* PhantomDirector = FindObject<UBlueprint>(this, TEXT("SequenceDirector"));
267     Если (!ensureMsgf(!PhantomDirector, TEXT("Phantom sequence director found in sequence '%s' which has a nullptr DirectorBlueprint. Re-assigning to prevent future crash."), *GetName()))
269       Записывает в DirectorBlueprint значение PhantomDirector
273   Если (DirectorBlueprint)
275     Вызывает DirectorBlueprint->ClearFlags(RF_Standalone)
278     Вызывает DirectorBlueprint->OnCompiled().RemoveAll(this)
279     Вызывает DirectorBlueprint->OnCompiled().AddUObject(this, &UDaySequence::OnDirectorRecompiled)
281     Если (DirectorBlueprint->Rename(*GetDirectorBlueprintName(), nullptr, (REN_NonTransactional | REN_DoNotDirty | REN_Test)))
283       Вызывает DirectorBlueprint->Rename(*GetDirectorBlueprintName(), nullptr, (REN_NonTransactional | REN_DoNotDirty))
287   Объявляет — TSet<FGuid> InvalidSpawnables;
289   Цикл — for (int32 Index = 0; Index < MovieScene->GetSpawnableCount(); ++Index)
291     Объявляет — FMovieSceneSpawnable& Spawnable = MovieScene->GetSpawnable(Index);
292     Если (!Spawnable.GetObjectTemplate())
294       Если (Spawnable.GeneratedClass_DEPRECATED && Spawnable.GeneratedClass_DEPRECATED->ClassGeneratedBy)
296         Объявляет — const FName TemplateName = MakeUniqueObjectName(MovieScene, UObject::StaticClass(), Spawnable.GeneratedClass_DEPRECATED->ClassGeneratedBy->GetFName());
298         Объявляет — UObject* NewTemplate = NewObject<UObject>(MovieScene, Spawnable.GeneratedClass_DEPRECATED->GetSuperClass(), TemplateName);
299         Если (NewTemplate)
301           Вызывает Spawnable.CopyObjectTemplate(*NewTemplate, *this)
306     Если (!Spawnable.GetObjectTemplate())
308       Вызывает InvalidSpawnables.Add(Spawnable.GetGuid())
309       Вызывает UE_LOGF(LogDaySequence, Warning, "Spawnable '%ls' with ID '%ls' does not have a valid object template", *Spawnable.GetName(), *Spawnable.GetGuid().ToString())
```

<a id="sym-230005"></a>

## UDaySequence::PostInitProperties

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequence.cpp, строка 315 · function

```
void UDaySequence::PostInitProperties()
```

AST · строки 315–336

```
317 Вызывает Super::PostInitProperties()
319 Ветка препроцессора — #if WITH_EDITOR
320   Если (MovieScene)
323     Объявляет — TSet<FGuid> ValidObjectBindings;
324     Цикл — for (int32 Index = 0; Index < MovieScene->GetSpawnableCount(); ++Index)
326       Вызывает ValidObjectBindings.Add(MovieScene->GetSpawnable(Index).GetGuid())
328     Цикл — for (int32 Index = 0; Index < MovieScene->GetPossessableCount(); ++Index)
330       Вызывает ValidObjectBindings.Add(MovieScene->GetPossessable(Index).GetGuid())
333     Вызывает BindingReferences.RemoveInvalidBindings(ValidObjectBindings)
```

<a id="sym-230006"></a>

## UDaySequence::Rename

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequence.cpp, строка 338 · function

```
bool UDaySequence::Rename(const TCHAR * NewName,UObject * NewOuter,ERenameFlags Flags)
```

AST · строки 338–350

```
340 Объявляет — bool bRetVal = Super::Rename(NewName, NewOuter, Flags);
342 Ветка препроцессора — #if WITH_EDITOR
343   Если (DirectorBlueprint)
345     Вызывает DirectorBlueprint->Rename(*GetDirectorBlueprintName(), this, Flags)
349 Возвращает bRetVal
```

<a id="sym-230007"></a>

## UDaySequence::BindPossessableObject

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequence.cpp, строка 352 · function

```
void UDaySequence::BindPossessableObject(const FGuid & ObjectId,UObject & PossessedObject,UObject * Context)
```

AST · строки 352–358

```
354 Если (Context)
356   Вызывает BindingReferences.AddBinding(ObjectId, &PossessedObject, Context)
```

<a id="sym-230008"></a>

## UDaySequence::CanPossessObject

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequence.cpp, строка 360 · function

```
bool UDaySequence::CanPossessObject(UObject & Object,UObject * InPlaybackContext) const
```

AST · строки 360–363

```
362 Возвращает Object.IsA<AActor>() || Object.IsA<UActorComponent>() || Object.IsA<UAnimInstance>()
```

<a id="sym-230009"></a>

## UDaySequence::LocateBoundObjects

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequence.cpp, строка 365 · function

```
void UDaySequence::LocateBoundObjects(const FGuid & ObjectId,UObject * Context,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

Передаёт управление BindingReferences.ResolveBinding с аргументами ObjectId, Context, OutObjects. Сам вызов записан как отдельная инструкция.

AST · строки 365–368

```
367 Вызывает BindingReferences.ResolveBinding(ObjectId, Context, OutObjects)
```

<a id="sym-230010"></a>

## UDaySequence::FindBindingFromObject

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequence.cpp, строка 370 · function

```
FGuid UDaySequence::FindBindingFromObject(UObject * InObject,TSharedRef<const FSharedPlaybackState> SharedPlaybackState) const
```

AST · строки 370–381

```
372 Если (InObject)
374   Если (FMovieSceneEvaluationState* EvaluationState = SharedPlaybackState->FindCapability<FMovieSceneEvaluationState>())
376     Объявляет — FMovieSceneSequenceID SequenceID = EvaluationState->FindSequenceId(this);
377     Возвращает EvaluationState->FindCachedObjectId(*InObject, SequenceID, SharedPlaybackState)
380 Возвращает FGuid()
```

<a id="sym-230011"></a>

## UDaySequence::GatherExpiredObjects

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequence.cpp, строка 383 · function

```
void UDaySequence::GatherExpiredObjects(const FMovieSceneObjectCache & InObjectCache,TArray<FGuid> & OutInvalidIDs) const
```

AST · строки 383–396

```
385 Перебор — for (const FGuid& ObjectId : BindingReferences.GetBoundAnimInstances())
387   Перебор — for (TWeakObjectPtr<> WeakObject : InObjectCache.IterateBoundObjects(ObjectId))
389     Объявляет — UAnimInstance* AnimInstance = Cast<UAnimInstance>(WeakObject.Get());
390     Если (!AnimInstance || !AnimInstance->GetOwningComponent() || AnimInstance->GetOwningComponent()->GetAnimInstance() != AnimInstance)
392       Вызывает OutInvalidIDs.Add(ObjectId)
```

<a id="sym-230012"></a>

## UDaySequence::GetMovieScene

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequence.cpp, строка 398 · function

```
UMovieScene * UDaySequence::GetMovieScene() const
```

AST · строки 398–401

```
400 Возвращает MovieScene
```

<a id="sym-230013"></a>

## UDaySequence::GetParentObject

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequence.cpp, строка 403 · function

```
UObject * UDaySequence::GetParentObject(UObject * Object) const
```

AST · строки 403–419

```
405 Если (UActorComponent* Component = Cast<UActorComponent>(Object))
407   Возвращает Component->GetOwner()
410 Если (UAnimInstance* AnimInstance = Cast<UAnimInstance>(Object))
412   Если (AnimInstance->GetWorld())
414     Возвращает AnimInstance->GetOwningComponent()
418 Возвращает nullptr
```

<a id="sym-230014"></a>

## UDaySequence::AllowsSpawnableObjects

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequence.cpp, строка 421 · function

```
bool UDaySequence::AllowsSpawnableObjects() const
```

AST · строки 421–430

```
423 Ветка препроцессора — #if WITH_EDITOR
424   Если (!UMovieScene::IsTrackClassAllowed(UMovieSceneSpawnTrack::StaticClass()))
426     Возвращает false
429 Возвращает true
```

<a id="sym-230015"></a>

## UDaySequence::CanRebindPossessable

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequence.cpp, строка 432 · function

```
bool UDaySequence::CanRebindPossessable(const FMovieScenePossessable & InPossessable) const
```

AST · строки 432–435

```
434 Возвращает !InPossessable.GetParent().IsValid()
```

<a id="sym-230016"></a>

## UDaySequence::UnbindPossessableObjects

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequence.cpp, строка 437 · function

```
void UDaySequence::UnbindPossessableObjects(const FGuid & ObjectId)
```

Передаёт управление BindingReferences.RemoveBinding с аргументами ObjectId. Сам вызов записан как отдельная инструкция.

AST · строки 437–440

```
439 Вызывает BindingReferences.RemoveBinding(ObjectId)
```

<a id="sym-230017"></a>

## UDaySequence::UnbindObjects

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequence.cpp, строка 442 · function

```
void UDaySequence::UnbindObjects(const FGuid & ObjectId,const TArray<UObject * > & InObjects,UObject * InContext)
```

Передаёт управление BindingReferences.RemoveObjects с аргументами ObjectId, InObjects, InContext. Сам вызов записан как отдельная инструкция.

AST · строки 442–445

```
444 Вызывает BindingReferences.RemoveObjects(ObjectId, InObjects, InContext)
```

<a id="sym-230018"></a>

## UDaySequence::UnbindInvalidObjects

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequence.cpp, строка 447 · function

```
void UDaySequence::UnbindInvalidObjects(const FGuid & ObjectId,UObject * InContext)
```

Передаёт управление BindingReferences.RemoveInvalidObjects с аргументами ObjectId, InContext. Сам вызов записан как отдельная инструкция.

AST · строки 447–450

```
449 Вызывает BindingReferences.RemoveInvalidObjects(ObjectId, InContext)
```

<a id="sym-230019"></a>

## UDaySequence::GetDirectorBlueprint

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequence.cpp, строка 454 · function

```
UBlueprint * UDaySequence::GetDirectorBlueprint() const
```

AST · строки 454–457

```
456 Возвращает DirectorBlueprint
```

<a id="sym-230020"></a>

## UDaySequence::GetDirectorBlueprintName

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequence.cpp, строка 459 · function

```
FString UDaySequence::GetDirectorBlueprintName() const
```

AST · строки 459–462

```
461 Возвращает GetDisplayName().ToString() + "_DirectorBP"
```

<a id="sym-230021"></a>

## UDaySequence::SetDirectorBlueprint

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequence.cpp, строка 464 · function

```
void UDaySequence::SetDirectorBlueprint(UBlueprint * NewDirectorBlueprint)
```

AST · строки 464–484

```
466 Если (DirectorBlueprint)
468   Вызывает DirectorBlueprint->OnCompiled().RemoveAll(this)
471 Записывает в DirectorBlueprint значение NewDirectorBlueprint
473 Если (DirectorBlueprint)
475   Записывает в DirectorClass значение NewDirectorBlueprint->GeneratedClass.Get()
476   Вызывает DirectorBlueprint->OnCompiled().AddUObject(this, &UDaySequence::OnDirectorRecompiled)
478 Иначе
480   Записывает в DirectorClass значение nullptr
483 Вызывает MarkAsChanged()
```

<a id="sym-230022"></a>

## UDaySequence::OnDirectorRecompiled

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequence.cpp, строка 486 · function

```
void UDaySequence::OnDirectorRecompiled(UBlueprint * InCompiledBlueprint)
```

AST · строки 486–492

```
488 Вызывает ensure(InCompiledBlueprint == DirectorBlueprint)
489 Записывает в DirectorClass значение DirectorBlueprint->GeneratedClass.Get()
491 Вызывает MarkAsChanged()
```

<a id="sym-230023"></a>

## UDaySequence::FindOrAddBinding

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequence.cpp, строка 494 · function

```
FGuid UDaySequence::FindOrAddBinding(UObject * InObject)
```

AST · строки 494–579

```
496 Объявляет — using namespace UE::MovieScene;
498 Объявляет — UObject* PlaybackContext = InObject ? InObject->GetWorld() : nullptr;
499 Если (!InObject || !PlaybackContext)
501   Возвращает FGuid()
504 Объявляет — AActor* Actor = Cast<AActor>(InObject);
508 Если (Actor && Actor->ActorHasTag("SequencerActor"))
510   Объявляет — TOptional<FMovieSceneSpawnableAnnotation> Annotation = FMovieSceneSpawnableAnnotation::Find(Actor);
511   Если (Annotation.IsSet() && Annotation->OriginatingSequence == this)
513     Возвращает Annotation->ObjectBindingID
516   Вызывает UE_LOGF(LogDaySequence, Error, "Unable to possess object '%ls' since it is, or is part of a spawnable that is not in this sequence.", *InObject->GetName())
517   Возвращает FGuid()
520 Объявляет — UObject* ParentObject = GetParentObject(InObject);
521 Объявляет — FGuid ParentGuid = ParentObject ? FindOrAddBinding(ParentObject) : FGuid();
523 Если (ParentObject && !ParentGuid.IsValid())
525   Вызывает UE_LOGF(LogDaySequence, Error, "Unable to possess object '%ls' because it's parent could not be bound.", *InObject->GetName())
526   Возвращает FGuid()
531 Объявляет — FSharedPlaybackStateCreateParams CreateParams;
532 Записывает в CreateParams.PlaybackContext значение PlaybackContext
533 Объявляет — TSharedRef<FSharedPlaybackState> TransientPlaybackState = MakeShared<FSharedPlaybackState>(*this, CreateParams);
535 Объявляет — FMovieSceneEvaluationState State;
536 Вызывает TransientPlaybackState->AddCapabilityRaw(&State)
537 Вызывает State.AssignSequence(MovieSceneSequenceID::Root, *this, TransientPlaybackState)
539 Объявляет — FGuid ExistingID = State.FindObjectId(*InObject, MovieSceneSequenceID::Root, TransientPlaybackState);
540 Если (ExistingID.IsValid())
542   Возвращает ExistingID
547 Если (!CanPossessObject(*InObject, PlaybackContext))
549   Возвращает FGuid()
552 Объявляет — FString NewName = Actor ? Actor->GetActorLabel() : InObject->GetName();
554 Объявляет — const FGuid NewGuid = MovieScene->AddPossessable(NewName, InObject->GetClass());
557 Объявляет — UObject* BindingContext = ParentObject && AreParentContextsSignificant() ? ParentObject : PlaybackContext;
560 Если (ParentGuid.IsValid())
562   Объявляет — FMovieScenePossessable* ChildPossessable = MovieScene->FindPossessable(NewGuid);
563   Если (ensure(ChildPossessable))
565     Вызывает ChildPossessable->SetParent(ParentGuid, MovieScene)
568   Объявляет — FMovieSceneSpawnable* ParentSpawnable = MovieScene->FindSpawnable(ParentGuid);
569   Если (ParentSpawnable)
571     Вызывает ParentSpawnable->AddChildPossessable(NewGuid)
575 Вызывает BindPossessableObject(NewGuid, *InObject, BindingContext)
577 Возвращает NewGuid
```

<a id="sym-230024"></a>

## UDaySequence::CreatePossessable

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequence.cpp, строка 581 · function

```
FGuid UDaySequence::CreatePossessable(UObject * ObjectToPossess)
```

Возвращает результат FindOrAddBinding с аргументами ObjectToPossess. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 581–584

```
583 Возвращает FindOrAddBinding(ObjectToPossess)
```

<a id="sym-230025"></a>

## UDaySequence::CreateSpawnable

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequence.cpp, строка 586 · function

```
FGuid UDaySequence::CreateSpawnable(UObject * ObjectToSpawn)
```

AST · строки 586–621

```
588 Если (!MovieScene || !ObjectToSpawn)
590   Возвращает FGuid()
593 Объявляет — TArray<TSharedRef<IMovieSceneObjectSpawner>> ObjectSpawners;
596 Объявляет — FDaySequenceModule& DaySequenceModule = FModuleManager::LoadModuleChecked<FDaySequenceModule>("DaySequence");
597 Вызывает DaySequenceModule.GenerateObjectSpawners(ObjectSpawners)
600 Перебор — for (TSharedRef<IMovieSceneObjectSpawner> Spawner : ObjectSpawners)
602   Объявляет — TValueOrError<FNewSpawnable, FText> Result = Spawner->CreateNewSpawnableType(*ObjectToSpawn, *MovieScene, nullptr);
603   Если (Result.IsValid())
605     Объявляет — FNewSpawnable& NewSpawnable = Result.GetValue();
607     Записывает в NewSpawnable.Name значение MovieSceneHelpers::MakeUniqueSpawnableName(MovieScene, NewSpawnable.Name)
609     Объявляет — FGuid NewGuid = MovieScene->AddSpawnable(NewSpawnable.Name, *NewSpawnable.ObjectTemplate);
611     Объявляет — UMovieSceneSpawnTrack* NewSpawnTrack = MovieScene->AddTrack<UMovieSceneSpawnTrack>(NewGuid);
612     Если (NewSpawnTrack)
614       Вызывает NewSpawnTrack->AddSection(*NewSpawnTrack->CreateNewSection())
616     Возвращает NewGuid
620 Возвращает FGuid()
```

<a id="sym-230026"></a>

## UDaySequence::CreateDirectorInstance

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequence.cpp, строка 625 · function

```
UObject * UDaySequence::CreateDirectorInstance(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,FMovieSceneSequenceID SequenceID)
```

AST · строки 625–654

```
627 Объявляет — UObject* DirectorOuter = SharedPlaybackState->GetPlaybackContext();
629 Объявляет — UDaySequencePlayer* DaySequencePlayer = nullptr;
630 Объявляет — IMovieScenePlayer* OptionalPlayer = UE::MovieScene::FPlayerIndexPlaybackCapability::GetPlayer(SharedPlaybackState);
631 Если (ensure(OptionalPlayer))
633   Записывает в DaySequencePlayer значение Cast<UDaySequencePlayer>(OptionalPlayer->AsUObject())
636 Если (DirectorClass && DirectorOuter && DirectorClass->IsChildOf(UDaySequenceDirector::StaticClass()))
638   Объявляет — FName DirectorName = NAME_None;
640   Ветка препроцессора — #if WITH_EDITOR
642     Записывает в DirectorName значение MakeUniqueObjectName(DirectorOuter, DirectorClass, *(GetFName().ToString() + TEXT("_Director")))
645   Объявляет — UDaySequenceDirector* NewDirector = NewObject<UDaySequenceDirector>(DirectorOuter, DirectorClass, DirectorName, RF_Transient);
646   Записывает в NewDirector->SubSequenceID значение SequenceID.GetInternalValue()
647   Записывает в NewDirector->Player значение DaySequencePlayer
648   Записывает в NewDirector->MovieScenePlayerIndex значение OptionalPlayer ? OptionalPlayer->GetUniqueIndex() : INDEX_NONE
649   Вызывает NewDirector->OnCreated()
650   Возвращает NewDirector
653 Возвращает nullptr
```

<a id="sym-230027"></a>

## UDaySequence::AddAssetUserData

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequence.cpp, строка 656 · function

```
void UDaySequence::AddAssetUserData(UAssetUserData * InUserData)
```

AST · строки 656–667

```
658 Если (InUserData != NULL)
660   Объявляет — UAssetUserData* ExistingData = GetAssetUserDataOfClass(InUserData->GetClass());
661   Если (ExistingData != NULL)
663     Вызывает AssetUserData.Remove(ExistingData)
665   Вызывает AssetUserData.Add(InUserData)
```

<a id="sym-230028"></a>

## UDaySequence::GetAssetUserDataOfClass

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequence.cpp, строка 669 · function

```
UAssetUserData * UDaySequence::GetAssetUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

AST · строки 669–680

```
671 Цикл — for (int32 DataIdx = 0; DataIdx < AssetUserData.Num(); DataIdx++)
673   Объявляет — UAssetUserData* Datum = AssetUserData[DataIdx];
674   Если (Datum != NULL && Datum->IsA(InUserDataClass))
676     Возвращает Datum
679 Возвращает NULL
```

<a id="sym-230029"></a>

## UDaySequence::RemoveUserDataOfClass

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequence.cpp, строка 682 · function

```
void UDaySequence::RemoveUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

AST · строки 682–693

```
684 Цикл — for (int32 DataIdx = 0; DataIdx < AssetUserData.Num(); DataIdx++)
686   Объявляет — UAssetUserData* Datum = AssetUserData[DataIdx];
687   Если (Datum != NULL && Datum->IsA(InUserDataClass))
689     Вызывает AssetUserData.RemoveAt(DataIdx)
690     Завершает вызов без значения
```

<a id="sym-230030"></a>

## UDaySequence::GetAssetUserDataArray

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequence.cpp, строка 695 · function

```
const TArray<UAssetUserData * > * UDaySequence::GetAssetUserDataArray() const
```

AST · строки 695–698

```
697 Возвращает &ToRawPtrTArrayUnsafe(AssetUserData)
```

<a id="sym-230031"></a>

## UE::DaySequence::FDaySequenceDebugEntry::FDaySequenceDebugEntry

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 50 · function

```
UE::DaySequence::FDaySequenceDebugEntry::FDaySequenceDebugEntry(FShowDebugDataConditionFunction InShowCondition,FGetDebugDataFunction InGetData,FGetNumericValue InGetNumericValue)
```

AST · строки 50–54

```
51 Инициализирует — : ShowCondition(InShowCondition) , GetData(InGetData) , GetNumericValue(InGetNumericValue)
54 Пустое тело функции.
```

<a id="sym-230032"></a>

## ADaySequenceActor::ADaySequenceActor

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 79 · function

```
ADaySequenceActor::ADaySequenceActor(const FObjectInitializer & Init)
```

AST · строки 79–145

```
80 Инициализирует — : Super(Init) , SequenceUpdateInterval(0.f) , bRunDayCycle(true) , bUseInterpCurve(false) , DayLength(24, 0, 0) , TimePerCycle(0, 5, 0) , InitialTimeOfDay(6, 0, 0) , StaticTimeManager(MakeShared<UE::DaySequence::FStaticTimeManager>())
89 Объявляет — USceneComponent* SceneRootComponent = CreateDefaultSubobject<USceneComponent>(USceneComponent::GetDefaultSceneRootVariableName());
90 Вызывает SetRootComponent(SceneRootComponent)
92 Ветка препроцессора — #if WITH_EDITORONLY_DATA
93   Если (!IsRunningCommandlet())
96     Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinderOptional<UTexture2D> DecalTexture; FConstructorStatics() : DecalTexture(TEXT("/Engine/EditorResources/S_LevelSequence")) {} }
101     Объявляет — static FConstructorStatics ConstructorStatics;
103     Если (UBillboardComponent* LocalSpriteComponent = GetSpriteComponent())
105       Записывает в LocalSpriteComponent->Sprite значение ConstructorStatics.DecalTexture.Get()
106       Вызывает LocalSpriteComponent->SetupAttachment(RootComponent)
107       Вызывает LocalSpriteComponent->SetUsingAbsoluteScale(true)
108       Записывает в LocalSpriteComponent->bReceivesDecals значение false
109       Записывает в LocalSpriteComponent->bHiddenInGame значение true
113   Записывает в TimeOfDayPreview значение FDaySequenceTime(6, 0, 0)
120 Записывает в PrimaryActorTick.bCanEverTick значение true
121 Записывает в PrimaryActorTick.TickGroup значение TG_DuringPhysics
122 Записывает в PrimaryActorTick.EndTickGroup значение TG_DuringPhysics
125 Записывает в SequencePlayer значение Init.CreateDefaultSubobject<UDaySequencePlayer>(this, "AnimationPlayer", true)
126 Записывает в BindingOverrides значение Init.CreateDefaultSubobject<UMovieSceneBindingOverrides>(this, "BindingOverrides")
127 Записывает в CameraModifierManager значение Init.CreateDefaultSubobject<UDaySequenceCameraModifierManager>(this, "CameraModifierManager")
129 Записывает в bAlwaysRelevant значение true
130 Записывает в bReplicates значение true
131 Записывает в bReplicateUsingRegisteredSubObjectList значение true
132 Записывает в bReplicatePlayback значение true
133 Вызывает SetHidden(false)
135 Ветка препроцессора — #if DAY_SEQUENCE_ENABLE_DRAW_DEBUG
136   Если (!IsTemplate())
138     Вызывает AHUD::OnShowDebugInfo.AddUObject(this, &ADaySequenceActor::OnShowDebugInfo)
142 Ветка препроцессора — #if WITH_EDITOR
143   Вызывает FCoreUObjectDelegates::OnObjectsReinstanced.AddUObject(this, &ADaySequenceActor::HandleConditionReinstanced)
```

<a id="sym-230033"></a>

## ADaySequenceActor::ADaySequenceActor::FConstructorStatics::FConstructorStatics

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 99 · function

```
ADaySequenceActor::ADaySequenceActor::FConstructorStatics::FConstructorStatics()
```

AST · строки 99–99

```
99 Инициализирует — : DecalTexture(TEXT("/Engine/EditorResources/S_LevelSequence"))
99 Пустое тело функции.
```

<a id="sym-230034"></a>

## ADaySequenceActor::GetSequencePlayer

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 147 · function

```
IDaySequencePlayer * ADaySequenceActor::GetSequencePlayer() const
```

Возвращает результат GetSequencePlayerInternal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает GetSequencePlayerInternal()
```

<a id="sym-230035"></a>

## ADaySequenceActor::PostInitializeComponents

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 152 · function

```
void ADaySequenceActor::PostInitializeComponents()
```

AST · строки 152–167

```
154 Вызывает Super::PostInitializeComponents()
156 Если (HasAuthority())
158   Вызывает SetReplicates(bReplicatePlayback)
161 Если (IsValid(SequencePlayer))
163   Вызывает SequencePlayer->OnSequenceUpdated().AddUObject(this, &ADaySequenceActor::OnSequencePlayerUpdate)
166 Вызывает InitializePlayer()
```

<a id="sym-230036"></a>

## ADaySequenceActor::OnConstruction

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 170 · function

```
void ADaySequenceActor::OnConstruction(const FTransform & Transform)
```

Выполняет присваивание UpdateRootSequenceOnTickState.bUpdate из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 170–175

```
174 Записывает в UpdateRootSequenceOnTickState.bUpdate значение true
```

<a id="sym-230037"></a>

## ADaySequenceActor::Tick

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 178 · function

```
void ADaySequenceActor::Tick(float DeltaTime)
```

AST · строки 178–211

```
180 Вызывает check(!HasAnyFlags(RF_ClassDefaultObject))
181 Вызывает Super::Tick(DeltaTime)
183 Ветка препроцессора — #if WITH_EDITOR
184   Если (UpdateRootSequenceOnTickState.bUpdate && GetWorld() != nullptr && GetWorld()->WorldType == EWorldType::Editor)
186     Вызывает UpdateRootSequence(UpdateRootSequenceOnTickState.Mode)
187     Записывает в UpdateRootSequenceOnTickState значение FUpdateRootSequenceState()
191 Ветка препроцессора — #if DAY_SEQUENCE_ENABLE_DRAW_DEBUG
192   Если (UE::DaySequence::GDaySequenceDebugLevel != CachedDebugLevel)
194     Вызывает OnDebugLevelChanged.Broadcast(UE::DaySequence::GDaySequenceDebugLevel)
195     Записывает в CachedDebugLevel значение UE::DaySequence::GDaySequenceDebugLevel
200 Если (UDaySequencePlayer* Player = GetSequencePlayerInternal())
202   Вызывает Player->Tick(DeltaTime)
205 Ветка препроцессора — #if WITH_EDITOR
206   Если (CameraModifierManager)
208     Вызывает CameraModifierManager->UpdateEditorPreview()
```

<a id="sym-230038"></a>

## ADaySequenceActor::ShouldTickIfViewportsOnly

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 213 · function

```
bool ADaySequenceActor::ShouldTickIfViewportsOnly() const
```

AST · строки 213–216

```
215 Возвращает GetWorld() != nullptr && GetWorld()->WorldType == EWorldType::Editor
```

<a id="sym-230039"></a>

## ADaySequenceActor::GetSequencePlayerInternal

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 218 · function

```
UDaySequencePlayer * ADaySequenceActor::GetSequencePlayerInternal() const
```

AST · строки 218–221

```
220 Возвращает SequencePlayer && SequencePlayer->IsValid() ? SequencePlayer : nullptr
```

<a id="sym-230040"></a>

## ADaySequenceActor::ContainsDaySequence

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 223 · function

```
bool ADaySequenceActor::ContainsDaySequence(const UDaySequence * InDaySequence)
```

AST · строки 223–244

```
225 Если (InDaySequence)
227   Перебор — for (UDaySequenceCollectionAsset* Collection : DaySequenceCollections)
229     Если (!Collection)
231       Переходит к следующей итерации — continue;
234     Перебор — for (const FDaySequenceCollectionEntry& SequenceAsset : Collection->DaySequences)
236       Если (SequenceAsset.Sequence == InDaySequence)
238         Возвращает true
243 Возвращает false
```

<a id="sym-230041"></a>

## ADaySequenceActor::SetReplicatePlayback

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 246 · function

```
void ADaySequenceActor::SetReplicatePlayback(bool bInReplicatePlayback)
```

AST · строки 246–250

```
248 Записывает в bReplicatePlayback значение bInReplicatePlayback
249 Вызывает SetReplicates(bReplicatePlayback)
```

<a id="sym-230042"></a>

## ADaySequenceActor::GetLifetimeReplicatedProps

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 252 · function

```
void ADaySequenceActor::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 252–259

```
254 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
256 Вызывает DOREPLIFETIME(ADaySequenceActor, SequencePlayer)
257 Вызывает DOREPLIFETIME(ADaySequenceActor, DayInterpCurve)
258 Вызывает DOREPLIFETIME(ADaySequenceActor, bUseInterpCurve)
```

<a id="sym-230043"></a>

## ADaySequenceActor::PostLoad

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 261 · function

```
void ADaySequenceActor::PostLoad()
```

AST · строки 261–291

```
263 Вызывает Super::PostLoad()
265 Ветка препроцессора — #if WITH_EDITOR
268   Если (const UWorld* World = GetWorld(); World && World->WorldType == EWorldType::Editor)
270     Записывает в TimeOfDayPreview значение InitialTimeOfDay
276   Вызывает InitializeRootSequence()
278   Вызывает SubSections.Empty()
280   Записывает в UpdateRootSequenceOnTickState.bUpdate значение true
283 Ветка препроцессора — #if WITH_EDITORONLY_DATA
285   Объявляет — UBillboardComponent* LocalSpriteComponent = FindComponentByClass<UBillboardComponent>();
286   Если (LocalSpriteComponent && LocalSpriteComponent->GetAttachParent() != RootComponent)
288     Вызывает LocalSpriteComponent->SetupAttachment(RootComponent)
```

<a id="sym-230044"></a>

## ADaySequenceActor::BeginDestroy

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 293 · function

```
void ADaySequenceActor::BeginDestroy()
```

Передаёт управление Super::BeginDestroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 293–296

```
295 Вызывает Super::BeginDestroy()
```

<a id="sym-230045"></a>

## ADaySequenceActor::BeginPlay

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 298 · function

```
void ADaySequenceActor::BeginPlay()
```

AST · строки 298–326

```
300 Вызывает Super::BeginPlay()
302 Если (UDaySequencePlayer* Player = GetSequencePlayerInternal())
304   Вызывает AddReplicatedSubObject(Player)
307   Если (HasValidRootSequence())
312     Вызывает Player->PlayLooping()
314     Ветка препроцессора — #if WITH_EDITORONLY_DATA
315       Объявляет — const bool bPause = !bRunDayCycle || bOverrideRunDayCycle;
316       Ветка препроцессора — #else
317         Объявляет — const bool bPause = !bRunDayCycle;
320     Если (bPause)
322       Вызывает Player->Pause()
```

<a id="sym-230046"></a>

## ADaySequenceActor::EndPlay

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 328 · function

```
void ADaySequenceActor::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 328–350

```
330 Вызывает StopDaySequenceUpdateTimer()
332 Если (UDaySequencePlayer* Player = GetSequencePlayerInternal())
334   Вызывает RemoveReplicatedSubObject(Player)
339   Вызывает Player->Stop()
341   Вызывает Player->OnPlay.RemoveAll(this)
342   Вызывает Player->OnPlayReverse.RemoveAll(this)
343   Вызывает Player->OnPause.RemoveAll(this)
344   Вызывает Player->OnStop.RemoveAll(this)
346   Вызывает Player->TearDown()
349 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-230047"></a>

## ADaySequenceActor::RewindForReplay

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 352 · function

```
void ADaySequenceActor::RewindForReplay()
```

AST · строки 352–358

```
354 Если (UDaySequencePlayer* Player = GetSequencePlayerInternal())
356   Вызывает Player->RewindForReplay()
```

<a id="sym-230048"></a>

## ADaySequenceActor::Destroyed

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 360 · function

```
void ADaySequenceActor::Destroyed()
```

AST · строки 360–376

```
362 Ветка препроцессора — #if WITH_EDITOR
363   Если (const UWorld* World = GetWorld())
365     Если (UDaySequenceSubsystem* DaySubsystem = World->GetSubsystem<UDaySequenceSubsystem>())
367       Если (DaySubsystem->GetDaySequenceActor() == this)
369         Вызывает DaySubsystem->SetDaySequenceActor(nullptr)
375 Вызывает Super::Destroyed()
```

<a id="sym-230049"></a>

## ADaySequenceActor::Serialize

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 378 · function

```
void ADaySequenceActor::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 378–396

```
380 Вызывает Super::Serialize(Ar)
382 Если (Ar.IsLoading())
384   Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
394   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-230050"></a>

## ADaySequenceActor::RetrieveBindingOverrides

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 399 · function

```
bool ADaySequenceActor::RetrieveBindingOverrides(const FGuid & InBindingId,FMovieSceneSequenceID InSequenceID,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

AST · строки 399–416

```
401 Если (const TMap<FGuid, TFunction<bool(TArray<UObject*, TInlineAllocator<1>>&)>>* Entry = BindingResolveFunctions.Find(InSequenceID))
403   Если (const TFunction<bool(TArray<UObject*, TInlineAllocator<1>>&)>* ResolveFunc = Entry->Find(InBindingId))
405     Возвращает (*ResolveFunc)(OutObjects)
410 Если (BindingOverrides)
412   Возвращает BindingOverrides->LocateBoundObjects(InBindingId, InSequenceID, OutObjects)
415 Возвращает true
```

<a id="sym-230051"></a>

## ADaySequenceActor::GetInstanceData

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 418 · function

```
UObject * ADaySequenceActor::GetInstanceData() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 418–421

```
420 Возвращает nullptr
```

<a id="sym-230052"></a>

## ADaySequenceActor::GetIsReplicatedPlayback

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 423 · function

```
bool ADaySequenceActor::GetIsReplicatedPlayback() const
```

AST · строки 423–426

```
425 Возвращает bReplicatePlayback
```

<a id="sym-230053"></a>

## ADaySequenceActor::GetObjectPickerProxy

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 429 · function

```
TSharedPtr<FStructOnScope> ADaySequenceActor::GetObjectPickerProxy(TSharedPtr<IPropertyHandle> ObjectPropertyHandle)
```

AST · строки 429–434

```
431 Объявляет — TSharedRef<FStructOnScope> Struct = MakeShared<FStructOnScope>(FBoundActorProxy::StaticStruct());
432 Вызывает reinterpret_cast<FBoundActorProxy*>(Struct->GetStructMemory())->Initialize(ObjectPropertyHandle)
433 Возвращает Struct
```

<a id="sym-230054"></a>

## ADaySequenceActor::UpdateObjectFromProxy

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 436 · function

```
void ADaySequenceActor::UpdateObjectFromProxy(FStructOnScope & Proxy,IPropertyHandle & ObjectPropertyHandle)
```

AST · строки 436–440

```
438 Объявляет — UObject* BoundActor = reinterpret_cast<FBoundActorProxy*>(Proxy.GetStructMemory())->BoundActor;
439 Вызывает ObjectPropertyHandle.SetValue(BoundActor)
```

<a id="sym-230055"></a>

## ADaySequenceActor::RetrieveOwnedSequence

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 442 · function

```
UMovieSceneSequence * ADaySequenceActor::RetrieveOwnedSequence() const
```

AST · строки 442–445

```
444 Возвращает RootSequence
```

<a id="sym-230056"></a>

## ADaySequenceActor::GetReferencedContentObjects

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 447 · function

```
bool ADaySequenceActor::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

AST · строки 447–458

```
449 Перебор — for (UDaySequenceCollectionAsset* Collection : DaySequenceCollections)
451   Если (Collection)
453     Вызывает Objects.Add(Collection)
456 Вызывает Super::GetReferencedContentObjects(Objects)
457 Возвращает true
```

<a id="sym-230057"></a>

## ADaySequenceActor::PostEditChangeProperty

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 460 · function

```
void ADaySequenceActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 460–517

```
462 Объявляет — auto ReinitializeActor = [this](bool bReinitializeRootSequence = false) { // Do not reinitialize actor for PIE sessions. if (UWorld* World = GetWorld(); World && World->IsGameWorld()) { return; } if (bReinitializeRootSequence) { RootSequence = nullptr; } UpdateRootSequenceOnTickState.bUpdate = true; SubSections.Empty(); };
477 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property != nullptr) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
478 Если (PropertyName == GET_MEMBER_NAME_CHECKED(ADaySequenceActor, TimeOfDayPreview))
481   Вызывает SetTimeOfDayPreview(GetTimeOfDayPreview())
483 Иначе
483   Если (PropertyName == GET_MEMBER_NAME_CHECKED(ADaySequenceActor, DayLength))
485     Вызывает SetDayLength(GetDayLength())
488     Вызывает ReinitializeActor(true)
490   Иначе
490     Если (PropertyName == GET_MEMBER_NAME_CHECKED(ADaySequenceActor, TimePerCycle))
492       Вызывает SetTimePerCycle(GetTimePerCycle())
495       Вызывает ReinitializeActor(true)
497     Иначе
497       Если (PropertyName == GET_MEMBER_NAME_CHECKED(ADaySequenceActor, InitialTimeOfDay))
499         Вызывает SetInitialTimeOfDay(GetInitialTimeOfDay())
501       Иначе
501         Если (PropertyName == GET_MEMBER_NAME_CHECKED(ADaySequenceActor, DaySequenceCollections))
503           Вызывает ReinitializeActor()
505         Иначе
505           Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::Unspecified)
508             Вызывает ReinitializeActor()
511 Если (CameraModifierManager)
513   Вызывает CameraModifierManager->ResetEditorPreview()
516 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-230058"></a>

## ADaySequenceActor::PostEditChangeProperty::__anon2195ebea0102

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 463 · function

```
ADaySequenceActor::PostEditChangeProperty::__anon2195ebea0102(bool bReinitializeRootSequence = false)
```

Лямбда AST · строки 463–475

```
462 Захват лямбды — [this]
465 Если (UWorld* World = GetWorld(); World && World->IsGameWorld())
467   Завершает вызов без значения
469 Если (bReinitializeRootSequence)
471   Записывает в RootSequence значение nullptr
473 Записывает в UpdateRootSequenceOnTickState.bUpdate значение true
474 Вызывает SubSections.Empty()
```

<a id="sym-230059"></a>

## ADaySequenceActor::ConditionalSetTimeOfDayPreview

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 519 · function

```
void ADaySequenceActor::ConditionalSetTimeOfDayPreview(float InHours)
```

AST · строки 519–530

```
522 Записывает в InHours значение FMath::Frac(InHours / GetDayLength()) * GetDayLength()
523 Объявляет — const FDaySequenceTime NewTimeOfDayPreview = FDaySequenceTime::FromHours(InHours);
524 Если (NewTimeOfDayPreview != TimeOfDayPreview)
526   Записывает в TimeOfDayPreview значение NewTimeOfDayPreview
527   Вызывает OnTimeOfDayPreviewChangedEvent.Broadcast(InHours)
528   Вызывает OnTimeOfDayPreviewChanged.Broadcast(InHours)
```

<a id="sym-230060"></a>

## ADaySequenceActor::GetTimeOfDayPreview

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 534 · function

```
float ADaySequenceActor::GetTimeOfDayPreview() const
```

AST · строки 534–541

```
536 Ветка препроцессора — #if WITH_EDITOR
537   Возвращает TimeOfDayPreview.ToHours()
538   Ветка препроцессора — #else
539     Возвращает 0.0f
```

<a id="sym-230061"></a>

## ADaySequenceActor::SetTimeOfDayPreview

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 543 · function

```
void ADaySequenceActor::SetTimeOfDayPreview(float InHours)
```

AST · строки 543–553

```
545 Ветка препроцессора — #if WITH_EDITOR
547   Записывает в InHours значение FMath::Frac(InHours / GetDayLength()) * GetDayLength()
548   Объявляет — const FDaySequenceTime NewTimeOfDayPreview = FDaySequenceTime::FromHours(InHours);
549   Записывает в TimeOfDayPreview значение NewTimeOfDayPreview
550   Вызывает OnTimeOfDayPreviewChangedEvent.Broadcast(InHours)
551   Вызывает OnTimeOfDayPreviewChanged.Broadcast(InHours)
```

<a id="sym-230062"></a>

## ADaySequenceActor::InitializePlayer

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 555 · function

```
void ADaySequenceActor::InitializePlayer()
```

AST · строки 555–575

```
557 Объявляет — using namespace UE::DaySequence;
559 Вызывает InitializeRootSequence()
561 Если (GetWorld()->IsGameWorld())
563   Если (SequencePlayer)
565     Вызывает SequencePlayer->SetPlaybackClient(this)
566     Вызывает SequencePlayer->Initialize(RootSequence, this, GetPlaybackSettings(RootSequence))
569   Если (UDaySequencePlayer* Player = GetSequencePlayerInternal())
571     Вызывает Player->OnPlay.AddUniqueDynamic(this, &ADaySequenceActor::StopDaySequenceUpdateTimer)
572     Вызывает Player->OnPause.AddUniqueDynamic(this, &ADaySequenceActor::StartDaySequenceUpdateTimer)
```

<a id="sym-230063"></a>

## ADaySequenceActor::InitializeRootSequence

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 577 · function

```
void ADaySequenceActor::InitializeRootSequence()
```

Текст тела в диапазоне Ctags · строки 577–703

```
579 Строка реализации — using namespace UE::DaySequence;
581 Строка реализации — CSV_SCOPED_TIMING_STAT(DaySequence, InitializeRootSequence);
583 Условие в исходнике — if (IsTemplate())
585 Возвращает — return;
588 Строка реализации — ensureMsgf(!SequencePlayer || !SequencePlayer->IsValid(), TEXT("InitializeRootSequence called but the sequence player has already been initialized."));
590 Директива препроцессора — #if WITH_EDITOR
592 Условие в исходнике — if (IsRunningCookCommandlet())
594 Возвращает — return;
596 Директива препроцессора — #endif
598 Строка реализации — OnPreRootSequenceChanged.Broadcast();
600 Директива препроцессора — #if ROOT_SEQUENCE_RECONSTRUCTION_ENABLED
601 Строка реализации — UWorld* World = GetWorld();
602 Строка реализации — const bool bInEditorWorld = World && World->WorldType == EWorldType::Editor;
604 Условие в исходнике — if (!RootSequence || !bInEditorWorld)
606 Директива препроцессора — #endif
607 Строка реализации — RootSequence = NewObject<UDaySequence>(this, NAME_None, RF_Transient);
608 Строка реализации — RootSequence->Initialize(RF_Transient);
609 Строка реализации — RootSequence->SetSequenceFlags(EMovieSceneSequenceFlags::Volatile);
611 Строка реализации — SetRootSequencePlaybackRange();
612 Директива препроцессора — #if ROOT_SEQUENCE_RECONSTRUCTION_ENABLED
614 Директива препроцессора — #endif
616 Директива препроцессора — #if DAY_SEQUENCE_ENABLE_DRAW_DEBUG
617 Цикл — for (TSharedPtr<UE::DaySequence::FDaySequenceDebugEntry> Entry : SubSectionDebugEntries)
619 Строка реализации — UnregisterDebugEntry(Entry, ShowDebug_SubSequenceCategory);
622 Строка реализации — SubSectionDebugEntries.Empty();
623 Директива препроцессора — #endif
625 Условие в исходнике — if (GetNetMode() == NM_DedicatedServer)
627 Возвращает — return;
630 Директива препроцессора — #if ROOT_SEQUENCE_RECONSTRUCTION_ENABLED
631 Условие в исходнике — if (bInEditorWorld)
633 Строка реализации — FSubSectionPreserveMap SectionsToPreserve;
634 Цикл — for (const UMovieSceneTrack* Track : RootSequence->GetMovieScene()->GetTracks())
636 Условие в исходнике — if (const TArray<UMovieSceneSection*>& Sections = Track->GetAllSections(); Sections.Num() > 0)
639 Условие в исходнике — if (UMovieSceneSubSection* SubSection = Cast<UMovieSceneSubSection>(Sections[0]))
641 Строка реализации — SectionsToPreserve.Add(SubSection, false);
647 Условие в исходнике — if (MarkDaySequences(&SectionsToPreserve))
649 Строка реализации — InitializeDaySequences();
650 Строка реализации — OnPostInitializeDaySequences.Broadcast(nullptr);
652 Альтернативная ветвь — else
654 Строка реализации — OnPostInitializeDaySequences.Broadcast(&SectionsToPreserve);
658 Цикл — for (const TPair<UMovieSceneSubSection*, bool>& Section : SectionsToPreserve)
660 Условие в исходнике — if (!Section.Value)
662 Строка реализации — BindingResolveFunctions.Remove(Section.Key->GetSequenceID());
664 Директива препроцессора — #if WITH_EDITOR
665 Строка реализации — OnSubSectionRemovedEvent.Broadcast(Section.Key);
666 Директива препроцессора — #endif
668 Строка реализации — UMovieSceneTrack* Track = Section.Key->GetTypedOuter<UMovieSceneTrack>();
669 Строка реализации — UMovieScene* MovieScene = Track->GetTypedOuter<UMovieScene>();
671 Строка реализации — check(Track && MovieScene);
673 Строка реализации — MovieScene->RemoveTrack(*Track);
674 Строка реализации — MovieScene->MarkAsChanged();
678 Альтернативная ветвь — else
680 Строка реализации — BindingResolveFunctions.Empty();
681 Строка реализации — InitializeDaySequences();
682 Строка реализации — OnPostInitializeDaySequences.Broadcast(nullptr);
684 Директива препроцессора — #else
685 Строка реализации — BindingResolveFunctions.Empty();
686 Строка реализации — InitializeDaySequences();
687 Строка реализации — OnPostInitializeDaySequences.Broadcast(nullptr);
688 Директива препроцессора — #endif
690 Директива препроцессора — #if DAY_SEQUENCE_ENABLE_DRAW_DEBUG
691 Условие в исходнике — if (!IsDebugCategoryRegistered(ShowDebug_SubSequenceCategory))
693 Строка реализации — RegisterDebugCategory(ShowDebug_SubSequenceCategory,  OnShowDebugInfoDrawFunction);
696 Цикл — for (TSharedPtr<UE::DaySequence::FDaySequenceDebugEntry> Entry : SubSectionDebugEntries)
698 Строка реализации — RegisterDebugEntry(Entry, ShowDebug_SubSequenceCategory);
700 Директива препроцессора — #endif
702 Строка реализации — OnPostRootSequenceChanged.Broadcast();
```

<a id="sym-230064"></a>

## ADaySequenceActor::SetRootSequencePlaybackRange

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 705 · function

```
void ADaySequenceActor::SetRootSequencePlaybackRange()
```

AST · строки 705–723

```
707 Если (UMovieScene* RootMovieScene = RootSequence->GetMovieScene())
712   Объявляет — const FFrameRate TickDisplayRatio = RootMovieScene->GetTickResolution() / RootMovieScene->GetDisplayRate();
713   Объявляет — const int32 HoursToFrames = 100 * TickDisplayRatio.Numerator / TickDisplayRatio.Denominator;
714   Объявляет — const int32 RootDuration = FMath::Min(HoursToFrames * DayLength.ToHours(), 100000000);
716   Вызывает RootMovieScene->SetPlaybackRange(0, RootDuration)
717   Ветка препроцессора — #if WITH_EDITOR
718     Вызывает RootMovieScene->SetPlaybackRangeLocked(true)
721   Вызывает RootMovieScene->MarkAsChanged()
```

<a id="sym-230065"></a>

## ADaySequenceActor::GetBasePlayRate

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 725 · function

```
float ADaySequenceActor::GetBasePlayRate() const
```

AST · строки 725–734

```
727 Если (!RootSequence)
729   Возвращает 1.f
732 Объявляет — const float PlayerDurationSeconds = GetBaseDuration() * FDaySequenceTime::SecondsPerHour;
733 Возвращает PlayerDurationSeconds / TimePerCycle.ToSeconds()
```

<a id="sym-230066"></a>

## ADaySequenceActor::GetBaseDuration

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 736 · function

```
float ADaySequenceActor::GetBaseDuration() const
```

AST · строки 736–747

```
738 Если (!RootSequence)
740   Возвращает TimePerCycle.ToHours()
743 Объявляет — const UMovieScene* MovieScene = RootSequence->GetMovieScene();
744 Объявляет — const float BaseDurationSeconds = MovieScene->GetTickResolution().AsSeconds(MovieScene->GetPlaybackRange().GetUpperBoundValue());
746 Возвращает BaseDurationSeconds / FDaySequenceTime::SecondsPerHour
```

<a id="sym-230067"></a>

## ADaySequenceActor::MarkDaySequences

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 750 · function

```
bool ADaySequenceActor::MarkDaySequences(FSubSectionPreserveMap * SectionsToPreserve)
```

AST · строки 750–796

```
752 Объявляет — bool bReinit = true;
754 Если (SectionsToPreserve)
758   Перебор — for (TWeakObjectPtr<UMovieSceneSubSection> SubSection : SubSections)
760     Если (const UMovieSceneSubSection* StrongSubSection = SubSection.Get())
762       Если (bool* SectionToPreserveFlag = SectionsToPreserve->Find(StrongSubSection))
764         Записывает в *SectionToPreserveFlag значение true
765         Записывает в bReinit значение false
767       Иначе
770         Записывает в bReinit значение true
771         Выходит из ближайшего цикла или switch — break;
777 Если (bReinit)
779   Если (SectionsToPreserve)
782     Перебор — for (TWeakObjectPtr<UMovieSceneSubSection> SubSection : SubSections)
784       Если (const UMovieSceneSubSection* StrongSubSection = SubSection.Get())
786         Если (bool* SectionToPreserveFlag = SectionsToPreserve->Find(StrongSubSection))
788           Записывает в *SectionToPreserveFlag значение false
795 Возвращает bReinit
```

<a id="sym-230068"></a>

## ADaySequenceActor::InitializeDaySequences

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 799 · function

```
void ADaySequenceActor::InitializeDaySequences()
```

AST · строки 799–833

```
801 Вызывает SubSections.Empty()
803 Перебор — for (UDaySequenceCollectionAsset* Collection : DaySequenceCollections)
805   Если (!Collection)
807     Переходит к следующей итерации — continue;
810   Перебор — for (const FDaySequenceCollectionEntry& Entry : Collection->DaySequences)
812     Вызывает InitializeDaySequence(Entry)
815   Перебор — for (TInstancedStruct<FProceduralDaySequence>& ProceduralDaySequence : Collection->ProceduralDaySequences)
817     Если (!ProceduralDaySequence.IsValid())
819       Переходит к следующей итерации — continue;
822     Объявляет — FProceduralDaySequence& ProceduralSequence = ProceduralDaySequence.GetMutable<FProceduralDaySequence>();
824     Если (UDaySequence* Sequence = ProceduralSequence.GetSequence(this))
826       Объявляет — FDaySequenceCollectionEntry TempEntry(Sequence);
827       Записывает в TempEntry.Conditions значение ProceduralSequence.Conditions
829       Вызывает InitializeDaySequence(TempEntry)
```

<a id="sym-230069"></a>

## ADaySequenceActor::InitializeDaySequence

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 835 · function

```
UMovieSceneSubSection * ADaySequenceActor::InitializeDaySequence(const FDaySequenceCollectionEntry & SequenceAsset)
```

AST · строки 835–953

```
837 Если (!RootSequence || !SequenceAsset.Sequence)
839   Возвращает nullptr
842 Объявляет — UMovieScene* RootMovieScene = RootSequence->GetMovieScene();
843 Объявляет — UDaySequenceTrack* SubTrack = RootMovieScene->AddTrack<UDaySequenceTrack>();
844 Объявляет — UMovieSceneSubSection* SubSection = nullptr;
846 Ветка препроцессора — #if WITH_EDITORONLY_DATA
847   Если (UMovieScene* SequenceMovieScene = SequenceAsset.Sequence->GetMovieScene())
849     Вызывает SequenceMovieScene->SetReadOnly(SequenceAsset.Sequence->GetPackage()->bIsCookedForEditor)
853 Если (SubTrack)
855   Вызывает SubTrack->ClearFlags(RF_Transactional)
856   Вызывает SubTrack->SetFlags(RF_Transient)
860   Объявляет — const int32 RootDuration = RootMovieScene->GetPlaybackRange().GetUpperBoundValue().Value;
861   Записывает в SubSection значение SubTrack->AddSequence(SequenceAsset.Sequence, 0, RootDuration)
863   Если (SubSection)
865     Вызывает UpdateSubSectionTimeScale(SubSection)
866     Записывает в SubSection->Parameters.HierarchicalBias значение SequenceAsset.BiasOffset + Bias
867     Записывает в SubSection->Parameters.Flags значение EMovieSceneSubSectionFlags::OverrideRestoreState
869     Объявляет — const TFunction<void(void)> SetSubTrackMuteStateConditional = [this, SubSection, Conditions = SequenceAsset.Conditions.Conditions]() { if (!IsValidChecked(this) || !IsValid(SubSection)) { return; } SubSection->SetIsLocked(false); // Begin SubSection mutation: constexpr bool bInitialMuteState = false; if (const bool bActive = !EvaluateSequenceConditions(bInitialMuteState, Conditions); SubSection->IsActive() != bActive) { SubSection->MarkAsChanged(); SubSection->SetIsActive(bActive); } SubSection->SetIsLocked(true); };
889     Объявляет — const TFunction<void(void)> SetSubTrackMuteStateUnconditional = [this, SubSection]() { if (!IsValidChecked(this) || !IsValid(SubSection)) { return; } SubSection->SetIsLocked(false); // Begin SubSection mutation: if (!SubSection->IsActive()) { SubSection->MarkAsChanged(); SubSection->SetIsActive(true); } SubSection->SetIsLocked(true); };
908     Объявляет — const TFunction<void(void)>& SetSubTrackMuteState = SequenceAsset.Conditions.Conditions.Num() == 0 ? SetSubTrackMuteStateUnconditional : SetSubTrackMuteStateConditional;
911     Вызывает SetSubTrackMuteState()
912     Вызывает OnInvalidateMuteStates.AddWeakLambda(SubSection, SetSubTrackMuteState)
913     Вызывает BindToConditionCallbacks(SubSection, SequenceAsset.Conditions.Conditions, [this]() { InvalidateMuteStates(); })
915     Вызывает SubSections.Add(SubSection)
917   Иначе
919     Вызывает UE_LOGF(LogDaySequence, Warning, "Failed to create UMovieSceneSubSection in ADaySequenceActor::InitializeDaySequence")
922 Иначе
924   Вызывает UE_LOGF(LogDaySequence, Warning, "Failed to create UDaySequenceTrack in ADaySequenceActor::InitializeDaySequence")
927 Ветка препроцессора — #if DAY_SEQUENCE_ENABLE_DRAW_DEBUG
928   Если (SubSection)
930     Объявляет — TSharedPtr<TMap<FString, FString>> DebugData = MakeShared<TMap<FString, FString>>();
931     Вызывает SubSectionDebugEntries.Emplace(MakeShared<UE::DaySequence::FDaySequenceDebugEntry>( [this](){ return true; }, [this, DebugData, SubSection]() { if (IsValid(SubSection)) { (*DebugData).FindOrAdd("Name") = GetPathName(GetOwner() ? GetOwner()->GetOuter() : nullptr); (*DebugData).FindOrAdd("Authority") = HasAuthority() ? "True" : "False"; (*DebugData).FindOrAdd("Sequence Name") = SubSection->GetSequence() ? SubSection->GetSequence()->GetFName().ToString() : "None"; (*DebugData).FindOrAdd("Mute State") = SubSection->IsActive() ? "Active" : "Muted"; (*DebugData).FindOrAdd("Hierarchical Bias") = FString::Printf(TEXT("%d"), SubSection->Parameters.HierarchicalBias); } return DebugData; }, [SubSection]() { return IsValid(SubSection) ? SubSection->Parameters.HierarchicalBias : 0; }))
952 Возвращает SubSection
```

<a id="sym-230070"></a>

## ADaySequenceActor::InitializeDaySequence::__anon2195ebea0202

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 870 · function

```
ADaySequenceActor::InitializeDaySequence::__anon2195ebea0202()
```

Лямбда AST · строки 870–887

```
869 Захват лямбды — [this, SubSection, Conditions = SequenceAsset.Conditions.Conditions]
871 Если (!IsValidChecked(this) || !IsValid(SubSection))
873   Завершает вызов без значения
876 Вызывает SubSection->SetIsLocked(false)
879 Объявляет — constexpr bool bInitialMuteState = false;
880 Если (const bool bActive = !EvaluateSequenceConditions(bInitialMuteState, Conditions); SubSection->IsActive() != bActive)
882   Вызывает SubSection->MarkAsChanged()
883   Вызывает SubSection->SetIsActive(bActive)
886 Вызывает SubSection->SetIsLocked(true)
```

<a id="sym-230071"></a>

## ADaySequenceActor::InitializeDaySequence::__anon2195ebea0302

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 890 · function

```
ADaySequenceActor::InitializeDaySequence::__anon2195ebea0302()
```

Лямбда AST · строки 890–906

```
889 Захват лямбды — [this, SubSection]
891 Если (!IsValidChecked(this) || !IsValid(SubSection))
893   Завершает вызов без значения
896 Вызывает SubSection->SetIsLocked(false)
899 Если (!SubSection->IsActive())
901   Вызывает SubSection->MarkAsChanged()
902   Вызывает SubSection->SetIsActive(true)
905 Вызывает SubSection->SetIsLocked(true)
```

<a id="sym-230072"></a>

## ADaySequenceActor::InitializeDaySequence::__anon2195ebea0402

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 913 · function

```
ADaySequenceActor::InitializeDaySequence::__anon2195ebea0402()
```

Лямбда AST · строки 913–913

```
913 Захват лямбды — [this]
913 Вызывает InvalidateMuteStates()
```

<a id="sym-230073"></a>

## ADaySequenceActor::InitializeDaySequence::__anon2195ebea0502

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 932 · function

```
ADaySequenceActor::InitializeDaySequence::__anon2195ebea0502()
```

Лямбда AST · строки 932–932

```
932 Захват лямбды — [this]
932 Возвращает true
```

<a id="sym-230074"></a>

## ADaySequenceActor::InitializeDaySequence::__anon2195ebea0602

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 934 · function

```
ADaySequenceActor::InitializeDaySequence::__anon2195ebea0602()
```

Лямбда AST · строки 934–944

```
933 Захват лямбды — [this, DebugData, SubSection]
935 Если (IsValid(SubSection))
937   Записывает в (*DebugData).FindOrAdd("Name") значение GetPathName(GetOwner() ? GetOwner()->GetOuter() : nullptr)
938   Записывает в (*DebugData).FindOrAdd("Authority") значение HasAuthority() ? "True" : "False"
939   Записывает в (*DebugData).FindOrAdd("Sequence Name") значение SubSection->GetSequence() ? SubSection->GetSequence()->GetFName().ToString() : "None"
940   Записывает в (*DebugData).FindOrAdd("Mute State") значение SubSection->IsActive() ? "Active" : "Muted"
941   Записывает в (*DebugData).FindOrAdd("Hierarchical Bias") значение FString::Printf(TEXT("%d"), SubSection->Parameters.HierarchicalBias)
943 Возвращает DebugData
```

<a id="sym-230075"></a>

## ADaySequenceActor::InitializeDaySequence::__anon2195ebea0702

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 946 · function

```
ADaySequenceActor::InitializeDaySequence::__anon2195ebea0702()
```

Лямбда AST · строки 946–948

```
945 Захват лямбды — [SubSection]
947 Возвращает IsValid(SubSection) ? SubSection->Parameters.HierarchicalBias : 0
```

<a id="sym-230076"></a>

## ADaySequenceActor::UpdateSubSectionTimeScale

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 955 · function

```
void ADaySequenceActor::UpdateSubSectionTimeScale(UMovieSceneSubSection * InSubSection) const
```

AST · строки 955–989

```
957 Если (!InSubSection || !RootSequence)
959   Завершает вызов без значения
962 Объявляет — const UMovieSceneSequence* Sequence = InSubSection->GetSequence();
963 Если (!Sequence)
965   Завершает вызов без значения
969 Объявляет — const UMovieScene* MovieScene = Sequence->GetMovieScene();
970 Объявляет — const FFrameRate TickResolution = MovieScene->GetTickResolution();
971 Объявляет — const FQualifiedFrameTime InnerDuration = FQualifiedFrameTime( UE::MovieScene::DiscreteSize(MovieScene->GetPlaybackRange()), TickResolution);
975 Объявляет — const UDaySequenceTrack* SubTrack = InSubSection->GetTypedOuter<UDaySequenceTrack>();
976 Объявляет — const FFrameRate OuterFrameRate = SubTrack->GetTypedOuter<UMovieScene>()->GetTickResolution();
977 Объявляет — const int32 OuterDuration = InnerDuration.ConvertTo(OuterFrameRate).FrameNumber.Value;
981 Объявляет — const UMovieScene* RootMovieScene = RootSequence->GetMovieScene();
982 Объявляет — const int32 RootDuration = RootMovieScene->GetPlaybackRange().GetUpperBoundValue().Value;
983 Объявляет — const bool bSubsectionWasLocked = InSubSection->IsLocked();
984 Вызывает InSubSection->SetIsLocked(false)
985 Вызывает InSubSection->MarkAsChanged()
986 Записывает в InSubSection->Parameters.TimeScale значение (float)OuterDuration / (float)RootDuration
987 Вызывает InSubSection->SetRange(RootMovieScene->GetPlaybackRange())
988 Вызывает InSubSection->SetIsLocked(bSubsectionWasLocked)
```

<a id="sym-230077"></a>

## ADaySequenceActor::OnSequencePlayerUpdate

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 991 · function

```
void ADaySequenceActor::OnSequencePlayerUpdate(const UDaySequencePlayer & Player,FFrameTime CurrentTime,FFrameTime PreviousTime)
```

AST · строки 991–1012

```
993 Вызывает CSV_SCOPED_TIMING_STAT(DaySequence, OnSequencePlayerUpdate)
995 Объявляет — auto FrameTimeToDayHours = [this](const FFrameTime& Time) { const UMovieScene* MovieScene = RootSequence->GetMovieScene(); const FFrameRate FrameRate = MovieScene->GetDisplayRate(); const double CurrentTimeSeconds = FQualifiedFrameTime(Time, FrameRate).AsSeconds(); const float PlayerDurationSeconds = GetBaseDuration() * FDaySequenceTime::SecondsPerHour; const float SequenceRatio = CurrentTimeSeconds / PlayerDurationSeconds; return DayLength.ToHours() * SequenceRatio; };
1004 Объявляет — const float CurrentHours = FrameTimeToDayHours(CurrentTime);
1005 Объявляет — const float PreviousHours = FrameTimeToDayHours(PreviousTime);
1006 Вызывает SequencePlayerUpdated(CurrentHours, PreviousHours)
1008 Если (IsPlaying())
1010   Вызывает OnDaySequenceUpdate.Broadcast()
```

<a id="sym-230078"></a>

## ADaySequenceActor::OnSequencePlayerUpdate::__anon2195ebea0802

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 996 · function

```
ADaySequenceActor::OnSequencePlayerUpdate::__anon2195ebea0802(const FFrameTime& Time)
```

Лямбда AST · строки 996–1003

```
995 Захват лямбды — [this]
997 Объявляет — const UMovieScene* MovieScene = RootSequence->GetMovieScene();
998 Объявляет — const FFrameRate FrameRate = MovieScene->GetDisplayRate();
999 Объявляет — const double CurrentTimeSeconds = FQualifiedFrameTime(Time, FrameRate).AsSeconds();
1000 Объявляет — const float PlayerDurationSeconds = GetBaseDuration() * FDaySequenceTime::SecondsPerHour;
1001 Объявляет — const float SequenceRatio = CurrentTimeSeconds / PlayerDurationSeconds;
1002 Возвращает DayLength.ToHours() * SequenceRatio
```

<a id="sym-230079"></a>

## ADaySequenceActor::SequencePlayerUpdated

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1014 · function

```
void ADaySequenceActor::SequencePlayerUpdated(float CurrentTime,float PreviousTime)
```

AST · строки 1014–1016

```
1015 Пустое тело функции.
```

<a id="sym-230080"></a>

## ADaySequenceActor::StartDaySequenceUpdateTimer

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1018 · function

```
void ADaySequenceActor::StartDaySequenceUpdateTimer()
```

AST · строки 1018–1036

```
1020 Если (GetNetMode() == NM_DedicatedServer)
1022   Завершает вызов без значения
1025 Если (const UWorld* World = GetWorld())
1027   Объявляет — FTimerManagerTimerParameters TimerParameters;
1028   Записывает в TimerParameters.bLoop значение true
1029   Записывает в TimerParameters.bMaxOncePerFrame значение true
1031   Вызывает World->GetTimerManager().SetTimer(DaySequenceUpdateTimerHandle, FTimerDelegate::CreateWeakLambda(this, [this]() { OnDaySequenceUpdate.Broadcast(); }), FMath::Max(SequenceUpdateInterval, UE_SMALL_NUMBER), TimerParameters)
```

<a id="sym-230081"></a>

## ADaySequenceActor::StartDaySequenceUpdateTimer::__anon2195ebea0902

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1032 · function

```
ADaySequenceActor::StartDaySequenceUpdateTimer::__anon2195ebea0902()
```

Лямбда AST · строки 1032–1034

```
1031 Захват лямбды — [this]
1033 Вызывает OnDaySequenceUpdate.Broadcast()
```

<a id="sym-230082"></a>

## ADaySequenceActor::StopDaySequenceUpdateTimer

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1038 · function

```
void ADaySequenceActor::StopDaySequenceUpdateTimer()
```

AST · строки 1038–1049

```
1040 Если (GetNetMode() == NM_DedicatedServer)
1042   Завершает вызов без значения
1045 Если (const UWorld* World = GetWorld())
1047   Вызывает World->GetTimerManager().ClearTimer(DaySequenceUpdateTimerHandle)
```

<a id="sym-230083"></a>

## ADaySequenceActor::GetOverrideInitialTimeOfDay

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1052 · function

```
bool ADaySequenceActor::GetOverrideInitialTimeOfDay() const
```

AST · строки 1052–1055

```
1054 Возвращает bOverrideInitialTimeOfDay
```

<a id="sym-230084"></a>

## ADaySequenceActor::SetOverrideInitialTimeOfDay

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1057 · function

```
void ADaySequenceActor::SetOverrideInitialTimeOfDay(bool bNewOverrideInitialTimeOfDay)
```

AST · строки 1057–1060

```
1059 Вызывает SetOverrideInitialTimeOfDay(bNewOverrideInitialTimeOfDay, GetTimeOfDayPreview())
```

<a id="sym-230085"></a>

## ADaySequenceActor::SetOverrideInitialTimeOfDay

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1062 · function

```
void ADaySequenceActor::SetOverrideInitialTimeOfDay(bool bNewOverrideInitialTimeOfDay,float OverrideInitialTimeOfDay)
```

AST · строки 1062–1082

```
1064 Объявляет — bool bNeedsBroadcast = false;
1066 Если (bOverrideInitialTimeOfDay != bNewOverrideInitialTimeOfDay)
1068   Записывает в bOverrideInitialTimeOfDay значение bNewOverrideInitialTimeOfDay
1069   Записывает в bNeedsBroadcast значение true
1072 Если (!FMath::IsNearlyEqual(OverrideInitialTimeOfDay, GetTimeOfDayPreview()))
1074   Вызывает SetTimeOfDayPreview(OverrideInitialTimeOfDay)
1075   Записывает в bNeedsBroadcast значение true
1078 Если (bNeedsBroadcast)
1080   Вызывает OnOverrideInitialTimeOfDayChanged.Broadcast(bOverrideInitialTimeOfDay, OverrideInitialTimeOfDay)
```

<a id="sym-230086"></a>

## ADaySequenceActor::GetOverrideRunDayCycle

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1084 · function

```
bool ADaySequenceActor::GetOverrideRunDayCycle() const
```

AST · строки 1084–1087

```
1086 Возвращает bOverrideRunDayCycle
```

<a id="sym-230087"></a>

## ADaySequenceActor::SetOverrideRunDayCycle

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1089 · function

```
void ADaySequenceActor::SetOverrideRunDayCycle(bool bNewOverrideRunDayCycle)
```

AST · строки 1089–1096

```
1091 Если (bOverrideRunDayCycle != bNewOverrideRunDayCycle)
1093   Записывает в bOverrideRunDayCycle значение bNewOverrideRunDayCycle
1094   Вызывает OnOverrideRunDayCycleChanged.Broadcast(bOverrideRunDayCycle)
```

<a id="sym-230088"></a>

## ADaySequenceActor::HasValidRootSequence

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1099 · function

```
bool ADaySequenceActor::HasValidRootSequence() const
```

Возвращает результат IsValid с аргументами RootSequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1099–1102

```
1101 Возвращает IsValid(RootSequence)
```

<a id="sym-230089"></a>

## ADaySequenceActor::RootSequenceHasValidSections

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1104 · function

```
bool ADaySequenceActor::RootSequenceHasValidSections() const
```

AST · строки 1104–1121

```
1106 Если (IsValid(RootSequence))
1108   Если (const UMovieScene* RootMovieScene = RootSequence->GetMovieScene())
1110     Перебор — for (const UMovieSceneSection* Section : RootMovieScene->GetAllSections())
1112       Если (IsValid(Section))
1114         Возвращает true
1120 Возвращает false
```

<a id="sym-230090"></a>

## ADaySequenceActor::InvalidateMuteStates

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1123 · function

```
void ADaySequenceActor::InvalidateMuteStates() const
```

Передаёт управление OnInvalidateMuteStates.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1123–1126

```
1125 Вызывает OnInvalidateMuteStates.Broadcast()
```

<a id="sym-230091"></a>

## ADaySequenceActor::WarpEvaluationRange

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1128 · function

```
void ADaySequenceActor::WarpEvaluationRange(FMovieSceneEvaluationRange & InOutRange) const
```

AST · строки 1128–1194

```
1130 Если (!RootSequence)
1132   Завершает вызов без значения
1135 Объявляет — const FFrameRate TickRate = InOutRange.GetFrameRate();
1136 Объявляет — const UMovieScene* MovieScene = RootSequence->GetMovieScene();
1137 Объявляет — const float DayCycleSeconds = MovieScene->GetTickResolution().AsSeconds(MovieScene->GetPlaybackRange().GetUpperBoundValue());
1138 Объявляет — const float DayLengthHours = DayLength.ToHours();
1140 Объявляет — TRange<FFrameTime> Range = InOutRange.GetRange();
1143 Объявляет — auto TrySetBounds = [&Range, MovieScene](FFrameTime LowerBound, FFrameTime UpperBound) { // Warp the lower bound if possible if (Range.GetLowerBound().IsClosed()) { // Set the lower bound value while retaining the inclusivity Range.SetLowerBoundValue(LowerBound); } // Warp the upper bound if possible if (Range.GetUpperBound().IsClosed()) { // Set the upper bound value while retaining the inclusivity. // We are clamping to [0, PlaybackRangeUpperBound - 1] because our playback range has an exclusive upper bound. Range.SetUpperBoundValue(FMath::Clamp(UpperBound, FFrameTime(0), FFrameTime(MovieScene->GetPlaybackRange().GetUpperBoundValue() - 1))); } };
1162 Если (HasStaticTimeOfDay())
1164   Объявляет — const float StaticTimeInGameHours = GetStaticTimeOfDay();
1171   Объявляет — const FFrameTime LowerBound = (StaticTimeInGameHours * DayCycleSeconds / DayLengthHours) * TickRate;
1172   Объявляет — const FFrameTime UpperBound = (StaticTimeInGameHours * DayCycleSeconds / DayLengthHours) * TickRate;
1174   Вызывает TrySetBounds(LowerBound, UpperBound)
1178 Если (bUseInterpCurve && DayInterpCurve && !bForceDisableDayInterpCurve)
1180   Объявляет — const float LowerBoundTimeSeconds = static_cast<float>(Range.GetLowerBoundValue() / TickRate);
1181   Объявляет — float LowerBoundTimeInHours = DayLengthHours * LowerBoundTimeSeconds / DayCycleSeconds;
1182   Записывает в LowerBoundTimeInHours значение DayInterpCurve->FloatCurve.Eval(LowerBoundTimeInHours, LowerBoundTimeInHours)
1183   Объявляет — const FFrameTime LowerBound = (LowerBoundTimeInHours * DayCycleSeconds / DayLengthHours) * TickRate;
1185   Объявляет — const float UpperBoundTimeSeconds = static_cast<float>(Range.GetUpperBoundValue() / TickRate);
1186   Объявляет — float UpperBoundTimeInHours = DayLengthHours * UpperBoundTimeSeconds / DayCycleSeconds;
1187   Записывает в UpperBoundTimeInHours значение DayInterpCurve->FloatCurve.Eval(UpperBoundTimeInHours, UpperBoundTimeInHours)
1188   Объявляет — const FFrameTime UpperBound = (UpperBoundTimeInHours * DayCycleSeconds / DayLengthHours) * TickRate;
1190   Вызывает TrySetBounds(LowerBound, UpperBound)
1193 Вызывает InOutRange.ResetRange(Range)
```

<a id="sym-230092"></a>

## ADaySequenceActor::WarpEvaluationRange::__anon2195ebea0a02

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1144 · function

```
ADaySequenceActor::WarpEvaluationRange::__anon2195ebea0a02(FFrameTime LowerBound, FFrameTime UpperBound)
```

Лямбда AST · строки 1144–1159

```
1143 Захват лямбды — [&Range, MovieScene]
1146 Если (Range.GetLowerBound().IsClosed())
1149   Вызывает Range.SetLowerBoundValue(LowerBound)
1153 Если (Range.GetUpperBound().IsClosed())
1157   Вызывает Range.SetUpperBoundValue(FMath::Clamp(UpperBound, FFrameTime(0), FFrameTime(MovieScene->GetPlaybackRange().GetUpperBoundValue() - 1)))
```

<a id="sym-230093"></a>

## ADaySequenceActor::GetRunDayCycle

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1196 · function

```
bool ADaySequenceActor::GetRunDayCycle() const
```

AST · строки 1196–1199

```
1198 Возвращает bRunDayCycle
```

<a id="sym-230094"></a>

## ADaySequenceActor::SetRunDayCycle

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1201 · function

```
void ADaySequenceActor::SetRunDayCycle(bool bNewRunDayCycle)
```

Выполняет присваивание bRunDayCycle из bNewRunDayCycle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1201–1204

```
1203 Записывает в bRunDayCycle значение bNewRunDayCycle
```

<a id="sym-230095"></a>

## ADaySequenceActor::GetDayLength

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1206 · function

```
float ADaySequenceActor::GetDayLength() const
```

Возвращает результат DayLength.ToHours без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1206–1209

```
1208 Возвращает DayLength.ToHours()
```

<a id="sym-230096"></a>

## ADaySequenceActor::SetDayLength

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1211 · function

```
void ADaySequenceActor::SetDayLength(float InHours)
```

AST · строки 1211–1216

```
1214 Записывает в InHours значение FMath::Max(InHours, FDaySequenceTime::FromSeconds(1.f).ToHours())
1215 Записывает в DayLength значение FDaySequenceTime::FromHours(InHours)
```

<a id="sym-230097"></a>

## ADaySequenceActor::GetTimePerCycle

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1218 · function

```
float ADaySequenceActor::GetTimePerCycle() const
```

Возвращает результат TimePerCycle.ToHours без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1218–1221

```
1220 Возвращает TimePerCycle.ToHours()
```

<a id="sym-230098"></a>

## ADaySequenceActor::SetTimePerCycle

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1223 · function

```
void ADaySequenceActor::SetTimePerCycle(float InHours)
```

AST · строки 1223–1228

```
1226 Записывает в InHours значение FMath::Max(InHours, FDaySequenceTime::FromSeconds(1.f).ToHours())
1227 Записывает в TimePerCycle значение FDaySequenceTime::FromHours(InHours)
```

<a id="sym-230099"></a>

## ADaySequenceActor::SetPlayRate_Implementation

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1230 · function

```
void ADaySequenceActor::SetPlayRate_Implementation(float NewRate)
```

AST · строки 1230–1237

```
1232 Если (UDaySequencePlayer* Player = GetSequencePlayerInternal())
1235   Вызывает Player->SetPlayRate(NewRate * GetBasePlayRate())
```

<a id="sym-230100"></a>

## ADaySequenceActor::GetPlayRate

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1239 · function

```
float ADaySequenceActor::GetPlayRate() const
```

AST · строки 1239–1249

```
1242 Если (const UDaySequencePlayer* Player = GetSequencePlayerInternal())
1244   Возвращает Player->GetPlayRate() / GetBasePlayRate()
1248 Возвращает 1.f
```

<a id="sym-230101"></a>

## ADaySequenceActor::Multicast_SetTimePerCycle_Implementation

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1251 · function

```
void ADaySequenceActor::Multicast_SetTimePerCycle_Implementation(float InHours)
```

AST · строки 1251–1260

```
1253 Объявляет — using namespace UE::DaySequence;
1255 Объявляет — const ADaySequenceActor* CDO = GetClass()->GetDefaultObject<ADaySequenceActor>();
1256 Объявляет — const float DesiredPlayRate = CDO->TimePerCycle.ToHours() / InHours;
1259 Вызывает SetPlayRate_Implementation(DesiredPlayRate)
```

<a id="sym-230102"></a>

## ADaySequenceActor::GetInitialTimeOfDay

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1262 · function

```
float ADaySequenceActor::GetInitialTimeOfDay() const
```

Возвращает результат InitialTimeOfDay.ToHours без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1262–1265

```
1264 Возвращает InitialTimeOfDay.ToHours()
```

<a id="sym-230103"></a>

## ADaySequenceActor::SetInitialTimeOfDay

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1267 · function

```
void ADaySequenceActor::SetInitialTimeOfDay(float InHours)
```

AST · строки 1267–1271

```
1269 Записывает в InHours значение FMath::Clamp(InHours, 0.0f, GetDayLength())
1270 Записывает в InitialTimeOfDay значение FDaySequenceTime::FromHours(InHours)
```

<a id="sym-230104"></a>

## ADaySequenceActor::GetTimeOfDay

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1273 · function

```
float ADaySequenceActor::GetTimeOfDay() const
```

AST · строки 1273–1295

```
1275 Объявляет — float Result;
1276 Объявляет — UWorld* World = GetWorld();
1277 Объявляет — const UDaySequencePlayer* Player = GetSequencePlayerInternal();
1278 Если (HasValidRootSequence() && Player && World && World->IsGameWorld())
1280   Объявляет — const FQualifiedFrameTime CurrentFrameTime = Player->GetCurrentTime();
1281   Объявляет — const double CurrentTimeSeconds = CurrentFrameTime.AsSeconds();
1282   Объявляет — const float PlayerDurationSeconds = GetBaseDuration() * FDaySequenceTime::SecondsPerHour;
1283   Объявляет — const float SequenceRatio = CurrentTimeSeconds / PlayerDurationSeconds;
1284   Записывает в Result значение DayLength.ToHours() * SequenceRatio
1286 Иначе
1288   Ветка препроцессора — #if WITH_EDITOR
1289     Записывает в Result значение GetTimeOfDayPreview()
1290     Ветка препроцессора — #else
1291       Записывает в Result значение GetInitialTimeOfDay()
1294 Возвращает Result
```

<a id="sym-230105"></a>

## ADaySequenceActor::GetApparentTimeOfDay

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1297 · function

```
float ADaySequenceActor::GetApparentTimeOfDay() const
```

AST · строки 1297–1313

```
1299 Объявляет — using namespace UE::DaySequence;
1302 Объявляет — constexpr EStaticTimeChannel ApparentChannels = EStaticTimeChannel::FixedTime | EStaticTimeChannel::LocalFixedTime;
1303 Объявляет — float Time;
1304 Если (StaticTimeManager && StaticTimeManager->HasStaticTime(ApparentChannels))
1306   Записывает в Time значение StaticTimeManager->GetStaticTime(GetTimeOfDay(), DayLength.ToHours(), ApparentChannels)
1308 Иначе
1310   Записывает в Time значение GetTimeOfDay()
1312 Возвращает GetInterpCurveTimeOfDay(Time)
```

<a id="sym-230106"></a>

## ADaySequenceActor::GetTargetApparentTimeOfDay

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1315 · function

```
float ADaySequenceActor::GetTargetApparentTimeOfDay() const
```

AST · строки 1315–1330

```
1317 Объявляет — using namespace UE::DaySequence;
1319 Объявляет — constexpr EStaticTimeChannel ApparentChannels = EStaticTimeChannel::FixedTime | EStaticTimeChannel::LocalFixedTime;
1320 Объявляет — float Time;
1321 Если (StaticTimeManager && StaticTimeManager->HasStaticTime(ApparentChannels))
1323   Записывает в Time значение StaticTimeManager->GetTargetStaticTime(GetTimeOfDay(), ApparentChannels)
1325 Иначе
1327   Записывает в Time значение GetTimeOfDay()
1329 Возвращает Time
```

<a id="sym-230107"></a>

## ADaySequenceActor::SetTimeOfDay

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1332 · function

```
bool ADaySequenceActor::SetTimeOfDay(float InHours)
```

AST · строки 1332–1362

```
1334 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1335   Если (UE::DaySequence::CVarDumpStackTraceOnSetTimeOfDay.GetValueOnAnyThread())
1337     Вызывает FDebug::DumpStackTraceToLog(ELogVerbosity::Display)
1342 Объявляет — UWorld* World = GetWorld();
1343 Объявляет — UDaySequencePlayer* Player = GetSequencePlayerInternal();
1344 Если (HasValidRootSequence() && Player && World && World->IsGameWorld())
1346   Объявляет — const UMovieScene* MovieScene = RootSequence->GetMovieScene();
1347   Объявляет — const FFrameRate FrameRate = MovieScene->GetDisplayRate();
1350   Объявляет — const float PlayerDurationSeconds = GetBaseDuration() * FDaySequenceTime::SecondsPerHour;
1351   Объявляет — const float DayLengthRatio = FMath::Frac(InHours / GetDayLength());
1352   Объявляет — const float DayCycleSeconds = PlayerDurationSeconds * DayLengthRatio;
1355   Объявляет — FDaySequencePlaybackParams PlaybackParams;
1356   Записывает в PlaybackParams.Frame значение FrameRate.AsFrameTime(DayCycleSeconds)
1357   Записывает в PlaybackParams.UpdateMethod значение EUpdatePositionMethod::Play
1358   Вызывает Player->SetPlaybackPosition(PlaybackParams)
1359   Возвращает true
1361 Возвращает false
```

<a id="sym-230108"></a>

## ADaySequenceActor::HasStaticTimeOfDay

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1364 · function

```
bool ADaySequenceActor::HasStaticTimeOfDay() const
```

AST · строки 1364–1367

```
1366 Возвращает StaticTimeManager && StaticTimeManager->HasStaticTime()
```

<a id="sym-230109"></a>

## ADaySequenceActor::GetStaticTimeOfDay

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1369 · function

```
float ADaySequenceActor::GetStaticTimeOfDay() const
```

AST · строки 1369–1383

```
1371 Объявляет — using namespace UE::DaySequence;
1373 Объявляет — float Time;
1374 Если (HasStaticTimeOfDay())
1376   Записывает в Time значение StaticTimeManager->GetStaticTime(GetTimeOfDay(), DayLength.ToHours(), EStaticTimeChannel::FixedTime)
1378 Иначе
1380   Записывает в Time значение GetTimeOfDay()
1382 Возвращает Time
```

<a id="sym-230110"></a>

## ADaySequenceActor::RegisterStaticTimeContributor

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1385 · function

```
void ADaySequenceActor::RegisterStaticTimeContributor(const UE::DaySequence::FStaticTimeContributor & NewContributor) const
```

AST · строки 1385–1393

```
1387 Если (!StaticTimeManager)
1389   Завершает вызов без значения
1392 Вызывает StaticTimeManager->AddStaticTimeContributor(NewContributor)
```

<a id="sym-230111"></a>

## ADaySequenceActor::UnregisterStaticTimeContributor

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1395 · function

```
void ADaySequenceActor::UnregisterStaticTimeContributor(const UObject * InUserObject) const
```

AST · строки 1395–1403

```
1397 Если (!StaticTimeManager)
1399   Завершает вызов без значения
1402 Вызывает StaticTimeManager->RemoveStaticTimeContributor(InUserObject)
```

<a id="sym-230112"></a>

## ADaySequenceActor::GetInterpCurveTimeOfDay

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1405 · function

```
float ADaySequenceActor::GetInterpCurveTimeOfDay(float Time) const
```

AST · строки 1405–1409

```
1407 Объявляет — const bool bUseCurve = bUseInterpCurve && DayInterpCurve && !bForceDisableDayInterpCurve;
1408 Возвращает bUseCurve ? DayInterpCurve->FloatCurve.Eval(Time, Time) : Time
```

<a id="sym-230113"></a>

## ADaySequenceActor::RegisterBindingResolveFunction

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1411 · function

```
void ADaySequenceActor::RegisterBindingResolveFunction(FMovieSceneSequenceID SequenceID,FGuid Guid,TFunction<bool (TArray<UObject *,TInlineAllocator<1>> &)> InFunction)
```

AST · строки 1411–1416

```
1413 Вызывает UnregisterBindingResolveFunction(SequenceID, Guid)
1415 Записывает в BindingResolveFunctions.FindOrAdd(SequenceID).FindOrAdd(Guid) значение InFunction
```

<a id="sym-230114"></a>

## ADaySequenceActor::UnregisterBindingResolveFunction

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1418 · function

```
void ADaySequenceActor::UnregisterBindingResolveFunction(FMovieSceneSequenceID SequenceID,FGuid Guid)
```

AST · строки 1418–1434

```
1420 Если (auto* SubsequenceResolveFunctions = BindingResolveFunctions.Find(SequenceID))
1422   Если (Guid.IsValid())
1424     Вызывает SubsequenceResolveFunctions->Remove(Guid)
1428   Если (SubsequenceResolveFunctions->Num() == 0 || !Guid.IsValid())
1430     Записывает в SubsequenceResolveFunctions значение nullptr
1431     Вызывает BindingResolveFunctions.Remove(SequenceID)
```

<a id="sym-230115"></a>

## ADaySequenceActor::Play

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1436 · function

```
void ADaySequenceActor::Play()
```

AST · строки 1436–1451

```
1438 Если (!bRunDayCycle)
1440   Вызывает UE_LOGF(LogDaySequence, Warning, "Cannot begin/resume playback while bRunDayCycle is false.")
1441   Завершает вызов без значения
1444 Объявляет — UDaySequencePlayer* Player = GetSequencePlayerInternal();
1445 Объявляет — UWorld* World = GetWorld();
1446 Если (HasValidRootSequence() && Player && World && World->IsGameWorld())
1449   Вызывает Player->PlayLooping()
```

<a id="sym-230116"></a>

## ADaySequenceActor::Pause

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1453 · function

```
void ADaySequenceActor::Pause()
```

AST · строки 1453–1461

```
1455 Объявляет — UDaySequencePlayer* Player = GetSequencePlayerInternal();
1456 Объявляет — UWorld* World = GetWorld();
1457 Если (HasValidRootSequence() && Player && World && World->IsGameWorld())
1459   Вызывает Player->Pause()
```

<a id="sym-230117"></a>

## ADaySequenceActor::IsPlaying

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1463 · function

```
bool ADaySequenceActor::IsPlaying() const
```

AST · строки 1463–1471

```
1465 Если (const UDaySequencePlayer* Player = GetSequencePlayerInternal())
1467   Возвращает Player->IsPlaying()
1470 Возвращает false
```

<a id="sym-230118"></a>

## ADaySequenceActor::IsPaused

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1473 · function

```
bool ADaySequenceActor::IsPaused() const
```

AST · строки 1473–1481

```
1475 Если (const UDaySequencePlayer* Player = GetSequencePlayerInternal())
1477   Возвращает Player->IsPaused()
1480 Возвращает false
```

<a id="sym-230119"></a>

## ADaySequenceActor::GetRootSequence

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1483 · function

```
UDaySequence * ADaySequenceActor::GetRootSequence() const
```

AST · строки 1483–1486

```
1485 Возвращает RootSequence
```

<a id="sym-230120"></a>

## ADaySequenceActor::UpdateRootSequence

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1488 · function

```
void ADaySequenceActor::UpdateRootSequence(EUpdateRootSequenceMode Mode)
```

AST · строки 1488–1512

```
1490 Ветка препроцессора — #if WITH_EDITOR
1491   Вызывает FCoreUObjectDelegates::OnObjectModified.RemoveAll(this)
1494   Вызывает FCoreUObjectDelegates::OnObjectModified.AddWeakLambda(this, [this](UObject* InObject) { if (IsValid(InObject) && InObject->IsA(UDaySequenceCollectionAsset::StaticClass()) && DaySequenceCollections.Contains(InObject)) { // We update on next tick because calling UpdateScalabilitySequence here // is too early (our collection doesn't have the changes that triggered this invocation). UpdateRootSequenceOnTick(EUpdateRootSequenceMode::Reinitialize); } })
1505 Если (EnumHasAnyFlags(Mode, EUpdateRootSequenceMode::Reinitialize))
1508   Вызывает SubSections.Empty()
1509   Записывает в RootSequence значение nullptr
1511 Вызывает InitializeRootSequence()
```

<a id="sym-230121"></a>

## ADaySequenceActor::UpdateRootSequence::__anon2195ebea0b02

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1495 · function

```
ADaySequenceActor::UpdateRootSequence::__anon2195ebea0b02(UObject* InObject)
```

Лямбда AST · строки 1495–1502

```
1494 Захват лямбды — [this]
1496 Если (IsValid(InObject) && InObject->IsA(UDaySequenceCollectionAsset::StaticClass()) && DaySequenceCollections.Contains(InObject))
1500   Вызывает UpdateRootSequenceOnTick(EUpdateRootSequenceMode::Reinitialize)
```

<a id="sym-230122"></a>

## ADaySequenceActor::UpdateRootSequenceOnTick

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1515 · function

```
void ADaySequenceActor::UpdateRootSequenceOnTick(EUpdateRootSequenceMode Mode)
```

AST · строки 1515–1519

```
1517 Записывает в UpdateRootSequenceOnTickState.bUpdate значение true
1518 Обновляет UpdateRootSequenceOnTickState.Mode операцией |= с Mode
```

<a id="sym-230123"></a>

## ADaySequenceActor::GetPlaybackSettings

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1529 · function

```
FMovieSceneSequencePlaybackSettings ADaySequenceActor::GetPlaybackSettings(const UDaySequence * Sequence) const
```

AST · строки 1529–1563

```
1531 Объявляет — FMovieSceneSequencePlaybackSettings Settings;
1532 Записывает в Settings.bAutoPlay значение true
1533 Записывает в Settings.LoopCount.Value значение -1
1534 Записывает в Settings.bDisableCameraCuts значение true
1535 Записывает в Settings.PlayRate значение 1.0f
1536 Записывает в Settings.StartTime значение 0.0f
1539 Записывает в Settings.TickInterval.TickIntervalSeconds значение SequenceUpdateInterval
1542 Записывает в Settings.TickInterval.EvaluationBudgetMicroseconds значение UE::DaySequence::GFrameBudgetMicroseconds
1545 Записывает в Settings.bInheritTickIntervalFromOwner значение false
1547 Если (Sequence && Sequence->GetMovieScene())
1549   Записывает в Settings.PlayRate значение GetBasePlayRate()
1551   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1552     Объявляет — const float InitialHours = bOverrideInitialTimeOfDay ? GetTimeOfDayPreview() : GetInitialTimeOfDay();
1553     Ветка препроцессора — #else
1554       Объявляет — const float InitialHours = GetInitialTimeOfDay();
1557   Объявляет — const float StartRatio = FMath::Frac(InitialHours / GetDayLength());
1558   Объявляет — const float PlayerDurationSeconds = GetBaseDuration() * FDaySequenceTime::SecondsPerHour;
1559   Объявляет — const float DayCycleSeconds = PlayerDurationSeconds * StartRatio;
1560   Записывает в Settings.StartTime значение DayCycleSeconds
1562 Возвращает Settings
```

<a id="sym-230124"></a>

## ADaySequenceActor::IsDebugCategoryRegistered

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1566 · function

```
bool ADaySequenceActor::IsDebugCategoryRegistered(const FName & Category) const
```

AST · строки 1566–1569

```
1568 Возвращает DebugEntries.Find(Category) != nullptr
```

<a id="sym-230125"></a>

## ADaySequenceActor::RegisterDebugCategory

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1571 · function

```
void ADaySequenceActor::RegisterDebugCategory(const FName & Category,UE::DaySequence::FDebugCategoryDrawFunction DrawFunction)
```

AST · строки 1571–1582

```
1573 Объявляет — using namespace UE::DaySequence;
1575 Если (TPair<FDebugEntryArray, FDebugCategoryDrawFunction>* CategoryHandle = DebugEntries.Find(Category))
1577   Вызывает ensureMsgf(false, TEXT("Category \"%s\" is already registered with this DaySequenceActor."), *Category.ToString())
1578   Завершает вызов без значения
1581 Вызывает DebugEntries.Add(Category, TPair<FDebugEntryArray, FDebugCategoryDrawFunction>(FDebugEntryArray(), DrawFunction))
```

<a id="sym-230126"></a>

## ADaySequenceActor::RegisterDebugEntry

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1584 · function

```
void ADaySequenceActor::RegisterDebugEntry(const TWeakPtr<UE::DaySequence::FDaySequenceDebugEntry> & DebugEntry,const FName & Category)
```

AST · строки 1584–1597

```
1586 Объявляет — using namespace UE::DaySequence;
1588 Если (TPair<FDebugEntryArray, FDebugCategoryDrawFunction>* CategoryHandle = DebugEntries.Find(Category))
1590   Объявляет — FDebugEntryArray& Entries = CategoryHandle->Key;
1591   Вызывает Entries.AddUnique(DebugEntry)
1593 Иначе
1595   Вызывает ensureMsgf(false, TEXT("Category \"%s\" is not registered with this DaySequenceActor."), *Category.ToString())
```

<a id="sym-230127"></a>

## ADaySequenceActor::UnregisterDebugEntry

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1599 · function

```
void ADaySequenceActor::UnregisterDebugEntry(const TWeakPtr<UE::DaySequence::FDaySequenceDebugEntry> & DebugEntry,const FName & Category)
```

AST · строки 1599–1612

```
1601 Объявляет — using namespace UE::DaySequence;
1603 Если (TPair<FDebugEntryArray, FDebugCategoryDrawFunction>* CategoryValue = DebugEntries.Find(Category))
1605   Объявляет — FDebugEntryArray& Entries = CategoryValue->Key;
1606   Вызывает Entries.Remove(DebugEntry)
1608 Иначе
1610   Вызывает ensureMsgf(false, TEXT("Category \"%s\" is not registered with this DaySequenceActor."), *Category.ToString())
```

<a id="sym-230128"></a>

## ADaySequenceActor::OnShowDebugInfoDrawFunction

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1614 · function

```
void ADaySequenceActor::OnShowDebugInfoDrawFunction(UCanvas * Canvas,TArray<TSharedPtr<TMap<FString,FString>>> & Entries,const FString & Category)
```

AST · строки 1614–1733

```
1616 Объявляет — using namespace UE::DaySequence;
1619 Если (Entries.Num() == 0)
1621   Завершает вызов без значения
1624 Объявляет — FDisplayDebugManager& DisplayDebugManager = Canvas->DisplayDebugManager;
1625 Объявляет — const UFont* Font = GEngine->GetSmallFont();
1626 Вызывает DisplayDebugManager.SetFont(Font)
1631 Объявляет — float SpaceCharacterWidth = 0.f;
1632 Объявляет — float SpaceCharacterHeight = 0.f;
1633 Вызывает Font->GetCharSize(' ', SpaceCharacterWidth, SpaceCharacterHeight)
1635 Объявляет — const FString FieldSeparator = "    |    ";
1636 Объявляет — const int32 FieldSeparatorSize = Font->GetStringSize(&FieldSeparator[0]);
1640 Объявляет — TMap<FString, int32> LongestPropertyValues;
1641 Объявляет — int32 TotalExpectedRowLength = 0;
1642 Перебор — for (const auto& Entry : Entries)
1644   Перебор — for (const auto& Cell : *Entry)
1646     Объявляет — const int32 NewPropertySize = Font->GetStringSize(&Cell.Value[0]);
1648     Если (int32* ExistingPropertySize = LongestPropertyValues.Find(Cell.Key))
1652       Объявляет — const int32 IncreaseInPropertySize = FMath::Max(NewPropertySize - *ExistingPropertySize, 0);
1653       Обновляет *ExistingPropertySize операцией += с IncreaseInPropertySize
1654       Обновляет TotalExpectedRowLength операцией += с IncreaseInPropertySize
1659     Иначе
1664       Объявляет — const int32 IncreaseInRowLength = FMath::Max(NewPropertySize, Font->GetStringSize(&Cell.Key[0]));
1665       Вызывает LongestPropertyValues.Add(Cell.Key, IncreaseInRowLength)
1666       Обновляет TotalExpectedRowLength операцией += с IncreaseInRowLength
1669     Объявляет — int32& Length = LongestPropertyValues.FindOrAdd(Cell.Key, NewPropertySize);
1670     Записывает в Length значение FMath::Max(Length, NewPropertySize)
1674 Обновляет TotalExpectedRowLength операцией += с (LongestPropertyValues.Num() - 1) * FieldSeparatorSize
1678 Объявляет — auto PadToCenterString = [Font, SpaceCharacterWidth](const FString& StringToCenter, const int32 DesiredStringLength) { const int32 StringToCenterSize = Font->GetStringSize(&StringToCenter[0]); const int32 PadSpaceCount = FMath::CeilToInt((DesiredStringLength - StringToCenterSize) / SpaceCharacterWidth); const int32 PadLeftCount = PadSpaceCount / 2; const int32 PadRightCount = PadSpaceCount / 2 + PadSpaceCount % 2; // LeftPad/RightPad will attempt to pad with space such that the returned string's length is ChCount (the single parameter) // It is NOT padding by ChCount characters and it does not modify the internal string, it returns a copy. // So first we pad to the left by the current string size + the spaces we want on the left then we pad the returned // string by the original string size + the desired left spaces + the desired right spaces. return StringToCenter.LeftPad(StringToCenter.Len() + PadLeftCount).RightPad(StringToCenter.Len() + PadLeftCount + PadRightCount); };
1694 Объявляет — constexpr int32 NumInitialLineSkips = 3;
1695 Цикл — for (int Line = 0; Line < NumInitialLineSkips; ++Line)
1697   Вызывает DisplayDebugManager.DrawString("")
1702 Объявляет — const FString RowText = FieldSeparator + PadToCenterString("Category: " + Category, TotalExpectedRowLength) + FieldSeparator;
1703 Вызывает DisplayDebugManager.SetDrawColor(FColor::Yellow)
1704 Вызывает DisplayDebugManager.DrawString(RowText)
1709 Объявляет — FString RowText = FieldSeparator;
1711 Перебор — for (const auto& Property : LongestPropertyValues)
1713   Обновляет RowText операцией += с PadToCenterString(Property.Key, Property.Value) + FieldSeparator
1716 Вызывает DisplayDebugManager.DrawString(RowText)
1720 Вызывает DisplayDebugManager.SetDrawColor(FColor::White)
1721 Перебор — for (const auto& Entry : Entries)
1723   Объявляет — TMap<FString, FString>& EntryData = *Entry;
1724   Объявляет — FString RowText = FieldSeparator;
1726   Перебор — for (const auto& Property : LongestPropertyValues)
1728     Обновляет RowText операцией += с PadToCenterString(EntryData.Find(Property.Key) ? EntryData[Property.Key] : "None", Property.Value) + FieldSeparator
1731   Вызывает DisplayDebugManager.DrawString(RowText)
```

<a id="sym-230129"></a>

## ADaySequenceActor::OnShowDebugInfoDrawFunction::__anon2195ebea0c02

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1679 · function

```
ADaySequenceActor::OnShowDebugInfoDrawFunction::__anon2195ebea0c02(const FString& StringToCenter, const int32 DesiredStringLength)
```

Лямбда AST · строки 1679–1690

```
1678 Захват лямбды — [Font, SpaceCharacterWidth]
1680 Объявляет — const int32 StringToCenterSize = Font->GetStringSize(&StringToCenter[0]);
1681 Объявляет — const int32 PadSpaceCount = FMath::CeilToInt((DesiredStringLength - StringToCenterSize) / SpaceCharacterWidth);
1682 Объявляет — const int32 PadLeftCount = PadSpaceCount / 2;
1683 Объявляет — const int32 PadRightCount = PadSpaceCount / 2 + PadSpaceCount % 2;
1689 Возвращает StringToCenter.LeftPad(StringToCenter.Len() + PadLeftCount).RightPad(StringToCenter.Len() + PadLeftCount + PadRightCount)
```

<a id="sym-230130"></a>

## ADaySequenceActor::OnShowDebugInfo

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1735 · function

```
void ADaySequenceActor::OnShowDebugInfo(AHUD * HUD,UCanvas * Canvas,const FDebugDisplayInfo & DisplayInfo,float & YL,float & YPos)
```

AST · строки 1735–1818

```
1737 Объявляет — using namespace UE::DaySequence;
1739 Если (!Canvas || !GEngine || GetNetMode() == NM_DedicatedServer || !HUD || GetWorld() != HUD->GetWorld())
1741   Завершает вызов без значения
1744 Ветка препроцессора — #if WITH_EDITOR
1746   Если (const UWorld* World = GetWorld(); World && World->WorldType == EWorldType::Editor)
1748     Завершает вызов без значения
1752 Записывает в DebugEntries значение DebugEntries.FilterByPredicate([](const TPair<FName, TPair<FDebugEntryArray, FDebugCategoryDrawFunction>>& Category) { return !Category.Value.Key.IsEmpty(); })
1756 Объявляет — auto RemoveStaleEntriesAndGetPinnedArray = [](FDebugEntryArray& InWeakArray, TArray<TSharedPtr<TMap<FString, FString>>>& OutSharedArray) { // Shouldn't reduce existing capacity, so in theory the total number // of allocations here will be <= the size of the largest array in DebugEntries OutSharedArray.Reset(); auto RemovePredicate = [](const TWeakPtr<FDaySequenceDebugEntry>& Entry){ return !Entry.IsValid(); }; InWeakArray.RemoveAll(RemovePredicate); auto TransformPredicate = [](const TWeakPtr<FDaySequenceDebugEntry>& Entry){ return Entry.Pin()->ShowCondition(); }; auto TransformFunction = [](const TWeakPtr<FDaySequenceDebugEntry>& Entry){ return Entry.Pin()->GetData(); }; Algo::TransformIf(InWeakArray, OutSharedArray, TransformPredicate, TransformFunction); };
1770 Операция — class FDebugEntriesLessThan { public: bool operator()(const TWeakPtr<FDaySequenceDebugEntry>& LHS, const TWeakPtr<FDaySequenceDebugEntry>& RHS) const { const TSharedPtr<FDaySequenceDebugEntry> PinnedLHS = LHS.Pin(); const TSharedPtr<FDaySequenceDebugEntry> PinnedRHS = RHS.Pin(); if (PinnedLHS && PinnedRHS) { return (PinnedLHS->GetNumericValue ? PinnedLHS->GetNumericValue() : 0) < (PinnedRHS->GetNumericValue ? PinnedRHS->GetNumericValue() : 0); } // LHS is expired & RHS is valid, expired elements are always less than valid elements. if (PinnedLHS) { return false; } // LHS is valid & RHS is expired, expired elements are always less than valid elements. if (PinnedRHS) { return true; } // If both are expired, then we consider the values equal (so LHS is not less than RHS). return false; } }
1801 Объявляет — TArray<TSharedPtr<TMap<FString, FString>>> EntriesToDraw;
1802 Перебор — for (TPair<FName, TPair<FDebugEntryArray, FDebugCategoryDrawFunction>>& Category : DebugEntries)
1806   Если (HUD->ShouldDisplayDebug(ShowDebug_GeneralCategory) || HUD->ShouldDisplayDebug(Category.Key))
1808     Объявляет — FDebugEntryArray& Entries = Category.Value.Key;
1809     Объявляет — FDebugCategoryDrawFunction& DrawFunction = Category.Value.Value;
1811     Вызывает Entries.StableSort(FDebugEntriesLessThan())
1813     Вызывает RemoveStaleEntriesAndGetPinnedArray(Entries, EntriesToDraw)
1815     Вызывает DrawFunction(Canvas, EntriesToDraw, Category.Key.ToString())
```

<a id="sym-230131"></a>

## ADaySequenceActor::OnShowDebugInfo::__anon2195ebea0d02

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1752 · function

```
ADaySequenceActor::OnShowDebugInfo::__anon2195ebea0d02(const TPair<FName, TPair<FDebugEntryArray, FDebugCategoryDrawFunction>>& Category)
```

Лямбда AST · строки 1752–1754

```
1752 Захват лямбды — []
1753 Возвращает !Category.Value.Key.IsEmpty()
```

<a id="sym-230132"></a>

## ADaySequenceActor::OnShowDebugInfo::__anon2195ebea0e02

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1757 · function

```
ADaySequenceActor::OnShowDebugInfo::__anon2195ebea0e02(FDebugEntryArray& InWeakArray, TArray<TSharedPtr<TMap<FString, FString>>>& OutSharedArray)
```

Лямбда AST · строки 1757–1768

```
1756 Захват лямбды — []
1760 Вызывает OutSharedArray.Reset()
1762 Объявляет — auto RemovePredicate = [](const TWeakPtr<FDaySequenceDebugEntry>& Entry){ return !Entry.IsValid(); };
1763 Вызывает InWeakArray.RemoveAll(RemovePredicate)
1765 Объявляет — auto TransformPredicate = [](const TWeakPtr<FDaySequenceDebugEntry>& Entry){ return Entry.Pin()->ShowCondition(); };
1766 Объявляет — auto TransformFunction = [](const TWeakPtr<FDaySequenceDebugEntry>& Entry){ return Entry.Pin()->GetData(); };
1767 Вызывает Algo::TransformIf(InWeakArray, OutSharedArray, TransformPredicate, TransformFunction)
```

<a id="sym-230133"></a>

## ADaySequenceActor::OnShowDebugInfo::__anon2195ebea0e02::__anon2195ebea0f02

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1762 · function

```
ADaySequenceActor::OnShowDebugInfo::__anon2195ebea0e02::__anon2195ebea0f02(const TWeakPtr<FDaySequenceDebugEntry>& Entry)
```

Лямбда AST · строки 1762–1762

```
1762 Захват лямбды — []
1762 Возвращает !Entry.IsValid()
```

<a id="sym-230134"></a>

## ADaySequenceActor::OnShowDebugInfo::__anon2195ebea0e02::__anon2195ebea1002

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1765 · function

```
ADaySequenceActor::OnShowDebugInfo::__anon2195ebea0e02::__anon2195ebea1002(const TWeakPtr<FDaySequenceDebugEntry>& Entry)
```

Лямбда AST · строки 1765–1765

```
1765 Захват лямбды — []
1765 Возвращает Entry.Pin()->ShowCondition()
```

<a id="sym-230135"></a>

## ADaySequenceActor::OnShowDebugInfo::__anon2195ebea0e02::__anon2195ebea1102

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1766 · function

```
ADaySequenceActor::OnShowDebugInfo::__anon2195ebea0e02::__anon2195ebea1102(const TWeakPtr<FDaySequenceDebugEntry>& Entry)
```

Лямбда AST · строки 1766–1766

```
1766 Захват лямбды — []
1766 Возвращает Entry.Pin()->GetData()
```

<a id="sym-230136"></a>

## ADaySequenceActor::OnShowDebugInfo::FDebugEntriesLessThan::operator ()

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1774 · function

```
bool ADaySequenceActor::OnShowDebugInfo::FDebugEntriesLessThan::operator ()(const TWeakPtr<FDaySequenceDebugEntry> & LHS,const TWeakPtr<FDaySequenceDebugEntry> & RHS) const
```

AST · строки 1774–1798

```
1776 Объявляет — const TSharedPtr<FDaySequenceDebugEntry> PinnedLHS = LHS.Pin();
1777 Объявляет — const TSharedPtr<FDaySequenceDebugEntry> PinnedRHS = RHS.Pin();
1779 Если (PinnedLHS && PinnedRHS)
1781   Возвращает (PinnedLHS->GetNumericValue ? PinnedLHS->GetNumericValue() : 0) < (PinnedRHS->GetNumericValue ? PinnedRHS->GetNumericValue() : 0)
1785 Если (PinnedLHS)
1787   Возвращает false
1791 Если (PinnedRHS)
1793   Возвращает true
1797 Возвращает false
```

<a id="sym-230137"></a>

## ADaySequenceActor::GetOrInstantiateConditionTag

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1821 · function

```
TObjectPtr<UDaySequenceConditionTag> ADaySequenceActor::GetOrInstantiateConditionTag(const TSubclassOf<UDaySequenceConditionTag> & ConditionClass)
```

AST · строки 1821–1870

```
1828 Если (*ConditionClass == nullptr || !ConditionClass->IsChildOf(UDaySequenceConditionTag::StaticClass()) || FUObjectThreadContext::Get().IsRoutingPostLoad)
1830   Возвращает nullptr
1834 Если (!TrackConditionMap.Contains(*ConditionClass) || (TrackConditionMap.Contains(*ConditionClass) && !IsValid(TrackConditionMap[*ConditionClass])))
1836   Вызывает TrackConditionMap.Remove(*ConditionClass)
1837   Вызывает TrackConditionMap.Add(*ConditionClass, NewObject<UDaySequenceConditionTag>(this, ConditionClass))
1838   Объявляет — UDaySequenceConditionTag* ConditionTag = TrackConditionMap[*ConditionClass];
1840   Объявляет — UWorld* World = GetWorld();
1842   Выбор ветви — switch (TrackConditionMap[*ConditionClass]->GetInitializationPhase())
1844     Ветка EDaySequenceConditionTagInitializationPhase::Immediate
1845       Вызывает ConditionTag->Initialize()
1846       Выходит из ближайшего цикла или switch — break;
1848     Ветка EDaySequenceConditionTagInitializationPhase::GameStateReady
1849       Если (World)
1851         Вызывает World->GameStateSetEvent.AddWeakLambda(ConditionTag, [this, ConditionTag](AGameStateBase*) { ConditionTag->Initialize(); InvalidateMuteStates(); })
1857         Если (World->GetGameState())
1859           Вызывает ConditionTag->Initialize()
1862       Выходит из ближайшего цикла или switch — break;
1864     Ветка default
1865       Выходит из ближайшего цикла или switch — break;
1869 Возвращает TrackConditionMap[*ConditionClass]
```

<a id="sym-230138"></a>

## ADaySequenceActor::GetOrInstantiateConditionTag::__anon2195ebea1202

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1852 · function

```
ADaySequenceActor::GetOrInstantiateConditionTag::__anon2195ebea1202(AGameStateBase*)
```

Лямбда AST · строки 1852–1855

```
1851 Захват лямбды — [this, ConditionTag]
1853 Вызывает ConditionTag->Initialize()
1854 Вызывает InvalidateMuteStates()
```

<a id="sym-230139"></a>

## ADaySequenceActor::EvaluateSequenceConditions

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1872 · function

```
bool ADaySequenceActor::EvaluateSequenceConditions(bool bInitialMuteState,const FDaySequenceConditionSet::FConditionValueMap & InConditions)
```

AST · строки 1872–1889

```
1874 Объявляет — bool bMuted = bInitialMuteState;
1876 Перебор — for (const TTuple<TSubclassOf<UDaySequenceConditionTag>, bool>& Element : InConditions)
1878   Объявляет — const TSubclassOf<UDaySequenceConditionTag>& ConditionClass = Element.Key;
1879   Объявляет — const bool& ExpectedValue = Element.Value;
1881   Если (const TObjectPtr<UDaySequenceConditionTag> ConditionInstance = GetOrInstantiateConditionTag(ConditionClass))
1884     Обновляет bMuted операцией |= с ConditionInstance->Evaluate() != ExpectedValue
1888 Возвращает bMuted
```

<a id="sym-230140"></a>

## ADaySequenceActor::BindToConditionCallbacks

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1891 · function

```
void ADaySequenceActor::BindToConditionCallbacks(UObject * LifetimeObject,const FDaySequenceConditionSet::FConditionValueMap & InConditions,const TFunction<void (void)> & InFunction)
```

AST · строки 1891–1903

```
1893 Перебор — for (const TTuple<TSubclassOf<UDaySequenceConditionTag>, bool>& Element : InConditions)
1895   Объявляет — const TSubclassOf<UDaySequenceConditionTag>& ConditionClass = Element.Key;
1897   Если (const TObjectPtr<UDaySequenceConditionTag> ConditionInstance = GetOrInstantiateConditionTag(ConditionClass))
1900     Вызывает ConditionInstance->GetOnConditionValueChanged().AddWeakLambda(LifetimeObject, InFunction)
```

<a id="sym-230141"></a>

## ADaySequenceActor::HandleConditionReinstanced

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActor.cpp, строка 1906 · function

```
void ADaySequenceActor::HandleConditionReinstanced(const FCoreUObjectDelegates::FReplacementObjectMap & OldToNewInstanceMap)
```

AST · строки 1906–1924

```
1908 Перебор — for (const TPair<UObject*, UObject*>& Pair : OldToNewInstanceMap)
1910   Если (Pair.Key->IsTemplate())
1912     Переходит к следующей итерации — continue;
1916   Если (UDaySequenceConditionTag* OldTag = Cast<UDaySequenceConditionTag>(Pair.Key))
1918     Если (UDaySequenceConditionTag* NewTag = Cast<UDaySequenceConditionTag>(Pair.Value))
1920       Записывает в NewTag->GetOnConditionValueChanged() значение OldTag->GetOnConditionValueChanged()
```

<a id="sym-230142"></a>

## DaySequenceActorSpawnerLocals::GetLevelStreaming

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActorSpawner.cpp, строка 27 · function

```
ULevelStreaming * DaySequenceActorSpawnerLocals::GetLevelStreaming(const FName & DesiredLevelName,const UWorld * World)
```

AST · строки 27–60

```
29 Если (DesiredLevelName == NAME_None)
31   Возвращает nullptr
34 Объявляет — const TArray<ULevelStreaming*>& StreamingLevels = World->GetStreamingLevels();
35 Объявляет — FString SafeLevelNameString = DesiredLevelName.ToString();
36 Если (FPackageName::IsShortPackageName(SafeLevelNameString))
39   Вызывает SafeLevelNameString.InsertAt(0, '/')
42 Ветка препроцессора — #if WITH_EDITOR
43   Объявляет — FWorldContext* WorldContext = GEngine->GetWorldContextFromWorld(World);
44   Если (WorldContext && WorldContext->PIEInstance != INDEX_NONE)
46     Записывает в SafeLevelNameString значение UWorld::ConvertToPIEPackageName(SafeLevelNameString, WorldContext->PIEInstance)
51 Перебор — for (ULevelStreaming* LevelStreaming : StreamingLevels)
53   Если (LevelStreaming && LevelStreaming->GetWorldAssetPackageName().EndsWith(SafeLevelNameString, ESearchCase::IgnoreCase))
55     Возвращает LevelStreaming
59 Возвращает nullptr
```

<a id="sym-230143"></a>

## FDaySequenceActorSpawner::CreateObjectSpawner

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActorSpawner.cpp, строка 63 · function

```
TSharedRef<IMovieSceneObjectSpawner> FDaySequenceActorSpawner::CreateObjectSpawner()
```

Возвращает результат MakeShareable с аргументами new FDaySequenceActorSpawner. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает MakeShareable(new FDaySequenceActorSpawner)
```

<a id="sym-230144"></a>

## FDaySequenceActorSpawner::GetSupportedTemplateType

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActorSpawner.cpp, строка 68 · function

```
UClass * FDaySequenceActorSpawner::GetSupportedTemplateType() const
```

Возвращает результат AActor::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает AActor::StaticClass()
```

<a id="sym-230145"></a>

## FDaySequenceActorSpawner::SpawnObject

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActorSpawner.cpp, строка 73 · function

```
UObject * FDaySequenceActorSpawner::SpawnObject(FMovieSceneSpawnable & Spawnable,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState)
```

AST с фрагментами · строки 73–256

```
75 Объявляет — AActor* ObjectTemplate = Cast<AActor>(Spawnable.GetObjectTemplate());
76 Если (!ObjectTemplate)
78   Возвращает nullptr
81 Если (!ensure(!ObjectTemplate->GetClass()->HasAnyClassFlags(CLASS_NewerVersionExists)))
83   Возвращает nullptr
86 Объявляет — const EObjectFlags ObjectFlags = RF_Transient | RF_Transactional;
92 Объявляет — UObject* PlaybackContext = SharedPlaybackState->GetPlaybackContext();
93 Объявляет — UWorld* WorldContext = PlaybackContext->GetWorld();
95 Объявляет — FName DesiredLevelName = Spawnable.GetLevelName();
96 Если (DesiredLevelName != NAME_None)
98   Если (WorldContext && WorldContext->GetFName() == DesiredLevelName)
102   Иначе
104     Объявляет — ULevelStreaming* LevelStreaming = DaySequenceActorSpawnerLocals::GetLevelStreaming(DesiredLevelName, WorldContext);
105     Если (LevelStreaming && LevelStreaming->GetWorldAsset().IsValid())
107       Записывает в WorldContext значение LevelStreaming->GetWorldAsset().Get()
109     Иначе
111       Вызывает UE_LOGF(LogMovieScene, Warning, "Can't find sublevel '%ls' to spawn '%ls' into, defaulting to Persistent level", *DesiredLevelName.ToString(), *Spawnable.GetName())
116 Если (WorldContext == nullptr)
118   Вызывает UE_LOGF(LogMovieScene, Warning, "Can't find world to spawn '%ls' into, defaulting to Persistent level", *Spawnable.GetName())
120   Записывает в WorldContext значение GWorld
124 Объявляет — const bool bUseNetAddressableName = Spawnable.bNetAddressableName && (WorldContext->WorldType != EWorldType::Editor) && (WorldContext->GetNetMode() != ENetMode::NM_Standalone);
126 Объявляет — FName SpawnName = bUseNetAddressableName ? Spawnable.GetNetAddressableName(SharedPlaybackState, TemplateID) : #if WITH_EDITOR // Construct the object with the same name that we will set later on the actor to avoid renaming it inside SetActorLabel MakeUniqueObjectName(WorldContext->PersistentLevel, ObjectTemplate->GetClass(), *Spawnable.GetName());
130 Операция — #else
131 Операция — NAME_None
132 Операция — #endif
135 Если (!SpawnName.IsNone())
137   Объявляет — UObject* ExistingObject = StaticFindObjectFast(nullptr, WorldContext->PersistentLevel, SpawnName);
138   Если (ExistingObject)
140     Объявляет — FName DefunctName = MakeUniqueObjectName(WorldContext->PersistentLevel, ExistingObject->GetClass());
141     Вызывает ExistingObject->Rename(*DefunctName.ToString(), nullptr)
146 Объявляет — FActorSpawnParameters SpawnInfo;
148 Записывает в SpawnInfo.Name значение SpawnName
149 Записывает в SpawnInfo.ObjectFlags значение ObjectFlags
150 Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
154 Записывает в SpawnInfo.bDeferConstruction значение true
155 Записывает в SpawnInfo.Template значение ObjectTemplate
156 Записывает в SpawnInfo.OverrideLevel значение WorldContext->PersistentLevel
159 Объявляет — FTransform SpawnTransform;
161 Если (USceneComponent* RootComponent = ObjectTemplate->GetRootComponent())
163   Вызывает SpawnTransform.SetTranslation(RootComponent->GetRelativeLocation())
164   Вызывает SpawnTransform.SetRotation(RootComponent->GetRelativeRotation().Quaternion())
165   Вызывает SpawnTransform.SetScale3D(RootComponent->GetRelativeScale3D())
167 Иначе
169   Записывает в SpawnTransform значение Spawnable.SpawnTransform
174 Перебор — for (UActorComponent* Component : ObjectTemplate->GetComponents())
176   Если (UParticleSystemComponent* ParticleComponent = Cast<UParticleSystemComponent>(Component))
179     Вызывает ParticleComponent->SetActiveFlag(false)
180     Записывает в Component->bAutoActivate значение false
185 Объявляет — AActor* SpawnedActor = WorldContext->SpawnActorAbsolute(ObjectTemplate->GetClass(), SpawnTransform, SpawnInfo);
186 Если (!SpawnedActor)
188   Возвращает nullptr
199 Ветка препроцессора — #if WITH_EDITOR
200   Записывает в SpawnedActor->bIsEditorPreviewActor значение false
204 Вызывает SpawnedActor->Tags.AddUnique(SequencerActorTag)
205 Если (bUseNetAddressableName)
207   Вызывает SpawnedActor->SetNetAddressable()
210 Ветка препроцессора — #if WITH_EDITOR
211   Если (GIsEditor)
214     Вызывает SpawnedActor->SetFlags(RF_Transactional)
216     Перебор — for (UActorComponent* Component : SpawnedActor->GetComponents())
218       Если (Component)
220         Вызывает Component->SetFlags(RF_Transactional)
226 Если (UMovieSceneEntitySystemLinker* Linker = SharedPlaybackState->GetLinker())
228   Если (UMovieSceneDeferredComponentMovementSystem* DeferredMovementSystem = Linker->FindSystem<UMovieSceneDeferredComponentMovementSystem>())
230     Перебор — for (UActorComponent* ActorComponent : SpawnedActor->GetComponents())
232       Если (USceneComponent* SceneComponent = Cast<USceneComponent>(ActorComponent))
234         Вызывает DeferredMovementSystem->DeferMovementUpdates(SceneComponent)
240 Объявляет — const bool bIsDefaultTransform = true;
241 Вызывает SpawnedActor->FinishSpawning(SpawnTransform, bIsDefaultTransform)
243 Ветка препроцессора — #if WITH_EDITOR
244   Объявляет — const IConsoleVariable* AllowSetActorLabelCvar = IConsoleManager::Get().FindConsoleVariable(TEXT("LevelSequence.EnableReadableActorLabelsForSpawnables"));
245   Объявляет — const bool bAllowSetActorLabel = AllowSetActorLabelCvar && AllowSetActorLabelCvar->GetBool();
249   Если ((WorldContext->WorldType == EWorldType::Editor) || bAllowSetActorLabel)
251     Вызывает SpawnedActor->SetActorLabel(Spawnable.GetName())
255 Возвращает SpawnedActor
```

<a id="sym-230146"></a>

## FDaySequenceActorSpawner::DestroySpawnedObject

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceActorSpawner.cpp, строка 258 · function

```
void FDaySequenceActorSpawner::DestroySpawnedObject(UObject & Object)
```

AST · строки 258–288

```
260 Объявляет — AActor* Actor = Cast<AActor>(&Object);
261 Если (!ensure(Actor))
263   Завершает вызов без значения
266 Ветка препроцессора — #if WITH_EDITOR
267   Если (GIsEditor)
270     Вызывает Actor->ClearFlags(RF_Transactional)
271     Перебор — for (UActorComponent* Component : Actor->GetComponents())
273       Если (Component)
275         Вызывает Component->ClearFlags(RF_Transactional)
281 Объявляет — UWorld* World = Actor->GetWorld();
282 Если (World)
284   Объявляет — const bool bNetForce = false;
285   Объявляет — const bool bShouldModifyLevel = false;
286   Вызывает World->DestroyActor(Actor, bNetForce, bShouldModifyLevel)
```

<a id="sym-230147"></a>

## FDaySequenceBindingReference::FDaySequenceBindingReference

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceBindingReference.cpp, строка 16 · function

```
FDaySequenceBindingReference::FDaySequenceBindingReference(UObject * InObject,UObject * InContext)
```

AST с фрагментами · строки 16–53

```
18 Вызывает check(InContext && InObject)
21 Если (InObject == InContext)
23   Завершает вызов без значения
28 Объявляет — const bool bIsComponentBinding = InObject->IsIn(InContext);
29 Если (bIsComponentBinding)
31   Записывает в ObjectPath значение InObject->GetPathName(InContext)
33 Иначе
35   Объявляет — FString FullPath = InObject->GetPathName();
37   Ветка препроцессора — #if WITH_EDITORONLY_DATA
38     Объявляет — UPackage* ObjectPackage = InObject->GetOutermost();
40     Если (ensure(ObjectPackage))
43       Если (ObjectPackage->GetPIEInstanceID() != INDEX_NONE)
45         Объявляет — FString PIEPrefix = FString::Printf(PLAYWORLD_PACKAGE_PREFIX TEXT("_%d_"), ObjectPackage->GetPIEInstanceID());
46         Вызывает FullPath.ReplaceInline(*PIEPrefix, TEXT(""))
51   Записывает в ExternalObjectPath значение FSoftObjectPath(FullPath)
```

<a id="sym-230148"></a>

## FDaySequenceBindingReference::DefaultRootBinding

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceBindingReference.cpp, строка 55 · function

```
FDaySequenceBindingReference FDaySequenceBindingReference::DefaultRootBinding()
```

Возвращает результат SpecializedBinding с аргументами EDaySequenceBindingReferenceSpecialization::Root. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает SpecializedBinding(EDaySequenceBindingReferenceSpecialization::Root)
```

<a id="sym-230149"></a>

## FDaySequenceBindingReference::SpecializedBinding

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceBindingReference.cpp, строка 60 · function

```
FDaySequenceBindingReference FDaySequenceBindingReference::SpecializedBinding(EDaySequenceBindingReferenceSpecialization Specialization)
```

AST · строки 60–65

```
62 Объявляет — FDaySequenceBindingReference Default;
63 Записывает в Default.Specialization значение Specialization
64 Возвращает Default
```

<a id="sym-230150"></a>

## FDaySequenceBindingReference::Resolve

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceBindingReference.cpp, строка 67 · function

```
UObject * FDaySequenceBindingReference::Resolve(UObject * InContext) const
```

AST · строки 67–129

```
69 Если (InContext == nullptr)
71   Возвращает nullptr
75 Вызывает check(InContext->IsA<AActor>())
78 Если (ExternalObjectPath.IsNull() && ObjectPath.Len() == 0)
80   Выбор ветви — switch(Specialization)
82     Ветка EDaySequenceBindingReferenceSpecialization::None
83     Ветка EDaySequenceBindingReferenceSpecialization::Root
85       Объявляет — ADaySequenceActor* DaySequenceActor = Cast<ADaySequenceActor>(InContext);
86       Вызывает ensureMsgf(DaySequenceActor, TEXT("Failed to locate the currently playing back day sequence actor - was InContext provided incorrectly?"))
87       Возвращает DaySequenceActor
91     Ветка default
92     Ветка EDaySequenceBindingReferenceSpecialization::CameraModifier
93       Возвращает nullptr
97 Если (!ExternalObjectPath.IsNull())
100   Объявляет — FSoftObjectPath TempPath = ExternalObjectPath.ToSoftObjectPath();
105   Вызывает TempPath.PreSavePath()
107   Ветка препроцессора — #if WITH_EDITORONLY_DATA
112     Объявляет — const int32 ContextPlayInEditorID = InContext ? InContext->GetOutermost()->GetPIEInstanceID() : INDEX_NONE;
113     Объявляет — FTemporaryPlayInEditorIDOverride PIEGuard(ContextPlayInEditorID);
116   Объявляет — UObject* ResultObject = TempPath.ResolveObject();
117   Возвращает ResultObject
119 Иначе
122   Если (UE::IsSavingPackage(nullptr) || IsGarbageCollecting())
124     Возвращает nullptr
127   Возвращает FindObject<UObject>(InContext, *ObjectPath, EFindObjectFlags::None)
```

<a id="sym-230151"></a>

## FDaySequenceBindingReference::operator ==

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceBindingReference.cpp, строка 131 · function

```
bool FDaySequenceBindingReference::operator ==(const FDaySequenceBindingReference & Other) const
```

AST · строки 131–134

```
133 Возвращает ExternalObjectPath == Other.ExternalObjectPath && ObjectPath == Other.ObjectPath
```

<a id="sym-230152"></a>

## FDaySequenceBindingReference::PerformLegacyFixup

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceBindingReference.cpp, строка 137 · function

```
void FDaySequenceBindingReference::PerformLegacyFixup()
```

AST · строки 137–152

```
140 Объявляет — const UClass* ClassPtr = ObjectClass_DEPRECATED.IsPending() ? ObjectClass_DEPRECATED.LoadSynchronous() : ObjectClass_DEPRECATED.Get();
141 Если (ClassPtr && ClassPtr->IsChildOf(ADaySequenceActor::StaticClass()))
143   Вызывает ObjectPath.Empty()
144   Вызывает ExternalObjectPath.Reset()
148 Если (ExternalObjectPath.IsNull() && ObjectPath.Len() == 0 && Specialization == EDaySequenceBindingReferenceSpecialization::None)
150   Записывает в Specialization значение EDaySequenceBindingReferenceSpecialization::Root
```

<a id="sym-230153"></a>

## FDaySequenceBindingReferences::HasBinding

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceBindingReference.cpp, строка 155 · function

```
bool FDaySequenceBindingReferences::HasBinding(const FGuid & ObjectId) const
```

AST · строки 155–158

```
157 Возвращает BindingIdToReferences.Contains(ObjectId) || AnimSequenceInstances.Contains(ObjectId)
```

<a id="sym-230154"></a>

## FDaySequenceBindingReferences::AddBinding

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceBindingReference.cpp, строка 160 · function

```
void FDaySequenceBindingReferences::AddBinding(const FGuid & ObjectId,UObject * InObject,UObject * InContext)
```

AST · строки 160–170

```
162 Если (InObject->IsA<UAnimInstance>())
164   Вызывает AnimSequenceInstances.Add(ObjectId)
166 Иначе
168   Вызывает BindingIdToReferences.FindOrAdd(ObjectId).References.Emplace(InObject, InContext)
```

<a id="sym-230155"></a>

## FDaySequenceBindingReferences::AddDefaultBinding

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceBindingReference.cpp, строка 172 · function

```
void FDaySequenceBindingReferences::AddDefaultBinding(const FGuid & ObjectId)
```

Передаёт управление AddSpecializedBinding с аргументами ObjectId, EDaySequenceBindingReferenceSpecialization::Root. Сам вызов записан как отдельная инструкция.

AST · строки 172–175

```
174 Вызывает AddSpecializedBinding(ObjectId, EDaySequenceBindingReferenceSpecialization::Root)
```

<a id="sym-230156"></a>

## FDaySequenceBindingReferences::AddSpecializedBinding

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceBindingReference.cpp, строка 177 · function

```
void FDaySequenceBindingReferences::AddSpecializedBinding(const FGuid & ObjectId,EDaySequenceBindingReferenceSpecialization Specialization)
```

AST · строки 177–182

```
179 Вызывает BindingIdToReferences.FindOrAdd(ObjectId).References.Emplace(FDaySequenceBindingReference::SpecializedBinding(Specialization))
180 Записывает в SpecializedReferenceToGuid.FindOrAdd(Specialization) значение ObjectId
181 Записывает в GuidToSpecializedReference.FindOrAdd(ObjectId) значение Specialization
```

<a id="sym-230157"></a>

## FDaySequenceBindingReferences::FindSpecializedBinding

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceBindingReference.cpp, строка 184 · function

```
FGuid FDaySequenceBindingReferences::FindSpecializedBinding(EDaySequenceBindingReferenceSpecialization Specialization) const
```

AST · строки 184–188

```
186 Объявляет — const FGuid* BindingGuid = SpecializedReferenceToGuid.Find(Specialization);
187 Возвращает BindingGuid ? *BindingGuid : FGuid()
```

<a id="sym-230158"></a>

## FDaySequenceBindingReferences::RemoveBinding

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceBindingReference.cpp, строка 190 · function

```
void FDaySequenceBindingReferences::RemoveBinding(const FGuid & ObjectId)
```

AST · строки 190–201

```
192 Вызывает BindingIdToReferences.Remove(ObjectId)
193 Вызывает AnimSequenceInstances.Remove(ObjectId)
196 Если (const EDaySequenceBindingReferenceSpecialization* Specialization = GuidToSpecializedReference.Find(ObjectId))
198   Вызывает SpecializedReferenceToGuid.Remove(*Specialization)
199   Вызывает GuidToSpecializedReference.Remove(ObjectId)
```

<a id="sym-230159"></a>

## FDaySequenceBindingReferences::RemoveObjects

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceBindingReference.cpp, строка 203 · function

```
void FDaySequenceBindingReferences::RemoveObjects(const FGuid & ObjectId,const TArray<UObject * > & InObjects,UObject * InContext)
```

AST · строки 203–224

```
205 Объявляет — FDaySequenceBindingReferenceArray* ReferenceArray = BindingIdToReferences.Find(ObjectId);
206 Если (!ReferenceArray)
208   Завершает вызов без значения
211 Цикл — for (int32 ReferenceIndex = 0; ReferenceIndex < ReferenceArray->References.Num(); )
213   Объявляет — UObject* ResolvedObject = ReferenceArray->References[ReferenceIndex].Resolve(InContext);
215   Если (InObjects.Contains(ResolvedObject))
217     Вызывает ReferenceArray->References.RemoveAt(ReferenceIndex)
219   Иначе
221     Операция — ++ReferenceIndex
```

<a id="sym-230160"></a>

## FDaySequenceBindingReferences::RemoveInvalidObjects

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceBindingReference.cpp, строка 226 · function

```
void FDaySequenceBindingReferences::RemoveInvalidObjects(const FGuid & ObjectId,UObject * InContext)
```

AST · строки 226–247

```
228 Объявляет — FDaySequenceBindingReferenceArray* ReferenceArray = BindingIdToReferences.Find(ObjectId);
229 Если (!ReferenceArray)
231   Завершает вызов без значения
234 Цикл — for (int32 ReferenceIndex = 0; ReferenceIndex < ReferenceArray->References.Num(); )
236   Объявляет — UObject* ResolvedObject = ReferenceArray->References[ReferenceIndex].Resolve(InContext);
238   Если (!IsValid(ResolvedObject))
240     Вызывает ReferenceArray->References.RemoveAt(ReferenceIndex)
242   Иначе
244     Операция — ++ReferenceIndex
```

<a id="sym-230161"></a>

## FDaySequenceBindingReferences::ResolveBinding

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceBindingReference.cpp, строка 249 · function

```
void FDaySequenceBindingReferences::ResolveBinding(const FGuid & ObjectId,UObject * InContext,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

AST · строки 249–270

```
251 Если (const FDaySequenceBindingReferenceArray* ReferenceArray = BindingIdToReferences.Find(ObjectId))
253   Перебор — for (const FDaySequenceBindingReference& Reference : ReferenceArray->References)
255     Объявляет — UObject* ResolvedObject = Reference.Resolve(InContext);
256     Если (ResolvedObject && ResolvedObject->GetWorld())
258       Вызывает OutObjects.Add(ResolvedObject)
262 Иначе
262   Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(InContext))
265     Если (SkeletalMeshComponent && AnimSequenceInstances.Contains(ObjectId) && SkeletalMeshComponent->GetAnimInstance())
267       Вызывает OutObjects.Add(SkeletalMeshComponent->GetAnimInstance())
```

<a id="sym-230162"></a>

## FDaySequenceBindingReferences::RemoveInvalidBindings

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceBindingReference.cpp, строка 272 · function

```
void FDaySequenceBindingReferences::RemoveInvalidBindings(const TSet<FGuid> & ValidBindingIDs)
```

AST · строки 272–281

```
274 Цикл — for (auto It = BindingIdToReferences.CreateIterator(); It; ++It)
276   Если (!ValidBindingIDs.Contains(It->Key))
278     Вызывает It.RemoveCurrent()
```

<a id="sym-230163"></a>

## FDaySequenceBindingReferences::PerformLegacyFixup

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceBindingReference.cpp, строка 284 · function

```
void FDaySequenceBindingReferences::PerformLegacyFixup()
```

AST · строки 284–302

```
286 Перебор — for (TPair<FGuid, FDaySequenceBindingReferenceArray>& Pair : BindingIdToReferences)
288   Перебор — for (FDaySequenceBindingReference& Reference : Pair.Value.References)
290     Объявляет — const EDaySequenceBindingReferenceSpecialization PreFixupSpecialization = Reference.GetSpecialization();
291     Вызывает Reference.PerformLegacyFixup()
292     Объявляет — const EDaySequenceBindingReferenceSpecialization PostFixupSpecialization = Reference.GetSpecialization();
295     Если (PreFixupSpecialization == EDaySequenceBindingReferenceSpecialization::None && PreFixupSpecialization != PostFixupSpecialization)
297       Записывает в SpecializedReferenceToGuid.FindOrAdd(PostFixupSpecialization) значение Pair.Key
298       Записывает в GuidToSpecializedReference.FindOrAdd(Pair.Key) значение PostFixupSpecialization
```

<a id="sym-230164"></a>

## UDaySequenceCameraModifierManager::GetCameraModifier

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceCameraModifier.cpp, строка 11 · function

```
UCameraModifier * UDaySequenceCameraModifierManager::GetCameraModifier(APlayerController * InPC)
```

AST с фрагментами · строки 11–35

```
13 Если (InPC)
15   Если (const TWeakObjectPtr<UCameraModifier>* Modifier = CameraModifiers.Find(InPC))
17     Возвращает Modifier->Get()
20   Если (APlayerCameraManager* CameraManager = InPC->PlayerCameraManager)
22     Объявляет — UCameraModifier* NewModifier = CameraManager->AddNewCameraModifier(UDaySequenceCameraModifier::StaticClass());
23     Вызывает CameraModifiers.Emplace(InPC, NewModifier)
24     Возвращает NewModifier
27 Ветка препроцессора — #if WITH_EDITOR
28   Операция — else { return GetEditorCameraModifier(); }
34 Возвращает nullptr
```

<a id="sym-230165"></a>

## UDaySequenceCameraModifierManager::GetEditorCameraModifier

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceCameraModifier.cpp, строка 38 · function

```
UCameraModifier * UDaySequenceCameraModifierManager::GetEditorCameraModifier()
```

AST · строки 38–58

```
40 Если (const UWorld* World = GetWorld(); World && World->WorldType != EWorldType::Editor)
42   Возвращает nullptr
45 Если (!EditorCameraModifier)
47   Записывает в EditorCameraModifier значение NewObject<UDaySequenceCameraModifier>(this, "EditorCameraModifier", RF_Transient)
50 Если (!EditorCameraModiferPreview)
52   Записывает в EditorCameraModiferPreview значение NewObject<UPostProcessComponent>(GetOuter(), "EditorCameraModifierPreview", RF_Transient)
53   Вызывает EditorCameraModiferPreview->RegisterComponent()
54   Вызывает EditorCameraModiferPreview->AttachToComponent(EditorCameraModiferPreview->GetOwner()->GetRootComponent(), FAttachmentTransformRules::KeepRelativeTransform)
57 Возвращает EditorCameraModifier
```

<a id="sym-230166"></a>

## UDaySequenceCameraModifierManager::UpdateEditorPreview

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceCameraModifier.cpp, строка 60 · function

```
void UDaySequenceCameraModifierManager::UpdateEditorPreview() const
```

AST · строки 60–66

```
62 Если (EditorCameraModifier && EditorCameraModiferPreview)
64   Записывает в EditorCameraModiferPreview->Settings значение EditorCameraModifier->GetSettings()
```

<a id="sym-230167"></a>

## UDaySequenceCheatManagerExtension::UDaySequenceCheatManagerExtension

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceCheatManagerExtension.cpp, строка 12 · function

```
UDaySequenceCheatManagerExtension::UDaySequenceCheatManagerExtension()
```

AST · строки 12–30

```
14 Ветка препроцессора — #if UE_WITH_CHEAT_MANAGER
15   Если (HasAnyFlags(RF_ClassDefaultObject))
17     Вызывает UCheatManager::RegisterForOnCheatManagerCreated(FOnCheatManagerCreated::FDelegate::CreateLambda( [](UCheatManager* CheatManager) { if (const UWorld* World = CheatManager->GetWorld()) { if (UDaySequenceSubsystem* DaySequenceSubsystem = World->GetSubsystem<UDaySequenceSubsystem>()) { DaySequenceSubsystem->OnCheatManagerCreated(CheatManager); } } }))
```

<a id="sym-230168"></a>

## UDaySequenceCheatManagerExtension::UDaySequenceCheatManagerExtension::__anonae1c748e0102

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceCheatManagerExtension.cpp, строка 19 · function

```
UDaySequenceCheatManagerExtension::UDaySequenceCheatManagerExtension::__anonae1c748e0102(UCheatManager* CheatManager)
```

Лямбда AST · строки 19–27

```
18 Захват лямбды — []
20 Если (const UWorld* World = CheatManager->GetWorld())
22   Если (UDaySequenceSubsystem* DaySequenceSubsystem = World->GetSubsystem<UDaySequenceSubsystem>())
24     Вызывает DaySequenceSubsystem->OnCheatManagerCreated(CheatManager)
```

<a id="sym-230169"></a>

## UDaySequenceCheatManagerExtension::SetTimeOfDay

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceCheatManagerExtension.cpp, строка 32 · function

```
void UDaySequenceCheatManagerExtension::SetTimeOfDay(float NewTimeOfDay) const
```

AST · строки 32–38

```
34 Если (ADaySequenceActor* DaySequenceActor = GetDaySequenceActor())
36   Вызывает DaySequenceActor->SetTimeOfDay(NewTimeOfDay)
```

<a id="sym-230170"></a>

## UDaySequenceCheatManagerExtension::SetTimeOfDaySpeed

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceCheatManagerExtension.cpp, строка 40 · function

```
void UDaySequenceCheatManagerExtension::SetTimeOfDaySpeed(float NewTimeOfDaySpeedMultiplier) const
```

AST · строки 40–59

```
42 Если (ADaySequenceActor* DaySequenceActor = GetDaySequenceActor())
44   Если (NewTimeOfDaySpeedMultiplier < 0.f)
46     Завершает вызов без значения
49   Если (NewTimeOfDaySpeedMultiplier == 0.f)
51     Вызывает DaySequenceActor->Pause()
53   Иначе
55     Вызывает DaySequenceActor->SetPlayRate(NewTimeOfDaySpeedMultiplier)
56     Вызывает DaySequenceActor->Play()
```

<a id="sym-230171"></a>

## UDaySequenceCheatManagerExtension::GetDaySequenceActor

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceCheatManagerExtension.cpp, строка 61 · function

```
ADaySequenceActor * UDaySequenceCheatManagerExtension::GetDaySequenceActor() const
```

AST · строки 61–72

```
63 Если (const UWorld* World = GetWorld())
65   Если (UDaySequenceSubsystem* DaySequenceSubsystem = World->GetSubsystem<UDaySequenceSubsystem>())
67     Возвращает DaySequenceSubsystem->GetDaySequenceActor()
71 Возвращает nullptr
```

<a id="sym-230172"></a>

## UDaySequenceCheatManagerExtension::UDaySequenceCheatManagerExtension

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceCheatManagerExtension.h, строка 18 · prototype

```
UDaySequenceCheatManagerExtension::UDaySequenceCheatManagerExtension()
```

[Разбор связанной реализации](symbols-0231.md#sym-230167)

<a id="sym-230173"></a>

## UDaySequenceCheatManagerExtension::SetTimeOfDay

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceCheatManagerExtension.h, строка 21 · prototype

```
void UDaySequenceCheatManagerExtension::SetTimeOfDay(float NewTimeOfDay) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230169)

<a id="sym-230174"></a>

## UDaySequenceCheatManagerExtension::SetTimeOfDaySpeed

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceCheatManagerExtension.h, строка 24 · prototype

```
void UDaySequenceCheatManagerExtension::SetTimeOfDaySpeed(float NewTimeOfDaySpeedMultiplier) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230170)

<a id="sym-230175"></a>

## UDaySequenceCheatManagerExtension::GetDaySequenceActor

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceCheatManagerExtension.h, строка 27 · prototype

```
ADaySequenceActor * UDaySequenceCheatManagerExtension::GetDaySequenceActor() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230171)

<a id="sym-230176"></a>

## UDaySequenceConditionTag::Initialize

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceConditionTag.cpp, строка 7 · function

```
void UDaySequenceConditionTag::Initialize()
```

Передаёт управление SetupOnConditionValueChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 7–10

```
9 Вызывает SetupOnConditionValueChanged()
```

<a id="sym-230177"></a>

## UDaySequenceConditionTag::Evaluate_Implementation

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceConditionTag.cpp, строка 12 · function

```
bool UDaySequenceConditionTag::Evaluate_Implementation() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 12–15

```
14 Возвращает true
```

<a id="sym-230178"></a>

## UDaySequenceConditionTag::GetConditionName

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceConditionTag.cpp, строка 17 · function

```
FString UDaySequenceConditionTag::GetConditionName() const
```

AST · строки 17–20

```
19 Возвращает ConditionName.IsEmpty() ? GetClass()->GetName() : ConditionName
```

<a id="sym-230179"></a>

## UDaySequenceConditionTag::GetInitializationPhase

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceConditionTag.cpp, строка 22 · function

```
EDaySequenceConditionTagInitializationPhase UDaySequenceConditionTag::GetInitializationPhase() const
```

AST · строки 22–25

```
24 Возвращает InitializationPhase
```

<a id="sym-230180"></a>

## UDaySequenceConditionTag::GetWorld

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceConditionTag.cpp, строка 27 · function

```
UWorld * UDaySequenceConditionTag::GetWorld() const
```

AST · строки 27–35

```
29 Если (IsTemplate())
31   Возвращает nullptr
34 Возвращает GetOuter()->GetWorld()
```

<a id="sym-230181"></a>

## UDaySequenceConditionTag::SetupOnConditionValueChanged_Implementation

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceConditionTag.cpp, строка 37 · function

```
void UDaySequenceConditionTag::SetupOnConditionValueChanged_Implementation() const
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-230182"></a>

## UDaySequenceConditionTag::BroadcastOnConditionValueChanged

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceConditionTag.cpp, строка 41 · function

```
void UDaySequenceConditionTag::BroadcastOnConditionValueChanged() const
```

AST · строки 41–49

```
43 Объявляет — const bool bResult = Evaluate();
44 Если (!bCachedEvalResult.IsSet() || bCachedEvalResult.GetValue() != bResult)
46   Записывает в bCachedEvalResult значение bResult
47   Вызывает OnConditionValueChanged.Broadcast()
```

<a id="sym-230183"></a>

## UDaySequenceDirector::GetWorld

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceDirector.cpp, строка 19 · function

```
UWorld * UDaySequenceDirector::GetWorld() const
```

AST · строки 19–26

```
21 Если (ULevel* OuterLevel = GetTypedOuter<ULevel>())
23   Возвращает OuterLevel->OwningWorld
25 Возвращает GetTypedOuter<UWorld>()
```

<a id="sym-230184"></a>

## UDaySequenceDirector::GetRootSequenceTime

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceDirector.cpp, строка 28 · function

```
FQualifiedFrameTime UDaySequenceDirector::GetRootSequenceTime() const
```

AST · строки 28–48

```
30 Объявляет — using namespace UE::MovieScene;
32 Если (IMovieScenePlayer* PlayerInterface = IMovieScenePlayer::Get(static_cast<uint16>(MovieScenePlayerIndex)))
34   Объявляет — FMovieSceneRootEvaluationTemplateInstance& EvaluationTemplate = PlayerInterface->GetEvaluationTemplate();
35   Объявляет — UMovieSceneSequence* RootSequence = EvaluationTemplate.GetRootSequence();
36   Объявляет — const FSequenceInstance* RootSequenceInstance = EvaluationTemplate.FindInstance(MovieSceneSequenceID::Root);
37   Если (RootSequenceInstance && RootSequence)
40     Объявляет — FFrameRate DisplayRate = RootSequence->GetMovieScene()->GetDisplayRate();
41     Объявляет — FMovieSceneContext Context = RootSequenceInstance->GetContext();
43     Объявляет — FFrameTime DisplayRateTime = ConvertFrameTime(Context.GetTime(), Context.GetFrameRate(), DisplayRate);
44     Возвращает FQualifiedFrameTime(DisplayRateTime, DisplayRate)
47 Возвращает FQualifiedFrameTime(0, FFrameRate())
```

<a id="sym-230185"></a>

## UDaySequenceDirector::GetCurrentTime

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceDirector.cpp, строка 50 · function

```
FQualifiedFrameTime UDaySequenceDirector::GetCurrentTime() const
```

AST · строки 50–71

```
52 Объявляет — using namespace UE::MovieScene;
54 Если (IMovieScenePlayer* PlayerInterface = IMovieScenePlayer::Get(static_cast<uint16>(MovieScenePlayerIndex)))
56   Объявляет — FMovieSceneRootEvaluationTemplateInstance& EvaluationTemplate = PlayerInterface->GetEvaluationTemplate();
58   Объявляет — UMovieSceneSequence* SubSequence = EvaluationTemplate.GetSequence(FMovieSceneSequenceID(SubSequenceID));
59   Объявляет — const FSequenceInstance* SequenceInstance = EvaluationTemplate.FindInstance(FMovieSceneSequenceID(SubSequenceID));
60   Если (SequenceInstance && SubSequence)
63     Объявляет — FFrameRate DisplayRate = SubSequence->GetMovieScene()->GetDisplayRate();
64     Объявляет — FMovieSceneContext Context = SequenceInstance->GetContext();
66     Объявляет — FFrameTime DisplayRateTime = ConvertFrameTime(Context.GetTime(), Context.GetFrameRate(), DisplayRate);
67     Возвращает FQualifiedFrameTime(DisplayRateTime, DisplayRate)
70 Возвращает FQualifiedFrameTime(0, FFrameRate())
```

<a id="sym-230186"></a>

## UDaySequenceDirector::GetBoundObjects

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceDirector.cpp, строка 74 · function

```
TArray<UObject * > UDaySequenceDirector::GetBoundObjects(FMovieSceneObjectBindingID ObjectBinding)
```

AST · строки 74–94

```
76 Объявляет — TArray<UObject*> Objects;
78 Если (IMovieScenePlayer* PlayerInterface = IMovieScenePlayer::Get(static_cast<uint16>(MovieScenePlayerIndex)))
80   Перебор — for (TWeakObjectPtr<> WeakObject : ObjectBinding.ResolveBoundObjects(FMovieSceneSequenceID(SubSequenceID), *PlayerInterface))
82     Если (UObject* Object = WeakObject.Get())
84       Вызывает Objects.Add(Object)
88 Иначе
90   Вызывает FFrame::KismetExecutionMessage(TEXT("No player interface available or assigned."), ELogVerbosity::Error)
93 Возвращает Objects
```

<a id="sym-230187"></a>

## UDaySequenceDirector::GetBoundObject

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceDirector.cpp, строка 96 · function

```
UObject * UDaySequenceDirector::GetBoundObject(FMovieSceneObjectBindingID ObjectBinding)
```

AST · строки 96–114

```
98 Если (IMovieScenePlayer* PlayerInterface = IMovieScenePlayer::Get(static_cast<uint16>(MovieScenePlayerIndex)))
100   Перебор — for (TWeakObjectPtr<> WeakObject : ObjectBinding.ResolveBoundObjects(FMovieSceneSequenceID(SubSequenceID), *PlayerInterface))
102     Если (UObject* Object = WeakObject.Get())
104       Возвращает Object
108 Иначе
110   Вызывает FFrame::KismetExecutionMessage(TEXT("No player interface available or assigned."), ELogVerbosity::Error)
113 Возвращает nullptr
```

<a id="sym-230188"></a>

## UDaySequenceDirector::GetBoundActors

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceDirector.cpp, строка 116 · function

```
TArray<AActor * > UDaySequenceDirector::GetBoundActors(FMovieSceneObjectBindingID ObjectBinding)
```

AST · строки 116–136

```
118 Объявляет — TArray<AActor*> Actors;
120 Если (IMovieScenePlayer* PlayerInterface = IMovieScenePlayer::Get(static_cast<uint16>(MovieScenePlayerIndex)))
122   Перебор — for (TWeakObjectPtr<> WeakObject : ObjectBinding.ResolveBoundObjects(FMovieSceneSequenceID(SubSequenceID), *PlayerInterface))
124     Если (AActor* Actor = Cast<AActor>(WeakObject.Get()))
126       Вызывает Actors.Add(Actor)
130 Иначе
132   Вызывает FFrame::KismetExecutionMessage(TEXT("No player interface available or assigned."), ELogVerbosity::Error)
135 Возвращает Actors
```

<a id="sym-230189"></a>

## UDaySequenceDirector::GetBoundActor

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceDirector.cpp, строка 138 · function

```
AActor * UDaySequenceDirector::GetBoundActor(FMovieSceneObjectBindingID ObjectBinding)
```

AST · строки 138–156

```
140 Если (IMovieScenePlayer* PlayerInterface = IMovieScenePlayer::Get(static_cast<uint16>(MovieScenePlayerIndex)))
142   Перебор — for (TWeakObjectPtr<> WeakObject : ObjectBinding.ResolveBoundObjects(FMovieSceneSequenceID(SubSequenceID), *PlayerInterface))
144     Если (AActor* Actor = Cast<AActor>(WeakObject.Get()))
146       Возвращает Actor
150 Иначе
152   Вызывает FFrame::KismetExecutionMessage(TEXT("No player interface available or assigned."), ELogVerbosity::Error)
155 Возвращает nullptr
```

<a id="sym-230190"></a>

## UDaySequenceDirector::GetSequence

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceDirector.cpp, строка 158 · function

```
UMovieSceneSequence * UDaySequenceDirector::GetSequence()
```

AST · строки 158–170

```
160 Если (IMovieScenePlayer* PlayerInterface = IMovieScenePlayer::Get(static_cast<uint16>(MovieScenePlayerIndex)))
162   Возвращает PlayerInterface->GetEvaluationTemplate().GetSequence(FMovieSceneSequenceID(SubSequenceID))
164 Иначе
166   Вызывает FFrame::KismetExecutionMessage(TEXT("No sequence player."), ELogVerbosity::Error)
168   Возвращает nullptr
```

<a id="sym-230191"></a>

## UE::DaySequence::ComputeBoxSignedDistance

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 38 · function

```
float UE::DaySequence::ComputeBoxSignedDistance(const UBoxComponent * BoxComponent,const FVector & InWorldPosition)
```

AST · строки 38–47

```
40 Объявляет — const FTransform& ComponentTransform = BoxComponent->GetComponentTransform();
42 Объявляет — FVector Point = ComponentTransform.InverseTransformPositionNoScale(InWorldPosition);
43 Объявляет — FVector Box = BoxComponent->GetUnscaledBoxExtent() * ComponentTransform.GetScale3D();
45 Объявляет — FVector Delta = Point.GetAbs() - Box;
46 Возвращает FVector::Max(Delta, FVector::ZeroVector).Length() + FMath::Min(Delta.GetMax(), 0.0)
```

<a id="sym-230192"></a>

## UE::DaySequence::ComputeSphereSignedDistance

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 49 · function

```
float UE::DaySequence::ComputeSphereSignedDistance(const USphereComponent * SphereComponent,const FVector & InWorldPosition)
```

AST · строки 49–55

```
51 Объявляет — const FTransform& ComponentTransform = SphereComponent->GetComponentTransform();
53 Объявляет — FVector Point = ComponentTransform.InverseTransformPositionNoScale(InWorldPosition);
54 Возвращает Point.Length()-SphereComponent->GetScaledSphereRadius()
```

<a id="sym-230193"></a>

## UE::DaySequence::ComputeCapsuleSignedDistance

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 57 · function

```
float UE::DaySequence::ComputeCapsuleSignedDistance(const UCapsuleComponent * CapsuleComponent,const FVector & InWorldPosition)
```

AST · строки 57–70

```
61 Объявляет — const FTransform& ComponentTransform = CapsuleComponent->GetComponentTransform();
62 Объявляет — const FVector& ComponentScale = ComponentTransform.GetScale3D();
64 Объявляет — FVector Point = ComponentTransform.InverseTransformPositionNoScale(InWorldPosition);
65 Объявляет — const double CapsuleHalfHeight = CapsuleComponent->GetScaledCapsuleHalfHeight_WithoutHemisphere();
66 Объявляет — const double CapsuleRadius = CapsuleComponent->GetUnscaledCapsuleRadius() * FMath::Max(ComponentScale.X, ComponentScale.Y);
68 Записывает в Point.Z значение FMath::Max(FMath::Abs(Point.Z) - CapsuleHalfHeight, 0.0)
69 Возвращает Point.Length() - CapsuleRadius
```

<a id="sym-230194"></a>

## UE::DaySequence::ComputeSignedDistance

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 72 · function

```
float UE::DaySequence::ComputeSignedDistance(const UShapeComponent * ShapeComponent,const FVector & InWorldPosition)
```

AST · строки 72–94

```
74 Если (!ShapeComponent)
76   Возвращает UE_MAX_FLT
79 Если (const UBoxComponent* BoxComponent = Cast<UBoxComponent>(ShapeComponent))
81   Возвращает ComputeBoxSignedDistance(BoxComponent, InWorldPosition)
83 Иначе
83   Если (const USphereComponent* SphereComponent = Cast<USphereComponent>(ShapeComponent))
85     Возвращает ComputeSphereSignedDistance(SphereComponent, InWorldPosition)
87   Иначе
87     Если (const UCapsuleComponent* CapsuleComponent = Cast<UCapsuleComponent>(ShapeComponent))
89       Возвращает ComputeCapsuleSignedDistance(CapsuleComponent, InWorldPosition)
93 Возвращает (InWorldPosition - ShapeComponent->GetComponentLocation()).Length()
```

<a id="sym-230195"></a>

## UDaySequenceModifierEasingFunction::Initialize

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 112 · function

```
void UDaySequenceModifierEasingFunction::Initialize(EEasingFunctionType EasingType)
```

AST · строки 112–138

```
114 Если (UDaySequenceModifierComponent* Outer = Cast<UDaySequenceModifierComponent>(GetOuter()))
116   Выбор ветви — switch (EasingType)
118     Ветка EEasingFunctionType::EaseIn
119       Записывает в EvaluateImpl значение [Outer](float) { return Outer->GetBlendWeight(); }
123       Выходит из ближайшего цикла или switch — break;
125     Ветка EEasingFunctionType::EaseOut
126       Записывает в EvaluateImpl значение [Outer](float) { return 1.f - Outer->GetBlendWeight(); }
130       Выходит из ближайшего цикла или switch — break;
133 Иначе
135   Вызывает ensureMsgf(false, TEXT("Initialize called without a valid Outer!"))
136   Записывает в EvaluateImpl значение [](float){ return 0.f; }
```

<a id="sym-230196"></a>

## UDaySequenceModifierEasingFunction::Initialize::__anon9bd3b0130102

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 120 · function

```
UDaySequenceModifierEasingFunction::Initialize::__anon9bd3b0130102(float)
```

Лямбда AST · строки 120–122

```
119 Захват лямбды — [Outer]
121 Возвращает Outer->GetBlendWeight()
```

<a id="sym-230197"></a>

## UDaySequenceModifierEasingFunction::Initialize::__anon9bd3b0130202

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 127 · function

```
UDaySequenceModifierEasingFunction::Initialize::__anon9bd3b0130202(float)
```

Лямбда AST · строки 127–129

```
126 Захват лямбды — [Outer]
128 Возвращает 1.f - Outer->GetBlendWeight()
```

<a id="sym-230198"></a>

## UDaySequenceModifierEasingFunction::Initialize::__anon9bd3b0130302

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 136 · function

```
UDaySequenceModifierEasingFunction::Initialize::__anon9bd3b0130302(float)
```

Лямбда AST · строки 136–136

```
136 Захват лямбды — []
136 Возвращает 0.f
```

<a id="sym-230199"></a>

## UDaySequenceModifierEasingFunction::Evaluate

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 140 · function

```
float UDaySequenceModifierEasingFunction::Evaluate(float Interp) const
```

Возвращает результат EvaluateImpl с аргументами Interp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает EvaluateImpl(Interp)
```

<a id="sym-230200"></a>

## UDaySequenceModifierComponent::UDaySequenceModifierComponent

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 145 · function

```
UDaySequenceModifierComponent::UDaySequenceModifierComponent(const FObjectInitializer & Init)
```

AST · строки 145–175

```
146 Инициализирует — : Super(Init)
148 Записывает в bIsComponentEnabled значение true
149 Записывает в bIsEnabled значение false
150 Записывает в bIgnoreBias значение false
151 Записывает в bPreview значение true
152 Записывает в bUseCollection значение false
153 Записывает в bSmoothBlending значение false
154 Записывает в bCachedExternalShapesInvalid значение true
155 Записывает в Bias значение 1000
156 Записывает в DayNightCycleTime значение 12.f
157 Записывает в DayNightCycle значение EDayNightCycleMode::Default
158 Записывает в Mode значение EDaySequenceModifierMode::Volume
159 Записывает в BlendPolicy значение EDaySequenceModifierUserBlendPolicy::Minimum
160 Записывает в BlendAmount значение 100.f
161 Записывает в UserBlendWeight значение 1.f
162 Записывает в InternalBlendWeight значение 0.f
163 Записывает в BlendTime значение 0.f
164 Записывает в TimedBlendingLastUpdated значение 0.f
165 Записывает в TimedBlendingStartWeight значение 0.f
166 Записывает в TimedBlendingTargetWeight значение 0.f
167 Записывает в TimedBlendingTargetWeightLastUpdated значение 0.f
168 Ветка препроцессора — #if DAY_SEQUENCE_ENABLE_DRAW_DEBUG
169   Записывает в DebugLevel значение 0
172 Записывает в PrimaryComponentTick.bCanEverTick значение false
174 Записывает в EasingFunction значение CreateDefaultSubobject<UDaySequenceModifierEasingFunction>("EasingFunction", true)
```

<a id="sym-230201"></a>

## UDaySequenceModifierComponent::SetVolumePreviewLocation

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 179 · function

```
void UDaySequenceModifierComponent::SetVolumePreviewLocation(const FVector & Location)
```

Выполняет присваивание UE::DaySequence::GVolumePreviewLocation из Location. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 179–182

```
181 Записывает в UE::DaySequence::GVolumePreviewLocation значение Location
```

<a id="sym-230202"></a>

## UDaySequenceModifierComponent::SetIsSimulating

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 184 · function

```
void UDaySequenceModifierComponent::SetIsSimulating(bool bInIsSimulating)
```

Выполняет присваивание UE::DaySequence::bIsSimulating из bInIsSimulating. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 184–187

```
186 Записывает в UE::DaySequence::bIsSimulating значение bInIsSimulating
```

<a id="sym-230203"></a>

## UDaySequenceModifierComponent::UpdateEditorPreview

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 189 · function

```
void UDaySequenceModifierComponent::UpdateEditorPreview(float DeltaTime)
```

AST · строки 189–224

```
191 Объявляет — using namespace UE::DaySequence;
193 Если (bIsComponentEnabled && bPreview && IsRegistered() && !GetWorld()->IsGameWorld())
195   Объявляет — const float OldEffectiveBlendWeight = GetBlendWeight();
196   Вызывает UpdateInternalBlendWeight()
198   Если (GetBlendWeight() > UE_SMALL_NUMBER)
200     Вызывает EnableModifier()
203     Если (!FMath::IsNearlyEqual(OldEffectiveBlendWeight, GetBlendWeight()))
208       Перебор — for (TWeakObjectPtr<UMovieSceneSubSection> SubSection : SubSections)
210         Объявляет — UMovieSceneSubSection* StrongSubSection = SubSection.Get();
211         Если (StrongSubSection && StrongSubSection->IsActive())
213           Вызывает StrongSubSection->MarkAsChanged()
214           Выходит из ближайшего цикла или switch — break;
219   Иначе
221     Вызывает DisableModifier()
```

<a id="sym-230204"></a>

## UDaySequenceModifierComponent::GetStatId

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 226 · function

```
TStatId UDaySequenceModifierComponent::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UDaySequenceModifierComponent, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 226–229

```
228 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UDaySequenceModifierComponent, STATGROUP_Tickables)
```

<a id="sym-230205"></a>

## UDaySequenceModifierComponent::GetTickableTickType

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 231 · function

```
ETickableTickType UDaySequenceModifierComponent::GetTickableTickType() const
```

AST · строки 231–239

```
233 Объявляет — UWorld* World = GetWorld();
234 Если (World && World->WorldType == EWorldType::Editor)
236   Возвращает ETickableTickType::Always
238 Возвращает ETickableTickType::Never
```

<a id="sym-230206"></a>

## UDaySequenceModifierComponent::PostEditChangeProperty

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 241 · function

```
void UDaySequenceModifierComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 241–267

```
243 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
245 Объявляет — const FName PropertyName = PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetFName() : NAME_None;
247 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDaySequenceModifierComponent, bPreview))
249   Если (bPreview && !bIsEnabled)
251     Вызывает EnableModifier()
253   Иначе
253     Если (!bPreview && bIsEnabled)
255       Вызывает DisableModifier()
258 Иначе
258   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDaySequenceModifierComponent, Mode))
260     Вызывает EnableModifier()
262   Иначе
262     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDaySequenceModifierComponent, DayNightCycle))
265       Вызывает SetDayNightCycle(DayNightCycle)
```

<a id="sym-230207"></a>

## UDaySequenceModifierComponent::OnRegister

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 271 · function

```
void UDaySequenceModifierComponent::OnRegister()
```

AST · строки 271–283

```
273 Вызывает Super::OnRegister()
275 Записывает в bCachedExternalShapesInvalid значение true
277 Ветка препроцессора — #if WITH_EDITOR
278   Если (GIsEditor)
280     Вызывает SetTickableTickType(GetTickableTickType())
```

<a id="sym-230208"></a>

## UDaySequenceModifierComponent::OnUnregister

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 285 · function

```
void UDaySequenceModifierComponent::OnUnregister()
```

AST · строки 285–300

```
287 Вызывает Super::OnUnregister()
289 Записывает в bCachedExternalShapesInvalid значение true
291 Вызывает DisableModifier()
292 Вызывает RemoveSubSequenceTrack()
294 Ветка препроцессора — #if WITH_EDITOR
295   Если (GIsEditor)
297     Вызывает SetTickableTickType(ETickableTickType::Never)
```

<a id="sym-230209"></a>

## UDaySequenceModifierComponent::DaySequenceUpdate

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 302 · function

```
void UDaySequenceModifierComponent::DaySequenceUpdate()
```

AST · строки 302–350

```
304 Вызывает CSV_SCOPED_TIMING_STAT(DaySequence, SequencePlayerUpdated)
306 Объявляет — bool bWantsOverride = false;
308 Если (!OverrideUpdateIntervalHandle && TargetActor)
310   Если (IDaySequencePlayer* Player = TargetActor->GetSequencePlayer())
312     Записывает в OverrideUpdateIntervalHandle значение Player->GetOverrideUpdateIntervalHandle()
316 Если (bIsComponentEnabled)
319   Вызывает UpdateInternalBlendWeight()
321   Если (GetBlendWeight() > UE_SMALL_NUMBER)
323     Вызывает EnableModifier()
325   Иначе
327     Вызывает DisableModifier()
330   Если (bIsEnabled && bSmoothBlending)
332     Если (bForceSmoothBlending || FMath::IsWithin(GetBlendWeight(), 0.f + UE_KINDA_SMALL_NUMBER, 1.f - UE_KINDA_SMALL_NUMBER))
334       Записывает в bWantsOverride значение true
339 Если (OverrideUpdateIntervalHandle)
341   Если (bWantsOverride)
343     Вызывает OverrideUpdateIntervalHandle->StartOverriding()
345   Иначе
347     Вызывает OverrideUpdateIntervalHandle->StopOverriding()
```

<a id="sym-230210"></a>

## UDaySequenceModifierComponent::PostLoad

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 352 · function

```
void UDaySequenceModifierComponent::PostLoad()
```

AST с фрагментами · строки 352–364

```
354 Вызывает Super::PostLoad()
356 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
363 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-230211"></a>

## UDaySequenceModifierComponent::BeginPlay

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 366 · function

```
void UDaySequenceModifierComponent::BeginPlay()
```

Передаёт управление Super::BeginPlay без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 366–369

```
368 Вызывает Super::BeginPlay()
```

<a id="sym-230212"></a>

## UDaySequenceModifierComponent::EndPlay

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 371 · function

```
void UDaySequenceModifierComponent::EndPlay(EEndPlayReason::Type Reason)
```

AST · строки 371–376

```
373 Вызывает Super::EndPlay(Reason)
375 Вызывает RemoveSubSequenceTrack()
```

<a id="sym-230213"></a>

## UDaySequenceModifierComponent::BindToDaySequenceActor

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 378 · function

```
void UDaySequenceModifierComponent::BindToDaySequenceActor(ADaySequenceActor * DaySequenceActor)
```

AST с фрагментами · строки 378–434

```
380 Если (TargetActor == DaySequenceActor)
382   Завершает вызов без значения
385 Объявляет — bool bWasEnabled = bIsEnabled;
386 Вызывает UnbindFromDaySequenceActor()
388 Записывает в TargetActor значение DaySequenceActor
390 Если (bWasEnabled)
392   Вызывает EnableModifier()
395 Если (ensureMsgf(DaySequenceActor, TEXT("BindToDaySequenceActor called with a null Day Sequence Actor.")))
397   Если (IDaySequencePlayer* Player = DaySequenceActor->GetSequencePlayer())
399     Записывает в OverrideUpdateIntervalHandle значение Player->GetOverrideUpdateIntervalHandle()
402   Вызывает DaySequenceActor->GetOnPostInitializeDaySequences().AddUObject(this, static_cast<void (UDaySequenceModifierComponent::*)(ADaySequenceActor::FSubSectionPreserveMap*)>(&UDaySequenceModifierComponent::ReinitializeSubSequence))
403   Вызывает DaySequenceActor->GetOnDaySequenceUpdate().AddUObject(this, &UDaySequenceModifierComponent::DaySequenceUpdate)
404   Ветка препроцессора — #if DAY_SEQUENCE_ENABLE_DRAW_DEBUG
405     Если (!DaySequenceActor->IsDebugCategoryRegistered(ShowDebug_ModifierCategory))
407       Вызывает DaySequenceActor->RegisterDebugCategory(ShowDebug_ModifierCategory, TargetActor->OnShowDebugInfoDrawFunction)
410     Вызывает DaySequenceActor->GetOnDebugLevelChanged().AddUObject(this, &UDaySequenceModifierComponent::OnDebugLevelChanged)
411     Записывает в DebugLevel значение DaySequenceActor->GetDebugLevel()
414     Объявляет — TSharedPtr<TMap<FString, FString>> DebugData = MakeShared<TMap<FString, FString>>();
415     Записывает в DebugEntry значение MakeShared<UE::DaySequence::FDaySequenceDebugEntry>( [this](){ return ShouldShowDebugInfo(); }, [this, DebugData]() { (*DebugData).FindOrAdd("Name") = GetPathName(GetOwner() ? GetOwner()->GetOuter() : nullptr); (*DebugData).FindOrAdd("Component Enabled") = bIsComponentEnabled ? "True" : "False"; (*DebugData).FindOrAdd("Modifier Enabled") = bIsEnabled ? "True" : "False"; (*DebugData).FindOrAdd("Blend Weight") = FString::Printf(TEXT("%.5f"), GetBlendWeight()); const APlayerController* BlendTarget = WeakBlendTarget.Get(); (*DebugData).FindOrAdd("Blend Target" ) = BlendTarget ? BlendTarget->GetName() : "None"; return DebugData; }, []() { return 0; })
431     Вызывает DaySequenceActor->RegisterDebugEntry(DebugEntry, ShowDebug_ModifierCategory)
```

<a id="sym-230214"></a>

## UDaySequenceModifierComponent::BindToDaySequenceActor::__anon9bd3b0130402

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 416 · function

```
UDaySequenceModifierComponent::BindToDaySequenceActor::__anon9bd3b0130402()
```

Лямбда AST · строки 416–416

```
416 Захват лямбды — [this]
416 Возвращает ShouldShowDebugInfo()
```

<a id="sym-230215"></a>

## UDaySequenceModifierComponent::BindToDaySequenceActor::__anon9bd3b0130502

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 418 · function

```
UDaySequenceModifierComponent::BindToDaySequenceActor::__anon9bd3b0130502()
```

Лямбда AST · строки 418–428

```
417 Захват лямбды — [this, DebugData]
419 Записывает в (*DebugData).FindOrAdd("Name") значение GetPathName(GetOwner() ? GetOwner()->GetOuter() : nullptr)
420 Записывает в (*DebugData).FindOrAdd("Component Enabled") значение bIsComponentEnabled ? "True" : "False"
421 Записывает в (*DebugData).FindOrAdd("Modifier Enabled") значение bIsEnabled ? "True" : "False"
422 Записывает в (*DebugData).FindOrAdd("Blend Weight") значение FString::Printf(TEXT("%.5f"), GetBlendWeight())
424 Объявляет — const APlayerController* BlendTarget = WeakBlendTarget.Get();
425 Записывает в (*DebugData).FindOrAdd("Blend Target" ) значение BlendTarget ? BlendTarget->GetName() : "None"
427 Возвращает DebugData
```

<a id="sym-230216"></a>

## UDaySequenceModifierComponent::BindToDaySequenceActor::__anon9bd3b0130602

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 429 · function

```
UDaySequenceModifierComponent::BindToDaySequenceActor::__anon9bd3b0130602()
```

Лямбда AST · строки 429–429

```
429 Захват лямбды — []
429 Возвращает 0
```

<a id="sym-230217"></a>

## UDaySequenceModifierComponent::UnbindFromDaySequenceActor

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 436 · function

```
void UDaySequenceModifierComponent::UnbindFromDaySequenceActor()
```

AST · строки 436–457

```
438 Вызывает DisableModifier()
439 Вызывает RemoveSubSequenceTrack()
441 Если (OverrideUpdateIntervalHandle)
443   Вызывает OverrideUpdateIntervalHandle.Reset()
446 Если (TargetActor)
448   Вызывает TargetActor->GetOnPostInitializeDaySequences().RemoveAll(this)
449   Вызывает TargetActor->GetOnDaySequenceUpdate().RemoveAll(this)
450   Ветка препроцессора — #if DAY_SEQUENCE_ENABLE_DRAW_DEBUG
451     Вызывает TargetActor->GetOnDebugLevelChanged().RemoveAll(this)
452     Вызывает TargetActor->UnregisterDebugEntry(DebugEntry, ShowDebug_ModifierCategory)
453     Вызывает DebugEntry.Reset()
455   Записывает в TargetActor значение nullptr
```

<a id="sym-230218"></a>

## UDaySequenceModifierComponent::RemoveSubSequenceTrack

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 459 · function

```
void UDaySequenceModifierComponent::RemoveSubSequenceTrack()
```

AST · строки 459–503

```
461 Объявляет — auto RemoveSubTrack = [](const UMovieSceneSubSection* SubSection) { if (SubSection) { UMovieSceneTrack* Track = SubSection->GetTypedOuter<UMovieSceneTrack>(); UMovieScene* MovieScene = Track->GetTypedOuter<UMovieScene>(); check(Track && MovieScene); MovieScene->RemoveTrack(*Track); MovieScene->MarkAsChanged(); } };
475 Перебор — for (const TWeakObjectPtr<UMovieSceneSubSection> WeakSubSection : SubSections)
477   Объявляет — const UMovieSceneSubSection* SubSection = WeakSubSection.Get();
479   Ветка препроцессора — #if WITH_EDITOR
480     Вызывает ADaySequenceActor::OnSubSectionRemovedEvent.Broadcast(SubSection)
484   Если (TargetActor && SubSection)
486     Вызывает TargetActor->UnregisterBindingResolveFunction(SubSection->GetSequenceID())
489   Вызывает RemoveSubTrack(SubSection)
491 Вызывает SubSections.Empty()
493 Ветка препроцессора — #if DAY_SEQUENCE_ENABLE_DRAW_DEBUG
494   Если (TargetActor)
496     Перебор — for (TSharedPtr<UE::DaySequence::FDaySequenceDebugEntry> Entry : SubSectionDebugEntries)
498       Вызывает TargetActor->UnregisterDebugEntry(Entry, TargetActor->ShowDebug_SubSequenceCategory)
501   Вызывает SubSectionDebugEntries.Empty()
```

<a id="sym-230219"></a>

## UDaySequenceModifierComponent::RemoveSubSequenceTrack::__anon9bd3b0130702

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 462 · function

```
UDaySequenceModifierComponent::RemoveSubSequenceTrack::__anon9bd3b0130702(const UMovieSceneSubSection* SubSection)
```

Лямбда AST · строки 462–473

```
461 Захват лямбды — []
463 Если (SubSection)
465   Объявляет — UMovieSceneTrack* Track = SubSection->GetTypedOuter<UMovieSceneTrack>();
466   Объявляет — UMovieScene* MovieScene = Track->GetTypedOuter<UMovieScene>();
468   Вызывает check(Track && MovieScene)
470   Вызывает MovieScene->RemoveTrack(*Track)
471   Вызывает MovieScene->MarkAsChanged()
```

<a id="sym-230220"></a>

## UDaySequenceModifierComponent::CanBeEnabled

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 505 · function

```
bool UDaySequenceModifierComponent::CanBeEnabled() const
```

AST · строки 505–520

```
507 Если (!bIsComponentEnabled)
509   Возвращает false
512 Если (Mode == EDaySequenceModifierMode::Volume)
514   Объявляет — AActor* Actor = TargetActor ? TargetActor.Get() : GetOwner();
515   Объявляет — ENetMode NetMode = Actor->GetNetMode();
516   Возвращает NetMode != NM_DedicatedServer
519 Возвращает true
```

<a id="sym-230221"></a>

## UDaySequenceModifierComponent::EnableComponent

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 522 · function

```
void UDaySequenceModifierComponent::EnableComponent()
```

AST · строки 522–530

```
524 Если (bIsComponentEnabled)
526   Завершает вызов без значения
529 Записывает в bIsComponentEnabled значение true
```

<a id="sym-230222"></a>

## UDaySequenceModifierComponent::DisableComponent

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 532 · function

```
void UDaySequenceModifierComponent::DisableComponent()
```

AST · строки 532–543

```
534 Если (!bIsComponentEnabled && !bIsEnabled)
536   Завершает вызов без значения
539 Записывает в bIsComponentEnabled значение false
541 Вызывает DisableModifier()
542 Вызывает RemoveSubSequenceTrack()
```

<a id="sym-230223"></a>

## UDaySequenceModifierComponent::EnableModifier

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 545 · function

```
void UDaySequenceModifierComponent::EnableModifier()
```

AST · строки 545–577

```
547 Если (bIsEnabled || !CanBeEnabled())
549   Завершает вызов без значения
552 Если (!bPreview && GetWorld()->WorldType == EWorldType::Editor)
554   Завершает вызов без значения
557 Записывает в bIsEnabled значение true
560 Вызывает InvalidateMuteStates()
563 Если (SubSections.Num() == 0)
565   Вызывает ReinitializeSubSequence(nullptr)
568 Вызывает SetInitialTimeOfDay()
571 Если (TargetActor && !TargetActor->IsPlaying())
573   Вызывает TargetActor->SetTimeOfDay(TargetActor->GetTimeOfDay())
576 Вызывает OnPostEnableModifier.Broadcast()
```

<a id="sym-230224"></a>

## UDaySequenceModifierComponent::DisableModifier

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 579 · function

```
void UDaySequenceModifierComponent::DisableModifier()
```

AST · строки 579–606

```
581 Если (!bIsEnabled)
583   Завершает вызов без значения
586 Если (!bPreview && GetWorld()->WorldType == EWorldType::Editor)
588   Завершает вызов без значения
591 Записывает в bIsEnabled значение false
593 Если (TargetActor && !TargetActor->HasAnyFlags(RF_BeginDestroyed))
596   Вызывает InvalidateMuteStates()
598   Вызывает TargetActor->UnregisterStaticTimeContributor(this)
601   Если (!TargetActor->IsPlaying())
603     Вызывает TargetActor->SetTimeOfDay(TargetActor->GetTimeOfDay())
```

<a id="sym-230225"></a>

## UDaySequenceModifierComponent::SetInitialTimeOfDay

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 608 · function

```
void UDaySequenceModifierComponent::SetInitialTimeOfDay()
```

AST · строки 608–672

```
610 Объявляет — using namespace UE::DaySequence;
612 Если (TargetActor)
614   Объявляет — const bool bHasAuthority = TargetActor->HasAuthority();
615   Объявляет — const bool bRandomTimeOfDay = DayNightCycle == EDayNightCycleMode::RandomFixedTime || DayNightCycle == EDayNightCycleMode::RandomStartTime;
616   Объявляет — const float RandomTime = FMath::FRand()*TargetActor->GetDayLength();
617   Объявляет — const float Time = bRandomTimeOfDay ? RandomTime : DayNightCycleTime;
619   Выбор ветви — switch (DayNightCycle)
621     Ветка EDayNightCycleMode::FixedTime
622     Ветка EDayNightCycleMode::RandomFixedTime
623     Ветка EDayNightCycleMode::LocalFixedTime
625       Объявляет — auto WantsStaticTime = [this]() -> bool { return IsValidChecked(this) && bIsEnabled && bIsComponentEnabled && (DayNightCycle == EDayNightCycleMode::FixedTime || DayNightCycle == EDayNightCycleMode::RandomFixedTime || DayNightCycle == EDayNightCycleMode::LocalFixedTime); };
633       Объявляет — auto GetStaticTime = [this, RandomTime, WantsStaticTime](FStaticTimeInfo& OutRequest) -> bool { if (WantsStaticTime()) { OutRequest.BlendWeight = GetBlendWeight(); OutRequest.StaticTime = DayNightCycle == EDayNightCycleMode::RandomFixedTime ? RandomTime : DayNightCycleTime; return true; } return false; };
645       Объявляет — EStaticTimeChannel Channel = DayNightCycle == EDayNightCycleMode::LocalFixedTime ? EStaticTimeChannel::LocalFixedTime : EStaticTimeChannel::FixedTime;
646       Вызывает TargetActor->RegisterStaticTimeContributor({this, Bias, WantsStaticTime, GetStaticTime, Channel})
648       Выходит из ближайшего цикла или switch — break;
650     Ветка EDayNightCycleMode::StartAtSpecifiedTime
651     Ветка EDayNightCycleMode::RandomStartTime
652       Если (!bHasAuthority && Mode != EDaySequenceModifierMode::Volume)
656         Завершает вызов без значения
659       Вызывает TargetActor->SetTimeOfDay(Time)
660     Ветка препроцессора — #if WITH_EDITOR
661       Вызывает TargetActor->ConditionalSetTimeOfDayPreview(Time)
663     Выходит из ближайшего цикла или switch — break;
665     Ветка препроцессора — #if WITH_EDITOR
666       Ветка default
667         Вызывает TargetActor->SetTimeOfDayPreview(TargetActor->GetTimeOfDayPreview())
668         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-230226"></a>

## UDaySequenceModifierComponent::SetInitialTimeOfDay::__anon9bd3b0130802

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 626 · function

```
bool UDaySequenceModifierComponent::SetInitialTimeOfDay::__anon9bd3b0130802()
```

Лямбда AST · строки 626–631

```
625 Захват лямбды — [this]
627 Возвращает IsValidChecked(this) && bIsEnabled && bIsComponentEnabled && (DayNightCycle == EDayNightCycleMode::FixedTime || DayNightCycle == EDayNightCycleMode::RandomFixedTime || DayNightCycle == EDayNightCycleMode::LocalFixedTime)
```

<a id="sym-230227"></a>

## UDaySequenceModifierComponent::SetInitialTimeOfDay::__anon9bd3b0130902

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 634 · function

```
bool UDaySequenceModifierComponent::SetInitialTimeOfDay::__anon9bd3b0130902(FStaticTimeInfo& OutRequest)
```

Лямбда AST · строки 634–643

```
633 Захват лямбды — [this, RandomTime, WantsStaticTime]
635 Если (WantsStaticTime())
637   Записывает в OutRequest.BlendWeight значение GetBlendWeight()
638   Записывает в OutRequest.StaticTime значение DayNightCycle == EDayNightCycleMode::RandomFixedTime ? RandomTime : DayNightCycleTime
639   Возвращает true
642 Возвращает false
```

<a id="sym-230228"></a>

## UDaySequenceModifierComponent::ReinitializeSubSequences

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 674 · function

```
void UDaySequenceModifierComponent::ReinitializeSubSequences()
```

Передаёт управление ReinitializeSubSequence с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 674–677

```
676 Вызывает ReinitializeSubSequence(nullptr)
```

<a id="sym-230229"></a>

## UDaySequenceModifierComponent::ReinitializeSubSequence

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 679 · function

```
void UDaySequenceModifierComponent::ReinitializeSubSequence(ADaySequenceActor::FSubSectionPreserveMap * SectionsToPreserve)
```

AST с фрагментами · строки 679–791

```
681 Вызывает CSV_SCOPED_TIMING_STAT(DaySequence, ReinitializeSubSequence)
683 Ветка препроцессора — #if ROOT_SEQUENCE_RECONSTRUCTION_ENABLED
684   Объявляет — bool bReinit = true;
686   Если (SectionsToPreserve)
690     Перебор — for (TWeakObjectPtr<UMovieSceneSubSection> SubSection : SubSections)
692       Если (const UMovieSceneSubSection* StrongSubSection = SubSection.Get())
694         Если (bool* SectionToPreserveFlag = SectionsToPreserve->Find(StrongSubSection))
696           Записывает в *SectionToPreserveFlag значение true
697           Записывает в bReinit значение false
699         Иначе
702           Записывает в bReinit значение true
703           Выходит из ближайшего цикла или switch — break;
708     Если (bReinit)
711       Перебор — for (TWeakObjectPtr<UMovieSceneSubSection> SubSection : SubSections)
713         Если (const UMovieSceneSubSection* StrongSubSection = SubSection.Get())
715           Если (bool* SectionToPreserveFlag = SectionsToPreserve->Find(StrongSubSection))
717             Записывает в *SectionToPreserveFlag значение false
724   Если (bReinit)
726     Операция — #endif
727     Вызывает RemoveSubSequenceTrack()
729     Если (bUseCollection)
731       Перебор — for (UDaySequenceCollectionAsset* Collection : DaySequenceCollections)
733         Если (!Collection)
735           Переходит к следующей итерации — continue;
738         Перебор — for (const FDaySequenceCollectionEntry& Entry : Collection->DaySequences)
740           Вызывает InitializeDaySequence(Entry)
743         Перебор — for (TInstancedStruct<FProceduralDaySequence>& ProceduralEntry : Collection->ProceduralDaySequences)
745           Если (!ProceduralEntry.IsValid())
747             Переходит к следующей итерации — continue;
750           Объявляет — FProceduralDaySequence& ProceduralSequence = ProceduralEntry.GetMutable<FProceduralDaySequence>();
752           Если (UDaySequence* Sequence = ProceduralSequence.GetSequence(TargetActor))
754             Объявляет — FDaySequenceCollectionEntry TempEntry(Sequence);
755             Записывает в TempEntry.Conditions значение ProceduralSequence.Conditions
757             Вызывает InitializeDaySequence(TempEntry)
762     Иначе
764       Вызывает InitializeDaySequence(UserDaySequence ? UserDaySequence : TransientSequence)
766     Ветка препроцессора — #if ROOT_SEQUENCE_RECONSTRUCTION_ENABLED
768   Иначе
771     Вызывает InvalidateMuteStates()
775 Ветка препроцессора — #if DAY_SEQUENCE_ENABLE_DRAW_DEBUG
776   Если (TargetActor)
778     Если (!TargetActor->IsDebugCategoryRegistered(TargetActor->ShowDebug_SubSequenceCategory))
780       Вызывает TargetActor->RegisterDebugCategory(TargetActor->ShowDebug_SubSequenceCategory, TargetActor->OnShowDebugInfoDrawFunction)
783     Перебор — for (TSharedPtr<UE::DaySequence::FDaySequenceDebugEntry> Entry : SubSectionDebugEntries)
785       Вызывает TargetActor->RegisterDebugEntry(Entry, TargetActor->ShowDebug_SubSequenceCategory)
790 Вызывает OnPostReinitializeSubSequences.Broadcast()
```

<a id="sym-230230"></a>

## UDaySequenceModifierComponent::InitializeDaySequence

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 793 · function

```
UMovieSceneSubSection * UDaySequenceModifierComponent::InitializeDaySequence(const FDaySequenceCollectionEntry & Entry)
```

AST · строки 793–973

```
795 Объявляет — UDaySequence* RootSequence = TargetActor ? TargetActor->GetRootSequence() : nullptr;
796 Объявляет — UMovieScene* MovieScene = RootSequence ? RootSequence->GetMovieScene() : nullptr;
798 Если (!MovieScene)
800   Возвращает nullptr
803 Если (const UWorld* World = GetWorld(); World && World->WorldType != EWorldType::Editor && TargetActor->GetNetMode() == NM_DedicatedServer)
805   Возвращает nullptr
808 Объявляет — auto CreateSubTrack = [this, MovieScene, bEnableBlending = Entry.bEnableHierarchicalBlending](UDaySequence* Sequence, int BiasOffset, bool bActivate) { UDaySequenceTrack* RootTrack = MovieScene->AddTrack<UDaySequenceTrack>(); RootTrack->ClearFlags(RF_Transactional); RootTrack->SetFlags(RF_Transient); UMovieSceneSubSection* SubSection = CastChecked<UMovieSceneSubSection>(RootTrack->CreateNewSection()); SubSection->ClearFlags(RF_Transactional); // SubSections of DaySequenceTrack will inherit flags from its parent track - RF_Transient in this case. SubSection->Parameters.HierarchicalBias = Bias + BiasOffset; SubSection->Parameters.Flags = EMovieSceneSubSectionFlags::OverrideRestoreState | (bIgnoreBias ? EMovieSceneSubSectionFlags::IgnoreHierarchicalBias : EMovieSceneSubSectionFlags::None) | (bEnableBlending ? EMovieSceneSubSectionFlags::BlendHierarchicalBias : EMovieSceneSubSectionFlags::None); const TRange<FFrameNumber> PlaybackRange = MovieScene->GetPlaybackRange(); SubSection->SetSequence(Sequence); SubSection->SetRange(PlaybackRange); SubSection->SetIsActive(bActivate); if (DayNightCycle == EDayNightCycleMode::LocalFixedTime) { if (FMovieSceneTimeWarpVariant* Variant = SubSection->GetTimeWarp()) { if (UMovieScene* SubMovieScene = Sequence ? Sequence->GetMovieScene() : nullptr) { const FFrameRate TickResolution = SubMovieScene->GetTickResolution(); const FQualifiedFrameTime SubDuration = FQualifiedFrameTime( UE::MovieScene::DiscreteSize(SubMovieScene->GetPlaybackRange()), TickResolution); const float TargetFixedRatio = FMath::Fmod(DayNightCycleTime / TargetActor->GetDayLength(), 1.0f); const FTimecode TargetFixedTimecode = FTimecode(TargetFixedRatio * SubDuration.AsSeconds(), TickResolution, false, false); const FFrameNumber TargetFrame = TargetFixedTimecode.ToFrameNumber(TickResolution); Variant->Set(FMovieSceneTimeWarpFixedFrame{TargetFrame}); } } } else { TargetActor->UpdateSubSectionTimeScale(SubSection); } RootTrack->AddSection(*SubSection); // In the Sequencer Editor, EaseIn pads the Sequence asset name by the EaseIn duration // (see SSequencerSection::OnPaint). Since we set the Easing duration to the full section // width to facilitate blending, the label is clipped. So we use EaseOut here instead and // ensure that the weight is inverted in Evaluate(). SubSection->Easing.bManualEaseOut = true; SubSection->Easing.ManualEaseOutDuration = PlaybackRange.Size<FFrameNumber>().Value; EasingFunction->Initialize(UDaySequenceModifierEasingFunction::EEasingFunctionType::EaseOut); SubSection->Easing.EaseOut = EasingFunction; #if WITH_EDITOR FString Label = GetOwner()->GetActorLabel(); #else FString Label = GetOwner()->GetName(); #endif #if WITH_EDITORONLY_DATA RootTrack->DisplayName = FText::Format(LOCTEXT("ModifierTrackFormat", "Modifier ({0})"), FText::FromString(Label)); #endif SubSection->MarkAsChanged(); SubSection->SetIsLocked(true); return SubSection; };
875 Объявляет — constexpr bool bActivate = true;
876 Объявляет — UMovieSceneSubSection* SubSection = CreateSubTrack(Entry.Sequence, Entry.BiasOffset, bActivate);
878 Если (!SubSections.Contains(SubSection))
880   Вызывает SubSections.Add(SubSection)
883 Если (Entry.Sequence)
885   Если (const FGuid CameraModifierBindingGuid = Entry.Sequence->GetSpecializedBinding(EDaySequenceBindingReferenceSpecialization::CameraModifier); CameraModifierBindingGuid.IsValid())
887     Вызывает TargetActor->RegisterBindingResolveFunction(SubSection->GetSequenceID(), CameraModifierBindingGuid, [this](TArray<UObject*, TInlineAllocator<1>>& InOutObjects) -> bool { if (TargetActor) { UObject* CameraModifier = TargetActor->GetCameraModifierManager()->GetCameraModifier(WeakBlendTarget.Get()); InOutObjects.Add(CameraModifier); } return false; // don't allow default lookup })
900 Объявляет — const TFunction<void(void)> SetSubTrackMuteStateConditional = [this, SubSection, Conditions = Entry.Conditions.Conditions]() { if (!IsValidChecked(this) || !IsValid(SubSection)) { return; } SubSection->SetIsLocked(false); // Begin SubSection mutation: constexpr bool bInitialMuteState = false; const bool bActive = bIsEnabled && !TargetActor->EvaluateSequenceConditions(bInitialMuteState, Conditions); if (SubSection->IsActive() != bActive) { SubSection->MarkAsChanged(); SubSection->SetIsActive(bActive); } SubSection->SetIsLocked(true); };
921 Объявляет — const TFunction<void(void)> SetSubTrackMuteStateUnconditional = [this, SubSection]() { if (!IsValidChecked(this) || !IsValid(SubSection)) { return; } SubSection->SetIsLocked(false); // Begin SubSection mutation: const bool bActive = bIsEnabled; if (SubSection->IsActive() != bActive) { SubSection->MarkAsChanged(); SubSection->SetIsActive(bActive); } SubSection->SetIsLocked(true); };
941 Объявляет — const TFunction<void(void)>& SetSubTrackMuteState = Entry.Conditions.Conditions.Num() == 0 ? SetSubTrackMuteStateUnconditional : SetSubTrackMuteStateConditional;
944 Вызывает SetSubTrackMuteState()
945 Вызывает OnInvalidateMuteStates.AddWeakLambda(SubSection, SetSubTrackMuteState)
946 Вызывает TargetActor->BindToConditionCallbacks(this, Entry.Conditions.Conditions, [this]() { InvalidateMuteStates(); })
948 Ветка препроцессора — #if DAY_SEQUENCE_ENABLE_DRAW_DEBUG
950   Объявляет — TSharedPtr<TMap<FString, FString>> DebugData = MakeShared<TMap<FString, FString>>();
951   Вызывает SubSectionDebugEntries.Emplace(MakeShared<UE::DaySequence::FDaySequenceDebugEntry>( [this](){ return ShouldShowDebugInfo(); }, [this, DebugData, SubSection]() { if (IsValid(SubSection)) { (*DebugData).FindOrAdd("Name") = GetPathName(GetOwner() ? GetOwner()->GetOuter() : nullptr); (*DebugData).FindOrAdd("Authority") = GetOwner()->HasAuthority() ? "True" : "False"; (*DebugData).FindOrAdd("Sequence Name") = SubSection->GetSequence() ? SubSection->GetSequence()->GetFName().ToString() : "None"; (*DebugData).FindOrAdd("Mute State") = SubSection->IsActive() ? "Active" : "Muted"; (*DebugData).FindOrAdd("Hierarchical Bias") = FString::Printf(TEXT("%d"), SubSection->Parameters.HierarchicalBias); } return DebugData; }, [SubSection]() { return IsValid(SubSection) ? SubSection->Parameters.HierarchicalBias : 0; }))
972 Возвращает SubSection
```

<a id="sym-230231"></a>

## UDaySequenceModifierComponent::InitializeDaySequence::__anon9bd3b0130a02

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 809 · function

```
UDaySequenceModifierComponent::InitializeDaySequence::__anon9bd3b0130a02(UDaySequence* Sequence, int BiasOffset, bool bActivate)
```

Лямбда AST · строки 809–873

```
808 Захват лямбды — [this, MovieScene, bEnableBlending = Entry.bEnableHierarchicalBlending]
810 Объявляет — UDaySequenceTrack* RootTrack = MovieScene->AddTrack<UDaySequenceTrack>();
811 Вызывает RootTrack->ClearFlags(RF_Transactional)
812 Вызывает RootTrack->SetFlags(RF_Transient)
814 Объявляет — UMovieSceneSubSection* SubSection = CastChecked<UMovieSceneSubSection>(RootTrack->CreateNewSection());
815 Вызывает SubSection->ClearFlags(RF_Transactional)
817 Записывает в SubSection->Parameters.HierarchicalBias значение Bias + BiasOffset
818 Записывает в SubSection->Parameters.Flags значение EMovieSceneSubSectionFlags::OverrideRestoreState | (bIgnoreBias ? EMovieSceneSubSectionFlags::IgnoreHierarchicalBias : EMovieSceneSubSectionFlags::None) | (bEnableBlending ? EMovieSceneSubSectionFlags::BlendHierarchicalBias : EMovieSceneSubSectionFlags::None)
822 Объявляет — const TRange<FFrameNumber> PlaybackRange = MovieScene->GetPlaybackRange();
823 Вызывает SubSection->SetSequence(Sequence)
824 Вызывает SubSection->SetRange(PlaybackRange)
825 Вызывает SubSection->SetIsActive(bActivate)
827 Если (DayNightCycle == EDayNightCycleMode::LocalFixedTime)
829   Если (FMovieSceneTimeWarpVariant* Variant = SubSection->GetTimeWarp())
831     Если (UMovieScene* SubMovieScene = Sequence ? Sequence->GetMovieScene() : nullptr)
833       Объявляет — const FFrameRate TickResolution = SubMovieScene->GetTickResolution();
834       Объявляет — const FQualifiedFrameTime SubDuration = FQualifiedFrameTime( UE::MovieScene::DiscreteSize(SubMovieScene->GetPlaybackRange()), TickResolution);
838       Объявляет — const float TargetFixedRatio = FMath::Fmod(DayNightCycleTime / TargetActor->GetDayLength(), 1.0f);
839       Объявляет — const FTimecode TargetFixedTimecode = FTimecode(TargetFixedRatio * SubDuration.AsSeconds(), TickResolution, false, false);
840       Объявляет — const FFrameNumber TargetFrame = TargetFixedTimecode.ToFrameNumber(TickResolution);
841       Вызывает Variant->Set(FMovieSceneTimeWarpFixedFrame{TargetFrame})
845 Иначе
847   Вызывает TargetActor->UpdateSubSectionTimeScale(SubSection)
850 Вызывает RootTrack->AddSection(*SubSection)
856 Записывает в SubSection->Easing.bManualEaseOut значение true
857 Записывает в SubSection->Easing.ManualEaseOutDuration значение PlaybackRange.Size<FFrameNumber>().Value
858 Вызывает EasingFunction->Initialize(UDaySequenceModifierEasingFunction::EEasingFunctionType::EaseOut)
859 Записывает в SubSection->Easing.EaseOut значение EasingFunction
861 Ветка препроцессора — #if WITH_EDITOR
862   Объявляет — FString Label = GetOwner()->GetActorLabel();
863   Ветка препроцессора — #else
864     Объявляет — FString Label = GetOwner()->GetName();
866 Ветка препроцессора — #if WITH_EDITORONLY_DATA
867   Записывает в RootTrack->DisplayName значение FText::Format(LOCTEXT("ModifierTrackFormat", "Modifier ({0})"), FText::FromString(Label))
870 Вызывает SubSection->MarkAsChanged()
871 Вызывает SubSection->SetIsLocked(true)
872 Возвращает SubSection
```

<a id="sym-230232"></a>

## UDaySequenceModifierComponent::InitializeDaySequence::__anon9bd3b0130b02

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 888 · function

```
bool UDaySequenceModifierComponent::InitializeDaySequence::__anon9bd3b0130b02(TArray<UObject*, TInlineAllocator<1>>& InOutObjects)
```

Лямбда AST · строки 888–896

```
887 Захват лямбды — [this]
889 Если (TargetActor)
891   Объявляет — UObject* CameraModifier = TargetActor->GetCameraModifierManager()->GetCameraModifier(WeakBlendTarget.Get());
892   Вызывает InOutObjects.Add(CameraModifier)
895 Возвращает false
```

<a id="sym-230233"></a>

## UDaySequenceModifierComponent::InitializeDaySequence::__anon9bd3b0130c02

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 901 · function

```
UDaySequenceModifierComponent::InitializeDaySequence::__anon9bd3b0130c02()
```

Лямбда AST · строки 901–919

```
900 Захват лямбды — [this, SubSection, Conditions = Entry.Conditions.Conditions]
902 Если (!IsValidChecked(this) || !IsValid(SubSection))
904   Завершает вызов без значения
907 Вызывает SubSection->SetIsLocked(false)
910 Объявляет — constexpr bool bInitialMuteState = false;
911 Объявляет — const bool bActive = bIsEnabled && !TargetActor->EvaluateSequenceConditions(bInitialMuteState, Conditions);
912 Если (SubSection->IsActive() != bActive)
914   Вызывает SubSection->MarkAsChanged()
915   Вызывает SubSection->SetIsActive(bActive)
918 Вызывает SubSection->SetIsLocked(true)
```

<a id="sym-230234"></a>

## UDaySequenceModifierComponent::InitializeDaySequence::__anon9bd3b0130d02

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 922 · function

```
UDaySequenceModifierComponent::InitializeDaySequence::__anon9bd3b0130d02()
```

Лямбда AST · строки 922–939

```
921 Захват лямбды — [this, SubSection]
923 Если (!IsValidChecked(this) || !IsValid(SubSection))
925   Завершает вызов без значения
928 Вызывает SubSection->SetIsLocked(false)
931 Объявляет — const bool bActive = bIsEnabled;
932 Если (SubSection->IsActive() != bActive)
934   Вызывает SubSection->MarkAsChanged()
935   Вызывает SubSection->SetIsActive(bActive)
938 Вызывает SubSection->SetIsLocked(true)
```

<a id="sym-230235"></a>

## UDaySequenceModifierComponent::InitializeDaySequence::__anon9bd3b0130e02

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 946 · function

```
UDaySequenceModifierComponent::InitializeDaySequence::__anon9bd3b0130e02()
```

Лямбда AST · строки 946–946

```
946 Захват лямбды — [this]
946 Вызывает InvalidateMuteStates()
```

<a id="sym-230236"></a>

## UDaySequenceModifierComponent::InitializeDaySequence::__anon9bd3b0130f02

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 952 · function

```
UDaySequenceModifierComponent::InitializeDaySequence::__anon9bd3b0130f02()
```

Лямбда AST · строки 952–952

```
952 Захват лямбды — [this]
952 Возвращает ShouldShowDebugInfo()
```

<a id="sym-230237"></a>

## UDaySequenceModifierComponent::InitializeDaySequence::__anon9bd3b0131002

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 954 · function

```
UDaySequenceModifierComponent::InitializeDaySequence::__anon9bd3b0131002()
```

Лямбда AST · строки 954–965

```
953 Захват лямбды — [this, DebugData, SubSection]
955 Если (IsValid(SubSection))
957   Записывает в (*DebugData).FindOrAdd("Name") значение GetPathName(GetOwner() ? GetOwner()->GetOuter() : nullptr)
958   Записывает в (*DebugData).FindOrAdd("Authority") значение GetOwner()->HasAuthority() ? "True" : "False"
959   Записывает в (*DebugData).FindOrAdd("Sequence Name") значение SubSection->GetSequence() ? SubSection->GetSequence()->GetFName().ToString() : "None"
960   Записывает в (*DebugData).FindOrAdd("Mute State") значение SubSection->IsActive() ? "Active" : "Muted"
961   Записывает в (*DebugData).FindOrAdd("Hierarchical Bias") значение FString::Printf(TEXT("%d"), SubSection->Parameters.HierarchicalBias)
964 Возвращает DebugData
```

<a id="sym-230238"></a>

## UDaySequenceModifierComponent::InitializeDaySequence::__anon9bd3b0131102

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 967 · function

```
UDaySequenceModifierComponent::InitializeDaySequence::__anon9bd3b0131102()
```

Лямбда AST · строки 967–969

```
966 Захват лямбды — [SubSection]
968 Возвращает IsValid(SubSection) ? SubSection->Parameters.HierarchicalBias : 0
```

<a id="sym-230239"></a>

## UDaySequenceModifierComponent::SetUserDaySequence

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 975 · function

```
void UDaySequenceModifierComponent::SetUserDaySequence(UDaySequence * InDaySequence)
```

AST · строки 975–991

```
977 Если (InDaySequence && InDaySequence->HasAnyFlags(RF_Transient))
979   Вызывает FFrame::KismetExecutionMessage(TEXT("SetUserDaySequence called with a transient sequence, use SetTransientSequence instead!"), ELogVerbosity::Error)
980   Завершает вызов без значения
984 Если (InDaySequence == UserDaySequence)
986   Завершает вызов без значения
989 Записывает в UserDaySequence значение InDaySequence
990 Вызывает ReinitializeSubSequence(nullptr)
```

<a id="sym-230240"></a>

## UDaySequenceModifierComponent::GetUserDaySequence

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 993 · function

```
UDaySequence * UDaySequenceModifierComponent::GetUserDaySequence() const
```

AST · строки 993–996

```
995 Возвращает UserDaySequence
```

<a id="sym-230241"></a>

## UDaySequenceModifierComponent::SetTransientSequence

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 998 · function

```
void UDaySequenceModifierComponent::SetTransientSequence(UDaySequence * InDaySequence)
```

AST · строки 998–1014

```
1000 Если (InDaySequence && !InDaySequence->HasAnyFlags(RF_Transient))
1002   Вызывает FFrame::KismetExecutionMessage(TEXT("SetTransientSequence called with a non-transient sequence, use SetUserDaySequence instead!"), ELogVerbosity::Error)
1003   Завершает вызов без значения
1007 Если (InDaySequence == TransientSequence)
1009   Завершает вызов без значения
1012 Записывает в TransientSequence значение InDaySequence
1013 Вызывает ReinitializeSubSequence(nullptr)
```

<a id="sym-230242"></a>

## UDaySequenceModifierComponent::GetTransientSequence

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 1016 · function

```
UDaySequence * UDaySequenceModifierComponent::GetTransientSequence() const
```

AST · строки 1016–1019

```
1018 Возвращает TransientSequence
```

<a id="sym-230243"></a>

## UDaySequenceModifierComponent::SetDayNightCycle

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 1021 · function

```
void UDaySequenceModifierComponent::SetDayNightCycle(EDayNightCycleMode NewMode)
```

AST · строки 1021–1030

```
1023 Записывает в DayNightCycle значение NewMode
1025 Если (bIsComponentEnabled)
1027   Вызывает DisableComponent()
1028   Вызывает EnableComponent()
```

<a id="sym-230244"></a>

## UDaySequenceModifierComponent::GetDayNightCycle

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 1032 · function

```
EDayNightCycleMode UDaySequenceModifierComponent::GetDayNightCycle() const
```

AST · строки 1032–1035

```
1034 Возвращает DayNightCycle
```

<a id="sym-230245"></a>

## UDaySequenceModifierComponent::SetBias

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 1037 · function

```
void UDaySequenceModifierComponent::SetBias(int32 NewBias)
```

Выполняет присваивание Bias из NewBias. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1037–1040

```
1039 Записывает в Bias значение NewBias
```

<a id="sym-230246"></a>

## UDaySequenceModifierComponent::GetBias

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 1041 · function

```
int32 UDaySequenceModifierComponent::GetBias() const
```

AST · строки 1041–1044

```
1043 Возвращает Bias
```

<a id="sym-230247"></a>

## UDaySequenceModifierComponent::SetDayNightCycleTime

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 1046 · function

```
void UDaySequenceModifierComponent::SetDayNightCycleTime(float Time)
```

Выполняет присваивание DayNightCycleTime из Time. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1046–1049

```
1048 Записывает в DayNightCycleTime значение Time
```

<a id="sym-230248"></a>

## UDaySequenceModifierComponent::GetDayNightCycleTime

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 1051 · function

```
float UDaySequenceModifierComponent::GetDayNightCycleTime() const
```

AST · строки 1051–1054

```
1053 Возвращает DayNightCycleTime
```

<a id="sym-230249"></a>

## UDaySequenceModifierComponent::SetMode

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 1056 · function

```
void UDaySequenceModifierComponent::SetMode(EDaySequenceModifierMode NewMode)
```

Выполняет присваивание Mode из NewMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1056–1059

```
1058 Записывает в Mode значение NewMode
```

<a id="sym-230250"></a>

## UDaySequenceModifierComponent::GetMode

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 1061 · function

```
EDaySequenceModifierMode UDaySequenceModifierComponent::GetMode() const
```

AST · строки 1061–1064

```
1063 Возвращает Mode
```

<a id="sym-230251"></a>

## UDaySequenceModifierComponent::SetBlendPolicy

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 1066 · function

```
void UDaySequenceModifierComponent::SetBlendPolicy(EDaySequenceModifierUserBlendPolicy NewPolicy)
```

Выполняет присваивание BlendPolicy из NewPolicy. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1066–1069

```
1068 Записывает в BlendPolicy значение NewPolicy
```

<a id="sym-230252"></a>

## UDaySequenceModifierComponent::GetBlendPolicy

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 1071 · function

```
EDaySequenceModifierUserBlendPolicy UDaySequenceModifierComponent::GetBlendPolicy() const
```

AST · строки 1071–1074

```
1073 Возвращает BlendPolicy
```

<a id="sym-230253"></a>

## UDaySequenceModifierComponent::SetBlendTarget

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 1076 · function

```
void UDaySequenceModifierComponent::SetBlendTarget(APlayerController * InActor)
```

Выполняет присваивание WeakBlendTarget из InActor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1076–1079

```
1078 Записывает в WeakBlendTarget значение InActor
```

<a id="sym-230254"></a>

## UDaySequenceModifierComponent::SetBlendTime

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 1081 · function

```
void UDaySequenceModifierComponent::SetBlendTime(float TimeInSeconds)
```

Выполняет присваивание BlendTime из TimeInSeconds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1081–1084

```
1083 Записывает в BlendTime значение TimeInSeconds
```

<a id="sym-230255"></a>

## UDaySequenceModifierComponent::GetBlendTime

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 1086 · function

```
float UDaySequenceModifierComponent::GetBlendTime() const
```

AST · строки 1086–1089

```
1088 Возвращает BlendTime
```

<a id="sym-230256"></a>

## UDaySequenceModifierComponent::SetUserBlendWeight

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 1091 · function

```
void UDaySequenceModifierComponent::SetUserBlendWeight(float Weight)
```

AST · строки 1091–1094

```
1093 Записывает в UserBlendWeight значение FMath::Clamp(Weight, 0.f, 1.f)
```

<a id="sym-230257"></a>

## UDaySequenceModifierComponent::GetUserBlendWeight

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 1096 · function

```
float UDaySequenceModifierComponent::GetUserBlendWeight() const
```

AST · строки 1096–1099

```
1098 Возвращает UserBlendWeight
```

<a id="sym-230258"></a>

## UDaySequenceModifierComponent::GetBlendPosition

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 1101 · function

```
bool UDaySequenceModifierComponent::GetBlendPosition(FVector & InPosition) const
```

AST с фрагментами · строки 1101–1123

```
1103 Вызывает CSV_SCOPED_TIMING_STAT(DaySequence, GetBlendPosition)
1105 Ветка препроцессора — #if WITH_EDITOR
1106   Если (const UWorld* World = GetWorld(); World && (!World->IsGameWorld() || UE::DaySequence::bIsSimulating))
1108     Записывает в InPosition значение UE::DaySequence::GVolumePreviewLocation
1109     Возвращает true
1111   Фрагмент с неоднозначным синтаксисом — else
1113 Если (const APlayerController* BlendTarget = WeakBlendTarget.Get(); BlendTarget && BlendTarget->PlayerCameraManager && (!UE::DaySequence::CVarModifierBlendPositionValidateTimestamp.GetValueOnAnyThread() || BlendTarget->PlayerCameraManager->GetCameraCacheTime() != 0.f))
1117   Вызывает CSV_SCOPED_TIMING_STAT(DaySequence, GetPlayerViewPoint)
1118   Записывает в InPosition значение BlendTarget->PlayerCameraManager->GetCameraLocation()
1119   Возвращает true
1122 Возвращает false
```

<a id="sym-230259"></a>

## UDaySequenceModifierComponent::GetVolumeShapeComponents

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 1125 · function

```
TArray<UShapeComponent * > UDaySequenceModifierComponent::GetVolumeShapeComponents() const
```

AST с фрагментами · строки 1125–1174

```
1127 Объявляет — TArray<UShapeComponent*> ResolvedVolumeShapeComponents;
1128 Вызывает ResolvedVolumeShapeComponents.Reserve(VolumeShapeComponents.Num())
1130 Если (bCachedExternalShapesInvalid)
1132   Вызывает UpdateCachedExternalShapes()
1135 Ветка препроцессора — #if WITH_EDITOR
1139   Объявляет — bool bRecache = false;
1145 Перебор — for (TWeakObjectPtr<UShapeComponent> Shape : CachedExternalShapes)
1147   Если (UShapeComponent* ValidShape = Shape.Get())
1149     Вызывает ResolvedVolumeShapeComponents.Add(ValidShape)
1151   Ветка препроцессора — #if WITH_EDITOR
1152     Операция — else { // Break out out here as we will update the cached shapes and reconstruct ResolvedVolumeShapeComponents below. bRecache = true
1156     Выходит из ближайшего цикла или switch — break;
1157     Фрагмент с неоднозначным синтаксисом — }
1161 Ветка препроцессора — #if WITH_EDITOR
1164   Если (bRecache)
1166     Вызывает checkNoRecursion()
1167     Записывает в bCachedExternalShapesInvalid значение true
1168     Вызывает UpdateCachedExternalShapes()
1169     Возвращает GetVolumeShapeComponents()
1173 Возвращает ResolvedVolumeShapeComponents
```

<a id="sym-230260"></a>

## UDaySequenceModifierComponent::GetBlendWeight

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 1176 · function

```
float UDaySequenceModifierComponent::GetBlendWeight() const
```

AST · строки 1176–1193

```
1178 Выбор ветви — switch (BlendPolicy)
1180   Ветка default
1181   Ветка EDaySequenceModifierUserBlendPolicy::Ignored
1182     Возвращает InternalBlendWeight
1184   Ветка EDaySequenceModifierUserBlendPolicy::Minimum
1185     Возвращает FMath::Min(InternalBlendWeight, UserBlendWeight)
1187   Ветка EDaySequenceModifierUserBlendPolicy::Maximum
1188     Возвращает FMath::Max(InternalBlendWeight, UserBlendWeight)
1190   Ветка EDaySequenceModifierUserBlendPolicy::Override
1191     Возвращает UserBlendWeight
```

<a id="sym-230261"></a>

## UDaySequenceModifierComponent::UpdateInternalBlendWeight

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 1195 · function

```
float UDaySequenceModifierComponent::UpdateInternalBlendWeight()
```

AST · строки 1195–1285

```
1197 Вызывает CSV_SCOPED_TIMING_STAT(DaySequence, UpdateInternalBlendWeight)
1199 Объявляет — const float PreviousBlendWeight = InternalBlendWeight;
1201 Выбор ветви — switch (Mode)
1203   Ветка default
1204   Ветка EDaySequenceModifierMode::Global
1205     Записывает в InternalBlendWeight значение 1.f
1206     Выходит из ближайшего цикла или switch — break;
1208   Ветка EDaySequenceModifierMode::Time
1210   Ветка EDaySequenceModifierMode::Volume
1211     Если (FVector BlendPosition; GetBlendPosition(BlendPosition))
1213       Записывает в InternalBlendWeight значение 0.f
1215       Объявляет — auto GetBlendWeightForShape = [this, BlendPosition](const UShapeComponent* Shape) { const float Distance = UE::DaySequence::ComputeSignedDistance(Shape, BlendPosition); return Distance < 0.f ? FMath::Clamp(-Distance / BlendAmount, 0.f, 1.f) : 0.f; };
1221       Перебор — for (const UShapeComponent* Shape : GetVolumeShapeComponents())
1223         Записывает в InternalBlendWeight значение FMath::Max(InternalBlendWeight, GetBlendWeightForShape(Shape))
1226     Иначе
1228       Записывает в InternalBlendWeight значение 0.f
1230     Выходит из ближайшего цикла или switch — break;
1233 Если (BlendTime > 0.0f)
1235   Если (const UWorld* World = GetWorld())
1237     Объявляет — const float CurrentTime = World->GetTimeSeconds();
1238     Объявляет — float DeltaWeightRange;
1239     Объявляет — float DeltaTime;
1240     Если (Mode == EDaySequenceModifierMode::Time)
1242       Записывает в TimedBlendingTargetWeight значение InternalBlendWeight > 0.f ? 1.f : 0.f
1243       Записывает в TimedBlendingStartWeight значение PreviousBlendWeight
1244       Записывает в DeltaTime значение CurrentTime - TimedBlendingLastUpdated
1245       Записывает в DeltaWeightRange значение InternalBlendWeight > 0.f ? 1.f : -1.f
1247     Иначе
1249       Если (FMath::Abs(InternalBlendWeight - TimedBlendingTargetWeight) > 0.f)
1251         Записывает в TimedBlendingTargetWeight значение InternalBlendWeight
1252         Записывает в TimedBlendingStartWeight значение PreviousBlendWeight
1253         Записывает в TimedBlendingTargetWeightLastUpdated значение TimedBlendingLastUpdated == 0.f ? CurrentTime : TimedBlendingLastUpdated
1255       Записывает в DeltaTime значение CurrentTime - TimedBlendingTargetWeightLastUpdated
1256       Записывает в DeltaWeightRange значение TimedBlendingTargetWeight - TimedBlendingStartWeight
1259     Записывает в TimedBlendingLastUpdated значение CurrentTime
1261     Объявляет — const float DeltaTimeRatio = FMath::Clamp(DeltaTime / FMath::Max(BlendTime, UE_SMALL_NUMBER), 0.f, 1.f);
1262     Объявляет — const float DeltaWeight = DeltaWeightRange * DeltaTimeRatio;
1264     Объявляет — const float MinWeight = DeltaWeightRange >= 0.f ? TimedBlendingStartWeight : TimedBlendingTargetWeight;
1265     Объявляет — const float MaxWeight = DeltaWeightRange >= 0.f ? TimedBlendingTargetWeight : TimedBlendingStartWeight;
1266     Записывает в InternalBlendWeight значение FMath::Clamp(TimedBlendingStartWeight + DeltaWeight, MinWeight, MaxWeight)
1268     Вызывает UE_LOGF(LogDaySequence, VeryVerbose, "[BlendWeight]: Start = %f, Target = %f, DeltaTime = %f, Weight = %f", TimedBlendingStartWeight, TimedBlendingTargetWeight, DeltaTime, InternalBlendWeight)
1270   Иначе
1272     Записывает в InternalBlendWeight значение PreviousBlendWeight
1276 Если (UE::DaySequence::CVarModifierDisableWhenInvisible.GetValueOnAnyThread())
1278   Если (!IsVisible())
1280     Записывает в InternalBlendWeight значение 0.f
1284 Возвращает InternalBlendWeight
```

<a id="sym-230262"></a>

## UDaySequenceModifierComponent::UpdateInternalBlendWeight::__anon9bd3b0131202

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 1216 · function

```
UDaySequenceModifierComponent::UpdateInternalBlendWeight::__anon9bd3b0131202(const UShapeComponent* Shape)
```

Лямбда AST · строки 1216–1219

```
1215 Захват лямбды — [this, BlendPosition]
1217 Объявляет — const float Distance = UE::DaySequence::ComputeSignedDistance(Shape, BlendPosition);
1218 Возвращает Distance < 0.f ? FMath::Clamp(-Distance / BlendAmount, 0.f, 1.f) : 0.f
```

<a id="sym-230263"></a>

## UDaySequenceModifierComponent::EmptyVolumeShapeComponents

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 1287 · function

```
void UDaySequenceModifierComponent::EmptyVolumeShapeComponents()
```

AST · строки 1287–1291

```
1289 Вызывает VolumeShapeComponents.Empty()
1290 Записывает в bCachedExternalShapesInvalid значение true
```

<a id="sym-230264"></a>

## UDaySequenceModifierComponent::AddVolumeShapeComponent

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 1293 · function

```
void UDaySequenceModifierComponent::AddVolumeShapeComponent(const FComponentReference & InShapeReference)
```

AST · строки 1293–1297

```
1295 Вызывает VolumeShapeComponents.AddUnique(InShapeReference)
1296 Записывает в bCachedExternalShapesInvalid значение true
```

<a id="sym-230265"></a>

## UDaySequenceModifierComponent::GetOnPostEnableModifier

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 1299 · function

```
FOnPostEnableModifier & UDaySequenceModifierComponent::GetOnPostEnableModifier()
```

Границы Ctags · строки 1299–1302

```
1301 Возвращает OnPostEnableModifier
```

<a id="sym-230266"></a>

## UDaySequenceModifierComponent::InvalidateMuteStates

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 1304 · function

```
void UDaySequenceModifierComponent::InvalidateMuteStates() const
```

Передаёт управление OnInvalidateMuteStates.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1304–1307

```
1306 Вызывает OnInvalidateMuteStates.Broadcast()
```

<a id="sym-230267"></a>

## UDaySequenceModifierComponent::OnDebugLevelChanged

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 1310 · function

```
void UDaySequenceModifierComponent::OnDebugLevelChanged(int32 InDebugLevel)
```

Выполняет присваивание DebugLevel из InDebugLevel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1310–1313

```
1312 Записывает в DebugLevel значение InDebugLevel
```

<a id="sym-230268"></a>

## UDaySequenceModifierComponent::ShouldShowDebugInfo

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 1315 · function

```
bool UDaySequenceModifierComponent::ShouldShowDebugInfo() const
```

AST · строки 1315–1330

```
1317 Если (!TargetActor || TargetActor->GetNetMode() == NM_DedicatedServer)
1319   Возвращает false
1322 Выбор ветви — switch (DebugLevel)
1324   Ветка 0
1324     Возвращает false
1325   Ветка 1
1325     Возвращает bIsEnabled
1326   Ветка 2
1326     Возвращает bIsComponentEnabled
1327   Ветка 3
1327     Возвращает true
1328   Ветка default
1328     Возвращает false
```

<a id="sym-230269"></a>

## UDaySequenceModifierComponent::UpdateCachedExternalShapes

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModifierComponent.cpp, строка 1333 · function

```
void UDaySequenceModifierComponent::UpdateCachedExternalShapes() const
```

AST с фрагментами · строки 1333–1351

```
1335 Вызывает check (bCachedExternalShapesInvalid)
1337 Вызывает CachedExternalShapes.Reset()
1339 Перебор — for (const FComponentReference& ComponentRef : VolumeShapeComponents)
1341   Если (ComponentRef.PathToComponent.Len() != 0 || ComponentRef.ComponentProperty != NAME_None || !ComponentRef.OverrideComponent.IsExplicitlyNull())
1343     Если (UShapeComponent* ResolvedShape = Cast<UShapeComponent>(ComponentRef.GetComponent(GetOwner())); IsValid(ResolvedShape))
1345       Вызывает CachedExternalShapes.Add(ResolvedShape)
1350 Записывает в bCachedExternalShapesInvalid значение false
```

<a id="sym-230270"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModule.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY(LogDaySequence)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-230271"></a>

## CSV_DEFINE_CATEGORY

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModule.cpp, строка 14 · prototype

```
CSV_DEFINE_CATEGORY(DaySequence,false)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-230272"></a>

## FDaySequenceModule::StartupModule

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModule.cpp, строка 16 · function

```
void FDaySequenceModule::StartupModule()
```

AST · строки 16–21

```
18 Объявляет — using namespace UE::DaySequence;
20 Записывает в OnCreateMovieSceneObjectSpawnerDelegateHandle значение RegisterObjectSpawner(FOnCreateMovieSceneObjectSpawner::CreateStatic(&FDaySequenceActorSpawner::CreateObjectSpawner))
```

<a id="sym-230273"></a>

## FDaySequenceModule::ShutdownModule

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModule.cpp, строка 23 · function

```
void FDaySequenceModule::ShutdownModule()
```

Передаёт управление UnregisterObjectSpawner с аргументами OnCreateMovieSceneObjectSpawnerDelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает UnregisterObjectSpawner(OnCreateMovieSceneObjectSpawnerDelegateHandle)
```

<a id="sym-230274"></a>

## FDaySequenceModule::RegisterObjectSpawner

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModule.cpp, строка 28 · function

```
FDelegateHandle FDaySequenceModule::RegisterObjectSpawner(FOnCreateMovieSceneObjectSpawner InOnCreateMovieSceneObjectSpawner)
```

AST · строки 28–32

```
30 Вызывает OnCreateMovieSceneObjectSpawnerDelegates.Add(InOnCreateMovieSceneObjectSpawner)
31 Возвращает OnCreateMovieSceneObjectSpawnerDelegates.Last().GetHandle()
```

<a id="sym-230275"></a>

## FDaySequenceModule::UnregisterObjectSpawner

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModule.cpp, строка 34 · function

```
void FDaySequenceModule::UnregisterObjectSpawner(FDelegateHandle InHandle)
```

AST · строки 34–37

```
36 Вызывает OnCreateMovieSceneObjectSpawnerDelegates.RemoveAll([=](const FOnCreateMovieSceneObjectSpawner& Delegate) { return Delegate.GetHandle() == InHandle; })
```

<a id="sym-230276"></a>

## FDaySequenceModule::UnregisterObjectSpawner::__anonfa2eaa370102

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModule.cpp, строка 36 · function

```
FDaySequenceModule::UnregisterObjectSpawner::__anonfa2eaa370102(const FOnCreateMovieSceneObjectSpawner& Delegate)
```

Лямбда AST · строки 36–36

```
36 Захват лямбды — [=]
36 Возвращает Delegate.GetHandle() == InHandle
```

<a id="sym-230277"></a>

## FDaySequenceModule::GenerateObjectSpawners

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModule.cpp, строка 39 · function

```
void FDaySequenceModule::GenerateObjectSpawners(TArray<TSharedRef<IMovieSceneObjectSpawner>> & OutSpawners) const
```

AST · строки 39–53

```
41 Перебор — for (const FOnCreateMovieSceneObjectSpawner& SpawnerFactory : OnCreateMovieSceneObjectSpawnerDelegates)
43   Вызывает check(SpawnerFactory.IsBound())
44   Вызывает OutSpawners.Add(SpawnerFactory.Execute())
49 Вызывает OutSpawners.Sort([](TSharedRef<IMovieSceneObjectSpawner> LHS, TSharedRef<IMovieSceneObjectSpawner> RHS) { return LHS->IsEditor() > RHS->IsEditor(); })
```

<a id="sym-230278"></a>

## FDaySequenceModule::GenerateObjectSpawners::__anonfa2eaa370202

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModule.cpp, строка 50 · function

```
FDaySequenceModule::GenerateObjectSpawners::__anonfa2eaa370202(TSharedRef<IMovieSceneObjectSpawner> LHS, TSharedRef<IMovieSceneObjectSpawner> RHS)
```

Лямбда AST · строки 50–52

```
49 Захват лямбды — []
51 Возвращает LHS->IsEditor() > RHS->IsEditor()
```

<a id="sym-230279"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDaySequence,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-230280"></a>

## CSV_DECLARE_CATEGORY_EXTERN

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModule.h, строка 9 · prototype

```
CSV_DECLARE_CATEGORY_EXTERN(DaySequence)
```

[Одноимённые определения макроса](macros.md#macro-198)

<a id="sym-230281"></a>

## FDaySequenceModule::StartupModule

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModule.h, строка 17 · prototype

```
void FDaySequenceModule::StartupModule()
```

[Разбор связанной реализации](symbols-0231.md#sym-230272)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-230282"></a>

## FDaySequenceModule::ShutdownModule

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModule.h, строка 18 · prototype

```
void FDaySequenceModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0231.md#sym-230273)

<a id="sym-230283"></a>

## FDaySequenceModule::RegisterObjectSpawner

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModule.h, строка 20 · prototype

```
FDelegateHandle FDaySequenceModule::RegisterObjectSpawner(FOnCreateMovieSceneObjectSpawner InOnCreateMovieSceneObjectSpawner)
```

[Разбор связанной реализации](symbols-0231.md#sym-230274)

<a id="sym-230284"></a>

## FDaySequenceModule::GenerateObjectSpawners

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModule.h, строка 21 · prototype

```
void FDaySequenceModule::GenerateObjectSpawners(TArray<TSharedRef<IMovieSceneObjectSpawner>> & OutSpawners) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230277)

<a id="sym-230285"></a>

## FDaySequenceModule::UnregisterObjectSpawner

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceModule.h, строка 22 · prototype

```
void FDaySequenceModule::UnregisterObjectSpawner(FDelegateHandle InHandle)
```

[Разбор связанной реализации](symbols-0231.md#sym-230275)

<a id="sym-230286"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 31 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogDaySequencePlayerRepl,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-230287"></a>

## UE::DaySequence::UpdateMethodToStatus

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 91 · function

```
EMovieScenePlayerStatus::Type UE::DaySequence::UpdateMethodToStatus(EUpdatePositionMethod Method)
```

AST · строки 91–100

```
93 Выбор ветви — switch(Method)
95   Ветка EUpdatePositionMethod::Scrub
95     Возвращает EMovieScenePlayerStatus::Scrubbing
96   Ветка EUpdatePositionMethod::Jump
96     Возвращает EMovieScenePlayerStatus::Stopped
97   Ветка EUpdatePositionMethod::Play
97     Возвращает EMovieScenePlayerStatus::Playing
98   Ветка default
98     Возвращает EMovieScenePlayerStatus::Stopped
```

<a id="sym-230288"></a>

## UE::DaySequence::UpdatePlayPosition

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 102 · function

```
FMovieSceneEvaluationRange UE::DaySequence::UpdatePlayPosition(FMovieScenePlaybackPosition & InOutPlayPosition,FFrameTime NewTime,EUpdatePositionMethod Method)
```

AST · строки 102–110

```
104 Если (Method == EUpdatePositionMethod::Play)
106   Возвращает InOutPlayPosition.PlayTo(NewTime)
109 Возвращает InOutPlayPosition.JumpTo(NewTime)
```

<a id="sym-230289"></a>

## UE::DaySequence::FOverrideUpdateIntervalHandle::FOverrideUpdateIntervalHandle

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 112 · function

```
UE::DaySequence::FOverrideUpdateIntervalHandle::FOverrideUpdateIntervalHandle(UDaySequencePlayer * InPlayer)
```

AST · строки 112–115

```
113 Инициализирует — : WeakPlayer(InPlayer) , bIsOverriding(false)
115 Пустое тело функции.
```

<a id="sym-230290"></a>

## UE::DaySequence::FOverrideUpdateIntervalHandle::~FOverrideUpdateIntervalHandle

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 117 · function

```
UE::DaySequence::FOverrideUpdateIntervalHandle::~FOverrideUpdateIntervalHandle()
```

Передаёт управление StopOverriding без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает StopOverriding()
```

<a id="sym-230291"></a>

## UE::DaySequence::FOverrideUpdateIntervalHandle::StartOverriding

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 122 · function

```
void UE::DaySequence::FOverrideUpdateIntervalHandle::StartOverriding()
```

AST · строки 122–140

```
124 Если (bIsOverriding)
126   Завершает вызов без значения
129 Если (UDaySequencePlayer* Player = WeakPlayer.Get())
131   Операция — Player->OverrideUpdateIntervalRequesterCount++
132   Записывает в bIsOverriding значение true
134 Иначе
137   Записывает в WeakPlayer значение nullptr
138   Записывает в bIsOverriding значение false
```

<a id="sym-230292"></a>

## UE::DaySequence::FOverrideUpdateIntervalHandle::StopOverriding

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 142 · function

```
void UE::DaySequence::FOverrideUpdateIntervalHandle::StopOverriding()
```

AST · строки 142–160

```
144 Если (!bIsOverriding)
146   Завершает вызов без значения
149 Если (UDaySequencePlayer* Player = WeakPlayer.Get())
151   Операция — Player->OverrideUpdateIntervalRequesterCount--
152   Записывает в bIsOverriding значение false
154 Иначе
157   Записывает в WeakPlayer значение nullptr
158   Записывает в bIsOverriding значение false
```

<a id="sym-230293"></a>

## FDaySequencePlaybackParams::GetPlaybackPosition

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 163 · function

```
FFrameTime FDaySequencePlaybackParams::GetPlaybackPosition(UDaySequencePlayer * Player) const
```

AST · строки 163–166

```
165 Возвращает Frame
```

<a id="sym-230294"></a>

## UDaySequencePlayer::UDaySequencePlayer

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 168 · function

```
UDaySequencePlayer::UDaySequencePlayer(const FObjectInitializer & Init)
```

AST · строки 168–187

```
169 Инициализирует — : Super(Init) , Status(EMovieScenePlayerStatus::Stopped) , bPendingOnStartedPlaying(false) , bIsAsyncUpdate(false) , bSkipNextUpdate(false) , bUpdateNetSync(false) , bWarnZeroDuration(true) , Sequence(nullptr) , StartTime(0) , DurationFrames(0) , DurationSubFrames(0.f) , CurrentNumLoops(0) , SerialNumber(0)
183 Вызывает PlayPosition.Reset(FFrameTime(0))
185 Записывает в NetSyncProps.LastKnownPosition значение FFrameTime(0)
186 Записывает в NetSyncProps.LastKnownStatus значение Status
```

<a id="sym-230295"></a>

## UDaySequencePlayer::~UDaySequencePlayer

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 189 · function

```
UDaySequencePlayer::~UDaySequencePlayer()
```

AST · строки 189–195

```
191 Если (GEngine && OldMaxTickRate.IsSet())
193   Вызывает GEngine->SetMaxFPS(OldMaxTickRate.GetValue())
```

<a id="sym-230296"></a>

## UDaySequencePlayer::UpdateNetworkSyncProperties

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 197 · function

```
void UDaySequencePlayer::UpdateNetworkSyncProperties()
```

AST · строки 197–206

```
199 Если (HasAuthority())
201   Записывает в NetSyncProps.LastKnownPosition значение PlayPosition.GetCurrentPosition()
202   Записывает в NetSyncProps.LastKnownStatus значение Status
203   Записывает в NetSyncProps.LastKnownNumLoops значение CurrentNumLoops
204   Записывает в NetSyncProps.LastKnownSerialNumber значение SerialNumber
```

<a id="sym-230297"></a>

## UDaySequencePlayer::GetLifetimeReplicatedProps

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 208 · function

```
void UDaySequencePlayer::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 208–218

```
210 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
212 Вызывает DOREPLIFETIME(UDaySequencePlayer, NetSyncProps)
213 Вызывает DOREPLIFETIME(UDaySequencePlayer, StartTime)
214 Вызывает DOREPLIFETIME(UDaySequencePlayer, DurationFrames)
215 Вызывает DOREPLIFETIME(UDaySequencePlayer, DurationSubFrames)
216 Вызывает DOREPLIFETIME(UDaySequencePlayer, PlaybackSettings)
217 Вызывает DOREPLIFETIME(UDaySequencePlayer, Observer)
```

<a id="sym-230298"></a>

## UDaySequencePlayer::GetPlaybackStatus

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 220 · function

```
EMovieScenePlayerStatus::Type UDaySequencePlayer::GetPlaybackStatus() const
```

AST · строки 220–223

```
222 Возвращает Status
```

<a id="sym-230299"></a>

## UDaySequencePlayer::GetSpawnRegister

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 225 · function

```
FMovieSceneSpawnRegister & UDaySequencePlayer::GetSpawnRegister()
```

Границы Ctags · строки 225–228

```
227 Возвращает SpawnRegister.IsValid() ? *SpawnRegister : IMovieScenePlayer::GetSpawnRegister()
```

<a id="sym-230300"></a>

## UDaySequencePlayer::ResolveBoundObjects

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 230 · function

```
void UDaySequencePlayer::ResolveBoundObjects(UE::UniversalObjectLocator::FResolveParams & ResolveParams,const FGuid & InBindingId,FMovieSceneSequenceID SequenceID,UMovieSceneSequence & InSequence,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

AST · строки 230–239

```
232 Объявляет — using namespace UE::MovieScene;
233 Объявляет — bool bAllowDefault = PlaybackClient ? PlaybackClient->RetrieveBindingOverrides(InBindingId, SequenceID, OutObjects) : true;
235 Если (bAllowDefault)
237   Вызывает InSequence.LocateBoundObjects(InBindingId, ResolveParams, FindSharedPlaybackState(), OutObjects)
```

<a id="sym-230301"></a>

## UDaySequencePlayer::Play

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 241 · function

```
void UDaySequencePlayer::Play()
```

AST · строки 241–250

```
243 Если (NeedsQueueLatentAction())
245   Вызывает QueueLatentAction(FMovieSceneSequenceLatentActionDelegate::CreateUObject(this, &UDaySequencePlayer::Play))
246   Завершает вызов без значения
249 Вызывает PlayInternal()
```

<a id="sym-230302"></a>

## UDaySequencePlayer::PlayLooping

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 252 · function

```
void UDaySequencePlayer::PlayLooping(int32 NumLoops)
```

AST · строки 252–262

```
254 Если (NeedsQueueLatentAction())
256   Вызывает QueueLatentAction(FMovieSceneSequenceLatentActionDelegate::CreateUObject(this, &UDaySequencePlayer::PlayLooping, NumLoops))
257   Завершает вызов без значения
260 Записывает в PlaybackSettings.LoopCount.Value значение NumLoops
261 Вызывает PlayInternal()
```

<a id="sym-230303"></a>

## UDaySequencePlayer::PlayInternal

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 264 · function

```
void UDaySequencePlayer::PlayInternal()
```

AST · строки 264–336

```
266 Если (Observer && !Observer->CanObserveSequence())
268   Завершает вызов без значения
271 Если (NeedsQueueLatentAction())
273   Вызывает QueueLatentAction(FMovieSceneSequenceLatentActionDelegate::CreateUObject(this, &UDaySequencePlayer::PlayInternal))
274   Завершает вызов без значения
277 Если (!IsPlaying() && Sequence && CanPlay())
279   Объявляет — const FString SequenceName = GetSequenceName(true);
280   Вызывает UE_LOGF(LogDaySequence, Verbose, "PlayInternal - %ls (current status: %ls)", *SequenceName, *UEnum::GetValueAsString(Status))
283   Записывает в Status значение EMovieScenePlayerStatus::Playing
285   Объявляет — float PlayRate = PlaybackSettings.PlayRate;
288   Если (GetCurrentTime().Time == GetLastValidTime())
290     Если (PlayRate > 0.f)
292       Вызывает SetPlaybackPosition(FDaySequencePlaybackParams(FFrameTime(StartTime), EUpdatePositionMethod::Jump))
295   Иначе
295     Если (GetCurrentTime().Time == FFrameTime(StartTime))
297       Если (PlayRate < 0.f)
299         Вызывает SetPlaybackPosition(FDaySequencePlaybackParams(GetLastValidTime(), EUpdatePositionMethod::Jump))
304   Если (PlaybackSettings.FinishCompletionStateOverride == EMovieSceneCompletionModeOverride::ForceRestoreState)
306     Вызывает RootTemplateInstance.EnableGlobalPreAnimatedStateCapture()
309   Записывает в bPendingOnStartedPlaying значение true
310   Записывает в Status значение EMovieScenePlayerStatus::Playing
311   Вызывает TimeController->StartPlaying(GetCurrentTime())
313   Если (PlayPosition.GetEvaluationType() == EMovieSceneEvaluationType::FrameLocked)
315     Если (!OldMaxTickRate.IsSet())
317       Записывает в OldMaxTickRate значение GEngine->GetMaxFPS()
320     Вызывает GEngine->SetMaxFPS(1.f / PlayPosition.GetInputRate().AsInterval())
323   Если (!PlayPosition.GetLastPlayEvalPostition().IsSet() || PlayPosition.GetLastPlayEvalPostition() != PlayPosition.GetCurrentPosition())
325     Вызывает UpdateMovieSceneInstance(PlayPosition.PlayTo(PlayPosition.GetCurrentPosition()), EMovieScenePlayerStatus::Playing)
328   Вызывает RunLatentActions()
329   Вызывает UpdateNetworkSyncProperties()
331   Если (OnPlay.IsBound())
333     Вызывает OnPlay.Broadcast()
```

<a id="sym-230304"></a>

## UDaySequencePlayer::Pause

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 338 · function

```
void UDaySequencePlayer::Pause()
```

AST · строки 338–394

```
340 Если (Observer && !Observer->CanObserveSequence())
342   Завершает вызов без значения
345 Если (NeedsQueueLatentAction())
347   Вызывает QueueLatentAction(FMovieSceneSequenceLatentActionDelegate::CreateUObject(this, &UDaySequencePlayer::Pause))
348   Завершает вызов без значения
351 Объявляет — const FString SequenceName = GetSequenceName(true);
352 Вызывает UE_LOGF(LogDaySequence, Verbose, "Pause - %ls (current status: %ls)", *SequenceName, *UEnum::GetValueAsString(Status))
354 Если (IsPlaying())
356   Записывает в Status значение EMovieScenePlayerStatus::Paused
357   Вызывает TimeController->StopPlaying(GetCurrentTime())
359   Вызывает LastTickGameTimeSeconds.Reset()
361   Объявляет — auto FinishPause = [this] { this->RunLatentActions(); this->UpdateNetworkSyncProperties(); const FString SequenceName = this->GetSequenceName(true); UE_LOGF(LogDaySequence, Verbose, "Paused - %ls", *SequenceName); if (this->OnPause.IsBound()) { this->OnPause.Broadcast(); } };
376   Если (Runner)
378     Объявляет — FMovieSceneEvaluationRange CurrentTimeRange = PlayPosition.GetCurrentPositionAsRange();
380     Если (PlaybackClient)
382       Вызывает PlaybackClient->WarpEvaluationRange(CurrentTimeRange)
385     Объявляет — const FMovieSceneContext Context(CurrentTimeRange, EMovieScenePlayerStatus::Stopped);
387     Вызывает Runner->QueueUpdate(Context, RootTemplateInstance.GetRootInstanceHandle(), FSimpleDelegate::CreateWeakLambda(this, FinishPause))
389   Иначе
391     Вызывает FinishPause()
```

<a id="sym-230305"></a>

## UDaySequencePlayer::Pause::__anon0893a11e0102

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 362 · function

```
UDaySequencePlayer::Pause::__anon0893a11e0102
```

Лямбда AST · строки 362–373

```
361 Захват лямбды — [this]
363 Вызывает this->RunLatentActions()
364 Вызывает this->UpdateNetworkSyncProperties()
366 Объявляет — const FString SequenceName = this->GetSequenceName(true);
367 Вызывает UE_LOGF(LogDaySequence, Verbose, "Paused - %ls", *SequenceName)
369 Если (this->OnPause.IsBound())
371   Вызывает this->OnPause.Broadcast()
```

<a id="sym-230306"></a>

## UDaySequencePlayer::Scrub

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 396 · function

```
void UDaySequencePlayer::Scrub()
```

AST · строки 396–402

```
398 Записывает в Status значение EMovieScenePlayerStatus::Scrubbing
399 Вызывает TimeController->StopPlaying(GetCurrentTime())
401 Вызывает UpdateNetworkSyncProperties()
```

<a id="sym-230307"></a>

## UDaySequencePlayer::Stop

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 404 · function

```
void UDaySequencePlayer::Stop()
```

AST · строки 404–407

```
406 Вызывает StopInternal(FFrameTime(StartTime))
```

<a id="sym-230308"></a>

## UDaySequencePlayer::StopAtCurrentTime

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 409 · function

```
void UDaySequencePlayer::StopAtCurrentTime()
```

AST · строки 409–412

```
411 Вызывает StopInternal(PlayPosition.GetCurrentPosition())
```

<a id="sym-230309"></a>

## UDaySequencePlayer::StopInternal

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 414 · function

```
void UDaySequencePlayer::StopInternal(FFrameTime TimeToResetTo)
```

AST · строки 414–513

```
416 Если (Observer && !Observer->CanObserveSequence())
418   Завершает вызов без значения
421 Если (NeedsQueueLatentAction())
423   Вызывает QueueLatentAction(FMovieSceneSequenceLatentActionDelegate::CreateUObject(this, &UDaySequencePlayer::StopInternal, TimeToResetTo))
424   Завершает вызов без значения
427 Объявляет — const FString SequenceName = GetSequenceName(true);
428 Вызывает UE_LOGF(LogDaySequence, Verbose, "StopInternal - %ls (at: %ls, current status: %ls)", *SequenceName, *LexToString(TimeToResetTo), *UEnum::GetValueAsString(Status))
430 Если (IsPlaying() || IsPaused())
432   Записывает в Status значение EMovieScenePlayerStatus::Stopped
435   Вызывает PlayPosition.Reset(TimeToResetTo)
436   Если (TimeController.IsValid())
438     Вызывает TimeController->StopPlaying(GetCurrentTime())
441   Записывает в CurrentNumLoops значение 0
442   Вызывает LastTickGameTimeSeconds.Reset()
445   Записывает в PlaybackSettings.LoopCount.Value значение 0
447   Если (PlaybackSettings.FinishCompletionStateOverride == EMovieSceneCompletionModeOverride::ForceRestoreState)
449     Вызывает RestorePreAnimatedState()
451   Иначе
451     Если (PlaybackSettings.FinishCompletionStateOverride == EMovieSceneCompletionModeOverride::ForceKeepState)
453       Вызывает DiscardPreAnimatedState()
457   Объявляет — auto OnFlushed = [this, TimeToResetTo] { if (this->OldMaxTickRate.IsSet()) { GEngine->SetMaxFPS(OldMaxTickRate.GetValue()); this->OldMaxTickRate.Reset(); } this->UpdateNetworkSyncProperties(); const FString SequenceName = this->GetSequenceName(true); UE_LOGF(LogDaySequence, Verbose, "Stopped - %ls", *SequenceName); if (this->HasAuthority()) { // Explicitly handle Stop() events through an RPC call this->RPC_OnStopEvent(TimeToResetTo, SerialNumber + 1); } if (this->OnStop.IsBound()) { this->OnStop.Broadcast(); } this->RunLatentActions(); };
484   Если (Runner)
487     Если (Runner->QueueFinalUpdate(RootTemplateInstance.GetRootInstanceHandle(), FSimpleDelegate::CreateWeakLambda(this, OnFlushed)))
489       Вызывает Runner->Flush()
493 Иначе
493   Если (RootTemplateInstance.IsValid() && RootTemplateInstance.HasEverUpdated())
495     Если (PlaybackSettings.FinishCompletionStateOverride == EMovieSceneCompletionModeOverride::ForceRestoreState)
497       Вызывает RestorePreAnimatedState()
499     Иначе
499       Если (PlaybackSettings.FinishCompletionStateOverride == EMovieSceneCompletionModeOverride::ForceKeepState)
501         Вызывает DiscardPreAnimatedState()
504     Если (Runner)
507       Если (Runner->QueueFinalUpdate(RootTemplateInstance.GetRootInstanceHandle()))
509         Вызывает Runner->Flush()
```

<a id="sym-230310"></a>

## UDaySequencePlayer::StopInternal::__anon0893a11e0202

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 458 · function

```
UDaySequencePlayer::StopInternal::__anon0893a11e0202
```

Лямбда AST · строки 458–482

```
457 Захват лямбды — [this, TimeToResetTo]
459 Если (this->OldMaxTickRate.IsSet())
461   Вызывает GEngine->SetMaxFPS(OldMaxTickRate.GetValue())
462   Вызывает this->OldMaxTickRate.Reset()
465 Вызывает this->UpdateNetworkSyncProperties()
467 Объявляет — const FString SequenceName = this->GetSequenceName(true);
468 Вызывает UE_LOGF(LogDaySequence, Verbose, "Stopped - %ls", *SequenceName)
470 Если (this->HasAuthority())
473   Вызывает this->RPC_OnStopEvent(TimeToResetTo, SerialNumber + 1)
476 Если (this->OnStop.IsBound())
478   Вызывает this->OnStop.Broadcast()
481 Вызывает this->RunLatentActions()
```

<a id="sym-230311"></a>

## UDaySequencePlayer::FinishPlaybackInternal

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 515 · function

```
void UDaySequencePlayer::FinishPlaybackInternal(FFrameTime TimeToFinishAt)
```

AST · строки 515–534

```
517 Если (PlaybackSettings.bPauseAtEnd)
519   Вызывает Pause()
521 Иначе
523   Вызывает StopInternal(TimeToFinishAt)
526 Вызывает TimeController->StopPlaying(GetCurrentTime())
528 Если (OnFinished.IsBound())
530   Вызывает OnFinished.Broadcast()
533 Вызывает OnNativeFinished.ExecuteIfBound()
```

<a id="sym-230312"></a>

## UDaySequencePlayer::GoToEndAndStop

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 536 · function

```
void UDaySequencePlayer::GoToEndAndStop()
```

AST · строки 536–548

```
538 Объявляет — FFrameTime LastValidTime = GetLastValidTime();
540 Если (PlayPosition.GetCurrentPosition() == LastValidTime && Status == EMovieScenePlayerStatus::Stopped)
542   Завершает вызов без значения
545 Записывает в Status значение EMovieScenePlayerStatus::Playing
546 Вызывает SetPlaybackPosition(FDaySequencePlaybackParams(LastValidTime,EUpdatePositionMethod::Jump))
547 Вызывает StopInternal(LastValidTime)
```

<a id="sym-230313"></a>

## UDaySequencePlayer::GetOverrideUpdateIntervalHandle

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 550 · function

```
TSharedPtr<UE::DaySequence::FOverrideUpdateIntervalHandle> UDaySequencePlayer::GetOverrideUpdateIntervalHandle()
```

AST · строки 550–553

```
552 Возвращает MakeShareable(new UE::DaySequence::FOverrideUpdateIntervalHandle(this))
```

<a id="sym-230314"></a>

## UDaySequencePlayer::HasEverEvaluated

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 555 · function

```
bool UDaySequencePlayer::HasEverEvaluated() const
```

AST · строки 555–558

```
557 Возвращает bHasEverEvaluated
```

<a id="sym-230315"></a>

## UDaySequencePlayer::GetCurrentTime

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 560 · function

```
FQualifiedFrameTime UDaySequencePlayer::GetCurrentTime() const
```

AST · строки 560–564

```
562 Объявляет — FFrameTime Time = PlayPosition.GetCurrentPosition();
563 Возвращает FQualifiedFrameTime(Time, PlayPosition.GetInputRate())
```

<a id="sym-230316"></a>

## UDaySequencePlayer::GetDuration

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 566 · function

```
FQualifiedFrameTime UDaySequencePlayer::GetDuration() const
```

AST · строки 566–569

```
568 Возвращает FQualifiedFrameTime(FFrameTime(DurationFrames, DurationSubFrames), PlayPosition.GetInputRate())
```

<a id="sym-230317"></a>

## UDaySequencePlayer::GetFrameDuration

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 571 · function

```
int32 UDaySequencePlayer::GetFrameDuration() const
```

AST · строки 571–574

```
573 Возвращает DurationFrames
```

<a id="sym-230318"></a>

## UDaySequencePlayer::SetFrameRate

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 576 · function

```
void UDaySequencePlayer::SetFrameRate(FFrameRate FrameRate)
```

AST · строки 576–600

```
578 Если (!FrameRate.IsValid() || FrameRate.Numerator <= 0)
580   Объявляет — const FString SequenceName = GetSequenceName(true);
581   Вызывает UE_LOGF(LogDaySequence, Error, "Attempting to set sequence %ls with an invalid frame rate: %ls", *SequenceName, *FrameRate.ToPrettyText().ToString())
582   Завершает вызов без значения
585 Объявляет — UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
586 Если (MovieScene)
588   Если (MovieScene->GetEvaluationType() == EMovieSceneEvaluationType::FrameLocked && !FrameRate.IsMultipleOf(MovieScene->GetTickResolution()))
590     Вызывает UE_LOGF(LogDaySequence, Warning, "Attempting to play back a sequence with tick resolution of %f ticks per second frame locked to %f fps, which is not a multiple of the resolution.", MovieScene->GetTickResolution().AsDecimal(), FrameRate.AsDecimal())
594 Объявляет — FFrameRate CurrentInputRate = PlayPosition.GetInputRate();
596 Записывает в StartTime значение ConvertFrameTime(StartTime, CurrentInputRate, FrameRate).FloorToFrame()
597 Записывает в DurationFrames значение ConvertFrameTime(FFrameNumber(DurationFrames), CurrentInputRate, FrameRate).RoundToFrame().Value
599 Вызывает PlayPosition.SetTimeBase(FrameRate, PlayPosition.GetOutputRate(), PlayPosition.GetEvaluationType())
```

<a id="sym-230319"></a>

## UDaySequencePlayer::SetFrameRange

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 602 · function

```
void UDaySequencePlayer::SetFrameRange(int32 NewStartTime,int32 Duration,float SubFrames)
```

AST · строки 602–631

```
604 Записывает в Duration значение FMath::Max(Duration, 0)
606 Записывает в StartTime значение NewStartTime
607 Записывает в DurationFrames значение Duration
608 Записывает в DurationSubFrames значение SubFrames
610 Объявляет — TOptional<FFrameTime> CurrentTime = PlayPosition.GetCurrentPosition();
611 Если (CurrentTime.IsSet())
613   Объявляет — FFrameTime LastValidTime = GetLastValidTime();
615   Если (CurrentTime.GetValue() < StartTime)
617     Вызывает PlayPosition.Reset(StartTime)
619   Иначе
619     Если (CurrentTime.GetValue() > LastValidTime)
621       Вызывает PlayPosition.Reset(LastValidTime)
625 Если (TimeController.IsValid())
627   Вызывает TimeController->Reset(GetCurrentTime())
630 Вызывает UpdateNetworkSyncProperties()
```

<a id="sym-230320"></a>

## UDaySequencePlayer::SetPlaybackPosition

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 633 · function

```
void UDaySequencePlayer::SetPlaybackPosition(FDaySequencePlaybackParams InPlaybackParams)
```

AST · строки 633–661

```
635 Если (Observer && !Observer->CanObserveSequence())
637   Завершает вызов без значения
640 Если (!Sequence)
642   Завершает вызов без значения
645 Если (NeedsQueueLatentAction())
647   Вызывает QueueLatentAction(FMovieSceneSequenceLatentActionDelegate::CreateUObject(this, &UDaySequencePlayer::SetPlaybackPosition, InPlaybackParams))
648   Завершает вызов без значения
651 Объявляет — FFrameTime NewPosition = InPlaybackParams.GetPlaybackPosition(this);
653 Вызывает UpdateTimeCursorPosition(NewPosition, InPlaybackParams.UpdateMethod, InPlaybackParams.bHasJumped)
655 Вызывает TimeController->Reset(GetCurrentTime())
657 Если (HasAuthority())
659   Вызывает RPC_ExplicitServerUpdateEvent(InPlaybackParams.UpdateMethod, NewPosition, SerialNumber + 1)
```

<a id="sym-230321"></a>

## UDaySequencePlayer::SetCompletionModeOverride

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 663 · function

```
void UDaySequencePlayer::SetCompletionModeOverride(EMovieSceneCompletionModeOverride CompletionModeOverride)
```

AST · строки 663–671

```
665 Если (IsPlaying() && PlaybackSettings.FinishCompletionStateOverride != EMovieSceneCompletionModeOverride::ForceRestoreState && CompletionModeOverride == EMovieSceneCompletionModeOverride::ForceRestoreState)
667   Вызывает UE_LOGF(LogDaySequence, Warning, "Attempting to set completion mode override to force restore state while the sequence is already playing. Force restore state must be set before starting playback.")
670 Записывает в PlaybackSettings.FinishCompletionStateOverride значение CompletionModeOverride
```

<a id="sym-230322"></a>

## UDaySequencePlayer::GetCompletionModeOverride

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 673 · function

```
EMovieSceneCompletionModeOverride UDaySequencePlayer::GetCompletionModeOverride() const
```

AST · строки 673–676

```
675 Возвращает PlaybackSettings.FinishCompletionStateOverride
```

<a id="sym-230323"></a>

## UDaySequencePlayer::IsPlaying

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 678 · function

```
bool UDaySequencePlayer::IsPlaying() const
```

Результат определяет оператор == для левого операнда Status и правого операнда EMovieScenePlayerStatus::Playing.

AST · строки 678–681

```
680 Возвращает Status == EMovieScenePlayerStatus::Playing
```

<a id="sym-230324"></a>

## UDaySequencePlayer::IsPaused

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 683 · function

```
bool UDaySequencePlayer::IsPaused() const
```

Результат определяет оператор == для левого операнда Status и правого операнда EMovieScenePlayerStatus::Paused.

AST · строки 683–686

```
685 Возвращает Status == EMovieScenePlayerStatus::Paused
```

<a id="sym-230325"></a>

## UDaySequencePlayer::GetPlayRate

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 688 · function

```
float UDaySequencePlayer::GetPlayRate() const
```

AST · строки 688–691

```
690 Возвращает PlaybackSettings.PlayRate
```

<a id="sym-230326"></a>

## UDaySequencePlayer::SetPlayRate

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 693 · function

```
void UDaySequencePlayer::SetPlayRate(float PlayRate)
```

AST · строки 693–702

```
695 Записывает в PlaybackSettings.PlayRate значение PlayRate
697 Если (HasAuthority())
700   Вызывает RPC_OnPlayRateChanged()
```

<a id="sym-230327"></a>

## UDaySequencePlayer::GetLastValidTime

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 704 · function

```
FFrameTime UDaySequencePlayer::GetLastValidTime() const
```

AST · строки 704–721

```
706 Если (DurationFrames > 0)
708   Если (DurationSubFrames > 0.f)
710     Возвращает FFrameTime(StartTime + DurationFrames, DurationSubFrames)
712   Иначе
714     Возвращает FFrameTime(StartTime + DurationFrames - 1, 0.99999994f)
717 Иначе
719   Возвращает FFrameTime(StartTime)
```

<a id="sym-230328"></a>

## UDaySequencePlayer::GetDisplayRate

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 723 · function

```
FFrameRate UDaySequencePlayer::GetDisplayRate() const
```

AST · строки 723–726

```
725 Возвращает Sequence && Sequence->GetMovieScene() ? Sequence->GetMovieScene()->GetDisplayRate() : FFrameRate()
```

<a id="sym-230329"></a>

## UDaySequencePlayer::ShouldStopOrLoop

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 728 · function

```
bool UDaySequencePlayer::ShouldStopOrLoop(FFrameTime NewPosition) const
```

AST · строки 728–736

```
730 Объявляет — bool bShouldStopOrLoop = false;
731 Если (IsPlaying())
733   Записывает в bShouldStopOrLoop значение NewPosition >= FFrameTime(StartTime + GetFrameDuration(), DurationSubFrames)
735 Возвращает bShouldStopOrLoop
```

<a id="sym-230330"></a>

## UDaySequencePlayer::ConstructEntitySystemLinker

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 738 · function

```
UMovieSceneEntitySystemLinker * UDaySequencePlayer::ConstructEntitySystemLinker()
```

AST · строки 738–765

```
740 Если (::IsValid(Linker))
742   Возвращает Linker
745 Объявляет — const FMovieSceneSequenceTickInterval TickInterval = PlaybackSettings.bInheritTickIntervalFromOwner ? FMovieSceneSequenceTickInterval::GetInheritedInterval(this) : PlaybackSettings.TickInterval;
749 Записывает в DesiredUpdateInterval значение TickInterval.TickIntervalSeconds
750 Записывает в DesiredBudgetMs значение TickInterval.EvaluationBudgetMicroseconds / 1000.f
751 Записывает в bUpdateWhenPaused значение TickInterval.bTickWhenPaused
753 Объявляет — TStringBuilder<64> LinkerName;
754 Вызывает LinkerName.Appendf(TEXT("DaySequencePlayerEntityLinker_%i_ms"), static_cast<int>(DesiredUpdateInterval * 1000))
759 Объявляет — const FName UniqueLinkerName = MakeUniqueObjectName(GetWorld(), UMovieSceneEntitySystemLinker::StaticClass(), LinkerName.ToString());
760 Записывает в Linker значение UMovieSceneEntitySystemLinker::FindOrCreateLinker(GetWorld(), UE::MovieScene::EEntitySystemLinkerRole::LevelSequences, *UniqueLinkerName.ToString())
761 Записывает в Runner значение Linker->GetRunner().ToSharedPtr()
762 Вызывает check(Linker && Runner)
764 Возвращает Linker
```

<a id="sym-230331"></a>

## UDaySequencePlayer::SetPlaybackSettings

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 767 · function

```
void UDaySequencePlayer::SetPlaybackSettings(const FMovieSceneSequencePlaybackSettings & InSettings)
```

Выполняет присваивание PlaybackSettings из InSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 767–770

```
769 Записывает в PlaybackSettings значение InSettings
```

<a id="sym-230332"></a>

## UDaySequencePlayer::Initialize

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 772 · function

```
void UDaySequencePlayer::Initialize(UMovieSceneSequence * InSequence,const FMovieSceneSequencePlaybackSettings & InSettings)
```

AST · строки 772–776

```
774 Записывает в PlaybackSettings значение InSettings
775 Вызывает Initialize(InSequence)
```

<a id="sym-230333"></a>

## UDaySequencePlayer::Initialize

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 778 · function

```
void UDaySequencePlayer::Initialize(UMovieSceneSequence * InSequence)
```

AST · строки 778–914

```
780 Вызывает check(InSequence)
781 Вызывает check(!IsEvaluating())
788 Если (Sequence)
790   Вызывает StopAtCurrentTime()
793 Записывает в bHasEverEvaluated значение false
794 Записывает в Sequence значение InSequence
796 Объявляет — FFrameTime StartTimeWithOffset = StartTime;
798 Объявляет — EUpdateClockSource ClockToUse = EUpdateClockSource::Tick;
800 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
801 Если (MovieScene)
803   Объявляет — EMovieSceneEvaluationType EvaluationType = MovieScene->GetEvaluationType();
804   Объявляет — FFrameRate TickResolution = MovieScene->GetTickResolution();
805   Объявляет — FFrameRate DisplayRate = MovieScene->GetDisplayRate();
807   Вызывает UE_LOGF(LogDaySequence, Verbose, "Initialize - MovieSceneSequence: %ls, TickResolution: %ls, DisplayRate: %ls", *InSequence->GetName(), *TickResolution.ToPrettyText().ToString(), *DisplayRate.ToPrettyText().ToString())
809   Если (!TickResolution.IsValid() || TickResolution.Numerator <= 0)
811     Объявляет — const FString SequenceName = GetSequenceName(true);
812     Объявляет — const FFrameRate DefaultTickResolution(60000, 1);
813     Вызывает UE_LOGF(LogDaySequence, Error, "Attempting to set sequence %ls with an invalid tick resolution: %ls, defaulting to: %ls", *SequenceName, *TickResolution.ToPrettyText().ToString(), *DefaultTickResolution.ToPrettyText().ToString())
814     Записывает в TickResolution значение DefaultTickResolution
817   Если (!DisplayRate.IsValid() || DisplayRate.Numerator <= 0)
819     Объявляет — const FString SequenceName = GetSequenceName(true);
820     Объявляет — const FFrameRate DefaultDisplayRate(30, 1);
821     Вызывает UE_LOGF(LogDaySequence, Error, "Attempting to set sequence %ls with an invalid display rate: %ls, defaulting to: %ls", *SequenceName, *DisplayRate.ToPrettyText().ToString(), *DefaultDisplayRate.ToPrettyText().ToString())
822     Записывает в DisplayRate значение DefaultDisplayRate
827   Вызывает PlayPosition.SetTimeBase(DisplayRate, TickResolution, EvaluationType)
831   Объявляет — TRange<FFrameNumber> PlaybackRange = MovieScene->GetPlaybackRange();
833   Объявляет — const FFrameNumber SrcStartFrame = UE::MovieScene::DiscreteInclusiveLower(PlaybackRange);
834   Объявляет — const FFrameNumber SrcEndFrame = UE::MovieScene::DiscreteExclusiveUpper(PlaybackRange);
836   Объявляет — const FFrameTime EndingTime = ConvertFrameTime(SrcEndFrame, TickResolution, DisplayRate);
838   Объявляет — const FFrameNumber StartingFrame = ConvertFrameTime(SrcStartFrame, TickResolution, DisplayRate).FloorToFrame();
839   Объявляет — const FFrameNumber EndingFrame = EndingTime.FloorToFrame();
841   Вызывает SetFrameRange(StartingFrame.Value, (EndingFrame - StartingFrame).Value, EndingTime.GetSubFrame())
845   Объявляет — FFrameTime SpecifiedStartOffset = PlaybackSettings.StartTime * DisplayRate;
848   Объявляет — FFrameTime StartingTimeOffset = PlaybackSettings.bRandomStartTime ? FFrameTime(FMath::Rand() % GetFrameDuration()) : FMath::Clamp<FFrameTime>(SpecifiedStartOffset, 0, GetFrameDuration()-1);
852   Записывает в StartTimeWithOffset значение StartTime + StartingTimeOffset
854   Записывает в ClockToUse значение MovieScene->GetClockSource()
856   Если (ClockToUse == EUpdateClockSource::Custom)
858     Записывает в TimeController значение MovieScene->MakeCustomTimeController(GetPlaybackContext())
862 Если (!TimeController.IsValid())
864   Выбор ветви — switch (ClockToUse)
866     Ветка EUpdateClockSource::Audio
866       Записывает в TimeController значение MakeShared<FMovieSceneTimeController_AudioClock>()
866       Выходит из ближайшего цикла или switch — break;
867     Ветка EUpdateClockSource::Platform
867       Записывает в TimeController значение MakeShared<FMovieSceneTimeController_PlatformClock>()
867       Выходит из ближайшего цикла или switch — break;
868     Ветка EUpdateClockSource::RelativeTimecode
868       Записывает в TimeController значение MakeShared<FMovieSceneTimeController_RelativeTimecodeClock>()
868       Выходит из ближайшего цикла или switch — break;
869     Ветка EUpdateClockSource::Timecode
869       Записывает в TimeController значение MakeShared<FMovieSceneTimeController_TimecodeClock>()
869       Выходит из ближайшего цикла или switch — break;
870     Ветка EUpdateClockSource::PlayEveryFrame
870       Записывает в TimeController значение MakeShared<FMovieSceneTimeController_PlayEveryFrame>()
870       Выходит из ближайшего цикла или switch — break;
871     Ветка default
871       Записывает в TimeController значение MakeShared<FMovieSceneTimeController_Tick>()
871       Выходит из ближайшего цикла или switch — break;
874   Если (!ensureMsgf(TimeController.IsValid(), TEXT("No time controller specified for sequence playback. Falling back to Engine Tick clock source.")))
876     Записывает в TimeController значение MakeShared<FMovieSceneTimeController_Tick>()
880 Объявляет — FMovieSceneSequenceTickInterval TickInterval = PlaybackSettings.bInheritTickIntervalFromOwner ? FMovieSceneSequenceTickInterval::GetInheritedInterval(this) : PlaybackSettings.TickInterval;
884 Записывает в RegisteredTickInterval значение TickInterval
886 Вызывает RootTemplateInstance.Initialize(*Sequence, *this, nullptr)
888 Если (!PlaybackSettings.bDynamicWeighting)
890   Объявляет — UMovieSceneCompiledDataManager* CompiledDataManager = RootTemplateInstance.GetCompiledDataManager();
891   Объявляет — FMovieSceneCompiledDataID CompiledDataID = RootTemplateInstance.GetCompiledDataID();
892   Если (CompiledDataManager && CompiledDataID.IsValid())
894     Записывает в PlaybackSettings.bDynamicWeighting значение EnumHasAnyFlags(CompiledDataManager->GetEntryRef(CompiledDataID).AccumulatedFlags, EMovieSceneSequenceFlags::DynamicWeighting)
898 Вызывает LatentActionManager.ClearLatentActions()
901 Вызывает PlayPosition.Reset(StartTimeWithOffset)
902 Вызывает TimeController->Reset(GetCurrentTime())
905 Вызывает UpdateNetworkSyncProperties()
913 Записывает в NetSyncProps.LastKnownPosition значение PlayPosition.GetCurrentPosition()
```

<a id="sym-230334"></a>

## UDaySequencePlayer::Update

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 916 · function

```
void UDaySequencePlayer::Update(const float DeltaSeconds)
```

AST · строки 916–959

```
918 Объявляет — UWorld* World = GetPlaybackWorld();
919 Объявляет — float CurrentWorldTime = 0.f;
920 Если (World)
922   Записывает в CurrentWorldTime значение World->GetTimeSeconds()
925 Вызывает UpdateNetworkSync()
927 Если (IsPlaying())
930   Объявляет — float PlayRate = PlaybackSettings.PlayRate;
932   Объявляет — float DeltaTimeForFunction = DeltaSeconds;
934   Вызывает TimeController->Tick(DeltaTimeForFunction, PlayRate)
936   Если (World)
938     Обновляет PlayRate операцией *= с World->GetWorldSettings()->GetEffectiveTimeDilation()
941   Если (!bSkipNextUpdate)
943     Вызывает check(!IsEvaluating())
945     Объявляет — FFrameTime NewTime = TimeController->RequestCurrentTime(GetCurrentTime(), PlayRate, GetDisplayRate());
946     Вызывает UpdateTimeCursorPosition(NewTime,EUpdatePositionMethod::Play)
949   Записывает в bSkipNextUpdate значение false
955 Если (World)
957   Записывает в LastTickGameTimeSeconds значение CurrentWorldTime
```

<a id="sym-230335"></a>

## UDaySequencePlayer::UpdateAsync

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 961 · function

```
void UDaySequencePlayer::UpdateAsync(const float DeltaSeconds)
```

AST · строки 961–969

```
963 Вызывает check(!bIsAsyncUpdate)
964 Записывает в bIsAsyncUpdate значение true
966 Вызывает Update(DeltaSeconds)
968 Записывает в bIsAsyncUpdate значение false
```

<a id="sym-230336"></a>

## UDaySequencePlayer::UpdateTimeCursorPosition

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 971 · function

```
void UDaySequencePlayer::UpdateTimeCursorPosition(FFrameTime NewPosition,EUpdatePositionMethod Method,bool bHasJumpedOverride)
```

AST · строки 971–977

```
973 Если (ensure(!IsEvaluating()))
975   Вызывает UpdateTimeCursorPosition_Internal(NewPosition, Method, bHasJumpedOverride)
```

<a id="sym-230337"></a>

## UDaySequencePlayer::UpdateTimeCursorPosition_Internal

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 979 · function

```
void UDaySequencePlayer::UpdateTimeCursorPosition_Internal(FFrameTime NewPosition,EUpdatePositionMethod Method,bool bHasJumpedOverride)
```

AST · строки 979–1126

```
981 Объявляет — EMovieScenePlayerStatus::Type StatusOverride = UE::DaySequence::UpdateMethodToStatus(Method);
983 Объявляет — const int32 Duration = DurationFrames;
984 Если (Duration == 0 && DurationSubFrames == 0.f)
986   Если (bWarnZeroDuration)
988     Записывает в bWarnZeroDuration значение false
989     Объявляет — const FString SequenceName = GetSequenceName(true);
990     Вызывает UE_LOGF(LogDaySequence, Warning, "Attempting to play back sequence %ls with zero duration", *SequenceName)
992   Завершает вызов без значения
994 Записывает в bWarnZeroDuration значение true
996 Если (bPendingOnStartedPlaying)
998   Записывает в bPendingOnStartedPlaying значение false
1002 Если (Method == EUpdatePositionMethod::Play && ShouldStopOrLoop(NewPosition))
1005   Объявляет — FFrameTime StartTimeWithReversed = StartTime;
1008   Объявляет — FFrameTime EndTimeWithReversed = GetLastValidTime();
1011   Объявляет — const double DurationWithSubFrames = FMath::Max<double>(UE_SMALL_NUMBER, GetDuration().Time.AsDecimal());
1012   Объявляет — const double PositionRelativeToStart = (NewPosition - StartTimeWithReversed).AsDecimal();
1014   Объявляет — const int32 NumTimesLooped = FMath::Abs(FMath::TruncToInt32(PositionRelativeToStart / DurationWithSubFrames));
1015   Объявляет — const bool bLoopIndefinitely = PlaybackSettings.LoopCount.Value < 0;
1018   Если (bLoopIndefinitely || CurrentNumLoops + NumTimesLooped <= PlaybackSettings.LoopCount.Value)
1020     Обновляет CurrentNumLoops операцией += с NumTimesLooped
1021     Если (NumTimesLooped > 0)
1026       Вызывает ServerTimeSamples.Reset()
1030     Объявляет — FFrameTime CurrentPosition = PlayPosition.GetCurrentPosition();
1031     Если (CurrentPosition < EndTimeWithReversed)
1033       Объявляет — FMovieSceneEvaluationRange Range = PlayPosition.PlayTo(EndTimeWithReversed);
1034       Вызывает UpdateMovieSceneInstance(Range, StatusOverride)
1037     Объявляет — const FFrameTime Overplay = FFrameTime::FromDecimal(FMath::Fmod(PositionRelativeToStart, DurationWithSubFrames));
1038     Объявляет — FFrameTime NewFrameOffset;
1040     Записывает в NewFrameOffset значение (Overplay < 0) ? FFrameTime(Duration) + Overplay : Overplay
1042     Если (SpawnRegister.IsValid())
1044       Вызывает SpawnRegister->ForgetExternallyOwnedSpawnedObjects(GetSharedPlaybackState())
1047     Вызывает PlayPosition.Reset(Overplay < 0 ? GetLastValidTime() : StartTimeWithReversed)
1049     Объявляет — FMovieSceneEvaluationRange Range = PlayPosition.PlayTo(StartTimeWithReversed + NewFrameOffset);
1051     Объявляет — const bool bHasJumped = true;
1052     Вызывает UpdateMovieSceneInstance(Range, StatusOverride, bHasJumped)
1055     Объявляет — FQualifiedFrameTime ExactCurrentTime(StartTimeWithReversed + NewFrameOffset, PlayPosition.GetInputRate());
1056     Вызывает TimeController->Reset(ExactCurrentTime)
1058     Вызывает UpdateNetworkSyncProperties()
1062   Иначе
1065     Записывает в NewPosition значение FMath::Clamp(NewPosition, FFrameTime(StartTime), GetLastValidTime())
1067     Объявляет — FMovieSceneEvaluationRange Range = UE::DaySequence::UpdatePlayPosition(PlayPosition, NewPosition, Method);
1068     Вызывает UpdateMovieSceneInstance(Range, StatusOverride)
1075     Объявляет — const bool bHasAuthorityToFinish = ( (!PlaybackClient || !PlaybackClient->GetIsReplicatedPlayback()) || HasAuthority() || NetSyncProps.LastKnownStatus == EMovieScenePlayerStatus::Stopped);
1079     Объявляет — const FString SequenceName = GetSequenceName(true);
1080     Если (bHasAuthorityToFinish)
1082       Вызывает UE_LOGF(LogDaySequence, Verbose, "Finishing sequence %ls at frame %ls since we have authority.", *SequenceName, *LexToString(NewPosition))
1085       Вызывает FinishPlaybackInternal(NewPosition)
1090       Вызывает RPC_OnFinishPlaybackEvent(NewPosition, SerialNumber + 1)
1092     Иначе
1094       Вызывает UE_LOGF(LogDaySequence, Verbose, "Keeping sequence %ls at frame %ls while waiting for playback finish from server.", *SequenceName, *LexToString(NewPosition))
1099     Вызывает UpdateNetworkSyncProperties()
1102 Иначе
1105   Объявляет — FMovieSceneEvaluationRange Range = UE::DaySequence::UpdatePlayPosition(PlayPosition, NewPosition, Method);
1107   Объявляет — UMovieSceneSequence* MovieSceneSequence = RootTemplateInstance.GetSequence(MovieSceneSequenceID::Root);
1108   Объявляет — const bool bIsSequenceBlocking = MovieSceneSequence ? EnumHasAnyFlags(MovieSceneSequence->GetFlags(), EMovieSceneSequenceFlags::BlockingEvaluation) : false;
1113   Объявляет — FMovieSceneUpdateArgs Args;
1114   Записывает в Args.bIsAsync значение (bIsAsyncUpdate && !bIsSequenceBlocking)
1115   Записывает в Args.bHasJumped значение bHasJumpedOverride
1117   Вызывает PostEvaluationCallbacks.Add(FOnEvaluationCallback::CreateUObject(this, &UDaySequencePlayer::UpdateNetworkSyncProperties))
1119   Вызывает UpdateMovieSceneInstance(Range, StatusOverride, Args)
```

<a id="sym-230338"></a>

## UDaySequencePlayer::UpdateMovieSceneInstance

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 1128 · function

```
void UDaySequencePlayer::UpdateMovieSceneInstance(FMovieSceneEvaluationRange InRange,EMovieScenePlayerStatus::Type PlayerStatus,bool bHasJumped)
```

AST · строки 1128–1133

```
1130 Объявляет — FMovieSceneUpdateArgs Args;
1131 Записывает в Args.bHasJumped значение bHasJumped
1132 Вызывает UpdateMovieSceneInstance(InRange, PlayerStatus, Args)
```

<a id="sym-230339"></a>

## UDaySequencePlayer::UpdateMovieSceneInstance

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 1135 · function

```
void UDaySequencePlayer::UpdateMovieSceneInstance(FMovieSceneEvaluationRange InRange,EMovieScenePlayerStatus::Type PlayerStatus,const FMovieSceneUpdateArgs & Args)
```

AST · строки 1135–1180

```
1137 Если (Observer && !Observer->CanObserveSequence())
1139   Вызывает UE_LOGF(LogDaySequence, Error, "Refusing to update an unobservable sequence! Did it become unobservable during playback?")
1140   Завершает вызов без значения
1143 Объявляет — UMovieSceneSequence* MovieSceneSequence = RootTemplateInstance.GetSequence(MovieSceneSequenceID::Root);
1144 Если (!MovieSceneSequence)
1146   Завершает вызов без значения
1149 Ветка препроцессора — #if !UE_DAY_SEQUENCE_PLAYER_DISABLE_EXPENSIVE_LOGS
1150   Если (UE_LOG_ACTIVE(LogDaySequence, VeryVerbose))
1152     Объявляет — const FQualifiedFrameTime CurrentTime = GetCurrentTime();
1153     Объявляет — const FString SequenceName = GetSequenceName(true);
1154     Вызывает UE_LOGF(LogDaySequence, VeryVerbose, "Evaluating sequence %ls at frame %d, subframe %f (%f fps).", *SequenceName, CurrentTime.Time.FrameNumber.Value, CurrentTime.Time.GetSubFrame(), CurrentTime.Rate.AsDecimal())
1158 Если (PlaybackClient)
1160   Вызывает PlaybackClient->WarpEvaluationRange(InRange)
1164 Записывает в bSkipNextUpdate значение false
1167 Вызывает check(!Args.bIsAsync || !EnumHasAnyFlags(MovieSceneSequence->GetFlags(), EMovieSceneSequenceFlags::BlockingEvaluation))
1169 Объявляет — FMovieSceneContext Context(InRange, PlayerStatus);
1170 Вызывает Context.SetHasJumped(Args.bHasJumped)
1172 Если (Runner)
1174   Вызывает Runner->QueueUpdate(Context, RootTemplateInstance.GetRootInstanceHandle())
1175   Если (!Args.bIsAsync)
1177     Вызывает Runner->Flush()
```

<a id="sym-230340"></a>

## UDaySequencePlayer::TearDown

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 1182 · function

```
void UDaySequencePlayer::TearDown()
```

AST · строки 1182–1187

```
1184 Вызывает RootTemplateInstance.TearDown()
1186 Записывает в Status значение EMovieScenePlayerStatus::Stopped
```

<a id="sym-230341"></a>

## UDaySequencePlayer::IsValid

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 1189 · function

```
bool UDaySequencePlayer::IsValid() const
```

Возвращает результат RootTemplateInstance.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1189–1192

```
1191 Возвращает RootTemplateInstance.IsValid()
```

<a id="sym-230342"></a>

## UDaySequencePlayer::HasDynamicWeighting

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 1194 · function

```
bool UDaySequencePlayer::HasDynamicWeighting() const
```

AST · строки 1194–1197

```
1196 Возвращает PlaybackSettings.bDynamicWeighting
```

<a id="sym-230343"></a>

## UDaySequencePlayer::PreEvaluation

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 1199 · function

```
void UDaySequencePlayer::PreEvaluation(const FMovieSceneContext & Context)
```

Передаёт управление RunPreEvaluationCallbacks без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1199–1202

```
1201 Вызывает RunPreEvaluationCallbacks()
```

<a id="sym-230344"></a>

## UDaySequencePlayer::PostEvaluation

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 1204 · function

```
void UDaySequencePlayer::PostEvaluation(const FMovieSceneContext & Context)
```

AST · строки 1204–1213

```
1206 Записывает в bHasEverEvaluated значение true
1208 Объявляет — FFrameTime CurrentTime = ConvertFrameTime(Context.GetTime(), Context.GetFrameRate(), PlayPosition.GetInputRate());
1209 Объявляет — FFrameTime PreviousTime = ConvertFrameTime(Context.GetPreviousTime(), Context.GetFrameRate(), PlayPosition.GetInputRate());
1210 Вызывает OnDaySequencePlayerUpdate.Broadcast(*this, CurrentTime, PreviousTime)
1212 Вызывает RunPostEvaluationCallbacks()
```

<a id="sym-230345"></a>

## UDaySequencePlayer::RunPreEvaluationCallbacks

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 1215 · function

```
void UDaySequencePlayer::RunPreEvaluationCallbacks()
```

AST · строки 1215–1222

```
1217 Перебор — for (const FOnEvaluationCallback& Callback : PreEvaluationCallbacks)
1219   Вызывает Callback.ExecuteIfBound()
1221 Вызывает PreEvaluationCallbacks.Reset()
```

<a id="sym-230346"></a>

## UDaySequencePlayer::RunPostEvaluationCallbacks

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 1224 · function

```
void UDaySequencePlayer::RunPostEvaluationCallbacks()
```

AST · строки 1224–1231

```
1226 Перебор — for (const FOnEvaluationCallback& Callback : PostEvaluationCallbacks)
1228   Вызывает Callback.ExecuteIfBound()
1230 Вызывает PostEvaluationCallbacks.Reset()
```

<a id="sym-230347"></a>

## UDaySequencePlayer::GetSequenceName

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 1233 · function

```
FString UDaySequencePlayer::GetSequenceName(bool bAddClientInfo) const
```

AST · строки 1233–1252

```
1235 Если (Sequence)
1237   Объявляет — FString SequenceName = Sequence->GetName();
1238   Если (bAddClientInfo)
1240     Объявляет — AActor* Actor = GetTypedOuter<AActor>();
1241     Если (Actor && Actor->GetWorld() && Actor->GetWorld()->GetNetMode() == NM_Client)
1243       Обновляет SequenceName операцией += с FString::Printf(TEXT(" (client %d)"), UE::GetPlayInEditorID() - 1)
1246   Возвращает SequenceName
1248 Иначе
1250   Возвращает LexToString(NAME_None)
```

<a id="sym-230348"></a>

## UDaySequencePlayer::SetPlaybackClient

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 1254 · function

```
void UDaySequencePlayer::SetPlaybackClient(TScriptInterface<IMovieScenePlaybackClient> InPlaybackClient)
```

Выполняет присваивание PlaybackClient из InPlaybackClient. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1254–1257

```
1256 Записывает в PlaybackClient значение InPlaybackClient
```

<a id="sym-230349"></a>

## UDaySequencePlayer::GetTimeController

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 1259 · function

```
TSharedPtr<FMovieSceneTimeController> UDaySequencePlayer::GetTimeController() const
```

AST · строки 1259–1262

```
1261 Возвращает TimeController
```

<a id="sym-230350"></a>

## UDaySequencePlayer::SetTimeController

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 1264 · function

```
void UDaySequencePlayer::SetTimeController(TSharedPtr<FMovieSceneTimeController> InTimeController)
```

AST · строки 1264–1271

```
1266 Вызывает SetTimeControllerDirectly(InTimeController)
1267 Если (TimeController.IsValid())
1269   Вызывает TimeController->Reset(GetCurrentTime())
```

<a id="sym-230351"></a>

## UDaySequencePlayer::SetTimeControllerDirectly

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 1273 · function

```
void UDaySequencePlayer::SetTimeControllerDirectly(TSharedPtr<FMovieSceneTimeController> InTimeController)
```

Выполняет присваивание TimeController из InTimeController. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1273–1276

```
1275 Записывает в TimeController значение InTimeController
```

<a id="sym-230352"></a>

## UDaySequencePlayer::SetIgnorePlaybackReplication

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 1278 · function

```
void UDaySequencePlayer::SetIgnorePlaybackReplication(bool bState)
```

Выполняет присваивание bIgnorePlaybackReplication из bState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1278–1281

```
1280 Записывает в bIgnorePlaybackReplication значение bState
```

<a id="sym-230353"></a>

## UDaySequencePlayer::GetBoundObjects

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 1283 · function

```
TArray<UObject * > UDaySequencePlayer::GetBoundObjects(FMovieSceneObjectBindingID ObjectBinding)
```

AST · строки 1283–1296

```
1285 Объявляет — TArray<UObject*> Objects;
1286 Объявляет — TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState = GetSharedPlaybackState();
1288 Перебор — for (TWeakObjectPtr<> WeakObject : ObjectBinding.ResolveBoundObjects(MovieSceneSequenceID::Root, SharedPlaybackState))
1290   Если (UObject* Object = WeakObject.Get())
1292     Вызывает Objects.Add(Object)
1295 Возвращает Objects
```

<a id="sym-230354"></a>

## UDaySequencePlayer::GetObjectBindings

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 1298 · function

```
TArray<FMovieSceneObjectBindingID> UDaySequencePlayer::GetObjectBindings(UObject * InObject)
```

AST с фрагментами · строки 1298–1305

```
1300 Объявляет — TArray<FMovieSceneObjectBindingID> Bindings;
1301 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS State.FilterObjectBindings(InObject, GetSharedPlaybackState(), &Bindings);
1303 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return Bindings;
```

<a id="sym-230355"></a>

## UDaySequencePlayer::RequestInvalidateBinding

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 1307 · function

```
void UDaySequencePlayer::RequestInvalidateBinding(FMovieSceneObjectBindingID ObjectBinding)
```

AST с фрагментами · строки 1307–1312

```
1309 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS State.Invalidate(ObjectBinding.GetGuid(), ObjectBinding.GetRelativeSequenceID());
1311 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-230356"></a>

## UDaySequencePlayer::GetPlaybackWorld

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 1314 · function

```
UWorld * UDaySequencePlayer::GetPlaybackWorld() const
```

AST · строки 1314–1318

```
1316 Объявляет — UObject* PlaybackContext = GetPlaybackContext();
1317 Возвращает PlaybackContext ? PlaybackContext->GetWorld() : nullptr
```

<a id="sym-230357"></a>

## UDaySequencePlayer::HasAuthority

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 1320 · function

```
bool UDaySequencePlayer::HasAuthority() const
```

AST · строки 1320–1324

```
1322 Объявляет — AActor* Actor = GetTypedOuter<AActor>();
1323 Возвращает Actor && Actor->HasAuthority() && IsValidChecked(this) && !IsUnreachable()
```

<a id="sym-230358"></a>

## UDaySequencePlayer::UpdateServerTimeSamples

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 1326 · function

```
FFrameTime UDaySequencePlayer::UpdateServerTimeSamples()
```

AST · строки 1326–1450

```
1330 Объявляет — const double CurrentWallClock = FPlatformTime::Seconds();
1331 Объявляет — const double Lifetime = CurrentWallClock - float(UE::DaySequence::GDaySequenceMaxSmoothedNetSyncSampleAge) / 1000.f;
1332 Объявляет — const float PlaybackMultiplier = PlaybackSettings.PlayRate;
1334 Объявляет — float TimeDilation = 1.0f;
1335 Если (const UWorld* World = GetPlaybackWorld())
1337   Если (AWorldSettings* WorldSettings = World->GetWorldSettings())
1339     Записывает в TimeDilation значение WorldSettings->GetEffectiveTimeDilation()
1345 Объявляет — const int32 FirstValidSample = Algo::LowerBoundBy(ServerTimeSamples, Lifetime, &FServerTimeSample::ReceivedTime);
1346 Если (FirstValidSample >= ServerTimeSamples.Num())
1349   Вызывает ServerTimeSamples.Reset()
1351 Иначе
1351   Если (FirstValidSample > 0)
1354     Вызывает ServerTimeSamples.RemoveAt(0, FirstValidSample)
1359 Объявляет — const int32 MaxNumSamples = UE::DaySequence::GDaySequenceMaxSmoothedNetSyncSampleCount;
1360 Если (ServerTimeSamples.Num() > MaxNumSamples)
1362   Объявляет — float Step = FMath::Max(ServerTimeSamples.Num() / float(MaxNumSamples), 1.f);
1364   Цикл — for (int Index = 1; Index < MaxNumSamples-1; ++Index)
1366     Объявляет — const int32 RemappedIndex = ServerTimeSamples.Num() - int(Step*Index) - 1;
1367     Записывает в ServerTimeSamples[Index] значение ServerTimeSamples[RemappedIndex]
1369   Записывает в ServerTimeSamples[MaxNumSamples-1] значение ServerTimeSamples.Last()
1370   Вызывает ServerTimeSamples.RemoveAt(MaxNumSamples, ServerTimeSamples.Num() - MaxNumSamples, EAllowShrinking::Yes)
1373 Объявляет — auto UpdateSamplesForChangedTimeDilation = [&]() { // Project all server time samples back based on the new play-rate and time dilation so future updates will be accurate if (LastEffectiveTimeDilation != TimeDilation) { for (FServerTimeSample& Sample : ServerTimeSamples) { const double ThisSample = Sample.ServerTime + (CurrentWallClock - Sample.ReceivedTime) * PlaybackMultiplier * LastEffectiveTimeDilation; Sample.ReceivedTime = CurrentWallClock - (ThisSample - Sample.ServerTime) / (PlaybackMultiplier * TimeDilation); } LastEffectiveTimeDilation = TimeDilation; } };
1387 Если (ServerTimeSamples.Num() < 10)
1390   Вызывает UpdateSamplesForChangedTimeDilation()
1391   Возвращает PlayPosition.GetCurrentPosition()
1395 Объявляет — double MeanTime = 0;
1396 Перебор — for (const FServerTimeSample& Sample : ServerTimeSamples)
1398   Объявляет — const double ThisSample = Sample.ServerTime + (CurrentWallClock - Sample.ReceivedTime) * PlaybackMultiplier * LastEffectiveTimeDilation;
1399   Обновляет MeanTime операцией += с ThisSample
1401 Записывает в MeanTime значение MeanTime / ServerTimeSamples.Num()
1404 Объявляет — double StandardDeviation = 0;
1405 Перебор — for (const FServerTimeSample& Sample : ServerTimeSamples)
1407   Объявляет — const double ThisSample = Sample.ServerTime + (CurrentWallClock - Sample.ReceivedTime) * PlaybackMultiplier * LastEffectiveTimeDilation;
1408   Обновляет StandardDeviation операцией += с FMath::Square(ThisSample - MeanTime)
1410 Записывает в StandardDeviation значение StandardDeviation / ServerTimeSamples.Num()
1411 Записывает в StandardDeviation значение FMath::Sqrt(StandardDeviation)
1413 Объявляет — const int32 OriginalNum = ServerTimeSamples.Num();
1416 Объявляет — double NewMeanTime = MeanTime;
1419 Объявляет — const double DeviationThreshold = ((UE::DaySequence::GDaySequenceSmoothedNetSyncDeviationThreshold * 0.001f) * PlayPosition.GetInputRate()).AsDecimal();
1420 Если (StandardDeviation > DeviationThreshold)
1423   Цикл — for (int32 SampleIndex = ServerTimeSamples.Num()-1; SampleIndex >= 0; --SampleIndex)
1425     Объявляет — const double ThisSample = ServerTimeSamples[SampleIndex].ServerTime + (CurrentWallClock - ServerTimeSamples[SampleIndex].ReceivedTime) * PlaybackMultiplier * LastEffectiveTimeDilation;
1426     Если (FMath::Abs(ThisSample - MeanTime) > StandardDeviation)
1428       Вызывает ServerTimeSamples.RemoveAt(SampleIndex, EAllowShrinking::No)
1430     Иначе
1432       Обновляет NewMeanTime операцией += с ThisSample
1435   Записывает в NewMeanTime значение NewMeanTime / ServerTimeSamples.Num()
1438 Вызывает UpdateSamplesForChangedTimeDilation()
1441 Если (ServerTimeSamples.Num() >= OriginalNum/2)
1443   Возвращает NewMeanTime * PlayPosition.GetInputRate()
1445 Иначе
1448   Возвращает PlayPosition.GetCurrentPosition()
```

<a id="sym-230359"></a>

## UDaySequencePlayer::UpdateServerTimeSamples::__anon0893a11e0302

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 1374 · function

```
UDaySequencePlayer::UpdateServerTimeSamples::__anon0893a11e0302()
```

Лямбда AST · строки 1374–1385

```
1373 Захват лямбды — [&]
1376 Если (LastEffectiveTimeDilation != TimeDilation)
1378   Перебор — for (FServerTimeSample& Sample : ServerTimeSamples)
1380     Объявляет — const double ThisSample = Sample.ServerTime + (CurrentWallClock - Sample.ReceivedTime) * PlaybackMultiplier * LastEffectiveTimeDilation;
1381     Записывает в Sample.ReceivedTime значение CurrentWallClock - (ThisSample - Sample.ServerTime) / (PlaybackMultiplier * TimeDilation)
1383   Записывает в LastEffectiveTimeDilation значение TimeDilation
```

<a id="sym-230360"></a>

## UDaySequencePlayer::AdvanceClientSerialNumberTo

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 1452 · function

```
void UDaySequencePlayer::AdvanceClientSerialNumberTo(int32 NewSerialNumber)
```

AST · строки 1452–1461

```
1454 Если (ensureAlwaysMsgf(!HasAuthority(), TEXT("Trying to advance the serial number on a server player!")))
1456   Если (ensureAlwaysMsgf(NewSerialNumber >= SerialNumber, TEXT("Advancing to an older serial number!")))
1458     Записывает в SerialNumber значение NewSerialNumber
```

<a id="sym-230361"></a>

## UDaySequencePlayer::RPC_ExplicitServerUpdateEvent_Implementation

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 1463 · function

```
void UDaySequencePlayer::RPC_ExplicitServerUpdateEvent_Implementation(EUpdatePositionMethod EventMethod,FFrameTime MarkerTime,int32 NewSerialNumber)
```

AST · строки 1463–1507

```
1468 Если (HasAuthority())
1471   Вызывает ensure(NewSerialNumber > SerialNumber)
1472   Записывает в SerialNumber значение NewSerialNumber
1473   Завершает вызов без значения
1476 Если (!Sequence || bIgnorePlaybackReplication)
1479   Завершает вызов без значения
1483 Вызывает ServerTimeSamples.Reset()
1485 Ветка препроцессора — #if !UE_DAY_SEQUENCE_PLAYER_DISABLE_EXPENSIVE_LOGS
1487   Если (UE_LOG_ACTIVE(LogDaySequence, Verbose))
1489     Объявляет — const FFrameTime CurrentTime = PlayPosition.GetCurrentPosition();
1490     Объявляет — const FString SequenceName = GetSequenceName(true);
1491     Вызывает UE_LOGF(LogDaySequence, Verbose, "Explicit update event for sequence %ls %ls @ %ls. Server has moved to %ls @ %ls.", *SequenceName, *UEnum::GetValueAsString(Status.GetValue()), *LexToString(CurrentTime), *UEnum::GetValueAsString(NetSyncProps.LastKnownStatus.GetValue()), *LexToString(MarkerTime))
1499 Вызывает AdvanceClientSerialNumberTo(NewSerialNumber)
1506 Вызывает SetPlaybackPosition(FDaySequencePlaybackParams(MarkerTime, EventMethod))
```

<a id="sym-230362"></a>

## UDaySequencePlayer::RPC_OnStopEvent_Implementation

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 1509 · function

```
void UDaySequencePlayer::RPC_OnStopEvent_Implementation(FFrameTime StoppedTime,int32 NewSerialNumber)
```

AST · строки 1509–1578

```
1514 Если (HasAuthority())
1517   Вызывает ensure(NewSerialNumber > SerialNumber)
1518   Записывает в SerialNumber значение NewSerialNumber
1519   Завершает вызов без значения
1522 Если (!Sequence || bIgnorePlaybackReplication)
1525   Завершает вызов без значения
1529 Вызывает ServerTimeSamples.Reset()
1531 Ветка препроцессора — #if !UE_DAY_SEQUENCE_PLAYER_DISABLE_EXPENSIVE_LOGS
1532   Если (UE_LOG_ACTIVE(LogDaySequencePlayerRepl, Verbose))
1534     Объявляет — const FFrameTime CurrentTime = PlayPosition.GetCurrentPosition();
1535     Объявляет — const FString SequenceName = GetSequenceName(true);
1536     Вызывает UE_LOGF(LogDaySequencePlayerRepl, Verbose, "Explicit Stop() event for sequence %ls %ls @ frame %d, subframe %f. Server has stopped at frame %d, subframe %f.", *SequenceName, *UEnum::GetValueAsString(Status.GetValue()), CurrentTime.FrameNumber.Value, CurrentTime.GetSubFrame(), StoppedTime.FrameNumber.Value, StoppedTime.GetSubFrame())
1544 Вызывает AdvanceClientSerialNumberTo(NewSerialNumber)
1546 Объявляет — EUpdatePositionMethod UpdatePositionMethod;
1547 Выбор ветви — switch (Status.GetValue())
1549   Ветка EMovieScenePlayerStatus::Playing
1550     Записывает в UpdatePositionMethod значение EUpdatePositionMethod::Play
1551     Выходит из ближайшего цикла или switch — break;
1552   Ветка EMovieScenePlayerStatus::Scrubbing
1553     Записывает в UpdatePositionMethod значение EUpdatePositionMethod::Scrub
1554     Выходит из ближайшего цикла или switch — break;
1555   Ветка default
1556     Записывает в UpdatePositionMethod значение EUpdatePositionMethod::Jump
1557     Выходит из ближайшего цикла или switch — break;
1563 Объявляет — const int32 LoopOffset = (NetSyncProps.LastKnownNumLoops - CurrentNumLoops);
1564 Объявляет — const FFrameTime LoopEndTime = GetLastValidTime();
1565 Цикл — for (int32 LoopIndex = 0; LoopIndex < LoopOffset; ++LoopIndex)
1567   Вызывает SetPlaybackPosition(FDaySequencePlaybackParams(LoopEndTime, UpdatePositionMethod))
1571 Если (PlayPosition.GetCurrentPosition() < StoppedTime)
1573   Вызывает UE_LOGF(LogDaySequencePlayerRepl, Verbose, "Catching up to explicit stop time %ls", *LexToString(StoppedTime))
1574   Вызывает SetPlaybackPosition(FDaySequencePlaybackParams(StoppedTime, UpdatePositionMethod))
1577 Вызывает StopInternal(StoppedTime)
```

<a id="sym-230363"></a>

## UDaySequencePlayer::RPC_OnFinishPlaybackEvent_Implementation

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 1580 · function

```
void UDaySequencePlayer::RPC_OnFinishPlaybackEvent_Implementation(FFrameTime StoppedTime,int32 NewSerialNumber)
```

AST · строки 1580–1603

```
1582 Если (HasAuthority())
1585   Вызывает ensure(NewSerialNumber > SerialNumber)
1586   Записывает в SerialNumber значение NewSerialNumber
1587   Завершает вызов без значения
1590 Если (!Sequence || bIgnorePlaybackReplication)
1593   Завершает вызов без значения
1596 Объявляет — const FString SequenceName = GetSequenceName(true);
1597 Вызывает UE_LOGF(LogDaySequence, Verbose, "Received RPC event to finish sequence %ls at frame %ls.", *SequenceName, *LexToString(StoppedTime))
1600 Вызывает AdvanceClientSerialNumberTo(NewSerialNumber)
1602 Вызывает FinishPlaybackInternal(StoppedTime)
```

<a id="sym-230364"></a>

## UDaySequencePlayer::RPC_OnPlayRateChanged_Implementation

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 1605 · function

```
void UDaySequencePlayer::RPC_OnPlayRateChanged_Implementation()
```

Передаёт управление ServerTimeSamples.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1605–1608

```
1607 Вызывает ServerTimeSamples.Reset()
```

<a id="sym-230365"></a>

## UDaySequencePlayer::PostNetReceive

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 1610 · function

```
void UDaySequencePlayer::PostNetReceive()
```

AST · строки 1610–1767

```
1615 Вызывает Super::PostNetReceive()
1617 Если (!ensure(!HasAuthority()) || !Sequence || bIgnorePlaybackReplication)
1620   Завершает вызов без значения
1627 Если (NetSyncProps.LastKnownSerialNumber < SerialNumber)
1629   Ветка препроцессора — #if !UE_DAY_SEQUENCE_PLAYER_DISABLE_EXPENSIVE_LOGS
1630     Объявляет — const FFrameTime CurrentTime = PlayPosition.GetCurrentPosition();
1631     Объявляет — const FString SequenceName = GetSequenceName(true);
1632     Вызывает UE_LOGF(LogDaySequencePlayerRepl, Verbose, "Ignoring network update with old serial (%d < %d) for sequence %ls %ls @ %ls. Server was %ls @ %ls.", NetSyncProps.LastKnownSerialNumber, SerialNumber, *SequenceName, *UEnum::GetValueAsString(Status.GetValue()), *LexToString(CurrentTime), *UEnum::GetValueAsString(NetSyncProps.LastKnownStatus.GetValue()), *LexToString(NetSyncProps.LastKnownPosition))
1638   Завершает вызов без значения
1641 Объявляет — const bool bHasStartedPlaying = NetSyncProps.LastKnownStatus == EMovieScenePlayerStatus::Playing && Status != EMovieScenePlayerStatus::Playing;
1642 Объявляет — const bool bHasChangedStatus = NetSyncProps.LastKnownStatus != Status;
1643 Объявляет — const bool bHasChangedTime = NetSyncProps.LastKnownPosition != PlayPosition.GetCurrentPosition();
1648 Объявляет — const float PlayRate = PlaybackSettings.PlayRate;
1650 Объявляет — float TimeDilation = 1.0f;
1651 Если (const UWorld* World = GetPlaybackWorld())
1653   Если (AWorldSettings* WorldSettings = World->GetWorldSettings())
1655     Записывает в TimeDilation значение WorldSettings->GetEffectiveTimeDilation()
1659 Объявляет — const float PingMs = GetPing();
1660 Объявляет — const FFrameTime PingLag = (PingMs/1000.f) * PlayPosition.GetInputRate() * PlayRate * TimeDilation;
1664 Объявляет — const FFrameTime LagThreshold = (UE::DaySequence::GDaySequenceNetSyncThresholdMS * 0.001f) * PlayPosition.GetInputRate() * PlayRate * TimeDilation;
1666 Если (!bHasChangedStatus && !bHasChangedTime)
1669   Завершает вызов без значения
1672 Если (Observer && !Observer->CanObserveSequence())
1675   Ветка препроцессора — #if !UE_DAY_SEQUENCE_PLAYER_DISABLE_EXPENSIVE_LOGS
1676     Если (UE_LOG_ACTIVE(LogDaySequencePlayerRepl, Verbose))
1678       Объявляет — const FFrameTime CurrentTime = PlayPosition.GetCurrentPosition();
1679       Объявляет — const FString SequenceName = GetSequenceName(true);
1680       Вызывает UE_LOGF(LogDaySequencePlayerRepl, Verbose, "Ignoring network update for unobservable sequence %ls %ls @ %ls. Server is %ls @ %ls.", *SequenceName, *UEnum::GetValueAsString(Status.GetValue()), *LexToString(CurrentTime), *UEnum::GetValueAsString(NetSyncProps.LastKnownStatus.GetValue()), *LexToString(NetSyncProps.LastKnownPosition))
1686   Завершает вызов без значения
1689 Ветка препроцессора — #if !UE_DAY_SEQUENCE_PLAYER_DISABLE_EXPENSIVE_LOGS
1690   Если (UE_LOG_ACTIVE(LogDaySequencePlayerRepl, VeryVerbose))
1692     Объявляет — const FFrameTime CurrentTime = PlayPosition.GetCurrentPosition();
1693     Объявляет — const FString SequenceName = GetSequenceName(true);
1694     Вызывает UE_LOGF(LogDaySequencePlayerRepl, VeryVerbose, "Network sync for sequence %ls %ls @ %ls. Server is %ls @ %ls.", *SequenceName, *UEnum::GetValueAsString(Status.GetValue()), *LexToString(CurrentTime), *UEnum::GetValueAsString(NetSyncProps.LastKnownStatus.GetValue()), *LexToString(NetSyncProps.LastKnownPosition))
1702 Если (bHasStartedPlaying)
1705   Вызывает ServerTimeSamples.Reset()
1708   Вызывает PlayInternal()
1710   Объявляет — const FFrameTime LagDisparity = FMath::Abs(PlayPosition.GetCurrentPosition() - (NetSyncProps.LastKnownPosition + PingLag));
1711   Если (LagDisparity > LagThreshold)
1714     Вызывает SetPlaybackPosition(FDaySequencePlaybackParams(NetSyncProps.LastKnownPosition + PingLag,EUpdatePositionMethod::Play))
1717 Иначе
1719   Если (bHasChangedTime)
1723     Записывает в bIsAsyncUpdate значение true
1726     Если (Status == EMovieScenePlayerStatus::Playing)
1728       Если (bHasChangedStatus)
1731         Вызывает SetPlaybackPosition(FDaySequencePlaybackParams(NetSyncProps.LastKnownPosition + PingLag,EUpdatePositionMethod::Play))
1733       Иначе
1737         Записывает в bUpdateNetSync значение true
1740     Иначе
1740       Если (Status == EMovieScenePlayerStatus::Scrubbing)
1743         Вызывает SetPlaybackPosition(FDaySequencePlaybackParams(NetSyncProps.LastKnownPosition,EUpdatePositionMethod::Scrub))
1745       Иначе
1745         Если (Status == EMovieScenePlayerStatus::Stopped)
1748           Вызывает UE::DaySequence::UpdatePlayPosition(PlayPosition, NetSyncProps.LastKnownPosition,EUpdatePositionMethod::Jump)
1749           Вызывает TimeController->Reset(GetCurrentTime())
1752     Записывает в bIsAsyncUpdate значение false
1755   Если (bHasChangedStatus)
1757     Вызывает ServerTimeSamples.Reset()
1759     Выбор ветви — switch (NetSyncProps.LastKnownStatus)
1761       Ветка EMovieScenePlayerStatus::Paused
1761         Вызывает Pause()
1761         Выходит из ближайшего цикла или switch — break;
1762       Ветка EMovieScenePlayerStatus::Playing
1762         Вызывает Play()
1762         Выходит из ближайшего цикла или switch — break;
1763       Ветка EMovieScenePlayerStatus::Scrubbing
1763         Вызывает Scrub()
1763         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-230366"></a>

## UDaySequencePlayer::UpdateNetworkSync

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 1769 · function

```
void UDaySequencePlayer::UpdateNetworkSync()
```

AST · строки 1769–1876

```
1771 Объявляет — using namespace UE::MovieScene;
1773 Если (!bUpdateNetSync)
1775   Завершает вызов без значения
1777 Записывает в bUpdateNetSync значение false
1780 Если (Status == EMovieScenePlayerStatus::Playing)
1782   Объявляет — const float PingMs = GetPing();
1787   Объявляет — const float PlayRate = PlaybackSettings.PlayRate;
1789   Объявляет — float TimeDilation = 1.0f;
1790   Если (const UWorld* World = GetPlaybackWorld())
1792     Если (AWorldSettings* WorldSettings = World->GetWorldSettings())
1794       Записывает в TimeDilation значение WorldSettings->GetEffectiveTimeDilation()
1798   Объявляет — const FFrameTime PingLag = (PingMs/1000.f) * PlayPosition.GetInputRate() * PlayRate * TimeDilation;
1799   Объявляет — const FFrameTime LagThreshold = (UE::DaySequence::GDaySequenceNetSyncThresholdMS * 0.001f) * PlayPosition.GetInputRate() * PlayRate * TimeDilation;
1811   Объявляет — const int32 LoopOffset = (NetSyncProps.LastKnownNumLoops - CurrentNumLoops);
1812   Объявляет — const FFrameTime OffsetServerTime = (NetSyncProps.LastKnownPosition + PingLag) + GetFrameDuration() * LoopOffset;
1814   Если (LoopOffset != 0)
1817     Вызывает ServerTimeSamples.Reset()
1820   Объявляет — const bool bUseSmoothing = UE::DaySequence::GDaySequenceMaxSmoothedNetSyncSampleAge != 0;
1821   Если (bUseSmoothing)
1823     Вызывает ServerTimeSamples.Add(FServerTimeSample{ OffsetServerTime / PlayPosition.GetInputRate(), FPlatformTime::Seconds() })
1826   Объявляет — const FFrameTime SmoothedServerTime = bUseSmoothing ? UpdateServerTimeSamples() : OffsetServerTime;
1827   Объявляет — const FFrameTime Difference = FMath::Abs(PlayPosition.GetCurrentPosition() - SmoothedServerTime);
1833   Если (Difference > LagThreshold + PingLag)
1835     Ветка препроцессора — #if !UE_DAY_SEQUENCE_PLAYER_DISABLE_EXPENSIVE_LOGS
1836       Если (UE_LOG_ACTIVE(LogDaySequencePlayerRepl, Log))
1838         Объявляет — const FFrameTime CurrentTime = PlayPosition.GetCurrentPosition();
1839         Объявляет — const FString SequenceName = GetSequenceName(true);
1840         Вызывает UE_LOGF(LogDaySequencePlayerRepl, Log, "Correcting de-synced play position for sequence %ls %ls @ %ls. Server is %ls @ %ls, (smoothed: %ls). Client ping is %.2fms.", *SequenceName, *UEnum::GetValueAsString(Status.GetValue()), *LexToString(CurrentTime), *UEnum::GetValueAsString(NetSyncProps.LastKnownStatus.GetValue()), *LexToString(NetSyncProps.LastKnownPosition), *LexToString(SmoothedServerTime), PingMs)
1848     Объявляет — const FFrameTime LastPosition = FFrameRate::TransformTime( PlayPosition.GetCurrentPosition(), PlayPosition.GetInputRate(), PlayPosition.GetOutputRate());
1853     Если (SmoothedServerTime > PlayPosition.GetCurrentPosition())
1855       Объявляет — FDaySequencePlaybackParams Params(SmoothedServerTime,EUpdatePositionMethod::Play);
1858       Записывает в Params.bHasJumped значение true
1859       Вызывает SetPlaybackPosition(Params)
1861     Иначе
1863       Вызывает SetPlaybackPosition(FDaySequencePlaybackParams(SmoothedServerTime,EUpdatePositionMethod::Jump))
1867     Записывает в bSkipNextUpdate значение true
1871     Объявляет — TSharedRef<FSharedPlaybackState> SharedPlaybackState = GetSharedPlaybackState();
1872     Объявляет — FEventTriggerControlPlaybackCapability& TriggerControlCapability = SharedPlaybackState->SetOrAddCapability<FEventTriggerControlPlaybackCapability>();
1873     Записывает в TriggerControlCapability.DisableEventTriggersUntilTime значение LastPosition
```

<a id="sym-230367"></a>

## UDaySequencePlayer::GetPing

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 1878 · function

```
float UDaySequencePlayer::GetPing() const
```

AST · строки 1878–1890

```
1880 Объявляет — float PingMs = 0.0f;
1881 Если (const UWorld* PlayWorld = GetPlaybackWorld())
1883   Объявляет — const UNetDriver* NetDriver = PlayWorld->GetNetDriver();
1884   Если (NetDriver && NetDriver->ServerConnection && NetDriver->ServerConnection->PlayerController && NetDriver->ServerConnection->PlayerController->PlayerState)
1886     Записывает в PingMs значение NetDriver->ServerConnection->PlayerController->PlayerState->ExactPing
1889 Возвращает PingMs
```

<a id="sym-230368"></a>

## UDaySequencePlayer::BeginDestroy

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 1892 · function

```
void UDaySequencePlayer::BeginDestroy()
```

AST · строки 1892–1899

```
1894 Вызывает RootTemplateInstance.TearDown()
1896 Вызывает TearDown()
1898 Вызывает Super::BeginDestroy()
```

<a id="sym-230369"></a>

## UDaySequencePlayer::GetFunctionCallspace

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 1901 · function

```
int32 UDaySequencePlayer::GetFunctionCallspace(UFunction * Function,FFrame * Stack)
```

AST · строки 1901–1911

```
1903 Если (HasAnyFlags(RF_ClassDefaultObject))
1906   Возвращает GEngine->GetGlobalFunctionCallspace(Function, this, Stack)
1909 Вызывает check(GetOuter())
1910 Возвращает GetOuter()->GetFunctionCallspace(Function, Stack)
```

<a id="sym-230370"></a>

## UDaySequencePlayer::CallRemoteFunction

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 1913 · function

```
bool UDaySequencePlayer::CallRemoteFunction(UFunction * Function,void * Parameters,FOutParmRec * OutParms,FFrame * Stack)
```

AST · строки 1913–1926

```
1915 Вызывает check(!HasAnyFlags(RF_ClassDefaultObject))
1917 Объявляет — AActor* Actor = GetTypedOuter<AActor>();
1918 Объявляет — UNetDriver* NetDriver = Actor ? Actor->GetNetDriver() : nullptr;
1919 Если (NetDriver)
1921   Вызывает NetDriver->ProcessRemoteFunction(Actor, Function, Parameters, OutParms, Stack, this)
1922   Возвращает true
1925 Возвращает false
```

<a id="sym-230371"></a>

## UDaySequencePlayer::RegisterReplicationFragments

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 1928 · function

```
void UDaySequencePlayer::RegisterReplicationFragments(UE::Net::FFragmentRegistrationContext & Context,UE::Net::EFragmentRegistrationFlags RegistrationFlags)
```

Передаёт управление UE::Net::FReplicationFragmentUtil::CreateAndRegisterFragmentsForObject с аргументами this, Context, RegistrationFlags. Сам вызов записан как отдельная инструкция.

AST · строки 1928–1931

```
1930 Вызывает UE::Net::FReplicationFragmentUtil::CreateAndRegisterFragmentsForObject(this, Context, RegistrationFlags)
```

<a id="sym-230372"></a>

## UDaySequencePlayer::NeedsQueueLatentAction

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 1933 · function

```
bool UDaySequencePlayer::NeedsQueueLatentAction() const
```

Возвращает результат IsEvaluating без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1933–1936

```
1935 Возвращает IsEvaluating()
```

<a id="sym-230373"></a>

## UDaySequencePlayer::QueueLatentAction

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 1938 · function

```
void UDaySequencePlayer::QueueLatentAction(FMovieSceneSequenceLatentActionDelegate Delegate)
```

AST · строки 1938–1949

```
1940 Если (!Sequence)
1942   Завершает вызов без значения
1945 Если (ensure(Runner))
1947   Вызывает LatentActionManager.AddLatentAction(Delegate)
```

<a id="sym-230374"></a>

## UDaySequencePlayer::RunLatentActions

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 1951 · function

```
void UDaySequencePlayer::RunLatentActions()
```

AST · строки 1951–1966

```
1953 Если (!Sequence || NeedsQueueLatentAction() || LatentActionManager.IsEmpty())
1955   Завершает вызов без значения
1958 Если (ensure(Runner))
1960   Вызывает LatentActionManager.RunLatentActions([this] { SCOPE_CYCLE_COUNTER(DaySequenceEval_LatentActionFlush); this->Runner->Flush(); })
```

<a id="sym-230375"></a>

## UDaySequencePlayer::RunLatentActions::__anon0893a11e0402

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 1961 · function

```
UDaySequencePlayer::RunLatentActions::__anon0893a11e0402
```

Лямбда AST · строки 1961–1964

```
1960 Захват лямбды — [this]
1962 Вызывает SCOPE_CYCLE_COUNTER(DaySequenceEval_LatentActionFlush)
1963 Вызывает this->Runner->Flush()
```

<a id="sym-230376"></a>

## UDaySequencePlayer::SetWeight

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 1968 · function

```
void UDaySequencePlayer::SetWeight(double InWeight)
```

Передаёт управление SetWeight с аргументами InWeight, MovieSceneSequenceID::Root. Сам вызов записан как отдельная инструкция.

AST · строки 1968–1971

```
1970 Вызывает SetWeight(InWeight, MovieSceneSequenceID::Root)
```

<a id="sym-230377"></a>

## UDaySequencePlayer::SetWeight

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 1973 · function

```
void UDaySequencePlayer::SetWeight(double InWeight,FMovieSceneSequenceID SequenceID)
```

AST · строки 1973–1990

```
1975 Если (Linker)
1977   Если (!SequenceWeights)
1979     Записывает в SequenceWeights значение MakeUnique<UE::MovieScene::FSequenceWeights>(Linker, RootTemplateInstance.GetRootInstanceHandle())
1981     Если (!PlaybackSettings.bDynamicWeighting && Sequence)
1983       Объявляет — FText Text = NSLOCTEXT("UDaySequencePlayer", "SetWeightWarning", "Attempting to set a weight on sequence {0} with PlaybackSettings.bDynamicWeighting disabled. This may lead to undesireable blending artifacts or broken in/out blends.");
1984       Вызывает FFrame::KismetExecutionMessage(*FText::Format(Text, FText::FromString(Sequence->GetName())).ToString(), ELogVerbosity::Warning)
1988   Вызывает SequenceWeights->SetWeight(SequenceID, InWeight)
```

<a id="sym-230378"></a>

## UDaySequencePlayer::RemoveWeight

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 1992 · function

```
void UDaySequencePlayer::RemoveWeight()
```

Передаёт управление RemoveWeight с аргументами MovieSceneSequenceID::Root. Сам вызов записан как отдельная инструкция.

AST · строки 1992–1995

```
1994 Вызывает RemoveWeight(MovieSceneSequenceID::Root)
```

<a id="sym-230379"></a>

## UDaySequencePlayer::RemoveWeight

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 1997 · function

```
void UDaySequencePlayer::RemoveWeight(FMovieSceneSequenceID SequenceID)
```

AST · строки 1997–2003

```
1999 Если (Linker && SequenceWeights)
2001   Вызывает SequenceWeights->RemoveWeight(SequenceID)
```

<a id="sym-230380"></a>

## UDaySequencePlayer::Initialize

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 2005 · function

```
void UDaySequencePlayer::Initialize(UDaySequence * InDaySequence,ADaySequenceActor * Owner,const FMovieSceneSequencePlaybackSettings & Settings)
```

AST · строки 2005–2011

```
2007 Записывает в WeakOwner значение Owner
2009 Записывает в SpawnRegister значение MakeShareable(new FDaySequenceSpawnRegister)
2010 Вызывает Initialize(InDaySequence, Settings)
```

<a id="sym-230381"></a>

## UDaySequencePlayer::Tick

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 2013 · function

```
void UDaySequencePlayer::Tick(float DeltaSeconds)
```

AST · строки 2013–2123

```
2017 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(MovieSceneEval)
2018 Вызывает SCOPE_CYCLE_COUNTER(DaySequenceEval_Tick)
2020 Объявляет — const UWorld* World = GetWorld();
2022 Если (!::IsValid(World) || (World->IsPaused() && !bUpdateWhenPaused))
2024   Завершает вызов без значения
2027 Объявляет — const float CurrentUnpausedTimeSeconds = World->GetUnpausedTimeSeconds();
2028 Объявляет — const float CurrentTimeSeconds = World->GetTimeSeconds();
2030 Объявляет — float UnpausedDeltaTime = DeltaSeconds;
2031 Объявляет — float DeltaTime = DeltaSeconds;
2033 Объявляет — bool bNeedsUpdating = LastUnpausedTimeSeconds < 0.f;
2034 Объявляет — bool bLinkerIsOutstanding = false;
2036 Объявляет — const bool bUseOverrideUpdateInterval = OverrideUpdateIntervalRequesterCount > 0 && UE::DaySequence::GDaySequenceUpdateIntervalOverrideEnabled == 1;
2037 Объявляет — const float EffectiveUpdateInterval = bUseOverrideUpdateInterval ? UE::DaySequence::GDaySequenceUpdateIntervalOverride : DesiredUpdateInterval;
2041 Если (Runner->IsCurrentlyEvaluating() || IsEvaluating())
2043   Записывает в bLinkerIsOutstanding значение true
2050 Если (!bLinkerIsOutstanding || bUseOverrideUpdateInterval)
2052   Если (LastUnpausedTimeSeconds >= 0.f)
2054     Записывает в UnpausedDeltaTime значение CurrentUnpausedTimeSeconds - LastUnpausedTimeSeconds
2055     Записывает в DeltaTime значение CurrentTimeSeconds - LastTimeSeconds
2059     Записывает в bNeedsUpdating значение UnpausedDeltaTime < EffectiveUpdateInterval ? false : true
2062   Если (bNeedsUpdating)
2066     Записывает в LastUnpausedTimeSeconds значение CurrentUnpausedTimeSeconds
2067     Записывает в LastTimeSeconds значение CurrentTimeSeconds
2072 Если (!bNeedsUpdating && !bLinkerIsOutstanding)
2077   Вызывает RunLatentActions()
2079   Завершает вызов без значения
2086 Если (bNeedsUpdating)
2090   Если (bLinkerIsOutstanding)
2093     Вызывает SCOPE_CYCLE_COUNTER(DaySequenceEval_SynchronousFlush)
2094     Вызывает Runner->Flush()
2101   Вызывает RunLatentActions()
2105   Вызывает SCOPE_CYCLE_COUNTER(DaySequenceEval_QueueEvaluation)
2106   Вызывает UpdateAsync(bUpdateWhenPaused ? UnpausedDeltaTime : DeltaTime)
2110   Если (Runner->HasQueuedUpdates())
2113     Вызывает SCOPE_CYCLE_COUNTER(DaySequenceEval_BeginEvaluation)
2114     Вызывает Runner->Flush(FMath::IsNearlyZero(EffectiveUpdateInterval) ? 0.f : DesiredBudgetMs)
2117 Иначе
2117   Если (bLinkerIsOutstanding)
2120     Вызывает SCOPE_CYCLE_COUNTER(DaySequenceEval_ContinueEvaluation)
2121     Вызывает Runner->Flush(FMath::IsNearlyZero(EffectiveUpdateInterval) ? 0.f : DesiredBudgetMs)
```

<a id="sym-230382"></a>

## UDaySequencePlayer::GetPlaybackContext

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 2125 · function

```
UObject * UDaySequencePlayer::GetPlaybackContext() const
```

Возвращает результат WeakOwner.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2125–2128

```
2127 Возвращает WeakOwner.Get()
```

<a id="sym-230383"></a>

## UDaySequencePlayer::RewindForReplay

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.cpp, строка 2130 · function

```
void UDaySequencePlayer::RewindForReplay()
```

AST · строки 2130–2141

```
2135 Вызывает Stop()
2137 Записывает в NetSyncProps.LastKnownPosition значение FFrameTime(0)
2138 Записывает в NetSyncProps.LastKnownStatus значение EMovieScenePlayerStatus::Stopped
2139 Записывает в NetSyncProps.LastKnownNumLoops значение 0
2140 Записывает в NetSyncProps.LastKnownSerialNumber значение 0
```

<a id="sym-230384"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 33 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnDaySequencePlayerEvent)
```

Явное объявление · строки 33–33

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDaySequencePlayerEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-230385"></a>

## DECLARE_DELEGATE

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 34 · prototype

```
DECLARE_DELEGATE(FOnDaySequencePlayerNativeEvent)
```

Явное объявление · строки 34–34

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDaySequencePlayerNativeEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-230386"></a>

## FDaySequencePlaybackParams::FDaySequencePlaybackParams

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 41 · function

```
FDaySequencePlaybackParams::FDaySequencePlaybackParams()
```

AST · строки 41–44

```
42 Инициализирует — : UpdateMethod(EUpdatePositionMethod::Play) , bHasJumped(false)
44 Пустое тело функции.
```

<a id="sym-230387"></a>

## FDaySequencePlaybackParams::FDaySequencePlaybackParams

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 46 · function

```
FDaySequencePlaybackParams::FDaySequencePlaybackParams(FFrameTime InFrame,EUpdatePositionMethod InUpdateMethod)
```

AST · строки 46–50

```
47 Инициализирует — : Frame(InFrame) , UpdateMethod(InUpdateMethod) , bHasJumped(false)
50 Пустое тело функции.
```

<a id="sym-230388"></a>

## FDaySequencePlaybackParams::GetPlaybackPosition

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 53 · prototype

```
FFrameTime FDaySequencePlaybackParams::GetPlaybackPosition(UDaySequencePlayer * Player) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230293)

Комментарий исходника

```
Get the playback position using the player's tick resolution and display rate
```

<a id="sym-230389"></a>

## UDaySequencePlayer::UDaySequencePlayer

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 79 · prototype

```
UE_API UDaySequencePlayer::UDaySequencePlayer(const FObjectInitializer &)
```

[Разбор связанной реализации](symbols-0231.md#sym-230294)

<a id="sym-230390"></a>

## UDaySequencePlayer::~UDaySequencePlayer

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 80 · prototype

```
UE_API UDaySequencePlayer::~UDaySequencePlayer()
```

[Разбор связанной реализации](symbols-0231.md#sym-230295)

<a id="sym-230391"></a>

## UDaySequencePlayer::Play

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 88 · prototype

```
UE_API void UDaySequencePlayer::Play()
```

[Разбор связанной реализации](symbols-0231.md#sym-230301)

Комментарий исходника

```
Start playback forwards from the current time cursor position, using the current play rate.
```

<a id="sym-230392"></a>

## UDaySequencePlayer::PlayLooping

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 95 · prototype

```
UE_API void UDaySequencePlayer::PlayLooping(int32 NumLoops=-1)
```

[Разбор связанной реализации](symbols-0231.md#sym-230302)

Комментарий исходника

```
Start playback from the current time cursor position, looping the specified number of times.
@param NumLoops - The number of loops to play. -1 indicates infinite looping.
```

<a id="sym-230393"></a>

## UDaySequencePlayer::Pause

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 98 · prototype

```
UE_API void UDaySequencePlayer::Pause()
```

[Разбор связанной реализации](symbols-0231.md#sym-230304)

Комментарий исходника

```
Pause playback.
```

<a id="sym-230394"></a>

## UDaySequencePlayer::Scrub

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 102 · prototype

```
UE_API void UDaySequencePlayer::Scrub()
```

[Разбор связанной реализации](symbols-0231.md#sym-230306)

Комментарий исходника

```
Scrub playback.
```

<a id="sym-230395"></a>

## UDaySequencePlayer::Stop

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 106 · prototype

```
UE_API void UDaySequencePlayer::Stop()
```

[Разбор связанной реализации](symbols-0231.md#sym-230307)

Комментарий исходника

```
Stop playback and move the cursor to the end (or start, for reversed playback) of the sequence.
```

<a id="sym-230396"></a>

## UDaySequencePlayer::StopAtCurrentTime

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 110 · prototype

```
UE_API void UDaySequencePlayer::StopAtCurrentTime()
```

[Разбор связанной реализации](symbols-0231.md#sym-230308)

Комментарий исходника

```
Stop playback without moving the cursor.
```

<a id="sym-230397"></a>

## UDaySequencePlayer::GoToEndAndStop

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 114 · prototype

```
UE_API void UDaySequencePlayer::GoToEndAndStop()
```

[Разбор связанной реализации](symbols-0231.md#sym-230312)

Комментарий исходника

```
Go to end and stop.
```

<a id="sym-230398"></a>

## UDaySequencePlayer::GetOverrideUpdateIntervalHandle

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 116 · prototype

```
UE_API TSharedPtr<UE::DaySequence::FOverrideUpdateIntervalHandle> UDaySequencePlayer::GetOverrideUpdateIntervalHandle()
```

[Разбор связанной реализации](symbols-0231.md#sym-230313)

<a id="sym-230399"></a>

## UDaySequencePlayer::HasEverEvaluated

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 120 · prototype

```
UE_API bool UDaySequencePlayer::HasEverEvaluated() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230314)

<a id="sym-230400"></a>

## UDaySequencePlayer::GetCurrentTime

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 126 · prototype

```
UE_API FQualifiedFrameTime UDaySequencePlayer::GetCurrentTime() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230315)

Комментарий исходника

```
Get the current playback position
@return The current playback position
```

<a id="sym-230401"></a>

## UDaySequencePlayer::GetDuration

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 131 · prototype

```
UE_API FQualifiedFrameTime UDaySequencePlayer::GetDuration() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230316)

Комментарий исходника

```
Get the total duration of the sequence
```

<a id="sym-230402"></a>

## UDaySequencePlayer::GetCurrentNumLoops

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 137 · function

```
UE_API int32 UDaySequencePlayer::GetCurrentNumLoops() const
```

AST · строки 137–137

```
137 Возвращает CurrentNumLoops
```

<a id="sym-230403"></a>

## UDaySequencePlayer::GetFrameDuration

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 143 · prototype

```
UE_API int32 UDaySequencePlayer::GetFrameDuration() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230317)

Комментарий исходника

```
Get this sequence's duration in frames
```

<a id="sym-230404"></a>

## UDaySequencePlayer::GetFrameRate

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 149 · function

```
FFrameRate UDaySequencePlayer::GetFrameRate() const
```

Возвращает результат PlayPosition.GetInputRate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–149

```
149 Возвращает PlayPosition.GetInputRate()
```

<a id="sym-230405"></a>

## UDaySequencePlayer::SetFrameRate

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 155 · prototype

```
UE_API void UDaySequencePlayer::SetFrameRate(FFrameRate FrameRate)
```

[Разбор связанной реализации](symbols-0231.md#sym-230318)

Комментарий исходника

```
Set the frame-rate that this player should play with, making all frame numbers in the specified time-space
```

<a id="sym-230406"></a>

## UDaySequencePlayer::GetStartTime

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 161 · function

```
FQualifiedFrameTime UDaySequencePlayer::GetStartTime() const
```

AST · строки 161–161

```
161 Возвращает FQualifiedFrameTime(StartTime, PlayPosition.GetInputRate())
```

<a id="sym-230407"></a>

## UDaySequencePlayer::GetEndTime

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 167 · function

```
FQualifiedFrameTime UDaySequencePlayer::GetEndTime() const
```

AST · строки 167–167

```
167 Возвращает FQualifiedFrameTime(StartTime + DurationFrames, PlayPosition.GetInputRate())
```

<a id="sym-230408"></a>

## UDaySequencePlayer::SetWeight

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 177 · prototype

```
UE_API void UDaySequencePlayer::SetWeight(double InWeight)
```

[Разбор связанной реализации](symbols-0231.md#sym-230376)

Комментарий исходника

```
Set a manual weight to be multiplied with all blendable elements within this sequence
@note: It is recommended that a weight between 0 and 1 is supplied, though this is not enforced
@note: It is recommended that either FMovieSceneSequencePlaybackSettings::DynamicWeighting should be true for this player or the asset it's playing back should be set to enable dynamic weight to avoid undesirable behavior

@param InWeight    The weight to suuply to all elements in this sequence
```

<a id="sym-230409"></a>

## UDaySequencePlayer::RemoveWeight

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 183 · prototype

```
UE_API void UDaySequencePlayer::RemoveWeight()
```

[Разбор связанной реализации](symbols-0231.md#sym-230378)

Комментарий исходника

```
Removes a previously assigned weight
```

<a id="sym-230410"></a>

## UDaySequencePlayer::SetWeight

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 192 · prototype

```
UE_API void UDaySequencePlayer::SetWeight(double InWeight,FMovieSceneSequenceID SequenceID)
```

[Разбор связанной реализации](symbols-0231.md#sym-230377)

Комментарий исходника

```
Set a manual weight to be multiplied with all blendable elements within the specified sequence
@note: It is recommended that a weight between 0 and 1 is supplied, though this is not enforced
@note: It is recommended that either FMovieSceneSequencePlaybackSettings::DynamicWeighting should be true for this player or the asset it's playing back should be set to enable dynamic weight to avoid undesirable behavior

@param InWeight    The weight to suuply to all elements in this sequence
```

<a id="sym-230411"></a>

## UDaySequencePlayer::RemoveWeight

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 197 · prototype

```
UE_API void UDaySequencePlayer::RemoveWeight(FMovieSceneSequenceID SequenceID)
```

[Разбор связанной реализации](symbols-0231.md#sym-230379)

Комментарий исходника

```
Removes a previously assigned weight
```

<a id="sym-230412"></a>

## UDaySequencePlayer::SetFrameRange

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 208 · prototype

```
UE_API void UDaySequencePlayer::SetFrameRange(int32 StartFrame,int32 Duration,float SubFrames=0.f)
```

[Разбор связанной реализации](symbols-0231.md#sym-230319)

Комментарий исходника

```
Set the valid play range for this sequence, determined by a starting frame number (in this sequence player's plaback frame), and a number of frames duration

@param StartFrame      The frame number to start playing back the sequence
@param Duration        The number of frames to play
```

<a id="sym-230413"></a>

## UDaySequencePlayer::SetPlaybackPosition

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 218 · prototype

```
UE_API void UDaySequencePlayer::SetPlaybackPosition(FDaySequencePlaybackParams PlaybackParams)
```

[Разбор связанной реализации](symbols-0231.md#sym-230320)

Комментарий исходника

```
Set the current time of the player by evaluating from the current time to the specified time, as if the sequence is playing. 
Triggers events that lie within the evaluated range. Does not alter the persistent playback status of the player (IsPlaying).

@param PlaybackParams The position settings (ie. the position to set playback to)
```

<a id="sym-230414"></a>

## UDaySequencePlayer::SetCompletionModeOverride

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 222 · prototype

```
UE_API void UDaySequencePlayer::SetCompletionModeOverride(EMovieSceneCompletionModeOverride CompletionModeOverride)
```

[Разбор связанной реализации](symbols-0231.md#sym-230321)

Комментарий исходника

```
Set the state of the completion mode override. Note, setting the state to force restore state will only take effect if the sequence hasn't started playing
```

<a id="sym-230415"></a>

## UDaySequencePlayer::GetCompletionModeOverride

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 226 · prototype

```
UE_API EMovieSceneCompletionModeOverride UDaySequencePlayer::GetCompletionModeOverride() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230322)

Комментарий исходника

```
Get the state of the completion mode override
```

<a id="sym-230416"></a>

## UDaySequencePlayer::IsPlaying

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 232 · prototype

```
UE_API bool UDaySequencePlayer::IsPlaying() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230323)

Комментарий исходника

```
Check whether the sequence is actively playing.
```

<a id="sym-230417"></a>

## UDaySequencePlayer::IsPaused

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 236 · prototype

```
UE_API bool UDaySequencePlayer::IsPaused() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230324)

Комментарий исходника

```
Check whether the sequence is paused.
```

<a id="sym-230418"></a>

## UDaySequencePlayer::GetPlayRate

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 240 · prototype

```
UE_API float UDaySequencePlayer::GetPlayRate() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230325)

Комментарий исходника

```
Get the playback rate of this player.
```

<a id="sym-230419"></a>

## UDaySequencePlayer::SetPlayRate

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 247 · prototype

```
UE_API void UDaySequencePlayer::SetPlayRate(float PlayRate)
```

[Разбор связанной реализации](symbols-0231.md#sym-230326)

Комментарий исходника

```
Set the playback rate of this player. Negative values will play the animation in reverse.
@param PlayRate - The new rate of playback for the animation.
```

<a id="sym-230420"></a>

## UDaySequencePlayer::SetDisableCameraCuts

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 251 · function

```
void UDaySequencePlayer::SetDisableCameraCuts(bool bInDisableCameraCuts)
```

Выполняет присваивание PlaybackSettings.bDisableCameraCuts из bInDisableCameraCuts. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 251–251

```
251 Записывает в PlaybackSettings.bDisableCameraCuts значение bInDisableCameraCuts
```

<a id="sym-230421"></a>

## UDaySequencePlayer::GetDisableCameraCuts

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 255 · function

```
bool UDaySequencePlayer::GetDisableCameraCuts()
```

AST · строки 255–255

```
255 Возвращает PlaybackSettings.bDisableCameraCuts
```

<a id="sym-230422"></a>

## UDaySequencePlayer::DECLARE_EVENT_ThreeParams

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 258 · prototype

```
UDaySequencePlayer::DECLARE_EVENT_ThreeParams(UDaySequencePlayer,FOnDaySequencePlayerUpdated,const UDaySequencePlayer &,FFrameTime,FFrameTime)
```

Явное объявление · строки 258–258

```
Объявляет событие. Аргументы объявления — (UDaySequencePlayer,FOnDaySequencePlayerUpdated,const UDaySequencePlayer &,FFrameTime,FFrameTime). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-230423"></a>

## UDaySequencePlayer::OnSequenceUpdated

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 259 · function

```
FOnDaySequencePlayerUpdated & UDaySequencePlayer::OnSequenceUpdated() const
```

Границы Ctags · строки 259–259

```
259 Возвращает OnDaySequencePlayerUpdate
```

<a id="sym-230424"></a>

## UDaySequencePlayer::GetBoundObjects

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 288 · prototype

```
UE_API TArray<UObject * > UDaySequencePlayer::GetBoundObjects(FMovieSceneObjectBindingID ObjectBinding)
```

[Разбор связанной реализации](symbols-0231.md#sym-230353)

Комментарий исходника

```
Retrieve all objects currently bound to the specified binding identifier
```

<a id="sym-230425"></a>

## UDaySequencePlayer::GetObjectBindings

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 292 · prototype

```
UE_API TArray<FMovieSceneObjectBindingID> UDaySequencePlayer::GetObjectBindings(UObject * InObject)
```

[Разбор связанной реализации](symbols-0231.md#sym-230354)

Комментарий исходника

```
Get the object bindings for the requested object
```

<a id="sym-230426"></a>

## UDaySequencePlayer::RequestInvalidateBinding

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 296 · prototype

```
UE_API void UDaySequencePlayer::RequestInvalidateBinding(FMovieSceneObjectBindingID ObjectBinding)
```

[Разбор связанной реализации](symbols-0231.md#sym-230355)

Комментарий исходника

```
Invalidates the given binding, forcing it to be refetched. This may be useful for some custom bindings that wish their resolution code to be called again.
```

<a id="sym-230427"></a>

## UDaySequencePlayer::SetPlaybackSettings

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 301 · prototype

```
UE_API void UDaySequencePlayer::SetPlaybackSettings(const FMovieSceneSequencePlaybackSettings & InSettings)
```

[Разбор связанной реализации](symbols-0231.md#sym-230331)

Комментарий исходника

```
Assign this player's playback settings
```

<a id="sym-230428"></a>

## UDaySequencePlayer::Initialize

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 304 · prototype

```
UE_API void UDaySequencePlayer::Initialize(UMovieSceneSequence * InSequence)
```

[Разбор связанной реализации](symbols-0231.md#sym-230333)

Комментарий исходника

```
Initialize this player using its existing playback settings
```

<a id="sym-230429"></a>

## UDaySequencePlayer::Initialize

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 307 · prototype

```
UE_API void UDaySequencePlayer::Initialize(UMovieSceneSequence * InSequence,const FMovieSceneSequencePlaybackSettings & InSettings)
```

[Разбор связанной реализации](symbols-0231.md#sym-230332)

Комментарий исходника

```
Initialize this player with a sequence and some settings
```

<a id="sym-230430"></a>

## UDaySequencePlayer::Update

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 310 · prototype

```
UE_API void UDaySequencePlayer::Update(const float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0231.md#sym-230334)

Комментарий исходника

```
Update the sequence for the current time, if playing
```

<a id="sym-230431"></a>

## UDaySequencePlayer::UpdateAsync

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 313 · prototype

```
UE_API void UDaySequencePlayer::UpdateAsync(const float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0231.md#sym-230335)

Комментарий исходника

```
Update the sequence for the current time, if playing, asynchronously
```

<a id="sym-230432"></a>

## UDaySequencePlayer::TearDown

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 316 · prototype

```
UE_API void UDaySequencePlayer::TearDown()
```

[Разбор связанной реализации](symbols-0231.md#sym-230340)

Комментарий исходника

```
Perform any tear-down work when this player is no longer (and will never) be needed
```

<a id="sym-230433"></a>

## UDaySequencePlayer::IsValid

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 319 · prototype

```
UE_API bool UDaySequencePlayer::IsValid() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230341)

Комментарий исходника

```
Returns whether this player is valid, i.e. it has been initialized and not torn down yet
```

<a id="sym-230434"></a>

## UDaySequencePlayer::GetSequence

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 328 · function

```
UMovieSceneSequence * UDaySequencePlayer::GetSequence() const
```

AST · строки 328–328

```
328 Возвращает Sequence
```

<a id="sym-230435"></a>

## UDaySequencePlayer::GetSequenceName

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 336 · prototype

```
UE_API FString UDaySequencePlayer::GetSequenceName(bool bAddClientInfo=false) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230347)

Комментарий исходника

```
Get the name of the sequence this player is playing
@param bAddClientInfo  If true, add client index if running as a client
@return the name of the sequence, or None if no sequence is set
```

<a id="sym-230436"></a>

## UDaySequencePlayer::SetPlaybackClient

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 341 · prototype

```
UE_API void UDaySequencePlayer::SetPlaybackClient(TScriptInterface<IMovieScenePlaybackClient> InPlaybackClient)
```

[Разбор связанной реализации](symbols-0231.md#sym-230348)

Комментарий исходника

```
Assign a playback client interface for this sequence player, defining instance data and binding overrides
```

<a id="sym-230437"></a>

## UDaySequencePlayer::GetTimeController

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 346 · prototype

```
UE_API TSharedPtr<FMovieSceneTimeController> UDaySequencePlayer::GetTimeController() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230349)

Комментарий исходника

```
Retrieve the currently assigned time controller
```

<a id="sym-230438"></a>

## UDaySequencePlayer::SetTimeController

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 352 · prototype

```
UE_API void UDaySequencePlayer::SetTimeController(TSharedPtr<FMovieSceneTimeController> InTimeController)
```

[Разбор связанной реализации](symbols-0231.md#sym-230350)

Комментарий исходника

```
Assign a time controller for this sequence player allowing custom time management implementations.
Will reset the supplied time controller to the current time.
```

<a id="sym-230439"></a>

## UDaySequencePlayer::SetTimeControllerDirectly

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 359 · prototype

```
UE_API void UDaySequencePlayer::SetTimeControllerDirectly(TSharedPtr<FMovieSceneTimeController> InTimeController)
```

[Разбор связанной реализации](symbols-0231.md#sym-230351)

Комментарий исходника

```
Assign a time controller for this sequence player allowing custom time management implementations.
Will not reset the supplied time controller in any way, so the sequence will receive its time directly from the controller.
```

<a id="sym-230440"></a>

## UDaySequencePlayer::SetIgnorePlaybackReplication

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 365 · prototype

```
UE_API void UDaySequencePlayer::SetIgnorePlaybackReplication(bool bState)
```

[Разбор связанной реализации](symbols-0231.md#sym-230352)

Комментарий исходника

```
Sets whether to listen or ignore playback replication events.
@param bState If true, ignores playback replication.
```

<a id="sym-230441"></a>

## UDaySequencePlayer::PlayInternal

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 369 · prototype

```
UE_API void UDaySequencePlayer::PlayInternal()
```

[Разбор связанной реализации](symbols-0231.md#sym-230303)

<a id="sym-230442"></a>

## UDaySequencePlayer::StopInternal

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 370 · prototype

```
UE_API void UDaySequencePlayer::StopInternal(FFrameTime TimeToResetTo)
```

[Разбор связанной реализации](symbols-0231.md#sym-230309)

<a id="sym-230443"></a>

## UDaySequencePlayer::FinishPlaybackInternal

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 371 · prototype

```
UE_API void UDaySequencePlayer::FinishPlaybackInternal(FFrameTime TimeToFinishAt)
```

[Разбор связанной реализации](symbols-0231.md#sym-230311)

<a id="sym-230444"></a>

## UDaySequencePlayer::UpdateMovieSceneInstance

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 379 · prototype

```
UE_API void UDaySequencePlayer::UpdateMovieSceneInstance(FMovieSceneEvaluationRange InRange,EMovieScenePlayerStatus::Type PlayerStatus,bool bHasJumped=false)
```

[Разбор связанной реализации](symbols-0231.md#sym-230338)

<a id="sym-230445"></a>

## UDaySequencePlayer::UpdateMovieSceneInstance

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 380 · prototype

```
UE_API void UDaySequencePlayer::UpdateMovieSceneInstance(FMovieSceneEvaluationRange InRange,EMovieScenePlayerStatus::Type PlayerStatus,const FMovieSceneUpdateArgs & Args)
```

[Разбор связанной реализации](symbols-0231.md#sym-230339)

<a id="sym-230446"></a>

## UDaySequencePlayer::UpdateTimeCursorPosition

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 382 · prototype

```
UE_API void UDaySequencePlayer::UpdateTimeCursorPosition(FFrameTime NewPosition,EUpdatePositionMethod Method,bool bHasJumpedOverride=false)
```

[Разбор связанной реализации](symbols-0231.md#sym-230336)

<a id="sym-230447"></a>

## UDaySequencePlayer::ShouldStopOrLoop

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 383 · prototype

```
UE_API bool UDaySequencePlayer::ShouldStopOrLoop(FFrameTime NewPosition) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230329)

<a id="sym-230448"></a>

## UDaySequencePlayer::GetPlaybackWorld

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 385 · prototype

```
UE_API UWorld * UDaySequencePlayer::GetPlaybackWorld() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230356)

<a id="sym-230449"></a>

## UDaySequencePlayer::GetLastValidTime

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 387 · prototype

```
UE_API FFrameTime UDaySequencePlayer::GetLastValidTime() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230327)

<a id="sym-230450"></a>

## UDaySequencePlayer::GetDisplayRate

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 389 · prototype

```
UE_API FFrameRate UDaySequencePlayer::GetDisplayRate() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230328)

<a id="sym-230451"></a>

## UDaySequencePlayer::NeedsQueueLatentAction

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 391 · prototype

```
UE_API bool UDaySequencePlayer::NeedsQueueLatentAction() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230372)

<a id="sym-230452"></a>

## UDaySequencePlayer::QueueLatentAction

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 392 · prototype

```
UE_API void UDaySequencePlayer::QueueLatentAction(FMovieSceneSequenceLatentActionDelegate Delegate)
```

[Разбор связанной реализации](symbols-0231.md#sym-230373)

<a id="sym-230453"></a>

## UDaySequencePlayer::RunLatentActions

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 393 · prototype

```
UE_API void UDaySequencePlayer::RunLatentActions()
```

[Разбор связанной реализации](symbols-0231.md#sym-230374)

<a id="sym-230454"></a>

## UDaySequencePlayer::GetEvaluationTemplate

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 397 · function

```
FMovieSceneRootEvaluationTemplateInstance & UDaySequencePlayer::GetEvaluationTemplate()
```

Границы Ctags · строки 397–397

```
397 Возвращает RootTemplateInstance
```

<a id="sym-230455"></a>

## UDaySequencePlayer::ConstructEntitySystemLinker

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 401 · prototype

```
UE_API UMovieSceneEntitySystemLinker * UDaySequencePlayer::ConstructEntitySystemLinker()
```

[Разбор связанной реализации](symbols-0231.md#sym-230330)

Комментарий исходника

```
~ IMovieScenePlayer interface
```

<a id="sym-230456"></a>

## UDaySequencePlayer::GetPlaybackStatus

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 402 · prototype

```
UE_API EMovieScenePlayerStatus::Type UDaySequencePlayer::GetPlaybackStatus() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230298)

<a id="sym-230457"></a>

## UDaySequencePlayer::GetSpawnRegister

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 403 · prototype

```
UE_API FMovieSceneSpawnRegister & UDaySequencePlayer::GetSpawnRegister()
```

[Разбор связанной реализации](symbols-0231.md#sym-230299)

<a id="sym-230458"></a>

## UDaySequencePlayer::AsUObject

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 404 · function

```
UObject * UDaySequencePlayer::AsUObject()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 404–404

```
404 Возвращает this
```

<a id="sym-230459"></a>

## UDaySequencePlayer::SetPlaybackStatus

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 406 · function

```
void UDaySequencePlayer::SetPlaybackStatus(EMovieScenePlayerStatus::Type InPlaybackStatus)
```

AST · строки 406–406

```
406 Пустое тело функции.
```

<a id="sym-230460"></a>

## UDaySequencePlayer::SetViewportSettings

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 407 · function

```
void UDaySequencePlayer::SetViewportSettings(const TMap<FViewportClient *,EMovieSceneViewportParams> & ViewportParamsMap)
```

AST · строки 407–407

```
407 Пустое тело функции.
```

<a id="sym-230461"></a>

## UDaySequencePlayer::GetViewportSettings

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 408 · function

```
void UDaySequencePlayer::GetViewportSettings(TMap<FViewportClient *,EMovieSceneViewportParams> & ViewportParamsMap) const
```

AST · строки 408–408

```
408 Пустое тело функции.
```

<a id="sym-230462"></a>

## UDaySequencePlayer::ResolveBoundObjects

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 410 · prototype

```
UE_API void UDaySequencePlayer::ResolveBoundObjects(UE::UniversalObjectLocator::FResolveParams & ResolveParams,const FGuid & InBindingId,FMovieSceneSequenceID SequenceID,UMovieSceneSequence & Sequence,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230300)

<a id="sym-230463"></a>

## UDaySequencePlayer::GetPlaybackClient

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 411 · function

```
IMovieScenePlaybackClient * UDaySequencePlayer::GetPlaybackClient()
```

AST · строки 411–411

```
411 Возвращает PlaybackClient ? &*PlaybackClient : nullptr
```

<a id="sym-230464"></a>

## UDaySequencePlayer::HasDynamicWeighting

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 412 · prototype

```
UE_API bool UDaySequencePlayer::HasDynamicWeighting() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230342)

<a id="sym-230465"></a>

## UDaySequencePlayer::PreEvaluation

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 413 · prototype

```
UE_API void UDaySequencePlayer::PreEvaluation(const FMovieSceneContext & Context)
```

[Разбор связанной реализации](symbols-0231.md#sym-230343)

<a id="sym-230466"></a>

## UDaySequencePlayer::PostEvaluation

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 414 · prototype

```
UE_API void UDaySequencePlayer::PostEvaluation(const FMovieSceneContext & Context)
```

[Разбор связанной реализации](symbols-0231.md#sym-230344)

<a id="sym-230467"></a>

## UDaySequencePlayer::GetObserver

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 416 · function

```
TScriptInterface<IMovieSceneSequencePlayerObserver> UDaySequencePlayer::GetObserver()
```

AST · строки 416–416

```
416 Возвращает Observer
```

<a id="sym-230468"></a>

## UDaySequencePlayer::IsSupportedForNetworking

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 419 · function

```
bool UDaySequencePlayer::IsSupportedForNetworking() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 419–419

```
419 Возвращает true
```

<a id="sym-230469"></a>

## UDaySequencePlayer::GetFunctionCallspace

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 420 · prototype

```
UE_API int32 UDaySequencePlayer::GetFunctionCallspace(UFunction * Function,FFrame * Stack)
```

[Разбор связанной реализации](symbols-0231.md#sym-230369)

<a id="sym-230470"></a>

## UDaySequencePlayer::CallRemoteFunction

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 421 · prototype

```
UE_API bool UDaySequencePlayer::CallRemoteFunction(UFunction * Function,void * Parameters,FOutParmRec * OutParms,FFrame * Stack)
```

[Разбор связанной реализации](symbols-0231.md#sym-230370)

<a id="sym-230471"></a>

## UDaySequencePlayer::PostNetReceive

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 422 · prototype

```
UE_API void UDaySequencePlayer::PostNetReceive()
```

[Разбор связанной реализации](symbols-0231.md#sym-230365)

<a id="sym-230472"></a>

## UDaySequencePlayer::BeginDestroy

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 423 · prototype

```
UE_API void UDaySequencePlayer::BeginDestroy()
```

[Разбор связанной реализации](symbols-0231.md#sym-230368)

<a id="sym-230473"></a>

## UDaySequencePlayer::RegisterReplicationFragments

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 424 · prototype

```
UE_API void UDaySequencePlayer::RegisterReplicationFragments(UE::Net::FFragmentRegistrationContext & Context,UE::Net::EFragmentRegistrationFlags RegistrationFlags)
```

[Разбор связанной реализации](symbols-0231.md#sym-230371)

<a id="sym-230474"></a>

## UDaySequencePlayer::CanPlay

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 427 · function

```
bool UDaySequencePlayer::CanPlay() const
```

Возвращает результат WeakOwner.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 427–427

```
427 Возвращает WeakOwner.IsValid()
```

<a id="sym-230475"></a>

## UDaySequencePlayer::UpdateTimeCursorPosition_Internal

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 431 · prototype

```
UE_API void UDaySequencePlayer::UpdateTimeCursorPosition_Internal(FFrameTime NewPosition,EUpdatePositionMethod Method,bool bHasJumpedOverride)
```

[Разбор связанной реализации](symbols-0231.md#sym-230337)

<a id="sym-230476"></a>

## UDaySequencePlayer::RunPreEvaluationCallbacks

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 433 · prototype

```
UE_API void UDaySequencePlayer::RunPreEvaluationCallbacks()
```

[Разбор связанной реализации](symbols-0231.md#sym-230345)

<a id="sym-230477"></a>

## UDaySequencePlayer::RunPostEvaluationCallbacks

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 434 · prototype

```
UE_API void UDaySequencePlayer::RunPostEvaluationCallbacks()
```

[Разбор связанной реализации](symbols-0231.md#sym-230346)

<a id="sym-230478"></a>

## UDaySequencePlayer::IncrementServerSerialNumber

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 436 · prototype

```
UE_API void UDaySequencePlayer::IncrementServerSerialNumber()
```

Реализация для этой записи пока не установлена.

<a id="sym-230479"></a>

## UDaySequencePlayer::AdvanceClientSerialNumberTo

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 437 · prototype

```
UE_API void UDaySequencePlayer::AdvanceClientSerialNumberTo(int32 NewSerialNumber)
```

[Разбор связанной реализации](symbols-0231.md#sym-230360)

<a id="sym-230480"></a>

## UDaySequencePlayer::RPC_ExplicitServerUpdateEvent

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 445 · prototype

```
UE_API void UDaySequencePlayer::RPC_ExplicitServerUpdateEvent(EUpdatePositionMethod Method,FFrameTime RelevantTime,int32 NewSerialNumber)
```

Комментарий исходника

```
Called on the server whenever an explicit change in time has occurred through one of the (Play|Jump|Scrub)To methods
```

<a id="sym-230481"></a>

## UDaySequencePlayer::RPC_OnStopEvent

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 451 · prototype

```
UE_API void UDaySequencePlayer::RPC_OnStopEvent(FFrameTime StoppedTime,int32 NewSerialNumber)
```

Комментарий исходника

```
Called on the server when Stop() is called in order to differentiate Stops from Pauses.
```

<a id="sym-230482"></a>

## UDaySequencePlayer::RPC_OnFinishPlaybackEvent

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 457 · prototype

```
UE_API void UDaySequencePlayer::RPC_OnFinishPlaybackEvent(FFrameTime StoppedTime,int32 NewSerialNumber)
```

Комментарий исходника

```
Called on the server when playback has reached the end. Could lead to stopping or pausing.
```

<a id="sym-230483"></a>

## UDaySequencePlayer::RPC_OnPlayRateChanged

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 463 · prototype

```
UE_API void UDaySequencePlayer::RPC_OnPlayRateChanged()
```

Комментарий исходника

```
Called on the server when PlaybackSettings.PlayRate changes so that clients can discard server time samples.
```

<a id="sym-230484"></a>

## UDaySequencePlayer::HasAuthority

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 468 · prototype

```
UE_API bool UDaySequencePlayer::HasAuthority() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230357)

Комментарий исходника

```
Check whether this sequence player is an authority, as determined by its outer Actor
```

<a id="sym-230485"></a>

## UDaySequencePlayer::UpdateNetworkSyncProperties

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 473 · prototype

```
UE_API void UDaySequencePlayer::UpdateNetworkSyncProperties()
```

[Разбор связанной реализации](symbols-0231.md#sym-230296)

Комментарий исходника

```
Update the replicated properties required for synchronizing to clients of this sequence player
```

<a id="sym-230486"></a>

## UDaySequencePlayer::UpdateServerTimeSamples

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 480 · prototype

```
UE_API FFrameTime UDaySequencePlayer::UpdateServerTimeSamples()
```

[Разбор связанной реализации](symbols-0231.md#sym-230358)

Комментарий исходника

```
Analyse the set of samples we have estimating the server time if we have confidence over the data.
Should only be called once per frame.
@return An estimation of the server time, or the current local time if we cannot make a strong estimate
```

<a id="sym-230487"></a>

## UDaySequencePlayer::UpdateNetworkSync

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 485 · prototype

```
UE_API void UDaySequencePlayer::UpdateNetworkSync()
```

[Разбор связанной реализации](symbols-0231.md#sym-230366)

Комментарий исходника

```
Check and correct network synchronization for the clients of this sequence player.
```

<a id="sym-230488"></a>

## UDaySequencePlayer::GetPing

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 490 · prototype

```
UE_API float UDaySequencePlayer::GetPing() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230367)

Комментарий исходника

```
Compute the latency for the client connection.
```

<a id="sym-230489"></a>

## UDaySequencePlayer::DECLARE_DELEGATE

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 612 · prototype

```
UDaySequencePlayer::DECLARE_DELEGATE(FOnEvaluationCallback)
```

Явное объявление · строки 612–612

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnEvaluationCallback). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-230490"></a>

## UDaySequencePlayer::Initialize

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 625 · prototype

```
UE_API void UDaySequencePlayer::Initialize(UDaySequence * InDaySequence,ADaySequenceActor * Owner,const FMovieSceneSequencePlaybackSettings & Settings)
```

[Разбор связанной реализации](symbols-0231.md#sym-230380)

Комментарий исходника

```
Initialize the player.

@param InDaySequence The DaySequence to play.
@param Owner The day sequence actor that owns this player
@param Settings The desired playback settings
```

<a id="sym-230491"></a>

## UDaySequencePlayer::Tick

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 627 · prototype

```
UE_API void UDaySequencePlayer::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0231.md#sym-230381)

<a id="sym-230492"></a>

## UDaySequencePlayer::GetPlaybackContext

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 630 · prototype

```
UE_API UObject * UDaySequencePlayer::GetPlaybackContext() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230382)

Комментарий исходника

```
IMovieScenePlayer interface
```

<a id="sym-230493"></a>

## UDaySequencePlayer::RewindForReplay

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequencePlayer.h, строка 632 · prototype

```
UE_API void UDaySequencePlayer::RewindForReplay()
```

[Разбор связанной реализации](symbols-0231.md#sym-230383)

<a id="sym-230494"></a>

## UDaySequenceProjectSettings::UDaySequenceProjectSettings

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceProjectSettings.cpp, строка 8 · function

```
UDaySequenceProjectSettings::UDaySequenceProjectSettings()
```

AST · строки 8–13

```
9 Инициализирует — : bDefaultLockEngineToDisplayRate(false) , DefaultDisplayRate("30fps") , DefaultTickResolution("24000fps") , DefaultClockSource(EUpdateClockSource::Tick)
13 Пустое тело функции.
```

<a id="sym-230495"></a>

## UDaySequenceProjectSettings::PostInitProperties

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceProjectSettings.cpp, строка 16 · function

```
void UDaySequenceProjectSettings::PostInitProperties()
```

AST · строки 16–26

```
18 Вызывает Super::PostInitProperties()
20 Ветка препроцессора — #if WITH_EDITOR
21   Если (IsTemplate())
23     Вызывает ImportConsoleVariableValues()
```

<a id="sym-230496"></a>

## UDaySequenceProjectSettings::PostEditChangeProperty

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceProjectSettings.cpp, строка 30 · function

```
void UDaySequenceProjectSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 30–38

```
32 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
34 Если (PropertyChangedEvent.Property)
36   Вызывает ExportValuesToConsoleVariables(PropertyChangedEvent.Property)
```

<a id="sym-230497"></a>

## UDaySequenceProjectSettings::UDaySequenceProjectSettings

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceProjectSettings.h, строка 17 · prototype

```
UDaySequenceProjectSettings::UDaySequenceProjectSettings()
```

[Разбор связанной реализации](symbols-0231.md#sym-230494)

<a id="sym-230498"></a>

## UDaySequenceProjectSettings::PostInitProperties

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceProjectSettings.h, строка 31 · prototype

```
void UDaySequenceProjectSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0231.md#sym-230495)

<a id="sym-230499"></a>

## UDaySequenceProjectSettings::PostEditChangeProperty

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceProjectSettings.h, строка 33 · prototype

```
void UDaySequenceProjectSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0231.md#sym-230496)

<a id="sym-230500"></a>

## FDaySequenceSpawnRegister::FDaySequenceSpawnRegister

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceSpawnRegister.cpp, строка 11 · function

```
FDaySequenceSpawnRegister::FDaySequenceSpawnRegister()
```

AST · строки 11–15

```
13 Объявляет — FDaySequenceModule& DaySequenceModule = FModuleManager::GetModuleChecked<FDaySequenceModule>("DaySequence");
14 Вызывает DaySequenceModule.GenerateObjectSpawners(MovieSceneObjectSpawners)
```

<a id="sym-230501"></a>

## FDaySequenceSpawnRegister::SpawnObject

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceSpawnRegister.cpp, строка 17 · function

```
UObject * FDaySequenceSpawnRegister::SpawnObject(FMovieSceneSpawnable & Spawnable,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 17–33

```
19 Перебор — for (TSharedRef<IMovieSceneObjectSpawner> MovieSceneObjectSpawner : MovieSceneObjectSpawners)
21   Если (Spawnable.GetObjectTemplate() != nullptr && Spawnable.GetObjectTemplate()->IsA(MovieSceneObjectSpawner->GetSupportedTemplateType()))
24     Объявляет — UObject* SpawnedObject = MovieSceneObjectSpawner->SpawnObject(Spawnable, TemplateID, SharedPlaybackState);
25     Если (SpawnedObject)
27       Возвращает SpawnedObject
32 Возвращает nullptr
```

<a id="sym-230502"></a>

## FDaySequenceSpawnRegister::DestroySpawnedObject

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceSpawnRegister.cpp, строка 35 · function

```
void FDaySequenceSpawnRegister::DestroySpawnedObject(UObject & Object,UMovieSceneSpawnableBindingBase * CustomSpawnableBinding)
```

AST · строки 35–55

```
37 Если (CustomSpawnableBinding)
39   Вызывает CustomSpawnableBinding->DestroySpawnedObject(&Object)
41 Иначе
43   Перебор — for (TSharedRef<IMovieSceneObjectSpawner> MovieSceneObjectSpawner : MovieSceneObjectSpawners)
45     Если (Object.IsA(MovieSceneObjectSpawner->GetSupportedTemplateType()))
47       Объявляет — UE::Net::FScopedIgnoreStaticActorDestruction ScopedIgnoreDestruction;
48       Вызывает MovieSceneObjectSpawner->DestroySpawnedObject(Object)
49       Завершает вызов без значения
54 Вызывает checkf(false, TEXT("No valid object spawner found to destroy spawned object of type %s"), *Object.GetClass()->GetName())
```

<a id="sym-230503"></a>

## FDaySequenceSpawnRegister::CanSpawnObject

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceSpawnRegister.cpp, строка 59 · function

```
bool FDaySequenceSpawnRegister::CanSpawnObject(UClass * InClass) const
```

AST · строки 59–69

```
61 Перебор — for (TSharedRef<IMovieSceneObjectSpawner> MovieSceneObjectSpawner : MovieSceneObjectSpawners)
63   Если (InClass->IsChildOf(MovieSceneObjectSpawner->GetSupportedTemplateType()))
65     Возвращает true
68 Возвращает false
```

<a id="sym-230504"></a>

## UE::DaySequence::FStaticTimeManager::AddStaticTimeContributor

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceStaticTime.cpp, строка 11 · function

```
void UE::DaySequence::FStaticTimeManager::AddStaticTimeContributor(const FStaticTimeContributor & NewContributor)
```

AST · строки 11–40

```
13 Если (!NewContributor.GetStaticTime || !NewContributor.WantsStaticTime || !NewContributor.UserObject.Get())
16   Завершает вызов без значения
20 Вызывает Contributors.RemoveAll([this, NewContributor](const FStaticTimeContributor& Contributor) { if (NewContributor.UserObject == Contributor.UserObject) { PriorityGroupSizes[NewContributor.Priority]--; return true; } return false; })
32 Вызывает Contributors.Add(NewContributor)
35 Вызывает Contributors.Sort([](const FStaticTimeContributor& LHS, const FStaticTimeContributor& RHS) { return LHS.Priority > RHS.Priority; })
39 Операция — PriorityGroupSizes.FindOrAdd(NewContributor.Priority, 0)++
```

<a id="sym-230505"></a>

## UE::DaySequence::FStaticTimeManager::AddStaticTimeContributor::__anon245b80280102

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceStaticTime.cpp, строка 21 · function

```
UE::DaySequence::FStaticTimeManager::AddStaticTimeContributor::__anon245b80280102(const FStaticTimeContributor& Contributor)
```

Лямбда AST · строки 21–29

```
20 Захват лямбды — [this, NewContributor]
22 Если (NewContributor.UserObject == Contributor.UserObject)
24   Операция — PriorityGroupSizes[NewContributor.Priority]--
25   Возвращает true
28 Возвращает false
```

<a id="sym-230506"></a>

## UE::DaySequence::FStaticTimeManager::AddStaticTimeContributor::__anon245b80280202

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceStaticTime.cpp, строка 36 · function

```
UE::DaySequence::FStaticTimeManager::AddStaticTimeContributor::__anon245b80280202(const FStaticTimeContributor& LHS, const FStaticTimeContributor& RHS)
```

Лямбда AST · строки 36–36

```
35 Захват лямбды — []
36 Возвращает LHS.Priority > RHS.Priority
```

<a id="sym-230507"></a>

## UE::DaySequence::FStaticTimeManager::RemoveStaticTimeContributor

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceStaticTime.cpp, строка 42 · function

```
void UE::DaySequence::FStaticTimeManager::RemoveStaticTimeContributor(const UObject * UserObject)
```

AST · строки 42–57

```
45 Объявляет — int32 RemoveIdx = Contributors.IndexOfByPredicate([UserObject](const FStaticTimeContributor& Contributor) { return Contributor.UserObject.Get() == UserObject; });
51 Если (RemoveIdx != INDEX_NONE)
53   Операция — PriorityGroupSizes[Contributors[RemoveIdx].Priority]--
55   Вызывает Contributors.RemoveAt(RemoveIdx, EAllowShrinking::No)
```

<a id="sym-230508"></a>

## UE::DaySequence::FStaticTimeManager::RemoveStaticTimeContributor::__anon245b80280302

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceStaticTime.cpp, строка 46 · function

```
UE::DaySequence::FStaticTimeManager::RemoveStaticTimeContributor::__anon245b80280302(const FStaticTimeContributor& Contributor)
```

Лямбда AST · строки 46–48

```
45 Захват лямбды — [UserObject]
47 Возвращает Contributor.UserObject.Get() == UserObject
```

<a id="sym-230509"></a>

## UE::DaySequence::FStaticTimeManager::HasStaticTime

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceStaticTime.cpp, строка 59 · function

```
bool UE::DaySequence::FStaticTimeManager::HasStaticTime(EStaticTimeChannel InChannels) const
```

AST · строки 59–75

```
61 Перебор — for (const FStaticTimeContributor& Contributor : Contributors)
63   Если (Contributor.UserObject.Get() && EnumHasAnyFlags(InChannels, Contributor.Channels) && Contributor.WantsStaticTime())
67     Возвращает true
72 Вызывает ResetBlendState(InChannels)
74 Возвращает false
```

<a id="sym-230510"></a>

## UE::DaySequence::FStaticTimeManager::GetStaticTime

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceStaticTime.cpp, строка 77 · function

```
float UE::DaySequence::FStaticTimeManager::GetStaticTime(float InitialTime,float DayLength,const EStaticTimeChannel InChannels) const
```

AST · строки 77–257

```
79 Объявляет — FStaticTimeChannelData& Channel = Channels.FindOrAdd(InChannels);
81 Объявляет — float AccumulatedWeight = 0.f;
82 Объявляет — float AccumulatedTime = 0.f;
85 Цикл — for (int32 PriorityGroupStartIdx = 0; PriorityGroupStartIdx < Contributors.Num();)
88   Объявляет — const int32 CurrentPriority = Contributors[PriorityGroupStartIdx].Priority;
89   Объявляет — const int32 GroupSize = PriorityGroupSizes.FindChecked(CurrentPriority);
90   Объявляет — const int32 PriorityGroupEndIdx = PriorityGroupStartIdx + GroupSize - 1;
93   Объявляет — const FStaticTimeInfo GroupInfo = ProcessPriorityGroup(InChannels, PriorityGroupStartIdx, PriorityGroupEndIdx);
95   Объявляет — const float EffectiveGroupWeight = (1.f - AccumulatedWeight) * GroupInfo.BlendWeight;
96   Объявляет — const float EffectiveGroupTime = EffectiveGroupWeight * GroupInfo.StaticTime;
98   Обновляет AccumulatedWeight операцией += с EffectiveGroupWeight
99   Обновляет AccumulatedTime операцией += с EffectiveGroupTime
102   Записывает в PriorityGroupStartIdx значение PriorityGroupEndIdx + 1
169 Объявляет — const float HalfDayLength = 0.5f * DayLength;
170 Объявляет — float TargetTime = AccumulatedWeight > 0.f ? AccumulatedTime / AccumulatedWeight : InitialTime;
173 Объявляет — auto GetBlendDelta = [TargetTime, InitialTime, DayLength, HalfDayLength]() { float TimeDelta = InitialTime - TargetTime; if (TimeDelta > HalfDayLength) { TimeDelta -= DayLength; } else if(TimeDelta < -HalfDayLength) { TimeDelta += DayLength; } return TimeDelta; };
188 Объявляет — auto GetBlendDirection = [](float Delta) { return Delta >= 0.f ? 1 : -1; };
193 Объявляет — const float BlendDelta = GetBlendDelta();
194 Объявляет — const int BlendDirection = GetBlendDirection(BlendDelta);
198 Если (Channel.LastBlendDelta.IsSet() && Channel.LastBlendDirection.IsSet() && Channel.LastBlendDirection.GetValue() != BlendDirection)
202   Объявляет — const float BlendDeltaChange = BlendDelta - Channel.LastBlendDelta.GetValue();
203   Если (FMath::Abs(BlendDeltaChange) > HalfDayLength)
209     Объявляет — const int BlendDeltaSign = BlendDeltaChange < 0.f ? 1 : -1;
212     Обновляет Channel.LastBlendWinding операцией += с BlendDeltaSign
213     Записывает в Channel.LastBlendOffset значение FMath::WrapExclusive(Channel.LastBlendOffset + BlendDeltaSign, -1, 2)
215   Иначе
218     Если (Channel.LastBlendOffset != 0)
221       Объявляет — const int BlendDeltaSign = BlendDeltaChange > 0.f ? 1 : -1;
222       Записывает в Channel.LastBlendOffset значение FMath::WrapExclusive(Channel.LastBlendOffset + BlendDeltaSign, -1, 2)
228 Если (AccumulatedWeight < 1.0f)
230   Объявляет — float BlendOffset = Channel.LastBlendOffset * DayLength;
231   Объявляет — const float StartTime = TargetTime + BlendDelta + BlendOffset;
234   Записывает в AccumulatedTime значение FMath::Lerp(StartTime, TargetTime, AccumulatedWeight)
235   Записывает в AccumulatedTime значение FMath::Wrap(AccumulatedTime, 0.f, DayLength)
236   Если (AccumulatedTime >= DayLength)
238     Обновляет AccumulatedTime операцией -= с DayLength
241   Ветка препроцессора — #if !NO_LOGGING
242     Вызывает UE_LOGF(LogDaySequence, VeryVerbose, "BlendDelta: %f | BlendDir: %d | BlendWinding: %d | BlendOffset: %f | StartTime: %f | InitialTime: %f | TargetTime: %f", BlendDelta, BlendDirection, Channel.LastBlendWinding, BlendOffset, StartTime, InitialTime, TargetTime)
243     Вызывает UE_LOGF(LogDaySequence, VeryVerbose, "AccumTime: %f | AccumWeight: %f", AccumulatedTime, AccumulatedWeight)
246 Иначе
248   Вызывает ResetBlendState(InChannels)
253 Записывает в Channel.LastBlendDelta значение BlendDelta
254 Записывает в Channel.LastBlendDirection значение BlendDirection
256 Возвращает AccumulatedTime
```

<a id="sym-230511"></a>

## UE::DaySequence::FStaticTimeManager::GetStaticTime::__anon245b80280402

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceStaticTime.cpp, строка 174 · function

```
UE::DaySequence::FStaticTimeManager::GetStaticTime::__anon245b80280402()
```

Лямбда AST · строки 174–185

```
173 Захват лямбды — [TargetTime, InitialTime, DayLength, HalfDayLength]
175 Объявляет — float TimeDelta = InitialTime - TargetTime;
176 Если (TimeDelta > HalfDayLength)
178   Обновляет TimeDelta операцией -= с DayLength
180 Иначе
180   Если (TimeDelta < -HalfDayLength)
182     Обновляет TimeDelta операцией += с DayLength
184 Возвращает TimeDelta
```

<a id="sym-230512"></a>

## UE::DaySequence::FStaticTimeManager::GetStaticTime::__anon245b80280502

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceStaticTime.cpp, строка 189 · function

```
UE::DaySequence::FStaticTimeManager::GetStaticTime::__anon245b80280502(float Delta)
```

Лямбда AST · строки 189–191

```
188 Захват лямбды — []
190 Возвращает Delta >= 0.f ? 1 : -1
```

<a id="sym-230513"></a>

## UE::DaySequence::FStaticTimeManager::GetTargetStaticTime

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceStaticTime.cpp, строка 259 · function

```
float UE::DaySequence::FStaticTimeManager::GetTargetStaticTime(const float InitialTime,EStaticTimeChannel InChannels) const
```

AST · строки 259–283

```
262 Цикл — for (int32 PriorityGroupStartIdx = 0; PriorityGroupStartIdx < Contributors.Num();)
265   Объявляет — const int32 CurrentPriority = Contributors[PriorityGroupStartIdx].Priority;
266   Объявляет — const int32 GroupSize = PriorityGroupSizes.FindChecked(CurrentPriority);
267   Объявляет — const int32 PriorityGroupEndIdx = PriorityGroupStartIdx + GroupSize - 1;
270   Объявляет — const FStaticTimeInfo GroupInfo = ProcessPriorityGroup(InChannels, PriorityGroupStartIdx, PriorityGroupEndIdx, 1.0f);
273   Если (GroupInfo.BlendWeight > 0.f)
275     Возвращает GroupInfo.StaticTime
279   Записывает в PriorityGroupStartIdx значение PriorityGroupEndIdx + 1
282 Возвращает InitialTime
```

<a id="sym-230514"></a>

## UE::DaySequence::FStaticTimeManager::ResetBlendState

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceStaticTime.cpp, строка 285 · function

```
void UE::DaySequence::FStaticTimeManager::ResetBlendState(const EStaticTimeChannel InChannels) const
```

AST · строки 285–292

```
287 Объявляет — FStaticTimeChannelData& Channel = Channels.FindOrAdd(InChannels);
288 Вызывает Channel.LastBlendDirection.Reset()
289 Вызывает Channel.LastBlendDelta.Reset()
290 Записывает в Channel.LastBlendWinding значение 0
291 Записывает в Channel.LastBlendOffset значение 0
```

<a id="sym-230515"></a>

## UE::DaySequence::FStaticTimeManager::ProcessPriorityGroup

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceStaticTime.cpp, строка 295 · function

```
FStaticTimeInfo UE::DaySequence::FStaticTimeManager::ProcessPriorityGroup(const EStaticTimeChannel InChannels,int32 StartIdx,int32 EndIdx,TOptional<float> OverrideWeight) const
```

AST · строки 295–329

```
297 Объявляет — FStaticTimeInfo GroupInfo = {0.f, 0.f};
298 Объявляет — int32 GroupContributors = 0;
300 Цикл — for (int32 CurrentIdx = StartIdx; CurrentIdx <= EndIdx; ++CurrentIdx)
302   Объявляет — const FStaticTimeContributor& CurrentContributor = Contributors[CurrentIdx];
304   Если (!CurrentContributor.UserObject.Get() || !EnumHasAnyFlags(InChannels, CurrentContributor.Channels) || !CurrentContributor.WantsStaticTime())
308     Переходит к следующей итерации — continue;
313   Операция — GroupContributors++
315   Объявляет — FStaticTimeInfo ContributorInfo;
316   Вызывает CurrentContributor.GetStaticTime(ContributorInfo)
319   Обновляет GroupInfo.BlendWeight операцией += с OverrideWeight.IsSet() ? OverrideWeight.GetValue() : ContributorInfo.BlendWeight
320   Обновляет GroupInfo.StaticTime операцией += с ContributorInfo.StaticTime
325 Обновляет GroupInfo.BlendWeight операцией /= с FMath::Max(GroupContributors, 1)
326 Обновляет GroupInfo.StaticTime операцией /= с FMath::Max(GroupContributors, 1)
328 Возвращает GroupInfo
```

<a id="sym-230516"></a>

## UDaySequenceStaticTimeContributor::UDaySequenceStaticTimeContributor

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceStaticTime.cpp, строка 332 · function

```
UDaySequenceStaticTimeContributor::UDaySequenceStaticTimeContributor()
```

AST · строки 332–337

```
333 Инициализирует — : BlendWeight(1.f) , StaticTime(0.f) , bWantsStaticTime(true) , TargetActor(nullptr)
337 Пустое тело функции.
```

<a id="sym-230517"></a>

## UDaySequenceStaticTimeContributor::BeginDestroy

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceStaticTime.cpp, строка 339 · function

```
void UDaySequenceStaticTimeContributor::BeginDestroy()
```

AST · строки 339–344

```
341 Вызывает UnbindFromDaySequenceActor()
343 Вызывает Super::BeginDestroy()
```

<a id="sym-230518"></a>

## UDaySequenceStaticTimeContributor::BindToDaySequenceActor

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceStaticTime.cpp, строка 346 · function

```
void UDaySequenceStaticTimeContributor::BindToDaySequenceActor(ADaySequenceActor * InTargetActor,int32 Priority)
```

AST · строки 346–376

```
348 Вызывает UnbindFromDaySequenceActor()
350 Если (!InTargetActor)
352   Завершает вызов без значения
355 Записывает в TargetActor значение InTargetActor
357 Объявляет — UObject* Outer = GetOuter();
358 Объявляет — auto WantsStaticTime = [this, Outer]() { return IsValidChecked(this) && IsValid(Outer) && bWantsStaticTime; };
363 Объявляет — auto GetStaticTime = [this, WantsStaticTime](UE::DaySequence::FStaticTimeInfo& OutRequest) { if (WantsStaticTime()) { OutRequest.BlendWeight = BlendWeight; OutRequest.StaticTime = StaticTime; return true; } return false; };
375 Вызывает TargetActor->RegisterStaticTimeContributor({ Outer, Priority, WantsStaticTime, GetStaticTime })
```

<a id="sym-230519"></a>

## UDaySequenceStaticTimeContributor::BindToDaySequenceActor::__anon245b80280602

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceStaticTime.cpp, строка 359 · function

```
UDaySequenceStaticTimeContributor::BindToDaySequenceActor::__anon245b80280602()
```

Лямбда AST · строки 359–361

```
358 Захват лямбды — [this, Outer]
360 Возвращает IsValidChecked(this) && IsValid(Outer) && bWantsStaticTime
```

<a id="sym-230520"></a>

## UDaySequenceStaticTimeContributor::BindToDaySequenceActor::__anon245b80280702

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceStaticTime.cpp, строка 364 · function

```
UDaySequenceStaticTimeContributor::BindToDaySequenceActor::__anon245b80280702(UE::DaySequence::FStaticTimeInfo& OutRequest)
```

Лямбда AST · строки 364–373

```
363 Захват лямбды — [this, WantsStaticTime]
365 Если (WantsStaticTime())
367   Записывает в OutRequest.BlendWeight значение BlendWeight
368   Записывает в OutRequest.StaticTime значение StaticTime
369   Возвращает true
372 Возвращает false
```

<a id="sym-230521"></a>

## UDaySequenceStaticTimeContributor::UnbindFromDaySequenceActor

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceStaticTime.cpp, строка 378 · function

```
void UDaySequenceStaticTimeContributor::UnbindFromDaySequenceActor()
```

AST · строки 378–388

```
380 Если (!TargetActor)
382   Завершает вызов без значения
385 Вызывает TargetActor->UnregisterStaticTimeContributor(this)
387 Записывает в TargetActor значение nullptr
```

<a id="sym-230522"></a>

## UE::DaySequence::ENUM_CLASS_FLAGS

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceStaticTime.h, строка 33 · prototype

```
UE::DaySequence::ENUM_CLASS_FLAGS(EStaticTimeChannel)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-230523"></a>

## UE::DaySequence::FStaticTimeManager::AddStaticTimeContributor

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceStaticTime.h, строка 65 · prototype

```
void UE::DaySequence::FStaticTimeManager::AddStaticTimeContributor(const FStaticTimeContributor & NewContributor)
```

[Разбор связанной реализации](symbols-0231.md#sym-230504)

<a id="sym-230524"></a>

## UE::DaySequence::FStaticTimeManager::RemoveStaticTimeContributor

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceStaticTime.h, строка 66 · prototype

```
void UE::DaySequence::FStaticTimeManager::RemoveStaticTimeContributor(const UObject * UserObject)
```

[Разбор связанной реализации](symbols-0231.md#sym-230507)

<a id="sym-230525"></a>

## UE::DaySequence::FStaticTimeManager::HasStaticTime

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceStaticTime.h, строка 67 · prototype

```
bool UE::DaySequence::FStaticTimeManager::HasStaticTime(EStaticTimeChannel InChannels=EStaticTimeChannel::FixedTime) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230509)

<a id="sym-230526"></a>

## UE::DaySequence::FStaticTimeManager::GetStaticTime

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceStaticTime.h, строка 68 · prototype

```
float UE::DaySequence::FStaticTimeManager::GetStaticTime(float InitialTime,float DayLength,EStaticTimeChannel InChannels=EStaticTimeChannel::FixedTime) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230510)

<a id="sym-230527"></a>

## UE::DaySequence::FStaticTimeManager::GetTargetStaticTime

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceStaticTime.h, строка 69 · prototype

```
float UE::DaySequence::FStaticTimeManager::GetTargetStaticTime(float InitialTime,EStaticTimeChannel InChannels) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230513)

<a id="sym-230528"></a>

## UE::DaySequence::FStaticTimeManager::ResetBlendState

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceStaticTime.h, строка 72 · prototype

```
void UE::DaySequence::FStaticTimeManager::ResetBlendState(EStaticTimeChannel InChannels) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230514)

<a id="sym-230529"></a>

## UE::DaySequence::FStaticTimeManager::ProcessPriorityGroup

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceStaticTime.h, строка 75 · prototype

```
FStaticTimeInfo UE::DaySequence::FStaticTimeManager::ProcessPriorityGroup(EStaticTimeChannel InChannels,int32 StartIdx,int32 EndIdx,TOptional<float> OverrideWeight=TOptional<float> ()) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230515)

Комментарий исходника

```
Handles multiple contributors of the same priority by averaging their weights and times and returning a single desired weight and time
```

<a id="sym-230530"></a>

## UDaySequenceStaticTimeContributor::UDaySequenceStaticTimeContributor

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceStaticTime.h, строка 98 · prototype

```
UDaySequenceStaticTimeContributor::UDaySequenceStaticTimeContributor()
```

[Разбор связанной реализации](symbols-0231.md#sym-230516)

<a id="sym-230531"></a>

## UDaySequenceStaticTimeContributor::BeginDestroy

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceStaticTime.h, строка 100 · prototype

```
void UDaySequenceStaticTimeContributor::BeginDestroy()
```

[Разбор связанной реализации](symbols-0231.md#sym-230517)

<a id="sym-230532"></a>

## UDaySequenceStaticTimeContributor::BindToDaySequenceActor

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceStaticTime.h, строка 116 · prototype

```
void UDaySequenceStaticTimeContributor::BindToDaySequenceActor(ADaySequenceActor * InTargetActor,int32 Priority=1000)
```

[Разбор связанной реализации](symbols-0231.md#sym-230518)

Комментарий исходника

```
Begin contributing static time to the specified actor.
```

<a id="sym-230533"></a>

## UDaySequenceStaticTimeContributor::UnbindFromDaySequenceActor

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceStaticTime.h, строка 120 · prototype

```
void UDaySequenceStaticTimeContributor::UnbindFromDaySequenceActor()
```

[Разбор связанной реализации](symbols-0231.md#sym-230521)

Комментарий исходника

```
Stop contributing static time.
```

<a id="sym-230534"></a>

## UDaySequenceSubsystem::DoesSupportWorldType

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceSubsystem.cpp, строка 21 · function

```
bool UDaySequenceSubsystem::DoesSupportWorldType(EWorldType::Type WorldType) const
```

AST · строки 21–24

```
23 Возвращает WorldType == EWorldType::Game || WorldType == EWorldType::Editor || WorldType == EWorldType::PIE
```

<a id="sym-230535"></a>

## UDaySequenceSubsystem::Initialize

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceSubsystem.cpp, строка 26 · function

```
void UDaySequenceSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

Передаёт управление Super::Initialize с аргументами Collection. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает Super::Initialize(Collection)
```

<a id="sym-230536"></a>

## UDaySequenceSubsystem::Deinitialize

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceSubsystem.cpp, строка 31 · function

```
void UDaySequenceSubsystem::Deinitialize()
```

Передаёт управление Super::Deinitialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает Super::Deinitialize()
```

<a id="sym-230537"></a>

## UDaySequenceSubsystem::GetDaySequenceActor

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceSubsystem.cpp, строка 36 · function

```
ADaySequenceActor * UDaySequenceSubsystem::GetDaySequenceActor(bool bFindFallbackOnNull) const
```

AST · строки 36–52

```
38 Если (ADaySequenceActor* CurrentDaySequenceActor = DaySequenceActor.Get())
40   Возвращает CurrentDaySequenceActor
43 Если (bFindFallbackOnNull)
47   Объявляет — TActorIterator<ADaySequenceActor> It(GetWorld());
48   Возвращает It ? *It : nullptr
51 Возвращает nullptr
```

<a id="sym-230538"></a>

## UDaySequenceSubsystem::SetDaySequenceActor

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceSubsystem.cpp, строка 54 · function

```
void UDaySequenceSubsystem::SetDaySequenceActor(ADaySequenceActor * InActor)
```

AST · строки 54–58

```
56 Записывает в DaySequenceActor значение InActor
57 Вызывает BroadcastOnDaySequenceActorSet(InActor)
```

<a id="sym-230539"></a>

## UDaySequenceSubsystem::OnCheatManagerCreated

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceSubsystem.cpp, строка 60 · function

```
void UDaySequenceSubsystem::OnCheatManagerCreated(UCheatManager * CheatManager)
```

AST · строки 60–95

```
62 Если (UE::DaySequence::CVarEnableCheats.GetValueOnAnyThread())
64   Записывает в CheatManagerExtension значение NewObject<UDaySequenceCheatManagerExtension>(CheatManager)
65   Вызывает CheatManager->AddCheatManagerExtension(CheatManagerExtension.Get())
68 Вызывает UE::DaySequence::CVarEnableCheats.AsVariable()->OnChangedDelegate().AddWeakLambda(this, [this, CheatManager](const IConsoleVariable* InConsoleVariable) { if (InConsoleVariable->GetBool()) { // Cheats enabled if (CheatManagerExtension.Get() || !IsValid(CheatManager)) { return; } CheatManagerExtension = NewObject<UDaySequenceCheatManagerExtension>(CheatManager); CheatManager->AddCheatManagerExtension(CheatManagerExtension.Get()); } else { // Cheats disabled if (!CheatManagerExtension.Get() || !IsValid(CheatManager)) { return; } CheatManager->RemoveCheatManagerExtension(CheatManagerExtension.Get()); CheatManagerExtension.Reset(); } })
```

<a id="sym-230540"></a>

## UDaySequenceSubsystem::OnCheatManagerCreated::__anon268df8400102

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceSubsystem.cpp, строка 69 · function

```
UDaySequenceSubsystem::OnCheatManagerCreated::__anon268df8400102(const IConsoleVariable* InConsoleVariable)
```

Лямбда AST · строки 69–94

```
68 Захват лямбды — [this, CheatManager]
70 Если (InConsoleVariable->GetBool())
74   Если (CheatManagerExtension.Get() || !IsValid(CheatManager))
76     Завершает вызов без значения
79   Записывает в CheatManagerExtension значение NewObject<UDaySequenceCheatManagerExtension>(CheatManager)
80   Вызывает CheatManager->AddCheatManagerExtension(CheatManagerExtension.Get())
82 Иначе
86   Если (!CheatManagerExtension.Get() || !IsValid(CheatManager))
88     Завершает вызов без значения
91   Вызывает CheatManager->RemoveCheatManagerExtension(CheatManagerExtension.Get())
92   Вызывает CheatManagerExtension.Reset()
```

<a id="sym-230541"></a>

## UDaySequenceSubsystem::BroadcastOnDaySequenceActorSet

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceSubsystem.cpp, строка 97 · function

```
void UDaySequenceSubsystem::BroadcastOnDaySequenceActorSet(ADaySequenceActor * InActor) const
```

AST · строки 97–101

```
99 Вызывает OnDaySequenceActorSet.Broadcast(InActor)
100 Вызывает OnDaySequenceActorSetEvent.Broadcast(InActor)
```

<a id="sym-230542"></a>

## FDaySequenceTime::FDaySequenceTime

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceTime.cpp, строка 7 · function

```
FDaySequenceTime::FDaySequenceTime(int32 InHours,int32 InMinutes,int32 InSeconds)
```

AST · строки 7–11

```
8 Инициализирует — : Hours(InHours) , Minutes(InMinutes) , Seconds(InSeconds)
11 Пустое тело функции.
```

<a id="sym-230543"></a>

## FDaySequenceTime::operator ==

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceTime.cpp, строка 13 · function

```
bool FDaySequenceTime::operator ==(const FDaySequenceTime & RHS) const
```

AST · строки 13–16

```
15 Возвращает Hours == RHS.Hours && Minutes == RHS.Minutes && Seconds == RHS.Seconds
```

<a id="sym-230544"></a>

## FDaySequenceTime::operator !=

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceTime.cpp, строка 18 · function

```
bool FDaySequenceTime::operator !=(const FDaySequenceTime & RHS) const
```

AST · строки 18–21

```
20 Возвращает !operator==(RHS)
```

<a id="sym-230545"></a>

## FDaySequenceTime::ToHours

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceTime.cpp, строка 23 · function

```
float FDaySequenceTime::ToHours() const
```

AST · строки 23–26

```
25 Возвращает ToSeconds() / SecondsPerHour
```

<a id="sym-230546"></a>

## FDaySequenceTime::ToSeconds

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceTime.cpp, строка 28 · function

```
float FDaySequenceTime::ToSeconds() const
```

AST · строки 28–31

```
30 Возвращает Hours * SecondsPerHour + Minutes * SecondsPerMinute + Seconds
```

<a id="sym-230547"></a>

## FDaySequenceTime::FromHours

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceTime.cpp, строка 33 · function

```
FDaySequenceTime FDaySequenceTime::FromHours(float InHours)
```

Возвращает результат FromSeconds с аргументами InHours * SecondsPerHour. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает FromSeconds(InHours * SecondsPerHour)
```

<a id="sym-230548"></a>

## FDaySequenceTime::FromSeconds

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceTime.cpp, строка 38 · function

```
FDaySequenceTime FDaySequenceTime::FromSeconds(float InSeconds)
```

AST · строки 38–47

```
40 Объявляет — float Seconds = InSeconds;
41 Объявляет — const float Hours = FMath::Floor(InSeconds / SecondsPerHour);
42 Обновляет Seconds операцией -= с Hours * SecondsPerHour
43 Объявляет — const float Minutes = FMath::Floor(Seconds / SecondsPerMinute);
44 Обновляет Seconds операцией -= с Minutes * SecondsPerMinute
46 Возвращает FDaySequenceTime(Hours, Minutes, FMath::Floor(Seconds))
```

<a id="sym-230549"></a>

## UDaySequenceTrack::UDaySequenceTrack

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceTrack.cpp, строка 10 · function

```
UDaySequenceTrack::UDaySequenceTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–17

```
11 Инициализирует — : Super(ObjectInitializer)
13 Вызывает SupportedBlendTypes.Add(EMovieSceneBlendType::Absolute)
14 Ветка препроцессора — #if WITH_EDITORONLY_DATA
15   Записывает в DisplayName значение LOCTEXT("TrackName", "Subsequences")
```

<a id="sym-230550"></a>

## UDaySequenceTrack::CreateNewSection

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceTrack.cpp, строка 19 · function

```
UMovieSceneSection * UDaySequenceTrack::CreateNewSection()
```

AST · строки 19–24

```
23 Возвращает NewObject<UMovieSceneSubSection>(this, NAME_None, GetFlags())
```

<a id="sym-230551"></a>

## UDaySequenceTrack::GetDisplayName

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequenceTrack.cpp, строка 27 · function

```
FText UDaySequenceTrack::GetDisplayName() const
```

AST · строки 27–30

```
29 Возвращает DisplayName
```

<a id="sym-230552"></a>

## FProceduralDaySequence::GetSequence

Plugins/Experimental/DaySequence/Source/DaySequence/Private/ProceduralDaySequence.cpp, строка 12 · function

```
UDaySequence * FProceduralDaySequence::GetSequence(ADaySequenceActor * InActor)
```

AST · строки 12–26

```
14 Записывает в WeakTargetActor значение InActor
16 Объявляет — UDaySequence* ProceduralSequence = nullptr;
18 Если (InActor)
20   Объявляет — UProceduralDaySequenceBuilder* SequenceBuilder = NewObject<UProceduralDaySequenceBuilder>();
21   Записывает в ProceduralSequence значение SequenceBuilder->Initialize(InActor)
22   Вызывает BuildSequence(SequenceBuilder)
25 Возвращает ProceduralSequence
```

<a id="sym-230553"></a>

## UE::DaySequence::GetKeyFrameNumber

Plugins/Experimental/DaySequence/Source/DaySequence/Private/ProceduralDaySequenceBuilder.cpp, строка 36 · function

```
FFrameNumber UE::DaySequence::GetKeyFrameNumber(float NormalizedTime,const TRange<FFrameNumber> & FrameRange)
```

AST · строки 36–49

```
38 Записывает в NormalizedTime значение FMath::Clamp(NormalizedTime, 0.f, 1.f)
39 Объявляет — const unsigned StartFrameNum = FrameRange.GetLowerBoundValue().Value;
40 Объявляет — const unsigned EndFrameNum = FrameRange.GetUpperBoundValue().Value;
41 Объявляет — const unsigned FrameCount = EndFrameNum - StartFrameNum;
43 Если (FMath::IsNearlyEqual(NormalizedTime, 1.f))
45   Возвращает FFrameNumber(static_cast<int32>(EndFrameNum - 1))
48 Возвращает FFrameNumber(static_cast<int32>(NormalizedTime * FrameCount + StartFrameNum))
```

<a id="sym-230554"></a>

## UE::DaySequence::IsPropertyValid

Plugins/Experimental/DaySequence/Source/DaySequence/Private/ProceduralDaySequenceBuilder.cpp, строка 51 · function

```
bool UE::DaySequence::IsPropertyValid(UObject * Object,FProperty * Property)
```

AST · строки 51–66

```
53 Если (!Property)
55   Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Invalid property specified for object %s."), *Object->GetName()), ELogVerbosity::Error)
56   Возвращает false
59 Если (Property->HasAnyPropertyFlags(CPF_Deprecated))
62   Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Depcrecated property specified: %s for object %s."), *Property->GetName(), *Object->GetName()), ELogVerbosity::Warning)
65 Возвращает true
```

<a id="sym-230555"></a>

## UE::DaySequence::AddDoubleKey

Plugins/Experimental/DaySequence/Source/DaySequence/Private/ProceduralDaySequenceBuilder.cpp, строка 68 · function

```
void UE::DaySequence::AddDoubleKey(FFrameNumber Time,double Value,FMovieSceneDoubleChannel * Channel,ERichCurveInterpMode InterpMode)
```

AST · строки 68–82

```
70 Если (!Channel)
72   Завершает вызов без значения
75 Выбор ветви — switch (InterpMode)
77   Ветка RCIM_Linear
77     Вызывает Channel->AddLinearKey(Time, Value)
77     Выходит из ближайшего цикла или switch — break;
78   Ветка RCIM_Constant
78     Вызывает Channel->AddConstantKey(Time, Value)
78     Выходит из ближайшего цикла или switch — break;
79   Ветка RCIM_Cubic
79     Вызывает Channel->AddCubicKey(Time, Value)
79     Выходит из ближайшего цикла или switch — break;
80   Ветка RCIM_None
80     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-230556"></a>

## UE::DaySequence::AddFloatKey

Plugins/Experimental/DaySequence/Source/DaySequence/Private/ProceduralDaySequenceBuilder.cpp, строка 84 · function

```
void UE::DaySequence::AddFloatKey(FFrameNumber Time,double Value,FMovieSceneFloatChannel * Channel,ERichCurveInterpMode InterpMode)
```

AST · строки 84–98

```
86 Если (!Channel)
88   Завершает вызов без значения
91 Выбор ветви — switch (InterpMode)
93   Ветка RCIM_Linear
93     Вызывает Channel->AddLinearKey(Time, Value)
93     Выходит из ближайшего цикла или switch — break;
94   Ветка RCIM_Constant
94     Вызывает Channel->AddConstantKey(Time, Value)
94     Выходит из ближайшего цикла или switch — break;
95   Ветка RCIM_Cubic
95     Вызывает Channel->AddCubicKey(Time, Value)
95     Выходит из ближайшего цикла или switch — break;
96   Ветка RCIM_None
96     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-230557"></a>

## UProceduralDaySequenceBuilder::Initialize

Plugins/Experimental/DaySequence/Source/DaySequence/Private/ProceduralDaySequenceBuilder.cpp, строка 101 · function

```
UDaySequence * UProceduralDaySequenceBuilder::Initialize(ADaySequenceActor * InActor,UDaySequence * InitialSequence,bool bClearInitialSequence)
```

AST · строки 101–132

```
103 Если (!ensureAlways(!TargetActor) || !ensureAlways(InActor))
105   Возвращает nullptr
108 Записывает в TargetActor значение InActor
110 Если (InitialSequence)
112   Записывает в ProceduralDaySequence значение InitialSequence
114   Если (bClearInitialSequence)
116     Вызывает ClearKeys()
119 Иначе
121   Объявляет — const FName SequenceName = MakeUniqueObjectName(InActor, UDaySequence::StaticClass());
122   Записывает в ProceduralDaySequence значение NewObject<UDaySequence>(InActor, SequenceName, RF_Transient)
123   Вызывает ProceduralDaySequence->Initialize(RF_Transient)
125   Объявляет — const float DaySeconds = TargetActor->GetTimePerCycle() * FDaySequenceTime::SecondsPerHour;
127   Объявляет — const int32 Duration = ProceduralDaySequence->GetMovieScene()->GetTickResolution().AsFrameNumber(DaySeconds).Value;
128   Вызывает ProceduralDaySequence->GetMovieScene()->SetPlaybackRange(0, Duration)
131 Возвращает ProceduralDaySequence
```

<a id="sym-230558"></a>

## UProceduralDaySequenceBuilder::IsInitialized

Plugins/Experimental/DaySequence/Source/DaySequence/Private/ProceduralDaySequenceBuilder.cpp, строка 134 · function

```
bool UProceduralDaySequenceBuilder::IsInitialized() const
```

AST · строки 134–137

```
136 Возвращает IsValid(TargetActor) && IsValid(ProceduralDaySequence)
```

<a id="sym-230559"></a>

## UProceduralDaySequenceBuilder::SetActiveBoundObject

Plugins/Experimental/DaySequence/Source/DaySequence/Private/ProceduralDaySequenceBuilder.cpp, строка 139 · function

```
void UProceduralDaySequenceBuilder::SetActiveBoundObject(UObject * InObject)
```

AST · строки 139–168

```
141 Если (!IsValid(InObject))
143   Вызывает FFrame::KismetExecutionMessage(TEXT("SetActiveBoundObject called with an invalid object!"), ELogVerbosity::Error)
144   Завершает вызов без значения
147 Записывает в ActiveBoundObject значение InObject
149 Объявляет — USceneComponent* Component = Cast<USceneComponent>(InObject);
150 Объявляет — AActor* Actor = Cast<AActor>(InObject);
152 Объявляет — ADaySequenceActor* AssociatedActor = nullptr;
153 Если (Actor)
155   Записывает в AssociatedActor значение Cast<ADaySequenceActor>(Actor)
157 Иначе
157   Если (Component)
159     Записывает в AssociatedActor значение Cast<ADaySequenceActor>(Component->GetOwner())
161   Иначе
163     Вызывает FFrame::KismetExecutionMessage(TEXT("SetActiveBoundObject called with an object that is neither an Actor or a Scene Component!"), ELogVerbosity::Error)
164     Завершает вызов без значения
167 Записывает в ActiveBinding значение GetOrCreateProceduralBinding(InObject)
```

<a id="sym-230560"></a>

## UProceduralDaySequenceBuilder::AddBoolOverride

Plugins/Experimental/DaySequence/Source/DaySequence/Private/ProceduralDaySequenceBuilder.cpp, строка 170 · function

```
void UProceduralDaySequenceBuilder::AddBoolOverride(FName PropertyName,bool Value)
```

AST · строки 170–176

```
172 Объявляет — TPair<float, bool> A = {0.f, Value};
173 Объявляет — TPair<float, bool> B = {1.f, Value};
175 Вызывает AddBoolKeys(PropertyName, {A, B})
```

<a id="sym-230561"></a>

## UProceduralDaySequenceBuilder::AddBoolKey

Plugins/Experimental/DaySequence/Source/DaySequence/Private/ProceduralDaySequenceBuilder.cpp, строка 178 · function

```
void UProceduralDaySequenceBuilder::AddBoolKey(FName PropertyName,float Key,bool Value)
```

AST · строки 178–181

```
180 Вызывает AddBoolKey(PropertyName, TPair<float, bool>(Key, Value))
```

<a id="sym-230562"></a>

## UProceduralDaySequenceBuilder::AddBoolKey

Plugins/Experimental/DaySequence/Source/DaySequence/Private/ProceduralDaySequenceBuilder.cpp, строка 183 · function

```
void UProceduralDaySequenceBuilder::AddBoolKey(FName PropertyName,const TPair<float,bool> & KeyValue)
```

Передаёт управление AddBoolKeys с аргументами PropertyName, TArray {KeyValue}. Сам вызов записан как отдельная инструкция.

AST · строки 183–186

```
185 Вызывает AddBoolKeys(PropertyName, TArray {KeyValue})
```

<a id="sym-230563"></a>

## UProceduralDaySequenceBuilder::AddBoolKeys

Plugins/Experimental/DaySequence/Source/DaySequence/Private/ProceduralDaySequenceBuilder.cpp, строка 188 · function

```
void UProceduralDaySequenceBuilder::AddBoolKeys(FName PropertyName,const TArray<TPair<float,bool>> & KeysAndValues)
```

AST · строки 188–221

```
190 Если (!IsInitialized())
192   Вызывает FFrame::KismetExecutionMessage(TEXT("AddBoolKey(s) called on an uninitialized Procedural Day Sequence Builder!"), ELogVerbosity::Error)
193   Завершает вызов без значения
196 Объявляет — const UMovieScene* MovieScene = ProceduralDaySequence->GetMovieScene();
198 Объявляет — FTrackInstancePropertyBindings Bindings(PropertyName, PropertyName.ToString());
199 Объявляет — FProperty* Property = Bindings.GetProperty(*ActiveBoundObject);
200 Если (!UE::DaySequence::IsPropertyValid(ActiveBoundObject, Property))
204 Иначе
204   Если (Property->IsA<FBoolProperty>())
206     Объявляет — UMovieSceneBoolSection* Section = CreateOrAddPropertyOverrideSection<UMovieSceneBoolTrack, UMovieSceneBoolSection>(PropertyName);
208     Перебор — for (const TPair<float, bool>& KeyValue : KeysAndValues)
210       Объявляет — const FFrameNumber FrameNumber = UE::DaySequence::GetKeyFrameNumber(KeyValue.Key, MovieScene->GetPlaybackRange());
212       Вызывает Section->GetChannel().AddKeys(TArray {FrameNumber}, TArray {KeyValue.Value})
215     Вызывает Section->MarkAsChanged()
217   Иначе
219     Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Unable to animate a %s property as a bool."), *Property->GetClass()->GetName()), ELogVerbosity::Error)
```

<a id="sym-230564"></a>

## UProceduralDaySequenceBuilder::AddScalarOverride

Plugins/Experimental/DaySequence/Source/DaySequence/Private/ProceduralDaySequenceBuilder.cpp, строка 223 · function

```
void UProceduralDaySequenceBuilder::AddScalarOverride(FName PropertyName,double Value)
```

AST · строки 223–229

```
225 Объявляет — TPair<float, double> A = {0.f, Value};
226 Объявляет — TPair<float, double> B = {1.f, Value};
228 Вызывает AddScalarKeys(PropertyName, {A, B}, RCIM_Linear)
```

<a id="sym-230565"></a>

## UProceduralDaySequenceBuilder::AddScalarKey

Plugins/Experimental/DaySequence/Source/DaySequence/Private/ProceduralDaySequenceBuilder.cpp, строка 231 · function

```
void UProceduralDaySequenceBuilder::AddScalarKey(FName PropertyName,float Key,double Value,ERichCurveInterpMode InterpMode)
```

AST · строки 231–234

```
233 Вызывает AddScalarKey(PropertyName, TPair<float, double>(Key, Value), InterpMode)
```

<a id="sym-230566"></a>

## UProceduralDaySequenceBuilder::AddScalarKey

Plugins/Experimental/DaySequence/Source/DaySequence/Private/ProceduralDaySequenceBuilder.cpp, строка 236 · function

```
void UProceduralDaySequenceBuilder::AddScalarKey(FName PropertyName,const TPair<float,double> & KeyValue,ERichCurveInterpMode InterpMode)
```

Передаёт управление AddScalarKeys с аргументами PropertyName, TArray {KeyValue}, InterpMode. Сам вызов записан как отдельная инструкция.

AST · строки 236–239

```
238 Вызывает AddScalarKeys(PropertyName, TArray {KeyValue}, InterpMode)
```

<a id="sym-230567"></a>

## UProceduralDaySequenceBuilder::AddScalarKeys

Plugins/Experimental/DaySequence/Source/DaySequence/Private/ProceduralDaySequenceBuilder.cpp, строка 241 · function

```
void UProceduralDaySequenceBuilder::AddScalarKeys(FName PropertyName,const TArray<TPair<float,double>> & KeysAndValues,ERichCurveInterpMode InterpMode)
```

AST · строки 241–285

```
243 Если (!IsInitialized())
245   Вызывает FFrame::KismetExecutionMessage(TEXT("AddScalarKey(s) called on an uninitialized Procedural Day Sequence Builder!"), ELogVerbosity::Error)
246   Завершает вызов без значения
249 Объявляет — const UMovieScene* MovieScene = ProceduralDaySequence->GetMovieScene();
251 Объявляет — FTrackInstancePropertyBindings Bindings(PropertyName, PropertyName.ToString());
252 Объявляет — FProperty* Property = Bindings.GetProperty(*ActiveBoundObject);
253 Если (!UE::DaySequence::IsPropertyValid(ActiveBoundObject, Property))
257 Иначе
257   Если (Property->IsA<FFloatProperty>())
259     Объявляет — UMovieSceneFloatSection* FloatSection = CreateOrAddPropertyOverrideSection<UMovieSceneFloatTrack, UMovieSceneFloatSection>(PropertyName);
261     Перебор — for (const TPair<float, double>& KeyValue : KeysAndValues)
263       Объявляет — const FFrameNumber FrameNumber = UE::DaySequence::GetKeyFrameNumber(KeyValue.Key, MovieScene->GetPlaybackRange());
264       Вызывает UE::DaySequence::AddFloatKey(FrameNumber, KeyValue.Value, &FloatSection->GetChannel(), InterpMode)
267     Вызывает FloatSection->MarkAsChanged()
269   Иначе
269     Если (Property->IsA<FDoubleProperty>())
271       Объявляет — UMovieSceneDoubleSection* DoubleSection = CreateOrAddPropertyOverrideSection<UMovieSceneDoubleTrack, UMovieSceneDoubleSection>(PropertyName);
273       Перебор — for (const TPair<float, double>& KeyValue : KeysAndValues)
275         Объявляет — const FFrameNumber FrameNumber = UE::DaySequence::GetKeyFrameNumber(KeyValue.Key, MovieScene->GetPlaybackRange());
276         Вызывает UE::DaySequence::AddDoubleKey(FrameNumber, KeyValue.Value, &DoubleSection->GetChannel(), InterpMode)
279       Вызывает DoubleSection->MarkAsChanged()
281     Иначе
283       Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Unable to animate a %s property as a scalar."), *Property->GetClass()->GetName()), ELogVerbosity::Error)
```

<a id="sym-230568"></a>

## UProceduralDaySequenceBuilder::AddVectorOverride

Plugins/Experimental/DaySequence/Source/DaySequence/Private/ProceduralDaySequenceBuilder.cpp, строка 287 · function

```
void UProceduralDaySequenceBuilder::AddVectorOverride(FName PropertyName,FVector Value)
```

AST · строки 287–293

```
289 Объявляет — TPair<float, FVector> A = {0.f, Value};
290 Объявляет — TPair<float, FVector> B = {1.f, Value};
292 Вызывает AddVectorKeys(PropertyName, {A, B}, RCIM_Linear)
```

<a id="sym-230569"></a>

## UProceduralDaySequenceBuilder::AddVectorKey

Plugins/Experimental/DaySequence/Source/DaySequence/Private/ProceduralDaySequenceBuilder.cpp, строка 295 · function

```
void UProceduralDaySequenceBuilder::AddVectorKey(FName PropertyName,float Key,FVector Value,ERichCurveInterpMode InterpMode)
```

AST · строки 295–298

```
297 Вызывает AddVectorKey(PropertyName, TPair<float, FVector>(Key, Value), InterpMode)
```

<a id="sym-230570"></a>

## UProceduralDaySequenceBuilder::AddVectorKey

Plugins/Experimental/DaySequence/Source/DaySequence/Private/ProceduralDaySequenceBuilder.cpp, строка 300 · function

```
void UProceduralDaySequenceBuilder::AddVectorKey(FName PropertyName,const TPair<float,FVector> & KeyValue,ERichCurveInterpMode InterpMode)
```

Передаёт управление AddVectorKeys с аргументами PropertyName, TArray {KeyValue}, InterpMode. Сам вызов записан как отдельная инструкция.

AST · строки 300–303

```
302 Вызывает AddVectorKeys(PropertyName, TArray {KeyValue}, InterpMode)
```

<a id="sym-230571"></a>

## UProceduralDaySequenceBuilder::AddVectorKeys

Plugins/Experimental/DaySequence/Source/DaySequence/Private/ProceduralDaySequenceBuilder.cpp, строка 305 · function

```
void UProceduralDaySequenceBuilder::AddVectorKeys(FName PropertyName,const TArray<TPair<float,FVector>> & KeysAndValues,ERichCurveInterpMode InterpMode)
```

AST · строки 305–341

```
307 Если (!IsInitialized())
309   Вызывает FFrame::KismetExecutionMessage(TEXT("AddVectorKey(s) called on an uninitialized Procedural Day Sequence Builder!"), ELogVerbosity::Error)
310   Завершает вызов без значения
313 Объявляет — const UMovieScene* MovieScene = ProceduralDaySequence->GetMovieScene();
315 Объявляет — FTrackInstancePropertyBindings Bindings(PropertyName, PropertyName.ToString());
316 Объявляет — FProperty* Property = Bindings.GetProperty(*ActiveBoundObject);
317 Если (!UE::DaySequence::IsPropertyValid(ActiveBoundObject, Property))
321 Иначе
321   Если (Property->IsA<FStructProperty>() && CastField<FStructProperty>(Property)->Struct == TBaseStructure<FVector>::Get())
323     Объявляет — UMovieSceneDoubleVectorSection* VectorSection = CreateOrAddPropertyOverrideSection<UMovieSceneDoubleVectorTrack, UMovieSceneDoubleVectorSection>(PropertyName);
324     Вызывает VectorSection->SetChannelsUsed(3)
326     Объявляет — FMovieSceneDoubleChannel* X = VectorSection->GetChannelProxy().GetChannel<FMovieSceneDoubleChannel>(0);
327     Объявляет — FMovieSceneDoubleChannel* Y = VectorSection->GetChannelProxy().GetChannel<FMovieSceneDoubleChannel>(1);
328     Объявляет — FMovieSceneDoubleChannel* Z = VectorSection->GetChannelProxy().GetChannel<FMovieSceneDoubleChannel>(2);
330     Перебор — for (const TPair<float, FVector>& KeyValue : KeysAndValues)
332       Объявляет — const FFrameNumber FrameNumber = UE::DaySequence::GetKeyFrameNumber(KeyValue.Key, MovieScene->GetPlaybackRange());
334       Вызывает UE::DaySequence::AddDoubleKey(FrameNumber, KeyValue.Value.X, X, InterpMode)
335       Вызывает UE::DaySequence::AddDoubleKey(FrameNumber, KeyValue.Value.X, Y, InterpMode)
336       Вызывает UE::DaySequence::AddDoubleKey(FrameNumber, KeyValue.Value.X, Z, InterpMode)
339     Вызывает VectorSection->MarkAsChanged()
```

<a id="sym-230572"></a>

## UProceduralDaySequenceBuilder::AddColorOverride

Plugins/Experimental/DaySequence/Source/DaySequence/Private/ProceduralDaySequenceBuilder.cpp, строка 343 · function

```
void UProceduralDaySequenceBuilder::AddColorOverride(FName PropertyName,FLinearColor Value)
```

AST · строки 343–349

```
345 Объявляет — TPair<float, FLinearColor> A = {0.f, Value};
346 Объявляет — TPair<float, FLinearColor> B = {1.f, Value};
348 Вызывает AddColorKeys(PropertyName, {A, B}, RCIM_Linear)
```

<a id="sym-230573"></a>

## UProceduralDaySequenceBuilder::AddColorKeys

Plugins/Experimental/DaySequence/Source/DaySequence/Private/ProceduralDaySequenceBuilder.cpp, строка 351 · function

```
void UProceduralDaySequenceBuilder::AddColorKeys(FName PropertyName,const TArray<TPair<float,FLinearColor>> & KeysAndValues,ERichCurveInterpMode InterpMode)
```

AST · строки 351–384

```
353 Если (!IsInitialized())
355   Вызывает FFrame::KismetExecutionMessage(TEXT("AddColorKey(s) called on an uninitialized Procedural Day Sequence Builder!"), ELogVerbosity::Error)
356   Завершает вызов без значения
359 Объявляет — const UMovieScene* MovieScene = ProceduralDaySequence->GetMovieScene();
361 Объявляет — FTrackInstancePropertyBindings Bindings(PropertyName, PropertyName.ToString());
362 Объявляет — FProperty* Property = Bindings.GetProperty(*ActiveBoundObject);
363 Если (!UE::DaySequence::IsPropertyValid(ActiveBoundObject, Property))
367 Иначе
367   Если (Property->IsA<FStructProperty>() && (CastField<FStructProperty>(Property)->Struct == TBaseStructure<FLinearColor>::Get() || CastField<FStructProperty>(Property)->Struct == TBaseStructure<FColor>::Get()) )
370     Объявляет — UMovieSceneColorSection* ColorSection = CreateOrAddPropertyOverrideSection<UMovieSceneColorTrack, UMovieSceneColorSection>(PropertyName);
372     Перебор — for (const TPair<float, FLinearColor>& KeyValue : KeysAndValues)
374       Объявляет — const FFrameNumber FrameNumber = UE::DaySequence::GetKeyFrameNumber(KeyValue.Key, MovieScene->GetPlaybackRange());
376       Вызывает UE::DaySequence::AddFloatKey(FrameNumber, KeyValue.Value.R, &ColorSection->GetRedChannel(), InterpMode)
377       Вызывает UE::DaySequence::AddFloatKey(FrameNumber, KeyValue.Value.G, &ColorSection->GetGreenChannel(), InterpMode)
378       Вызывает UE::DaySequence::AddFloatKey(FrameNumber, KeyValue.Value.B, &ColorSection->GetBlueChannel(), InterpMode)
379       Вызывает UE::DaySequence::AddFloatKey(FrameNumber, KeyValue.Value.A, &ColorSection->GetAlphaChannel(), InterpMode)
382     Вызывает ColorSection->MarkAsChanged()
```

<a id="sym-230574"></a>

## UProceduralDaySequenceBuilder::AddTransformOverride

Plugins/Experimental/DaySequence/Source/DaySequence/Private/ProceduralDaySequenceBuilder.cpp, строка 386 · function

```
void UProceduralDaySequenceBuilder::AddTransformOverride(const FTransform & Value)
```

AST · строки 386–390

```
388 Вызывает AddTransformKey(0.f, Value, RCIM_Linear)
389 Вызывает AddTransformKey(1.f, Value, RCIM_Linear)
```

<a id="sym-230575"></a>

## UProceduralDaySequenceBuilder::AddTransformKey

Plugins/Experimental/DaySequence/Source/DaySequence/Private/ProceduralDaySequenceBuilder.cpp, строка 392 · function

```
void UProceduralDaySequenceBuilder::AddTransformKey(float Key,const FTransform & Value,ERichCurveInterpMode InterpMode)
```

AST · строки 392–405

```
394 Объявляет — using namespace UE::DaySequence;
396 Если (!IsInitialized())
398   Вызывает FFrame::KismetExecutionMessage(TEXT("AddTransformKey(s) called on an uninitialized Procedural Day Sequence Builder!"), ELogVerbosity::Error)
399   Завершает вызов без значения
402 Вызывает AddTranslationKey(Key, Value.GetLocation(), InterpMode)
403 Вызывает AddRotationKey(Key, Value.Rotator(), InterpMode)
404 Вызывает AddScaleKey(Key, Value.GetScale3D(), InterpMode)
```

<a id="sym-230576"></a>

## UProceduralDaySequenceBuilder::AddTranslationKey

Plugins/Experimental/DaySequence/Source/DaySequence/Private/ProceduralDaySequenceBuilder.cpp, строка 407 · function

```
void UProceduralDaySequenceBuilder::AddTranslationKey(float Key,const FVector & Value,ERichCurveInterpMode InterpMode)
```

AST · строки 407–424

```
409 Объявляет — using namespace UE::DaySequence;
411 Если (!IsInitialized())
413   Вызывает FFrame::KismetExecutionMessage(TEXT("AddTranslationKey(s) called on an uninitialized Procedural Day Sequence Builder!"), ELogVerbosity::Error)
414   Завершает вызов без значения
417 Объявляет — const UMovieScene* MovieScene = ProceduralDaySequence->GetMovieScene();
418 Объявляет — const FFrameNumber FrameNumber = GetKeyFrameNumber(Key, MovieScene->GetPlaybackRange());
419 Объявляет — const UMovieScene3DTransformSection* TransformSection = CreateOrAddPropertyOverrideSection<UMovieScene3DTransformTrack, UMovieScene3DTransformSection>("Transform");
421 Вызывает AddDoubleKey(FrameNumber, Value.X, TransformSection->GetChannelProxy().GetChannel<FMovieSceneDoubleChannel>(0), InterpMode)
422 Вызывает AddDoubleKey(FrameNumber, Value.Y, TransformSection->GetChannelProxy().GetChannel<FMovieSceneDoubleChannel>(1), InterpMode)
423 Вызывает AddDoubleKey(FrameNumber, Value.Z, TransformSection->GetChannelProxy().GetChannel<FMovieSceneDoubleChannel>(2), InterpMode)
```

<a id="sym-230577"></a>

## UProceduralDaySequenceBuilder::AddRotationKey

Plugins/Experimental/DaySequence/Source/DaySequence/Private/ProceduralDaySequenceBuilder.cpp, строка 426 · function

```
void UProceduralDaySequenceBuilder::AddRotationKey(float Key,const FRotator & Value,ERichCurveInterpMode InterpMode)
```

AST · строки 426–443

```
428 Объявляет — using namespace UE::DaySequence;
430 Если (!IsInitialized())
432   Вызывает FFrame::KismetExecutionMessage(TEXT("AddRotationKey(s) called on an uninitialized Procedural Day Sequence Builder!"), ELogVerbosity::Error)
433   Завершает вызов без значения
436 Объявляет — const UMovieScene* MovieScene = ProceduralDaySequence->GetMovieScene();
437 Объявляет — const FFrameNumber FrameNumber = GetKeyFrameNumber(Key, MovieScene->GetPlaybackRange());
438 Объявляет — const UMovieScene3DTransformSection* TransformSection = CreateOrAddPropertyOverrideSection<UMovieScene3DTransformTrack, UMovieScene3DTransformSection>("Transform");
440 Вызывает AddDoubleKey(FrameNumber, Value.Roll, TransformSection->GetChannelProxy().GetChannel<FMovieSceneDoubleChannel>(3), InterpMode)
441 Вызывает AddDoubleKey(FrameNumber, Value.Pitch, TransformSection->GetChannelProxy().GetChannel<FMovieSceneDoubleChannel>(4), InterpMode)
442 Вызывает AddDoubleKey(FrameNumber, Value.Yaw, TransformSection->GetChannelProxy().GetChannel<FMovieSceneDoubleChannel>(5), InterpMode)
```

<a id="sym-230578"></a>

## UProceduralDaySequenceBuilder::AddScaleKey

Plugins/Experimental/DaySequence/Source/DaySequence/Private/ProceduralDaySequenceBuilder.cpp, строка 445 · function

```
void UProceduralDaySequenceBuilder::AddScaleKey(float Key,const FVector & Value,ERichCurveInterpMode InterpMode)
```

AST · строки 445–462

```
447 Объявляет — using namespace UE::DaySequence;
449 Если (!IsInitialized())
451   Вызывает FFrame::KismetExecutionMessage(TEXT("AddScaleKey(s) called on an uninitialized Procedural Day Sequence Builder!"), ELogVerbosity::Error)
452   Завершает вызов без значения
455 Объявляет — const UMovieScene* MovieScene = ProceduralDaySequence->GetMovieScene();
456 Объявляет — const FFrameNumber FrameNumber = GetKeyFrameNumber(Key, MovieScene->GetPlaybackRange());
457 Объявляет — const UMovieScene3DTransformSection* TransformSection = CreateOrAddPropertyOverrideSection<UMovieScene3DTransformTrack, UMovieScene3DTransformSection>("Transform");
459 Вызывает AddDoubleKey(FrameNumber, Value.X, TransformSection->GetChannelProxy().GetChannel<FMovieSceneDoubleChannel>(6), InterpMode)
460 Вызывает AddDoubleKey(FrameNumber, Value.Y, TransformSection->GetChannelProxy().GetChannel<FMovieSceneDoubleChannel>(7), InterpMode)
461 Вызывает AddDoubleKey(FrameNumber, Value.Z, TransformSection->GetChannelProxy().GetChannel<FMovieSceneDoubleChannel>(8), InterpMode)
```

<a id="sym-230579"></a>

## UProceduralDaySequenceBuilder::AddMaterialOverride

Plugins/Experimental/DaySequence/Source/DaySequence/Private/ProceduralDaySequenceBuilder.cpp, строка 464 · function

```
void UProceduralDaySequenceBuilder::AddMaterialOverride(int32 MaterialIndex,UMaterialInterface * Value)
```

AST · строки 464–477

```
466 Если (!IsInitialized())
468   Вызывает FFrame::KismetExecutionMessage(TEXT("AddMaterialOverride called on an uninitialized Procedural Day Sequence Builder!"), ELogVerbosity::Error)
469   Завершает вызов без значения
472 Объявляет — UMovieScenePrimitiveMaterialTrack* MaterialTrack = CreateOrAddOverrideTrack<UMovieScenePrimitiveMaterialTrack>(FName());
473 Вызывает MaterialTrack->SetMaterialInfo(FComponentMaterialInfo{ FName(), MaterialIndex, EComponentMaterialType::IndexedMaterial })
475 Объявляет — UMovieScenePrimitiveMaterialSection* Section = Cast<UMovieScenePrimitiveMaterialSection>(MaterialTrack->GetAllSections()[0]);
476 Вызывает Section->MaterialChannel.SetDefault(Value)
```

<a id="sym-230580"></a>

## UProceduralDaySequenceBuilder::AddScalarMaterialParameterOverride

Plugins/Experimental/DaySequence/Source/DaySequence/Private/ProceduralDaySequenceBuilder.cpp, строка 479 · function

```
void UProceduralDaySequenceBuilder::AddScalarMaterialParameterOverride(FName ParameterName,int32 MaterialIndex,float Value)
```

AST · строки 479–485

```
481 Объявляет — TPair<float, float> A = {0.f, Value};
482 Объявляет — TPair<float, float> B = {1.f, Value};
484 Вызывает AddScalarMaterialParameterKeys(ParameterName, MaterialIndex, {A, B})
```

<a id="sym-230581"></a>

## UProceduralDaySequenceBuilder::AddScalarMaterialParameterKeys

Plugins/Experimental/DaySequence/Source/DaySequence/Private/ProceduralDaySequenceBuilder.cpp, строка 487 · function

```
void UProceduralDaySequenceBuilder::AddScalarMaterialParameterKeys(FName ParameterName,int32 MaterialIndex,const TArray<TPair<float,float>> & KeysAndValues)
```

AST · строки 487–508

```
489 Если (!IsInitialized())
491   Вызывает FFrame::KismetExecutionMessage(TEXT("AddScalarMaterialParameterKeys called on an uninitialized Procedural Day Sequence Builder!"), ELogVerbosity::Error)
492   Завершает вызов без значения
495 Объявляет — const UMovieScene* MovieScene = ProceduralDaySequence->GetMovieScene();
498 Объявляет — const FName IndexAsName(*FString::FromInt(MaterialIndex));
499 Объявляет — UMovieSceneComponentMaterialTrack* MaterialTrack = CreateOrAddOverrideTrack<UMovieSceneComponentMaterialTrack>(IndexAsName);
500 Вызывает MaterialTrack->SetMaterialInfo(FComponentMaterialInfo{FName(), MaterialIndex, EComponentMaterialType::IndexedMaterial })
502 Перебор — for (const TPair<float, float>& KeyValue : KeysAndValues)
504   Объявляет — const FFrameNumber FrameNumber = UE::DaySequence::GetKeyFrameNumber(KeyValue.Key, MovieScene->GetPlaybackRange());
506   Вызывает MaterialTrack->AddScalarParameterKey(ParameterName, FrameNumber, KeyValue.Value)
```

<a id="sym-230582"></a>

## UProceduralDaySequenceBuilder::AddColorMaterialParameterOverride

Plugins/Experimental/DaySequence/Source/DaySequence/Private/ProceduralDaySequenceBuilder.cpp, строка 510 · function

```
void UProceduralDaySequenceBuilder::AddColorMaterialParameterOverride(FName ParameterName,int32 MaterialIndex,FLinearColor Value)
```

AST · строки 510–516

```
512 Объявляет — TPair<float, FLinearColor> A = {0.f, Value};
513 Объявляет — TPair<float, FLinearColor> B = {1.f, Value};
515 Вызывает AddColorMaterialParameterKeys(ParameterName, MaterialIndex, {A, B})
```

<a id="sym-230583"></a>

## UProceduralDaySequenceBuilder::AddColorMaterialParameterKeys

Plugins/Experimental/DaySequence/Source/DaySequence/Private/ProceduralDaySequenceBuilder.cpp, строка 518 · function

```
void UProceduralDaySequenceBuilder::AddColorMaterialParameterKeys(FName ParameterName,int32 MaterialIndex,const TArray<TPair<float,FLinearColor>> & KeysAndValues)
```

AST · строки 518–539

```
520 Если (!IsInitialized())
522   Вызывает FFrame::KismetExecutionMessage(TEXT("AddColorMaterialParameterKeys called on an uninitialized Procedural Day Sequence Builder!"), ELogVerbosity::Error)
523   Завершает вызов без значения
526 Объявляет — const UMovieScene* MovieScene = ProceduralDaySequence->GetMovieScene();
529 Объявляет — const FName IndexAsName(*FString::FromInt(MaterialIndex));
530 Объявляет — UMovieSceneComponentMaterialTrack* MaterialTrack = CreateOrAddOverrideTrack<UMovieSceneComponentMaterialTrack>(IndexAsName);
531 Вызывает MaterialTrack->SetMaterialInfo(FComponentMaterialInfo{FName(), MaterialIndex, EComponentMaterialType::IndexedMaterial })
533 Перебор — for (const TPair<float, FLinearColor>& KeyValue : KeysAndValues)
535   Объявляет — const FFrameNumber FrameNumber = UE::DaySequence::GetKeyFrameNumber(KeyValue.Key, MovieScene->GetPlaybackRange());
537   Вызывает MaterialTrack->AddColorParameterKey(ParameterName, FrameNumber, KeyValue.Value)
```

<a id="sym-230584"></a>

## UProceduralDaySequenceBuilder::AddVisibilityOverride

Plugins/Experimental/DaySequence/Source/DaySequence/Private/ProceduralDaySequenceBuilder.cpp, строка 541 · function

```
void UProceduralDaySequenceBuilder::AddVisibilityOverride(bool bValue)
```

AST · строки 541–547

```
543 Объявляет — TPair<float, bool> A = {0.f, bValue};
544 Объявляет — TPair<float, bool> B = {1.f, bValue};
546 Вызывает AddVisibilityKeys({A, B})
```

<a id="sym-230585"></a>

## UProceduralDaySequenceBuilder::AddVisibilityKeys

Plugins/Experimental/DaySequence/Source/DaySequence/Private/ProceduralDaySequenceBuilder.cpp, строка 549 · function

```
void UProceduralDaySequenceBuilder::AddVisibilityKeys(const TArray<TPair<float,bool>> & KeysAndValues)
```

AST · строки 549–583

```
551 Если (!IsInitialized())
553   Вызывает FFrame::KismetExecutionMessage(TEXT("AddVisibilityKey(s) called on an uninitialized Procedural Day Sequence Builder!"), ELogVerbosity::Error)
554   Завершает вызов без значения
557 Объявляет — const UMovieScene* MovieScene = ProceduralDaySequence->GetMovieScene();
559 Объявляет — static const FName ActorVisibilityTrackName = TEXT("bHidden");
560 Объявляет — static const FName ComponentVisibilityTrackName = TEXT("bHiddenInGame");
562 Объявляет — const bool bIsComponent = ActiveBoundObject->IsA<USceneComponent>();
563 Объявляет — const bool bIsActor = ActiveBoundObject->IsA<AActor>();
565 Если (!bIsComponent && !bIsActor)
567   Вызывает FFrame::KismetExecutionMessage(TEXT("AddVisibilityKey(s) called but ActiveBoundObject is neither an Actor nor a Scene Component!"), ELogVerbosity::Error)
568   Завершает вызов без значения
572 Объявляет — const FName& TrackName = bIsComponent ? ComponentVisibilityTrackName : ActorVisibilityTrackName;
573 Объявляет — UMovieSceneVisibilitySection* VisibilitySection = CreateOrAddPropertyOverrideSection<UMovieSceneVisibilityTrack, UMovieSceneVisibilitySection>(TrackName);
575 Перебор — for (const TPair<float, bool>& KeyValue : KeysAndValues)
577   Объявляет — const FFrameNumber FrameNumber = UE::DaySequence::GetKeyFrameNumber(KeyValue.Key, MovieScene->GetPlaybackRange());
579   Вызывает VisibilitySection->GetChannel().AddKeys(TArray {FrameNumber}, TArray {KeyValue.Value})
582 Вызывает VisibilitySection->MarkAsChanged()
```

<a id="sym-230586"></a>

## UProceduralDaySequenceBuilder::ClearKeys

Plugins/Experimental/DaySequence/Source/DaySequence/Private/ProceduralDaySequenceBuilder.cpp, строка 585 · function

```
void UProceduralDaySequenceBuilder::ClearKeys()
```

AST · строки 585–609

```
587 Если (!ProceduralDaySequence)
589   Завершает вызов без значения
592 Если (UMovieScene* MovieScene = ProceduralDaySequence->GetMovieScene())
594   Перебор — for (const FMovieSceneBinding& Binding : ((const UMovieScene*)MovieScene)->GetBindings())
597     Если (FMovieSceneBinding* MutableBinding = MovieScene->FindBinding(Binding.GetObjectGuid()))
600       Перебор — for (TArray<UMovieSceneTrack*> Tracks = MutableBinding->GetTracks(); UMovieSceneTrack* Track : Tracks)
602         Вызывает MutableBinding->RemoveTrack(*Track, MovieScene)
607   Вызывает MovieScene->MarkAsChanged()
```

<a id="sym-230587"></a>

## UProceduralDaySequenceBuilder::GetOrCreateProceduralBinding

Plugins/Experimental/DaySequence/Source/DaySequence/Private/ProceduralDaySequenceBuilder.cpp, строка 613 · function

```
FGuid UProceduralDaySequenceBuilder::GetOrCreateProceduralBinding(UObject * Object) const
```

AST · строки 613–669

```
615 Если (!Object)
617   Вызывает FFrame::KismetExecutionMessage(TEXT("Null Object parameter specified."), ELogVerbosity::Error)
618   Возвращает FGuid()
621 Объявляет — USceneComponent* Component = Cast<USceneComponent>(Object);
622 Объявляет — AActor* Actor = Cast<AActor>(Object);
624 Если (!TargetActor)
626   Вызывает FFrame::KismetExecutionMessage(TEXT("No valid ADaySequenceActor set. Have you called SetActiveBoundObject yet?"), ELogVerbosity::Error)
627   Возвращает FGuid()
630 Вызывает check(ProceduralDaySequence)
632 Объявляет — UMovieScene* MovieScene = ProceduralDaySequence->GetMovieScene();
635 Объявляет — TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState = MovieSceneHelpers::CreateTransientSharedPlaybackState(TargetActor, ProceduralDaySequence);
636 Объявляет — FGuid RootGuid = ProceduralDaySequence->FindBindingFromObject(TargetActor, SharedPlaybackState);
637 Если (!RootGuid.IsValid())
641   Вызывает MovieScene->MarkAsChanged()
643   Записывает в RootGuid значение MovieScene->AddPossessable(TargetActor->GetName(), TargetActor->GetClass())
644   Вызывает ProceduralDaySequence->BindPossessableObject(RootGuid, *TargetActor, TargetActor)
648 Если (Actor)
650   Возвращает RootGuid
654 Объявляет — FGuid ComponentGuid = ProceduralDaySequence->FindBindingFromObject(Component, SharedPlaybackState);
655 Если (!ComponentGuid.IsValid() && Component)
659   Вызывает MovieScene->MarkAsChanged()
661   Записывает в ComponentGuid значение MovieScene->AddPossessable(Component->GetName(), Component->GetClass())
662   Объявляет — FMovieScenePossessable* NewPossessable = MovieScene->FindPossessable(ComponentGuid);
663   Вызывает NewPossessable->SetParent(RootGuid, MovieScene)
665   Вызывает ProceduralDaySequence->BindPossessableObject(ComponentGuid, *Component, TargetActor)
668 Возвращает ComponentGuid
```

<a id="sym-230588"></a>

## UProceduralDaySequenceBuilder::CreateOrAddOverrideTrack

Plugins/Experimental/DaySequence/Source/DaySequence/Private/ProceduralDaySequenceBuilder.cpp, строка 672 · function

```
TrackType * UProceduralDaySequenceBuilder::CreateOrAddOverrideTrack(FName Name)
```

AST · строки 672–694

```
674 Объявляет — UMovieScene* MovieScene = ProceduralDaySequence->GetMovieScene();
675 Объявляет — TrackType* Track = MovieScene->FindTrack<TrackType>(ActiveBinding, Name);
676 Если (!Track)
681   Записывает в Track значение NewObject<TrackType>(MovieScene, NAME_None, RF_Transient)
682   Вызывает Track->ClearFlags(RF_Transactional)
684   Объявляет — UMovieSceneSection* Section = Track->CreateNewSection();
685   Вызывает Section->ClearFlags(RF_Transactional)
686   Вызывает Section->SetFlags(RF_Transient)
687   Вызывает Section->SetRange(TRange<FFrameNumber>::All())
689   Вызывает Track->AddSection(*Section)
690   Вызывает MovieScene->AddGivenTrack(Track, ActiveBinding)
693 Возвращает Track
```

<a id="sym-230589"></a>

## UProceduralDaySequenceBuilder::CreateOrAddPropertyOverrideTrack

Plugins/Experimental/DaySequence/Source/DaySequence/Private/ProceduralDaySequenceBuilder.cpp, строка 697 · function

```
TrackType * UProceduralDaySequenceBuilder::CreateOrAddPropertyOverrideTrack(FName InPropertyName)
```

AST · строки 697–733

```
699 Объявляет — TrackType* Track = CreateOrAddOverrideTrack<TrackType>(InPropertyName);
700 Вызывает check(Track)
702 Объявляет — const FString PropertyPath = InPropertyName.ToString();
710 Объявляет — FName PropertyName;
711 Объявляет — FName PropertyParent;
712 Объявляет — int32 NamePos = INDEX_NONE;
713 Если (PropertyPath.FindLastChar('.', NamePos) && NamePos < PropertyPath.Len() - 1)
715   Записывает в PropertyName значение FName(FStringView(*PropertyPath + NamePos + 1, PropertyPath.Len() - NamePos - 1))
716   Записывает в PropertyParent значение FName(FStringView(*PropertyPath, NamePos))
718 Иначе
720   Записывает в PropertyName значение *PropertyPath
723 Вызывает Track->SetPropertyNameAndPath(PropertyName, PropertyPath)
725 Ветка препроцессора — #if WITH_EDITOR
726   Если (NamePos != INDEX_NONE)
728     Объявляет — FText DisplayText = FText::Format(LOCTEXT("DaySequenceActorPropertyTrackFormat", "{0} ({1})"), FText::FromName(PropertyName), FText::FromName(PropertyParent));
729     Вызывает Track->SetDisplayName(DisplayText)
732 Возвращает Track
```

<a id="sym-230590"></a>

## UProceduralDaySequenceBuilder::CreateOrAddPropertyOverrideSection

Plugins/Experimental/DaySequence/Source/DaySequence/Private/ProceduralDaySequenceBuilder.cpp, строка 736 · function

```
SectionType * UProceduralDaySequenceBuilder::CreateOrAddPropertyOverrideSection(FName PropertyName)
```

AST · строки 736–741

```
738 Объявляет — TrackType* Track = CreateOrAddPropertyOverrideTrack<TrackType>(PropertyName);
739 Вызывает check(Track)
740 Возвращает Cast<SectionType>(Track->GetAllSections()[0])
```

<a id="sym-230591"></a>

## FSineSequence::BuildSequence

Plugins/Experimental/DaySequence/Source/DaySequence/Private/ProceduralSequences/SineSequence.cpp, строка 10 · function

```
void FSineSequence::BuildSequence(UProceduralDaySequenceBuilder * InBuilder)
```

AST · строки 10–40

```
12 Объявляет — using namespace UE::DaySequence;
14 Объявляет — ADaySequenceActor* TargetActor = WeakTargetActor.Get();
16 Если (!TargetActor || PropertyName.IsNone())
18   Завершает вызов без значения
21 Объявляет — UObject* AnimatedObject = TargetActor;
23 Если (!ComponentName.IsNone())
25   Записывает в AnimatedObject значение GetComponentByName<USceneComponent>(TargetActor, ComponentName)
28 Если (AnimatedObject)
30   Вызывает InBuilder->SetActiveBoundObject(AnimatedObject)
32   Объявляет — const double NormalizedTimeIncrement = 1.0 / FMath::Max(KeyCount - 1, static_cast<unsigned>(1));
33   Цикл — for (unsigned int Key = 0; Key < KeyCount; ++Key)
35     Объявляет — const double KeyTime = Key * NormalizedTimeIncrement;
37     Вызывает InBuilder->AddScalarKey(PropertyName, KeyTime, Amplitude * FMath::Sin(UE_DOUBLE_TWO_PI * Frequency * (KeyTime - PhaseShift)) + VerticalShift)
```

<a id="sym-230592"></a>

## FSunAngleSequence::BuildSequence

Plugins/Experimental/DaySequence/Source/DaySequence/Private/ProceduralSequences/SunAngleSequence.cpp, строка 12 · function

```
void FSunAngleSequence::BuildSequence(UProceduralDaySequenceBuilder * InBuilder)
```

AST · строки 12–30

```
14 Объявляет — using namespace UE::DaySequence;
16 Объявляет — ADaySequenceActor* TargetActor = WeakTargetActor.Get();
18 Если (!TargetActor)
20   Завершает вызов без значения
23 Если (UDirectionalLightComponent* SunComponent = GetComponentByName<UDirectionalLightComponent>(TargetActor, SunComponentName))
25   Вызывает InBuilder->SetActiveBoundObject(SunComponent)
27   Вызывает InBuilder->AddRotationKey(0.0, FRotator(90.0, 0.0, 0.0), RCIM_Linear)
28   Вызывает InBuilder->AddRotationKey(1.0, FRotator(450.0, 0.0, 0.0), RCIM_Linear)
```

<a id="sym-230593"></a>

## UE::DaySequence::GetSunPosition

Plugins/Experimental/DaySequence/Source/DaySequence/Private/ProceduralSequences/SunPositionSequence.cpp, строка 35 · function

```
void UE::DaySequence::GetSunPosition(double Latitude,double Longitude,double TimeZone,bool bIsDaylightSavingTime,int32 Year,int32 Month,int32 Day,int32 Hours,int32 Minutes,int32 Seconds,int32 Milliseconds,FSunPositionData & SunPositionData)
```

AST · строки 35–168

```
37 Если (!FDateTime::Validate(Year, Month, Day, Hours, Minutes, Seconds, Milliseconds))
39   Завершает вызов без значения
42 Объявляет — FDateTime CalcTime(Year, Month, Day, Hours, Minutes, Seconds, Milliseconds);
44 Объявляет — double TimeOffset = TimeZone;
45 Если (bIsDaylightSavingTime)
47   Обновляет TimeOffset операцией += с 1.0
50 Объявляет — double LatitudeRad = FMath::DegreesToRadians(Latitude);
53 Объявляет — double JulianDay = CalcTime.GetJulianDay();
54 Объявляет — double JulianCentury = (JulianDay - 2451545.0) / 36525.0;
57 Объявляет — double GeomMeanLongSunDeg = FMath::Fmod(280.46646 + JulianCentury*(36000.76983 + JulianCentury*0.0003032), 360.0);
58 Объявляет — double GeomMeanLongSunRad = FMath::DegreesToRadians(GeomMeanLongSunDeg);
61 Объявляет — double GeomMeanAnomSunDeg = 357.52911 + JulianCentury*(35999.05029 - 0.0001537*JulianCentury);
62 Объявляет — double GeomMeanAnomSunRad = FMath::DegreesToRadians(GeomMeanAnomSunDeg);
65 Объявляет — double EccentEarthOrbit = 0.016708634 - JulianCentury*(0.000042037 + 0.0000001267*JulianCentury);
68 Объявляет — double SunEqOfCtr = FMath::Sin(GeomMeanAnomSunRad)*(1.914602 - JulianCentury*(0.004817 + 0.000014*JulianCentury)) + FMath::Sin(2.0 * GeomMeanAnomSunRad)*(0.019993 - 0.000101*JulianCentury) + FMath::Sin(3.0 * GeomMeanAnomSunRad)*0.000289;
73 Объявляет — double SunTrueLongDeg = GeomMeanLongSunDeg + SunEqOfCtr;
83 Объявляет — double SunAppLongDeg = SunTrueLongDeg - 0.00569 - 0.00478*FMath::Sin(FMath::DegreesToRadians(125.04 - 1934.136*JulianCentury));
84 Объявляет — double SunAppLongRad = FMath::DegreesToRadians(SunAppLongDeg);
87 Объявляет — double MeanObliqEclipticDeg = 23.0 + (26.0 + ((21.448 - JulianCentury*(46.815 + JulianCentury*(0.00059 - JulianCentury*0.001813)))) / 60.0) / 60.0;
90 Объявляет — double ObliqCorrDeg = MeanObliqEclipticDeg + 0.00256*FMath::Cos(FMath::DegreesToRadians(125.04 - 1934.136*JulianCentury));
91 Объявляет — double ObliqCorrRad = FMath::DegreesToRadians(ObliqCorrDeg);
94 Объявляет — double SunRtAscenRad = FMath::Atan2(FMath::Cos(ObliqCorrRad)*FMath::Sin(SunAppLongRad), FMath::Cos(SunAppLongRad));
95 Объявляет — double SunRtAscenDeg = FMath::RadiansToDegrees(SunRtAscenRad);
98 Объявляет — double SunDeclinRad = FMath::Asin(FMath::Sin(ObliqCorrRad)*FMath::Sin(SunAppLongRad));
99 Объявляет — double SunDeclinDeg = FMath::RadiansToDegrees(SunDeclinRad);
101 Объявляет — double VarY = FMath::Pow(FMath::Tan(ObliqCorrRad / 2.0), 2.0);
104 Объявляет — double EqOfTimeMinutes = 4.0 * FMath::RadiansToDegrees(VarY*FMath::Sin(2.0 * GeomMeanLongSunRad) - 2.0 * EccentEarthOrbit*FMath::Sin(GeomMeanAnomSunRad) + 4.0 * EccentEarthOrbit*VarY*FMath::Sin(GeomMeanAnomSunRad)*FMath::Cos(2.0 * GeomMeanLongSunRad) - 0.5*VarY*VarY*FMath::Sin(4.0 * GeomMeanLongSunRad) - 1.25*EccentEarthOrbit*EccentEarthOrbit*FMath::Sin(2.0 * GeomMeanAnomSunRad));
107 Объявляет — double HASunriseDeg = FMath::RadiansToDegrees(FMath::Acos(FMath::Cos(FMath::DegreesToRadians(90.833)) / (FMath::Cos(LatitudeRad)*FMath::Cos(SunDeclinRad)) - FMath::Tan(LatitudeRad)*FMath::Tan(SunDeclinRad)));
111 Объявляет — double SolarNoonLST = (720.0 - 4.0 * Longitude - EqOfTimeMinutes + TimeOffset * 60.0) / 1440.0;
112 Объявляет — double SunriseTimeLST = SolarNoonLST - HASunriseDeg * 4.0 / 1440.0;
113 Объявляет — double SunsetTimeLST = SolarNoonLST + HASunriseDeg * 4.0 / 1440.0;
116 Объявляет — double TrueSolarTimeMinutes = FMath::Fmod(CalcTime.GetTimeOfDay().GetTotalMinutes() + EqOfTimeMinutes + 4.0 * Longitude - 60.0 * TimeOffset, 1440.0);
119 Объявляет — double HourAngleDeg = TrueSolarTimeMinutes < 0 ? TrueSolarTimeMinutes / 4.0 + 180 : TrueSolarTimeMinutes / 4.0 - 180.0;
120 Объявляет — double HourAngleRad = FMath::DegreesToRadians(HourAngleDeg);
123 Объявляет — double SolarZenithAngleRad = FMath::Acos(FMath::Sin(LatitudeRad)*FMath::Sin(SunDeclinRad) + FMath::Cos(LatitudeRad)*FMath::Cos(SunDeclinRad)*FMath::Cos(HourAngleRad));
124 Объявляет — double SolarZenithAngleDeg = FMath::RadiansToDegrees(SolarZenithAngleRad);
127 Объявляет — double SolarElevationAngleDeg = 90.0 - SolarZenithAngleDeg;
128 Объявляет — double SolarElevationAngleRad = FMath::DegreesToRadians(SolarElevationAngleDeg);
129 Объявляет — double TanOfSolarElevationAngle = FMath::Tan(SolarElevationAngleRad);
132 Объявляет — double ApproxAtmosphericRefractionDeg = 0.0;
133 Если (SolarElevationAngleDeg <= 85.0)
135   Если (SolarElevationAngleDeg > 5.0)
137     Записывает в ApproxAtmosphericRefractionDeg значение 58.1 / TanOfSolarElevationAngle - 0.07 / FMath::Pow(TanOfSolarElevationAngle, 3) + 0.000086 / FMath::Pow(TanOfSolarElevationAngle, 5) / 3600.0
139   Иначе
141     Если (SolarElevationAngleDeg > -0.575)
143       Записывает в ApproxAtmosphericRefractionDeg значение 1735.0 + SolarElevationAngleDeg * (-518.2 + SolarElevationAngleDeg * (103.4 + SolarElevationAngleDeg * (-12.79 + SolarElevationAngleDeg * 0.711)))
145     Иначе
147       Записывает в ApproxAtmosphericRefractionDeg значение -20.772 / TanOfSolarElevationAngle
150   Обновляет ApproxAtmosphericRefractionDeg операцией /= с 3600.0
154 Объявляет — double SolarElevationcorrectedforatmrefractionDeg = SolarElevationAngleDeg + ApproxAtmosphericRefractionDeg;
157 Объявляет — double tmp = FMath::RadiansToDegrees(FMath::Acos(((FMath::Sin(LatitudeRad)*FMath::Cos(SolarZenithAngleRad)) - FMath::Sin(SunDeclinRad)) / (FMath::Cos(LatitudeRad)*FMath::Sin(SolarZenithAngleRad))));
158 Объявляет — double SolarAzimuthAngleDegcwfromN = HourAngleDeg > 0.0 ? FMath::Fmod(tmp + 180.0, 360.0) : FMath::Fmod(540.0 - tmp, 360.0);
162 Записывает в SunPositionData.Elevation значение 180.0 + SolarElevationAngleDeg
163 Записывает в SunPositionData.CorrectedElevation значение 180.0 + SolarElevationcorrectedforatmrefractionDeg
164 Записывает в SunPositionData.Azimuth значение SolarAzimuthAngleDegcwfromN
165 Записывает в SunPositionData.SolarNoon значение FTimespan::FromDays(SolarNoonLST)
166 Записывает в SunPositionData.SunriseTime значение FTimespan::FromDays(SunriseTimeLST)
167 Записывает в SunPositionData.SunsetTime значение FTimespan::FromDays(SunsetTimeLST)
```

<a id="sym-230594"></a>

## FSunPositionSequence::BuildSequence

Plugins/Experimental/DaySequence/Source/DaySequence/Private/ProceduralSequences/SunPositionSequence.cpp, строка 171 · function

```
void FSunPositionSequence::BuildSequence(UProceduralDaySequenceBuilder * InBuilder)
```

AST · строки 171–210

```
173 Объявляет — using namespace UE::DaySequence;
175 Объявляет — ADaySequenceActor* TargetActor = WeakTargetActor.Get();
177 Если (!TargetActor)
179   Завершает вызов без значения
182 Если (UDirectionalLightComponent* SunComponent = GetComponentByName<UDirectionalLightComponent>(TargetActor, SunComponentName))
184   Вызывает InBuilder->SetActiveBoundObject(SunComponent)
186   Объявляет — const double NormalizedTimeIncrement = 1.0 / FMath::Max(KeyCount - 1, static_cast<unsigned>(1));
187   Цикл — for (unsigned int Key = 0; Key < KeyCount; ++Key)
189     Объявляет — const double KeyTime = Key * NormalizedTimeIncrement;
191     Объявляет — FSunPositionData Data;
193     Объявляет — double Hours = (double)Key / (double)KeyCount * 24.0;
194     Объявляет — int32 IntHours = Hours;
196     Объявляет — double Minutes = FMath::Frac(Hours) * 60.0;
197     Объявляет — int32 IntMinutes = Minutes;
199     Объявляет — double Seconds = FMath::Frac(Minutes) * 60.0;
200     Объявляет — int32 IntSeconds = Seconds;
202     Объявляет — double Milliseconds = FMath::Frac(Seconds) * 1000.0;
203     Объявляет — int32 IntMilliseconds = Milliseconds;
205     Вызывает GetSunPosition(Latitude, Longitude, TimeZone, bIsDaylightSavings, Time.GetYear(), Time.GetMonth(), Time.GetDay(), IntHours, IntMinutes, IntSeconds, IntMilliseconds, Data)
207     Вызывает InBuilder->AddRotationKey(KeyTime, FRotator(Data.CorrectedElevation, Data.Azimuth, 0.0))
```

<a id="sym-230595"></a>

## ABaseDaySequenceActor::ABaseDaySequenceActor

Plugins/Experimental/DaySequence/Source/DaySequence/Public/Actors/BaseDaySequenceActor.h, строка 30 · prototype

```
UE_API ABaseDaySequenceActor::ABaseDaySequenceActor(const FObjectInitializer & Init)
```

[Разбор связанной реализации](symbols-0230.md#sym-229969)

<a id="sym-230596"></a>

## ABaseDaySequenceActor::BeginPlay

Plugins/Experimental/DaySequence/Source/DaySequence/Public/Actors/BaseDaySequenceActor.h, строка 35 · prototype

```
UE_API void ABaseDaySequenceActor::BeginPlay()
```

[Разбор связанной реализации](symbols-0230.md#sym-229970)

Комментарий исходника

```
BeginPlay and OnConstruction overrides auto-register this actor with the DaySequenceSubsystem.
```

<a id="sym-230597"></a>

## ABaseDaySequenceActor::OnConstruction

Plugins/Experimental/DaySequence/Source/DaySequence/Public/Actors/BaseDaySequenceActor.h, строка 36 · prototype

```
UE_API void ABaseDaySequenceActor::OnConstruction(const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0230.md#sym-229971)

<a id="sym-230598"></a>

## ADaySequenceModifierVolume::ADaySequenceModifierVolume

Plugins/Experimental/DaySequence/Source/DaySequence/Public/Actors/DaySequenceModifierVolume.h, строка 25 · prototype

```
UE_API ADaySequenceModifierVolume::ADaySequenceModifierVolume(const FObjectInitializer & Init)
```

[Разбор связанной реализации](symbols-0230.md#sym-229972)

<a id="sym-230599"></a>

## ADaySequenceModifierVolume::OnDaySequenceActorBound

Plugins/Experimental/DaySequence/Source/DaySequence/Public/Actors/DaySequenceModifierVolume.h, строка 28 · prototype

```
UE_API void ADaySequenceModifierVolume::OnDaySequenceActorBound(ADaySequenceActor * InActor)
```

Явное объявление · строки 28–28

```
28 Объявляет событие ADaySequenceModifierVolume::OnDaySequenceActorBound для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-230600"></a>

## ADaySequenceModifierVolume::OnPostEnableModifier

Plugins/Experimental/DaySequence/Source/DaySequence/Public/Actors/DaySequenceModifierVolume.h, строка 31 · prototype

```
UE_API void ADaySequenceModifierVolume::OnPostEnableModifier()
```

Явное объявление · строки 31–31

```
31 Объявляет событие ADaySequenceModifierVolume::OnPostEnableModifier для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-230601"></a>

## ADaySequenceModifierVolume::BeginPlay

Plugins/Experimental/DaySequence/Source/DaySequence/Public/Actors/DaySequenceModifierVolume.h, строка 35 · prototype

```
UE_API void ADaySequenceModifierVolume::BeginPlay()
```

[Разбор связанной реализации](symbols-0230.md#sym-229973)

Комментарий исходника

```
~ Begin AActor interface
```

<a id="sym-230602"></a>

## ADaySequenceModifierVolume::EndPlay

Plugins/Experimental/DaySequence/Source/DaySequence/Public/Actors/DaySequenceModifierVolume.h, строка 36 · prototype

```
UE_API void ADaySequenceModifierVolume::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0230.md#sym-229974)

<a id="sym-230603"></a>

## ADaySequenceModifierVolume::OnConstruction

Plugins/Experimental/DaySequence/Source/DaySequence/Public/Actors/DaySequenceModifierVolume.h, строка 37 · prototype

```
UE_API void ADaySequenceModifierVolume::OnConstruction(const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0230.md#sym-229975)

<a id="sym-230604"></a>

## ADaySequenceModifierVolume::Initialize

Plugins/Experimental/DaySequence/Source/DaySequence/Public/Actors/DaySequenceModifierVolume.h, строка 41 · prototype

```
UE_API void ADaySequenceModifierVolume::Initialize()
```

[Разбор связанной реализации](symbols-0230.md#sym-229976)

Комментарий исходника

```
Primary initialization entry point to clarify initialization control flow and to consolidate editor and runtime initialization.
```

<a id="sym-230605"></a>

## ADaySequenceModifierVolume::Deinitialize

Plugins/Experimental/DaySequence/Source/DaySequence/Public/Actors/DaySequenceModifierVolume.h, строка 42 · prototype

```
UE_API void ADaySequenceModifierVolume::Deinitialize()
```

[Разбор связанной реализации](symbols-0230.md#sym-229981)

<a id="sym-230606"></a>

## ADaySequenceModifierVolume::DaySequenceActorSetup

Plugins/Experimental/DaySequence/Source/DaySequence/Public/Actors/DaySequenceModifierVolume.h, строка 45 · prototype

```
UE_API void ADaySequenceModifierVolume::DaySequenceActorSetup()
```

[Разбор связанной реализации](symbols-0230.md#sym-229982)

Комментарий исходника

```
Wrapper for SetupDaySequenceSubsystemCallbacks and BindToDaySequenceActor.
```

<a id="sym-230607"></a>

## ADaySequenceModifierVolume::SetupDaySequenceSubsystemCallbacks

Plugins/Experimental/DaySequence/Source/DaySequence/Public/Actors/DaySequenceModifierVolume.h, строка 48 · prototype

```
UE_API void ADaySequenceModifierVolume::SetupDaySequenceSubsystemCallbacks()
```

[Разбор связанной реализации](symbols-0230.md#sym-229985)

Комментарий исходника

```
Registers a callback that calls BindToDaySequenceActor when the world's current Day Sequence Actor changes.
```

<a id="sym-230608"></a>

## ADaySequenceModifierVolume::BindToDaySequenceActor

Plugins/Experimental/DaySequence/Source/DaySequence/Public/Actors/DaySequenceModifierVolume.h, строка 51 · prototype

```
UE_API void ADaySequenceModifierVolume::BindToDaySequenceActor()
```

[Разбор связанной реализации](symbols-0230.md#sym-229983)

Комментарий исходника

```
Binds all modifier components to the world's current Day Sequence Actor.
```

<a id="sym-230609"></a>

## ADaySequenceModifierVolume::CreatePlayer

Plugins/Experimental/DaySequence/Source/DaySequence/Public/Actors/DaySequenceModifierVolume.h, строка 54 · prototype

```
UE_API void ADaySequenceModifierVolume::CreatePlayer(APlayerController * InPC)
```

[Разбор связанной реализации](symbols-0230.md#sym-229987)

Комментарий исходника

```
Initializes a modifier component for this player controller. Will create an additional component if necessary.
```

<a id="sym-230610"></a>

## ADaySequenceModifierVolume::IsSplitscreenSupported

Plugins/Experimental/DaySequence/Source/DaySequence/Public/Actors/DaySequenceModifierVolume.h, строка 76 · prototype

```
bool ADaySequenceModifierVolume::IsSplitscreenSupported() const
```

[Разбор связанной реализации](symbols-0230.md#sym-229988)

<a id="sym-230611"></a>

## ASunMoonDaySequenceActor::ASunMoonDaySequenceActor

Plugins/Experimental/DaySequence/Source/DaySequence/Public/Actors/SunMoonDaySequenceActor.h, строка 22 · prototype

```
UE_API ASunMoonDaySequenceActor::ASunMoonDaySequenceActor(const FObjectInitializer & Init)
```

[Разбор связанной реализации](symbols-0230.md#sym-229989)

<a id="sym-230612"></a>

## UDaySequence::UDaySequence

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequence.h, строка 28 · prototype

```
UE_API UDaySequence::UDaySequence(const FObjectInitializer &)
```

[Разбор связанной реализации](symbols-0230.md#sym-229990)

<a id="sym-230613"></a>

## UDaySequence::Initialize

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequence.h, строка 31 · prototype

```
UE_API void UDaySequence::Initialize()
```

[Разбор связанной реализации](symbols-0230.md#sym-229991)

Комментарий исходника

```
Initialize this sequence.
```

<a id="sym-230614"></a>

## UDaySequence::Initialize

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequence.h, строка 32 · prototype

```
UE_API void UDaySequence::Initialize(EObjectFlags Flags)
```

[Разбор связанной реализации](symbols-0230.md#sym-229992)

<a id="sym-230615"></a>

## UDaySequence::AddDefaultBinding

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequence.h, строка 34 · prototype

```
UE_API void UDaySequence::AddDefaultBinding(const FGuid & PossessableGuid)
```

[Разбор связанной реализации](symbols-0230.md#sym-229993)

<a id="sym-230616"></a>

## UDaySequence::AddSpecializedBinding

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequence.h, строка 36 · prototype

```
UE_API void UDaySequence::AddSpecializedBinding(EDaySequenceBindingReferenceSpecialization Specialization)
```

[Разбор связанной реализации](symbols-0230.md#sym-229994)

<a id="sym-230617"></a>

## UDaySequence::GetSpecializedBinding

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequence.h, строка 37 · prototype

```
UE_API FGuid UDaySequence::GetSpecializedBinding(EDaySequenceBindingReferenceSpecialization Specialization) const
```

[Разбор связанной реализации](symbols-0230.md#sym-229997)

<a id="sym-230618"></a>

## UDaySequence::BindPossessableObject

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequence.h, строка 40 · prototype

```
UE_API void UDaySequence::BindPossessableObject(const FGuid & ObjectId,UObject & PossessedObject,UObject * Context)
```

[Разбор связанной реализации](symbols-0231.md#sym-230007)

Комментарий исходника

```
UMovieSceneSequence interface
```

<a id="sym-230619"></a>

## UDaySequence::CanPossessObject

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequence.h, строка 41 · prototype

```
UE_API bool UDaySequence::CanPossessObject(UObject & Object,UObject * InPlaybackContext) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230008)

<a id="sym-230620"></a>

## UDaySequence::LocateBoundObjects

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequence.h, строка 42 · prototype

```
UE_API void UDaySequence::LocateBoundObjects(const FGuid & ObjectId,UObject * Context,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230009)

<a id="sym-230621"></a>

## UDaySequence::FindBindingFromObject

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequence.h, строка 43 · prototype

```
UE_API FGuid UDaySequence::FindBindingFromObject(UObject * InObject,TSharedRef<const FSharedPlaybackState> SharedPlaybackState) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230010)

<a id="sym-230622"></a>

## UDaySequence::GatherExpiredObjects

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequence.h, строка 44 · prototype

```
UE_API void UDaySequence::GatherExpiredObjects(const FMovieSceneObjectCache & InObjectCache,TArray<FGuid> & OutInvalidIDs) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230011)

<a id="sym-230623"></a>

## UDaySequence::GetMovieScene

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequence.h, строка 45 · prototype

```
UE_API UMovieScene * UDaySequence::GetMovieScene() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230012)

<a id="sym-230624"></a>

## UDaySequence::GetParentObject

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequence.h, строка 46 · prototype

```
UE_API UObject * UDaySequence::GetParentObject(UObject * Object) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230013)

<a id="sym-230625"></a>

## UDaySequence::UnbindPossessableObjects

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequence.h, строка 47 · prototype

```
UE_API void UDaySequence::UnbindPossessableObjects(const FGuid & ObjectId)
```

[Разбор связанной реализации](symbols-0231.md#sym-230016)

<a id="sym-230626"></a>

## UDaySequence::UnbindObjects

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequence.h, строка 48 · prototype

```
UE_API void UDaySequence::UnbindObjects(const FGuid & ObjectId,const TArray<UObject * > & InObjects,UObject * InContext)
```

[Разбор связанной реализации](symbols-0231.md#sym-230017)

<a id="sym-230627"></a>

## UDaySequence::UnbindInvalidObjects

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequence.h, строка 49 · prototype

```
UE_API void UDaySequence::UnbindInvalidObjects(const FGuid & ObjectId,UObject * InContext)
```

[Разбор связанной реализации](symbols-0231.md#sym-230018)

<a id="sym-230628"></a>

## UDaySequence::AllowsSpawnableObjects

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequence.h, строка 50 · prototype

```
UE_API bool UDaySequence::AllowsSpawnableObjects() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230014)

<a id="sym-230629"></a>

## UDaySequence::CanRebindPossessable

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequence.h, строка 51 · prototype

```
UE_API bool UDaySequence::CanRebindPossessable(const FMovieScenePossessable & InPossessable) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230015)

<a id="sym-230630"></a>

## UDaySequence::MakeSpawnableTemplateFromInstance

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequence.h, строка 52 · prototype

```
UE_API UObject * UDaySequence::MakeSpawnableTemplateFromInstance(UObject & InSourceObject,FName ObjectName)
```

[Разбор связанной реализации](symbols-0230.md#sym-229998)

<a id="sym-230631"></a>

## UDaySequence::CanAnimateObject

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequence.h, строка 53 · prototype

```
UE_API bool UDaySequence::CanAnimateObject(UObject & InObject) const
```

[Разбор связанной реализации](symbols-0230.md#sym-229999)

<a id="sym-230632"></a>

## UDaySequence::CreateDirectorInstance

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequence.h, строка 54 · prototype

```
UE_API UObject * UDaySequence::CreateDirectorInstance(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,FMovieSceneSequenceID SequenceID)
```

[Разбор связанной реализации](symbols-0231.md#sym-230026)

<a id="sym-230633"></a>

## UDaySequence::PostLoad

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequence.h, строка 55 · prototype

```
UE_API void UDaySequence::PostLoad()
```

[Разбор связанной реализации](symbols-0231.md#sym-230004)

<a id="sym-230634"></a>

## UDaySequence::PostInitProperties

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequence.h, строка 56 · prototype

```
UE_API void UDaySequence::PostInitProperties()
```

[Разбор связанной реализации](symbols-0231.md#sym-230005)

<a id="sym-230635"></a>

## UDaySequence::Rename

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequence.h, строка 57 · prototype

```
UE_API bool UDaySequence::Rename(const TCHAR * NewName=nullptr,UObject * NewOuter=nullptr,ERenameFlags Flags=REN_None)
```

[Разбор связанной реализации](symbols-0231.md#sym-230006)

<a id="sym-230636"></a>

## UDaySequence::AddAssetUserData

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequence.h, строка 60 · prototype

```
UE_API void UDaySequence::AddAssetUserData(UAssetUserData * InUserData)
```

[Разбор связанной реализации](symbols-0231.md#sym-230027)

Комментарий исходника

```
~ Begin IInterface_AssetUserData Interface
```

<a id="sym-230637"></a>

## UDaySequence::RemoveUserDataOfClass

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequence.h, строка 61 · prototype

```
UE_API void UDaySequence::RemoveUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-0231.md#sym-230029)

<a id="sym-230638"></a>

## UDaySequence::GetAssetUserDataOfClass

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequence.h, строка 62 · prototype

```
UE_API UAssetUserData * UDaySequence::GetAssetUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-0231.md#sym-230028)

<a id="sym-230639"></a>

## UDaySequence::GetAssetUserDataArray

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequence.h, строка 63 · prototype

```
UE_API const TArray<UAssetUserData * > * UDaySequence::GetAssetUserDataArray() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230030)

<a id="sym-230640"></a>

## UDaySequence::IsTrackSupportedImpl

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequence.h, строка 67 · prototype

```
UE_API ETrackSupport UDaySequence::IsTrackSupportedImpl(TSubclassOf<class UMovieSceneTrack> InTrackClass) const
```

[Разбор связанной реализации](symbols-0230.md#sym-230000)

<a id="sym-230641"></a>

## UDaySequence::IsFilterSupportedImpl

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequence.h, строка 68 · prototype

```
UE_API bool UDaySequence::IsFilterSupportedImpl(const FString & InFilterName) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230001)

<a id="sym-230642"></a>

## UDaySequence::GetAssetRegistryTags

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequence.h, строка 69 · prototype

```
UE_API void UDaySequence::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230002)

<a id="sym-230643"></a>

## UDaySequence::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequence.h, строка 71 · prototype

```
UDaySequence::DECLARE_DELEGATE_RetVal_OneParam(void,FPostDuplicateEvent,UDaySequence *)
```

Явное объявление · строки 71–71

```
Объявляет одноадресный делегат. Аргументы объявления — (void,FPostDuplicateEvent,UDaySequence *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-230644"></a>

## UDaySequence::PostDuplicate

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequence.h, строка 75 · prototype

```
UE_API void UDaySequence::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0231.md#sym-230003)

<a id="sym-230645"></a>

## UDaySequence::SetDirectorBlueprint

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequence.h, строка 84 · prototype

```
UE_API void UDaySequence::SetDirectorBlueprint(UBlueprint * NewDirectorBlueprint)
```

[Разбор связанной реализации](symbols-0231.md#sym-230021)

Комментарий исходника

```
Assign a new director blueprint to this sequence. The specified blueprint *must* be contained within this object.?
```

<a id="sym-230646"></a>

## UDaySequence::GetDirectorBlueprint

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequence.h, строка 89 · prototype

```
UE_API UBlueprint * UDaySequence::GetDirectorBlueprint() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230019)

Комментарий исходника

```
Retrieve the currently assigned director blueprint for this sequence
```

<a id="sym-230647"></a>

## UDaySequence::GetDirectorBlueprintName

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequence.h, строка 91 · prototype

```
UE_API FString UDaySequence::GetDirectorBlueprintName() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230020)

<a id="sym-230648"></a>

## UDaySequence::CreatePossessable

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequence.h, строка 95 · prototype

```
UE_API FGuid UDaySequence::CreatePossessable(UObject * ObjectToPossess)
```

[Разбор связанной реализации](symbols-0231.md#sym-230024)

<a id="sym-230649"></a>

## UDaySequence::CreateSpawnable

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequence.h, строка 96 · prototype

```
UE_API FGuid UDaySequence::CreateSpawnable(UObject * ObjectToSpawn)
```

[Разбор связанной реализации](symbols-0231.md#sym-230025)

<a id="sym-230650"></a>

## UDaySequence::FindOrAddBinding

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequence.h, строка 98 · prototype

```
UE_API FGuid UDaySequence::FindOrAddBinding(UObject * ObjectToPossess)
```

[Разбор связанной реализации](symbols-0231.md#sym-230023)

<a id="sym-230651"></a>

## UDaySequence::OnDirectorRecompiled

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequence.h, строка 103 · prototype

```
UE_API void UDaySequence::OnDirectorRecompiled(UBlueprint *)
```

[Разбор связанной реализации](symbols-0231.md#sym-230022)

Комментарий исходника

```
Invoked when this sequence's director blueprint has been recompiled
```

<a id="sym-230652"></a>

## UE::DaySequence::FDaySequenceDebugEntry::FDaySequenceDebugEntry

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 61 · prototype

```
UE::DaySequence::FDaySequenceDebugEntry::FDaySequenceDebugEntry(FShowDebugDataConditionFunction InShowCondition,FGetDebugDataFunction InGetData,FGetNumericValue InGetNumericValue)
```

[Разбор связанной реализации](symbols-0231.md#sym-230031)

<a id="sym-230653"></a>

## UE::DaySequence::DECLARE_MULTICAST_DELEGATE

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 78 · prototype

```
UE::DaySequence::DECLARE_MULTICAST_DELEGATE(FOnInvalidateMuteStates)
```

Явное объявление · строки 78–78

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnInvalidateMuteStates). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-230654"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 81 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnTimeOfDayPreviewChanged,float,Time)
```

Явное объявление · строки 81–81

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTimeOfDayPreviewChanged,float,Time). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-230655"></a>

## ADaySequenceActor::ADaySequenceActor

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 92 · prototype

```
UE_API ADaySequenceActor::ADaySequenceActor(const FObjectInitializer & Init)
```

[Разбор связанной реализации](symbols-0231.md#sym-230032)

<a id="sym-230656"></a>

## ADaySequenceActor::GetSequencePlayer

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 95 · prototype

```
UE_API IDaySequencePlayer * ADaySequenceActor::GetSequencePlayer() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230034)

Комментарий исходника

```
Access this actor's sequence player, or None if it is invalid (not yet initialized or already destroyed)
```

<a id="sym-230657"></a>

## ADaySequenceActor::ContainsDaySequence

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 104 · prototype

```
UE_API bool ADaySequenceActor::ContainsDaySequence(const UDaySequence * InDaySequence)
```

[Разбор связанной реализации](symbols-0231.md#sym-230040)

Комментарий исходника

```
Returns true if the given InDaySequence is referenced by any entry in the DaySequences map property.

@param InDaySequence the sequence to search for
@return true if InDaySequence exists in the DaySequences map.
```

<a id="sym-230658"></a>

## ADaySequenceActor::SetReplicatePlayback

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 108 · prototype

```
UE_API void ADaySequenceActor::SetReplicatePlayback(bool ReplicatePlayback)
```

[Разбор связанной реализации](symbols-0231.md#sym-230041)

Комментарий исходника

```
Set whether or not to replicate playback for this actor
```

<a id="sym-230659"></a>

## ADaySequenceActor::GetReferencedContentObjects

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 111 · prototype

```
UE_API bool ADaySequenceActor::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230056)

<a id="sym-230660"></a>

## ADaySequenceActor::ConditionalSetTimeOfDayPreview

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 117 · prototype

```
UE_API void ADaySequenceActor::ConditionalSetTimeOfDayPreview(float InHours)
```

[Разбор связанной реализации](symbols-0231.md#sym-230059)

Комментарий исходника

```
Set the TimeOfDayPreview if it is currently different from the specified time.
@param InHours preview time to set in hours.
```

<a id="sym-230661"></a>

## ADaySequenceActor::DECLARE_EVENT_OneParam

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 123 · prototype

```
ADaySequenceActor::DECLARE_EVENT_OneParam(ADaySequenceActor,FOnTimeOfDayPreviewChangedEvent,float)
```

Явное объявление · строки 123–123

```
Объявляет событие. Аргументы объявления — (ADaySequenceActor,FOnTimeOfDayPreviewChangedEvent,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-230662"></a>

## ADaySequenceActor::DECLARE_EVENT_OneParam

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 131 · prototype

```
ADaySequenceActor::DECLARE_EVENT_OneParam(ADaySequenceActor,FOnSubSectionRemovedEvent,const UMovieSceneSubSection *)
```

Явное объявление · строки 131–131

```
Объявляет событие. Аргументы объявления — (ADaySequenceActor,FOnSubSectionRemovedEvent,const UMovieSceneSubSection *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-230663"></a>

## ADaySequenceActor::GetTimeOfDayPreview

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 137 · prototype

```
UE_API float ADaySequenceActor::GetTimeOfDayPreview() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230060)

Комментарий исходника

```
@return the preview time in hours.
```

<a id="sym-230664"></a>

## ADaySequenceActor::SetTimeOfDayPreview

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 144 · prototype

```
UE_API void ADaySequenceActor::SetTimeOfDayPreview(float InHours)
```

[Разбор связанной реализации](symbols-0231.md#sym-230061)

Комментарий исходника

```
Set the TimeOfDayPreview and broadcast the event.
@param InHours preview time to set in hours.
```

<a id="sym-230665"></a>

## ADaySequenceActor::GetRunDayCycle

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 150 · prototype

```
UE_API bool ADaySequenceActor::GetRunDayCycle() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230093)

Комментарий исходника

```
Get bRunDayCycle, a bool that determines whether or not the day cycle can be played back.
@return bRunDayCycle
```

<a id="sym-230666"></a>

## ADaySequenceActor::SetRunDayCycle

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 156 · prototype

```
UE_API void ADaySequenceActor::SetRunDayCycle(bool bNewRunDayCycle)
```

[Разбор связанной реализации](symbols-0231.md#sym-230094)

Комментарий исходника

```
Set bRunDayCycle, a bool that determines whether or not the day cycle can be played back.
@param bNewRunDayCycle The new value for bRunDayCycle
```

<a id="sym-230667"></a>

## ADaySequenceActor::GetDayLength

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 164 · prototype

```
UE_API float ADaySequenceActor::GetDayLength() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230095)

Комментарий исходника

```
Get the length of each day in hours.

@return float, time in hours.
```

<a id="sym-230668"></a>

## ADaySequenceActor::SetDayLength

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 174 · prototype

```
UE_API void ADaySequenceActor::SetDayLength(float InHours)
```

[Разбор связанной реализации](symbols-0231.md#sym-230096)

Комментарий исходника

```
Set the duration of the day in game time in hours.

This is currently intentionally not exposed to Blueprint since
this property can only be realized by rebuilding the root sequence.

@param InHours day length in hours.
```

<a id="sym-230669"></a>

## ADaySequenceActor::GetTimePerCycle

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 182 · prototype

```
UE_API float ADaySequenceActor::GetTimePerCycle() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230097)

Комментарий исходника

```
Get the duration of each day cycle in hours (assuming PlayRate is 1.0)

@return float, time in hours
```

<a id="sym-230670"></a>

## ADaySequenceActor::SetTimePerCycle

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 192 · prototype

```
UE_API void ADaySequenceActor::SetTimePerCycle(float InHours)
```

[Разбор связанной реализации](symbols-0231.md#sym-230098)

Комментарий исходника

```
Set the duration of a day cycle in real time in hours.

This is currently intentionally not exposed to Blueprint since
the effect is achieved by changing PlayRate at runtime.

@param InHours time per cycle in hours.
```

<a id="sym-230671"></a>

## ADaySequenceActor::SetPlayRate

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 201 · prototype

```
UE_API void ADaySequenceActor::SetPlayRate(float NewRate)
```

Явное объявление · строки 201–201

```
201 Сетевой вызов NetMulticast. Целевая сторона исполнения — локально на сервере и на соответствующих клиентах при вызове сервером. Нативный обработчик называется SetPlayRate_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0231.md#sym-230099)

<a id="sym-230672"></a>

## ADaySequenceActor::GetPlayRate

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 209 · prototype

```
UE_API float ADaySequenceActor::GetPlayRate() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230100)

Комментарий исходника

```
Gets the play rate of the day cycle at runtime. Always 1 in editor worlds.

@return The current play rate.
```

<a id="sym-230673"></a>

## ADaySequenceActor::Multicast_SetTimePerCycle

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 225 · prototype

```
UE_API void ADaySequenceActor::Multicast_SetTimePerCycle(float InHours)
```

Явное объявление · строки 225–225

```
225 Сетевой вызов NetMulticast. Целевая сторона исполнения — локально на сервере и на соответствующих клиентах при вызове сервером. Нативный обработчик называется Multicast_SetTimePerCycle_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0231.md#sym-230101)

<a id="sym-230674"></a>

## ADaySequenceActor::GetInitialTimeOfDay

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 233 · prototype

```
UE_API float ADaySequenceActor::GetInitialTimeOfDay() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230102)

Комментарий исходника

```
Get the initial time of day in hours.

@return float, time in hours
```

<a id="sym-230675"></a>

## ADaySequenceActor::SetInitialTimeOfDay

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 243 · prototype

```
UE_API void ADaySequenceActor::SetInitialTimeOfDay(float InHours)
```

[Разбор связанной реализации](symbols-0231.md#sym-230103)

Комментарий исходника

```
Set the initial time of day in game time in hours.

This is currently intentionally not exposed to Blueprint since
this property can only be realized by rebuilding the root sequence.

@param InHours initial time of day.
```

<a id="sym-230676"></a>

## ADaySequenceActor::GetTimeOfDay

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 251 · prototype

```
UE_API float ADaySequenceActor::GetTimeOfDay() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230104)

Комментарий исходника

```
Get the current time of day in hours.

@return float, time in hours
```

<a id="sym-230677"></a>

## ADaySequenceActor::GetApparentTimeOfDay

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 260 · prototype

```
UE_API float ADaySequenceActor::GetApparentTimeOfDay() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230105)

Комментарий исходника

```
Get the current apparent time of day in hours.
This is distinct from the actual time of day in that it is affected by static time and the day interp curve.

@return float, time in hours
```

<a id="sym-230678"></a>

## ADaySequenceActor::GetTargetApparentTimeOfDay

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 270 · prototype

```
UE_API float ADaySequenceActor::GetTargetApparentTimeOfDay() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230106)

Комментарий исходника

```
Get the current target apparent time of day in hours.
This is distinct from apparent time of day in that it is only capturing the target time of static time contributors.
The target time is determined by the highest priority static time contributor independent of blend weight. Multiple
contributors at the same priority will return the average of their target times.

@return float, time in hours
```

<a id="sym-230679"></a>

## ADaySequenceActor::SetTimeOfDay

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 278 · prototype

```
UE_API bool ADaySequenceActor::SetTimeOfDay(float InHours)
```

[Разбор связанной реализации](symbols-0231.md#sym-230107)

Комментарий исходника

```
Set the current time of day in hours (server only).

@param InHours time of day in hours
```

<a id="sym-230680"></a>

## ADaySequenceActor::Play

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 282 · prototype

```
UE_API void ADaySequenceActor::Play()
```

[Разбор связанной реализации](symbols-0231.md#sym-230115)

Комментарий исходника

```
Resume playback of the sequence.
```

<a id="sym-230681"></a>

## ADaySequenceActor::Pause

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 286 · prototype

```
UE_API void ADaySequenceActor::Pause()
```

[Разбор связанной реализации](symbols-0231.md#sym-230116)

Комментарий исходника

```
Pause playback of the sequence.
```

<a id="sym-230682"></a>

## ADaySequenceActor::IsPlaying

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 290 · prototype

```
UE_API bool ADaySequenceActor::IsPlaying() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230117)

Комментарий исходника

```
@return true if the sequence is playing.
```

<a id="sym-230683"></a>

## ADaySequenceActor::IsPaused

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 294 · prototype

```
UE_API bool ADaySequenceActor::IsPaused() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230118)

Комментарий исходника

```
@return true if the sequence is paused.
```

<a id="sym-230684"></a>

## ADaySequenceActor::HasStaticTimeOfDay

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 300 · prototype

```
UE_API bool ADaySequenceActor::HasStaticTimeOfDay() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230108)

Комментарий исходника

```
Check whether this day sequence actor has a static (fixed) time-of-day
```

<a id="sym-230685"></a>

## ADaySequenceActor::GetStaticTimeOfDay

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 306 · prototype

```
UE_API float ADaySequenceActor::GetStaticTimeOfDay() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230109)

Комментарий исходника

```
Get this day sequence actor's static (fixed) time-of-day, or GetTimeOfDay() if it doesn't have one
```

<a id="sym-230686"></a>

## ADaySequenceActor::RegisterStaticTimeContributor

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 308 · prototype

```
UE_API void ADaySequenceActor::RegisterStaticTimeContributor(const UE::DaySequence::FStaticTimeContributor & NewContributor) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230110)

<a id="sym-230687"></a>

## ADaySequenceActor::UnregisterStaticTimeContributor

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 309 · prototype

```
UE_API void ADaySequenceActor::UnregisterStaticTimeContributor(const UObject * InUserObject) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230111)

<a id="sym-230688"></a>

## ADaySequenceActor::RegisterBindingResolveFunction

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 311 · prototype

```
UE_API void ADaySequenceActor::RegisterBindingResolveFunction(FMovieSceneSequenceID SequenceID,FGuid Guid,TFunction<bool (TArray<UObject *,TInlineAllocator<1>> &)> InFunction)
```

[Разбор связанной реализации](symbols-0231.md#sym-230113)

<a id="sym-230689"></a>

## ADaySequenceActor::UnregisterBindingResolveFunction

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 312 · prototype

```
UE_API void ADaySequenceActor::UnregisterBindingResolveFunction(FMovieSceneSequenceID SequenceID,FGuid Guid=FGuid ())
```

[Разбор связанной реализации](symbols-0231.md#sym-230114)

<a id="sym-230690"></a>

## ADaySequenceActor::GetCameraModifierManager

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 314 · function

```
UDaySequenceCameraModifierManager * ADaySequenceActor::GetCameraModifierManager()
```

AST · строки 314–314

```
314 Возвращает CameraModifierManager
```

<a id="sym-230691"></a>

## ADaySequenceActor::GetRootSequence

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 316 · prototype

```
UE_API UDaySequence * ADaySequenceActor::GetRootSequence() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230119)

<a id="sym-230692"></a>

## ADaySequenceActor::UpdateRootSequence

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 327 · prototype

```
UE_API void ADaySequenceActor::UpdateRootSequence(EUpdateRootSequenceMode Mode=EUpdateRootSequenceMode::Update)
```

[Разбор связанной реализации](symbols-0231.md#sym-230120)

<a id="sym-230693"></a>

## ADaySequenceActor::UpdateRootSequenceOnTick

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 329 · prototype

```
UE_API void ADaySequenceActor::UpdateRootSequenceOnTick(EUpdateRootSequenceMode Mode=EUpdateRootSequenceMode::Update)
```

[Разбор связанной реализации](symbols-0231.md#sym-230122)

<a id="sym-230694"></a>

## ADaySequenceActor::HasValidRootSequence

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 332 · prototype

```
UE_API bool ADaySequenceActor::HasValidRootSequence() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230088)

<a id="sym-230695"></a>

## ADaySequenceActor::RootSequenceHasValidSections

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 333 · prototype

```
UE_API bool ADaySequenceActor::RootSequenceHasValidSections() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230089)

<a id="sym-230696"></a>

## ADaySequenceActor::DECLARE_EVENT

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 336 · function

```
ADaySequenceActor::DECLARE_EVENT(ADaySequenceActor,FOnRootSequenceChanged)
```

Границы Ctags · строки 336–337

```
337 Возвращает OnPostRootSequenceChanged
```

<a id="sym-230697"></a>

## ADaySequenceActor::GetOnPreRootSequenceChanged

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 338 · function

```
FOnRootSequenceChanged & ADaySequenceActor::GetOnPreRootSequenceChanged()
```

Границы Ctags · строки 338–338

```
338 Возвращает OnPreRootSequenceChanged
```

<a id="sym-230698"></a>

## ADaySequenceActor::DECLARE_EVENT_OneParam

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 348 · function

```
ADaySequenceActor::DECLARE_EVENT_OneParam(ADaySequenceActor,FOnPostInitializeDaySequences,FSubSectionPreserveMap *)
```

Границы Ctags · строки 348–349

```
349 Возвращает OnPostInitializeDaySequences
```

<a id="sym-230699"></a>

## ADaySequenceActor::DECLARE_EVENT

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 356 · function

```
ADaySequenceActor::DECLARE_EVENT(ADaySequenceActor,FOnDaySequenceUpdate)
```

Границы Ctags · строки 356–357

```
357 Возвращает OnDaySequenceUpdate
```

<a id="sym-230700"></a>

## ADaySequenceActor::InvalidateMuteStates

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 359 · prototype

```
UE_API void ADaySequenceActor::InvalidateMuteStates() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230090)

<a id="sym-230701"></a>

## ADaySequenceActor::DECLARE_EVENT_OneParam

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 365 · function

```
ADaySequenceActor::DECLARE_EVENT_OneParam(ADaySequenceActor,FOnDebugLevelChanged,int32)
```

Границы Ctags · строки 365–366

```
366 Возвращает OnDebugLevelChanged
```

<a id="sym-230702"></a>

## ADaySequenceActor::GetDebugLevel

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 367 · function

```
int32 ADaySequenceActor::GetDebugLevel() const
```

AST · строки 367–367

```
367 Возвращает CachedDebugLevel
```

<a id="sym-230703"></a>

## ADaySequenceActor::IsDebugCategoryRegistered

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 369 · prototype

```
UE_API bool ADaySequenceActor::IsDebugCategoryRegistered(const FName & Category) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230124)

<a id="sym-230704"></a>

## ADaySequenceActor::RegisterDebugCategory

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 370 · prototype

```
UE_API void ADaySequenceActor::RegisterDebugCategory(const FName & Category,UE::DaySequence::FDebugCategoryDrawFunction DrawFunction)
```

[Разбор связанной реализации](symbols-0231.md#sym-230125)

<a id="sym-230705"></a>

## ADaySequenceActor::RegisterDebugEntry

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 372 · prototype

```
UE_API void ADaySequenceActor::RegisterDebugEntry(const TWeakPtr<UE::DaySequence::FDaySequenceDebugEntry> & DebugEntry,const FName & Category)
```

[Разбор связанной реализации](symbols-0231.md#sym-230126)

<a id="sym-230706"></a>

## ADaySequenceActor::UnregisterDebugEntry

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 373 · prototype

```
UE_API void ADaySequenceActor::UnregisterDebugEntry(const TWeakPtr<UE::DaySequence::FDaySequenceDebugEntry> & DebugEntry,const FName & Category)
```

[Разбор связанной реализации](symbols-0231.md#sym-230127)

<a id="sym-230707"></a>

## ADaySequenceActor::OnShowDebugInfoDrawFunction

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 376 · prototype

```
UE_API void ADaySequenceActor::OnShowDebugInfoDrawFunction(UCanvas * Canvas,TArray<TSharedPtr<TMap<FString,FString>>> & Entries,const FString & Category)
```

[Разбор связанной реализации](symbols-0231.md#sym-230128)

Комментарий исходника

```
This will be called once per category and is passed the data for all entries associated with this category
```

<a id="sym-230708"></a>

## ADaySequenceActor::UpdateSubSectionTimeScale

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 383 · prototype

```
UE_API void ADaySequenceActor::UpdateSubSectionTimeScale(UMovieSceneSubSection * InSubSection) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230076)

Комментарий исходника

```
Normalizes a subsection's timescale and frame range to the root sequence such
that the subsection's sequence represents a full day cycle.
```

<a id="sym-230709"></a>

## ADaySequenceActor::GetOrInstantiateConditionTag

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 392 · prototype

```
UE_API TObjectPtr<UDaySequenceConditionTag> ADaySequenceActor::GetOrInstantiateConditionTag(const TSubclassOf<UDaySequenceConditionTag> & ConditionClass)
```

[Разбор связанной реализации](symbols-0231.md#sym-230137)

Комментарий исходника

```
Returns a TObjectPtr which is valid if ConditionTagClass is a subclass of UDaySequenceConditionTag and nullptr otherwise.
```

<a id="sym-230710"></a>

## ADaySequenceActor::EvaluateSequenceConditions

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 395 · prototype

```
UE_API bool ADaySequenceActor::EvaluateSequenceConditions(bool bInitialMuteState,const FDaySequenceConditionSet::FConditionValueMap & InConditions)
```

[Разбор связанной реализации](symbols-0231.md#sym-230139)

Комментарий исходника

```
Called to evaluate a particular set of conditions. Instantiates conditions if necessary. TODO: remove bInitialMuteState
```

<a id="sym-230711"></a>

## ADaySequenceActor::BindToConditionCallbacks

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 398 · prototype

```
UE_API void ADaySequenceActor::BindToConditionCallbacks(UObject * LifetimeObject,const FDaySequenceConditionSet::FConditionValueMap & InConditions,const TFunction<void (void)> & InFunction)
```

[Разбор связанной реализации](symbols-0231.md#sym-230140)

Комментарий исходника

```
Called to register InFunction as a callback for instances matching InConditions with a lifetime equivalent to LifetimeObject.
```

<a id="sym-230712"></a>

## ADaySequenceActor::HandleConditionReinstanced

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 401 · prototype

```
UE_API void ADaySequenceActor::HandleConditionReinstanced(const FCoreUObjectDelegates::FReplacementObjectMap & OldToNewInstanceMap)
```

[Разбор связанной реализации](symbols-0231.md#sym-230141)

<a id="sym-230713"></a>

## ADaySequenceActor::PostLoad

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 406 · prototype

```
UE_API void ADaySequenceActor::PostLoad()
```

[Разбор связанной реализации](symbols-0231.md#sym-230043)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-230714"></a>

## ADaySequenceActor::BeginDestroy

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 407 · prototype

```
UE_API void ADaySequenceActor::BeginDestroy()
```

[Разбор связанной реализации](symbols-0231.md#sym-230044)

<a id="sym-230715"></a>

## ADaySequenceActor::PostEditChangeProperty

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 409 · prototype

```
UE_API void ADaySequenceActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0231.md#sym-230057)

<a id="sym-230716"></a>

## ADaySequenceActor::PostInitializeComponents

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 414 · prototype

```
UE_API void ADaySequenceActor::PostInitializeComponents()
```

[Разбор связанной реализации](symbols-0231.md#sym-230035)

Комментарий исходника

```
~ Begin AActor interface
```

<a id="sym-230717"></a>

## ADaySequenceActor::BeginPlay

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 415 · prototype

```
UE_API void ADaySequenceActor::BeginPlay()
```

[Разбор связанной реализации](symbols-0231.md#sym-230045)

<a id="sym-230718"></a>

## ADaySequenceActor::EndPlay

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 416 · prototype

```
UE_API void ADaySequenceActor::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0231.md#sym-230046)

<a id="sym-230719"></a>

## ADaySequenceActor::RewindForReplay

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 417 · prototype

```
UE_API void ADaySequenceActor::RewindForReplay()
```

[Разбор связанной реализации](symbols-0231.md#sym-230047)

<a id="sym-230720"></a>

## ADaySequenceActor::Destroyed

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 418 · prototype

```
UE_API void ADaySequenceActor::Destroyed()
```

[Разбор связанной реализации](symbols-0231.md#sym-230048)

<a id="sym-230721"></a>

## ADaySequenceActor::Serialize

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 419 · prototype

```
UE_API void ADaySequenceActor::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0231.md#sym-230049)

<a id="sym-230722"></a>

## ADaySequenceActor::CanChangeIsSpatiallyLoadedFlag

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 422 · function

```
bool ADaySequenceActor::CanChangeIsSpatiallyLoadedFlag() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 422–422

```
422 Возвращает false
```

<a id="sym-230723"></a>

## ADaySequenceActor::OnConstruction

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 426 · prototype

```
UE_API void ADaySequenceActor::OnConstruction(const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0231.md#sym-230036)

<a id="sym-230724"></a>

## ADaySequenceActor::Tick

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 428 · prototype

```
UE_API void ADaySequenceActor::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0231.md#sym-230037)

<a id="sym-230725"></a>

## ADaySequenceActor::ShouldTickIfViewportsOnly

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 429 · prototype

```
UE_API bool ADaySequenceActor::ShouldTickIfViewportsOnly() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230038)

<a id="sym-230726"></a>

## ADaySequenceActor::RetrieveBindingOverrides

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 433 · prototype

```
UE_API bool ADaySequenceActor::RetrieveBindingOverrides(const FGuid & InBindingId,FMovieSceneSequenceID InSequenceID,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230050)

Комментарий исходника

```
~ Begin IMovieScenePlaybackClient interface
```

<a id="sym-230727"></a>

## ADaySequenceActor::GetInstanceData

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 434 · prototype

```
UE_API UObject * ADaySequenceActor::GetInstanceData() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230051)

<a id="sym-230728"></a>

## ADaySequenceActor::GetIsReplicatedPlayback

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 435 · prototype

```
UE_API bool ADaySequenceActor::GetIsReplicatedPlayback() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230052)

<a id="sym-230729"></a>

## ADaySequenceActor::WarpEvaluationRange

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 436 · prototype

```
UE_API void ADaySequenceActor::WarpEvaluationRange(FMovieSceneEvaluationRange & InOutRange) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230091)

<a id="sym-230730"></a>

## ADaySequenceActor::GetObjectPickerProxy

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 441 · prototype

```
UE_API TSharedPtr<FStructOnScope> ADaySequenceActor::GetObjectPickerProxy(TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-0231.md#sym-230053)

Комментарий исходника

```
~ Begin IMovieSceneBindingOwnerInterface
```

<a id="sym-230731"></a>

## ADaySequenceActor::UpdateObjectFromProxy

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 442 · prototype

```
UE_API void ADaySequenceActor::UpdateObjectFromProxy(FStructOnScope & Proxy,IPropertyHandle & ObjectPropertyHandle)
```

[Разбор связанной реализации](symbols-0231.md#sym-230054)

<a id="sym-230732"></a>

## ADaySequenceActor::RetrieveOwnedSequence

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 443 · prototype

```
UE_API UMovieSceneSequence * ADaySequenceActor::RetrieveOwnedSequence() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230055)

<a id="sym-230733"></a>

## ADaySequenceActor::InitializePlayer

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 448 · prototype

```
UE_API void ADaySequenceActor::InitializePlayer()
```

[Разбор связанной реализации](symbols-0231.md#sym-230062)

Комментарий исходника

```
Initialize SequencePlayer with transient root sequence
```

<a id="sym-230734"></a>

## ADaySequenceActor::InitializeRootSequence

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 449 · prototype

```
UE_API void ADaySequenceActor::InitializeRootSequence()
```

[Разбор связанной реализации](symbols-0231.md#sym-230063)

<a id="sym-230735"></a>

## ADaySequenceActor::SetRootSequencePlaybackRange

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 450 · prototype

```
UE_API void ADaySequenceActor::SetRootSequencePlaybackRange()
```

[Разбор связанной реализации](symbols-0231.md#sym-230064)

<a id="sym-230736"></a>

## ADaySequenceActor::GetBasePlayRate

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 453 · prototype

```
UE_API float ADaySequenceActor::GetBasePlayRate() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230065)

Комментарий исходника

```
Returns the rate required for the player to have a duration of TimePerCycle
```

<a id="sym-230737"></a>

## ADaySequenceActor::GetBaseDuration

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 456 · prototype

```
UE_API float ADaySequenceActor::GetBaseDuration() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230066)

Комментарий исходника

```
Returns the duration in hours of the player if its rate is 1
```

<a id="sym-230738"></a>

## ADaySequenceActor::GetSequencePlayerInternal

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 459 · prototype

```
UE_API UDaySequencePlayer * ADaySequenceActor::GetSequencePlayerInternal() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230039)

Комментарий исходника

```
Internal getter that validates the player.
```

<a id="sym-230739"></a>

## ADaySequenceActor::MarkDaySequences

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 469 · prototype

```
UE_API bool ADaySequenceActor::MarkDaySequences(FSubSectionPreserveMap * SectionsToPreserve)
```

[Разбор связанной реализации](symbols-0231.md#sym-230067)

Комментарий исходника

```
Determines if subsection initialization is necessary or not by verifying all sections in SubSections exist in this map.
If they do, we keep all existing subsections. If not, we remove existing subsections and call InitializeDaySequences().

@param SectionsToPreserve A map of RootSequence subsections that allows sequence providers to mark if their cached subsections should be kept or removed.
@return Returns true if we need to remove all sections and reinitialize, false if we can keep all existing sections and bypass initialization.
```

<a id="sym-230740"></a>

## ADaySequenceActor::InitializeDaySequences

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 477 · prototype

```
UE_API void ADaySequenceActor::InitializeDaySequences()
```

[Разбор связанной реализации](symbols-0231.md#sym-230068)

Комментарий исходника

```
Called by InitializeRootSequence.
By default this will initialize sequences in DaySequenceCollection.
Non-collection sequences should be initialized in an override of this function in order to be properly inspected by the debug overlay.
```

<a id="sym-230741"></a>

## ADaySequenceActor::InitializeDaySequence

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 479 · prototype

```
UE_API UMovieSceneSubSection * ADaySequenceActor::InitializeDaySequence(const FDaySequenceCollectionEntry & SequenceAsset)
```

[Разбор связанной реализации](symbols-0231.md#sym-230069)

<a id="sym-230742"></a>

## ADaySequenceActor::GetPlaybackSettings

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 482 · prototype

```
UE_API FMovieSceneSequencePlaybackSettings ADaySequenceActor::GetPlaybackSettings(const UDaySequence * Sequence) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230123)

Комментарий исходника

```
Compute PlaybackSettings from day cycle properties
```

<a id="sym-230743"></a>

## ADaySequenceActor::OnSequencePlayerUpdate

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 484 · prototype

```
UE_API void ADaySequenceActor::OnSequencePlayerUpdate(const UDaySequencePlayer & Player,FFrameTime CurrentTime,FFrameTime PreviousTime)
```

[Разбор связанной реализации](symbols-0231.md#sym-230077)

<a id="sym-230744"></a>

## ADaySequenceActor::SequencePlayerUpdated

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 485 · prototype

```
UE_API void ADaySequenceActor::SequencePlayerUpdated(float CurrentTime,float PreviousTime)
```

[Разбор связанной реализации](symbols-0231.md#sym-230079)

<a id="sym-230745"></a>

## ADaySequenceActor::GetInterpCurveTimeOfDay

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 487 · prototype

```
UE_API float ADaySequenceActor::GetInterpCurveTimeOfDay(float Time) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230112)

<a id="sym-230746"></a>

## ADaySequenceActor::GetOverrideInitialTimeOfDay

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 538 · prototype

```
UE_API bool ADaySequenceActor::GetOverrideInitialTimeOfDay() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230083)

<a id="sym-230747"></a>

## ADaySequenceActor::SetOverrideInitialTimeOfDay

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 539 · prototype

```
UE_API void ADaySequenceActor::SetOverrideInitialTimeOfDay(bool bNewOverrideInitialTimeOfDay)
```

[Разбор связанной реализации](symbols-0231.md#sym-230084)

<a id="sym-230748"></a>

## ADaySequenceActor::SetOverrideInitialTimeOfDay

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 542 · prototype

```
UE_API void ADaySequenceActor::SetOverrideInitialTimeOfDay(bool bNewOverrideInitialTimeOfDay,float OverrideInitialTimeOfDay)
```

[Разбор связанной реализации](symbols-0231.md#sym-230085)

Комментарий исходника

```
Variant of SetOverrideInitialTimeOfDay that will update TimeOfDayPreview if necessary.
```

<a id="sym-230749"></a>

## ADaySequenceActor::GetOverrideRunDayCycle

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 544 · prototype

```
UE_API bool ADaySequenceActor::GetOverrideRunDayCycle() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230086)

<a id="sym-230750"></a>

## ADaySequenceActor::SetOverrideRunDayCycle

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 545 · prototype

```
UE_API void ADaySequenceActor::SetOverrideRunDayCycle(bool bNewOverrideRunDayCycle)
```

[Разбор связанной реализации](symbols-0231.md#sym-230087)

<a id="sym-230751"></a>

## ADaySequenceActor::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 547 · prototype

```
ADaySequenceActor::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnOverrideInitialTimeOfDayChanged,bool,float)
```

Явное объявление · строки 547–547

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnOverrideInitialTimeOfDayChanged,bool,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-230752"></a>

## ADaySequenceActor::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 550 · prototype

```
ADaySequenceActor::DECLARE_MULTICAST_DELEGATE_OneParam(FOnOverrideRunDayCycleChanged,bool)
```

Явное объявление · строки 550–550

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnOverrideRunDayCycleChanged,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-230753"></a>

## ADaySequenceActor::StartDaySequenceUpdateTimer

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 627 · prototype

```
UE_API void ADaySequenceActor::StartDaySequenceUpdateTimer()
```

[Разбор связанной реализации](symbols-0231.md#sym-230080)

Комментарий исходника

```
Starts a timer that will broadcast OnDaySequenceUpdate when the sequence player is paused.
```

<a id="sym-230754"></a>

## ADaySequenceActor::StopDaySequenceUpdateTimer

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 631 · prototype

```
UE_API void ADaySequenceActor::StopDaySequenceUpdateTimer()
```

[Разбор связанной реализации](symbols-0231.md#sym-230082)

Комментарий исходника

```
Stops the timer that was started by DaySequenceUpdateTimerHandle.
```

<a id="sym-230755"></a>

## ADaySequenceActor::OnShowDebugInfo

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 634 · prototype

```
UE_API void ADaySequenceActor::OnShowDebugInfo(AHUD * HUD,UCanvas * Canvas,const FDebugDisplayInfo & DisplayInfo,float & YL,float & YPos)
```

[Разбор связанной реализации](symbols-0231.md#sym-230130)

<a id="sym-230756"></a>

## ENUM_CLASS_FLAGS

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActor.h, строка 657 · prototype

```
ENUM_CLASS_FLAGS(ADaySequenceActor::EUpdateRootSequenceMode)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-230757"></a>

## FDaySequenceActorSpawner::CreateObjectSpawner

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActorSpawner.h, строка 12 · prototype

```
UE_API TSharedRef<IMovieSceneObjectSpawner> FDaySequenceActorSpawner::CreateObjectSpawner()
```

[Разбор связанной реализации](symbols-0231.md#sym-230143)

<a id="sym-230758"></a>

## FDaySequenceActorSpawner::GetSupportedTemplateType

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActorSpawner.h, строка 15 · prototype

```
UE_API UClass * FDaySequenceActorSpawner::GetSupportedTemplateType() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230144)

Комментарий исходника

```
IMovieSceneObjectSpawner interface
```

<a id="sym-230759"></a>

## FDaySequenceActorSpawner::SpawnObject

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActorSpawner.h, строка 16 · prototype

```
UE_API UObject * FDaySequenceActorSpawner::SpawnObject(FMovieSceneSpawnable & Spawnable,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-0231.md#sym-230145)

<a id="sym-230760"></a>

## FDaySequenceActorSpawner::DestroySpawnedObject

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceActorSpawner.h, строка 17 · prototype

```
UE_API void FDaySequenceActorSpawner::DestroySpawnedObject(UObject & Object)
```

[Разбор связанной реализации](symbols-0231.md#sym-230146)

<a id="sym-230761"></a>

## FDaySequenceBindingReference::FDaySequenceBindingReference

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceBindingReference.h, строка 31 · function

```
FDaySequenceBindingReference::FDaySequenceBindingReference()
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-230762"></a>

## FDaySequenceBindingReference::FDaySequenceBindingReference

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceBindingReference.h, строка 36 · prototype

```
FDaySequenceBindingReference::FDaySequenceBindingReference(UObject * InObject,UObject * InContext)
```

[Разбор связанной реализации](symbols-0231.md#sym-230147)

Комментарий исходника

```
Construct a new binding reference from an object, and a given context (expected to be either a UWorld, or an AActor)
```

<a id="sym-230763"></a>

## FDaySequenceBindingReference::DefaultRootBinding

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceBindingReference.h, строка 41 · prototype

```
FDaySequenceBindingReference FDaySequenceBindingReference::DefaultRootBinding()
```

[Разбор связанной реализации](symbols-0231.md#sym-230148)

Комментарий исходника

```
Construct a new binding that always resolves to the day sequence actor
```

<a id="sym-230764"></a>

## FDaySequenceBindingReference::SpecializedBinding

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceBindingReference.h, строка 46 · prototype

```
FDaySequenceBindingReference FDaySequenceBindingReference::SpecializedBinding(EDaySequenceBindingReferenceSpecialization Specialization)
```

[Разбор связанной реализации](symbols-0231.md#sym-230149)

Комментарий исходника

```
Construct a new binding that always resolves based on specialization type. This is highly context specific.
```

<a id="sym-230765"></a>

## FDaySequenceBindingReference::Resolve

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceBindingReference.h, строка 54 · prototype

```
UObject * FDaySequenceBindingReference::Resolve(UObject * InContext) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230150)

Комментарий исходника

```
Resolve this reference within the specified context

@param InContext		The context to resolve the binding within. Either a UWorld, ULevel (when playing in an instanced level) or an AActor where this binding relates to an actor component
@return The object (usually an Actor or an ActorComponent).
```

<a id="sym-230766"></a>

## FDaySequenceBindingReference::operator ==

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceBindingReference.h, строка 59 · prototype

```
bool FDaySequenceBindingReference::operator ==(const FDaySequenceBindingReference & Other) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230151)

Комментарий исходника

```
Check whether this binding reference is equal to the specified object
```

<a id="sym-230767"></a>

## FDaySequenceBindingReference::GetSpecialization

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceBindingReference.h, строка 61 · function

```
EDaySequenceBindingReferenceSpecialization FDaySequenceBindingReference::GetSpecialization() const
```

AST · строки 61–61

```
61 Возвращает Specialization
```

<a id="sym-230768"></a>

## FDaySequenceBindingReference::PerformLegacyFixup

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceBindingReference.h, строка 68 · prototype

```
void FDaySequenceBindingReference::PerformLegacyFixup()
```

[Разбор связанной реализации](symbols-0231.md#sym-230152)

Комментарий исходника

```
Perform legacy data fixup as part of PostLoad
```

<a id="sym-230769"></a>

## FDaySequenceBindingReferences::HasBinding

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceBindingReference.h, строка 117 · prototype

```
bool FDaySequenceBindingReferences::HasBinding(const FGuid & ObjectId) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230153)

Комментарий исходника

```
Check whether this map has a binding for the specified object id
@return true if this map contains a binding for the id, false otherwise
```

<a id="sym-230770"></a>

## FDaySequenceBindingReferences::RemoveBinding

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceBindingReference.h, строка 124 · prototype

```
void FDaySequenceBindingReferences::RemoveBinding(const FGuid & ObjectId)
```

[Разбор связанной реализации](symbols-0231.md#sym-230158)

Комментарий исходника

```
Remove a binding for the specified ID

@param ObjectId	The ID to remove
```

<a id="sym-230771"></a>

## FDaySequenceBindingReferences::RemoveObjects

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceBindingReference.h, строка 133 · prototype

```
void FDaySequenceBindingReferences::RemoveObjects(const FGuid & ObjectId,const TArray<UObject * > & InObjects,UObject * InContext)
```

[Разбор связанной реализации](symbols-0231.md#sym-230159)

Комментарий исходника

```
Remove specific object references

@param ObjectId	The ID to remove
@param InObjects The objects to remove
@param InContext A context in which InObject resides (either a UWorld, or an AActor)
```

<a id="sym-230772"></a>

## FDaySequenceBindingReferences::RemoveInvalidObjects

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceBindingReference.h, строка 141 · prototype

```
void FDaySequenceBindingReferences::RemoveInvalidObjects(const FGuid & ObjectId,UObject * InContext)
```

[Разбор связанной реализации](symbols-0231.md#sym-230160)

Комментарий исходника

```
Remove specific object references that do not resolve

@param ObjectId	The ID to remove
@param InContext A context in which InObject resides (either a UWorld, or an AActor)
```

<a id="sym-230773"></a>

## FDaySequenceBindingReferences::AddBinding

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceBindingReference.h, строка 150 · prototype

```
void FDaySequenceBindingReferences::AddBinding(const FGuid & ObjectId,UObject * InObject,UObject * InContext)
```

[Разбор связанной реализации](symbols-0231.md#sym-230154)

Комментарий исходника

```
Add a binding for the specified ID

@param ObjectId	The ID to associate the object with
@param InObject	The object to associate
@param InContext	A context in which InObject resides (either a UWorld, or an AActor)
```

<a id="sym-230774"></a>

## FDaySequenceBindingReferences::AddDefaultBinding

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceBindingReference.h, строка 158 · prototype

```
void FDaySequenceBindingReferences::AddDefaultBinding(const FGuid & ObjectId)
```

[Разбор связанной реализации](symbols-0231.md#sym-230155)

Комментарий исходника

```
Adds a default binding that always resolves to the day sequence actor.
Prefer using AddSpecializedBinding with the Root specialization.

@param ObjectId	The ID to associate the object with
```

<a id="sym-230775"></a>

## FDaySequenceBindingReferences::AddSpecializedBinding

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceBindingReference.h, строка 166 · prototype

```
void FDaySequenceBindingReferences::AddSpecializedBinding(const FGuid & ObjectId,EDaySequenceBindingReferenceSpecialization Specialization)
```

[Разбор связанной реализации](symbols-0231.md#sym-230156)

Комментарий исходника

```
Adds a specialized binding. 

@param ObjectId	The ID to associate the object with
@param Specialization The type of specialized binding to create
```

<a id="sym-230776"></a>

## FDaySequenceBindingReferences::FindSpecializedBinding

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceBindingReference.h, строка 175 · prototype

```
FGuid FDaySequenceBindingReferences::FindSpecializedBinding(EDaySequenceBindingReferenceSpecialization Specialization) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230157)

<a id="sym-230777"></a>

## FDaySequenceBindingReferences::ResolveBinding

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceBindingReference.h, строка 184 · prototype

```
void FDaySequenceBindingReferences::ResolveBinding(const FGuid & ObjectId,UObject * InContext,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230161)

Комментарий исходника

```
Resolve a binding for the specified ID using a given context

@param ObjectId					The ID to associate the object with
@param InContext					A context in which InObject resides
@param OutObjects				Array to populate with resolved object bindings
```

<a id="sym-230778"></a>

## FDaySequenceBindingReferences::GetBoundAnimInstances

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceBindingReference.h, строка 189 · function

```
const TSet<FGuid> & FDaySequenceBindingReferences::GetBoundAnimInstances() const
```

Границы Ctags · строки 189–192

```
191 Возвращает AnimSequenceInstances
```

<a id="sym-230779"></a>

## FDaySequenceBindingReferences::RemoveInvalidBindings

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceBindingReference.h, строка 199 · prototype

```
void FDaySequenceBindingReferences::RemoveInvalidBindings(const TSet<FGuid> & ValidBindingIDs)
```

[Разбор связанной реализации](symbols-0231.md#sym-230162)

Комментарий исходника

```
Filter out any bindings that do not match the specified set of GUIDs

@param ValidBindingIDs A set of GUIDs that are considered valid. Anything references not matching these will be removed.
```

<a id="sym-230780"></a>

## FDaySequenceBindingReferences::PerformLegacyFixup

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceBindingReference.h, строка 206 · prototype

```
void FDaySequenceBindingReferences::PerformLegacyFixup()
```

[Разбор связанной реализации](symbols-0231.md#sym-230163)

Комментарий исходника

```
Perform legacy data fixup as part of PostLoad
```

<a id="sym-230781"></a>

## UDaySequenceCameraModifierManager::GetCameraModifier

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceCameraModifier.h, строка 27 · prototype

```
UCameraModifier * UDaySequenceCameraModifierManager::GetCameraModifier(APlayerController * InPC)
```

[Разбор связанной реализации](symbols-0231.md#sym-230164)

<a id="sym-230782"></a>

## UDaySequenceCameraModifierManager::GetEditorCameraModifier

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceCameraModifier.h, строка 30 · prototype

```
UCameraModifier * UDaySequenceCameraModifierManager::GetEditorCameraModifier()
```

[Разбор связанной реализации](symbols-0231.md#sym-230165)

<a id="sym-230783"></a>

## UDaySequenceCameraModifierManager::UpdateEditorPreview

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceCameraModifier.h, строка 31 · prototype

```
void UDaySequenceCameraModifierManager::UpdateEditorPreview() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230166)

<a id="sym-230784"></a>

## UDaySequenceCameraModifierManager::ResetEditorPreview

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceCameraModifier.h, строка 32 · function

```
void UDaySequenceCameraModifierManager::ResetEditorPreview()
```

Выполняет присваивание EditorCameraModiferPreview из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–32

```
32 Записывает в EditorCameraModiferPreview значение nullptr
```

<a id="sym-230785"></a>

## UDaySequenceCameraModifier::GetSettings

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceCameraModifier.h, строка 59 · function

```
const FPostProcessSettings & UDaySequenceCameraModifier::GetSettings() const
```

Границы Ctags · строки 59–59

```
59 Возвращает Settings
```

<a id="sym-230786"></a>

## UDaySequenceCameraModifier::ModifyPostProcess

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceCameraModifier.h, строка 72 · function

```
void UDaySequenceCameraModifier::ModifyPostProcess(float DeltaTime,float & PostProcessBlendWeight,FPostProcessSettings & PostProcessSettings)
```

AST · строки 72–76

```
74 Записывает в PostProcessBlendWeight значение 1.f
75 Записывает в PostProcessSettings значение Settings
```

<a id="sym-230787"></a>

## FDaySequenceCollectionEntry::FDaySequenceCollectionEntry

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceCollectionAsset.h, строка 19 · function

```
FDaySequenceCollectionEntry::FDaySequenceCollectionEntry(UDaySequence * InDaySequence=nullptr)
```

AST · строки 19–23

```
20 Инициализирует — : Sequence(InDaySequence) , BiasOffset(0) , Conditions(FDaySequenceConditionSet())
23 Пустое тело функции.
```

<a id="sym-230788"></a>

## FDaySequenceCollectionEntry::FDaySequenceCollectionEntry

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceCollectionAsset.h, строка 25 · function

```
FDaySequenceCollectionEntry::FDaySequenceCollectionEntry(TObjectPtr<UDaySequence> InDaySequence)
```

AST · строки 25–27

```
26 Инициализирует — : FDaySequenceCollectionEntry(InDaySequence.Get())
27 Пустое тело функции.
```

<a id="sym-230789"></a>

## UDaySequenceConditionTag::Initialize

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceConditionTag.h, строка 33 · prototype

```
UE_API void UDaySequenceConditionTag::Initialize()
```

[Разбор связанной реализации](symbols-0231.md#sym-230176)

Комментарий исходника

```
This needs to be called before this condition is expected to function properly.
We do initialization here because there is some uncertainty about which blueprint
functions/events can be safely called while this object is still being constructed.
```

<a id="sym-230790"></a>

## UDaySequenceConditionTag::Evaluate

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceConditionTag.h, строка 37 · prototype

```
UE_API bool UDaySequenceConditionTag::Evaluate() const
```

Явное объявление · строки 37–37

```
37 Событие UDaySequenceConditionTag::Evaluate допускает переопределение в Blueprint. Нативная точка реализации — Evaluate_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0231.md#sym-230177)

<a id="sym-230791"></a>

## UDaySequenceConditionTag::GetConditionName

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceConditionTag.h, строка 39 · prototype

```
UE_API FString UDaySequenceConditionTag::GetConditionName() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230178)

<a id="sym-230792"></a>

## UDaySequenceConditionTag::GetInitializationPhase

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceConditionTag.h, строка 40 · prototype

```
UE_API EDaySequenceConditionTagInitializationPhase UDaySequenceConditionTag::GetInitializationPhase() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230179)

<a id="sym-230793"></a>

## UDaySequenceConditionTag::DECLARE_MULTICAST_DELEGATE

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceConditionTag.h, строка 42 · prototype

```
UDaySequenceConditionTag::DECLARE_MULTICAST_DELEGATE(FOnConditionValueChanged)
```

Явное объявление · строки 42–42

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConditionValueChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-230794"></a>

## UDaySequenceConditionTag::GetOnConditionValueChanged

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceConditionTag.h, строка 43 · function

```
FOnConditionValueChanged & UDaySequenceConditionTag::GetOnConditionValueChanged()
```

Границы Ctags · строки 43–43

```
43 Возвращает OnConditionValueChanged
```

<a id="sym-230795"></a>

## UDaySequenceConditionTag::GetWorld

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceConditionTag.h, строка 45 · prototype

```
UE_API UWorld * UDaySequenceConditionTag::GetWorld() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230180)

<a id="sym-230796"></a>

## UDaySequenceConditionTag::SetupOnConditionValueChanged

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceConditionTag.h, строка 55 · prototype

```
UE_API void UDaySequenceConditionTag::SetupOnConditionValueChanged() const
```

Явное объявление · строки 55–55

```
55 Событие UDaySequenceConditionTag::SetupOnConditionValueChanged допускает переопределение в Blueprint. Нативная точка реализации — SetupOnConditionValueChanged_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0231.md#sym-230181)

<a id="sym-230797"></a>

## UDaySequenceConditionTag::BroadcastOnConditionValueChanged

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceConditionTag.h, строка 62 · prototype

```
UE_API void UDaySequenceConditionTag::BroadcastOnConditionValueChanged() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230182)

Комментарий исходника

```
Derived classes should call this function to notify listeners that the underlying condition may have changed.
This will only trigger a broadcast if Evaluate() returns a different value than the last invocation of this function.
```

<a id="sym-230798"></a>

## UDaySequenceDirector::OnCreated

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceDirector.h, строка 26 · prototype

```
UE_API void UDaySequenceDirector::OnCreated()
```

Явное объявление · строки 26–26

```
26 Объявляет событие UDaySequenceDirector::OnCreated для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-230799"></a>

## UDaySequenceDirector::GetRootSequenceTime

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceDirector.h, строка 33 · prototype

```
UE_API FQualifiedFrameTime UDaySequenceDirector::GetRootSequenceTime() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230184)

Комментарий исходника

```
Get the current time for the outermost (root) sequence
@return The current playback position of the root sequence
```

<a id="sym-230800"></a>

## UDaySequenceDirector::GetCurrentTime

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceDirector.h, строка 40 · prototype

```
UE_API FQualifiedFrameTime UDaySequenceDirector::GetCurrentTime() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230185)

Комментарий исходника

```
Get the current time for this director's sub-sequence (or the root sequence, if this is a root sequence director)
@return The current playback position of this director's sequence
```

<a id="sym-230801"></a>

## UDaySequenceDirector::GetBoundObjects

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceDirector.h, строка 49 · prototype

```
UE_API TArray<UObject * > UDaySequenceDirector::GetBoundObjects(FMovieSceneObjectBindingID ObjectBinding)
```

[Разбор связанной реализации](symbols-0231.md#sym-230186)

Комментарий исходника

```
Resolve the bindings inside this sub-sequence that relate to the specified ID
@note: ObjectBinding should be constructed from the same sequence as this Sequence Director's owning Sequence (see the GetSequenceBinding node)

@param ObjectBinding The ID for the object binding inside this sub-sequence or one of its children to resolve
```

<a id="sym-230802"></a>

## UDaySequenceDirector::GetBoundObject

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceDirector.h, строка 59 · prototype

```
UE_API UObject * UDaySequenceDirector::GetBoundObject(FMovieSceneObjectBindingID ObjectBinding)
```

[Разбор связанной реализации](symbols-0231.md#sym-230187)

Комментарий исходника

```
Resolve the first valid binding inside this sub-sequence that relates to the specified ID
@note: ObjectBinding should be constructed from the same sequence as this Sequence Director's owning Sequence (see the GetSequenceBinding node)

@param ObjectBinding The ID for the object binding inside this sub-sequence or one of its children to resolve
```

<a id="sym-230803"></a>

## UDaySequenceDirector::GetBoundActors

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceDirector.h, строка 69 · prototype

```
UE_API TArray<AActor * > UDaySequenceDirector::GetBoundActors(FMovieSceneObjectBindingID ObjectBinding)
```

[Разбор связанной реализации](symbols-0231.md#sym-230188)

Комментарий исходника

```
Resolve the actor bindings inside this sub-sequence that relate to the specified ID
@note: ObjectBinding should be constructed from the same sequence as this Sequence Director's owning Sequence (see the GetSequenceBinding node)

@param ObjectBinding The ID for the object binding inside this sub-sequence or one of its children to resolve
```

<a id="sym-230804"></a>

## UDaySequenceDirector::GetBoundActor

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceDirector.h, строка 79 · prototype

```
UE_API AActor * UDaySequenceDirector::GetBoundActor(FMovieSceneObjectBindingID ObjectBinding)
```

[Разбор связанной реализации](symbols-0231.md#sym-230189)

Комментарий исходника

```
Resolve the first valid Actor binding inside this sub-sequence that relates to the specified ID
@note: ObjectBinding should be constructed from the same sequence as this Sequence Director's owning Sequence (see the GetSequenceBinding node)

@param ObjectBinding The ID for the object binding inside this sub-sequence or one of its children to resolve
```

<a id="sym-230805"></a>

## UDaySequenceDirector::GetSequence

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceDirector.h, строка 85 · prototype

```
UE_API UMovieSceneSequence * UDaySequenceDirector::GetSequence()
```

[Разбор связанной реализации](symbols-0231.md#sym-230190)

Комментарий исходника

```
Get the current sequence that this director is playing back within
```

<a id="sym-230806"></a>

## UDaySequenceDirector::GetWorld

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceDirector.h, строка 89 · prototype

```
UE_API UWorld * UDaySequenceDirector::GetWorld() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230183)

<a id="sym-230807"></a>

## FDaySequenceModifierComponentTickableBase::FDaySequenceModifierComponentTickableBase

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 93 · function

```
FDaySequenceModifierComponentTickableBase::FDaySequenceModifierComponentTickableBase()
```

AST · строки 93–95

```
94 Инициализирует — : FTickableGameObject(ETickableTickType::Never)
95 Пустое тело функции.
```

<a id="sym-230808"></a>

## FDaySequenceModifierComponentTickableBase::UpdateEditorPreview

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 97 · function

```
void FDaySequenceModifierComponentTickableBase::UpdateEditorPreview(float DeltaTime)
```

AST · строки 97–98

```
98 Пустое тело функции.
```

<a id="sym-230809"></a>

## FDaySequenceModifierComponentTickableBase::Tick

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 100 · function

```
void FDaySequenceModifierComponentTickableBase::Tick(float DeltaTime)
```

Передаёт управление UpdateEditorPreview с аргументами DeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 100–105

```
104 Вызывает UpdateEditorPreview(DeltaTime)
```

<a id="sym-230810"></a>

## UDaySequenceModifierEasingFunction::Initialize

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 126 · prototype

```
void UDaySequenceModifierEasingFunction::Initialize(EEasingFunctionType EasingType)
```

[Разбор связанной реализации](symbols-0231.md#sym-230195)

<a id="sym-230811"></a>

## UDaySequenceModifierEasingFunction::Evaluate

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 128 · prototype

```
float UDaySequenceModifierEasingFunction::Evaluate(float Interp) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230199)

<a id="sym-230812"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 134 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnPostReinitializeSubSequences)
```

Явное объявление · строки 134–134

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPostReinitializeSubSequences). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-230813"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 135 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnPostEnableModifier)
```

Явное объявление · строки 135–135

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPostEnableModifier). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-230814"></a>

## UDaySequenceModifierComponent::UDaySequenceModifierComponent

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 145 · prototype

```
UDaySequenceModifierComponent::UDaySequenceModifierComponent(const FObjectInitializer & Init)
```

[Разбор связанной реализации](symbols-0231.md#sym-230200)

<a id="sym-230815"></a>

## UDaySequenceModifierComponent::SetVolumePreviewLocation

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 148 · prototype

```
void UDaySequenceModifierComponent::SetVolumePreviewLocation(const FVector & Location)
```

[Разбор связанной реализации](symbols-0231.md#sym-230201)

<a id="sym-230816"></a>

## UDaySequenceModifierComponent::SetIsSimulating

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 149 · prototype

```
void UDaySequenceModifierComponent::SetIsSimulating(bool bInIsSimulating)
```

[Разбор связанной реализации](symbols-0231.md#sym-230202)

<a id="sym-230817"></a>

## UDaySequenceModifierComponent::BindToDaySequenceActor

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 157 · prototype

```
void UDaySequenceModifierComponent::BindToDaySequenceActor(ADaySequenceActor * DaySequenceActor)
```

[Разбор связанной реализации](symbols-0231.md#sym-230213)

Комментарий исходника

```
Bind this component to the specified day sequence actor.
Will not add our overrides to the sub-sequence until EnableModifier is called.
```

<a id="sym-230818"></a>

## UDaySequenceModifierComponent::UnbindFromDaySequenceActor

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 164 · prototype

```
void UDaySequenceModifierComponent::UnbindFromDaySequenceActor()
```

[Разбор связанной реализации](symbols-0231.md#sym-230217)

Комментарий исходника

```
Unbind this component from its day sequence actor if valid.
Will removes the sub-sequence from the root sequence if it's set up.
```

<a id="sym-230819"></a>

## UDaySequenceModifierComponent::EnableComponent

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 170 · prototype

```
void UDaySequenceModifierComponent::EnableComponent()
```

[Разбор связанной реализации](symbols-0231.md#sym-230221)

Комментарий исходника

```
Enable this component.
```

<a id="sym-230820"></a>

## UDaySequenceModifierComponent::DisableComponent

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 177 · prototype

```
void UDaySequenceModifierComponent::DisableComponent()
```

[Разбор связанной реализации](symbols-0231.md#sym-230222)

Комментарий исходника

```
Disable this component.
Will remove the sub-sequence from the root sequence if it's set up.
```

<a id="sym-230821"></a>

## UDaySequenceModifierComponent::ReinitializeSubSequences

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 184 · prototype

```
void UDaySequenceModifierComponent::ReinitializeSubSequences()
```

[Разбор связанной реализации](symbols-0231.md#sym-230228)

Комментарий исходника

```
Rebuilds this component's subsections in the root sequence from the current UserDaySequence/DaySequenceCollections.
Call after swapping collection assets at runtime.
```

<a id="sym-230822"></a>

## UDaySequenceModifierComponent::SetUserDaySequence

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 187 · prototype

```
void UDaySequenceModifierComponent::SetUserDaySequence(UDaySequence * InDaySequence)
```

[Разбор связанной реализации](symbols-0231.md#sym-230239)

Комментарий исходника

```
Sets the user day sequence. This must be a user created asset.
```

<a id="sym-230823"></a>

## UDaySequenceModifierComponent::GetUserDaySequence

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 188 · prototype

```
UDaySequence * UDaySequenceModifierComponent::GetUserDaySequence() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230240)

<a id="sym-230824"></a>

## UDaySequenceModifierComponent::SetTransientSequence

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 191 · prototype

```
void UDaySequenceModifierComponent::SetTransientSequence(UDaySequence * InDaySequence)
```

[Разбор связанной реализации](symbols-0231.md#sym-230241)

Комментарий исходника

```
Sets a user specified transient sequence.
```

<a id="sym-230825"></a>

## UDaySequenceModifierComponent::GetTransientSequence

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 192 · prototype

```
UDaySequence * UDaySequenceModifierComponent::GetTransientSequence() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230242)

<a id="sym-230826"></a>

## UDaySequenceModifierComponent::SetDayNightCycle

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 195 · prototype

```
void UDaySequenceModifierComponent::SetDayNightCycle(EDayNightCycleMode NewMode)
```

[Разбор связанной реализации](symbols-0231.md#sym-230243)

Комментарий исходника

```
Sets the Day Night Cycle mode. This will reenable the component.
```

<a id="sym-230827"></a>

## UDaySequenceModifierComponent::GetDayNightCycle

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 196 · prototype

```
EDayNightCycleMode UDaySequenceModifierComponent::GetDayNightCycle() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230244)

<a id="sym-230828"></a>

## UDaySequenceModifierComponent::SetBias

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 198 · prototype

```
void UDaySequenceModifierComponent::SetBias(int32 NewBias)
```

[Разбор связанной реализации](symbols-0231.md#sym-230245)

<a id="sym-230829"></a>

## UDaySequenceModifierComponent::GetBias

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 199 · prototype

```
int32 UDaySequenceModifierComponent::GetBias() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230246)

<a id="sym-230830"></a>

## UDaySequenceModifierComponent::SetDayNightCycleTime

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 201 · prototype

```
void UDaySequenceModifierComponent::SetDayNightCycleTime(float Time)
```

[Разбор связанной реализации](symbols-0231.md#sym-230247)

<a id="sym-230831"></a>

## UDaySequenceModifierComponent::GetDayNightCycleTime

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 202 · prototype

```
float UDaySequenceModifierComponent::GetDayNightCycleTime() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230248)

<a id="sym-230832"></a>

## UDaySequenceModifierComponent::SetMode

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 204 · prototype

```
void UDaySequenceModifierComponent::SetMode(EDaySequenceModifierMode NewMode)
```

[Разбор связанной реализации](symbols-0231.md#sym-230249)

<a id="sym-230833"></a>

## UDaySequenceModifierComponent::GetMode

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 205 · prototype

```
EDaySequenceModifierMode UDaySequenceModifierComponent::GetMode() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230250)

<a id="sym-230834"></a>

## UDaySequenceModifierComponent::SetBlendPolicy

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 207 · prototype

```
void UDaySequenceModifierComponent::SetBlendPolicy(EDaySequenceModifierUserBlendPolicy NewPolicy)
```

[Разбор связанной реализации](symbols-0231.md#sym-230251)

<a id="sym-230835"></a>

## UDaySequenceModifierComponent::GetBlendPolicy

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 208 · prototype

```
EDaySequenceModifierUserBlendPolicy UDaySequenceModifierComponent::GetBlendPolicy() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230252)

<a id="sym-230836"></a>

## UDaySequenceModifierComponent::SetBlendTime

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 211 · prototype

```
void UDaySequenceModifierComponent::SetBlendTime(float TimeInSeconds)
```

[Разбор связанной реализации](symbols-0231.md#sym-230254)

Комментарий исходника

```
Sets the time to blend towards the target weight.
```

<a id="sym-230837"></a>

## UDaySequenceModifierComponent::GetBlendTime

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 212 · prototype

```
float UDaySequenceModifierComponent::GetBlendTime() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230255)

<a id="sym-230838"></a>

## UDaySequenceModifierComponent::SetUserBlendWeight

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 215 · prototype

```
void UDaySequenceModifierComponent::SetUserBlendWeight(float Weight)
```

[Разбор связанной реализации](symbols-0231.md#sym-230256)

Комментарий исходника

```
Sets a custom blend weight for volume based blends. Final weight depends on BlendPolicy.
```

<a id="sym-230839"></a>

## UDaySequenceModifierComponent::GetUserBlendWeight

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 216 · prototype

```
float UDaySequenceModifierComponent::GetUserBlendWeight() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230257)

<a id="sym-230840"></a>

## UDaySequenceModifierComponent::SetBlendTarget

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 220 · prototype

```
void UDaySequenceModifierComponent::SetBlendTarget(APlayerController * InActor)
```

[Разбор связанной реализации](symbols-0231.md#sym-230253)

Комментарий исходника

```
Sets the blend target to use when in Volume mode.
```

<a id="sym-230841"></a>

## UDaySequenceModifierComponent::GetBlendWeight

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 224 · prototype

```
float UDaySequenceModifierComponent::GetBlendWeight() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230260)

Комментарий исходника

```
Get the current blend weight.
```

<a id="sym-230842"></a>

## UDaySequenceModifierComponent::EmptyVolumeShapeComponents

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 226 · prototype

```
void UDaySequenceModifierComponent::EmptyVolumeShapeComponents()
```

[Разбор связанной реализации](symbols-0231.md#sym-230263)

<a id="sym-230843"></a>

## UDaySequenceModifierComponent::AddVolumeShapeComponent

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 227 · prototype

```
void UDaySequenceModifierComponent::AddVolumeShapeComponent(const FComponentReference & InShapeReference)
```

[Разбор связанной реализации](symbols-0231.md#sym-230264)

<a id="sym-230844"></a>

## UDaySequenceModifierComponent::GetVolumeShapeComponents

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 228 · prototype

```
TArray<UShapeComponent * > UDaySequenceModifierComponent::GetVolumeShapeComponents() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230259)

<a id="sym-230845"></a>

## UDaySequenceModifierComponent::GetOnPostEnableModifier

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 230 · prototype

```
FOnPostEnableModifier & UDaySequenceModifierComponent::GetOnPostEnableModifier()
```

[Разбор связанной реализации](symbols-0231.md#sym-230265)

<a id="sym-230846"></a>

## UDaySequenceModifierComponent::PostLoad

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 233 · prototype

```
void UDaySequenceModifierComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0231.md#sym-230210)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-230847"></a>

## UDaySequenceModifierComponent::BeginPlay

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 237 · prototype

```
void UDaySequenceModifierComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-0231.md#sym-230211)

Комментарий исходника

```
~ Begin UActorComponent interface
```

<a id="sym-230848"></a>

## UDaySequenceModifierComponent::EndPlay

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 238 · prototype

```
void UDaySequenceModifierComponent::EndPlay(EEndPlayReason::Type Reason)
```

[Разбор связанной реализации](symbols-0231.md#sym-230212)

<a id="sym-230849"></a>

## UDaySequenceModifierComponent::OnRegister

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 239 · prototype

```
void UDaySequenceModifierComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0231.md#sym-230207)

<a id="sym-230850"></a>

## UDaySequenceModifierComponent::OnUnregister

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 240 · prototype

```
void UDaySequenceModifierComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0231.md#sym-230208)

<a id="sym-230851"></a>

## UDaySequenceModifierComponent::UpdateEditorPreview

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 245 · prototype

```
void UDaySequenceModifierComponent::UpdateEditorPreview(float DeltaTime)
```

[Разбор связанной реализации](symbols-0231.md#sym-230203)

Комментарий исходника

```
~ Begin FTickableGameObject interface
```

<a id="sym-230852"></a>

## UDaySequenceModifierComponent::GetStatId

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 246 · prototype

```
TStatId UDaySequenceModifierComponent::GetStatId() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230204)

<a id="sym-230853"></a>

## UDaySequenceModifierComponent::GetTickableTickType

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 247 · prototype

```
ETickableTickType UDaySequenceModifierComponent::GetTickableTickType() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230205)

<a id="sym-230854"></a>

## UDaySequenceModifierComponent::IsTickableWhenPaused

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 248 · function

```
bool UDaySequenceModifierComponent::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 248–248

```
248 Возвращает true
```

<a id="sym-230855"></a>

## UDaySequenceModifierComponent::IsTickableInEditor

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 249 · function

```
bool UDaySequenceModifierComponent::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 249–249

```
249 Возвращает true
```

<a id="sym-230856"></a>

## UDaySequenceModifierComponent::IsTickable

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 250 · function

```
bool UDaySequenceModifierComponent::IsTickable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 250–250

```
250 Возвращает true
```

<a id="sym-230857"></a>

## UDaySequenceModifierComponent::PostEditChangeProperty

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 253 · prototype

```
void UDaySequenceModifierComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0231.md#sym-230206)

<a id="sym-230858"></a>

## UDaySequenceModifierComponent::EnableModifier

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 259 · prototype

```
void UDaySequenceModifierComponent::EnableModifier()
```

[Разбор связанной реализации](symbols-0231.md#sym-230223)

Комментарий исходника

```
Enable the modifier by enabling its subsection (creating it if necessary) in the Root Sequence.
```

<a id="sym-230859"></a>

## UDaySequenceModifierComponent::DisableModifier

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 262 · prototype

```
void UDaySequenceModifierComponent::DisableModifier()
```

[Разбор связанной реализации](symbols-0231.md#sym-230224)

Комментарий исходника

```
Disable the modifier by disabling its subsection.
```

<a id="sym-230860"></a>

## UDaySequenceModifierComponent::CanBeEnabled

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 264 · prototype

```
bool UDaySequenceModifierComponent::CanBeEnabled() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230220)

<a id="sym-230861"></a>

## UDaySequenceModifierComponent::SetInitialTimeOfDay

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 266 · prototype

```
void UDaySequenceModifierComponent::SetInitialTimeOfDay()
```

[Разбор связанной реализации](symbols-0231.md#sym-230225)

<a id="sym-230862"></a>

## UDaySequenceModifierComponent::InvalidateMuteStates

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 269 · prototype

```
void UDaySequenceModifierComponent::InvalidateMuteStates() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230266)

Комментарий исходника

```
Called to properly update the mute states of all managed subsections.
```

<a id="sym-230863"></a>

## UDaySequenceModifierComponent::DaySequenceUpdate

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 382 · prototype

```
void UDaySequenceModifierComponent::DaySequenceUpdate()
```

[Разбор связанной реализации](symbols-0231.md#sym-230209)

Комментарий исходника

```
Bound to delegate on the DaySequenceActor that allows all modifiers to do work at appropriate times at the specific actors tick interval.
Effectively a 'tick' function.
```

<a id="sym-230864"></a>

## UDaySequenceModifierComponent::GetBlendPosition

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 388 · prototype

```
bool UDaySequenceModifierComponent::GetBlendPosition(FVector & InPosition) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230258)

Комментарий исходника

```
Get the blend position (handles preview and game world).
@return Returns true if we have a valid blend position and InPosition was set, false if InPosition was not set.
```

<a id="sym-230865"></a>

## UDaySequenceModifierComponent::UpdateInternalBlendWeight

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 394 · prototype

```
float UDaySequenceModifierComponent::UpdateInternalBlendWeight()
```

[Разбор связанной реализации](symbols-0231.md#sym-230261)

Комментарий исходника

```
Updates InternalBlendWeight, the update method is determined by Mode.
@return Returns InternalBlendWeight.
```

<a id="sym-230866"></a>

## UDaySequenceModifierComponent::ReinitializeSubSequence

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 415 · prototype

```
void UDaySequenceModifierComponent::ReinitializeSubSequence(ADaySequenceActor::FSubSectionPreserveMap * SectionsToPreserve)
```

[Разбор связанной реализации](symbols-0231.md#sym-230229)

Комментарий исходника

```
Creates and adds or marks for preserve all subsections that the modifier is responsible for.
Optionally provided a map of all sections that exist in the root sequence to a bool flag used to mark that section as still relevant.
```

<a id="sym-230867"></a>

## UDaySequenceModifierComponent::InitializeDaySequence

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 416 · prototype

```
UMovieSceneSubSection * UDaySequenceModifierComponent::InitializeDaySequence(const FDaySequenceCollectionEntry & SequenceAsset)
```

[Разбор связанной реализации](symbols-0231.md#sym-230230)

<a id="sym-230868"></a>

## UDaySequenceModifierComponent::RemoveSubSequenceTrack

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 417 · prototype

```
void UDaySequenceModifierComponent::RemoveSubSequenceTrack()
```

[Разбор связанной реализации](symbols-0231.md#sym-230218)

<a id="sym-230869"></a>

## UDaySequenceModifierComponent::UpdateCachedExternalShapes

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 419 · prototype

```
void UDaySequenceModifierComponent::UpdateCachedExternalShapes() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230269)

<a id="sym-230870"></a>

## UDaySequenceModifierComponent::OnDebugLevelChanged

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 431 · prototype

```
void UDaySequenceModifierComponent::OnDebugLevelChanged(int32 InDebugLevel)
```

[Разбор связанной реализации](symbols-0231.md#sym-230267)

<a id="sym-230871"></a>

## UDaySequenceModifierComponent::ShouldShowDebugInfo

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceModifierComponent.h, строка 432 · prototype

```
bool UDaySequenceModifierComponent::ShouldShowDebugInfo() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230268)

<a id="sym-230872"></a>

## FDaySequenceSpawnRegister::FDaySequenceSpawnRegister

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceSpawnRegister.h, строка 18 · prototype

```
UE_API FDaySequenceSpawnRegister::FDaySequenceSpawnRegister()
```

[Разбор связанной реализации](symbols-0231.md#sym-230500)

<a id="sym-230873"></a>

## FDaySequenceSpawnRegister::SpawnObject

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceSpawnRegister.h, строка 22 · prototype

```
UE_API UObject * FDaySequenceSpawnRegister::SpawnObject(FMovieSceneSpawnable & Spawnable,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-0231.md#sym-230501)

Комментарий исходника

```
~ FMovieSceneSpawnRegister interface
```

<a id="sym-230874"></a>

## FDaySequenceSpawnRegister::DestroySpawnedObject

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceSpawnRegister.h, строка 23 · prototype

```
UE_API void FDaySequenceSpawnRegister::DestroySpawnedObject(UObject & Object,UMovieSceneSpawnableBindingBase * CustomSpawnableBinding)
```

[Разбор связанной реализации](symbols-0231.md#sym-230502)

<a id="sym-230875"></a>

## FDaySequenceSpawnRegister::CanSpawnObject

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceSpawnRegister.h, строка 26 · prototype

```
UE_API bool FDaySequenceSpawnRegister::CanSpawnObject(UClass * InClass) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230503)

<a id="sym-230876"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceSubsystem.h, строка 15 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnDaySequenceActorSet,ADaySequenceActor *,NewActor)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDaySequenceActorSet,ADaySequenceActor *,NewActor). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-230877"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceSubsystem.h, строка 16 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnDaySequenceActorSetEvent,ADaySequenceActor *)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDaySequenceActorSetEvent,ADaySequenceActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-230878"></a>

## UDaySequenceSubsystem::DoesSupportWorldType

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceSubsystem.h, строка 24 · prototype

```
UE_API bool UDaySequenceSubsystem::DoesSupportWorldType(EWorldType::Type WorldType) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230534)

Комментарий исходника

```
UWorldSubsystem interface
```

<a id="sym-230879"></a>

## UDaySequenceSubsystem::Initialize

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceSubsystem.h, строка 25 · prototype

```
UE_API void UDaySequenceSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0231.md#sym-230535)

<a id="sym-230880"></a>

## UDaySequenceSubsystem::Deinitialize

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceSubsystem.h, строка 26 · prototype

```
UE_API void UDaySequenceSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0231.md#sym-230536)

<a id="sym-230881"></a>

## UDaySequenceSubsystem::GetDaySequenceActor

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceSubsystem.h, строка 29 · prototype

```
UE_API ADaySequenceActor * UDaySequenceSubsystem::GetDaySequenceActor(bool bFindFallbackOnNull=true) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230537)

<a id="sym-230882"></a>

## UDaySequenceSubsystem::SetDaySequenceActor

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceSubsystem.h, строка 32 · prototype

```
UE_API void UDaySequenceSubsystem::SetDaySequenceActor(ADaySequenceActor * InActor)
```

[Разбор связанной реализации](symbols-0231.md#sym-230538)

<a id="sym-230883"></a>

## UDaySequenceSubsystem::OnCheatManagerCreated

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceSubsystem.h, строка 41 · prototype

```
UE_API void UDaySequenceSubsystem::OnCheatManagerCreated(UCheatManager * InCheatManager)
```

[Разбор связанной реализации](symbols-0231.md#sym-230539)

<a id="sym-230884"></a>

## UDaySequenceSubsystem::BroadcastOnDaySequenceActorSet

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceSubsystem.h, строка 45 · prototype

```
void UDaySequenceSubsystem::BroadcastOnDaySequenceActorSet(ADaySequenceActor * InActor) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230541)

Комментарий исходника

```
Utility function that broadcasts both OnDaySequenceActorSet and OnDaySequenceActorSetEvent.
```

<a id="sym-230885"></a>

## FDaySequenceTime::FDaySequenceTime

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceTime.h, строка 17 · prototype

```
FDaySequenceTime::FDaySequenceTime(int32 InHours=0,int32 InMinutes=0,int32 InSeconds=0)
```

[Разбор связанной реализации](symbols-0231.md#sym-230542)

<a id="sym-230886"></a>

## FDaySequenceTime::operator ==

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceTime.h, строка 19 · prototype

```
bool FDaySequenceTime::operator ==(const FDaySequenceTime & RHS) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230543)

<a id="sym-230887"></a>

## FDaySequenceTime::operator !=

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceTime.h, строка 20 · prototype

```
bool FDaySequenceTime::operator !=(const FDaySequenceTime & RHS) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230544)

<a id="sym-230888"></a>

## FDaySequenceTime::ToHours

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceTime.h, строка 22 · prototype

```
float FDaySequenceTime::ToHours() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230545)

<a id="sym-230889"></a>

## FDaySequenceTime::ToSeconds

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceTime.h, строка 23 · prototype

```
float FDaySequenceTime::ToSeconds() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230546)

<a id="sym-230890"></a>

## FDaySequenceTime::FromHours

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceTime.h, строка 25 · prototype

```
FDaySequenceTime FDaySequenceTime::FromHours(float InHours)
```

[Разбор связанной реализации](symbols-0231.md#sym-230547)

<a id="sym-230891"></a>

## FDaySequenceTime::FromSeconds

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceTime.h, строка 26 · prototype

```
FDaySequenceTime FDaySequenceTime::FromSeconds(float InSeconds)
```

[Разбор связанной реализации](symbols-0231.md#sym-230548)

<a id="sym-230892"></a>

## FDaySequenceTime::ToString

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceTime.h, строка 28 · function

```
FString FDaySequenceTime::ToString(bool bForceSignDisplay=false) const
```

AST · строки 28–38

```
30 Объявляет — const bool bHasNegativeComponent = Hours < 0 || Minutes < 0 || Seconds < 0;
31 Объявляет — const TCHAR* SignText = bHasNegativeComponent ? TEXT("- ") : bForceSignDisplay ? TEXT("+ ") : TEXT("");
34 Объявляет — TStringBuilder<34> Builder;
35 Вызывает Builder.Appendf(TEXT("%s%02d:%02d:%02d"), SignText, FMath::Abs(Hours), FMath::Abs(Minutes), FMath::Abs(Seconds))
37 Возвращает Builder.ToString()
```

<a id="sym-230893"></a>

## UDaySequenceTrack::UDaySequenceTrack

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceTrack.h, строка 13 · prototype

```
UDaySequenceTrack::UDaySequenceTrack(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0231.md#sym-230549)

<a id="sym-230894"></a>

## UDaySequenceTrack::CreateNewSection

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceTrack.h, строка 15 · prototype

```
UMovieSceneSection * UDaySequenceTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-0231.md#sym-230550)

<a id="sym-230895"></a>

## UDaySequenceTrack::GetDisplayName

Plugins/Experimental/DaySequence/Source/DaySequence/Public/DaySequenceTrack.h, строка 18 · prototype

```
FText UDaySequenceTrack::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230551)

<a id="sym-230896"></a>

## IDaySequenceModule::RegisterObjectSpawner

Plugins/Experimental/DaySequence/Source/DaySequence/Public/IDaySequenceModule.h, строка 16 · prototype

```
FDelegateHandle IDaySequenceModule::RegisterObjectSpawner(FOnCreateMovieSceneObjectSpawner InOnCreateMovieSceneObjectSpawner)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-230897"></a>

## IDaySequenceModule::GenerateObjectSpawners

Plugins/Experimental/DaySequence/Source/DaySequence/Public/IDaySequenceModule.h, строка 19 · prototype

```
void IDaySequenceModule::GenerateObjectSpawners(TArray<TSharedRef<IMovieSceneObjectSpawner>> & OutSpawners) const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-230898"></a>

## IDaySequenceModule::UnregisterObjectSpawner

Plugins/Experimental/DaySequence/Source/DaySequence/Public/IDaySequenceModule.h, строка 22 · prototype

```
void IDaySequenceModule::UnregisterObjectSpawner(FDelegateHandle InHandle)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-230899"></a>

## UE::DaySequence::FOverrideUpdateIntervalHandle::FOverrideUpdateIntervalHandle

Plugins/Experimental/DaySequence/Source/DaySequence/Public/IDaySequencePlayer.h, строка 18 · prototype

```
UE_API UE::DaySequence::FOverrideUpdateIntervalHandle::FOverrideUpdateIntervalHandle(UDaySequencePlayer * InPlayer)
```

[Разбор связанной реализации](symbols-0231.md#sym-230289)

<a id="sym-230900"></a>

## UE::DaySequence::FOverrideUpdateIntervalHandle::~FOverrideUpdateIntervalHandle

Plugins/Experimental/DaySequence/Source/DaySequence/Public/IDaySequencePlayer.h, строка 19 · prototype

```
UE_API UE::DaySequence::FOverrideUpdateIntervalHandle::~FOverrideUpdateIntervalHandle()
```

[Разбор связанной реализации](symbols-0231.md#sym-230290)

<a id="sym-230901"></a>

## UE::DaySequence::FOverrideUpdateIntervalHandle::StartOverriding

Plugins/Experimental/DaySequence/Source/DaySequence/Public/IDaySequencePlayer.h, строка 21 · prototype

```
UE_API void UE::DaySequence::FOverrideUpdateIntervalHandle::StartOverriding()
```

[Разбор связанной реализации](symbols-0231.md#sym-230291)

<a id="sym-230902"></a>

## UE::DaySequence::FOverrideUpdateIntervalHandle::StopOverriding

Plugins/Experimental/DaySequence/Source/DaySequence/Public/IDaySequencePlayer.h, строка 22 · prototype

```
UE_API void UE::DaySequence::FOverrideUpdateIntervalHandle::StopOverriding()
```

[Разбор связанной реализации](symbols-0231.md#sym-230292)

<a id="sym-230903"></a>

## IDaySequencePlayer::Pause

Plugins/Experimental/DaySequence/Source/DaySequence/Public/IDaySequencePlayer.h, строка 35 · prototype

```
void IDaySequencePlayer::Pause()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-230904"></a>

## IDaySequencePlayer::HasEverEvaluated

Plugins/Experimental/DaySequence/Source/DaySequence/Public/IDaySequencePlayer.h, строка 37 · prototype

```
bool IDaySequencePlayer::HasEverEvaluated() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-230905"></a>

## IDaySequencePlayer::GetCurrentTime

Plugins/Experimental/DaySequence/Source/DaySequence/Public/IDaySequencePlayer.h, строка 39 · prototype

```
FQualifiedFrameTime IDaySequencePlayer::GetCurrentTime() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-230906"></a>

## IDaySequencePlayer::GetDuration

Plugins/Experimental/DaySequence/Source/DaySequence/Public/IDaySequencePlayer.h, строка 41 · prototype

```
FQualifiedFrameTime IDaySequencePlayer::GetDuration() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-230907"></a>

## IDaySequencePlayer::GetCurrentNumLoops

Plugins/Experimental/DaySequence/Source/DaySequence/Public/IDaySequencePlayer.h, строка 43 · prototype

```
int32 IDaySequencePlayer::GetCurrentNumLoops() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-230908"></a>

## IDaySequencePlayer::SetIgnorePlaybackReplication

Plugins/Experimental/DaySequence/Source/DaySequence/Public/IDaySequencePlayer.h, строка 45 · prototype

```
void IDaySequencePlayer::SetIgnorePlaybackReplication(bool bState)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-230909"></a>

## IDaySequencePlayer::GetOverrideUpdateIntervalHandle

Plugins/Experimental/DaySequence/Source/DaySequence/Public/IDaySequencePlayer.h, строка 47 · prototype

```
TSharedPtr<UE::DaySequence::FOverrideUpdateIntervalHandle> IDaySequencePlayer::GetOverrideUpdateIntervalHandle()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-230910"></a>

## UE::DaySequence::GetComponentByName

Plugins/Experimental/DaySequence/Source/DaySequence/Public/ProceduralDaySequence.h, строка 21 · function

```
T * UE::DaySequence::GetComponentByName(AActor * InActor,FName Name)
```

AST · строки 21–32

```
23 Перебор — for (T* Component : TInlineComponentArray<T*>(InActor))
25   Если (Component->GetFName() == Name)
27     Возвращает Component
31 Возвращает nullptr
```

<a id="sym-230911"></a>

## FProceduralDaySequence::~FProceduralDaySequence

Plugins/Experimental/DaySequence/Source/DaySequence/Public/ProceduralDaySequence.h, строка 45 · prototype

```
FProceduralDaySequence::~FProceduralDaySequence()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-230912"></a>

## FProceduralDaySequence::GetSequence

Plugins/Experimental/DaySequence/Source/DaySequence/Public/ProceduralDaySequence.h, строка 47 · prototype

```
UE_API UDaySequence * FProceduralDaySequence::GetSequence(ADaySequenceActor * InActor)
```

[Разбор связанной реализации](symbols-0231.md#sym-230552)

<a id="sym-230913"></a>

## FProceduralDaySequence::BuildSequence

Plugins/Experimental/DaySequence/Source/DaySequence/Public/ProceduralDaySequence.h, строка 54 · function

```
void FProceduralDaySequence::BuildSequence(UProceduralDaySequenceBuilder * InBuilder)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-230914"></a>

## UProceduralDaySequenceBuilder::Initialize

Plugins/Experimental/DaySequence/Source/DaySequence/Public/ProceduralDaySequenceBuilder.h, строка 39 · prototype

```
UE_API UDaySequence * UProceduralDaySequenceBuilder::Initialize(ADaySequenceActor * InActor,UDaySequence * InitialSequence=nullptr,bool bClearInitialSequence=true)
```

[Разбор связанной реализации](symbols-0231.md#sym-230557)

Комментарий исходника

```
Initialize the procedural sequence and set the TargetActor for this builder.

@param InActor The target DaySequenceActor that will be animated by the generated sequence.
@param InitialSequence Optional sequence that this builder can operate on instead of allocating a new sequence.
@param bClearInitialSequence If true, calls ClearKeys().
@return The sequence which will be modified when calling SetActiveBoundObject and the Add*Key(s) functions.
```

<a id="sym-230915"></a>

## UProceduralDaySequenceBuilder::IsInitialized

Plugins/Experimental/DaySequence/Source/DaySequence/Public/ProceduralDaySequenceBuilder.h, строка 43 · prototype

```
UE_API bool UProceduralDaySequenceBuilder::IsInitialized() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230558)

Комментарий исходника

```
Returns true Initialize has been called with a valid actor.
```

<a id="sym-230916"></a>

## UProceduralDaySequenceBuilder::SetActiveBoundObject

Plugins/Experimental/DaySequence/Source/DaySequence/Public/ProceduralDaySequenceBuilder.h, строка 47 · prototype

```
UE_API void UProceduralDaySequenceBuilder::SetActiveBoundObject(UObject * InObject)
```

[Разбор связанной реализации](symbols-0231.md#sym-230559)

Комментарий исходника

```
Prepare the builder to begin adding keys animating properties on InObject.
```

<a id="sym-230917"></a>

## UProceduralDaySequenceBuilder::AddBoolOverride

Plugins/Experimental/DaySequence/Source/DaySequence/Public/ProceduralDaySequenceBuilder.h, строка 53 · prototype

```
UE_API void UProceduralDaySequenceBuilder::AddBoolOverride(FName PropertyName,bool Value)
```

[Разбор связанной реализации](symbols-0231.md#sym-230560)

<a id="sym-230918"></a>

## UProceduralDaySequenceBuilder::AddBoolKey

Plugins/Experimental/DaySequence/Source/DaySequence/Public/ProceduralDaySequenceBuilder.h, строка 55 · prototype

```
UE_API void UProceduralDaySequenceBuilder::AddBoolKey(FName PropertyName,float Key,bool Value)
```

[Разбор связанной реализации](symbols-0231.md#sym-230561)

<a id="sym-230919"></a>

## UProceduralDaySequenceBuilder::AddBoolKey

Plugins/Experimental/DaySequence/Source/DaySequence/Public/ProceduralDaySequenceBuilder.h, строка 56 · prototype

```
UE_API void UProceduralDaySequenceBuilder::AddBoolKey(FName PropertyName,const TPair<float,bool> & KeyValue)
```

[Разбор связанной реализации](symbols-0231.md#sym-230562)

<a id="sym-230920"></a>

## UProceduralDaySequenceBuilder::AddBoolKeys

Plugins/Experimental/DaySequence/Source/DaySequence/Public/ProceduralDaySequenceBuilder.h, строка 57 · prototype

```
UE_API void UProceduralDaySequenceBuilder::AddBoolKeys(FName PropertyName,const TArray<TPair<float,bool>> & KeysAndValues)
```

[Разбор связанной реализации](symbols-0231.md#sym-230563)

<a id="sym-230921"></a>

## UProceduralDaySequenceBuilder::AddScalarOverride

Plugins/Experimental/DaySequence/Source/DaySequence/Public/ProceduralDaySequenceBuilder.h, строка 61 · prototype

```
UE_API void UProceduralDaySequenceBuilder::AddScalarOverride(FName PropertyName,double Value)
```

[Разбор связанной реализации](symbols-0231.md#sym-230564)

<a id="sym-230922"></a>

## UProceduralDaySequenceBuilder::AddScalarKey

Plugins/Experimental/DaySequence/Source/DaySequence/Public/ProceduralDaySequenceBuilder.h, строка 63 · prototype

```
UE_API void UProceduralDaySequenceBuilder::AddScalarKey(FName PropertyName,float Key,double Value,ERichCurveInterpMode InterpMode=RCIM_Cubic)
```

[Разбор связанной реализации](symbols-0231.md#sym-230565)

<a id="sym-230923"></a>

## UProceduralDaySequenceBuilder::AddScalarKey

Plugins/Experimental/DaySequence/Source/DaySequence/Public/ProceduralDaySequenceBuilder.h, строка 64 · prototype

```
UE_API void UProceduralDaySequenceBuilder::AddScalarKey(FName PropertyName,const TPair<float,double> & KeyValue,ERichCurveInterpMode InterpMode=RCIM_Cubic)
```

[Разбор связанной реализации](symbols-0231.md#sym-230566)

<a id="sym-230924"></a>

## UProceduralDaySequenceBuilder::AddScalarKeys

Plugins/Experimental/DaySequence/Source/DaySequence/Public/ProceduralDaySequenceBuilder.h, строка 65 · prototype

```
UE_API void UProceduralDaySequenceBuilder::AddScalarKeys(FName PropertyName,const TArray<TPair<float,double>> & KeysAndValues,ERichCurveInterpMode InterpMode=RCIM_Cubic)
```

[Разбор связанной реализации](symbols-0231.md#sym-230567)

<a id="sym-230925"></a>

## UProceduralDaySequenceBuilder::AddVectorOverride

Plugins/Experimental/DaySequence/Source/DaySequence/Public/ProceduralDaySequenceBuilder.h, строка 69 · prototype

```
UE_API void UProceduralDaySequenceBuilder::AddVectorOverride(FName PropertyName,FVector Value)
```

[Разбор связанной реализации](symbols-0231.md#sym-230568)

<a id="sym-230926"></a>

## UProceduralDaySequenceBuilder::AddVectorKey

Plugins/Experimental/DaySequence/Source/DaySequence/Public/ProceduralDaySequenceBuilder.h, строка 71 · prototype

```
UE_API void UProceduralDaySequenceBuilder::AddVectorKey(FName PropertyName,float Key,FVector Value,ERichCurveInterpMode InterpMode=RCIM_Cubic)
```

[Разбор связанной реализации](symbols-0231.md#sym-230569)

<a id="sym-230927"></a>

## UProceduralDaySequenceBuilder::AddVectorKey

Plugins/Experimental/DaySequence/Source/DaySequence/Public/ProceduralDaySequenceBuilder.h, строка 72 · prototype

```
UE_API void UProceduralDaySequenceBuilder::AddVectorKey(FName PropertyName,const TPair<float,FVector> & KeyValue,ERichCurveInterpMode InterpMode=RCIM_Cubic)
```

[Разбор связанной реализации](symbols-0231.md#sym-230570)

<a id="sym-230928"></a>

## UProceduralDaySequenceBuilder::AddVectorKeys

Plugins/Experimental/DaySequence/Source/DaySequence/Public/ProceduralDaySequenceBuilder.h, строка 73 · prototype

```
UE_API void UProceduralDaySequenceBuilder::AddVectorKeys(FName PropertyName,const TArray<TPair<float,FVector>> & KeysAndValues,ERichCurveInterpMode InterpMode=RCIM_Cubic)
```

[Разбор связанной реализации](symbols-0231.md#sym-230571)

<a id="sym-230929"></a>

## UProceduralDaySequenceBuilder::AddColorOverride

Plugins/Experimental/DaySequence/Source/DaySequence/Public/ProceduralDaySequenceBuilder.h, строка 77 · prototype

```
UE_API void UProceduralDaySequenceBuilder::AddColorOverride(FName PropertyName,FLinearColor Value)
```

[Разбор связанной реализации](symbols-0231.md#sym-230572)

<a id="sym-230930"></a>

## UProceduralDaySequenceBuilder::AddColorKeys

Plugins/Experimental/DaySequence/Source/DaySequence/Public/ProceduralDaySequenceBuilder.h, строка 78 · prototype

```
UE_API void UProceduralDaySequenceBuilder::AddColorKeys(FName PropertyName,const TArray<TPair<float,FLinearColor>> & KeysAndValues,ERichCurveInterpMode InterpMode=RCIM_Cubic)
```

[Разбор связанной реализации](symbols-0231.md#sym-230573)

<a id="sym-230931"></a>

## UProceduralDaySequenceBuilder::AddTransformOverride

Plugins/Experimental/DaySequence/Source/DaySequence/Public/ProceduralDaySequenceBuilder.h, строка 82 · prototype

```
UE_API void UProceduralDaySequenceBuilder::AddTransformOverride(const FTransform & Value)
```

[Разбор связанной реализации](symbols-0231.md#sym-230574)

<a id="sym-230932"></a>

## UProceduralDaySequenceBuilder::AddTransformKey

Plugins/Experimental/DaySequence/Source/DaySequence/Public/ProceduralDaySequenceBuilder.h, строка 83 · prototype

```
UE_API void UProceduralDaySequenceBuilder::AddTransformKey(float Key,const FTransform & Value,ERichCurveInterpMode InterpMode=RCIM_Cubic)
```

[Разбор связанной реализации](symbols-0231.md#sym-230575)

<a id="sym-230933"></a>

## UProceduralDaySequenceBuilder::AddTranslationKey

Plugins/Experimental/DaySequence/Source/DaySequence/Public/ProceduralDaySequenceBuilder.h, строка 85 · prototype

```
UE_API void UProceduralDaySequenceBuilder::AddTranslationKey(float Key,const FVector & Value,ERichCurveInterpMode InterpMode=RCIM_Cubic)
```

[Разбор связанной реализации](symbols-0231.md#sym-230576)

<a id="sym-230934"></a>

## UProceduralDaySequenceBuilder::AddRotationKey

Plugins/Experimental/DaySequence/Source/DaySequence/Public/ProceduralDaySequenceBuilder.h, строка 87 · prototype

```
UE_API void UProceduralDaySequenceBuilder::AddRotationKey(float Key,const FRotator & Value,ERichCurveInterpMode InterpMode=RCIM_Cubic)
```

[Разбор связанной реализации](symbols-0231.md#sym-230577)

<a id="sym-230935"></a>

## UProceduralDaySequenceBuilder::AddScaleKey

Plugins/Experimental/DaySequence/Source/DaySequence/Public/ProceduralDaySequenceBuilder.h, строка 89 · prototype

```
UE_API void UProceduralDaySequenceBuilder::AddScaleKey(float Key,const FVector & Value,ERichCurveInterpMode InterpMode=RCIM_Cubic)
```

[Разбор связанной реализации](symbols-0231.md#sym-230578)

<a id="sym-230936"></a>

## UProceduralDaySequenceBuilder::AddMaterialOverride

Plugins/Experimental/DaySequence/Source/DaySequence/Public/ProceduralDaySequenceBuilder.h, строка 93 · prototype

```
UE_API void UProceduralDaySequenceBuilder::AddMaterialOverride(int32 MaterialIndex,UMaterialInterface * Value)
```

[Разбор связанной реализации](symbols-0231.md#sym-230579)

<a id="sym-230937"></a>

## UProceduralDaySequenceBuilder::AddScalarMaterialParameterOverride

Plugins/Experimental/DaySequence/Source/DaySequence/Public/ProceduralDaySequenceBuilder.h, строка 97 · prototype

```
UE_API void UProceduralDaySequenceBuilder::AddScalarMaterialParameterOverride(FName ParameterName,int32 MaterialIndex,float Value)
```

[Разбор связанной реализации](symbols-0231.md#sym-230580)

<a id="sym-230938"></a>

## UProceduralDaySequenceBuilder::AddScalarMaterialParameterKeys

Plugins/Experimental/DaySequence/Source/DaySequence/Public/ProceduralDaySequenceBuilder.h, строка 98 · prototype

```
UE_API void UProceduralDaySequenceBuilder::AddScalarMaterialParameterKeys(FName ParameterName,int32 MaterialIndex,const TArray<TPair<float,float>> & KeysAndValues)
```

[Разбор связанной реализации](symbols-0231.md#sym-230581)

<a id="sym-230939"></a>

## UProceduralDaySequenceBuilder::AddColorMaterialParameterOverride

Plugins/Experimental/DaySequence/Source/DaySequence/Public/ProceduralDaySequenceBuilder.h, строка 102 · prototype

```
UE_API void UProceduralDaySequenceBuilder::AddColorMaterialParameterOverride(FName ParameterName,int32 MaterialIndex,FLinearColor Value)
```

[Разбор связанной реализации](symbols-0231.md#sym-230582)

<a id="sym-230940"></a>

## UProceduralDaySequenceBuilder::AddColorMaterialParameterKeys

Plugins/Experimental/DaySequence/Source/DaySequence/Public/ProceduralDaySequenceBuilder.h, строка 103 · prototype

```
UE_API void UProceduralDaySequenceBuilder::AddColorMaterialParameterKeys(FName ParameterName,int32 MaterialIndex,const TArray<TPair<float,FLinearColor>> & KeysAndValues)
```

[Разбор связанной реализации](symbols-0231.md#sym-230583)

<a id="sym-230941"></a>

## UProceduralDaySequenceBuilder::AddVisibilityOverride

Plugins/Experimental/DaySequence/Source/DaySequence/Public/ProceduralDaySequenceBuilder.h, строка 107 · prototype

```
UE_API void UProceduralDaySequenceBuilder::AddVisibilityOverride(bool bValue)
```

[Разбор связанной реализации](symbols-0231.md#sym-230584)

<a id="sym-230942"></a>

## UProceduralDaySequenceBuilder::AddVisibilityKeys

Plugins/Experimental/DaySequence/Source/DaySequence/Public/ProceduralDaySequenceBuilder.h, строка 108 · prototype

```
UE_API void UProceduralDaySequenceBuilder::AddVisibilityKeys(const TArray<TPair<float,bool>> & KeysAndValues)
```

[Разбор связанной реализации](symbols-0231.md#sym-230585)

<a id="sym-230943"></a>

## UProceduralDaySequenceBuilder::ClearKeys

Plugins/Experimental/DaySequence/Source/DaySequence/Public/ProceduralDaySequenceBuilder.h, строка 114 · prototype

```
UE_API void UProceduralDaySequenceBuilder::ClearKeys()
```

[Разбор связанной реализации](symbols-0231.md#sym-230586)

<a id="sym-230944"></a>

## UProceduralDaySequenceBuilder::GetOrCreateProceduralBinding

Plugins/Experimental/DaySequence/Source/DaySequence/Public/ProceduralDaySequenceBuilder.h, строка 117 · prototype

```
FGuid UProceduralDaySequenceBuilder::GetOrCreateProceduralBinding(UObject * Object) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230587)

<a id="sym-230945"></a>

## UProceduralDaySequenceBuilder::CreateOrAddOverrideTrack

Plugins/Experimental/DaySequence/Source/DaySequence/Public/ProceduralDaySequenceBuilder.h, строка 120 · prototype

```
TrackType * UProceduralDaySequenceBuilder::CreateOrAddOverrideTrack(FName Name)
```

[Разбор связанной реализации](symbols-0231.md#sym-230588)

<a id="sym-230946"></a>

## UProceduralDaySequenceBuilder::CreateOrAddPropertyOverrideTrack

Plugins/Experimental/DaySequence/Source/DaySequence/Public/ProceduralDaySequenceBuilder.h, строка 123 · prototype

```
TrackType * UProceduralDaySequenceBuilder::CreateOrAddPropertyOverrideTrack(FName Name)
```

[Разбор связанной реализации](symbols-0231.md#sym-230589)

<a id="sym-230947"></a>

## UProceduralDaySequenceBuilder::CreateOrAddPropertyOverrideSection

Plugins/Experimental/DaySequence/Source/DaySequence/Public/ProceduralDaySequenceBuilder.h, строка 126 · prototype

```
SectionType * UProceduralDaySequenceBuilder::CreateOrAddPropertyOverrideSection(FName Name)
```

[Разбор связанной реализации](symbols-0231.md#sym-230590)

<a id="sym-230948"></a>

## FSineSequence::~FSineSequence

Plugins/Experimental/DaySequence/Source/DaySequence/Public/ProceduralSequences/SineSequence.h, строка 19 · prototype

```
FSineSequence::~FSineSequence()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-230949"></a>

## FSineSequence::BuildSequence

Plugins/Experimental/DaySequence/Source/DaySequence/Public/ProceduralSequences/SineSequence.h, строка 46 · prototype

```
UE_API void FSineSequence::BuildSequence(UProceduralDaySequenceBuilder * InBuilder)
```

[Разбор связанной реализации](symbols-0231.md#sym-230591)

<a id="sym-230950"></a>

## FSunAngleSequence::~FSunAngleSequence

Plugins/Experimental/DaySequence/Source/DaySequence/Public/ProceduralSequences/SunAngleSequence.h, строка 19 · prototype

```
FSunAngleSequence::~FSunAngleSequence()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-230951"></a>

## FSunAngleSequence::BuildSequence

Plugins/Experimental/DaySequence/Source/DaySequence/Public/ProceduralSequences/SunAngleSequence.h, строка 26 · prototype

```
UE_API void FSunAngleSequence::BuildSequence(UProceduralDaySequenceBuilder * InBuilder)
```

[Разбор связанной реализации](symbols-0231.md#sym-230592)

<a id="sym-230952"></a>

## FSunPositionSequence::~FSunPositionSequence

Plugins/Experimental/DaySequence/Source/DaySequence/Public/ProceduralSequences/SunPositionSequence.h, строка 19 · prototype

```
FSunPositionSequence::~FSunPositionSequence()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-230953"></a>

## FSunPositionSequence::BuildSequence

Plugins/Experimental/DaySequence/Source/DaySequence/Public/ProceduralSequences/SunPositionSequence.h, строка 44 · prototype

```
UE_API void FSunPositionSequence::BuildSequence(UProceduralDaySequenceBuilder * InBuilder)
```

[Разбор связанной реализации](symbols-0231.md#sym-230594)

<a id="sym-230954"></a>

## UAssetDefinition_DaySequence::GetAssetOpenSupport

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/AssetDefinition_DaySequence.cpp, строка 12 · function

```
FAssetOpenSupport UAssetDefinition_DaySequence::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

Возвращает результат FAssetOpenSupport с аргументами OpenSupportArgs.OpenMethod,OpenSupportArgs.OpenMethod == EAssetOpenMethod::Edit, EToolkitMode::WorldCentric. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает FAssetOpenSupport(OpenSupportArgs.OpenMethod,OpenSupportArgs.OpenMethod == EAssetOpenMethod::Edit, EToolkitMode::WorldCentric)
```

<a id="sym-230955"></a>

## UAssetDefinition_DaySequence::OpenAssets

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/AssetDefinition_DaySequence.cpp, строка 17 · function

```
EAssetCommandResult UAssetDefinition_DaySequence::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 17–41

```
19 Объявляет — UWorld* WorldContext = nullptr;
20 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
22   Если (Context.WorldType == EWorldType::Editor)
24     Записывает в WorldContext значение Context.World()
25     Выходит из ближайшего цикла или switch — break;
29 Если (!ensure(WorldContext))
31   Возвращает EAssetCommandResult::Handled
34 Перебор — for (UDaySequence* DaySequence : OpenArgs.LoadObjects<UDaySequence>())
36   Объявляет — TSharedRef<FDaySequenceEditorToolkit> Toolkit = MakeShareable(new FDaySequenceEditorToolkit(FDaySequenceEditorStyle::Get()));
37   Вызывает Toolkit->Initialize(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, DaySequence)
40 Возвращает EAssetCommandResult::Handled
```

<a id="sym-230956"></a>

## UAssetDefinition_DaySequence::GetAssetDisplayName

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/AssetDefinition_DaySequence.h, строка 17 · function

```
FText UAssetDefinition_DaySequence::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_DaySequence", "Day Sequence". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_DaySequence", "Day Sequence")
```

<a id="sym-230957"></a>

## UAssetDefinition_DaySequence::GetAssetColor

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/AssetDefinition_DaySequence.h, строка 18 · function

```
FLinearColor UAssetDefinition_DaySequence::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(200, 80, 80))
```

<a id="sym-230958"></a>

## UAssetDefinition_DaySequence::GetAssetClass

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/AssetDefinition_DaySequence.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_DaySequence::GetAssetClass() const
```

Возвращает результат UDaySequence::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает UDaySequence::StaticClass()
```

<a id="sym-230959"></a>

## UAssetDefinition_DaySequence::GetAssetCategories

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/AssetDefinition_DaySequence.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_DaySequence::GetAssetCategories() const
```

AST · строки 20–24

```
22 Объявляет — static const auto Categories = { EAssetCategoryPaths::Misc };
23 Возвращает Categories
```

<a id="sym-230960"></a>

## UAssetDefinition_DaySequence::GetAssetOpenSupport

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/AssetDefinition_DaySequence.h, строка 25 · prototype

```
FAssetOpenSupport UAssetDefinition_DaySequence::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230954)

<a id="sym-230961"></a>

## UAssetDefinition_DaySequence::OpenAssets

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/AssetDefinition_DaySequence.h, строка 26 · prototype

```
EAssetCommandResult UAssetDefinition_DaySequence::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0231.md#sym-230955)

<a id="sym-230962"></a>

## UAssetDefinition_DaySequenceCollectionAsset::GetAssetClass

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/AssetDefinition_DaySequenceCollectionAsset.cpp, строка 11 · function

```
TSoftClassPtr<UObject> UAssetDefinition_DaySequenceCollectionAsset::GetAssetClass() const
```

Возвращает результат UDaySequenceCollectionAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает UDaySequenceCollectionAsset::StaticClass()
```

<a id="sym-230963"></a>

## UDaySequenceCollectionAssetFactory::UDaySequenceCollectionAssetFactory

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/AssetDefinition_DaySequenceCollectionAsset.cpp, строка 16 · function

```
UDaySequenceCollectionAssetFactory::UDaySequenceCollectionAssetFactory(const class FObjectInitializer & Obj)
```

AST · строки 16–22

```
17 Инициализирует — : Super(Obj)
19 Записывает в SupportedClass значение UDaySequenceCollectionAsset::StaticClass()
20 Записывает в bEditAfterNew значение true
21 Записывает в bCreateNew значение true
```

<a id="sym-230964"></a>

## UDaySequenceCollectionAssetFactory::FactoryCreateNew

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/AssetDefinition_DaySequenceCollectionAsset.cpp, строка 24 · function

```
UObject * UDaySequenceCollectionAssetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 24–27

```
26 Возвращает NewObject<UDaySequenceCollectionAsset>(InParent, Class, Name, Flags | RF_Transactional, Context)
```

<a id="sym-230965"></a>

## UAssetDefinition_DaySequenceCollectionAsset::GetAssetDisplayName

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/AssetDefinition_DaySequenceCollectionAsset.h, строка 20 · function

```
FText UAssetDefinition_DaySequenceCollectionAsset::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_DaySequenceCollectionAsset", "Day Sequence Collection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_DaySequenceCollectionAsset", "Day Sequence Collection")
```

<a id="sym-230966"></a>

## UAssetDefinition_DaySequenceCollectionAsset::GetAssetColor

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/AssetDefinition_DaySequenceCollectionAsset.h, строка 21 · function

```
FLinearColor UAssetDefinition_DaySequenceCollectionAsset::GetAssetColor() const
```

AST · строки 21–21

```
21 Возвращает FLinearColor(FColor(200, 80, 80))
```

<a id="sym-230967"></a>

## UAssetDefinition_DaySequenceCollectionAsset::GetAssetClass

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/AssetDefinition_DaySequenceCollectionAsset.h, строка 22 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_DaySequenceCollectionAsset::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230962)

<a id="sym-230968"></a>

## UDaySequenceCollectionAssetFactory::UDaySequenceCollectionAssetFactory

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/AssetDefinition_DaySequenceCollectionAsset.h, строка 31 · prototype

```
UE_API UDaySequenceCollectionAssetFactory::UDaySequenceCollectionAssetFactory(const class FObjectInitializer & Obj)
```

[Разбор связанной реализации](symbols-0231.md#sym-230963)

<a id="sym-230969"></a>

## UDaySequenceCollectionAssetFactory::FactoryCreateNew

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/AssetDefinition_DaySequenceCollectionAsset.h, строка 33 · prototype

```
UE_API UObject * UDaySequenceCollectionAssetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0231.md#sym-230964)

<a id="sym-230970"></a>

## DaySequenceActorDetailsLocals::AddAllSubObjectProperties

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorDetails.cpp, строка 16 · function

```
void DaySequenceActorDetailsLocals::AddAllSubObjectProperties(TArray<UObject * > & SubObjects,IDetailCategoryBuilder & Category,TAttribute<EVisibility> Visibility=TAttribute<EVisibility> (EVisibility::Visible))
```

AST · строки 16–38

```
18 Вызывает SubObjects.Remove(nullptr)
19 Если (!SubObjects.Num())
21   Завершает вызов без значения
24 Перебор — for (const FProperty* TestProperty : TFieldRange<FProperty>(SubObjects[0]->GetClass()))
26   Если (TestProperty->HasAnyPropertyFlags(CPF_Edit))
28     Объявляет — const bool bAdvancedDisplay = TestProperty->HasAnyPropertyFlags(CPF_AdvancedDisplay);
29     Объявляет — const EPropertyLocation::Type PropertyLocation = bAdvancedDisplay ? EPropertyLocation::Advanced : EPropertyLocation::Common;
31     Объявляет — IDetailPropertyRow* NewRow = Category.AddExternalObjectProperty(SubObjects, TestProperty->GetFName(), PropertyLocation);
32     Если (NewRow)
34       Вызывает NewRow->Visibility(Visibility)
```

<a id="sym-230971"></a>

## FDaySequenceActorDetails::MakeInstance

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorDetails.cpp, строка 41 · function

```
TSharedRef<IDetailCustomization> FDaySequenceActorDetails::MakeInstance()
```

AST · строки 41–44

```
43 Возвращает MakeShared<FDaySequenceActorDetails>()
```

<a id="sym-230972"></a>

## FDaySequenceActorDetails::CustomizeDetails

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorDetails.cpp, строка 46 · function

```
void FDaySequenceActorDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 46–112

```
50 Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjects = DetailLayout.GetSelectedObjects();
51 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < SelectedObjects.Num(); ++ObjectIndex)
53   Объявляет — const TWeakObjectPtr<UObject>& CurrentObject = SelectedObjects[ObjectIndex];
54   Если (CurrentObject.IsValid())
56     Если (ADaySequenceActor* CurrentDaySequenceActor = Cast<ADaySequenceActor>(CurrentObject.Get()))
58       Записывает в DaySequenceActor значение CurrentDaySequenceActor
59       Выходит из ближайшего цикла или switch — break;
64 Объявляет — TArray<ADaySequenceActor*> DaySequenceActors;
66 Объявляет — TArray<TWeakObjectPtr<>> ObjectPtrs;
67 Вызывает DetailLayout.GetObjectsBeingCustomized(ObjectPtrs)
69 Перебор — for (TWeakObjectPtr<> WeakObj : ObjectPtrs)
71   Если (ADaySequenceActor* Actor = Cast<ADaySequenceActor>(WeakObj.Get()))
73     Вызывает DaySequenceActors.Add(Actor)
78 Вызывает DetailLayout.HideProperty("DefaultComponents")
80 Вызывает DetailLayout.EditCategory("Sequence", NSLOCTEXT("DaySequenceActorDetails", "Sequence", "Sequence"), ECategoryPriority::Important).InitiallyCollapsed(false)
82 Объявляет — IDetailCategoryBuilder& PreviewCategory = DetailLayout.EditCategory("Preview", NSLOCTEXT("DaySequenceActorDetails", "Preview", "Preview"), ECategoryPriority::Important).InitiallyCollapsed(false);
83 Вызывает PreviewCategory.AddProperty(DetailLayout.GetProperty("TimeOfDayPreview"))
84 Операция — PreviewCategory.AddCustomRow(NSLOCTEXT("DaySequenceActorDetails", "PreviewSequenceSlider", "Preview Sequence")) .RowTag("Preview Sequence Slider") [ SNew(SDaySequencePreviewTimeSlider) ]
90 Вызывает DetailLayout.EditCategory("RuntimeDayCycle", NSLOCTEXT("TimeOfActorDetails", "RuntimeDayCycle", "Runtime Day Cycle"), ECategoryPriority::Important).InitiallyCollapsed(false)
92 Объявляет — TArray<UObject*> SubObjects;
94 Объявляет — IDetailCategoryBuilder& BindingOverridesCategory = DetailLayout.EditCategory("BindingOverrides", NSLOCTEXT("TimeOfActorDetails", "BindingOverrides", "Binding Overrides"), ECategoryPriority::Important);
96 Вызывает SubObjects.Reset()
97 Вызывает Algo::Transform(DaySequenceActors, SubObjects, &ADaySequenceActor::BindingOverrides)
98 Вызывает DaySequenceActorDetailsLocals::AddAllSubObjectProperties(SubObjects, BindingOverridesCategory)
102 Вызывает DetailLayout.HideCategory("Environment")
104 Вызывает DetailLayout.HideCategory("Physics")
105 Вызывает DetailLayout.HideCategory("HLOD")
106 Вызывает DetailLayout.HideCategory("Activation")
107 Вызывает DetailLayout.HideCategory("Input")
108 Вызывает DetailLayout.HideCategory("Collision")
109 Вызывает DetailLayout.HideCategory("Actor")
110 Вызывает DetailLayout.HideCategory("Lod")
111 Вызывает DetailLayout.HideCategory("Cooking")
```

<a id="sym-230973"></a>

## FDaySequenceActorDetails::MakeInstance

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorDetails.h, строка 16 · prototype

```
TSharedRef<IDetailCustomization> FDaySequenceActorDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0231.md#sym-230971)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-230974"></a>

## FDaySequenceActorDetails::CustomizeDetails

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorDetails.h, строка 20 · prototype

```
void FDaySequenceActorDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0231.md#sym-230972)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-230975"></a>

## UDaySequenceActorFactory::UDaySequenceActorFactory

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorFactory.cpp, строка 14 · function

```
UDaySequenceActorFactory::UDaySequenceActorFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–19

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в DisplayName значение LOCTEXT("DaySequenceDisplayName", "Day Sequence")
18 Записывает в NewActorClass значение ADaySequenceActor::StaticClass()
```

<a id="sym-230976"></a>

## UDaySequenceActorFactory::CanCreateActorFrom

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorFactory.cpp, строка 21 · function

```
bool UDaySequenceActorFactory::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 21–35

```
23 Если (UActorFactory::CanCreateActorFrom(AssetData, OutErrorMsg))
25   Возвращает true
28 Если (AssetData.IsValid() && !AssetData.IsInstanceOf(UDaySequence::StaticClass()))
30   Записывает в OutErrorMsg значение NSLOCTEXT("CanCreateActor", "NoDaySequenceAsset", "A valid Day sequence asset must be specified.")
31   Возвращает false
34 Возвращает true
```

<a id="sym-230977"></a>

## UDaySequenceActorFactory::SpawnActor

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorFactory.cpp, строка 37 · function

```
AActor * UDaySequenceActorFactory::SpawnActor(UObject * InAsset,ULevel * InLevel,const FTransform & InTransform,const FActorSpawnParameters & InSpawnParams)
```

AST · строки 37–41

```
39 Объявляет — ADaySequenceActor* NewActor = Cast<ADaySequenceActor>(Super::SpawnActor(InAsset, InLevel, InTransform, InSpawnParams));
40 Возвращает NewActor
```

<a id="sym-230978"></a>

## UDaySequenceActorFactory::GetAssetFromActorInstance

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorFactory.cpp, строка 43 · function

```
UObject * UDaySequenceActorFactory::GetAssetFromActorInstance(AActor * Instance)
```

AST · строки 43–53

```
45 Если (const ADaySequenceActor* DaySequenceActor = Cast<ADaySequenceActor>(Instance))
47   Если (DaySequenceActor->DaySequenceCollections.Num() > 0)
49     Возвращает DaySequenceActor->DaySequenceCollections[0]
52 Возвращает nullptr
```

<a id="sym-230979"></a>

## UDaySequenceActorFactory::SpawnActor

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorFactory.h, строка 19 · prototype

```
AActor * UDaySequenceActorFactory::SpawnActor(UObject * InAsset,ULevel * InLevel,const FTransform & InTransform,const FActorSpawnParameters & InSpawnParams)
```

[Разбор связанной реализации](symbols-0231.md#sym-230977)

Комментарий исходника

```
~ Begin UActorFactory Interface
```

<a id="sym-230980"></a>

## UDaySequenceActorFactory::CanCreateActorFrom

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorFactory.h, строка 20 · prototype

```
bool UDaySequenceActorFactory::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-0231.md#sym-230976)

<a id="sym-230981"></a>

## UDaySequenceActorFactory::GetAssetFromActorInstance

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorFactory.h, строка 21 · prototype

```
UObject * UDaySequenceActorFactory::GetAssetFromActorInstance(AActor * ActorInstance)
```

[Разбор связанной реализации](symbols-0231.md#sym-230978)

<a id="sym-230982"></a>

## FDaySequenceActorPreview::~FDaySequenceActorPreview

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.cpp, строка 24 · function

```
FDaySequenceActorPreview::~FDaySequenceActorPreview()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-230983"></a>

## FDaySequenceActorPreview::UpdateActorPreview

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.cpp, строка 28 · function

```
void FDaySequenceActorPreview::UpdateActorPreview()
```

AST · строки 28–61

```
31 Если (GEditor)
33   Если (const UWorld* World = GEditor->GetEditorWorldContext().World())
35     Если (const UDaySequenceSubsystem* DaySubsystem = World->GetSubsystem<UDaySequenceSubsystem>())
37       Если (ADaySequenceActor* NewDayActor = DaySubsystem->GetDaySequenceActor(/* bFindFallbackOnNull */ false); NewDayActor != DaySequenceActor)
39         Если (DaySequenceActor.IsValid())
41           Вызывает DaySequenceActor->OnTimeOfDayPreviewChangedEvent.RemoveAll(this)
42           Вызывает DaySequenceActor->GetOnPreRootSequenceChanged().RemoveAll(this)
43           Вызывает DaySequenceActor->GetOnPostRootSequenceChanged().RemoveAll(this)
46         Если (NewDayActor)
48           Вызывает NewDayActor->OnTimeOfDayPreviewChangedEvent.AddRaw(this, &FDaySequenceActorPreview::OnTimeOfDayPreviewChanged)
49           Вызывает NewDayActor->GetOnPreRootSequenceChanged().AddRaw(this, &FDaySequenceActorPreview::OnPreRootSequenceChanged)
50           Вызывает NewDayActor->GetOnPostRootSequenceChanged().AddRaw(this, &FDaySequenceActorPreview::OnPostRootSequenceChanged)
53         Записывает в DaySequenceActor значение NewDayActor
56         Вызывает ClosePreviewToolkit()
```

<a id="sym-230984"></a>

## FDaySequenceActorPreview::IsValid

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.cpp, строка 63 · function

```
bool FDaySequenceActorPreview::IsValid() const
```

AST · строки 63–66

```
65 Возвращает DaySequenceActor.IsValid() && DaySequenceActor->RootSequenceHasValidSections()
```

<a id="sym-230985"></a>

## FDaySequenceActorPreview::GetPreviewActor

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.cpp, строка 68 · function

```
TWeakObjectPtr<ADaySequenceActor> FDaySequenceActorPreview::GetPreviewActor() const
```

AST · строки 68–71

```
70 Возвращает DaySequenceActor
```

<a id="sym-230986"></a>

## FDaySequenceActorPreview::GetPreviewSequencer

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.cpp, строка 73 · function

```
TWeakPtr<ISequencer> FDaySequenceActorPreview::GetPreviewSequencer() const
```

AST · строки 73–76

```
75 Возвращает DaySequencePreviewToolkit.IsValid() ? DaySequencePreviewToolkit.Pin()->GetSequencer() : nullptr
```

<a id="sym-230987"></a>

## FDaySequenceActorPreview::GetPreviewTime

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.cpp, строка 78 · function

```
float FDaySequenceActorPreview::GetPreviewTime() const
```

AST · строки 78–95

```
80 Объявляет — float PreviewTime = 0.0f;
81 Если (DaySequenceActor.IsValid() && DaySequencePreviewToolkit.IsValid())
84   Объявляет — const TSharedPtr<ISequencer> Sequencer = DaySequencePreviewToolkit.Pin()->GetSequencer();
86   Объявляет — const FFrameNumber LowerBound = Sequencer->GetPlaybackRange().GetLowerBoundValue();
87   Объявляет — const FFrameNumber UpperBound = Sequencer->GetPlaybackRange().GetUpperBoundValue();
88   Объявляет — const int32 Range = UpperBound.Value - LowerBound.Value;
89   Объявляет — const int32 CurrentTimeOffset = Sequencer->GetGlobalTime().Time.FrameNumber.Value - LowerBound.Value;
90   Объявляет — const float NormalizedTime = static_cast<float>(CurrentTimeOffset) / Range;
92   Записывает в PreviewTime значение NormalizedTime * DaySequenceActor->GetDayLength()
94 Возвращает PreviewTime
```

<a id="sym-230988"></a>

## FDaySequenceActorPreview::SetPreviewTime

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.cpp, строка 97 · function

```
void FDaySequenceActorPreview::SetPreviewTime(float NewPreviewTime)
```

AST · строки 97–153

```
99 Записывает в LastPreviewTime значение NewPreviewTime
101 Если (!DaySequenceActor.IsValid() || !DaySequencePreviewToolkit.IsValid())
103   Завершает вызов без значения
106 Объявляет — const float CurrentPreviewTime = GetPreviewTime();
109 Если (FMath::IsNearlyEqual(NewPreviewTime, CurrentPreviewTime, UE_KINDA_SMALL_NUMBER))
111   Завершает вызов без значения
114 Объявляет — const TSharedPtr<ISequencer> Sequencer = DaySequencePreviewToolkit.Pin()->GetSequencer();
117 Объявляет — const float NormalizedTime = NewPreviewTime / DaySequenceActor->GetDayLength();
119 Объявляет — const FFrameNumber LowerBound = Sequencer->GetPlaybackRange().GetLowerBoundValue();
120 Объявляет — const FFrameNumber UpperBound = Sequencer->GetPlaybackRange().GetUpperBoundValue();
121 Объявляет — const int32 Range = UpperBound.Value - LowerBound.Value;
122 Объявляет — const int32 CurrentTimeOffset = NormalizedTime * Range;
123 Объявляет — const FFrameNumber CurrentTime = LowerBound + CurrentTimeOffset;
125 Объявляет — const FFrameTime SequencerFrameTime = FMath::Clamp<FFrameTime>(CurrentTime, 0, UpperBound);
127 Если (Sequencer->IsEvaluating())
129   Объявляет — constexpr bool bEvaluateImmediately = false;
130   Вызывает Sequencer->SetGlobalTime(SequencerFrameTime, bEvaluateImmediately)
131   Вызывает Sequencer->RequestEvaluate()
133 Иначе
135   Объявляет — constexpr bool bEvaluateImmediately = true;
136   Вызывает Sequencer->SetGlobalTime(SequencerFrameTime, bEvaluateImmediately)
139 Если (!GEditor || GEditor->PlayWorld != NULL || GEditor->bIsSimulatingInEditor)
141   Завершает вызов без значения
146 Перебор — for (FLevelEditorViewportClient* LevelVC : GEditor->GetLevelViewportClients())
148   Если (LevelVC)
150     Вызывает LevelVC->SetEditingThroughMovementWidget()
```

<a id="sym-230989"></a>

## FDaySequenceActorPreview::IsPreviewEnabled

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.cpp, строка 155 · function

```
bool FDaySequenceActorPreview::IsPreviewEnabled() const
```

AST · строки 155–158

```
157 Возвращает DaySequencePreviewToolkit.IsValid() && DaySequencePreviewToolkit.Pin()->IsActive()
```

<a id="sym-230990"></a>

## FDaySequenceActorPreview::GetDayLength

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.cpp, строка 160 · function

```
float FDaySequenceActorPreview::GetDayLength() const
```

AST · строки 160–163

```
162 Возвращает DaySequenceActor.IsValid() ? DaySequenceActor->GetDayLength() : 24.f
```

<a id="sym-230991"></a>

## FDaySequenceActorPreview::EnablePreview

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.cpp, строка 165 · function

```
void FDaySequenceActorPreview::EnablePreview(bool bEnable)
```

AST · строки 165–245

```
167 Вызывает ClosePreviewToolkit()
169 Если (DaySequenceActor.IsValid())
175   Если (bEnable && IsValid() && !FDaySequenceEditorToolkit::HasOpenSequenceEditorToolkits())
177     Вызывает GEditor->OnBlueprintPreCompile().AddRaw(this, &FDaySequenceActorPreview::OnBlueprintPreCompile)
178     Вызывает GEditor->OnEditorClose().AddRaw(this, &FDaySequenceActorPreview::Deregister)
180     Если (const UWorld* World = GEditor->GetEditorWorldContext().World())
182       Если (UDaySequenceSubsystem* DaySubsystem = World->GetSubsystem<UDaySequenceSubsystem>())
185         Вызывает DaySubsystem->OnDaySequenceActorSetEvent.AddLambda([this](ADaySequenceActor* NewActor) { UpdateActorPreview(); })
189     Объявляет — const TSharedPtr<IToolkitHost> EditWithinLevelEditor = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor").GetFirstLevelEditor();
190     Если (EditWithinLevelEditor.IsValid())
194       Объявляет — TSharedPtr<FDaySequenceEditorToolkit> NewToolkit = MakeShared<FDaySequenceEditorToolkit>(FDaySequenceEditorStyle::Get());
195       Вызывает NewToolkit->InitializeActorPreview(EToolkitMode::WorldCentric, EditWithinLevelEditor, DaySequenceActor.Get())
196       Вызывает NewToolkit->GetSequencer()->OnGlobalTimeChanged().AddRaw(this, &FDaySequenceActorPreview::OnGlobalTimeChanged)
197       Записывает в DaySequencePreviewToolkit значение NewToolkit
198       Если (LastPreviewTime < 0.0f)
200         Вызывает SetPreviewTime(DaySequenceActor->GetInitialTimeOfDay())
202       Иначе
204         Вызывает SetPreviewTime(LastPreviewTime)
224       Вызывает UpdateDetails()
227   Иначе
229     Вызывает GEditor->OnBlueprintPreCompile().RemoveAll(this)
230     Вызывает GEditor->OnEditorClose().RemoveAll(this)
232     Если (const UWorld* World = GEditor->GetEditorWorldContext().World())
234       Если (UDaySequenceSubsystem* DaySubsystem = World->GetSubsystem<UDaySequenceSubsystem>())
236         Вызывает DaySubsystem->OnDaySequenceActorSetEvent.RemoveAll(this)
242     Вызывает UpdateLevelEditorViewports()
```

<a id="sym-230992"></a>

## FDaySequenceActorPreview::EnablePreview::__anon1e6a63d30102

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.cpp, строка 185 · function

```
FDaySequenceActorPreview::EnablePreview::__anon1e6a63d30102(ADaySequenceActor* NewActor)
```

Лямбда AST · строки 185–185

```
185 Захват лямбды — [this]
185 Вызывает UpdateActorPreview()
```

<a id="sym-230993"></a>

## FDaySequenceActorPreview::ClosePreviewToolkit

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.cpp, строка 247 · function

```
void FDaySequenceActorPreview::ClosePreviewToolkit()
```

AST · строки 247–258

```
249 Если (DaySequencePreviewToolkit.IsValid())
251   Объявляет — TSharedPtr<FDaySequenceEditorToolkit> Toolkit = DaySequencePreviewToolkit.Pin();
252   Если (Toolkit->IsActive())
254     Вызывает Toolkit->GetSequencer()->OnGlobalTimeChanged().RemoveAll(this)
255     Вызывает Toolkit->CloseWindow(EAssetEditorCloseReason::AssetEditorHostClosed)
```

<a id="sym-230994"></a>

## FDaySequenceActorPreview::OnBlueprintPreCompile

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.cpp, строка 260 · function

```
void FDaySequenceActorPreview::OnBlueprintPreCompile(UBlueprint * Blueprint)
```

AST · строки 260–274

```
262 Если (IsInActualLoadingThread())
264   Завершает вызов без значения
267 Вызывает UpdateActorPreview()
269 Если (Blueprint && Blueprint->GeneratedClass && DaySequenceActor.IsValid() && DaySequenceActor->IsA(Blueprint->GeneratedClass))
272   Вызывает EnablePreview(false)
```

<a id="sym-230995"></a>

## FDaySequenceActorPreview::OnTimeOfDayPreviewChanged

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.cpp, строка 276 · function

```
void FDaySequenceActorPreview::OnTimeOfDayPreviewChanged(float PreviewHours)
```

AST · строки 276–282

```
278 Если (DaySequenceActor.IsValid())
280   Вызывает SetPreviewTime(PreviewHours)
```

<a id="sym-230996"></a>

## FDaySequenceActorPreview::OnPreRootSequenceChanged

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.cpp, строка 284 · function

```
void FDaySequenceActorPreview::OnPreRootSequenceChanged()
```

Передаёт управление EnablePreview с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 284–288

```
287 Вызывает EnablePreview(false)
```

<a id="sym-230997"></a>

## FDaySequenceActorPreview::OnPostRootSequenceChanged

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.cpp, строка 290 · function

```
void FDaySequenceActorPreview::OnPostRootSequenceChanged()
```

Передаёт управление EnablePreview с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 290–294

```
293 Вызывает EnablePreview(true)
```

<a id="sym-230998"></a>

## FDaySequenceActorPreview::OnDaySequenceToolkitPostMapChanged

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.cpp, строка 296 · function

```
void FDaySequenceActorPreview::OnDaySequenceToolkitPostMapChanged()
```

AST · строки 296–306

```
299 Записывает в LastPreviewTime значение -1.0f
304 Вызывает UpdateActorPreview()
305 Вызывает EnablePreview(true)
```

<a id="sym-230999"></a>

## FDaySequenceActorPreview::OnMapChanged

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.cpp, строка 308 · function

```
void FDaySequenceActorPreview::OnMapChanged(uint32)
```

AST · строки 308–317

```
311 Записывает в LastPreviewTime значение -1.0f
316 Вызывает UpdateLevelEditorViewports()
```

<a id="sym-231000"></a>

## FDaySequenceActorPreview::OnGlobalTimeChanged

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.cpp, строка 319 · function

```
void FDaySequenceActorPreview::OnGlobalTimeChanged()
```

AST · строки 319–325

```
321 Если (DaySequenceActor.IsValid())
323   Записывает в LastPreviewTime значение GetPreviewTime()
```

