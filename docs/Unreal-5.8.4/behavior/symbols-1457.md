# Записи 1456001–1457000

[По модулям](README.md) · [Предыдущий том](symbols-1456.md) · [Следующий том](symbols-1458.md)

<a id="sym-1456001"></a>

## ULevelSequence::GetAssetUserDataOfClass

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 1023 · function

```
UAssetUserData * ULevelSequence::GetAssetUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

AST · строки 1023–1034

```
1025 Цикл — for (int32 DataIdx = 0; DataIdx < AssetUserData.Num(); DataIdx++)
1027   Объявляет — UAssetUserData* Datum = AssetUserData[DataIdx];
1028   Если (Datum != NULL && Datum->IsA(InUserDataClass))
1030     Возвращает Datum
1033 Возвращает NULL
```

<a id="sym-1456002"></a>

## ULevelSequence::RemoveUserDataOfClass

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 1036 · function

```
void ULevelSequence::RemoveUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

AST · строки 1036–1047

```
1038 Цикл — for (int32 DataIdx = 0; DataIdx < AssetUserData.Num(); DataIdx++)
1040   Объявляет — UAssetUserData* Datum = AssetUserData[DataIdx];
1041   Если (Datum != NULL && Datum->IsA(InUserDataClass))
1043     Вызывает AssetUserData.RemoveAt(DataIdx)
1044     Завершает вызов без значения
```

<a id="sym-1456003"></a>

## ULevelSequence::GetAssetUserDataArray

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 1049 · function

```
const TArray<UAssetUserData * > * ULevelSequence::GetAssetUserDataArray() const
```

AST · строки 1049–1052

```
1051 Возвращает &ToRawPtrTArrayUnsafe(AssetUserData)
```

<a id="sym-1456004"></a>

## ULevelSequence::IterateDynamicBindings

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 1055 · function

```
void ULevelSequence::IterateDynamicBindings(TFunction<void (const FGuid &,FMovieSceneDynamicBinding &)> InCallback)
```

AST · строки 1055–1083

```
1057 Перебор — for (FMovieSceneBindingReference& BindingReference : BindingReferences.GetAllReferences())
1059   Если (BindingReference.CustomBinding)
1061     Если (UMovieSceneReplaceableDirectorBlueprintBinding* ReplaceableDirectorBlueprintBinding = Cast<UMovieSceneReplaceableDirectorBlueprintBinding>(BindingReference.CustomBinding))
1063       Вызывает InCallback(BindingReference.ID, ReplaceableDirectorBlueprintBinding->DynamicBinding)
1070     Если (UMovieSceneSpawnableDirectorBlueprintBinding* SpawnableDirectorBlueprintBinding = Cast<UMovieSceneSpawnableDirectorBlueprintBinding>(BindingReference.CustomBinding))
1072       Вызывает InCallback(BindingReference.ID, SpawnableDirectorBlueprintBinding->DynamicBinding)
1074     Иначе
1074       Если (UMovieSceneReplaceableBindingBase* ReplaceableBinding = Cast<UMovieSceneReplaceableBindingBase>(BindingReference.CustomBinding))
1076         Если (UMovieSceneSpawnableDirectorBlueprintBinding* InnerSpawnableDirectorBlueprintBinding = Cast<UMovieSceneSpawnableDirectorBlueprintBinding>(ReplaceableBinding->PreviewSpawnable))
1078           Вызывает InCallback(BindingReference.ID, InnerSpawnableDirectorBlueprintBinding->DynamicBinding)
```

<a id="sym-1456005"></a>

## ALevelSequenceActor::ALevelSequenceActor

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 47 · function

```
ALevelSequenceActor::ALevelSequenceActor(const FObjectInitializer & Init)
```

AST · строки 47–106

```
48 Инициализирует — : Super(Init) , bShowBurnin(true)
51 Объявляет — USceneComponent* SceneComponent = CreateDefaultSubobject<USceneComponent>(TEXT("SceneComp"));
52 Записывает в RootComponent значение SceneComponent
54 Ветка препроцессора — #if WITH_EDITORONLY_DATA
55   Объявляет — UBillboardComponent* SpriteComponent = CreateEditorOnlyDefaultSubobject<UBillboardComponent>(TEXT("Sprite"));
57   Если (!IsRunningCommandlet())
60     Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinderOptional<UTexture2D> DecalTexture; FConstructorStatics() : DecalTexture(TEXT("/Engine/EditorResources/S_LevelSequence")) {} }
65     Объявляет — static FConstructorStatics ConstructorStatics;
67     Если (SpriteComponent)
69       Записывает в SpriteComponent->Sprite значение ConstructorStatics.DecalTexture.Get()
70       Вызывает SpriteComponent->SetupAttachment(RootComponent)
71       Записывает в SpriteComponent->bIsScreenSizeScaled значение true
72       Вызывает SpriteComponent->SetUsingAbsoluteScale(true)
73       Записывает в SpriteComponent->bReceivesDecals значение false
74       Записывает в SpriteComponent->bHiddenInGame значение true
78   Записывает в bIsSpatiallyLoaded значение false
81 Записывает в BindingOverrides значение Init.CreateDefaultSubobject<UMovieSceneBindingOverrides>(this, "BindingOverrides")
82 Записывает в BurnInOptions значение Init.CreateDefaultSubobject<ULevelSequenceBurnInOptions>(this, "BurnInOptions")
83 Записывает в DefaultInstanceData значение Init.CreateDefaultSubobject<UDefaultLevelSequenceInstanceData>(this, "InstanceData")
85 Ветка препроцессора — #if WITH_EDITOR
86   Если (UDefaultLevelSequenceInstanceData* LevelSequenceInstanceData = Cast<UDefaultLevelSequenceInstanceData>(DefaultInstanceData))
88     Вызывает LevelSequenceInstanceData->TransformOriginChangedEvent.AddUObject(this, &ALevelSequenceActor::TransformOriginChanged)
93 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // make SequencePlayer protected and remove this for 5.6 SequencePlayer = Init.CreateDefaultSubobject<ULevelSequencePlayer>(this, "AnimationPlayer");
95 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // SequencePlayer bOverrideInstanceData = false;
101 Записывает в bAutoPlay_DEPRECATED значение false
103 Записывает в bReplicates значение true
104 Записывает в bReplicatePlayback значение false
105 Записывает в bReplicateUsingRegisteredSubObjectList значение true
```

<a id="sym-1456006"></a>

## ALevelSequenceActor::ALevelSequenceActor::FConstructorStatics::FConstructorStatics

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 63 · function

```
ALevelSequenceActor::ALevelSequenceActor::FConstructorStatics::FConstructorStatics()
```

AST · строки 63–63

```
63 Инициализирует — : DecalTexture(TEXT("/Engine/EditorResources/S_LevelSequence"))
63 Пустое тело функции.
```

<a id="sym-1456007"></a>

## ALevelSequenceActor::PostInitProperties

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 108 · function

```
void ALevelSequenceActor::PostInitProperties()
```

AST · строки 108–116

```
110 Вызывает Super::PostInitProperties()
114 Вызывает GetSequencePlayer()->SetPlaybackClient(this)
115 Вызывает GetSequencePlayer()->SetPlaybackSettings(PlaybackSettings)
```

<a id="sym-1456008"></a>

## ALevelSequenceActor::RewindForReplay

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 118 · function

```
void ALevelSequenceActor::RewindForReplay()
```

AST · строки 118–124

```
120 Если (GetSequencePlayer())
122   Вызывает GetSequencePlayer()->RewindForReplay()
```

<a id="sym-1456009"></a>

## ALevelSequenceActor::RetrieveBindingOverrides

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 126 · function

```
bool ALevelSequenceActor::RetrieveBindingOverrides(const FGuid & InBindingId,FMovieSceneSequenceID InSequenceID,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

Возвращает результат BindingOverrides->LocateBoundObjects с аргументами InBindingId, InSequenceID, OutObjects. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает BindingOverrides->LocateBoundObjects(InBindingId, InSequenceID, OutObjects)
```

<a id="sym-1456010"></a>

## ALevelSequenceActor::GetInstanceData

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 131 · function

```
UObject * ALevelSequenceActor::GetInstanceData() const
```

Выбирает возвращаемое выражение по условию bOverrideInstanceData. При истинном условии вычисляется DefaultInstanceData, при ложном — nullptr.

AST · строки 131–134

```
133 Возвращает bOverrideInstanceData ? DefaultInstanceData : nullptr
```

<a id="sym-1456011"></a>

## ALevelSequenceActor::GetAspectRatioAxisConstraint

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 136 · function

```
TOptional<EAspectRatioAxisConstraint> ALevelSequenceActor::GetAspectRatioAxisConstraint() const
```

AST · строки 136–144

```
138 Объявляет — TOptional<EAspectRatioAxisConstraint> AspectRatioAxisConstraint;
139 Если (CameraSettings.bOverrideAspectRatioAxisConstraint)
141   Записывает в AspectRatioAxisConstraint значение CameraSettings.AspectRatioAxisConstraint
143 Возвращает AspectRatioAxisConstraint
```

<a id="sym-1456012"></a>

## ALevelSequenceActor::GetIsReplicatedPlayback

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 146 · function

```
bool ALevelSequenceActor::GetIsReplicatedPlayback() const
```

AST · строки 146–149

```
148 Возвращает bReplicatePlayback
```

<a id="sym-1456013"></a>

## ALevelSequenceActor::CanPreview

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 152 · function

```
bool ALevelSequenceActor::CanPreview(const UMovieSceneSequence & InSequence) const
```

AST · строки 152–155

```
154 Возвращает GetSequence() == &InSequence
```

<a id="sym-1456014"></a>

## ALevelSequenceActor::GetSequencePlayer

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 158 · function

```
ULevelSequencePlayer * ALevelSequenceActor::GetSequencePlayer() const
```

AST с фрагментами · строки 158–163

```
160 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // make SequencePlayer protected and remove this for 5.6 return SequencePlayer;
162 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1456015"></a>

## ALevelSequenceActor::SetReplicatePlayback

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 165 · function

```
void ALevelSequenceActor::SetReplicatePlayback(bool bInReplicatePlayback)
```

AST · строки 165–169

```
167 Записывает в bReplicatePlayback значение bInReplicatePlayback
168 Вызывает SetReplicates(bReplicatePlayback)
```

<a id="sym-1456016"></a>

## ALevelSequenceActor::GetLifetimeReplicatedProps

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 171 · function

```
void ALevelSequenceActor::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 171–179

```
173 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
175 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // make SequencePlayer protected and remove this for 5.6 DOREPLIFETIME(ALevelSequenceActor, SequencePlayer);
177 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS DOREPLIFETIME(ALevelSequenceActor, LevelSequenceAsset);
```

<a id="sym-1456017"></a>

## ALevelSequenceActor::PreInitializeComponents

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 181 · function

```
void ALevelSequenceActor::PreInitializeComponents()
```

AST · строки 181–219

```
183 Вызывает Super::PreInitializeComponents()
185 Объявляет — UWorld* StreamingWorld = nullptr;
186 Объявляет — FTopLevelAssetPath StreamedLevelAssetPath;
189 Если (ULevel* Level = GetLevel())
192   Записывает в StreamingWorld значение Level->OwningWorld
195   Объявляет — ULevelStreaming* LevelStreaming = ULevelStreaming::FindStreamingLevel(Level);
196   Если (LevelStreaming)
198     Записывает в StreamingWorld значение Level->GetTypedOuter<UWorld>()
201   Если (LevelStreaming)
204     Объявляет — FString StreamedLevelPackage = ((LevelStreaming->PackageNameToLoad == NAME_None) ? LevelStreaming->GetWorldAssetPackageFName() : LevelStreaming->PackageNameToLoad).ToString();
206     Объявляет — int32 SlashPos = 0;
207     Если (StreamedLevelPackage.FindLastChar('/', SlashPos) && SlashPos < StreamedLevelPackage.Len() - 1)
209       Записывает в StreamedLevelAssetPath значение FTopLevelAssetPath(*StreamedLevelPackage, &StreamedLevelPackage[SlashPos + 1])
214 Вызывает GetSequencePlayer()->SetSourceActorContext( StreamingWorld, WorldPartitionResolveData.ContainerID, WorldPartitionResolveData.SourceWorldAssetPath.IsValid() ? WorldPartitionResolveData.SourceWorldAssetPath : StreamedLevelAssetPath )
```

<a id="sym-1456018"></a>

## ALevelSequenceActor::PostInitializeComponents

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 221 · function

```
void ALevelSequenceActor::PostInitializeComponents()
```

AST · строки 221–236

```
223 Вызывает Super::PostInitializeComponents()
225 Если (HasAuthority())
227   Вызывает SetReplicates(bReplicatePlayback)
232 Вызывает GetSequencePlayer()->InitializeForTick(this)
233 Вызывает GetSequencePlayer()->SetPlaybackSettings(PlaybackSettings)
235 Вызывает InitializePlayer()
```

<a id="sym-1456019"></a>

## ALevelSequenceActor::BeginPlay

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 238 · function

```
void ALevelSequenceActor::BeginPlay()
```

AST · строки 238–254

```
240 Вызывает Super::BeginPlay()
242 Если (GetSequencePlayer())
244   Вызывает AddReplicatedSubObject(GetSequencePlayer())
245   Вызывает GetSequencePlayer()->OnPlay.AddUniqueDynamic(this, &ALevelSequenceActor::ShowBurnin)
246   Вызывает GetSequencePlayer()->OnPlayReverse.AddUniqueDynamic(this, &ALevelSequenceActor::ShowBurnin)
247   Вызывает GetSequencePlayer()->OnStop.AddUniqueDynamic(this, &ALevelSequenceActor::HideBurnin)
250 Если (PlaybackSettings.bAutoPlay)
252   Вызывает GetSequencePlayer()->Play()
```

<a id="sym-1456020"></a>

## ALevelSequenceActor::EndPlay

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 256 · function

```
void ALevelSequenceActor::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 256–284

```
258 Если (ULevelSequencePlayer* Player = GetSequencePlayer())
260   Вызывает RemoveReplicatedSubObject(Player)
265   Вызывает Player->Stop()
267   Вызывает Player->OnPlay.RemoveAll(this)
268   Вызывает Player->OnPlayReverse.RemoveAll(this)
269   Вызывает Player->OnStop.RemoveAll(this)
271   Вызывает Player->TearDown()
277   Если (LevelSequenceActorCVars::bMarkSequencePlayerAsGarbageOnDestroy && (EndPlayReason == EEndPlayReason::Destroyed))
279     Вызывает Player->MarkAsGarbage()
283 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-1456021"></a>

## ALevelSequenceActor::PostLoad

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 286 · function

```
void ALevelSequenceActor::PostLoad()
```

AST · строки 286–329

```
288 Вызывает Super::PostLoad()
291 Если (bAutoPlay_DEPRECATED)
293   Записывает в PlaybackSettings.bAutoPlay значение bAutoPlay_DEPRECATED
294   Записывает в bAutoPlay_DEPRECATED значение false
297 Вызывает GetSequencePlayer()->SetPlaybackSettings(PlaybackSettings)
299 Ветка препроцессора — #if WITH_EDITORONLY_DATA
300   Если (LevelSequence_DEPRECATED.IsValid())
302     Если (!LevelSequenceAsset)
304       Записывает в LevelSequenceAsset значение Cast<ULevelSequence>(LevelSequence_DEPRECATED.ResolveObject())
308     Если (LevelSequenceAsset)
310       Вызывает LevelSequence_DEPRECATED.Reset()
312     Иначе
318       Вызывает LoadPackageAsync(LevelSequence_DEPRECATED.GetLongPackageName(), FLoadPackageAsyncDelegate::CreateUObject(this, &ALevelSequenceActor::OnSequenceLoaded))
323   Объявляет — UBillboardComponent* SpriteComponent = FindComponentByClass<UBillboardComponent>();
324   Если (SpriteComponent && SpriteComponent->GetAttachParent() != RootComponent)
326     Вызывает SpriteComponent->SetupAttachment(RootComponent)
```

<a id="sym-1456022"></a>

## ALevelSequenceActor::PostEditChangeProperty

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 333 · function

```
void ALevelSequenceActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 333–343

```
335 Объявляет — FName PropertyName = (PropertyChangedEvent.Property != nullptr) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
337 Если (PropertyName == GET_MEMBER_NAME_CHECKED(ALevelSequenceActor, bOverrideInstanceData))
339   Вызывает TransformOriginChanged()
342 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1456023"></a>

## ALevelSequenceActor::TransformOriginChanged

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 345 · function

```
void ALevelSequenceActor::TransformOriginChanged()
```

AST · строки 345–354

```
347 Если (LevelSequenceAsset)
349   Если (UMovieScene* MovieScene = LevelSequenceAsset->GetMovieScene())
351     Вызывает MovieScene->MarkAsChanged()
```

<a id="sym-1456024"></a>

## ALevelSequenceActor::DeclareConstructClasses

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 360 · function

```
void ALevelSequenceActor::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

AST · строки 360–364

```
362 Вызывает Super::DeclareConstructClasses(OutConstructClasses, SpecificSubclass)
363 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(UDefaultLevelSequenceInstanceData::StaticClass()))
```

<a id="sym-1456025"></a>

## ALevelSequenceActor::GetSequence

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 367 · function

```
ULevelSequence * ALevelSequenceActor::GetSequence() const
```

AST · строки 367–370

```
369 Возвращает LevelSequenceAsset
```

<a id="sym-1456026"></a>

## ALevelSequenceActor::SetSequence

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 372 · function

```
void ALevelSequenceActor::SetSequence(ULevelSequence * InSequence)
```

AST · строки 372–384

```
374 Если (!GetSequencePlayer()->IsPlaying())
376   Записывает в LevelSequenceAsset значение InSequence
379   Если (InSequence)
381     Вызывает GetSequencePlayer()->Initialize(InSequence, GetLevel(), CameraSettings)
```

<a id="sym-1456027"></a>

## ALevelSequenceActor::InitializePlayer

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 386 · function

```
void ALevelSequenceActor::InitializePlayer()
```

AST · строки 386–396

```
388 Если (LevelSequenceAsset && GetWorld()->IsGameWorld())
391   Если (LevelSequenceAsset != GetSequencePlayer()->GetSequence() || GetSequencePlayer()->GetEvaluationTemplate().GetRunner() == nullptr)
393     Вызывает GetSequencePlayer()->Initialize(LevelSequenceAsset, GetLevel(), CameraSettings)
```

<a id="sym-1456028"></a>

## ALevelSequenceActor::OnSequenceLoaded

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 398 · function

```
void ALevelSequenceActor::OnSequenceLoaded(const FName & PackageName,UPackage * Package,EAsyncLoadingResult::Type Result)
```

AST · строки 398–410

```
400 Если (Result == EAsyncLoadingResult::Succeeded)
402   Ветка препроцессора — #if WITH_EDITORONLY_DATA
403     Если (LevelSequence_DEPRECATED.IsValid())
405       Записывает в LevelSequenceAsset значение Cast<ULevelSequence>(LevelSequence_DEPRECATED.ResolveObject())
406       Вызывает LevelSequence_DEPRECATED.Reset()
```

<a id="sym-1456029"></a>

## ALevelSequenceActor::HideBurnin

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 412 · function

```
void ALevelSequenceActor::HideBurnin()
```

AST · строки 412–416

```
414 Записывает в bShowBurnin значение false
415 Вызывает RefreshBurnIn()
```

<a id="sym-1456030"></a>

## ALevelSequenceActor::ShowBurnin

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 418 · function

```
void ALevelSequenceActor::ShowBurnin()
```

AST · строки 418–422

```
420 Записывает в bShowBurnin значение true
421 Вызывает RefreshBurnIn()
```

<a id="sym-1456031"></a>

## ALevelSequenceActor::RefreshBurnIn

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 424 · function

```
void ALevelSequenceActor::RefreshBurnIn()
```

AST · строки 424–450

```
426 Если (BurnInInstance)
428   Вызывает BurnInInstance->RemoveFromParent()
429   Записывает в BurnInInstance значение nullptr
432 Если (BurnInOptions && BurnInOptions->bUseBurnIn && bShowBurnin)
435   Объявляет — UClass* Class = BurnInOptions->BurnInClass.TryLoadClass<ULevelSequenceBurnIn>();
436   Если (Class)
438     Записывает в BurnInInstance значение CreateWidget<ULevelSequenceBurnIn>(GetWorld(), Class)
439     Если (BurnInInstance)
442       Вызывает BurnInOptions->ResetSettings()
444       Вызывает BurnInInstance->SetSettings(BurnInOptions->Settings)
445       Вызывает BurnInInstance->TakeSnapshotsFrom(*this)
446       Вызывает BurnInInstance->AddToViewport()
```

<a id="sym-1456032"></a>

## InvalidateCachedBinding

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 452 · function

```
void InvalidateCachedBinding(ULevelSequencePlayer * Player,const FMovieSceneObjectBindingID & Binding)
```

AST · строки 452–470

```
454 Если (!Player)
456   Завершает вызов без значения
459 Объявляет — TSharedPtr<UE::MovieScene::FSharedPlaybackState> SharedPlaybackState = Player->FindSharedPlaybackState();
460 Если (!SharedPlaybackState)
462   Завершает вызов без значения
465 Если (FMovieSceneEvaluationState* EvaluationState = Player->GetEvaluationState())
467   Объявляет — const FMovieSceneSequenceID SequenceID = Binding.ResolveSequenceID(MovieSceneSequenceID::Root, SharedPlaybackState.ToSharedRef());
468   Вызывает EvaluationState->Invalidate(Binding.GetGuid(), SequenceID)
```

<a id="sym-1456033"></a>

## ALevelSequenceActor::SetBinding

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 472 · function

```
void ALevelSequenceActor::SetBinding(FMovieSceneObjectBindingID Binding,const TArray<AActor * > & Actors,bool bAllowBindingsFromAsset)
```

AST · строки 472–485

```
474 Если (!Binding.IsValid())
476   Вызывает FMessageLog("PIE") .Warning(NSLOCTEXT("LevelSequenceActor", "SetBinding_Warning", "The specified binding ID is not valid")) ->AddToken(FUObjectToken::Create(this))
480 Иначе
482   Вызывает BindingOverrides->SetBinding(Binding, TArray<UObject*>(Actors), bAllowBindingsFromAsset)
483   Вызывает InvalidateCachedBinding(GetSequencePlayer(), Binding)
```

<a id="sym-1456034"></a>

## ALevelSequenceActor::SetBindingByTag

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 487 · function

```
void ALevelSequenceActor::SetBindingByTag(FName BindingTag,const TArray<AActor * > & Actors,bool bAllowBindingsFromAsset)
```

AST · строки 487–504

```
489 Объявляет — const UMovieSceneSequence* Sequence = GetSequence();
490 Объявляет — const FMovieSceneObjectBindingIDs* Bindings = Sequence ? Sequence->GetMovieScene()->AllTaggedBindings().Find(BindingTag) : nullptr;
491 Если (Bindings)
493   Перебор — for (FMovieSceneObjectBindingID BindingID : Bindings->IDs)
495     Вызывает SetBinding(BindingID, Actors, bAllowBindingsFromAsset)
498 Иначе
498   Если (LevelSequenceActorCVars::bInvalidBindingTagWarnings)
500     Вызывает FMessageLog("PIE") .Warning(FText::Format(NSLOCTEXT("LevelSequenceActor", "SetBindingByTag", "Sequence did not contain any bindings with the tag '{0}'"), FText::FromName(BindingTag))) ->AddToken(FUObjectToken::Create(this))
```

<a id="sym-1456035"></a>

## ALevelSequenceActor::AddBinding

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 506 · function

```
void ALevelSequenceActor::AddBinding(FMovieSceneObjectBindingID Binding,AActor * Actor,bool bAllowBindingsFromAsset)
```

AST · строки 506–519

```
508 Если (!Binding.IsValid())
510   Вызывает FMessageLog("PIE") .Warning(NSLOCTEXT("LevelSequenceActor", "AddBinding_Warning", "The specified binding ID is not valid")) ->AddToken(FUObjectToken::Create(this))
514 Иначе
516   Вызывает BindingOverrides->AddBinding(Binding, Actor, bAllowBindingsFromAsset)
517   Вызывает InvalidateCachedBinding(GetSequencePlayer(), Binding)
```

<a id="sym-1456036"></a>

## ALevelSequenceActor::AddBindingByTag

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 521 · function

```
void ALevelSequenceActor::AddBindingByTag(FName BindingTag,AActor * Actor,bool bAllowBindingsFromAsset)
```

AST · строки 521–538

```
523 Объявляет — const UMovieSceneSequence* Sequence = GetSequence();
524 Объявляет — const FMovieSceneObjectBindingIDs* Bindings = Sequence ? Sequence->GetMovieScene()->AllTaggedBindings().Find(BindingTag) : nullptr;
525 Если (Bindings)
527   Перебор — for (FMovieSceneObjectBindingID BindingID : Bindings->IDs)
529     Вызывает AddBinding(BindingID, Actor, bAllowBindingsFromAsset)
532 Иначе
532   Если (LevelSequenceActorCVars::bInvalidBindingTagWarnings)
534     Вызывает FMessageLog("PIE") .Warning(FText::Format(NSLOCTEXT("LevelSequenceActor", "AddBindingByTag", "Sequence did not contain any bindings with the tag '{0}'"), FText::FromName(BindingTag))) ->AddToken(FUObjectToken::Create(this))
```

<a id="sym-1456037"></a>

## ALevelSequenceActor::RemoveBinding

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 540 · function

```
void ALevelSequenceActor::RemoveBinding(FMovieSceneObjectBindingID Binding,AActor * Actor)
```

AST · строки 540–553

```
542 Если (!Binding.IsValid())
544   Вызывает FMessageLog("PIE") .Warning(NSLOCTEXT("LevelSequenceActor", "RemoveBinding_Warning", "The specified binding ID is not valid")) ->AddToken(FUObjectToken::Create(this))
548 Иначе
550   Вызывает BindingOverrides->RemoveBinding(Binding, Actor)
551   Вызывает InvalidateCachedBinding(GetSequencePlayer(), Binding)
```

<a id="sym-1456038"></a>

## ALevelSequenceActor::RemoveBindingByTag

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 555 · function

```
void ALevelSequenceActor::RemoveBindingByTag(FName BindingTag,AActor * Actor)
```

AST · строки 555–572

```
557 Объявляет — const UMovieSceneSequence* Sequence = GetSequence();
558 Объявляет — const FMovieSceneObjectBindingIDs* Bindings = Sequence ? Sequence->GetMovieScene()->AllTaggedBindings().Find(BindingTag) : nullptr;
559 Если (Bindings)
561   Перебор — for (FMovieSceneObjectBindingID BindingID : Bindings->IDs)
563     Вызывает RemoveBinding(BindingID, Actor)
566 Иначе
566   Если (LevelSequenceActorCVars::bInvalidBindingTagWarnings)
568     Вызывает FMessageLog("PIE") .Warning(FText::Format(NSLOCTEXT("LevelSequenceActor", "RemoveBindingByTag", "Sequence did not contain any bindings with the tag '{0}'"), FText::FromName(BindingTag))) ->AddToken(FUObjectToken::Create(this))
```

<a id="sym-1456039"></a>

## ALevelSequenceActor::ResetBinding

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 574 · function

```
void ALevelSequenceActor::ResetBinding(FMovieSceneObjectBindingID Binding)
```

AST · строки 574–587

```
576 Если (!Binding.IsValid())
578   Вызывает FMessageLog("PIE") .Warning(NSLOCTEXT("LevelSequenceActor", "ResetBinding_Warning", "The specified binding ID is not valid")) ->AddToken(FUObjectToken::Create(this))
582 Иначе
584   Вызывает BindingOverrides->ResetBinding(Binding)
585   Вызывает InvalidateCachedBinding(GetSequencePlayer(), Binding)
```

<a id="sym-1456040"></a>

## ALevelSequenceActor::ResetBindings

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 589 · function

```
void ALevelSequenceActor::ResetBindings()
```

AST · строки 589–604

```
591 Вызывает BindingOverrides->ResetBindings()
593 Если (ULevelSequencePlayer* Player = GetSequencePlayer())
595   Объявляет — TSharedPtr<UE::MovieScene::FSharedPlaybackState> SharedPlaybackState = Player->FindSharedPlaybackState();
596   Если (SharedPlaybackState)
598     Если (FMovieSceneEvaluationState* EvaluationState = Player->GetEvaluationState())
600       Вызывает EvaluationState->ClearObjectCaches(SharedPlaybackState.ToSharedRef())
```

<a id="sym-1456041"></a>

## ALevelSequenceActor::FindNamedBinding

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 606 · function

```
FMovieSceneObjectBindingID ALevelSequenceActor::FindNamedBinding(FName InBindingName) const
```

AST · строки 606–613

```
608 Если (ensureAlways(GetSequencePlayer()))
610   Возвращает GetSequencePlayer()->GetSequence()->FindBindingByTag(InBindingName)
612 Возвращает FMovieSceneObjectBindingID()
```

<a id="sym-1456042"></a>

## ALevelSequenceActor::FindNamedBindings

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 615 · function

```
const TArray<FMovieSceneObjectBindingID> & ALevelSequenceActor::FindNamedBindings(FName InBindingName) const
```

Границы Ctags · строки 615–624

```
617 Если (ensureAlways(GetSequencePlayer()))
619   Возвращает GetSequencePlayer()->GetSequence()->FindBindingsByTag(InBindingName)
622 Объявляет — static TArray<FMovieSceneObjectBindingID> EmptyBindings;
623 Возвращает EmptyBindings
```

<a id="sym-1456043"></a>

## ALevelSequenceActor::PostNetReceive

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 626 · function

```
void ALevelSequenceActor::PostNetReceive()
```

AST · строки 626–631

```
628 Вызывает Super::PostNetReceive()
630 Вызывает InitializePlayer()
```

<a id="sym-1456044"></a>

## FBoundActorProxy::Initialize

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 635 · function

```
void FBoundActorProxy::Initialize(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 635–644

```
637 Записывает в ReflectedProperty значение InPropertyHandle
639 Объявляет — UObject* Object = nullptr;
640 Вызывает ReflectedProperty->GetValue(Object)
641 Записывает в BoundActor значение Cast<AActor>(Object)
643 Вызывает ReflectedProperty->SetOnPropertyValueChanged(FSimpleDelegate::CreateRaw(this, &FBoundActorProxy::OnReflectedPropertyChanged))
```

<a id="sym-1456045"></a>

## FBoundActorProxy::OnReflectedPropertyChanged

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 646 · function

```
void FBoundActorProxy::OnReflectedPropertyChanged()
```

AST · строки 646–651

```
648 Объявляет — UObject* Object = nullptr;
649 Вызывает ReflectedProperty->GetValue(Object)
650 Записывает в BoundActor значение Cast<AActor>(Object)
```

<a id="sym-1456046"></a>

## ALevelSequenceActor::GetObjectPickerProxy

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 653 · function

```
TSharedPtr<FStructOnScope> ALevelSequenceActor::GetObjectPickerProxy(TSharedPtr<IPropertyHandle> ObjectPropertyHandle)
```

AST · строки 653–658

```
655 Объявляет — TSharedRef<FStructOnScope> Struct = MakeShared<FStructOnScope>(FBoundActorProxy::StaticStruct());
656 Вызывает reinterpret_cast<FBoundActorProxy*>(Struct->GetStructMemory())->Initialize(ObjectPropertyHandle)
657 Возвращает Struct
```

<a id="sym-1456047"></a>

## ALevelSequenceActor::UpdateObjectFromProxy

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 660 · function

```
void ALevelSequenceActor::UpdateObjectFromProxy(FStructOnScope & Proxy,IPropertyHandle & ObjectPropertyHandle)
```

AST · строки 660–664

```
662 Объявляет — UObject* BoundActor = reinterpret_cast<FBoundActorProxy*>(Proxy.GetStructMemory())->BoundActor;
663 Вызывает ObjectPropertyHandle.SetValue(BoundActor)
```

<a id="sym-1456048"></a>

## ALevelSequenceActor::RetrieveOwnedSequence

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 666 · function

```
UMovieSceneSequence * ALevelSequenceActor::RetrieveOwnedSequence() const
```

Возвращает результат GetSequence без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 666–669

```
668 Возвращает GetSequence()
```

<a id="sym-1456049"></a>

## ALevelSequenceActor::GetReferencedContentObjects

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 671 · function

```
bool ALevelSequenceActor::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

AST · строки 671–681

```
673 Если (LevelSequenceAsset)
675   Вызывает Objects.Add(LevelSequenceAsset)
678 Вызывает Super::GetReferencedContentObjects(Objects)
680 Возвращает true
```

<a id="sym-1456050"></a>

## ULevelSequenceBurnInOptions::ULevelSequenceBurnInOptions

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 687 · function

```
ULevelSequenceBurnInOptions::ULevelSequenceBurnInOptions(const FObjectInitializer & Init)
```

AST · строки 687–693

```
688 Инициализирует — : Super(Init) , bUseBurnIn(false) , BurnInClass(TEXT("/Engine/Sequencer/DefaultBurnIn.DefaultBurnIn_C")) , Settings(nullptr)
692 Пустое тело функции.
```

<a id="sym-1456051"></a>

## ULevelSequenceBurnInOptions::SetBurnIn

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 695 · function

```
void ULevelSequenceBurnInOptions::SetBurnIn(FSoftClassPath InBurnInClass)
```

AST · строки 695–701

```
697 Записывает в BurnInClass значение InBurnInClass
700 Вызывает ResetSettings()
```

<a id="sym-1456052"></a>

## ULevelSequenceBurnInOptions::ResetSettings

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 704 · function

```
void ULevelSequenceBurnInOptions::ResetSettings()
```

AST · строки 704–732

```
706 Объявляет — UClass* Class = BurnInClass.TryLoadClass<ULevelSequenceBurnIn>();
707 Если (Class)
709   Объявляет — TSubclassOf<ULevelSequenceBurnInInitSettings> SettingsClass = Cast<ULevelSequenceBurnIn>(Class->GetDefaultObject())->GetSettingsClass();
710   Если (SettingsClass)
712     Если (!Settings || !Settings->IsA(SettingsClass))
714       Если (Settings)
716         Вызывает Settings->Rename(*MakeUniqueObjectName(this, ULevelSequenceBurnInInitSettings::StaticClass(), "Settings_EXPIRED").ToString())
719       Записывает в Settings значение NewObject<ULevelSequenceBurnInInitSettings>(this, SettingsClass, "Settings")
720       Вызывает Settings->SetFlags(GetMaskedFlags(RF_PropagateToSubObjects))
723   Иначе
725     Записывает в Settings значение nullptr
728 Иначе
730   Записывает в Settings значение nullptr
```

<a id="sym-1456053"></a>

## ULevelSequenceBurnInOptions::PostEditChangeProperty

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 736 · function

```
void ULevelSequenceBurnInOptions::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 736–746

```
738 Объявляет — FName PropertyName = (PropertyChangedEvent.Property != nullptr) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
740 Если (PropertyName == GET_MEMBER_NAME_CHECKED(ULevelSequenceBurnInOptions, bUseBurnIn) || PropertyName == GET_MEMBER_NAME_CHECKED(ULevelSequenceBurnInOptions, BurnInClass))
742   Вызывает ResetSettings()
745 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1456054"></a>

## AReplicatedLevelSequenceActor::AReplicatedLevelSequenceActor

Source/Runtime/LevelSequence/Private/LevelSequenceActor.cpp, строка 750 · function

```
AReplicatedLevelSequenceActor::AReplicatedLevelSequenceActor(const FObjectInitializer & Init)
```

AST · строки 750–754

```
751 Инициализирует — : Super(Init)
753 Записывает в bAlwaysRelevant значение true
```

<a id="sym-1456055"></a>

## FLevelSequenceActorSpawner::CreateObjectSpawner

Source/Runtime/LevelSequence/Private/LevelSequenceActorSpawner.cpp, строка 26 · function

```
TSharedRef<IMovieSceneObjectSpawner> FLevelSequenceActorSpawner::CreateObjectSpawner()
```

Возвращает результат MakeShareable с аргументами new FLevelSequenceActorSpawner. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает MakeShareable(new FLevelSequenceActorSpawner)
```

<a id="sym-1456056"></a>

## FLevelSequenceActorSpawner::GetSupportedTemplateType

Source/Runtime/LevelSequence/Private/LevelSequenceActorSpawner.cpp, строка 31 · function

```
UClass * FLevelSequenceActorSpawner::GetSupportedTemplateType() const
```

Возвращает результат AActor::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает AActor::StaticClass()
```

<a id="sym-1456057"></a>

## GetLevelStreaming

Source/Runtime/LevelSequence/Private/LevelSequenceActorSpawner.cpp, строка 36 · function

```
ULevelStreaming * GetLevelStreaming(const FName & DesiredLevelName,const UWorld * World)
```

AST · строки 36–69

```
38 Если (DesiredLevelName == NAME_None)
40   Возвращает nullptr
43 Объявляет — const TArray<ULevelStreaming*>& StreamingLevels = World->GetStreamingLevels();
44 Объявляет — FString SafeLevelNameString = DesiredLevelName.ToString();
45 Если (FPackageName::IsShortPackageName(SafeLevelNameString))
48   Вызывает SafeLevelNameString.InsertAt(0, '/')
51 Ветка препроцессора — #if WITH_EDITOR
52   Объявляет — FWorldContext* WorldContext = GEngine->GetWorldContextFromWorld(World);
53   Если (WorldContext && WorldContext->PIEInstance != INDEX_NONE)
55     Записывает в SafeLevelNameString значение UWorld::ConvertToPIEPackageName(SafeLevelNameString, WorldContext->PIEInstance)
60 Перебор — for (ULevelStreaming* LevelStreaming : StreamingLevels)
62   Если (LevelStreaming && LevelStreaming->GetWorldAssetPackageName().EndsWith(SafeLevelNameString, ESearchCase::IgnoreCase))
64     Возвращает LevelStreaming
68 Возвращает nullptr
```

<a id="sym-1456058"></a>

## FLevelSequenceActorSpawner::SpawnObject

Source/Runtime/LevelSequence/Private/LevelSequenceActorSpawner.cpp, строка 71 · function

```
UObject * FLevelSequenceActorSpawner::SpawnObject(FMovieSceneSpawnable & Spawnable,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState)
```

AST с фрагментами · строки 71–259

```
73 Объявляет — AActor* ObjectTemplate = Cast<AActor>(Spawnable.GetObjectTemplate());
74 Если (!ObjectTemplate)
76   Возвращает nullptr
79 Если (!ensure(!ObjectTemplate->GetClass()->HasAnyClassFlags(CLASS_NewerVersionExists)))
81   Возвращает nullptr
84 Объявляет — const EObjectFlags ObjectFlags = RF_Transient | RF_Transactional;
90 Объявляет — UObject* PlaybackContext = SharedPlaybackState->GetPlaybackContext();
91 Объявляет — UWorld* WorldContext = PlaybackContext ? PlaybackContext->GetWorld() : nullptr;
93 Объявляет — FName DesiredLevelName = Spawnable.GetLevelName();
94 Если (DesiredLevelName != NAME_None)
96   Если (WorldContext && WorldContext->GetFName() == DesiredLevelName)
100   Иначе
102     Объявляет — ULevelStreaming* LevelStreaming = GetLevelStreaming(DesiredLevelName, WorldContext);
103     Если (LevelStreaming && LevelStreaming->GetWorldAsset().IsValid())
105       Записывает в WorldContext значение LevelStreaming->GetWorldAsset().Get()
107     Иначе
109       Вызывает UE_LOGF(LogMovieScene, Warning, "Can't find sublevel '%ls' to spawn '%ls' into, defaulting to Persistent level", *DesiredLevelName.ToString(), *Spawnable.GetName())
114 Если (WorldContext == nullptr)
116   Вызывает UE_LOGF(LogMovieScene, Warning, "Can't find world to spawn '%ls' into, defaulting to Persistent level", *Spawnable.GetName())
118   Записывает в WorldContext значение GWorld
122 Объявляет — const bool bUseNetAddressableName = Spawnable.bNetAddressableName && (WorldContext->WorldType != EWorldType::Editor) && (WorldContext->GetNetMode() != ENetMode::NM_Standalone);
124 Объявляет — FName SpawnName = bUseNetAddressableName ? Spawnable.GetNetAddressableName(SharedPlaybackState, TemplateID) : #if WITH_EDITOR // Construct the object with the same name that we will set later on the actor to avoid renaming it inside SetActorLabel MakeUniqueObjectName(WorldContext->PersistentLevel, ObjectTemplate->GetClass(), *Spawnable.GetName());
128 Операция — #else
129 Операция — NAME_None
130 Операция — #endif
133 Если (!SpawnName.IsNone())
135   Объявляет — UObject* ExistingObject = StaticFindObjectFast(nullptr, WorldContext->PersistentLevel, SpawnName);
136   Если (ExistingObject)
138     Объявляет — FName DefunctName = MakeUniqueObjectName(WorldContext->PersistentLevel, ExistingObject->GetClass());
139     Вызывает ExistingObject->Rename(*DefunctName.ToString(), nullptr)
143 Объявляет — FStringView SpawnLabel;
145 Ветка препроцессора — #if WITH_EDITOR
146   Объявляет — const IConsoleVariable* AllowSetActorLabelCvar = IConsoleManager::Get().FindConsoleVariable(TEXT("LevelSequence.EnableReadableActorLabelsForSpawnables"));
147   Объявляет — const bool bAllowSetActorLabel = AllowSetActorLabelCvar && AllowSetActorLabelCvar->GetBool();
151   Если ((WorldContext->WorldType == EWorldType::Editor) || bAllowSetActorLabel)
153     Записывает в SpawnLabel значение Spawnable.GetName()
158 Объявляет — FActorSpawnParameters SpawnInfo;
160 Записывает в SpawnInfo.Name значение SpawnName
161 Ветка препроцессора — #if WITH_EDITOR
162   Записывает в SpawnInfo.InitialActorLabel значение SpawnLabel
164 Записывает в SpawnInfo.ObjectFlags значение ObjectFlags
165 Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
169 Записывает в SpawnInfo.bDeferConstruction значение true
170 Записывает в SpawnInfo.Template значение ObjectTemplate
171 Записывает в SpawnInfo.OverrideLevel значение WorldContext->PersistentLevel
174 Объявляет — FTransform SpawnTransform;
176 Если (USceneComponent* RootComponent = ObjectTemplate->GetRootComponent())
178   Вызывает SpawnTransform.SetTranslation(RootComponent->GetRelativeLocation())
179   Вызывает SpawnTransform.SetRotation(RootComponent->GetRelativeRotation().Quaternion())
180   Вызывает SpawnTransform.SetScale3D(RootComponent->GetRelativeScale3D())
182 Иначе
184   Записывает в SpawnTransform значение Spawnable.SpawnTransform
189 Перебор — for (UActorComponent* Component : ObjectTemplate->GetComponents())
191   Если (UParticleSystemComponent* ParticleComponent = Cast<UParticleSystemComponent>(Component))
194     Вызывает ParticleComponent->SetActiveFlag(false)
195     Записывает в Component->bAutoActivate значение false
200 Объявляет — AActor* SpawnedActor = WorldContext->SpawnActorAbsolute(ObjectTemplate->GetClass(), SpawnTransform, SpawnInfo);
201 Если (!SpawnedActor)
203   Возвращает nullptr
214 Ветка препроцессора — #if WITH_EDITOR
215   Записывает в SpawnedActor->bIsEditorPreviewActor значение false
219 Вызывает SpawnedActor->Tags.AddUnique(SequencerActorTag)
220 Если (bUseNetAddressableName)
222   Вызывает SpawnedActor->SetNetAddressable()
225 Ветка препроцессора — #if WITH_EDITOR
226   Если (GIsEditor)
229     Вызывает SpawnedActor->SetFlags(RF_Transactional)
231     Перебор — for (UActorComponent* Component : SpawnedActor->GetComponents())
233       Если (Component)
235         Вызывает Component->SetFlags(RF_Transactional)
241 Если (UMovieSceneEntitySystemLinker* Linker = SharedPlaybackState->GetLinker())
243   Если (UMovieSceneDeferredComponentMovementSystem* DeferredMovementSystem = Linker->FindSystem<UMovieSceneDeferredComponentMovementSystem>())
245     Перебор — for (UActorComponent* ActorComponent : SpawnedActor->GetComponents())
247       Если (USceneComponent* SceneComponent = Cast<USceneComponent>(ActorComponent))
249         Вызывает DeferredMovementSystem->DeferMovementUpdates(SceneComponent)
255 Объявляет — const bool bIsDefaultTransform = true;
256 Вызывает SpawnedActor->FinishSpawning(SpawnTransform, bIsDefaultTransform)
258 Возвращает SpawnedActor
```

<a id="sym-1456059"></a>

## FLevelSequenceActorSpawner::DestroySpawnedObject

Source/Runtime/LevelSequence/Private/LevelSequenceActorSpawner.cpp, строка 261 · function

```
void FLevelSequenceActorSpawner::DestroySpawnedObject(UObject & Object)
```

AST · строки 261–291

```
263 Объявляет — AActor* Actor = Cast<AActor>(&Object);
264 Если (!ensure(Actor))
266   Завершает вызов без значения
269 Ветка препроцессора — #if WITH_EDITOR
270   Если (GIsEditor)
273     Вызывает Actor->ClearFlags(RF_Transactional)
274     Перебор — for (UActorComponent* Component : Actor->GetComponents())
276       Если (Component)
278         Вызывает Component->ClearFlags(RF_Transactional)
284 Объявляет — UWorld* World = Actor->GetWorld();
285 Если (World)
287   Объявляет — const bool bNetForce = false;
288   Объявляет — const bool bShouldModifyLevel = false;
289   Вызывает World->DestroyActor(Actor, bNetForce, bShouldModifyLevel)
```

<a id="sym-1456060"></a>

## FLevelSequenceAnimSequenceLinkItem::SetAnimSequence

Source/Runtime/LevelSequence/Private/LevelSequenceAnimSequenceLink.cpp, строка 9 · function

```
void FLevelSequenceAnimSequenceLinkItem::SetAnimSequence(UAnimSequence * InAnimSequence)
```

AST · строки 9–12

```
11 Записывает в PathToAnimSequence значение FSoftObjectPath(InAnimSequence)
```

<a id="sym-1456061"></a>

## FLevelSequenceAnimSequenceLinkItem::ResolveAnimSequence

Source/Runtime/LevelSequence/Private/LevelSequenceAnimSequenceLink.cpp, строка 14 · function

```
UAnimSequence * FLevelSequenceAnimSequenceLinkItem::ResolveAnimSequence()
```

AST · строки 14–18

```
16 Объявляет — UObject *Object = PathToAnimSequence.TryLoad();
17 Возвращает Cast<UAnimSequence>(Object)
```

<a id="sym-1456062"></a>

## ULevelSequenceAnimSequenceLink::ULevelSequenceAnimSequenceLink

Source/Runtime/LevelSequence/Private/LevelSequenceAnimSequenceLink.cpp, строка 21 · function

```
ULevelSequenceAnimSequenceLink::ULevelSequenceAnimSequenceLink(class FObjectInitializer const & ObjectInitializer)
```

AST · строки 21–25

```
22 Инициализирует — : Super(ObjectInitializer)
23 Пустое тело функции.
```

<a id="sym-1456063"></a>

## FLevelSequenceBindingReference::FLevelSequenceBindingReference

Source/Runtime/LevelSequence/Private/LevelSequenceBindingReference.cpp, строка 28 · function

```
FLevelSequenceBindingReference::FLevelSequenceBindingReference(UObject * InObject,UObject * InContext)
```

AST с фрагментами · строки 28–56

```
30 Вызывает check(InContext && InObject)
32 Если (!InContext->IsA<UWorld>() && InObject->IsIn(InContext))
34   Записывает в ObjectPath значение InObject->GetPathName(InContext)
36 Иначе
38   Объявляет — FString FullPath = InObject->GetPathName();
40   Ветка препроцессора — #if WITH_EDITORONLY_DATA
41     Объявляет — UPackage* ObjectPackage = InObject->GetOutermost();
43     Если (ensure(ObjectPackage))
46       Если (ObjectPackage->GetPIEInstanceID() != INDEX_NONE)
48         Объявляет — FString PIEPrefix = FString::Printf(PLAYWORLD_PACKAGE_PREFIX TEXT("_%d_"), ObjectPackage->GetPIEInstanceID());
49         Вызывает FullPath.ReplaceInline(*PIEPrefix, TEXT(""))
54   Записывает в ExternalObjectPath значение FSoftObjectPath(FullPath)
```

<a id="sym-1456064"></a>

## FLevelSequenceBindingReference::Resolve

Source/Runtime/LevelSequence/Private/LevelSequenceBindingReference.cpp, строка 58 · function

```
UObject * FLevelSequenceBindingReference::Resolve(UObject * InContext,const FResolveBindingParams & InResolveBindingParams) const
```

AST · строки 58–115

```
63 Если (InContext && InContext->IsA<AActor>())
65   Если (ExternalObjectPath.IsNull())
67     Если (UE::IsSavingPackage(nullptr) || IsGarbageCollecting())
69       Возвращает nullptr
72     Возвращает FindObject<UObject>(InContext, *ObjectPath, EFindObjectFlags::None)
75 Иначе
75   Если (InContext && InContext->IsA<ULevel>() && InResolveBindingParams.StreamedLevelAssetPath.IsValid() && ExternalObjectPath.GetAssetPath() == InResolveBindingParams.StreamedLevelAssetPath)
77     Если (UE::IsSavingPackage(nullptr) || IsGarbageCollecting())
79       Возвращает nullptr
82     Объявляет — UObject* ResolvedObject = nullptr;
84     Объявляет — UObject* ContextOuter = InContext->GetOuter();
85     Вызывает check(ContextOuter)
86     Вызывает ContextOuter->ResolveSubobject(*ExternalObjectPath.GetSubPathString(), ResolvedObject, /*bLoadIfExists*/false)
87     Возвращает ResolvedObject
89   Иначе
89     Если (UObject* ResolvedObject = nullptr; ExternalObjectPath.IsValid() && InResolveBindingParams.WorldPartitionResolveData && InResolveBindingParams.WorldPartitionResolveData->ResolveObject(InResolveBindingParams.StreamingWorld, ExternalObjectPath, ResolvedObject))
91       Возвращает ResolvedObject
93     Иначе
95       Объявляет — FSoftObjectPath TempPath = ExternalObjectPath;
100       Вызывает TempPath.PreSavePath()
102       Ветка препроцессора — #if WITH_EDITORONLY_DATA
107         Объявляет — const int32 ContextPlayInEditorID = InContext ? InContext->GetOutermost()->GetPIEInstanceID() : INDEX_NONE;
108         Объявляет — FTemporaryPlayInEditorIDOverride PIEGuard(ContextPlayInEditorID);
111       Возвращает TempPath.ResolveObject()
114 Возвращает nullptr
```

<a id="sym-1456065"></a>

## FLevelSequenceBindingReference::operator ==

Source/Runtime/LevelSequence/Private/LevelSequenceBindingReference.cpp, строка 117 · function

```
bool FLevelSequenceBindingReference::operator ==(const FLevelSequenceBindingReference & Other) const
```

AST · строки 117–120

```
119 Возвращает ExternalObjectPath == Other.ExternalObjectPath && ObjectPath == Other.ObjectPath
```

<a id="sym-1456066"></a>

## FLevelSequenceBindingReference::PostSerialize

Source/Runtime/LevelSequence/Private/LevelSequenceBindingReference.cpp, строка 122 · function

```
void FLevelSequenceBindingReference::PostSerialize(const FArchive & Ar)
```

AST · строки 122–133

```
124 Если (Ar.IsLoading() && !PackageName_DEPRECATED.IsEmpty())
127   Объявляет — FString FullPath = PackageName_DEPRECATED + TEXT(".") + ObjectPath;
129   Вызывает ExternalObjectPath.SetPath(FullPath)
130   Вызывает ObjectPath.Reset()
131   Вызывает PackageName_DEPRECATED.Reset()
```

<a id="sym-1456067"></a>

## ResolveByPath

Source/Runtime/LevelSequence/Private/LevelSequenceBindingReference.cpp, строка 135 · function

```
UObject * ResolveByPath(UObject * InContext,const FString & InObjectPath)
```

AST · строки 135–179

```
137 Если (UE::IsSavingPackage(nullptr) || IsGarbageCollecting())
139   Возвращает nullptr
142 Если (!InObjectPath.IsEmpty())
144   Если (UObject* FoundObject = FindObject<UObject>(InContext, *InObjectPath, EFindObjectFlags::None))
146     Возвращает FoundObject
149   Ветка препроцессора — #if WITH_EDITOR
150     Объявляет — UWorld* WorldContext = InContext->GetWorld();
151     Если (WorldContext && WorldContext->IsPlayInEditor())
153       Объявляет — FString PackageRoot, PackagePath, PackageName;
154       Если (FPackageName::SplitLongPackageName(InObjectPath, PackageRoot, PackagePath, PackageName))
156         Объявляет — int32 ObjectDelimiterIdx = INDEX_NONE;
157         Вызывает PackageName.FindChar('.', ObjectDelimiterIdx)
158         Объявляет — const FString SubLevelObjPath = PackageName.Mid(ObjectDelimiterIdx + 1);
160         Перебор — for (ULevel* Level : WorldContext->GetLevels())
162           Объявляет — UPackage* Pkg = Level->GetOutermost();
163           Если (UObject* FoundObject = FindObject<UObject>(Pkg, *SubLevelObjPath, EFindObjectFlags::None))
165             Возвращает FoundObject
172   Если (UObject* FoundObject = FindFirstObject<UObject>(*InObjectPath, EFindFirstObjectOptions::NativeFirst))
174     Возвращает FoundObject
178 Возвращает nullptr
```

<a id="sym-1456068"></a>

## FUpgradedLevelSequenceBindingReferences::AddBinding

Source/Runtime/LevelSequence/Private/LevelSequenceBindingReference.cpp, строка 181 · function

```
void FUpgradedLevelSequenceBindingReferences::AddBinding(const FGuid & ObjectId,UObject * InObject,UObject * InContext)
```

AST · строки 181–188

```
183 Объявляет — FUniversalObjectLocator NewLocator(InObject, InContext);
184 Если (!NewLocator.IsEmpty())
186   Вызывает FMovieSceneBindingReferences::AddBinding(ObjectId, MoveTemp(NewLocator))
```

<a id="sym-1456069"></a>

## FUpgradedLevelSequenceBindingReferences::SerializeFromMismatchedTag

Source/Runtime/LevelSequence/Private/LevelSequenceBindingReference.cpp, строка 190 · function

```
bool FUpgradedLevelSequenceBindingReferences::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 190–239

```
192 Объявляет — using namespace UE::UniversalObjectLocator;
194 Если (!Tag.GetType().IsStruct(FLevelSequenceBindingReferences::StaticStruct()->GetFName()))
196   Возвращает false
199 Объявляет — FLevelSequenceBindingReferences Legacy;
200 Вызывает FLevelSequenceBindingReferences::StaticStruct()->SerializeItem(Slot, &Legacy, nullptr)
202 Перебор — for (TPair<FGuid, FLevelSequenceBindingReferenceArray>& Pair : Legacy.BindingIdToReferences)
204   Перебор — for (FLevelSequenceBindingReference& LegacyRef : Pair.Value.References)
206     Если (LegacyRef.ExternalObjectPath.IsNull())
209       Объявляет — FUniversalObjectLocator NewLocator;
210       Вызывает NewLocator.AddFragment<FSubObjectLocator>(MoveTemp(LegacyRef.ObjectPath))
212       Вызывает FMovieSceneBindingReferences::AddBinding(Pair.Key, MoveTemp(NewLocator))
214     Иначе
216       Объявляет — FUniversalObjectLocator NewLocator;
217       Вызывает NewLocator.AddFragment<FActorLocatorFragment>(MoveTemp(LegacyRef.ExternalObjectPath))
219       Вызывает FMovieSceneBindingReferences::AddBinding(Pair.Key, MoveTemp(NewLocator))
223 Перебор — for (const FGuid& AnimInstance : Legacy.AnimSequenceInstances)
225   Объявляет — FUniversalObjectLocator NewLocator;
226   Вызывает NewLocator.AddFragment<FAnimInstanceLocatorFragment>(EAnimInstanceLocatorFragmentType::AnimInstance)
228   Вызывает FMovieSceneBindingReferences::AddBinding(AnimInstance, MoveTemp(NewLocator))
231 Перебор — for (const FGuid& AnimInstance : Legacy.PostProcessInstances)
233   Объявляет — FUniversalObjectLocator NewLocator;
234   Вызывает NewLocator.AddFragment<FAnimInstanceLocatorFragment>(EAnimInstanceLocatorFragmentType::PostProcessAnimInstance)
236   Вызывает FMovieSceneBindingReferences::AddBinding(AnimInstance, MoveTemp(NewLocator))
238 Возвращает true
```

<a id="sym-1456070"></a>

## FLevelSequenceObjectReferenceMap::Serialize

Source/Runtime/LevelSequence/Private/LevelSequenceBindingReference.cpp, строка 241 · function

```
bool FLevelSequenceObjectReferenceMap::Serialize(FArchive & Ar)
```

AST · строки 241–268

```
243 Объявляет — int32 Num = Map.Num();
244 Операция — Ar << Num
246 Если (Ar.IsLoading())
248   Цикл с условием — while(Num-- > 0)
250     Объявляет — FGuid Key;
251     Операция — Ar << Key
253     Объявляет — FLevelSequenceLegacyObjectReference Value;
254     Операция — Ar << Value
256     Вызывает Map.Add(Key, Value)
259 Иначе
259   Если (Ar.IsSaving() || Ar.IsCountingMemory() || Ar.IsObjectReferenceCollector())
261     Перебор — for (auto& Pair : Map)
263       Операция — Ar << Pair.Key
264       Операция — Ar << Pair.Value
267 Возвращает true
```

<a id="sym-1456071"></a>

## ULevelSequenceBurnIn::ULevelSequenceBurnIn

Source/Runtime/LevelSequence/Private/LevelSequenceBurnIn.cpp, строка 7 · function

```
ULevelSequenceBurnIn::ULevelSequenceBurnIn(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-1456072"></a>

## ULevelSequenceBurnIn::TakeSnapshotsFrom

Source/Runtime/LevelSequence/Private/LevelSequenceBurnIn.cpp, строка 12 · function

```
void ULevelSequenceBurnIn::TakeSnapshotsFrom(ALevelSequenceActor & InActor)
```

AST · строки 12–21

```
14 Записывает в LevelSequenceActor значение &InActor
15 Объявляет — ULevelSequencePlayer* SequencePlayer = InActor.GetSequencePlayer();
16 Если (ensure(SequencePlayer))
18   Вызывает SequencePlayer->OnSequenceUpdated().AddUObject(this, &ULevelSequenceBurnIn::OnSequenceUpdated)
19   Вызывает SequencePlayer->TakeFrameSnapshot(FrameInformation)
```

<a id="sym-1456073"></a>

## ULevelSequenceBurnIn::OnSequenceUpdated

Source/Runtime/LevelSequence/Private/LevelSequenceBurnIn.cpp, строка 23 · function

```
void ULevelSequenceBurnIn::OnSequenceUpdated(const UMovieSceneSequencePlayer & Player,FFrameTime CurrentTime,FFrameTime PreviousTime)
```

AST · строки 23–26

```
25 Вызывает static_cast<const ULevelSequencePlayer&>(Player).TakeFrameSnapshot(FrameInformation)
```

<a id="sym-1456074"></a>

## ULevelSequenceDirector::GetWorld

Source/Runtime/LevelSequence/Private/LevelSequenceDirector.cpp, строка 19 · function

```
UWorld * ULevelSequenceDirector::GetWorld() const
```

AST · строки 19–26

```
21 Если (ULevel* OuterLevel = GetTypedOuter<ULevel>())
23   Возвращает OuterLevel->OwningWorld
25 Возвращает GetTypedOuter<UWorld>()
```

<a id="sym-1456075"></a>

## ULevelSequenceDirector::FindSequenceInstance

Source/Runtime/LevelSequence/Private/LevelSequenceDirector.cpp, строка 28 · function

```
const UE::MovieScene::FSequenceInstance * ULevelSequenceDirector::FindSequenceInstance() const
```

AST · строки 28–43

```
30 Объявляет — using namespace UE::MovieScene;
32 Если (UMovieSceneEntitySystemLinker* Linker = WeakLinker.Get())
34   Объявляет — const FInstanceHandle InstanceHandle(InstanceID, InstanceSerial);
35   Объявляет — const FInstanceRegistry* InstanceRegistry = Linker->GetInstanceRegistry();
36   Если (InstanceRegistry->IsHandleValid(InstanceHandle))
38     Объявляет — const FSequenceInstance& Instance = InstanceRegistry->GetInstance(InstanceHandle);
39     Возвращает &Instance
42 Возвращает nullptr
```

<a id="sym-1456076"></a>

## ULevelSequenceDirector::GetRootSequenceCustomClock

Source/Runtime/LevelSequence/Private/LevelSequenceDirector.cpp, строка 45 · function

```
UMovieSceneClock * ULevelSequenceDirector::GetRootSequenceCustomClock() const
```

AST · строки 45–62

```
47 Объявляет — using namespace UE::MovieScene;
49 Если (const FSequenceInstance* Instance = FindSequenceInstance())
51   Объявляет — TSharedPtr<const FSharedPlaybackState> SharedPlaybackState = Instance->GetSharedPlaybackState();
52   Объявляет — UMovieSceneSequence* RootSequence = SharedPlaybackState->GetRootSequence();
53   Если (RootSequence)
55     Если (UMovieScene* MovieScene = RootSequence->GetMovieScene())
57       Возвращает MovieScene->GetCustomClock()
61 Возвращает nullptr
```

<a id="sym-1456077"></a>

## ULevelSequenceDirector::GetSequenceCustomClock

Source/Runtime/LevelSequence/Private/LevelSequenceDirector.cpp, строка 64 · function

```
UMovieSceneClock * ULevelSequenceDirector::GetSequenceCustomClock() const
```

AST · строки 64–88

```
66 Объявляет — using namespace UE::MovieScene;
68 Если (const FSequenceInstance* Instance = FindSequenceInstance())
70   Объявляет — TSharedPtr<const FSharedPlaybackState> SharedPlaybackState = Instance->GetSharedPlaybackState();
71   Объявляет — UMovieSceneSequence* Sequence = SharedPlaybackState->GetRootSequence();
73   Объявляет — const FMovieSceneSequenceID ActualSubSequenceID(SubSequenceID);
74   Если (ActualSubSequenceID != MovieSceneSequenceID::Root)
76     Записывает в Sequence значение SharedPlaybackState->GetHierarchy()->FindSubSequence(ActualSubSequenceID)
79   Если (Sequence)
81     Если (UMovieScene* MovieScene = Sequence->GetMovieScene())
83       Возвращает MovieScene->GetCustomClock()
87 Возвращает nullptr
```

<a id="sym-1456078"></a>

## ULevelSequenceDirector::GetRootSequenceTime

Source/Runtime/LevelSequence/Private/LevelSequenceDirector.cpp, строка 90 · function

```
FQualifiedFrameTime ULevelSequenceDirector::GetRootSequenceTime() const
```

AST · строки 90–113

```
92 Объявляет — using namespace UE::MovieScene;
94 Если (const FSequenceInstance* Instance = FindSequenceInstance())
96   Объявляет — TSharedPtr<const FSharedPlaybackState> SharedPlaybackState = Instance->GetSharedPlaybackState();
97   Объявляет — UMovieSceneSequence* RootSequence = SharedPlaybackState->GetRootSequence();
98   Если (RootSequence)
100     Объявляет — const FRootInstanceHandle RootInstanceHandle = Instance->GetRootInstanceHandle();
101     Объявляет — const FInstanceRegistry* InstanceRegistry = SharedPlaybackState->GetLinker()->GetInstanceRegistry();
102     Объявляет — const FSequenceInstance& RootInstance = InstanceRegistry->GetInstance(RootInstanceHandle);
105     Объявляет — FFrameRate DisplayRate = RootSequence->GetMovieScene()->GetDisplayRate();
106     Объявляет — FMovieSceneContext Context = RootInstance.GetContext();
108     Объявляет — FFrameTime DisplayRateTime = ConvertFrameTime(Context.GetTime(), Context.GetFrameRate(), DisplayRate);
109     Возвращает FQualifiedFrameTime(DisplayRateTime, DisplayRate)
112 Возвращает FQualifiedFrameTime(0, FFrameRate())
```

<a id="sym-1456079"></a>

## ULevelSequenceDirector::GetCurrentTime

Source/Runtime/LevelSequence/Private/LevelSequenceDirector.cpp, строка 115 · function

```
FQualifiedFrameTime ULevelSequenceDirector::GetCurrentTime() const
```

AST · строки 115–138

```
117 Объявляет — using namespace UE::MovieScene;
119 Если (const FSequenceInstance* Instance = FindSequenceInstance())
121   Объявляет — TSharedPtr<const FSharedPlaybackState> SharedPlaybackState = Instance->GetSharedPlaybackState();
122   Объявляет — UMovieSceneSequence* Sequence = SharedPlaybackState->GetRootSequence();
124   Объявляет — const FMovieSceneSequenceID ActualSubSequenceID(SubSequenceID);
125   Если (ActualSubSequenceID != MovieSceneSequenceID::Root)
127     Записывает в Sequence значение SharedPlaybackState->GetHierarchy()->FindSubSequence(ActualSubSequenceID)
131   Объявляет — FFrameRate DisplayRate = Sequence->GetMovieScene()->GetDisplayRate();
132   Объявляет — FMovieSceneContext Context = Instance->GetContext();
134   Объявляет — FFrameTime DisplayRateTime = ConvertFrameTime(Context.GetTime(), Context.GetFrameRate(), DisplayRate);
135   Возвращает FQualifiedFrameTime(DisplayRateTime, DisplayRate)
137 Возвращает FQualifiedFrameTime(0, FFrameRate())
```

<a id="sym-1456080"></a>

## ULevelSequenceDirector::GetBoundObjects

Source/Runtime/LevelSequence/Private/LevelSequenceDirector.cpp, строка 141 · function

```
TArray<UObject * > ULevelSequenceDirector::GetBoundObjects(FMovieSceneObjectBindingID ObjectBinding)
```

AST · строки 141–165

```
143 Объявляет — using namespace UE::MovieScene;
145 Объявляет — TArray<UObject*> Objects;
147 Если (const FSequenceInstance* Instance = FindSequenceInstance())
149   Объявляет — FMovieSceneSequenceID ActualSubSequenceID(SubSequenceID);
150   Объявляет — TSharedPtr<const FSharedPlaybackState> SharedPlaybackState = Instance->GetSharedPlaybackState();
151   Перебор — for (TWeakObjectPtr<> WeakObject : ObjectBinding.ResolveBoundObjects(ActualSubSequenceID, SharedPlaybackState.ToSharedRef()))
153     Если (UObject* Object = WeakObject.Get())
155       Вызывает Objects.Add(Object)
159 Иначе
161   Вызывает FFrame::KismetExecutionMessage(TEXT("No player interface available or assigned."), ELogVerbosity::Error)
164 Возвращает Objects
```

<a id="sym-1456081"></a>

## ULevelSequenceDirector::GetBoundObject

Source/Runtime/LevelSequence/Private/LevelSequenceDirector.cpp, строка 167 · function

```
UObject * ULevelSequenceDirector::GetBoundObject(FMovieSceneObjectBindingID ObjectBinding)
```

AST · строки 167–189

```
169 Объявляет — using namespace UE::MovieScene;
171 Если (const FSequenceInstance* Instance = FindSequenceInstance())
173   Объявляет — FMovieSceneSequenceID ActualSubSequenceID(SubSequenceID);
174   Объявляет — TSharedPtr<const FSharedPlaybackState> SharedPlaybackState = Instance->GetSharedPlaybackState();
175   Перебор — for (TWeakObjectPtr<> WeakObject : ObjectBinding.ResolveBoundObjects(ActualSubSequenceID, SharedPlaybackState.ToSharedRef()))
177     Если (UObject* Object = WeakObject.Get())
179       Возвращает Object
183 Иначе
185   Вызывает FFrame::KismetExecutionMessage(TEXT("No player interface available or assigned."), ELogVerbosity::Error)
188 Возвращает nullptr
```

<a id="sym-1456082"></a>

## ULevelSequenceDirector::GetBoundActors

Source/Runtime/LevelSequence/Private/LevelSequenceDirector.cpp, строка 191 · function

```
TArray<AActor * > ULevelSequenceDirector::GetBoundActors(FMovieSceneObjectBindingID ObjectBinding)
```

AST · строки 191–215

```
193 Объявляет — using namespace UE::MovieScene;
195 Объявляет — TArray<AActor*> Actors;
197 Если (const FSequenceInstance* Instance = FindSequenceInstance())
199   Объявляет — FMovieSceneSequenceID ActualSubSequenceID(SubSequenceID);
200   Объявляет — TSharedPtr<const FSharedPlaybackState> SharedPlaybackState = Instance->GetSharedPlaybackState();
201   Перебор — for (TWeakObjectPtr<> WeakObject : ObjectBinding.ResolveBoundObjects(ActualSubSequenceID, SharedPlaybackState.ToSharedRef()))
203     Если (AActor* Actor = Cast<AActor>(WeakObject.Get()))
205       Вызывает Actors.Add(Actor)
209 Иначе
211   Вызывает FFrame::KismetExecutionMessage(TEXT("No player interface available or assigned."), ELogVerbosity::Error)
214 Возвращает Actors
```

<a id="sym-1456083"></a>

## ULevelSequenceDirector::GetBoundActor

Source/Runtime/LevelSequence/Private/LevelSequenceDirector.cpp, строка 217 · function

```
AActor * ULevelSequenceDirector::GetBoundActor(FMovieSceneObjectBindingID ObjectBinding)
```

AST · строки 217–239

```
219 Объявляет — using namespace UE::MovieScene;
221 Если (const FSequenceInstance* Instance = FindSequenceInstance())
223   Объявляет — FMovieSceneSequenceID ActualSubSequenceID(SubSequenceID);
224   Объявляет — TSharedPtr<const FSharedPlaybackState> SharedPlaybackState = Instance->GetSharedPlaybackState();
225   Перебор — for (TWeakObjectPtr<> WeakObject : ObjectBinding.ResolveBoundObjects(ActualSubSequenceID, SharedPlaybackState.ToSharedRef()))
227     Если (AActor* Actor = Cast<AActor>(WeakObject.Get()))
229       Возвращает Actor
233 Иначе
235   Вызывает FFrame::KismetExecutionMessage(TEXT("No player interface available or assigned."), ELogVerbosity::Error)
238 Возвращает nullptr
```

<a id="sym-1456084"></a>

## ULevelSequenceDirector::GetSequence

Source/Runtime/LevelSequence/Private/LevelSequenceDirector.cpp, строка 241 · function

```
UMovieSceneSequence * ULevelSequenceDirector::GetSequence()
```

AST · строки 241–264

```
243 Объявляет — using namespace UE::MovieScene;
245 Если (const FSequenceInstance* Instance = FindSequenceInstance())
247   Объявляет — FMovieSceneSequenceID ActualSubSequenceID(SubSequenceID);
248   Объявляет — TSharedPtr<const FSharedPlaybackState> SharedPlaybackState = Instance->GetSharedPlaybackState();
249   Если (ActualSubSequenceID == MovieSceneSequenceID::Root)
251     Возвращает SharedPlaybackState->GetRootSequence()
253   Иначе
255     Возвращает SharedPlaybackState->GetHierarchy()->FindSubSequence(ActualSubSequenceID)
258 Иначе
260   Вызывает FFrame::KismetExecutionMessage(TEXT("No sequence player."), ELogVerbosity::Error)
262   Возвращает nullptr
```

<a id="sym-1456085"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/LevelSequence/Private/LevelSequenceModule.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY(LogLevelSequence)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1456086"></a>

## FLevelSequenceModule::StartupModule

Source/Runtime/LevelSequence/Private/LevelSequenceModule.cpp, строка 19 · function

```
void FLevelSequenceModule::StartupModule()
```

AST · строки 19–40

```
21 Объявляет — using namespace UE::UniversalObjectLocator;
23 Объявляет — IUniversalObjectLocatorModule& UOLModule = FModuleManager::Get().LoadModuleChecked<IUniversalObjectLocatorModule>("UniversalObjectLocator");
25 Объявляет — FFragmentTypeParameters Parameters("ls_lazy_obj_ptr", FText());
26 Записывает в FLegacyLazyObjectPtrFragment::FragmentType значение UOLModule.RegisterFragmentType<FLegacyLazyObjectPtrFragment>(Parameters)
28 Записывает в OnCreateMovieSceneObjectSpawnerDelegateHandle значение RegisterObjectSpawner(FOnCreateMovieSceneObjectSpawner::CreateStatic(&FLevelSequenceActorSpawner::CreateObjectSpawner))
30 Ветка препроцессора — #if WITH_EDITOR
33   Объявляет — UMovieSceneMetaData* MetaData = GetMutableDefault<ULevelSequence>()->FindOrAddMetaData<UMovieSceneMetaData>();
34   Вызывает MetaData->SetFlags(RF_Transient)
35   Объявляет — UMovieSceneShotMetaData* ShotMetaData = GetMutableDefault<ULevelSequence>()->FindOrAddMetaData<UMovieSceneShotMetaData>();
36   Вызывает ShotMetaData->SetFlags(RF_Transient)
38   Записывает в LevelSequenceCDO значение GetMutableDefault<ULevelSequence>()
```

<a id="sym-1456087"></a>

## FLevelSequenceModule::ShutdownModule

Source/Runtime/LevelSequence/Private/LevelSequenceModule.cpp, строка 42 · function

```
void FLevelSequenceModule::ShutdownModule()
```

AST · строки 42–53

```
44 Ветка препроцессора — #if WITH_EDITOR
45   Если (ULevelSequence* CDO = LevelSequenceCDO.Get())
47     Вызывает CDO->RemoveMetaData<UMovieSceneShotMetaData>()
48     Вызывает CDO->RemoveMetaData<UMovieSceneMetaData>()
52 Вызывает UnregisterObjectSpawner(OnCreateMovieSceneObjectSpawnerDelegateHandle)
```

<a id="sym-1456088"></a>

## __anonf5b5c7ea0111::FindActorBySequenceName

Source/Runtime/LevelSequence/Private/LevelSequenceModule.cpp, строка 58 · function

```
AActor * __anonf5b5c7ea0111::FindActorBySequenceName(const FString & SequenceNameStr,UWorld * InWorld)
```

AST · строки 58–79

```
60 Перебор — for (ULevel* Level : InWorld->GetLevels())
62   Если (Level)
64     Перебор — for (AActor* Actor : Level->Actors)
66       Если (ALevelSequenceActor* LevelSequenceActor = Cast<ALevelSequenceActor>(Actor))
68         Объявляет — ULevelSequence* LevelSequence = LevelSequenceActor->GetSequence();
69         Если (LevelSequence && GetNameSafe(LevelSequence) == SequenceNameStr)
71           Возвращает Actor
78 Возвращает nullptr
```

<a id="sym-1456089"></a>

## __anonf5b5c7ea0111::GetLevelSequencePlayers

Source/Runtime/LevelSequence/Private/LevelSequenceModule.cpp, строка 81 · function

```
TArray<TWeakObjectPtr<UMovieSceneSequencePlayer>> __anonf5b5c7ea0111::GetLevelSequencePlayers(UWorld * InWorld,const TCHAR ** InStr,FOutputDevice & Ar)
```

AST · строки 81–108

```
83 Объявляет — TArray<TWeakObjectPtr<UMovieSceneSequencePlayer>> LevelSequencePlayers;
85 Объявляет — FString SequencesString = FParse::Token(*InStr, 0);
86 Объявляет — TArray<FString> Splits;
87 Вызывает SequencesString.ParseIntoArray(Splits, TEXT(","))
89 Перебор — for (FString Split : Splits)
91   Объявляет — AActor* FoundActor = FindActorBySequenceName(Split, InWorld);
92   Если (ALevelSequenceActor* LevelSequenceActor = Cast<ALevelSequenceActor>(FoundActor))
94     Объявляет — UMovieSceneSequencePlayer* Player = LevelSequenceActor->GetSequencePlayer();
95     Если (!Player)
97       Вызывает LevelSequenceActor->InitializePlayer()
100     Если (Player)
102       Вызывает LevelSequencePlayers.Add(Player)
107 Возвращает LevelSequencePlayers
```

<a id="sym-1456090"></a>

## __anonf5b5c7ea0111::HandleLevelSequencePlay

Source/Runtime/LevelSequence/Private/LevelSequenceModule.cpp, строка 111 · function

```
bool __anonf5b5c7ea0111::HandleLevelSequencePlay(UWorld * InWorld,const TCHAR ** InStr,FOutputDevice & Ar)
```

AST · строки 111–128

```
113 Объявляет — TArray<TWeakObjectPtr<UMovieSceneSequencePlayer> > LevelSequencePlayers = GetLevelSequencePlayers(InWorld, InStr, Ar);
114 Если (LevelSequencePlayers.Num() == 0)
116   Вызывает Ar.Log(TEXT("No level sequences found."))
117   Возвращает false
120 Перебор — for (TWeakObjectPtr<UMovieSceneSequencePlayer> LevelSequencePlayer : LevelSequencePlayers)
122   Если (LevelSequencePlayer.Get())
124     Вызывает LevelSequencePlayer.Get()->Play()
127 Возвращает true
```

<a id="sym-1456091"></a>

## __anonf5b5c7ea0111::HandleLevelSequencePause

Source/Runtime/LevelSequence/Private/LevelSequenceModule.cpp, строка 131 · function

```
bool __anonf5b5c7ea0111::HandleLevelSequencePause(UWorld * InWorld,const TCHAR ** InStr,FOutputDevice & Ar)
```

AST · строки 131–148

```
133 Объявляет — TArray<TWeakObjectPtr<UMovieSceneSequencePlayer> > LevelSequencePlayers = GetLevelSequencePlayers(InWorld, InStr, Ar);
134 Если (LevelSequencePlayers.Num() == 0)
136   Вызывает Ar.Log(TEXT("No level sequences found."))
137   Возвращает false
140 Перебор — for (TWeakObjectPtr<UMovieSceneSequencePlayer> LevelSequencePlayer : LevelSequencePlayers)
142   Если (LevelSequencePlayer.Get())
144     Вызывает LevelSequencePlayer.Get()->Pause()
147 Возвращает true
```

<a id="sym-1456092"></a>

## __anonf5b5c7ea0111::HandleLevelSequenceStop

Source/Runtime/LevelSequence/Private/LevelSequenceModule.cpp, строка 151 · function

```
bool __anonf5b5c7ea0111::HandleLevelSequenceStop(UWorld * InWorld,const TCHAR ** InStr,FOutputDevice & Ar)
```

AST · строки 151–168

```
153 Объявляет — TArray<TWeakObjectPtr<UMovieSceneSequencePlayer> > LevelSequencePlayers = GetLevelSequencePlayers(InWorld, InStr, Ar);
154 Если (LevelSequencePlayers.Num() == 0)
156   Вызывает Ar.Log(TEXT("No level sequences found."))
157   Возвращает false
160 Перебор — for (TWeakObjectPtr<UMovieSceneSequencePlayer> LevelSequencePlayer : LevelSequencePlayers)
162   Если (LevelSequencePlayer.Get())
164     Вызывает LevelSequencePlayer.Get()->Stop()
167 Возвращает true
```

<a id="sym-1456093"></a>

## __anonf5b5c7ea0111::HandleLevelSequenceSetPlaybackPosition

Source/Runtime/LevelSequence/Private/LevelSequenceModule.cpp, строка 171 · function

```
bool __anonf5b5c7ea0111::HandleLevelSequenceSetPlaybackPosition(UWorld * InWorld,const TCHAR ** InStr,FOutputDevice & Ar)
```

AST · строки 171–199

```
173 Объявляет — TArray<TWeakObjectPtr<UMovieSceneSequencePlayer> > LevelSequencePlayers = GetLevelSequencePlayers(InWorld, InStr, Ar);
174 Если (LevelSequencePlayers.Num() == 0)
176   Вызывает Ar.Log(TEXT("No level sequences found."))
177   Возвращает false
180 Объявляет — FString FrameNumberString = FParse::Token(*InStr, 0);
181 Если (!FChar::IsDigit(**FrameNumberString))
183   Вызывает Ar.Logf(TEXT("Invalid frame number to set playback position to: %s"), *FrameNumberString)
184   Возвращает false
187 Объявляет — int32 FrameNumber = FCString::Atoi(*FrameNumberString);
188 Вызывает Ar.Logf(TEXT("Setting playback position to: %d"), FrameNumber)
190 Перебор — for (TWeakObjectPtr<UMovieSceneSequencePlayer> LevelSequencePlayer : LevelSequencePlayers)
192   Если (LevelSequencePlayer.Get())
194     Объявляет — FMovieSceneSequencePlaybackParams PlaybackParams(FFrameTime(FrameNumber), EUpdatePositionMethod::Play);
195     Вызывает LevelSequencePlayer.Get()->SetPlaybackPosition(PlaybackParams)
198 Возвращает true
```

<a id="sym-1456094"></a>

## __anonf5b5c7ea0111::HandleLevelSequencePlayTo

Source/Runtime/LevelSequence/Private/LevelSequenceModule.cpp, строка 201 · function

```
bool __anonf5b5c7ea0111::HandleLevelSequencePlayTo(UWorld * InWorld,const TCHAR ** InStr,FOutputDevice & Ar)
```

AST · строки 201–230

```
203 Объявляет — TArray<TWeakObjectPtr<UMovieSceneSequencePlayer> > LevelSequencePlayers = GetLevelSequencePlayers(InWorld, InStr, Ar);
204 Если (LevelSequencePlayers.Num() == 0)
206   Вызывает Ar.Log(TEXT("No level sequences found."))
207   Возвращает false
210 Объявляет — FString FrameNumberString = FParse::Token(*InStr, 0);
211 Если (!FChar::IsDigit(**FrameNumberString))
213   Вызывает Ar.Logf(TEXT("Invalid frame number to play to: %s"), *FrameNumberString)
214   Возвращает false
217 Объявляет — int32 FrameNumber = FCString::Atoi(*FrameNumberString);
218 Вызывает Ar.Logf(TEXT("Playing to: %d"), FrameNumber)
220 Перебор — for (TWeakObjectPtr<UMovieSceneSequencePlayer> LevelSequencePlayer : LevelSequencePlayers)
222   Если (LevelSequencePlayer.Get())
224     Объявляет — FMovieSceneSequencePlaybackParams PlaybackParams(FFrameTime(FrameNumber), EUpdatePositionMethod::Play);
225     Объявляет — FMovieSceneSequencePlayToParams PlayToParams;
226     Вызывает LevelSequencePlayer.Get()->PlayTo(PlaybackParams, PlayToParams)
229 Возвращает true
```

<a id="sym-1456095"></a>

## __anonf5b5c7ea0111::HandleLevelSequenceSetClockSource

Source/Runtime/LevelSequence/Private/LevelSequenceModule.cpp, строка 232 · function

```
bool __anonf5b5c7ea0111::HandleLevelSequenceSetClockSource(UWorld * InWorld,const TCHAR ** InStr,FOutputDevice & Ar)
```

AST · строки 232–283

```
234 Объявляет — TArray<TWeakObjectPtr<UMovieSceneSequencePlayer> > LevelSequencePlayers = GetLevelSequencePlayers(InWorld, InStr, Ar);
235 Если (LevelSequencePlayers.Num() == 0)
237   Вызывает Ar.Log(TEXT("No level sequences found."))
238   Возвращает false
241 Объявляет — FString ClockSource = FParse::Token(*InStr, 0);
243 Объявляет — TSharedPtr<FMovieSceneTimeController> TimeController;
245 Если (ClockSource.Compare("Tick", ESearchCase::IgnoreCase) == 0)
247   Записывает в TimeController значение MakeShared<FMovieSceneTimeController_Tick>()
249 Иначе
249   Если (ClockSource.Compare("Audio", ESearchCase::IgnoreCase) == 0)
251     Записывает в TimeController значение MakeShared<FMovieSceneTimeController_AudioClock>()
253   Иначе
253     Если (ClockSource.Compare("Platform", ESearchCase::IgnoreCase) == 0)
255       Записывает в TimeController значение MakeShared<FMovieSceneTimeController_PlatformClock>()
257     Иначе
257       Если (ClockSource.Compare("RelativeTimecode", ESearchCase::IgnoreCase) == 0)
259         Записывает в TimeController значение MakeShared<FMovieSceneTimeController_RelativeTimecodeClock>()
261       Иначе
261         Если (ClockSource.Compare("Timecode", ESearchCase::IgnoreCase) == 0)
263           Записывает в TimeController значение MakeShared<FMovieSceneTimeController_TimecodeClock>()
265         Иначе
265           Если (ClockSource.Compare("PlayEveryFrame", ESearchCase::IgnoreCase) == 0)
267             Записывает в TimeController значение MakeShared<FMovieSceneTimeController_PlayEveryFrame>()
269           Иначе
271             Вызывает Ar.Log(TEXT("Unknown clock source. Valid clock sources are: Tick, Audio, Platform, RelativeTimecode, Timecode, PlayEveryFrame"))
272             Возвращает false
275 Перебор — for (TWeakObjectPtr<UMovieSceneSequencePlayer> LevelSequencePlayer : LevelSequencePlayers)
277   Если (LevelSequencePlayer.Get())
279     Вызывает LevelSequencePlayer.Get()->SetTimeController(TimeController)
282 Возвращает true
```

<a id="sym-1456096"></a>

## FLevelSequenceModule::Exec_Runtime

Source/Runtime/LevelSequence/Private/LevelSequenceModule.cpp, строка 287 · function

```
bool FLevelSequenceModule::Exec_Runtime(class UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 287–347

```
289 Если (FParse::Command(&Cmd, TEXT("Sequencer")))
291   Если (FParse::Command(&Cmd, TEXT("Play")))
293     Если (HandleLevelSequencePlay(InWorld, &Cmd, Ar))
295       Возвращает true
298   Иначе
298     Если (FParse::Command(&Cmd, TEXT("Pause")))
300       Если (HandleLevelSequencePause(InWorld, &Cmd, Ar))
302         Возвращает true
305     Иначе
305       Если (FParse::Command(&Cmd, TEXT("Stop")))
307         Если (HandleLevelSequenceStop(InWorld, &Cmd, Ar))
309           Возвращает true
312       Иначе
312         Если (FParse::Command(&Cmd, TEXT("SetPlaybackPosition")))
314           Если (HandleLevelSequenceSetPlaybackPosition(InWorld, &Cmd, Ar))
316             Возвращает true
319         Иначе
319           Если (FParse::Command(&Cmd, TEXT("PlayTo")))
321             Если (HandleLevelSequencePlayTo(InWorld, &Cmd, Ar))
323               Возвращает true
326           Иначе
326             Если (FParse::Command(&Cmd, TEXT("SetClockSource")))
328               Если (HandleLevelSequenceSetClockSource(InWorld, &Cmd, Ar))
330                 Возвращает true
335   Вызывает Ar.Log(TEXT("Usage: Sequencer <Command>"))
336   Вызывает Ar.Log(TEXT(""))
337   Вызывает Ar.Log(TEXT("Command"))
338   Вызывает Ar.Log(TEXT("    Play <SequenceName> = Start playback forwards from the current time cursor position, using the current play rate"))
339   Вызывает Ar.Log(TEXT("    Pause <SequenceName> = Pause playback"))
340   Вызывает Ar.Log(TEXT("    Stop <SequenceName> = Stop playback and move the cursor to the end (or start, for reversed playback) of the sequence"))
341   Вызывает Ar.Log(TEXT("    SetPlaybackPosition <SequenceName> <FrameNumber> = Set the current time of the player by evaluating from the current time to the specified time"))
342   Вызывает Ar.Log(TEXT("    PlayTo <SequenceName> <FrameNumber> = Play from the current position to the requested position and pause"))
343   Вызывает Ar.Log(TEXT("    SetClockSource <SequenceName> <ClockSource, ie. Tick, Audio, PlayEveryFrame> = Set the clock source"))
346 Возвращает false
```

<a id="sym-1456097"></a>

## FLevelSequenceModule::RegisterObjectSpawner

Source/Runtime/LevelSequence/Private/LevelSequenceModule.cpp, строка 349 · function

```
FDelegateHandle FLevelSequenceModule::RegisterObjectSpawner(FOnCreateMovieSceneObjectSpawner InOnCreateMovieSceneObjectSpawner)
```

AST · строки 349–353

```
351 Вызывает OnCreateMovieSceneObjectSpawnerDelegates.Add(InOnCreateMovieSceneObjectSpawner)
352 Возвращает OnCreateMovieSceneObjectSpawnerDelegates.Last().GetHandle()
```

<a id="sym-1456098"></a>

## FLevelSequenceModule::UnregisterObjectSpawner

Source/Runtime/LevelSequence/Private/LevelSequenceModule.cpp, строка 355 · function

```
void FLevelSequenceModule::UnregisterObjectSpawner(FDelegateHandle InHandle)
```

AST · строки 355–358

```
357 Вызывает OnCreateMovieSceneObjectSpawnerDelegates.RemoveAll([=](const FOnCreateMovieSceneObjectSpawner& Delegate) { return Delegate.GetHandle() == InHandle; })
```

<a id="sym-1456099"></a>

## FLevelSequenceModule::UnregisterObjectSpawner::__anonf5b5c7ea0202

Source/Runtime/LevelSequence/Private/LevelSequenceModule.cpp, строка 357 · function

```
FLevelSequenceModule::UnregisterObjectSpawner::__anonf5b5c7ea0202(const FOnCreateMovieSceneObjectSpawner& Delegate)
```

Лямбда AST · строки 357–357

```
357 Захват лямбды — [=]
357 Возвращает Delegate.GetHandle() == InHandle
```

<a id="sym-1456100"></a>

## FLevelSequenceModule::OnNewActorTrackAdded

Source/Runtime/LevelSequence/Private/LevelSequenceModule.cpp, строка 360 · function

```
FLevelSequenceModule::FOnNewActorTrackAdded & FLevelSequenceModule::OnNewActorTrackAdded()
```

Границы Ctags · строки 360–363

```
362 Возвращает NewActorTrackAdded
```

<a id="sym-1456101"></a>

## FLevelSequenceModule::GenerateObjectSpawners

Source/Runtime/LevelSequence/Private/LevelSequenceModule.cpp, строка 365 · function

```
void FLevelSequenceModule::GenerateObjectSpawners(TArray<TSharedRef<IMovieSceneObjectSpawner>> & OutSpawners) const
```

AST · строки 365–379

```
367 Перебор — for (const FOnCreateMovieSceneObjectSpawner& SpawnerFactory : OnCreateMovieSceneObjectSpawnerDelegates)
369   Вызывает check(SpawnerFactory.IsBound())
370   Вызывает OutSpawners.Add(SpawnerFactory.Execute())
375 Вызывает OutSpawners.Sort([](TSharedRef<IMovieSceneObjectSpawner> LHS, TSharedRef<IMovieSceneObjectSpawner> RHS) { return (LHS->IsEditor() > RHS->IsEditor()) || ( (LHS->IsEditor() == RHS->IsEditor()) && (LHS->GetSpawnerPriority() > RHS->GetSpawnerPriority())); })
```

<a id="sym-1456102"></a>

## FLevelSequenceModule::GenerateObjectSpawners::__anonf5b5c7ea0302

Source/Runtime/LevelSequence/Private/LevelSequenceModule.cpp, строка 376 · function

```
FLevelSequenceModule::GenerateObjectSpawners::__anonf5b5c7ea0302(TSharedRef<IMovieSceneObjectSpawner> LHS, TSharedRef<IMovieSceneObjectSpawner> RHS)
```

Лямбда AST · строки 376–378

```
375 Захват лямбды — []
377 Возвращает (LHS->IsEditor() > RHS->IsEditor()) || ( (LHS->IsEditor() == RHS->IsEditor()) && (LHS->GetSpawnerPriority() > RHS->GetSpawnerPriority()))
```

<a id="sym-1456103"></a>

## IMPLEMENT_MODULE

Source/Runtime/LevelSequence/Private/LevelSequenceModule.cpp, строка 381 · prototype

```
IMPLEMENT_MODULE(FLevelSequenceModule,LevelSequence)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1456104"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/LevelSequence/Private/LevelSequenceModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLevelSequence,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1456105"></a>

## FLevelSequenceModule::StartupModule

Source/Runtime/LevelSequence/Private/LevelSequenceModule.h, строка 20 · prototype

```
void FLevelSequenceModule::StartupModule()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456086)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-1456106"></a>

## FLevelSequenceModule::ShutdownModule

Source/Runtime/LevelSequence/Private/LevelSequenceModule.h, строка 21 · prototype

```
void FLevelSequenceModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456087)

<a id="sym-1456107"></a>

## FLevelSequenceModule::RegisterObjectSpawner

Source/Runtime/LevelSequence/Private/LevelSequenceModule.h, строка 24 · prototype

```
FDelegateHandle FLevelSequenceModule::RegisterObjectSpawner(FOnCreateMovieSceneObjectSpawner InOnCreateMovieSceneObjectSpawner)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456097)

Комментарий исходника

```
ILevelSequenceModule interface
```

<a id="sym-1456108"></a>

## FLevelSequenceModule::GenerateObjectSpawners

Source/Runtime/LevelSequence/Private/LevelSequenceModule.h, строка 25 · prototype

```
void FLevelSequenceModule::GenerateObjectSpawners(TArray<TSharedRef<IMovieSceneObjectSpawner>> & OutSpawners) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456101)

<a id="sym-1456109"></a>

## FLevelSequenceModule::UnregisterObjectSpawner

Source/Runtime/LevelSequence/Private/LevelSequenceModule.h, строка 26 · prototype

```
void FLevelSequenceModule::UnregisterObjectSpawner(FDelegateHandle InHandle)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456098)

<a id="sym-1456110"></a>

## FLevelSequenceModule::OnNewActorTrackAdded

Source/Runtime/LevelSequence/Private/LevelSequenceModule.h, строка 27 · prototype

```
FOnNewActorTrackAdded & FLevelSequenceModule::OnNewActorTrackAdded()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456100)

<a id="sym-1456111"></a>

## FLevelSequenceModule::Exec_Runtime

Source/Runtime/LevelSequence/Private/LevelSequenceModule.h, строка 31 · prototype

```
bool FLevelSequenceModule::Exec_Runtime(class UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456096)

Комментарий исходника

```
FSelfRegisteringExec interface
```

<a id="sym-1456112"></a>

## ULevelSequencePlayer::ULevelSequencePlayer

Source/Runtime/LevelSequence/Private/LevelSequencePlayer.cpp, строка 43 · function

```
ULevelSequencePlayer::ULevelSequencePlayer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 43–45

```
44 Инициализирует — : Super(ObjectInitializer)
45 Пустое тело функции.
```

<a id="sym-1456113"></a>

## ULevelSequencePlayer::CreateLevelSequencePlayer

Source/Runtime/LevelSequence/Private/LevelSequencePlayer.cpp, строка 51 · function

```
ULevelSequencePlayer * ULevelSequencePlayer::CreateLevelSequencePlayer(UObject * WorldContextObject,ULevelSequence * InLevelSequence,FMovieSceneSequencePlaybackSettings Settings,ALevelSequenceActor * & OutActor)
```

AST · строки 51–86

```
53 Если (InLevelSequence == nullptr)
55   Возвращает nullptr
58 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
59 Если (World == nullptr || World->bIsTearingDown)
61   Возвращает nullptr
64 Объявляет — FActorSpawnParameters SpawnParams;
65 Записывает в SpawnParams.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
66 Обновляет SpawnParams.ObjectFlags операцией |= с RF_Transient
67 Записывает в SpawnParams.bAllowDuringConstructionScript значение true
70 Записывает в SpawnParams.bDeferConstruction значение true
72 Объявляет — ALevelSequenceActor* Actor = World->SpawnActor<ALevelSequenceActor>(SpawnParams);
74 Записывает в Actor->PlaybackSettings значение Settings
75 Вызывает Actor->GetSequencePlayer()->SetPlaybackSettings(Settings)
77 Вызывает Actor->SetSequence(InLevelSequence)
79 Вызывает Actor->InitializePlayer()
80 Записывает в OutActor значение Actor
82 Объявляет — FTransform DefaultTransform;
83 Вызывает Actor->FinishSpawning(DefaultTransform)
85 Возвращает Actor->GetSequencePlayer()
```

<a id="sym-1456114"></a>

## ULevelSequencePlayer::Initialize

Source/Runtime/LevelSequence/Private/LevelSequencePlayer.cpp, строка 91 · function

```
void ULevelSequencePlayer::Initialize(ULevelSequence * InLevelSequence,ULevel * InLevel,const FLevelSequenceCameraSettings & InCameraSettings)
```

AST · строки 91–109

```
93 Объявляет — using namespace UE::MovieScene;
95 Записывает в World значение InLevel->OwningWorld
96 Записывает в Level значение InLevel
97 Записывает в CameraSettings значение InCameraSettings
99 Вызывает UMovieSceneSequencePlayer::Initialize(InLevelSequence)
108 Вызывает InitializeLevelSequenceRootInstance(RootTemplateInstance.GetSharedPlaybackState().ToSharedRef())
```

<a id="sym-1456115"></a>

## ULevelSequencePlayer::SetSourceActorContext

Source/Runtime/LevelSequence/Private/LevelSequencePlayer.cpp, строка 111 · function

```
void ULevelSequencePlayer::SetSourceActorContext(UWorld * InStreamingWorld,FActorContainerID InContainerID,FTopLevelAssetPath InSourceAssetPath)
```

AST · строки 111–116

```
113 Записывает в WeakStreamingWorld значение InStreamingWorld
114 Записывает в ContainerID значение InContainerID
115 Записывает в SourceAssetPath значение InSourceAssetPath
```

<a id="sym-1456116"></a>

## ULevelSequencePlayer::ResolveBoundObjects

Source/Runtime/LevelSequence/Private/LevelSequencePlayer.cpp, строка 118 · function

```
void ULevelSequencePlayer::ResolveBoundObjects(UE::UniversalObjectLocator::FResolveParams & LocatorResolveParams,const FGuid & InBindingId,FMovieSceneSequenceID SequenceID,UMovieSceneSequence & InSequence,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

AST · строки 118–163

```
120 Объявляет — using namespace UE::UniversalObjectLocator;
121 Объявляет — using namespace UE::MovieScene;
123 Объявляет — bool bAllowDefault = PlaybackClient ? PlaybackClient->RetrieveBindingOverrides(InBindingId, SequenceID, OutObjects) : true;
125 Если (bAllowDefault)
127   Если (const FMovieSceneBindingReferences* BindingReferences = InSequence.GetBindingReferences())
129     Объявляет — FMovieSceneBindingResolveParams BindingResolveParams{ &InSequence, InBindingId, SequenceID, LocatorResolveParams.Context };
130     Если (LocatorResolveParams.ParameterBuffer == nullptr)
133       Объявляет — TInlineResolveParameterBuffer<128> Buffer;
134       Записывает в LocatorResolveParams.ParameterBuffer значение &Buffer
135       Вызывает LocatorResolveParams.ParameterBuffer->AddParameter(FActorLocatorFragmentResolveParameter::ParameterType, WeakStreamingWorld.Get(), ContainerID, SourceAssetPath)
136       Вызывает BindingReferences->ResolveBinding(BindingResolveParams, LocatorResolveParams, ConstCastSharedPtr<const UE::MovieScene::FSharedPlaybackState>(const_cast<ULevelSequencePlayer*>(this)->FindSharedPlaybackState()), OutObjects)
137       Записывает в LocatorResolveParams.ParameterBuffer значение nullptr
139     Иначе
141       Вызывает LocatorResolveParams.ParameterBuffer->AddParameter(FActorLocatorFragmentResolveParameter::ParameterType, WeakStreamingWorld.Get(), ContainerID, SourceAssetPath)
142       Вызывает BindingReferences->ResolveBinding(BindingResolveParams, LocatorResolveParams, ConstCastSharedPtr<const UE::MovieScene::FSharedPlaybackState>(const_cast<ULevelSequencePlayer*>(this)->FindSharedPlaybackState()), OutObjects)
145   Иначе
147     Если (LocatorResolveParams.ParameterBuffer == nullptr)
150       Объявляет — TInlineResolveParameterBuffer<128> Buffer;
151       Записывает в LocatorResolveParams.ParameterBuffer значение &Buffer
152       Вызывает LocatorResolveParams.ParameterBuffer->AddParameter(FActorLocatorFragmentResolveParameter::ParameterType, WeakStreamingWorld.Get(), ContainerID, SourceAssetPath)
153       Вызывает InSequence.LocateBoundObjects(InBindingId, LocatorResolveParams, GetSharedPlaybackState(), OutObjects)
154       Записывает в LocatorResolveParams.ParameterBuffer значение nullptr
156     Иначе
158       Вызывает LocatorResolveParams.ParameterBuffer->AddParameter(FActorLocatorFragmentResolveParameter::ParameterType, WeakStreamingWorld.Get(), ContainerID, SourceAssetPath)
159       Вызывает InSequence.LocateBoundObjects(InBindingId, LocatorResolveParams, GetSharedPlaybackState(), OutObjects)
```

<a id="sym-1456117"></a>

## ULevelSequencePlayer::CanPlay

Source/Runtime/LevelSequence/Private/LevelSequencePlayer.cpp, строка 165 · function

```
bool ULevelSequencePlayer::CanPlay() const
```

Возвращает результат World.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает World.IsValid()
```

<a id="sym-1456118"></a>

## ULevelSequencePlayer::OnStartedPlaying

Source/Runtime/LevelSequence/Private/LevelSequencePlayer.cpp, строка 170 · function

```
void ULevelSequencePlayer::OnStartedPlaying()
```

Передаёт управление EnableCinematicMode с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 170–173

```
172 Вызывает EnableCinematicMode(true)
```

<a id="sym-1456119"></a>

## ULevelSequencePlayer::OnStopped

Source/Runtime/LevelSequence/Private/LevelSequencePlayer.cpp, строка 175 · function

```
void ULevelSequencePlayer::OnStopped()
```

Передаёт управление EnableCinematicMode с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 175–178

```
177 Вызывает EnableCinematicMode(false)
```

<a id="sym-1456120"></a>

## ULevelSequencePlayer::UpdateMovieSceneInstance

Source/Runtime/LevelSequence/Private/LevelSequencePlayer.cpp, строка 180 · function

```
void ULevelSequencePlayer::UpdateMovieSceneInstance(FMovieSceneEvaluationRange InRange,EMovieScenePlayerStatus::Type PlayerStatus,const FMovieSceneUpdateArgs & Args)
```

AST · строки 180–195

```
182 Вызывает UMovieSceneSequencePlayer::UpdateMovieSceneInstance(InRange, PlayerStatus, Args)
185 Объявляет — FLevelSequencePlayerSnapshot NewSnapshot;
186 Вызывает TakeFrameSnapshot(NewSnapshot)
188 Если (!PreviousSnapshot.IsSet() || PreviousSnapshot.GetValue().CurrentShotName != NewSnapshot.CurrentShotName)
190   Вызывает CSV_EVENT_GLOBAL(TEXT("%s"), *NewSnapshot.CurrentShotName)
194 Записывает в PreviousSnapshot значение NewSnapshot
```

<a id="sym-1456121"></a>

## ULevelSequencePlayer::ShouldUpdateCameraCut

Source/Runtime/LevelSequence/Private/LevelSequencePlayer.cpp, строка 200 · function

```
bool ULevelSequencePlayer::ShouldUpdateCameraCut()
```

Возвращает результат применения оператора ! к PlaybackSettings.bDisableCameraCuts.

AST · строки 200–203

```
202 Возвращает !PlaybackSettings.bDisableCameraCuts
```

<a id="sym-1456122"></a>

## ULevelSequencePlayer::GetCameraBlendPlayRate

Source/Runtime/LevelSequence/Private/LevelSequencePlayer.cpp, строка 205 · function

```
float ULevelSequencePlayer::GetCameraBlendPlayRate()
```

AST · строки 205–208

```
207 Возвращает PlaybackSettings.PlayRate
```

<a id="sym-1456123"></a>

## ULevelSequencePlayer::GetAspectRatioAxisConstraintOverride

Source/Runtime/LevelSequence/Private/LevelSequencePlayer.cpp, строка 210 · function

```
TOptional<EAspectRatioAxisConstraint> ULevelSequencePlayer::GetAspectRatioAxisConstraintOverride()
```

AST · строки 210–215

```
212 Возвращает CameraSettings.bOverrideAspectRatioAxisConstraint ? TOptional<EAspectRatioAxisConstraint>(CameraSettings.AspectRatioAxisConstraint) : TOptional<EAspectRatioAxisConstraint>()
```

<a id="sym-1456124"></a>

## ULevelSequencePlayer::OnCameraCutUpdated

Source/Runtime/LevelSequence/Private/LevelSequencePlayer.cpp, строка 217 · function

```
void ULevelSequencePlayer::OnCameraCutUpdated(const UE::MovieScene::FOnCameraCutUpdatedParams & Params)
```

AST · строки 217–225

```
219 Записывает в CachedCameraComponent значение Params.ViewTargetCamera
221 Если (OnCameraCut.IsBound())
223   Вызывает OnCameraCut.Broadcast(Params.ViewTargetCamera)
```

<a id="sym-1456125"></a>

## ULevelSequencePlayer::GetPlaybackContext

Source/Runtime/LevelSequence/Private/LevelSequencePlayer.cpp, строка 230 · function

```
UObject * ULevelSequencePlayer::GetPlaybackContext() const
```

AST · строки 230–237

```
232 Если (ALevelSequenceActor* LevelSequenceActor = GetTypedOuter<ALevelSequenceActor>())
234   Возвращает LevelSequenceActor
236 Возвращает World.Get()
```

<a id="sym-1456126"></a>

## ULevelSequencePlayer::GetEventContexts

Source/Runtime/LevelSequence/Private/LevelSequencePlayer.cpp, строка 239 · function

```
TArray<UObject * > ULevelSequencePlayer::GetEventContexts() const
```

AST · строки 239–248

```
241 Объявляет — TArray<UObject*> EventContexts;
242 Если (World.IsValid())
244   Вызывает GetEventContexts(*World, EventContexts)
247 Возвращает EventContexts
```

<a id="sym-1456127"></a>

## ULevelSequencePlayer::GetEventContexts

Source/Runtime/LevelSequence/Private/LevelSequencePlayer.cpp, строка 250 · function

```
void ULevelSequencePlayer::GetEventContexts(UWorld & InWorld,TArray<UObject * > & OutContexts)
```

AST · строки 250–264

```
252 Если (InWorld.GetLevelScriptActor())
254   Вызывает OutContexts.Add(InWorld.GetLevelScriptActor())
257 Перебор — for (ULevelStreaming* StreamingLevel : InWorld.GetStreamingLevels())
259   Если (StreamingLevel && StreamingLevel->GetLevelScriptActor())
261     Вызывает OutContexts.Add(StreamingLevel->GetLevelScriptActor())
```

<a id="sym-1456128"></a>

## ULevelSequencePlayer::InitializeRootInstance

Source/Runtime/LevelSequence/Private/LevelSequencePlayer.cpp, строка 266 · function

```
void ULevelSequencePlayer::InitializeRootInstance(TSharedRef<UE::MovieScene::FSharedPlaybackState> NewSharedPlaybackState)
```

AST · строки 266–275

```
268 Объявляет — using namespace UE::MovieScene;
270 Записывает в SpawnRegister значение MakeShareable(new FLevelSequenceSpawnRegister)
272 Вызывает Super::InitializeRootInstance(NewSharedPlaybackState)
274 Вызывает InitializeLevelSequenceRootInstance(NewSharedPlaybackState)
```

<a id="sym-1456129"></a>

## ULevelSequencePlayer::InitializeLevelSequenceRootInstance

Source/Runtime/LevelSequence/Private/LevelSequencePlayer.cpp, строка 277 · function

```
void ULevelSequencePlayer::InitializeLevelSequenceRootInstance(TSharedRef<UE::MovieScene::FSharedPlaybackState> NewSharedPlaybackState)
```

AST · строки 277–282

```
279 Вызывает NewSharedPlaybackState->SetOrAddCapabilityRaw<FMovieSceneSpawnRegister>(SpawnRegister.Get())
280 Вызывает NewSharedPlaybackState->SetOrAddCapabilityRaw<FCameraCutPlaybackCapability>((FCameraCutPlaybackCapability*)this)
281 Вызывает NewSharedPlaybackState->SetOrAddCapability<UE::MovieScene::FMovieSceneAudioRecordingCapability>()
```

<a id="sym-1456130"></a>

## ULevelSequencePlayer::TakeFrameSnapshot

Source/Runtime/LevelSequence/Private/LevelSequencePlayer.cpp, строка 284 · function

```
void ULevelSequencePlayer::TakeFrameSnapshot(FLevelSequencePlayerSnapshot & OutSnapshot) const
```

AST · строки 284–379

```
286 Если (!ensure(Sequence))
288   Завершает вызов без значения
292 Объявляет — const FFrameTime StartTimeWithoutWarmupFrames = SnapshotOffsetTime.IsSet() ? StartTime + SnapshotOffsetTime.GetValue() : StartTime;
293 Объявляет — const FFrameTime CurrentPlayTime = PlayPosition.GetCurrentPosition();
295 Объявляет — const FFrameTime CurrentSequenceTime = ConvertFrameTime(CurrentPlayTime, PlayPosition.GetInputRate(), PlayPosition.GetOutputRate());
297 Записывает в OutSnapshot.RootTime значение FQualifiedFrameTime(CurrentPlayTime, PlayPosition.GetInputRate())
298 Записывает в OutSnapshot.RootName значение Sequence->GetName()
300 Записывает в OutSnapshot.CurrentShotName значение OutSnapshot.RootName
301 Записывает в OutSnapshot.CurrentShotLocalTime значение FQualifiedFrameTime(CurrentPlayTime, PlayPosition.GetInputRate())
302 Записывает в OutSnapshot.CameraComponent значение CachedCameraComponent.IsValid() ? CachedCameraComponent.Get() : nullptr
303 Записывает в OutSnapshot.ShotID значение MovieSceneSequenceID::Invalid
305 Записывает в OutSnapshot.ActiveShot значение Cast<ULevelSequence>(Sequence)
307 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
309 Ветка препроцессора — #if WITH_EDITORONLY_DATA
310   Записывает в OutSnapshot.SourceTimecode значение MovieScene->GetEarliestTimecodeSource().Timecode.ToString()
313 Объявляет — UMovieSceneCinematicShotTrack* ShotTrack = MovieScene->FindTrack<UMovieSceneCinematicShotTrack>();
314 Если (ShotTrack)
316   Объявляет — UMovieSceneCinematicShotSection* ActiveShot = nullptr;
317   Перебор — for (UMovieSceneSection* Section : ShotTrack->GetAllSections())
319     Если (!ensure(Section))
321       Переходит к следующей итерации — continue;
325     Объявляет — bool bThisShotIsActive = Section->IsActive();
327     Объявляет — TRange<FFrameNumber> SectionRange = Section->GetRange();
328     Записывает в bThisShotIsActive значение bThisShotIsActive && SectionRange.Contains(CurrentSequenceTime.FrameNumber)
330     Если (bThisShotIsActive && ActiveShot)
332       Если (Section->GetRowIndex() < ActiveShot->GetRowIndex())
334         Записывает в bThisShotIsActive значение true
336       Иначе
336         Если (Section->GetRowIndex() == ActiveShot->GetRowIndex())
339           Записывает в bThisShotIsActive значение TRangeBound<FFrameNumber>::MaxLower(SectionRange.GetLowerBound(), ActiveShot->GetRange().GetLowerBound()) == SectionRange.GetLowerBound()
341         Иначе
343           Записывает в bThisShotIsActive значение false
347     Если (bThisShotIsActive)
349       Записывает в ActiveShot значение Cast<UMovieSceneCinematicShotSection>(Section)
353   Если (ActiveShot)
356     Объявляет — FMovieSceneSequenceTransform OuterToInnerTransform = ActiveShot->OuterToInnerTransform();
357     Объявляет — UMovieSceneSequence* InnerSequence = ActiveShot->GetSequence();
358     Объявляет — FFrameRate InnerTickResoloution = InnerSequence ? InnerSequence->GetMovieScene()->GetTickResolution() : PlayPosition.GetOutputRate();
359     Объявляет — FFrameRate InnerFrameRate = InnerSequence ? InnerSequence->GetMovieScene()->GetDisplayRate() : PlayPosition.GetInputRate();
360     Объявляет — FFrameTime InnerDisplayTime = ConvertFrameTime(CurrentSequenceTime * OuterToInnerTransform, InnerTickResoloution, InnerFrameRate);
362     Записывает в OutSnapshot.CurrentShotName значение ActiveShot->GetShotDisplayName()
363     Записывает в OutSnapshot.CurrentShotLocalTime значение FQualifiedFrameTime(InnerDisplayTime, InnerFrameRate)
364     Записывает в OutSnapshot.ShotID значение ActiveShot->GetSequenceID()
365     Записывает в OutSnapshot.ActiveShot значение Cast<ULevelSequence>(ActiveShot->GetSequence())
367     Ветка препроцессора — #if WITH_EDITORONLY_DATA
368       Объявляет — FFrameNumber InnerFrameNumber = InnerFrameRate.AsFrameNumber(InnerFrameRate.AsSeconds(InnerDisplayTime));
369       Объявляет — FFrameNumber InnerStartFrameNumber = ActiveShot->TimecodeSource.Timecode.ToFrameNumber(InnerFrameRate);
370       Объявляет — FFrameNumber InnerCurrentFrameNumber = InnerStartFrameNumber + InnerFrameNumber;
371       Объявляет — FTimecode InnerCurrentTimecode = ActiveShot->TimecodeSource.Timecode.FromFrameNumber(InnerCurrentFrameNumber, InnerFrameRate, false);
373       Записывает в OutSnapshot.SourceTimecode значение InnerCurrentTimecode.ToString()
374       Ветка препроцессора — #else
375         Записывает в OutSnapshot.SourceTimecode значение FTimecode().ToString()
```

<a id="sym-1456131"></a>

## ULevelSequencePlayer::EnableCinematicMode

Source/Runtime/LevelSequence/Private/LevelSequencePlayer.cpp, строка 381 · function

```
void ULevelSequencePlayer::EnableCinematicMode(bool bEnable)
```

AST · строки 381–400

```
384 Объявляет — bool bNeedsCinematicMode = PlaybackSettings.bDisableMovementInput || PlaybackSettings.bDisableLookAtInput || PlaybackSettings.bHidePlayer || PlaybackSettings.bHideHud;
386 Если (bNeedsCinematicMode)
388   Если (World.IsValid())
390     Цикл — for (FConstPlayerControllerIterator Iterator = World->GetPlayerControllerIterator(); Iterator; ++Iterator)
392       Объявляет — APlayerController* PC = Iterator->Get();
393       Если (PC && PC->IsLocalController())
395         Вызывает PC->SetCinematicMode(bEnable, PlaybackSettings.bHidePlayer, PlaybackSettings.bHideHud, PlaybackSettings.bDisableMovementInput, PlaybackSettings.bDisableLookAtInput)
```

<a id="sym-1456132"></a>

## ULevelSequencePlayer::RewindForReplay

Source/Runtime/LevelSequence/Private/LevelSequencePlayer.cpp, строка 402 · function

```
void ULevelSequencePlayer::RewindForReplay()
```

AST · строки 402–413

```
407 Вызывает Stop()
409 Записывает в NetSyncProps.LastKnownPosition значение FFrameTime(0)
410 Записывает в NetSyncProps.LastKnownStatus значение EMovieScenePlayerStatus::Stopped
411 Записывает в NetSyncProps.LastKnownNumLoops значение 0
412 Записывает в NetSyncProps.LastKnownSerialNumber значение 0
```

<a id="sym-1456133"></a>

## ULevelSequenceProjectSettings::ULevelSequenceProjectSettings

Source/Runtime/LevelSequence/Private/LevelSequenceProjectSettings.cpp, строка 9 · function

```
ULevelSequenceProjectSettings::ULevelSequenceProjectSettings()
```

AST · строки 9–14

```
10 Инициализирует — : bDefaultLockEngineToDisplayRate(false) , DefaultDisplayRate("30fps") , DefaultTickResolution("24000fps") , DefaultClockSource(EUpdateClockSource::Tick)
14 Пустое тело функции.
```

<a id="sym-1456134"></a>

## ULevelSequenceProjectSettings::PostInitProperties

Source/Runtime/LevelSequence/Private/LevelSequenceProjectSettings.cpp, строка 17 · function

```
void ULevelSequenceProjectSettings::PostInitProperties()
```

AST · строки 17–51

```
19 Вызывает Super::PostInitProperties()
21 Ветка препроцессора — #if WITH_EDITOR
22   Если (IsTemplate())
30     Если (IConsoleVariable* ConsoleVariable = IConsoleManager::Get().FindConsoleVariable(TEXT("LevelSequence.DefaultLockEngineToDisplayRate")))
32       Вызывает ConsoleVariable->Set((int32)bDefaultLockEngineToDisplayRate, ECVF_SetByProjectSetting)
35     Если (IConsoleVariable* ConsoleVariable = IConsoleManager::Get().FindConsoleVariable(TEXT("LevelSequence.DefaultTickResolution")))
37       Вызывает ConsoleVariable->Set(*DefaultTickResolution, ECVF_SetByProjectSetting)
40     Если (IConsoleVariable* ConsoleVariable = IConsoleManager::Get().FindConsoleVariable(TEXT("LevelSequence.DefaultDisplayRate")))
42       Вызывает ConsoleVariable->Set(*DefaultDisplayRate, ECVF_SetByProjectSetting)
45     Если (IConsoleVariable* ConsoleVariable = IConsoleManager::Get().FindConsoleVariable(TEXT("LevelSequence.DefaultClockSource")))
47       Вызывает ConsoleVariable->Set((int32)DefaultClockSource, ECVF_SetByProjectSetting)
```

<a id="sym-1456135"></a>

## ULevelSequenceProjectSettings::PostEditChangeProperty

Source/Runtime/LevelSequence/Private/LevelSequenceProjectSettings.cpp, строка 55 · function

```
void ULevelSequenceProjectSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 55–63

```
57 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
59 Если (PropertyChangedEvent.Property)
61   Вызывает ExportValuesToConsoleVariables(PropertyChangedEvent.Property)
```

<a id="sym-1456136"></a>

## UE::Sequencer::TakesMetaDataDetail::FindMetaData

Source/Runtime/LevelSequence/Private/LevelSequenceShotMetaDataLibrary.cpp, строка 12 · function

```
UMovieSceneShotMetaData * UE::Sequencer::TakesMetaDataDetail::FindMetaData(const ULevelSequence * InLevelSequence)
```

AST · строки 12–20

```
14 Ветка препроцессора — #if WITH_EDITOR
15   Возвращает InLevelSequence ? InLevelSequence->FindMetaData<UMovieSceneShotMetaData>() : nullptr
16   Ветка препроцессора — #else
18     Возвращает nullptr
```

<a id="sym-1456137"></a>

## UE::Sequencer::TakesMetaDataDetail::FindOrAddMetaData

Source/Runtime/LevelSequence/Private/LevelSequenceShotMetaDataLibrary.cpp, строка 21 · function

```
UMovieSceneShotMetaData * UE::Sequencer::TakesMetaDataDetail::FindOrAddMetaData(ULevelSequence * InLevelSequence)
```

AST · строки 21–29

```
23 Ветка препроцессора — #if WITH_EDITOR
24   Возвращает InLevelSequence ? InLevelSequence->FindOrAddMetaData<UMovieSceneShotMetaData>() : nullptr
25   Ветка препроцессора — #else
27     Возвращает nullptr
```

<a id="sym-1456138"></a>

## ULevelSequenceShotMetaDataLibrary::GetIsNoGood

Source/Runtime/LevelSequence/Private/LevelSequenceShotMetaDataLibrary.cpp, строка 32 · function

```
bool ULevelSequenceShotMetaDataLibrary::GetIsNoGood(const ULevelSequence * InLevelSequence,bool & bOutNoGood)
```

AST · строки 32–42

```
34 Объявляет — UMovieSceneShotMetaData* MetaData = UE::Sequencer::TakesMetaDataDetail::FindMetaData(InLevelSequence);
35 Если (!MetaData || !MetaData->GetIsNoGood().IsSet())
37   Возвращает false
40 Записывает в bOutNoGood значение *MetaData->GetIsNoGood()
41 Возвращает true
```

<a id="sym-1456139"></a>

## ULevelSequenceShotMetaDataLibrary::GetIsFlagged

Source/Runtime/LevelSequence/Private/LevelSequenceShotMetaDataLibrary.cpp, строка 44 · function

```
bool ULevelSequenceShotMetaDataLibrary::GetIsFlagged(const ULevelSequence * InLevelSequence,bool & bOutIsFlagged)
```

AST · строки 44–54

```
46 Объявляет — UMovieSceneShotMetaData* MetaData = UE::Sequencer::TakesMetaDataDetail::FindMetaData(InLevelSequence);
47 Если (!MetaData || !MetaData->GetIsFlagged().IsSet())
49   Возвращает false
52 Записывает в bOutIsFlagged значение *MetaData->GetIsFlagged()
53 Возвращает true
```

<a id="sym-1456140"></a>

## ULevelSequenceShotMetaDataLibrary::GetIsRecorded

Source/Runtime/LevelSequence/Private/LevelSequenceShotMetaDataLibrary.cpp, строка 56 · function

```
bool ULevelSequenceShotMetaDataLibrary::GetIsRecorded(const ULevelSequence * InLevelSequence,bool & bOutIsRecorded)
```

AST · строки 56–66

```
58 Объявляет — const UMovieSceneShotMetaData* MetaData = UE::Sequencer::TakesMetaDataDetail::FindMetaData(InLevelSequence);
59 Если (!MetaData || !MetaData->GetIsRecorded().IsSet())
61   Возвращает false
64 Записывает в bOutIsRecorded значение *MetaData->GetIsRecorded()
65 Возвращает true
```

<a id="sym-1456141"></a>

## ULevelSequenceShotMetaDataLibrary::GetIsSubSequence

Source/Runtime/LevelSequence/Private/LevelSequenceShotMetaDataLibrary.cpp, строка 68 · function

```
bool ULevelSequenceShotMetaDataLibrary::GetIsSubSequence(const ULevelSequence * InLevelSequence,bool & bOutIsSubSequence)
```

AST · строки 68–78

```
70 Объявляет — const UMovieSceneShotMetaData* MetaData = UE::Sequencer::TakesMetaDataDetail::FindMetaData(InLevelSequence);
71 Если (!MetaData || !MetaData->GetIsSubSequence().IsSet())
73   Возвращает false
76 Записывает в bOutIsSubSequence значение *MetaData->GetIsSubSequence()
77 Возвращает true
```

<a id="sym-1456142"></a>

## ULevelSequenceShotMetaDataLibrary::GetFavoriteRating

Source/Runtime/LevelSequence/Private/LevelSequenceShotMetaDataLibrary.cpp, строка 80 · function

```
bool ULevelSequenceShotMetaDataLibrary::GetFavoriteRating(const ULevelSequence * InLevelSequence,int32 & OutFavoriteRating)
```

AST · строки 80–90

```
82 Объявляет — UMovieSceneShotMetaData* MetaData = UE::Sequencer::TakesMetaDataDetail::FindMetaData(InLevelSequence);
83 Если (!MetaData || !MetaData->GetFavoriteRating().IsSet())
85   Возвращает false
88 Записывает в OutFavoriteRating значение *MetaData->GetFavoriteRating()
89 Возвращает true
```

<a id="sym-1456143"></a>

## ULevelSequenceShotMetaDataLibrary::HasIsNoGood

Source/Runtime/LevelSequence/Private/LevelSequenceShotMetaDataLibrary.cpp, строка 92 · function

```
bool ULevelSequenceShotMetaDataLibrary::HasIsNoGood(const ULevelSequence * InLevelSequence)
```

AST · строки 92–96

```
94 Объявляет — bool Dummy = false;
95 Возвращает GetIsNoGood(InLevelSequence, Dummy)
```

<a id="sym-1456144"></a>

## ULevelSequenceShotMetaDataLibrary::HasIsFlagged

Source/Runtime/LevelSequence/Private/LevelSequenceShotMetaDataLibrary.cpp, строка 98 · function

```
bool ULevelSequenceShotMetaDataLibrary::HasIsFlagged(const ULevelSequence * InLevelSequence)
```

AST · строки 98–102

```
100 Объявляет — bool Dummy = false;
101 Возвращает GetIsFlagged(InLevelSequence, Dummy)
```

<a id="sym-1456145"></a>

## ULevelSequenceShotMetaDataLibrary::HasIsRecorded

Source/Runtime/LevelSequence/Private/LevelSequenceShotMetaDataLibrary.cpp, строка 104 · function

```
bool ULevelSequenceShotMetaDataLibrary::HasIsRecorded(const ULevelSequence * InLevelSequence)
```

AST · строки 104–108

```
106 Объявляет — bool Dummy = false;
107 Возвращает GetIsRecorded(InLevelSequence, Dummy)
```

<a id="sym-1456146"></a>

## ULevelSequenceShotMetaDataLibrary::HasIsSubSequence

Source/Runtime/LevelSequence/Private/LevelSequenceShotMetaDataLibrary.cpp, строка 110 · function

```
bool ULevelSequenceShotMetaDataLibrary::HasIsSubSequence(const ULevelSequence * InLevelSequence)
```

AST · строки 110–114

```
112 Объявляет — bool Dummy = false;
113 Возвращает GetIsSubSequence(InLevelSequence, Dummy)
```

<a id="sym-1456147"></a>

## ULevelSequenceShotMetaDataLibrary::HasFavoriteRating

Source/Runtime/LevelSequence/Private/LevelSequenceShotMetaDataLibrary.cpp, строка 116 · function

```
bool ULevelSequenceShotMetaDataLibrary::HasFavoriteRating(const ULevelSequence * InLevelSequence)
```

AST · строки 116–120

```
118 Объявляет — int32 Dummy = 0;
119 Возвращает GetFavoriteRating(InLevelSequence, Dummy)
```

<a id="sym-1456148"></a>

## ULevelSequenceShotMetaDataLibrary::SetIsNoGood

Source/Runtime/LevelSequence/Private/LevelSequenceShotMetaDataLibrary.cpp, строка 122 · function

```
void ULevelSequenceShotMetaDataLibrary::SetIsNoGood(ULevelSequence * InLevelSequence,bool bInIsNoGood)
```

AST · строки 122–128

```
124 Если (UMovieSceneShotMetaData* MetaData = UE::Sequencer::TakesMetaDataDetail::FindOrAddMetaData(InLevelSequence))
126   Вызывает MetaData->SetIsNoGood(bInIsNoGood)
```

<a id="sym-1456149"></a>

## ULevelSequenceShotMetaDataLibrary::SetIsFlagged

Source/Runtime/LevelSequence/Private/LevelSequenceShotMetaDataLibrary.cpp, строка 130 · function

```
void ULevelSequenceShotMetaDataLibrary::SetIsFlagged(ULevelSequence * InLevelSequence,bool bInIsFlagged)
```

AST · строки 130–136

```
132 Если (UMovieSceneShotMetaData* MetaData = UE::Sequencer::TakesMetaDataDetail::FindOrAddMetaData(InLevelSequence))
134   Вызывает MetaData->SetIsFlagged(bInIsFlagged)
```

<a id="sym-1456150"></a>

## ULevelSequenceShotMetaDataLibrary::SetIsRecorded

Source/Runtime/LevelSequence/Private/LevelSequenceShotMetaDataLibrary.cpp, строка 138 · function

```
void ULevelSequenceShotMetaDataLibrary::SetIsRecorded(ULevelSequence * InLevelSequence,bool bInIsRecorded)
```

AST · строки 138–144

```
140 Если (UMovieSceneShotMetaData* MetaData = UE::Sequencer::TakesMetaDataDetail::FindOrAddMetaData(InLevelSequence))
142   Вызывает MetaData->SetIsRecorded(bInIsRecorded)
```

<a id="sym-1456151"></a>

## ULevelSequenceShotMetaDataLibrary::SetIsSubSequence

Source/Runtime/LevelSequence/Private/LevelSequenceShotMetaDataLibrary.cpp, строка 146 · function

```
void ULevelSequenceShotMetaDataLibrary::SetIsSubSequence(ULevelSequence * InLevelSequence,bool bInIsSubSequence)
```

AST · строки 146–152

```
148 Если (UMovieSceneShotMetaData* MetaData = UE::Sequencer::TakesMetaDataDetail::FindOrAddMetaData(InLevelSequence))
150   Вызывает MetaData->SetIsSubSequence(bInIsSubSequence)
```

<a id="sym-1456152"></a>

## ULevelSequenceShotMetaDataLibrary::SetFavoriteRating

Source/Runtime/LevelSequence/Private/LevelSequenceShotMetaDataLibrary.cpp, строка 154 · function

```
void ULevelSequenceShotMetaDataLibrary::SetFavoriteRating(ULevelSequence * InLevelSequence,int32 InFavoriteRating)
```

AST · строки 154–160

```
156 Если (UMovieSceneShotMetaData* MetaData = UE::Sequencer::TakesMetaDataDetail::FindOrAddMetaData(InLevelSequence))
158   Вызывает MetaData->SetFavoriteRating(InFavoriteRating)
```

<a id="sym-1456153"></a>

## ULevelSequenceShotMetaDataLibrary::ClearIsNoGood

Source/Runtime/LevelSequence/Private/LevelSequenceShotMetaDataLibrary.cpp, строка 162 · function

```
void ULevelSequenceShotMetaDataLibrary::ClearIsNoGood(ULevelSequence * InLevelSequence)
```

AST · строки 162–168

```
164 Если (UMovieSceneShotMetaData* MetaData = UE::Sequencer::TakesMetaDataDetail::FindOrAddMetaData(InLevelSequence))
166   Вызывает MetaData->ClearIsNoGood()
```

<a id="sym-1456154"></a>

## ULevelSequenceShotMetaDataLibrary::ClearIsFlagged

Source/Runtime/LevelSequence/Private/LevelSequenceShotMetaDataLibrary.cpp, строка 170 · function

```
void ULevelSequenceShotMetaDataLibrary::ClearIsFlagged(ULevelSequence * InLevelSequence)
```

AST · строки 170–176

```
172 Если (UMovieSceneShotMetaData* MetaData = UE::Sequencer::TakesMetaDataDetail::FindOrAddMetaData(InLevelSequence))
174   Вызывает MetaData->ClearIsFlagged()
```

<a id="sym-1456155"></a>

## ULevelSequenceShotMetaDataLibrary::ClearIsRecorded

Source/Runtime/LevelSequence/Private/LevelSequenceShotMetaDataLibrary.cpp, строка 178 · function

```
void ULevelSequenceShotMetaDataLibrary::ClearIsRecorded(ULevelSequence * InLevelSequence)
```

AST · строки 178–184

```
180 Если (UMovieSceneShotMetaData* MetaData = UE::Sequencer::TakesMetaDataDetail::FindOrAddMetaData(InLevelSequence))
182   Вызывает MetaData->ClearIsRecorded()
```

<a id="sym-1456156"></a>

## ULevelSequenceShotMetaDataLibrary::ClearIsSubSequence

Source/Runtime/LevelSequence/Private/LevelSequenceShotMetaDataLibrary.cpp, строка 186 · function

```
void ULevelSequenceShotMetaDataLibrary::ClearIsSubSequence(ULevelSequence * InLevelSequence)
```

AST · строки 186–192

```
188 Если (UMovieSceneShotMetaData* MetaData = UE::Sequencer::TakesMetaDataDetail::FindOrAddMetaData(InLevelSequence))
190   Вызывает MetaData->ClearIsSubSequence()
```

<a id="sym-1456157"></a>

## ULevelSequenceShotMetaDataLibrary::ClearFavoriteRating

Source/Runtime/LevelSequence/Private/LevelSequenceShotMetaDataLibrary.cpp, строка 194 · function

```
void ULevelSequenceShotMetaDataLibrary::ClearFavoriteRating(ULevelSequence * InLevelSequence)
```

AST · строки 194–200

```
196 Если (UMovieSceneShotMetaData* MetaData = UE::Sequencer::TakesMetaDataDetail::FindOrAddMetaData(InLevelSequence))
198   Вызывает MetaData->ClearFavoriteRating()
```

<a id="sym-1456158"></a>

## ULevelSequenceShotMetaDataLibrary::GetIsNoGoodAssetTag

Source/Runtime/LevelSequence/Private/LevelSequenceShotMetaDataLibrary.cpp, строка 202 · function

```
FName ULevelSequenceShotMetaDataLibrary::GetIsNoGoodAssetTag()
```

AST · строки 202–205

```
204 Возвращает UMovieSceneShotMetaData::AssetRegistryTag_bIsNoGood
```

<a id="sym-1456159"></a>

## ULevelSequenceShotMetaDataLibrary::GetIsFlaggedAssetTag

Source/Runtime/LevelSequence/Private/LevelSequenceShotMetaDataLibrary.cpp, строка 207 · function

```
FName ULevelSequenceShotMetaDataLibrary::GetIsFlaggedAssetTag()
```

AST · строки 207–210

```
209 Возвращает UMovieSceneShotMetaData::AssetRegistryTag_bIsFlagged
```

<a id="sym-1456160"></a>

## ULevelSequenceShotMetaDataLibrary::GetIsRecordedAssetTag

Source/Runtime/LevelSequence/Private/LevelSequenceShotMetaDataLibrary.cpp, строка 212 · function

```
FName ULevelSequenceShotMetaDataLibrary::GetIsRecordedAssetTag()
```

AST · строки 212–215

```
214 Возвращает UMovieSceneShotMetaData::AssetRegistryTag_bIsRecorded
```

<a id="sym-1456161"></a>

## ULevelSequenceShotMetaDataLibrary::GetIsSubSequenceAssetTag

Source/Runtime/LevelSequence/Private/LevelSequenceShotMetaDataLibrary.cpp, строка 217 · function

```
FName ULevelSequenceShotMetaDataLibrary::GetIsSubSequenceAssetTag()
```

AST · строки 217–220

```
219 Возвращает UMovieSceneShotMetaData::AssetRegistryTag_bIsSubSequence
```

<a id="sym-1456162"></a>

## ULevelSequenceShotMetaDataLibrary::GetFavoriteRatingAssetTag

Source/Runtime/LevelSequence/Private/LevelSequenceShotMetaDataLibrary.cpp, строка 222 · function

```
FName ULevelSequenceShotMetaDataLibrary::GetFavoriteRatingAssetTag()
```

AST · строки 222–225

```
224 Возвращает UMovieSceneShotMetaData::AssetRegistryTag_FavoriteRating
```

<a id="sym-1456163"></a>

## ULevelSequenceShotMetaDataLibrary::GetIsNoGoodByAssetData

Source/Runtime/LevelSequence/Private/LevelSequenceShotMetaDataLibrary.cpp, строка 227 · function

```
bool ULevelSequenceShotMetaDataLibrary::GetIsNoGoodByAssetData(const FAssetData & InAssetData,bool & bOutNoGood)
```

Возвращает результат UMovieSceneShotMetaData::GetIsNoGoodByAssetData с аргументами InAssetData, bOutNoGood. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–230

```
229 Возвращает UMovieSceneShotMetaData::GetIsNoGoodByAssetData(InAssetData, bOutNoGood)
```

<a id="sym-1456164"></a>

## ULevelSequenceShotMetaDataLibrary::GetIsFlaggedByAssetData

Source/Runtime/LevelSequence/Private/LevelSequenceShotMetaDataLibrary.cpp, строка 232 · function

```
bool ULevelSequenceShotMetaDataLibrary::GetIsFlaggedByAssetData(const FAssetData & InAssetData,bool & bOutIsFlagged)
```

Возвращает результат UMovieSceneShotMetaData::GetIsFlaggedByAssetData с аргументами InAssetData, bOutIsFlagged. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает UMovieSceneShotMetaData::GetIsFlaggedByAssetData(InAssetData, bOutIsFlagged)
```

<a id="sym-1456165"></a>

## ULevelSequenceShotMetaDataLibrary::GetIsRecordedByAssetData

Source/Runtime/LevelSequence/Private/LevelSequenceShotMetaDataLibrary.cpp, строка 237 · function

```
bool ULevelSequenceShotMetaDataLibrary::GetIsRecordedByAssetData(const FAssetData & InAssetData,bool & bOutIsRecorded)
```

Возвращает результат UMovieSceneShotMetaData::GetIsRecordedByAssetData с аргументами InAssetData, bOutIsRecorded. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает UMovieSceneShotMetaData::GetIsRecordedByAssetData(InAssetData, bOutIsRecorded)
```

<a id="sym-1456166"></a>

## ULevelSequenceShotMetaDataLibrary::GetIsSubSequenceByAssetData

Source/Runtime/LevelSequence/Private/LevelSequenceShotMetaDataLibrary.cpp, строка 242 · function

```
bool ULevelSequenceShotMetaDataLibrary::GetIsSubSequenceByAssetData(const FAssetData & InAssetData,bool & bOutIsSubSequence)
```

Возвращает результат UMovieSceneShotMetaData::GetIsSubSequenceByAssetData с аргументами InAssetData, bOutIsSubSequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает UMovieSceneShotMetaData::GetIsSubSequenceByAssetData(InAssetData, bOutIsSubSequence)
```

<a id="sym-1456167"></a>

## ULevelSequenceShotMetaDataLibrary::GetFavoriteRatingByAssetData

Source/Runtime/LevelSequence/Private/LevelSequenceShotMetaDataLibrary.cpp, строка 247 · function

```
bool ULevelSequenceShotMetaDataLibrary::GetFavoriteRatingByAssetData(const FAssetData & InAssetData,int32 & OutFavoriteRating)
```

Возвращает результат UMovieSceneShotMetaData::GetFavoriteRatingByAssetData с аргументами InAssetData, OutFavoriteRating. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–250

```
249 Возвращает UMovieSceneShotMetaData::GetFavoriteRatingByAssetData(InAssetData, OutFavoriteRating)
```

<a id="sym-1456168"></a>

## ULevelSequenceShotMetaDataLibrary::HasIsNoGoodByAssetData

Source/Runtime/LevelSequence/Private/LevelSequenceShotMetaDataLibrary.cpp, строка 252 · function

```
bool ULevelSequenceShotMetaDataLibrary::HasIsNoGoodByAssetData(const FAssetData & InAssetData)
```

AST · строки 252–256

```
254 Объявляет — bool bDummy = false;
255 Возвращает GetIsNoGoodByAssetData(InAssetData, bDummy)
```

<a id="sym-1456169"></a>

## ULevelSequenceShotMetaDataLibrary::HasIsFlaggedByAssetData

Source/Runtime/LevelSequence/Private/LevelSequenceShotMetaDataLibrary.cpp, строка 258 · function

```
bool ULevelSequenceShotMetaDataLibrary::HasIsFlaggedByAssetData(const FAssetData & InAssetData)
```

AST · строки 258–262

```
260 Объявляет — bool bDummy = false;
261 Возвращает GetIsFlaggedByAssetData(InAssetData, bDummy)
```

<a id="sym-1456170"></a>

## ULevelSequenceShotMetaDataLibrary::HasIsRecordedByAssetData

Source/Runtime/LevelSequence/Private/LevelSequenceShotMetaDataLibrary.cpp, строка 264 · function

```
bool ULevelSequenceShotMetaDataLibrary::HasIsRecordedByAssetData(const FAssetData & InAssetData)
```

AST · строки 264–268

```
266 Объявляет — bool bDummy = false;
267 Возвращает GetIsRecordedByAssetData(InAssetData, bDummy)
```

<a id="sym-1456171"></a>

## ULevelSequenceShotMetaDataLibrary::HasIsSubSequenceByAssetData

Source/Runtime/LevelSequence/Private/LevelSequenceShotMetaDataLibrary.cpp, строка 270 · function

```
bool ULevelSequenceShotMetaDataLibrary::HasIsSubSequenceByAssetData(const FAssetData & InAssetData)
```

AST · строки 270–274

```
272 Объявляет — bool bDummy = false;
273 Возвращает GetIsSubSequenceByAssetData(InAssetData, bDummy)
```

<a id="sym-1456172"></a>

## ULevelSequenceShotMetaDataLibrary::HasFavoriteRatingByAssetData

Source/Runtime/LevelSequence/Private/LevelSequenceShotMetaDataLibrary.cpp, строка 276 · function

```
bool ULevelSequenceShotMetaDataLibrary::HasFavoriteRatingByAssetData(const FAssetData & InAssetData)
```

AST · строки 276–280

```
278 Объявляет — int32 Dummy = 0;
279 Возвращает GetFavoriteRatingByAssetData(InAssetData, Dummy)
```

<a id="sym-1456173"></a>

## FLevelSequenceSpawnRegister::FLevelSequenceSpawnRegister

Source/Runtime/LevelSequence/Private/LevelSequenceSpawnRegister.cpp, строка 13 · function

```
FLevelSequenceSpawnRegister::FLevelSequenceSpawnRegister()
```

AST · строки 13–17

```
15 Объявляет — FLevelSequenceModule& LevelSequenceModule = FModuleManager::GetModuleChecked<FLevelSequenceModule>("LevelSequence");
16 Вызывает LevelSequenceModule.GenerateObjectSpawners(MovieSceneObjectSpawners)
```

<a id="sym-1456174"></a>

## FLevelSequenceSpawnRegister::FLevelSequenceSpawnRegister

Source/Runtime/LevelSequence/Private/LevelSequenceSpawnRegister.cpp, строка 19 · prototype

```
FLevelSequenceSpawnRegister::FLevelSequenceSpawnRegister(const FLevelSequenceSpawnRegister &)
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1456175"></a>

## FLevelSequenceSpawnRegister::~FLevelSequenceSpawnRegister

Source/Runtime/LevelSequence/Private/LevelSequenceSpawnRegister.cpp, строка 20 · prototype

```
FLevelSequenceSpawnRegister::~FLevelSequenceSpawnRegister()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1456176"></a>

## FLevelSequenceSpawnRegister::SpawnObject

Source/Runtime/LevelSequence/Private/LevelSequenceSpawnRegister.cpp, строка 22 · function

```
UObject * FLevelSequenceSpawnRegister::SpawnObject(FMovieSceneSpawnable & Spawnable,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 22–37

```
24 Перебор — for (TSharedRef<IMovieSceneObjectSpawner> MovieSceneObjectSpawner : MovieSceneObjectSpawners)
26   Если (Spawnable.GetObjectTemplate() != nullptr && Spawnable.GetObjectTemplate()->IsA(MovieSceneObjectSpawner->GetSupportedTemplateType()))
28     Объявляет — UObject* SpawnedObject = MovieSceneObjectSpawner->SpawnObject(Spawnable, TemplateID, SharedPlaybackState);
29     Если (SpawnedObject)
31       Возвращает SpawnedObject
36 Возвращает nullptr
```

<a id="sym-1456177"></a>

## FLevelSequenceSpawnRegister::DestroySpawnedObject

Source/Runtime/LevelSequence/Private/LevelSequenceSpawnRegister.cpp, строка 39 · function

```
void FLevelSequenceSpawnRegister::DestroySpawnedObject(UObject & Object,UMovieSceneSpawnableBindingBase * CustomSpawnableBinding)
```

AST · строки 39–62

```
41 Если (CustomSpawnableBinding)
43   Вызывает CustomSpawnableBinding->DestroySpawnedObject(&Object)
45 Иначе
47   Перебор — for (TSharedRef<IMovieSceneObjectSpawner> MovieSceneObjectSpawner : MovieSceneObjectSpawners)
49     Если (Object.IsA(MovieSceneObjectSpawner->GetSupportedTemplateType()))
51       Объявляет — UE::Net::FScopedIgnoreStaticActorDestruction ScopedIgnoreDestruction;
52       Вызывает MovieSceneObjectSpawner->DestroySpawnedObject(Object)
53       Завершает вызов без значения
57   Вызывает UE_LOGF( LogMovieScene, Error, "No valid object spawner found to destroy spawned object '%ls' of type '%ls'.", *Object.GetPathName(), *Object.GetClass()->GetName())
```

<a id="sym-1456178"></a>

## FLevelSequenceSpawnRegister::CanSpawnObject

Source/Runtime/LevelSequence/Private/LevelSequenceSpawnRegister.cpp, строка 66 · function

```
bool FLevelSequenceSpawnRegister::CanSpawnObject(UClass * InClass) const
```

AST · строки 66–76

```
68 Перебор — for (TSharedRef<IMovieSceneObjectSpawner> MovieSceneObjectSpawner : MovieSceneObjectSpawners)
70   Если (InClass->IsChildOf(MovieSceneObjectSpawner->GetSupportedTemplateType()))
72     Возвращает true
75 Возвращает false
```

<a id="sym-1456179"></a>

## ALevelSequenceMediaController::ALevelSequenceMediaController

Source/Runtime/LevelSequence/Private/SequenceMediaController.cpp, строка 21 · function

```
ALevelSequenceMediaController::ALevelSequenceMediaController(const FObjectInitializer & Init)
```

AST · строки 21–30

```
22 Инициализирует — : Super(Init)
24 Записывает в bReplicates значение true
25 Записывает в ServerStartTimeSeconds значение -MIN_flt
26 Записывает в SequencePositionSeconds значение 0.0
28 Записывает в MediaComponent значение Init.CreateDefaultSubobject<UMediaComponent>(this, "MediaComponent")
29 Вызывает AddOwnedComponent(MediaComponent)
```

<a id="sym-1456180"></a>

## ALevelSequenceMediaController::GetLifetimeReplicatedProps

Source/Runtime/LevelSequence/Private/SequenceMediaController.cpp, строка 32 · function

```
void ALevelSequenceMediaController::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 32–37

```
34 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
36 Вызывает DOREPLIFETIME(ALevelSequenceMediaController, ServerStartTimeSeconds)
```

<a id="sym-1456181"></a>

## ALevelSequenceMediaController::OnRep_ServerStartTimeSeconds

Source/Runtime/LevelSequence/Private/SequenceMediaController.cpp, строка 39 · function

```
void ALevelSequenceMediaController::OnRep_ServerStartTimeSeconds()
```

AST · строки 39–45

```
41 Если (ServerStartTimeSeconds != -MIN_flt)
43   Вызывает Client_Play()
```

<a id="sym-1456182"></a>

## ALevelSequenceMediaController::Play

Source/Runtime/LevelSequence/Private/SequenceMediaController.cpp, строка 47 · function

```
void ALevelSequenceMediaController::Play()
```

AST · строки 47–68

```
49 Если (HasAuthority())
51   Объявляет — UWorld* World = GetWorld();
52   Объявляет — AGameStateBase* GameState = World ? World->GetGameState() : nullptr;
54   Если (GameState)
56     Записывает в ServerStartTimeSeconds значение GameState->GetServerWorldTimeSeconds()
59   Если (GetNetMode() != NM_DedicatedServer)
61     Вызывает OnRep_ServerStartTimeSeconds()
64 Иначе
66   Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Cannot initiate playback when Sequence does not have authority (%s)"), *GetName()), ELogVerbosity::Warning)
```

<a id="sym-1456183"></a>

## ALevelSequenceMediaController::SynchronizeToServer

Source/Runtime/LevelSequence/Private/SequenceMediaController.cpp, строка 70 · function

```
void ALevelSequenceMediaController::SynchronizeToServer(float DesyncThresholdSeconds)
```

AST · строки 70–80

```
72 Если (HasAuthority())
74   Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Cannot synchronize when Sequence has authority (%s)"), *GetName()), ELogVerbosity::Warning)
76 Иначе
78   Вызывает Client_ConditionallyForceTime(DesyncThresholdSeconds)
```

<a id="sym-1456184"></a>

## ALevelSequenceMediaController::Client_Play

Source/Runtime/LevelSequence/Private/SequenceMediaController.cpp, строка 82 · function

```
void ALevelSequenceMediaController::Client_Play()
```

AST · строки 82–106

```
84 Вызывает check(ServerStartTimeSeconds != -MIN_flt)
86 Если (!Sequence)
88   Завершает вызов без значения
91 Объявляет — float CurrentServerTime = 0.f;
93 Объявляет — UWorld* World = GetWorld();
94 Объявляет — AGameStateBase* GameState = World ? World->GetGameState() : nullptr;
95 Если (GameState)
97   Записывает в CurrentServerTime значение GameState->GetServerWorldTimeSeconds() - ServerStartTimeSeconds
100 Объявляет — const float StartTimeSeconds = Sequence->GetSequencePlayer()->GetStartTime().AsSeconds() + CurrentServerTime;
102 Вызывает UE_LOGF(LogLevelSequence, Log, "Initiating playback of sequence '%ls' starting at time %fs", *Sequence->GetName(), StartTimeSeconds)
104 Вызывает Sequence->GetSequencePlayer()->SetPlaybackPosition(FMovieSceneSequencePlaybackParams(StartTimeSeconds, EUpdatePositionMethod::Jump))
105 Вызывает Sequence->GetSequencePlayer()->Play()
```

<a id="sym-1456185"></a>

## ALevelSequenceMediaController::Client_ConditionallyForceTime

Source/Runtime/LevelSequence/Private/SequenceMediaController.cpp, строка 108 · function

```
void ALevelSequenceMediaController::Client_ConditionallyForceTime(float DesyncThresholdSeconds)
```

AST · строки 108–136

```
110 Объявляет — UWorld* World = GetWorld();
111 Объявляет — AGameStateBase* GameState = World ? World->GetGameState() : nullptr;
113 Если (!GameState || !Sequence)
115   Завершает вызов без значения
118 Если (!Sequence->GetSequencePlayer()->IsPlaying())
120   Завершает вызов без значения
123 Объявляет — const double SequenceOffset = Sequence->GetSequencePlayer()->GetCurrentTime().AsSeconds() - Sequence->GetSequencePlayer()->GetStartTime().AsSeconds();
125 Объявляет — const float ExpectedServerTime = ServerStartTimeSeconds + static_cast<float>(SequenceOffset);
126 Объявляет — const float CurrentServerTime = GameState->GetServerWorldTimeSeconds();
128 Объявляет — const float Difference = FMath::Abs(CurrentServerTime - ExpectedServerTime);
129 Если (Difference > DesyncThresholdSeconds)
131   Объявляет — const double NewTimeSeconds = Sequence->GetSequencePlayer()->GetStartTime().AsSeconds() + (CurrentServerTime - ServerStartTimeSeconds);
132   Вызывает Sequence->GetSequencePlayer()->SetPlaybackPosition(FMovieSceneSequencePlaybackParams(NewTimeSeconds, EUpdatePositionMethod::Jump))
134   Вызывает UE_LOGF(LogLevelSequence, Warning, "Forcibly synchronizing sequence '%ls' to time %f to server time (it is out by %fs).", *Sequence->GetName(), NewTimeSeconds, Difference)
```

<a id="sym-1456186"></a>

## ALevelSequenceMediaController::OnStartPlaying

Source/Runtime/LevelSequence/Private/SequenceMediaController.cpp, строка 138 · function

```
void ALevelSequenceMediaController::OnStartPlaying(const FQualifiedFrameTime & InStartTime)
```

AST · строки 138–141

```
140 Записывает в SequencePositionSeconds значение InStartTime.AsSeconds()
```

<a id="sym-1456187"></a>

## ALevelSequenceMediaController::OnTick

Source/Runtime/LevelSequence/Private/SequenceMediaController.cpp, строка 143 · function

```
void ALevelSequenceMediaController::OnTick(float DeltaSeconds,float InPlayRate)
```

AST · строки 143–156

```
145 Объявляет — double StartOffset = 0.0;
147 Объявляет — UMediaPlayer* MediaPlayer = MediaComponent->GetMediaPlayer();
148 Если (MediaPlayer->GetRate() != 0.f || MediaPlayer->IsPlaying())
150   Записывает в SequencePositionSeconds значение MediaPlayer->GetTime().GetTotalSeconds()
152 Иначе
154   Обновляет SequencePositionSeconds операцией += с DeltaSeconds * InPlayRate
```

<a id="sym-1456188"></a>

## ALevelSequenceMediaController::OnStopPlaying

Source/Runtime/LevelSequence/Private/SequenceMediaController.cpp, строка 158 · function

```
void ALevelSequenceMediaController::OnStopPlaying(const FQualifiedFrameTime & InStopTime)
```

AST · строки 158–160

```
159 Пустое тело функции.
```

<a id="sym-1456189"></a>

## ALevelSequenceMediaController::OnRequestCurrentTime

Source/Runtime/LevelSequence/Private/SequenceMediaController.cpp, строка 162 · function

```
FFrameTime ALevelSequenceMediaController::OnRequestCurrentTime(const FQualifiedFrameTime & InCurrentTime,float InPlayRate)
```

AST · строки 162–165

```
164 Возвращает SequencePositionSeconds * InCurrentTime.Rate
```

<a id="sym-1456190"></a>

## UAnimSequenceLevelSequenceLink::IsEditorOnly

Source/Runtime/LevelSequence/Public/AnimSequenceLevelSequenceLink.h, строка 16 · function

```
bool UAnimSequenceLevelSequenceLink::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 16–16

```
16 Возвращает true
```

<a id="sym-1456191"></a>

## UAnimSequenceLevelSequenceLink::SetLevelSequence

Source/Runtime/LevelSequence/Public/AnimSequenceLevelSequenceLink.h, строка 24 · prototype

```
void UAnimSequenceLevelSequenceLink::SetLevelSequence(ULevelSequence * InLevelSequence)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455942)

<a id="sym-1456192"></a>

## UAnimSequenceLevelSequenceLink::ResolveLevelSequence

Source/Runtime/LevelSequence/Public/AnimSequenceLevelSequenceLink.h, строка 25 · prototype

```
ULevelSequence * UAnimSequenceLevelSequenceLink::ResolveLevelSequence()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455943)

<a id="sym-1456193"></a>

## UDefaultLevelSequenceInstanceData::UDefaultLevelSequenceInstanceData

Source/Runtime/LevelSequence/Public/DefaultLevelSequenceInstanceData.h, строка 24 · function

```
UDefaultLevelSequenceInstanceData::UDefaultLevelSequenceInstanceData(const FObjectInitializer & Init)
```

AST · строки 24–29

```
25 Инициализирует — : Super(Init)
27 Записывает в TransformOriginActor значение nullptr
28 Записывает в TransformOrigin значение FTransform::Identity
```

<a id="sym-1456194"></a>

## UDefaultLevelSequenceInstanceData::NativeGetTransformOrigin

Source/Runtime/LevelSequence/Public/DefaultLevelSequenceInstanceData.h, строка 31 · function

```
FTransform UDefaultLevelSequenceInstanceData::NativeGetTransformOrigin() const
```

AST · строки 31–31

```
31 Возвращает TransformOriginActor ? TransformOriginActor->ActorToWorld() : TransformOrigin
```

<a id="sym-1456195"></a>

## UDefaultLevelSequenceInstanceData::DECLARE_MULTICAST_DELEGATE

Source/Runtime/LevelSequence/Public/DefaultLevelSequenceInstanceData.h, строка 42 · prototype

```
UDefaultLevelSequenceInstanceData::DECLARE_MULTICAST_DELEGATE(FTransformOriginChanged)
```

Явное объявление · строки 42–42

```
Объявляет многоадресный делегат. Аргументы объявления — (FTransformOriginChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1456196"></a>

## UDefaultLevelSequenceInstanceData::PostEditChangeProperty

Source/Runtime/LevelSequence/Public/DefaultLevelSequenceInstanceData.h, строка 46 · prototype

```
UE_API void UDefaultLevelSequenceInstanceData::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455945)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-1456197"></a>

## ILevelSequenceModule::RegisterObjectSpawner

Source/Runtime/LevelSequence/Public/ILevelSequenceModule.h, строка 17 · prototype

```
FDelegateHandle ILevelSequenceModule::RegisterObjectSpawner(FOnCreateMovieSceneObjectSpawner InOnCreateMovieSceneObjectSpawner)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456198"></a>

## ILevelSequenceModule::GenerateObjectSpawners

Source/Runtime/LevelSequence/Public/ILevelSequenceModule.h, строка 20 · prototype

```
void ILevelSequenceModule::GenerateObjectSpawners(TArray<TSharedRef<IMovieSceneObjectSpawner>> & OutSpawners) const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456199"></a>

## ILevelSequenceModule::UnregisterObjectSpawner

Source/Runtime/LevelSequence/Public/ILevelSequenceModule.h, строка 23 · prototype

```
void ILevelSequenceModule::UnregisterObjectSpawner(FDelegateHandle InHandle)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456200"></a>

## ILevelSequenceModule::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/LevelSequence/Public/ILevelSequenceModule.h, строка 25 · prototype

```
ILevelSequenceModule::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnNewActorTrackAdded,const AActor &,const FGuid &,TSharedPtr<ISequencer>)
```

Явное объявление · строки 25–25

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNewActorTrackAdded,const AActor &,const FGuid &,TSharedPtr<ISequencer>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1456201"></a>

## ILevelSequenceModule::OnNewActorTrackAdded

Source/Runtime/LevelSequence/Public/ILevelSequenceModule.h, строка 27 · prototype

```
FOnNewActorTrackAdded & ILevelSequenceModule::OnNewActorTrackAdded()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456202"></a>

## ULevelSequence::Initialize

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 37 · prototype

```
void ULevelSequence::Initialize()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455959)

Комментарий исходника

```
Initialize this level sequence.
```

<a id="sym-1456203"></a>

## ULevelSequence::BindPossessableObject

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 42 · prototype

```
void ULevelSequence::BindPossessableObject(const FGuid & ObjectId,UObject & PossessedObject,UObject * Context)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455977)

Комментарий исходника

```
UMovieSceneSequence interface
```

<a id="sym-1456204"></a>

## ULevelSequence::CanPossessObject

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 43 · prototype

```
bool ULevelSequence::CanPossessObject(UObject & Object,UObject * InPlaybackContext) const
```

[Разбор связанной реализации](symbols-1456.md#sym-1455978)

<a id="sym-1456205"></a>

## ULevelSequence::FindBindingFromObject

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 46 · prototype

```
FGuid ULevelSequence::FindBindingFromObject(UObject * InObject,UObject * Context) const
```

[Разбор связанной реализации](symbols-1456.md#sym-1455980)

<a id="sym-1456206"></a>

## ULevelSequence::FindBindingFromObject

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 47 · prototype

```
FGuid ULevelSequence::FindBindingFromObject(UObject * InObject,TSharedRef<const FSharedPlaybackState> SharedPlaybackState) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1456207"></a>

## ULevelSequence::GatherExpiredObjects

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 49 · prototype

```
void ULevelSequence::GatherExpiredObjects(const FMovieSceneObjectCache & InObjectCache,TArray<FGuid> & OutInvalidIDs) const
```

[Разбор связанной реализации](symbols-1456.md#sym-1455982)

<a id="sym-1456208"></a>

## ULevelSequence::GetMovieScene

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 50 · prototype

```
UMovieScene * ULevelSequence::GetMovieScene() const
```

[Разбор связанной реализации](symbols-1456.md#sym-1455983)

<a id="sym-1456209"></a>

## ULevelSequence::GetParentObject

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 51 · prototype

```
UObject * ULevelSequence::GetParentObject(UObject * Object) const
```

[Разбор связанной реализации](symbols-1456.md#sym-1455984)

<a id="sym-1456210"></a>

## ULevelSequence::UnbindPossessableObjects

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 52 · prototype

```
void ULevelSequence::UnbindPossessableObjects(const FGuid & ObjectId)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455988)

<a id="sym-1456211"></a>

## ULevelSequence::UnbindObjects

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 53 · prototype

```
void ULevelSequence::UnbindObjects(const FGuid & ObjectId,const TArray<UObject * > & InObjects,UObject * InContext)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455989)

<a id="sym-1456212"></a>

## ULevelSequence::UnbindInvalidObjects

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 54 · prototype

```
void ULevelSequence::UnbindInvalidObjects(const FGuid & ObjectId,UObject * InContext)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455990)

<a id="sym-1456213"></a>

## ULevelSequence::AllowsSpawnableObjects

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 55 · prototype

```
bool ULevelSequence::AllowsSpawnableObjects() const
```

[Разбор связанной реализации](symbols-1456.md#sym-1455985)

<a id="sym-1456214"></a>

## ULevelSequence::AllowsCustomBindings

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 56 · prototype

```
bool ULevelSequence::AllowsCustomBindings() const
```

[Разбор связанной реализации](symbols-1456.md#sym-1455986)

<a id="sym-1456215"></a>

## ULevelSequence::CanRebindPossessable

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 57 · prototype

```
bool ULevelSequence::CanRebindPossessable(const FMovieScenePossessable & InPossessable) const
```

[Разбор связанной реализации](symbols-1456.md#sym-1455987)

<a id="sym-1456216"></a>

## ULevelSequence::MakeSpawnableTemplateFromInstance

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 58 · prototype

```
UObject * ULevelSequence::MakeSpawnableTemplateFromInstance(UObject & InSourceObject,FName ObjectName)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455960)

<a id="sym-1456217"></a>

## ULevelSequence::CanAnimateObject

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 59 · prototype

```
bool ULevelSequence::CanAnimateObject(UObject & InObject) const
```

[Разбор связанной реализации](symbols-1456.md#sym-1455961)

<a id="sym-1456218"></a>

## ULevelSequence::CreateDirectorInstance

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 60 · prototype

```
UObject * ULevelSequence::CreateDirectorInstance(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,FMovieSceneSequenceID SequenceID)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455999)

<a id="sym-1456219"></a>

## ULevelSequence::GetBindingReferences

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 61 · prototype

```
const FMovieSceneBindingReferences * ULevelSequence::GetBindingReferences() const
```

[Разбор связанной реализации](symbols-1456.md#sym-1455991)

<a id="sym-1456220"></a>

## ULevelSequence::PostLoad

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 62 · prototype

```
void ULevelSequence::PostLoad()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455970)

<a id="sym-1456221"></a>

## ULevelSequence::DeclareConstructClasses

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 64 · prototype

```
void ULevelSequence::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455974)

<a id="sym-1456222"></a>

## ULevelSequence::PostInitProperties

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 67 · prototype

```
void ULevelSequence::PostInitProperties()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455975)

<a id="sym-1456223"></a>

## ULevelSequence::Rename

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 68 · prototype

```
bool ULevelSequence::Rename(const TCHAR * NewName=nullptr,UObject * NewOuter=nullptr,ERenameFlags Flags=REN_None)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455976)

<a id="sym-1456224"></a>

## ULevelSequence::AddAssetUserData

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 72 · prototype

```
void ULevelSequence::AddAssetUserData(UAssetUserData * InUserData)
```

[Разбор связанной реализации](symbols-1456.md#sym-1456000)

Комментарий исходника

```
~ Begin IInterface_AssetUserData Interface
```

<a id="sym-1456225"></a>

## ULevelSequence::RemoveUserDataOfClass

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 73 · prototype

```
void ULevelSequence::RemoveUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456002)

<a id="sym-1456226"></a>

## ULevelSequence::GetAssetUserDataOfClass

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 74 · prototype

```
UAssetUserData * ULevelSequence::GetAssetUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456001)

<a id="sym-1456227"></a>

## ULevelSequence::GetAssetUserDataArray

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 75 · prototype

```
const TArray<UAssetUserData * > * ULevelSequence::GetAssetUserDataArray() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456003)

<a id="sym-1456228"></a>

## ULevelSequence::IsTrackSupportedImpl

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 80 · prototype

```
ETrackSupport ULevelSequence::IsTrackSupportedImpl(TSubclassOf<class UMovieSceneTrack> InTrackClass) const
```

[Разбор связанной реализации](symbols-1456.md#sym-1455962)

<a id="sym-1456229"></a>

## ULevelSequence::IsFilterSupportedImpl

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 81 · prototype

```
bool ULevelSequence::IsFilterSupportedImpl(const FString & InFilterName) const
```

[Разбор связанной реализации](symbols-1456.md#sym-1455963)

<a id="sym-1456230"></a>

## ULevelSequence::GetAssetRegistryTagMetadata

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 82 · prototype

```
void ULevelSequence::GetAssetRegistryTagMetadata(TMap<FName,FAssetRegistryTagMetadata> & OutMetadata) const
```

[Разбор связанной реализации](symbols-1456.md#sym-1455966)

<a id="sym-1456231"></a>

## ULevelSequence::GetAssetRegistryTags

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 83 · prototype

```
void ULevelSequence::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1456.md#sym-1455965)

<a id="sym-1456232"></a>

## ULevelSequence::GetAssetRegistryTags

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 85 · prototype

```
void ULevelSequence::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-1456.md#sym-1455964)

<a id="sym-1456233"></a>

## ULevelSequence::ThreadedPostLoadAssetRegistryTagsOverride

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 87 · prototype

```
void ULevelSequence::ThreadedPostLoadAssetRegistryTagsOverride(FPostLoadAssetRegistryTagsContext & Context) const
```

[Разбор связанной реализации](symbols-1456.md#sym-1455967)

<a id="sym-1456234"></a>

## ULevelSequence::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 90 · prototype

```
ULevelSequence::DECLARE_DELEGATE_RetVal_OneParam(void,FPostDuplicateEvent,ULevelSequence *)
```

Явное объявление · строки 90–90

```
Объявляет одноадресный делегат. Аргументы объявления — (void,FPostDuplicateEvent,ULevelSequence *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1456235"></a>

## ULevelSequence::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 93 · prototype

```
ULevelSequence::DECLARE_MULTICAST_DELEGATE_OneParam(FFixupDynamicBindingsEvent,ULevelSequence *)
```

Явное объявление · строки 93–93

```
Объявляет многоадресный делегат. Аргументы объявления — (FFixupDynamicBindingsEvent,ULevelSequence *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1456236"></a>

## ULevelSequence::PostDuplicate

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 99 · prototype

```
void ULevelSequence::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455969)

<a id="sym-1456237"></a>

## ULevelSequence::LocateBoundObjects

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 104 · prototype

```
void ULevelSequence::LocateBoundObjects(const FGuid & ObjectId,UObject * Context,const FLevelSequenceBindingReference::FResolveBindingParams & InResolveBindingParams,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

[Разбор связанной реализации](symbols-1456.md#sym-1455979)

<a id="sym-1456238"></a>

## ULevelSequence::IterateDynamicBindings

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 109 · prototype

```
void ULevelSequence::IterateDynamicBindings(TFunction<void (const FGuid &,FMovieSceneDynamicBinding &)> InCallback)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456004)

<a id="sym-1456239"></a>

## ULevelSequence::SetDirectorBlueprint

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 115 · prototype

```
void ULevelSequence::SetDirectorBlueprint(UBlueprint * NewDirectorBlueprint)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455994)

Комментарий исходника

```
Assign a new director blueprint to this level sequence. The specified blueprint *must* be contained within this object.?
```

<a id="sym-1456240"></a>

## ULevelSequence::GetDirectorBlueprint

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 120 · prototype

```
UBlueprint * ULevelSequence::GetDirectorBlueprint() const
```

[Разбор связанной реализации](symbols-1456.md#sym-1455992)

Комментарий исходника

```
Retrieve the currently assigned director blueprint for this level sequence
```

<a id="sym-1456241"></a>

## ULevelSequence::GetDirectorBlueprintName

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 122 · prototype

```
FString ULevelSequence::GetDirectorBlueprintName() const
```

[Разбор связанной реализации](symbols-1456.md#sym-1455993)

<a id="sym-1456242"></a>

## ULevelSequence::CreatePossessable

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 126 · prototype

```
FGuid ULevelSequence::CreatePossessable(UObject * ObjectToPossess)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455997)

<a id="sym-1456243"></a>

## ULevelSequence::CreateSpawnable

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 127 · prototype

```
FGuid ULevelSequence::CreateSpawnable(UObject * ObjectToSpawn)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455998)

<a id="sym-1456244"></a>

## ULevelSequence::FindOrAddBinding

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 129 · prototype

```
FGuid ULevelSequence::FindOrAddBinding(UObject * ObjectToPossess)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455996)

<a id="sym-1456245"></a>

## ULevelSequence::OnDirectorRecompiled

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 134 · prototype

```
void ULevelSequence::OnDirectorRecompiled(UBlueprint *)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455995)

Комментарий исходника

```
Invoked when this level sequence's director blueprint has been recompiled
```

<a id="sym-1456246"></a>

## ULevelSequence::ConvertOldSpawnables

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 139 · prototype

```
bool ULevelSequence::ConvertOldSpawnables()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455972)

Комментарий исходника

```
Used to convert any old spawnables in this movie scene to use the custom binding system
```

<a id="sym-1456247"></a>

## ULevelSequence::ConvertDynamicBindingPossessable

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 141 · prototype

```
void ULevelSequence::ConvertDynamicBindingPossessable(FMovieScenePossessable & Possessable)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455973)

Комментарий исходника

```
Used to convert possessables using deprecated 'DynamicBinding' to a custom director blueprint binding
```

<a id="sym-1456248"></a>

## ULevelSequence::OnEndLoadPackage

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 142 · prototype

```
void ULevelSequence::OnEndLoadPackage(const FEndLoadPackageContext & Context)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455971)

<a id="sym-1456249"></a>

## ULevelSequence::FindMetaDataByClass

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 179 · function

```
UObject * ULevelSequence::FindMetaDataByClass(TSubclassOf<UObject> InClass) const
```

AST · строки 179–187

```
181 Ветка препроцессора — #if WITH_EDITORONLY_DATA
182   Объявляет — auto const* Found = MetaDataObjects.FindByPredicate([InClass](UObject* In) { return In && In->GetClass() == InClass; });
183   Возвращает Found ? CastChecked<UObject>(*Found) : nullptr
184   Ветка препроцессора — #else
185     Возвращает nullptr
```

<a id="sym-1456250"></a>

## ULevelSequence::FindMetaDataByClass::__anonb63fabad0102

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 182 · function

```
ULevelSequence::FindMetaDataByClass::__anonb63fabad0102(UObject* In)
```

Лямбда AST · строки 182–182

```
182 Захват лямбды — [InClass]
182 Возвращает In && In->GetClass() == InClass
```

<a id="sym-1456251"></a>

## ULevelSequence::FindOrAddMetaDataByClass

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 195 · function

```
UObject * ULevelSequence::FindOrAddMetaDataByClass(TSubclassOf<UObject> InClass)
```

AST · строки 195–208

```
197 Ветка препроцессора — #if WITH_EDITORONLY_DATA
198   Объявляет — UObject* Found = FindMetaDataByClass(InClass);
199   Если (!Found)
201     Записывает в Found значение NewObject<UObject>(this, InClass)
202     Вызывает MetaDataObjects.Add(Found)
204   Возвращает Found
205   Ветка препроцессора — #else
206     Возвращает nullptr
```

<a id="sym-1456252"></a>

## ULevelSequence::CopyMetaData

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 217 · function

```
UObject * ULevelSequence::CopyMetaData(UObject * InMetaData)
```

AST · строки 217–234

```
219 Ветка препроцессора — #if WITH_EDITORONLY_DATA
220   Если (!InMetaData)
222     Возвращает nullptr
225   Вызывает RemoveMetaDataByClass(InMetaData->GetClass())
227   Объявляет — UObject* NewMetaData = DuplicateObject(InMetaData, this);
228   Вызывает MetaDataObjects.Add(NewMetaData)
230   Возвращает NewMetaData
231   Ветка препроцессора — #else
232     Возвращает nullptr
```

<a id="sym-1456253"></a>

## ULevelSequence::RemoveMetaDataByClass

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 241 · function

```
void ULevelSequence::RemoveMetaDataByClass(TSubclassOf<UObject> InClass)
```

AST · строки 241–246

```
243 Ветка препроцессора — #if WITH_EDITORONLY_DATA
244   Вызывает MetaDataObjects.RemoveAll([InClass](UObject* In) { return In && In->GetClass() == InClass; })
```

<a id="sym-1456254"></a>

## ULevelSequence::RemoveMetaDataByClass::__anonb63fabad0202

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 244 · function

```
ULevelSequence::RemoveMetaDataByClass::__anonb63fabad0202(UObject* In)
```

Лямбда AST · строки 244–244

```
244 Захват лямбды — [InClass]
244 Возвращает In && In->GetClass() == InClass
```

<a id="sym-1456255"></a>

## ULevelSequence::FindMetaData

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 256 · function

```
MetaDataType * ULevelSequence::FindMetaData() const
```

AST · строки 256–261

```
258 Объявляет — UClass* PredicateClass = MetaDataType::StaticClass();
259 Объявляет — auto const* Found = MetaDataObjects.FindByPredicate([PredicateClass](UObject* In){ return In && In->GetClass() == PredicateClass; });
260 Возвращает Found ? CastChecked<MetaDataType>(*Found) : nullptr
```

<a id="sym-1456256"></a>

## ULevelSequence::FindMetaData::__anonb63fabad0302

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 259 · function

```
ULevelSequence::FindMetaData::__anonb63fabad0302(UObject* In)
```

Лямбда AST · строки 259–259

```
259 Захват лямбды — [PredicateClass]
259 Возвращает In && In->GetClass() == PredicateClass
```

<a id="sym-1456257"></a>

## ULevelSequence::FindOrAddMetaData

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 268 · function

```
MetaDataType * ULevelSequence::FindOrAddMetaData()
```

AST · строки 268–277

```
270 Объявляет — MetaDataType* Found = FindMetaData<MetaDataType>();
271 Если (!Found)
273   Записывает в Found значение NewObject<MetaDataType>(this)
274   Вызывает MetaDataObjects.Add(Found)
276 Возвращает Found
```

<a id="sym-1456258"></a>

## ULevelSequence::CopyMetaData

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 284 · function

```
MetaDataType * ULevelSequence::CopyMetaData(MetaDataType * InMetaData)
```

AST · строки 284–292

```
286 Вызывает RemoveMetaData<MetaDataType>()
288 Объявляет — MetaDataType* NewMetaData = DuplicateObject(InMetaData, this);
289 Вызывает MetaDataObjects.Add(NewMetaData)
291 Возвращает NewMetaData
```

<a id="sym-1456259"></a>

## ULevelSequence::RemoveMetaData

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 298 · function

```
void ULevelSequence::RemoveMetaData()
```

AST · строки 298–302

```
300 Объявляет — UClass* PredicateClass = MetaDataType::StaticClass();
301 Вызывает MetaDataObjects.RemoveAll([PredicateClass](UObject* In){ return In && In->GetClass() == PredicateClass; })
```

<a id="sym-1456260"></a>

## ULevelSequence::RemoveMetaData::__anonb63fabad0402

Source/Runtime/LevelSequence/Public/LevelSequence.h, строка 301 · function

```
ULevelSequence::RemoveMetaData::__anonb63fabad0402(UObject* In)
```

Лямбда AST · строки 301–301

```
301 Захват лямбды — [PredicateClass]
301 Возвращает In && In->GetClass() == PredicateClass
```

<a id="sym-1456261"></a>

## ULevelSequenceBurnInOptions::ULevelSequenceBurnInOptions

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 35 · prototype

```
ULevelSequenceBurnInOptions::ULevelSequenceBurnInOptions(const FObjectInitializer & Init)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456050)

<a id="sym-1456262"></a>

## ULevelSequenceBurnInOptions::SetBurnIn

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 39 · prototype

```
void ULevelSequenceBurnInOptions::SetBurnIn(FSoftClassPath InBurnInClass)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456051)

Комментарий исходника

```
Loads the specified class path and initializes an instance, then stores it in Settings.
```

<a id="sym-1456263"></a>

## ULevelSequenceBurnInOptions::ResetSettings

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 42 · prototype

```
void ULevelSequenceBurnInOptions::ResetSettings()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456052)

Комментарий исходника

```
Ensure the settings object is up-to-date
```

<a id="sym-1456264"></a>

## ULevelSequenceBurnInOptions::PostEditChangeProperty

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 58 · prototype

```
void ULevelSequenceBurnInOptions::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456053)

<a id="sym-1456265"></a>

## ALevelSequenceActor::DECLARE_DYNAMIC_DELEGATE

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 74 · prototype

```
ALevelSequenceActor::DECLARE_DYNAMIC_DELEGATE(FOnLevelSequenceLoaded)
```

Явное объявление · строки 74–74

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLevelSequenceLoaded). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:35  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void())
```

<a id="sym-1456266"></a>

## ALevelSequenceActor::ALevelSequenceActor

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 79 · prototype

```
ALevelSequenceActor::ALevelSequenceActor(const FObjectInitializer & Init)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456005)

Комментарий исходника

```
Create and initialize a new instance.
```

<a id="sym-1456267"></a>

## ALevelSequenceActor::GetSequence

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 132 · prototype

```
ULevelSequence * ALevelSequenceActor::GetSequence() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456025)

Комментарий исходника

```
Get the level sequence being played by this actor.

@return Level sequence, or nullptr if not assigned or if it cannot be loaded.
@see SetSequence
```

<a id="sym-1456268"></a>

## ALevelSequenceActor::SetSequence

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 141 · prototype

```
void ALevelSequenceActor::SetSequence(ULevelSequence * InSequence)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456026)

Комментарий исходника

```
Set the level sequence being played by this actor.

@param InSequence The sequence object to set.
@see GetSequence
```

<a id="sym-1456269"></a>

## ALevelSequenceActor::SetReplicatePlayback

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 147 · prototype

```
void ALevelSequenceActor::SetReplicatePlayback(bool ReplicatePlayback)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456015)

Комментарий исходника

```
Set whether or not to replicate playback for this actor
```

<a id="sym-1456270"></a>

## ALevelSequenceActor::GetSequencePlayer

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 153 · prototype

```
ULevelSequencePlayer * ALevelSequenceActor::GetSequencePlayer() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456014)

Комментарий исходника

```
Access this actor's sequence player, or None if it is not yet initialized
```

<a id="sym-1456271"></a>

## ALevelSequenceActor::HideBurnin

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 157 · prototype

```
void ALevelSequenceActor::HideBurnin()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456029)

Комментарий исходника

```
Hide burnin
```

<a id="sym-1456272"></a>

## ALevelSequenceActor::ShowBurnin

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 161 · prototype

```
void ALevelSequenceActor::ShowBurnin()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456030)

Комментарий исходника

```
Show burnin
```

<a id="sym-1456273"></a>

## ALevelSequenceActor::RefreshBurnIn

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 164 · prototype

```
void ALevelSequenceActor::RefreshBurnIn()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456031)

Комментарий исходника

```
Refresh this actor's burn in
```

<a id="sym-1456274"></a>

## ALevelSequenceActor::SetBinding

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 178 · prototype

```
void ALevelSequenceActor::SetBinding(FMovieSceneObjectBindingID Binding,const TArray<AActor * > & Actors,bool bAllowBindingsFromAsset=false)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456033)

Комментарий исходника

```
Overrides the specified binding with the specified actors, optionally still allowing the bindings defined in the Level Sequence asset

@param Binding Binding to modify
@param Actors Actors to bind
@param bAllowBindingsFromAsset If false the new bindings being supplied here will replace the bindings set in the level sequence asset, meaning the original object animated by 
							  Sequencer will no longer be animated. Bindings set to spawnables will not spawn if false. If true, new bindings will be in addition to ones set
							  set in Sequencer UI. This function will not modify the original asset.
```

<a id="sym-1456275"></a>

## ALevelSequenceActor::SetBindingByTag

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 190 · prototype

```
void ALevelSequenceActor::SetBindingByTag(FName BindingTag,const TArray<AActor * > & Actors,bool bAllowBindingsFromAsset=false)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456034)

Комментарий исходника

```
Assigns an set of actors to all the bindings tagged with the specified name in this sequence. Object Bindings can be tagged within the sequence UI by RMB -> Tags... on the object binding in the tree.

@param BindingTag   The unique tag name to lookup bindings with
@param Actors       The actors to assign to all the tagged bindings
@param bAllowBindingsFromAsset If false the new bindings being supplied here will replace the bindings set in the level sequence asset, meaning the original object animated by 
							  Sequencer will no longer be animated. Bindings set to spawnables will not spawn if false. If true, new bindings will be in addition to ones set
							  set in Sequencer UI. This function will not modify the original asset.
```

<a id="sym-1456276"></a>

## ALevelSequenceActor::AddBinding

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 202 · prototype

```
void ALevelSequenceActor::AddBinding(FMovieSceneObjectBindingID Binding,AActor * Actor,bool bAllowBindingsFromAsset=false)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456035)

Комментарий исходника

```
Adds the specified actor to the overridden bindings for the specified binding ID, optionally still allowing the bindings defined in the Level Sequence asset

@param Binding Binding to modify
@param Actor Actor to bind
@param bAllowBindingsFromAsset If false the new bindings being supplied here will replace the bindings set in the level sequence asset, meaning the original object animated by 
							  Sequencer will no longer be animated. Bindings set to spawnables will not spawn if false. If true, new bindings will be in addition to ones set
							  set in Sequencer UI. This function will not modify the original asset.
```

<a id="sym-1456277"></a>

## ALevelSequenceActor::AddBindingByTag

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 214 · prototype

```
void ALevelSequenceActor::AddBindingByTag(FName BindingTag,AActor * Actor,bool bAllowBindingsFromAsset=false)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456036)

Комментарий исходника

```
Binds an actor to all the bindings tagged with the specified name in this sequence. Does not remove any exising bindings that have been set up through this API. Object Bindings can be tagged within the sequence UI by RMB -> Tags... on the object binding in the tree.

@param BindingTag   The unique tag name to lookup bindings with
@param Actor        The actor to assign to all the tagged bindings
@param bAllowBindingsFromAsset If false the new bindings being supplied here will replace the bindings set in the level sequence asset, meaning the original object animated by 
							  Sequencer will no longer be animated. Bindings set to spawnables will not spawn if false. If true, new bindings will be in addition to ones set
							  set in Sequencer UI. This function will not modify the original asset.
```

<a id="sym-1456278"></a>

## ALevelSequenceActor::RemoveBinding

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 220 · prototype

```
void ALevelSequenceActor::RemoveBinding(FMovieSceneObjectBindingID Binding,AActor * Actor)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456037)

Комментарий исходника

```
Removes the specified actor from the specified binding's actor array
```

<a id="sym-1456279"></a>

## ALevelSequenceActor::RemoveBindingByTag

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 226 · prototype

```
void ALevelSequenceActor::RemoveBindingByTag(FName Tag,AActor * Actor)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456038)

Комментарий исходника

```
Removes the specified actor from the specified binding's actor array
```

<a id="sym-1456280"></a>

## ALevelSequenceActor::ResetBinding

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 232 · prototype

```
void ALevelSequenceActor::ResetBinding(FMovieSceneObjectBindingID Binding)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456039)

Комментарий исходника

```
Resets the specified binding back to the defaults defined by the Level Sequence asset
```

<a id="sym-1456281"></a>

## ALevelSequenceActor::ResetBindings

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 238 · prototype

```
void ALevelSequenceActor::ResetBindings()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456040)

Комментарий исходника

```
Resets all overridden bindings back to the defaults defined by the Level Sequence asset
```

<a id="sym-1456282"></a>

## ALevelSequenceActor::FindNamedBinding

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 244 · prototype

```
FMovieSceneObjectBindingID ALevelSequenceActor::FindNamedBinding(FName Tag) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456041)

Комментарий исходника

```
Retrieve the first object binding that has been tagged with the specified name
```

<a id="sym-1456283"></a>

## ALevelSequenceActor::FindNamedBindings

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 253 · prototype

```
const TArray<FMovieSceneObjectBindingID> & ALevelSequenceActor::FindNamedBindings(FName Tag) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456042)

Комментарий исходника

```
Retrieve all the bindings that have been tagged with the specified name

@param Tag  The unique tag name to lookup bindings with. Object Bindings can be tagged within the sequence UI by RMB -> Tags... on the object binding in the tree.
@return An array containing all the bindings that are tagged with this name, potentially empty.
```

<a id="sym-1456284"></a>

## ALevelSequenceActor::RetrieveBindingOverrides

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 258 · prototype

```
bool ALevelSequenceActor::RetrieveBindingOverrides(const FGuid & InBindingId,FMovieSceneSequenceID InSequenceID,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456009)

Комментарий исходника

```
~ Begin IMovieScenePlaybackClient interface
```

<a id="sym-1456285"></a>

## ALevelSequenceActor::GetInstanceData

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 259 · prototype

```
UObject * ALevelSequenceActor::GetInstanceData() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456010)

<a id="sym-1456286"></a>

## ALevelSequenceActor::GetAspectRatioAxisConstraint

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 260 · prototype

```
TOptional<EAspectRatioAxisConstraint> ALevelSequenceActor::GetAspectRatioAxisConstraint() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456011)

<a id="sym-1456287"></a>

## ALevelSequenceActor::GetIsReplicatedPlayback

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 261 · prototype

```
bool ALevelSequenceActor::GetIsReplicatedPlayback() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456012)

<a id="sym-1456288"></a>

## ALevelSequenceActor::CanPreview

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 263 · prototype

```
bool ALevelSequenceActor::CanPreview(const UMovieSceneSequence & InSequence) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456013)

<a id="sym-1456289"></a>

## ALevelSequenceActor::PostInitProperties

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 268 · prototype

```
void ALevelSequenceActor::PostInitProperties()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456007)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-1456290"></a>

## ALevelSequenceActor::PostLoad

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 269 · prototype

```
void ALevelSequenceActor::PostLoad()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456021)

<a id="sym-1456291"></a>

## ALevelSequenceActor::PostEditChangeProperty

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 272 · prototype

```
void ALevelSequenceActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456022)

<a id="sym-1456292"></a>

## ALevelSequenceActor::TransformOriginChanged

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 274 · prototype

```
void ALevelSequenceActor::TransformOriginChanged()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456023)

<a id="sym-1456293"></a>

## ALevelSequenceActor::DeclareConstructClasses

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 279 · prototype

```
void ALevelSequenceActor::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456024)

<a id="sym-1456294"></a>

## ALevelSequenceActor::PreInitializeComponents

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 286 · prototype

```
void ALevelSequenceActor::PreInitializeComponents()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456017)

Комментарий исходника

```
~ Begin AActor interface
```

<a id="sym-1456295"></a>

## ALevelSequenceActor::PostInitializeComponents

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 287 · prototype

```
void ALevelSequenceActor::PostInitializeComponents()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456018)

<a id="sym-1456296"></a>

## ALevelSequenceActor::BeginPlay

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 288 · prototype

```
void ALevelSequenceActor::BeginPlay()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456019)

<a id="sym-1456297"></a>

## ALevelSequenceActor::EndPlay

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 289 · prototype

```
void ALevelSequenceActor::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456020)

<a id="sym-1456298"></a>

## ALevelSequenceActor::RewindForReplay

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 290 · prototype

```
void ALevelSequenceActor::RewindForReplay()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456008)

<a id="sym-1456299"></a>

## ALevelSequenceActor::PostNetReceive

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 291 · prototype

```
void ALevelSequenceActor::PostNetReceive()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456043)

<a id="sym-1456300"></a>

## ALevelSequenceActor::CanChangeIsSpatiallyLoadedFlag

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 293 · function

```
bool ALevelSequenceActor::CanChangeIsSpatiallyLoadedFlag() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 293–293

```
293 Возвращает false
```

<a id="sym-1456301"></a>

## ALevelSequenceActor::GetWorldPartitionResolveData

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 299 · function

```
const FWorldPartitionResolveData & ALevelSequenceActor::GetWorldPartitionResolveData() const
```

Границы Ctags · строки 299–302

```
301 Возвращает WorldPartitionResolveData
```

<a id="sym-1456302"></a>

## ALevelSequenceActor::SetWorldPartitionResolveData

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 305 · function

```
void ALevelSequenceActor::SetWorldPartitionResolveData(const FWorldPartitionResolveData & InWorldPartitionResolveData)
```

Выполняет присваивание WorldPartitionResolveData из InWorldPartitionResolveData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 305–308

```
307 Записывает в WorldPartitionResolveData значение InWorldPartitionResolveData
```

<a id="sym-1456303"></a>

## ALevelSequenceActor::GetReferencedContentObjects

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 310 · prototype

```
bool ALevelSequenceActor::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456049)

<a id="sym-1456304"></a>

## ALevelSequenceActor::InitializePlayer

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 314 · prototype

```
void ALevelSequenceActor::InitializePlayer()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456027)

Комментарий исходника

```
Initialize the player object by loading the asset, using async loading when necessary
```

<a id="sym-1456305"></a>

## ALevelSequenceActor::InitializePlayerWithSequence

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 317 · prototype

```
void ALevelSequenceActor::InitializePlayerWithSequence(ULevelSequence * LevelSequenceAsset)
```

Комментарий исходника

```
Initialize the player object with the specified asset
```

<a id="sym-1456306"></a>

## ALevelSequenceActor::OnSequenceLoaded

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 318 · prototype

```
void ALevelSequenceActor::OnSequenceLoaded(const FName & PackageName,UPackage * Package,EAsyncLoadingResult::Type Result)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456028)

<a id="sym-1456307"></a>

## ALevelSequenceActor::GetObjectPickerProxy

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 321 · prototype

```
TSharedPtr<FStructOnScope> ALevelSequenceActor::GetObjectPickerProxy(TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456046)

<a id="sym-1456308"></a>

## ALevelSequenceActor::UpdateObjectFromProxy

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 322 · prototype

```
void ALevelSequenceActor::UpdateObjectFromProxy(FStructOnScope & Proxy,IPropertyHandle & ObjectPropertyHandle)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456047)

<a id="sym-1456309"></a>

## ALevelSequenceActor::RetrieveOwnedSequence

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 323 · prototype

```
UMovieSceneSequence * ALevelSequenceActor::RetrieveOwnedSequence() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456048)

<a id="sym-1456310"></a>

## FBoundActorProxy::Initialize

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 349 · prototype

```
void FBoundActorProxy::Initialize(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456044)

<a id="sym-1456311"></a>

## FBoundActorProxy::OnReflectedPropertyChanged

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 351 · prototype

```
void FBoundActorProxy::OnReflectedPropertyChanged()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456045)

<a id="sym-1456312"></a>

## AReplicatedLevelSequenceActor::AReplicatedLevelSequenceActor

Source/Runtime/LevelSequence/Public/LevelSequenceActor.h, строка 369 · prototype

```
AReplicatedLevelSequenceActor::AReplicatedLevelSequenceActor(const FObjectInitializer & Init)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456054)

Комментарий исходника

```
Create and initialize a new instance.
```

<a id="sym-1456313"></a>

## FLevelSequenceActorSpawner::CreateObjectSpawner

Source/Runtime/LevelSequence/Public/LevelSequenceActorSpawner.h, строка 11 · prototype

```
TSharedRef<IMovieSceneObjectSpawner> FLevelSequenceActorSpawner::CreateObjectSpawner()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456055)

<a id="sym-1456314"></a>

## FLevelSequenceActorSpawner::GetSupportedTemplateType

Source/Runtime/LevelSequence/Public/LevelSequenceActorSpawner.h, строка 14 · prototype

```
UClass * FLevelSequenceActorSpawner::GetSupportedTemplateType() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456056)

Комментарий исходника

```
IMovieSceneObjectSpawner interface
```

<a id="sym-1456315"></a>

## FLevelSequenceActorSpawner::SpawnObject

Source/Runtime/LevelSequence/Public/LevelSequenceActorSpawner.h, строка 15 · prototype

```
UObject * FLevelSequenceActorSpawner::SpawnObject(FMovieSceneSpawnable & Spawnable,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456058)

<a id="sym-1456316"></a>

## FLevelSequenceActorSpawner::DestroySpawnedObject

Source/Runtime/LevelSequence/Public/LevelSequenceActorSpawner.h, строка 16 · prototype

```
void FLevelSequenceActorSpawner::DestroySpawnedObject(UObject & Object)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456059)

<a id="sym-1456317"></a>

## FLevelSequenceAnimSequenceLinkItem::SetAnimSequence

Source/Runtime/LevelSequence/Public/LevelSequenceAnimSequenceLink.h, строка 93 · prototype

```
void FLevelSequenceAnimSequenceLinkItem::SetAnimSequence(UAnimSequence * InAnimSequence)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456060)

<a id="sym-1456318"></a>

## FLevelSequenceAnimSequenceLinkItem::ResolveAnimSequence

Source/Runtime/LevelSequence/Public/LevelSequenceAnimSequenceLink.h, строка 94 · prototype

```
UAnimSequence * FLevelSequenceAnimSequenceLinkItem::ResolveAnimSequence()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456061)

<a id="sym-1456319"></a>

## FLevelSequenceAnimSequenceLinkItem::IsEqual

Source/Runtime/LevelSequence/Public/LevelSequenceAnimSequenceLink.h, строка 96 · function

```
bool FLevelSequenceAnimSequenceLinkItem::IsEqual(FGuid InSkelTrackGuid,bool bInUseCustomTimeRange=false,FFrameNumber InCustomStartFrame=0,FFrameNumber InCustomEndFrame=120,FFrameRate InCustomDisplayRate=FFrameRate (30,1),bool bInUseCustomFrameRate=false,FFrameRate InCustomFrameRate=FFrameRate (30,1))
```

AST · строки 96–119

```
101 Если (InSkelTrackGuid == SkelTrackGuid)
103   Если (bUseCustomTimeRange == bInUseCustomTimeRange)
105     Если (bUseCustomTimeRange == false || (InCustomStartFrame == CustomStartFrame && InCustomEndFrame == CustomEndFrame && InCustomDisplayRate == CustomDisplayRate))
108       Если (bUseCustomFrameRate == bInUseCustomFrameRate)
110         Если (bUseCustomFrameRate == false || (InCustomFrameRate == CustomFrameRate))
112           Возвращает true
118 Возвращает false
```

<a id="sym-1456320"></a>

## ULevelSequenceAnimSequenceLink::IsEditorOnly

Source/Runtime/LevelSequence/Public/LevelSequenceAnimSequenceLink.h, строка 129 · function

```
bool ULevelSequenceAnimSequenceLink::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 129–129

```
129 Возвращает true
```

<a id="sym-1456321"></a>

## FLevelSequenceBindingReference::FLevelSequenceBindingReference

Source/Runtime/LevelSequence/Public/LevelSequenceBindingReference.h, строка 32 · function

```
FLevelSequenceBindingReference::FLevelSequenceBindingReference()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1456322"></a>

## FLevelSequenceBindingReference::FLevelSequenceBindingReference

Source/Runtime/LevelSequence/Public/LevelSequenceBindingReference.h, строка 38 · prototype

```
FLevelSequenceBindingReference::FLevelSequenceBindingReference(UObject * InObject,UObject * InContext)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456063)

Комментарий исходника

```
Construct a new binding reference from an object, and a given context (expected to be either a UWorld, or an AActor)
```

<a id="sym-1456323"></a>

## FLevelSequenceBindingReference::FResolveBindingParams::FResolveBindingParams

Source/Runtime/LevelSequence/Public/LevelSequenceBindingReference.h, строка 46 · function

```
FLevelSequenceBindingReference::FResolveBindingParams::FResolveBindingParams()
```

AST · строки 46–46

```
46 Инициализирует — : WorldPartitionResolveData(nullptr), StreamingWorld(nullptr)
46 Пустое тело функции.
```

<a id="sym-1456324"></a>

## FLevelSequenceBindingReference::Resolve

Source/Runtime/LevelSequence/Public/LevelSequenceBindingReference.h, строка 66 · prototype

```
UObject * FLevelSequenceBindingReference::Resolve(UObject * InContext,const FResolveBindingParams & InResolveBindingParams) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456064)

Комментарий исходника

```
Resolve this reference within the specified context

@param	InContext	The context to resolve the binding within. Either a UWorld, ULevel (when playing in an instanced level) or an AActor where this binding relates to an actor component
@param	InResolveBindingParams   The struct containing additional resolving params.
@return	The object (usually an Actor or an ActorComponent).
```

<a id="sym-1456325"></a>

## FLevelSequenceBindingReference::operator ==

Source/Runtime/LevelSequence/Public/LevelSequenceBindingReference.h, строка 72 · prototype

```
bool FLevelSequenceBindingReference::operator ==(const FLevelSequenceBindingReference & Other) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456065)

Комментарий исходника

```
Check whether this binding reference is equal to the specified object
```

<a id="sym-1456326"></a>

## FLevelSequenceBindingReference::PostSerialize

Source/Runtime/LevelSequence/Public/LevelSequenceBindingReference.h, строка 75 · prototype

```
void FLevelSequenceBindingReference::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456066)

Комментарий исходника

```
Handles ExternalObjectPath fixup
```

<a id="sym-1456327"></a>

## FUpgradedLevelSequenceBindingReferences::AddBinding

Source/Runtime/LevelSequence/Public/LevelSequenceBindingReference.h, строка 118 · prototype

```
void FUpgradedLevelSequenceBindingReferences::AddBinding(const FGuid & ObjectId,UObject * InObject,UObject * InContext)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456068)

<a id="sym-1456328"></a>

## FUpgradedLevelSequenceBindingReferences::SerializeFromMismatchedTag

Source/Runtime/LevelSequence/Public/LevelSequenceBindingReference.h, строка 120 · prototype

```
bool FUpgradedLevelSequenceBindingReferences::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456069)

<a id="sym-1456329"></a>

## ULevelSequenceBurnIn::ULevelSequenceBurnIn

Source/Runtime/LevelSequence/Public/LevelSequenceBurnIn.h, строка 22 · prototype

```
ULevelSequenceBurnIn::ULevelSequenceBurnIn(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456071)

<a id="sym-1456330"></a>

## ULevelSequenceBurnIn::TakeSnapshotsFrom

Source/Runtime/LevelSequence/Public/LevelSequenceBurnIn.h, строка 25 · prototype

```
void ULevelSequenceBurnIn::TakeSnapshotsFrom(ALevelSequenceActor & InActor)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456072)

Комментарий исходника

```
Initialize this burn in
```

<a id="sym-1456331"></a>

## ULevelSequenceBurnIn::SetSettings

Source/Runtime/LevelSequence/Public/LevelSequenceBurnIn.h, строка 29 · prototype

```
void ULevelSequenceBurnIn::SetSettings(UObject * InSettings)
```

Явное объявление · строки 29–29

```
29 Объявляет событие ULevelSequenceBurnIn::SetSettings для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1456332"></a>

## ULevelSequenceBurnIn::GetSettingsClass

Source/Runtime/LevelSequence/Public/LevelSequenceBurnIn.h, строка 33 · prototype

```
TSubclassOf<ULevelSequenceBurnInInitSettings> ULevelSequenceBurnIn::GetSettingsClass() const
```

Явное объявление · строки 33–33

```
33 Событие ULevelSequenceBurnIn::GetSettingsClass допускает переопределение в Blueprint. Нативная точка реализации — GetSettingsClass_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1457.md#sym-1456333)

<a id="sym-1456333"></a>

## ULevelSequenceBurnIn::GetSettingsClass_Implementation

Source/Runtime/LevelSequence/Public/LevelSequenceBurnIn.h, строка 34 · function

```
TSubclassOf<ULevelSequenceBurnInInitSettings> ULevelSequenceBurnIn::GetSettingsClass_Implementation() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 34–34

```
34 Возвращает nullptr
```

<a id="sym-1456334"></a>

## ULevelSequenceBurnIn::OnSequenceUpdated

Source/Runtime/LevelSequence/Public/LevelSequenceBurnIn.h, строка 39 · prototype

```
void ULevelSequenceBurnIn::OnSequenceUpdated(const UMovieSceneSequencePlayer & Player,FFrameTime CurrentTime,FFrameTime PreviousTime)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456073)

Комментарий исходника

```
Called as part of the game tick loop when the sequence has been updated
```

<a id="sym-1456335"></a>

## ULevelSequenceDirector::OnCreated

Source/Runtime/LevelSequence/Public/LevelSequenceDirector.h, строка 28 · prototype

```
void ULevelSequenceDirector::OnCreated()
```

Явное объявление · строки 28–28

```
28 Объявляет событие ULevelSequenceDirector::OnCreated для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1456336"></a>

## ULevelSequenceDirector::GetRootSequenceCustomClock

Source/Runtime/LevelSequence/Public/LevelSequenceDirector.h, строка 35 · prototype

```
UMovieSceneClock * ULevelSequenceDirector::GetRootSequenceCustomClock() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456076)

Комментарий исходника

```
@return The custom clock of the outermost (root) sequence
```

<a id="sym-1456337"></a>

## ULevelSequenceDirector::GetSequenceCustomClock

Source/Runtime/LevelSequence/Public/LevelSequenceDirector.h, строка 42 · prototype

```
UMovieSceneClock * ULevelSequenceDirector::GetSequenceCustomClock() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456077)

Комментарий исходника

```
@return The custom clock of this director's sequence
```

<a id="sym-1456338"></a>

## ULevelSequenceDirector::GetRootSequenceTime

Source/Runtime/LevelSequence/Public/LevelSequenceDirector.h, строка 49 · prototype

```
FQualifiedFrameTime ULevelSequenceDirector::GetRootSequenceTime() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456078)

Комментарий исходника

```
Get the current time for the outermost (root) sequence
@return The current playback position of the outermost (root) sequence
```

<a id="sym-1456339"></a>

## ULevelSequenceDirector::GetCurrentTime

Source/Runtime/LevelSequence/Public/LevelSequenceDirector.h, строка 56 · prototype

```
FQualifiedFrameTime ULevelSequenceDirector::GetCurrentTime() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456079)

Комментарий исходника

```
Get the current time for this director's sub-sequence (or the root sequence, if this is a root sequence director)
@return The current playback position of this director's sequence
```

<a id="sym-1456340"></a>

## ULevelSequenceDirector::GetBoundObjects

Source/Runtime/LevelSequence/Public/LevelSequenceDirector.h, строка 65 · prototype

```
TArray<UObject * > ULevelSequenceDirector::GetBoundObjects(FMovieSceneObjectBindingID ObjectBinding)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456080)

Комментарий исходника

```
Resolve the bindings inside this sub-sequence that relate to the specified ID
@note: ObjectBinding should be constructed from the same sequence as this Sequence Director's owning Sequence (see the GetSequenceBinding node)

@param ObjectBinding The ID for the object binding inside this sub-sequence or one of its children to resolve
```

<a id="sym-1456341"></a>

## ULevelSequenceDirector::GetBoundObject

Source/Runtime/LevelSequence/Public/LevelSequenceDirector.h, строка 75 · prototype

```
UObject * ULevelSequenceDirector::GetBoundObject(FMovieSceneObjectBindingID ObjectBinding)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456081)

Комментарий исходника

```
Resolve the first valid binding inside this sub-sequence that relates to the specified ID
@note: ObjectBinding should be constructed from the same sequence as this Sequence Director's owning Sequence (see the GetSequenceBinding node)

@param ObjectBinding The ID for the object binding inside this sub-sequence or one of its children to resolve
```

<a id="sym-1456342"></a>

## ULevelSequenceDirector::GetBoundActors

Source/Runtime/LevelSequence/Public/LevelSequenceDirector.h, строка 85 · prototype

```
TArray<AActor * > ULevelSequenceDirector::GetBoundActors(FMovieSceneObjectBindingID ObjectBinding)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456082)

Комментарий исходника

```
Resolve the actor bindings inside this sub-sequence that relate to the specified ID
@note: ObjectBinding should be constructed from the same sequence as this Sequence Director's owning Sequence (see the GetSequenceBinding node)

@param ObjectBinding The ID for the object binding inside this sub-sequence or one of its children to resolve
```

<a id="sym-1456343"></a>

## ULevelSequenceDirector::GetBoundActor

Source/Runtime/LevelSequence/Public/LevelSequenceDirector.h, строка 95 · prototype

```
AActor * ULevelSequenceDirector::GetBoundActor(FMovieSceneObjectBindingID ObjectBinding)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456083)

Комментарий исходника

```
Resolve the first valid Actor binding inside this sub-sequence that relates to the specified ID
@note: ObjectBinding should be constructed from the same sequence as this Sequence Director's owning Sequence (see the GetSequenceBinding node)

@param ObjectBinding The ID for the object binding inside this sub-sequence or one of its children to resolve
```

<a id="sym-1456344"></a>

## ULevelSequenceDirector::GetSequence

Source/Runtime/LevelSequence/Public/LevelSequenceDirector.h, строка 101 · prototype

```
UMovieSceneSequence * ULevelSequenceDirector::GetSequence()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456084)

Комментарий исходника

```
Get the current sequence that this director is playing back within
```

<a id="sym-1456345"></a>

## ULevelSequenceDirector::GetWorld

Source/Runtime/LevelSequence/Public/LevelSequenceDirector.h, строка 105 · prototype

```
UWorld * ULevelSequenceDirector::GetWorld() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456074)

<a id="sym-1456346"></a>

## ULevelSequenceDirector::FindSequenceInstance

Source/Runtime/LevelSequence/Public/LevelSequenceDirector.h, строка 109 · prototype

```
const UE::MovieScene::FSequenceInstance * ULevelSequenceDirector::FindSequenceInstance() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456075)

<a id="sym-1456347"></a>

## ULegacyLevelSequenceDirectorBlueprint::ULegacyLevelSequenceDirectorBlueprint

Source/Runtime/LevelSequence/Public/LevelSequenceDirector.h, строка 144 · function

```
ULegacyLevelSequenceDirectorBlueprint::ULegacyLevelSequenceDirectorBlueprint(const FObjectInitializer & ObjInit)
```

AST · строки 144–148

```
145 Инициализирует — : Super(ObjInit)
147 Записывает в ParentClass значение ULevelSequenceDirector::StaticClass()
```

<a id="sym-1456348"></a>

## FLevelSequenceLegacyObjectReference::Resolve

Source/Runtime/LevelSequence/Public/LevelSequenceLegacyObjectReference.h, строка 24 · prototype

```
UObject * FLevelSequenceLegacyObjectReference::Resolve(UObject * InContext) const
```

Комментарий исходника

```
Resolve this reference within the specified context

@return The object (usually an Actor or an ActorComponent).
```

<a id="sym-1456349"></a>

## operator <<

Source/Runtime/LevelSequence/Public/LevelSequenceLegacyObjectReference.h, строка 29 · function

```
FArchive & operator <<(FArchive & Ar,FLevelSequenceLegacyObjectReference & Ref)
```

Границы Ctags · строки 29–34

```
31 Операция — Ar << Ref.ObjectId
32 Операция — Ar << Ref.ObjectPath
33 Возвращает Ar
```

<a id="sym-1456350"></a>

## FLevelSequenceObjectReferenceMap::Serialize

Source/Runtime/LevelSequence/Public/LevelSequenceLegacyObjectReference.h, строка 53 · prototype

```
bool FLevelSequenceObjectReferenceMap::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456070)

Комментарий исходника

```
Serialization function
```

<a id="sym-1456351"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/LevelSequence/Public/LevelSequencePlayer.h, строка 27 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnLevelSequencePlayerCameraCutEvent,UCameraComponent *,CameraComponent)
```

Явное объявление · строки 27–27

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLevelSequencePlayerCameraCutEvent,UCameraComponent *,CameraComponent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1456352"></a>

## ULevelSequencePlayer::ULevelSequencePlayer

Source/Runtime/LevelSequence/Public/LevelSequencePlayer.h, строка 80 · prototype

```
ULevelSequencePlayer::ULevelSequencePlayer(const FObjectInitializer &)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456112)

<a id="sym-1456353"></a>

## ULevelSequencePlayer::Initialize

Source/Runtime/LevelSequence/Public/LevelSequencePlayer.h, строка 91 · prototype

```
void ULevelSequencePlayer::Initialize(ULevelSequence * InLevelSequence,ULevel * InLevel,const FLevelSequenceCameraSettings & InCameraSettings)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456114)

Комментарий исходника

```
Initialize the player.

@param InLevelSequence The level sequence to play.
@param InLevel The level that the animation is played in.
@param InCameraSettings The desired camera settings
```

<a id="sym-1456354"></a>

## ULevelSequencePlayer::SetSourceActorContext

Source/Runtime/LevelSequence/Public/LevelSequencePlayer.h, строка 93 · prototype

```
void ULevelSequencePlayer::SetSourceActorContext(UWorld * InStreamingWorld,FActorContainerID InContainerID,FTopLevelAssetPath InSourceAssetPath)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456115)

<a id="sym-1456355"></a>

## ULevelSequencePlayer::CreateLevelSequencePlayer

Source/Runtime/LevelSequence/Public/LevelSequencePlayer.h, строка 106 · prototype

```
ULevelSequencePlayer * ULevelSequencePlayer::CreateLevelSequencePlayer(UObject * WorldContextObject,ULevelSequence * LevelSequence,FMovieSceneSequencePlaybackSettings Settings,ALevelSequenceActor * & OutActor)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456113)

Комментарий исходника

```
Create a new level sequence player.

@param WorldContextObject Context object from which to retrieve a UWorld.
@param LevelSequence The level sequence to play.
@param Settings The desired playback settings
@param OutActor The level sequence actor created to play this sequence.
```

<a id="sym-1456356"></a>

## ULevelSequencePlayer::GetActiveCameraComponent

Source/Runtime/LevelSequence/Public/LevelSequencePlayer.h, строка 114 · function

```
UCameraComponent * ULevelSequencePlayer::GetActiveCameraComponent() const
```

Возвращает результат CachedCameraComponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–114

```
114 Возвращает CachedCameraComponent.Get()
```

<a id="sym-1456357"></a>

## ULevelSequencePlayer::GetPlaybackContext

Source/Runtime/LevelSequence/Public/LevelSequencePlayer.h, строка 119 · prototype

```
UObject * ULevelSequencePlayer::GetPlaybackContext() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456125)

Комментарий исходника

```
IMovieScenePlayer interface
```

<a id="sym-1456358"></a>

## ULevelSequencePlayer::GetEventContexts

Source/Runtime/LevelSequence/Public/LevelSequencePlayer.h, строка 120 · prototype

```
TArray<UObject * > ULevelSequencePlayer::GetEventContexts() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456126)

<a id="sym-1456359"></a>

## ULevelSequencePlayer::RewindForReplay

Source/Runtime/LevelSequence/Public/LevelSequencePlayer.h, строка 122 · prototype

```
void ULevelSequencePlayer::RewindForReplay()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456132)

<a id="sym-1456360"></a>

## ULevelSequencePlayer::ResolveBoundObjects

Source/Runtime/LevelSequence/Public/LevelSequencePlayer.h, строка 128 · prototype

```
void ULevelSequencePlayer::ResolveBoundObjects(UE::UniversalObjectLocator::FResolveParams & ResolveParams,const FGuid & InBindingId,FMovieSceneSequenceID SequenceID,UMovieSceneSequence & Sequence,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456116)

<a id="sym-1456361"></a>

## ULevelSequencePlayer::InitializeRootInstance

Source/Runtime/LevelSequence/Public/LevelSequencePlayer.h, строка 129 · prototype

```
void ULevelSequencePlayer::InitializeRootInstance(TSharedRef<UE::MovieScene::FSharedPlaybackState> NewSharedPlaybackState)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456128)

<a id="sym-1456362"></a>

## ULevelSequencePlayer::CanPlay

Source/Runtime/LevelSequence/Public/LevelSequencePlayer.h, строка 132 · prototype

```
bool ULevelSequencePlayer::CanPlay() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456117)

Комментарий исходника

```
~ UMovieSceneSequencePlayer interface
```

<a id="sym-1456363"></a>

## ULevelSequencePlayer::OnStartedPlaying

Source/Runtime/LevelSequence/Public/LevelSequencePlayer.h, строка 133 · prototype

```
void ULevelSequencePlayer::OnStartedPlaying()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456118)

<a id="sym-1456364"></a>

## ULevelSequencePlayer::OnStopped

Source/Runtime/LevelSequence/Public/LevelSequencePlayer.h, строка 134 · prototype

```
void ULevelSequencePlayer::OnStopped()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456119)

<a id="sym-1456365"></a>

## ULevelSequencePlayer::UpdateMovieSceneInstance

Source/Runtime/LevelSequence/Public/LevelSequencePlayer.h, строка 135 · prototype

```
void ULevelSequencePlayer::UpdateMovieSceneInstance(FMovieSceneEvaluationRange InRange,EMovieScenePlayerStatus::Type PlayerStatus,const FMovieSceneUpdateArgs & Args)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456120)

<a id="sym-1456366"></a>

## ULevelSequencePlayer::ShouldUpdateCameraCut

Source/Runtime/LevelSequence/Public/LevelSequencePlayer.h, строка 138 · prototype

```
bool ULevelSequencePlayer::ShouldUpdateCameraCut()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456121)

Комментарий исходника

```
~ FCameraCutPlaybackCapability interface
```

<a id="sym-1456367"></a>

## ULevelSequencePlayer::GetCameraBlendPlayRate

Source/Runtime/LevelSequence/Public/LevelSequencePlayer.h, строка 139 · prototype

```
float ULevelSequencePlayer::GetCameraBlendPlayRate()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456122)

<a id="sym-1456368"></a>

## ULevelSequencePlayer::GetAspectRatioAxisConstraintOverride

Source/Runtime/LevelSequence/Public/LevelSequencePlayer.h, строка 140 · prototype

```
TOptional<EAspectRatioAxisConstraint> ULevelSequencePlayer::GetAspectRatioAxisConstraintOverride()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456123)

<a id="sym-1456369"></a>

## ULevelSequencePlayer::OnCameraCutUpdated

Source/Runtime/LevelSequence/Public/LevelSequencePlayer.h, строка 141 · prototype

```
void ULevelSequencePlayer::OnCameraCutUpdated(const UE::MovieScene::FOnCameraCutUpdatedParams & Params)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456124)

<a id="sym-1456370"></a>

## ULevelSequencePlayer::GetEventContexts

Source/Runtime/LevelSequence/Public/LevelSequencePlayer.h, строка 146 · prototype

```
void ULevelSequencePlayer::GetEventContexts(UWorld & InWorld,TArray<UObject * > & OutContexts)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456127)

Комментарий исходника

```
Populate the specified array with any given event contexts for the specified world
```

<a id="sym-1456371"></a>

## ULevelSequencePlayer::TakeFrameSnapshot

Source/Runtime/LevelSequence/Public/LevelSequencePlayer.h, строка 149 · prototype

```
void ULevelSequencePlayer::TakeFrameSnapshot(FLevelSequencePlayerSnapshot & OutSnapshot) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456130)

Комментарий исходника

```
Take a snapshot of the current state of this player
```

<a id="sym-1456372"></a>

## ULevelSequencePlayer::SetSnapshotOffsetFrames

Source/Runtime/LevelSequence/Public/LevelSequencePlayer.h, строка 152 · function

```
void ULevelSequencePlayer::SetSnapshotOffsetFrames(int32 InFrameOffset)
```

AST · строки 152–152

```
152 Записывает в SnapshotOffsetTime значение TOptional<int32>(InFrameOffset)
```

<a id="sym-1456373"></a>

## ULevelSequencePlayer::EnableCinematicMode

Source/Runtime/LevelSequence/Public/LevelSequencePlayer.h, строка 156 · prototype

```
void ULevelSequencePlayer::EnableCinematicMode(bool bEnable)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456131)

<a id="sym-1456374"></a>

## ULevelSequencePlayer::InitializeLevelSequenceRootInstance

Source/Runtime/LevelSequence/Public/LevelSequencePlayer.h, строка 158 · prototype

```
void ULevelSequencePlayer::InitializeLevelSequenceRootInstance(TSharedRef<UE::MovieScene::FSharedPlaybackState> NewSharedPlaybackState)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456129)

<a id="sym-1456375"></a>

## ULevelSequenceProjectSettings::ULevelSequenceProjectSettings

Source/Runtime/LevelSequence/Public/LevelSequenceProjectSettings.h, строка 21 · prototype

```
UE_API ULevelSequenceProjectSettings::ULevelSequenceProjectSettings()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456133)

<a id="sym-1456376"></a>

## ULevelSequenceProjectSettings::PostInitProperties

Source/Runtime/LevelSequence/Public/LevelSequenceProjectSettings.h, строка 35 · prototype

```
UE_API void ULevelSequenceProjectSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456134)

<a id="sym-1456377"></a>

## ULevelSequenceProjectSettings::PostEditChangeProperty

Source/Runtime/LevelSequence/Public/LevelSequenceProjectSettings.h, строка 37 · prototype

```
UE_API void ULevelSequenceProjectSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456135)

<a id="sym-1456378"></a>

## ULevelSequenceShotMetaDataLibrary::GetIsNoGood

Source/Runtime/LevelSequence/Public/LevelSequenceShotMetaDataLibrary.h, строка 29 · prototype

```
UE_API bool ULevelSequenceShotMetaDataLibrary::GetIsNoGood(const ULevelSequence * InLevelSequence,bool & bOutNoGood)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456138)

Комментарий исходника

```
Gets whether the user has marked this shot as no good.
@return Whether the value was set by the user.
```

<a id="sym-1456379"></a>

## ULevelSequenceShotMetaDataLibrary::GetIsFlagged

Source/Runtime/LevelSequence/Public/LevelSequenceShotMetaDataLibrary.h, строка 35 · prototype

```
UE_API bool ULevelSequenceShotMetaDataLibrary::GetIsFlagged(const ULevelSequence * InLevelSequence,bool & bOutIsFlagged)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456139)

Комментарий исходника

```
Gets whether this was flagged by a user.
@return Whether the value was set by the user.
```

<a id="sym-1456380"></a>

## ULevelSequenceShotMetaDataLibrary::GetIsRecorded

Source/Runtime/LevelSequence/Public/LevelSequenceShotMetaDataLibrary.h, строка 41 · prototype

```
UE_API bool ULevelSequenceShotMetaDataLibrary::GetIsRecorded(const ULevelSequence * InLevelSequence,bool & bOutIsRecorded)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456140)

Комментарий исходника

```
Gets whether this was recorded.
@return Whether the value was set.
```

<a id="sym-1456381"></a>

## ULevelSequenceShotMetaDataLibrary::GetIsSubSequence

Source/Runtime/LevelSequence/Public/LevelSequenceShotMetaDataLibrary.h, строка 47 · prototype

```
UE_API bool ULevelSequenceShotMetaDataLibrary::GetIsSubSequence(const ULevelSequence * InLevelSequence,bool & bOutIsSubSequence)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456141)

Комментарий исходника

```
Gets whether this was recorded as a subsequence.
@return Whether the value was set.
```

<a id="sym-1456382"></a>

## ULevelSequenceShotMetaDataLibrary::GetFavoriteRating

Source/Runtime/LevelSequence/Public/LevelSequenceShotMetaDataLibrary.h, строка 53 · prototype

```
UE_API bool ULevelSequenceShotMetaDataLibrary::GetFavoriteRating(const ULevelSequence * InLevelSequence,int32 & OutFavoriteRating)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456142)

Комментарий исходника

```
Gets the favorite rating. The favorite rating is like a star rating, usually 1-3 if it was rated.
@return Whether the value was set by the user.
```

<a id="sym-1456383"></a>

## ULevelSequenceShotMetaDataLibrary::HasIsNoGood

Source/Runtime/LevelSequence/Public/LevelSequenceShotMetaDataLibrary.h, строка 57 · prototype

```
UE_API bool ULevelSequenceShotMetaDataLibrary::HasIsNoGood(const ULevelSequence * InLevelSequence)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456143)

Комментарий исходника

```
@return Whether the user has ever set a value for this property.
```

<a id="sym-1456384"></a>

## ULevelSequenceShotMetaDataLibrary::HasIsFlagged

Source/Runtime/LevelSequence/Public/LevelSequenceShotMetaDataLibrary.h, строка 60 · prototype

```
UE_API bool ULevelSequenceShotMetaDataLibrary::HasIsFlagged(const ULevelSequence * InLevelSequence)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456144)

Комментарий исходника

```
@return Whether the user has ever set a value for this property.
```

<a id="sym-1456385"></a>

## ULevelSequenceShotMetaDataLibrary::HasIsRecorded

Source/Runtime/LevelSequence/Public/LevelSequenceShotMetaDataLibrary.h, строка 63 · prototype

```
UE_API bool ULevelSequenceShotMetaDataLibrary::HasIsRecorded(const ULevelSequence * InLevelSequence)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456145)

Комментарий исходника

```
@return Whether IsRecorded has been set.
```

<a id="sym-1456386"></a>

## ULevelSequenceShotMetaDataLibrary::HasIsSubSequence

Source/Runtime/LevelSequence/Public/LevelSequenceShotMetaDataLibrary.h, строка 66 · prototype

```
UE_API bool ULevelSequenceShotMetaDataLibrary::HasIsSubSequence(const ULevelSequence * InLevelSequence)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456146)

Комментарий исходника

```
@return Whether IsSubSequence has been set.
```

<a id="sym-1456387"></a>

## ULevelSequenceShotMetaDataLibrary::HasFavoriteRating

Source/Runtime/LevelSequence/Public/LevelSequenceShotMetaDataLibrary.h, строка 69 · prototype

```
UE_API bool ULevelSequenceShotMetaDataLibrary::HasFavoriteRating(const ULevelSequence * InLevelSequence)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456147)

Комментарий исходника

```
@return Whether the user has ever set a value for this property.
```

<a id="sym-1456388"></a>

## ULevelSequenceShotMetaDataLibrary::SetIsNoGood

Source/Runtime/LevelSequence/Public/LevelSequenceShotMetaDataLibrary.h, строка 73 · prototype

```
UE_API void ULevelSequenceShotMetaDataLibrary::SetIsNoGood(ULevelSequence * InLevelSequence,bool bInIsNoGood)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456148)

Комментарий исходника

```
Sets whether the user has marked this shot as no good.
```

<a id="sym-1456389"></a>

## ULevelSequenceShotMetaDataLibrary::SetIsFlagged

Source/Runtime/LevelSequence/Public/LevelSequenceShotMetaDataLibrary.h, строка 76 · prototype

```
UE_API void ULevelSequenceShotMetaDataLibrary::SetIsFlagged(ULevelSequence * InLevelSequence,bool bInIsFlagged)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456149)

Комментарий исходника

```
Sets whether this was flagged by a user.
```

<a id="sym-1456390"></a>

## ULevelSequenceShotMetaDataLibrary::SetIsRecorded

Source/Runtime/LevelSequence/Public/LevelSequenceShotMetaDataLibrary.h, строка 79 · prototype

```
UE_API void ULevelSequenceShotMetaDataLibrary::SetIsRecorded(ULevelSequence * InLevelSequence,bool bInIsRecorded)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456150)

Комментарий исходника

```
Sets whether this sequence was recorded.
```

<a id="sym-1456391"></a>

## ULevelSequenceShotMetaDataLibrary::SetIsSubSequence

Source/Runtime/LevelSequence/Public/LevelSequenceShotMetaDataLibrary.h, строка 82 · prototype

```
UE_API void ULevelSequenceShotMetaDataLibrary::SetIsSubSequence(ULevelSequence * InLevelSequence,bool bInIsSubSequence)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456151)

Комментарий исходника

```
Sets whether this is a subsequence.
```

<a id="sym-1456392"></a>

## ULevelSequenceShotMetaDataLibrary::SetFavoriteRating

Source/Runtime/LevelSequence/Public/LevelSequenceShotMetaDataLibrary.h, строка 85 · prototype

```
UE_API void ULevelSequenceShotMetaDataLibrary::SetFavoriteRating(ULevelSequence * InLevelSequence,int32 InFavoriteRating)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456152)

Комментарий исходника

```
Sets the favorite rating. The favorite rating is like a star rating, usually 1-3 if it was rated.
```

<a id="sym-1456393"></a>

## ULevelSequenceShotMetaDataLibrary::ClearIsNoGood

Source/Runtime/LevelSequence/Public/LevelSequenceShotMetaDataLibrary.h, строка 89 · prototype

```
UE_API void ULevelSequenceShotMetaDataLibrary::ClearIsNoGood(ULevelSequence * InLevelSequence)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456153)

Комментарий исходника

```
Clear the IsNoGood flag.
```

<a id="sym-1456394"></a>

## ULevelSequenceShotMetaDataLibrary::ClearIsFlagged

Source/Runtime/LevelSequence/Public/LevelSequenceShotMetaDataLibrary.h, строка 92 · prototype

```
UE_API void ULevelSequenceShotMetaDataLibrary::ClearIsFlagged(ULevelSequence * InLevelSequence)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456154)

Комментарий исходника

```
Clear IsFlagged flag.
```

<a id="sym-1456395"></a>

## ULevelSequenceShotMetaDataLibrary::ClearIsRecorded

Source/Runtime/LevelSequence/Public/LevelSequenceShotMetaDataLibrary.h, строка 95 · prototype

```
UE_API void ULevelSequenceShotMetaDataLibrary::ClearIsRecorded(ULevelSequence * InLevelSequence)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456155)

Комментарий исходника

```
Clear IsRecorded flag.
```

<a id="sym-1456396"></a>

## ULevelSequenceShotMetaDataLibrary::ClearIsSubSequence

Source/Runtime/LevelSequence/Public/LevelSequenceShotMetaDataLibrary.h, строка 98 · prototype

```
UE_API void ULevelSequenceShotMetaDataLibrary::ClearIsSubSequence(ULevelSequence * InLevelSequence)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456156)

Комментарий исходника

```
Clear IsSubSequence flag.
```

<a id="sym-1456397"></a>

## ULevelSequenceShotMetaDataLibrary::ClearFavoriteRating

Source/Runtime/LevelSequence/Public/LevelSequenceShotMetaDataLibrary.h, строка 101 · prototype

```
UE_API void ULevelSequenceShotMetaDataLibrary::ClearFavoriteRating(ULevelSequence * InLevelSequence)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456157)

Комментарий исходника

```
Clears the favorite rating.
```

<a id="sym-1456398"></a>

## ULevelSequenceShotMetaDataLibrary::GetIsNoGoodAssetTag

Source/Runtime/LevelSequence/Public/LevelSequenceShotMetaDataLibrary.h, строка 105 · prototype

```
UE_API FName ULevelSequenceShotMetaDataLibrary::GetIsNoGoodAssetTag()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456158)

Комментарий исходника

```
@return The asset tag for the IsNoGood value.
```

<a id="sym-1456399"></a>

## ULevelSequenceShotMetaDataLibrary::GetIsFlaggedAssetTag

Source/Runtime/LevelSequence/Public/LevelSequenceShotMetaDataLibrary.h, строка 108 · prototype

```
UE_API FName ULevelSequenceShotMetaDataLibrary::GetIsFlaggedAssetTag()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456159)

Комментарий исходника

```
@return The asset tag for the IsFlagged value.
```

<a id="sym-1456400"></a>

## ULevelSequenceShotMetaDataLibrary::GetIsRecordedAssetTag

Source/Runtime/LevelSequence/Public/LevelSequenceShotMetaDataLibrary.h, строка 111 · prototype

```
UE_API FName ULevelSequenceShotMetaDataLibrary::GetIsRecordedAssetTag()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456160)

Комментарий исходника

```
@return The asset tag for the IsRecorded value.
```

<a id="sym-1456401"></a>

## ULevelSequenceShotMetaDataLibrary::GetIsSubSequenceAssetTag

Source/Runtime/LevelSequence/Public/LevelSequenceShotMetaDataLibrary.h, строка 114 · prototype

```
UE_API FName ULevelSequenceShotMetaDataLibrary::GetIsSubSequenceAssetTag()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456161)

Комментарий исходника

```
@return The asset tag for the IsSubSequence value.
```

<a id="sym-1456402"></a>

## ULevelSequenceShotMetaDataLibrary::GetFavoriteRatingAssetTag

Source/Runtime/LevelSequence/Public/LevelSequenceShotMetaDataLibrary.h, строка 117 · prototype

```
UE_API FName ULevelSequenceShotMetaDataLibrary::GetFavoriteRatingAssetTag()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456162)

Комментарий исходника

```
@return The asset tag for the FavoriteRating value.
```

<a id="sym-1456403"></a>

## ULevelSequenceShotMetaDataLibrary::GetIsNoGoodByAssetData

Source/Runtime/LevelSequence/Public/LevelSequenceShotMetaDataLibrary.h, строка 124 · prototype

```
UE_API bool ULevelSequenceShotMetaDataLibrary::GetIsNoGoodByAssetData(const FAssetData & InAssetData,bool & bOutNoGood)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456163)

Комментарий исходника

```
Gets whether the user has marked this shot as no good.
@return Whether the value was set by the user.
```

<a id="sym-1456404"></a>

## ULevelSequenceShotMetaDataLibrary::GetIsFlaggedByAssetData

Source/Runtime/LevelSequence/Public/LevelSequenceShotMetaDataLibrary.h, строка 130 · prototype

```
UE_API bool ULevelSequenceShotMetaDataLibrary::GetIsFlaggedByAssetData(const FAssetData & InAssetData,bool & bOutIsFlagged)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456164)

Комментарий исходника

```
Gets whether this was flagged by a user.
@return Whether the value was set by the user.
```

<a id="sym-1456405"></a>

## ULevelSequenceShotMetaDataLibrary::GetIsRecordedByAssetData

Source/Runtime/LevelSequence/Public/LevelSequenceShotMetaDataLibrary.h, строка 136 · prototype

```
UE_API bool ULevelSequenceShotMetaDataLibrary::GetIsRecordedByAssetData(const FAssetData & InAssetData,bool & bOutIsRecorded)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456165)

Комментарий исходника

```
Gets whether this was recorded.
@return Whether the value was set by the user.
```

<a id="sym-1456406"></a>

## ULevelSequenceShotMetaDataLibrary::GetIsSubSequenceByAssetData

Source/Runtime/LevelSequence/Public/LevelSequenceShotMetaDataLibrary.h, строка 142 · prototype

```
UE_API bool ULevelSequenceShotMetaDataLibrary::GetIsSubSequenceByAssetData(const FAssetData & InAssetData,bool & bOutIsSubSequence)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456166)

Комментарий исходника

```
Gets whether this was recorded as a sub sequence.
@return Whether the value was set by the user.
```

<a id="sym-1456407"></a>

## ULevelSequenceShotMetaDataLibrary::GetFavoriteRatingByAssetData

Source/Runtime/LevelSequence/Public/LevelSequenceShotMetaDataLibrary.h, строка 148 · prototype

```
UE_API bool ULevelSequenceShotMetaDataLibrary::GetFavoriteRatingByAssetData(const FAssetData & InAssetData,int32 & OutFavoriteRating)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456167)

Комментарий исходника

```
Gets the favorite rating. The favorite rating is like a star rating, usually 1-3 if it was rated.
@return Whether the value was set by the user.
```

<a id="sym-1456408"></a>

## ULevelSequenceShotMetaDataLibrary::HasIsNoGoodByAssetData

Source/Runtime/LevelSequence/Public/LevelSequenceShotMetaDataLibrary.h, строка 152 · prototype

```
UE_API bool ULevelSequenceShotMetaDataLibrary::HasIsNoGoodByAssetData(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456168)

Комментарий исходника

```
@return Whether the user has ever set a value for this property.
```

<a id="sym-1456409"></a>

## ULevelSequenceShotMetaDataLibrary::HasIsFlaggedByAssetData

Source/Runtime/LevelSequence/Public/LevelSequenceShotMetaDataLibrary.h, строка 155 · prototype

```
UE_API bool ULevelSequenceShotMetaDataLibrary::HasIsFlaggedByAssetData(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456169)

Комментарий исходника

```
@return Whether the user has ever set a value for this property.
```

<a id="sym-1456410"></a>

## ULevelSequenceShotMetaDataLibrary::HasIsRecordedByAssetData

Source/Runtime/LevelSequence/Public/LevelSequenceShotMetaDataLibrary.h, строка 158 · prototype

```
UE_API bool ULevelSequenceShotMetaDataLibrary::HasIsRecordedByAssetData(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456170)

Комментарий исходника

```
@return Whether the user has ever set a value for this property.
```

<a id="sym-1456411"></a>

## ULevelSequenceShotMetaDataLibrary::HasIsSubSequenceByAssetData

Source/Runtime/LevelSequence/Public/LevelSequenceShotMetaDataLibrary.h, строка 161 · prototype

```
UE_API bool ULevelSequenceShotMetaDataLibrary::HasIsSubSequenceByAssetData(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456171)

Комментарий исходника

```
@return Whether the user has ever set a value for this property.
```

<a id="sym-1456412"></a>

## ULevelSequenceShotMetaDataLibrary::HasFavoriteRatingByAssetData

Source/Runtime/LevelSequence/Public/LevelSequenceShotMetaDataLibrary.h, строка 164 · prototype

```
UE_API bool ULevelSequenceShotMetaDataLibrary::HasFavoriteRatingByAssetData(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456172)

Комментарий исходника

```
@return Whether the user has ever set a value for this property.
```

<a id="sym-1456413"></a>

## FLevelSequenceSpawnRegister::FLevelSequenceSpawnRegister

Source/Runtime/LevelSequence/Public/LevelSequenceSpawnRegister.h, строка 23 · prototype

```
FLevelSequenceSpawnRegister::FLevelSequenceSpawnRegister()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456173)

<a id="sym-1456414"></a>

## FLevelSequenceSpawnRegister::FLevelSequenceSpawnRegister

Source/Runtime/LevelSequence/Public/LevelSequenceSpawnRegister.h, строка 24 · prototype

```
FLevelSequenceSpawnRegister::FLevelSequenceSpawnRegister(const FLevelSequenceSpawnRegister &)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456174)

<a id="sym-1456415"></a>

## FLevelSequenceSpawnRegister::~FLevelSequenceSpawnRegister

Source/Runtime/LevelSequence/Public/LevelSequenceSpawnRegister.h, строка 25 · prototype

```
FLevelSequenceSpawnRegister::~FLevelSequenceSpawnRegister()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456175)

<a id="sym-1456416"></a>

## FLevelSequenceSpawnRegister::SpawnObject

Source/Runtime/LevelSequence/Public/LevelSequenceSpawnRegister.h, строка 29 · prototype

```
UObject * FLevelSequenceSpawnRegister::SpawnObject(FMovieSceneSpawnable & Spawnable,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456176)

Комментарий исходника

```
~ FMovieSceneSpawnRegister interface
```

<a id="sym-1456417"></a>

## FLevelSequenceSpawnRegister::DestroySpawnedObject

Source/Runtime/LevelSequence/Public/LevelSequenceSpawnRegister.h, строка 30 · prototype

```
void FLevelSequenceSpawnRegister::DestroySpawnedObject(UObject & Object,UMovieSceneSpawnableBindingBase * CustomSpawnableBinding)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456177)

<a id="sym-1456418"></a>

## FLevelSequenceSpawnRegister::CanSpawnObject

Source/Runtime/LevelSequence/Public/LevelSequenceSpawnRegister.h, строка 33 · prototype

```
bool FLevelSequenceSpawnRegister::CanSpawnObject(UClass * InClass) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456178)

<a id="sym-1456419"></a>

## ALevelSequenceMediaController::ALevelSequenceMediaController

Source/Runtime/LevelSequence/Public/SequenceMediaController.h, строка 29 · prototype

```
ALevelSequenceMediaController::ALevelSequenceMediaController(const FObjectInitializer & Init)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456179)

<a id="sym-1456420"></a>

## ALevelSequenceMediaController::Play

Source/Runtime/LevelSequence/Public/SequenceMediaController.h, строка 32 · prototype

```
void ALevelSequenceMediaController::Play()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456182)

<a id="sym-1456421"></a>

## ALevelSequenceMediaController::GetMediaComponent

Source/Runtime/LevelSequence/Public/SequenceMediaController.h, строка 38 · function

```
UMediaComponent * ALevelSequenceMediaController::GetMediaComponent() const
```

AST · строки 38–41

```
40 Возвращает MediaComponent
```

<a id="sym-1456422"></a>

## ALevelSequenceMediaController::GetSequence

Source/Runtime/LevelSequence/Public/SequenceMediaController.h, строка 47 · function

```
ALevelSequenceActor * ALevelSequenceMediaController::GetSequence() const
```

AST · строки 47–50

```
49 Возвращает Sequence
```

<a id="sym-1456423"></a>

## ALevelSequenceMediaController::SynchronizeToServer

Source/Runtime/LevelSequence/Public/SequenceMediaController.h, строка 56 · prototype

```
void ALevelSequenceMediaController::SynchronizeToServer(float DesyncThresholdSeconds=2.f)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456183)

Комментарий исходника

```
Forcibly synchronize the sequence to the server's position if it has diverged by more than the specified threshold
```

<a id="sym-1456424"></a>

## ALevelSequenceMediaController::Client_Play

Source/Runtime/LevelSequence/Public/SequenceMediaController.h, строка 60 · prototype

```
void ALevelSequenceMediaController::Client_Play()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456184)

<a id="sym-1456425"></a>

## ALevelSequenceMediaController::Client_ConditionallyForceTime

Source/Runtime/LevelSequence/Public/SequenceMediaController.h, строка 62 · prototype

```
void ALevelSequenceMediaController::Client_ConditionallyForceTime(float DesyncThresholdSeconds)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456185)

<a id="sym-1456426"></a>

## ALevelSequenceMediaController::GetLifetimeReplicatedProps

Source/Runtime/LevelSequence/Public/SequenceMediaController.h, строка 66 · prototype

```
void ALevelSequenceMediaController::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456180)

<a id="sym-1456427"></a>

## ALevelSequenceMediaController::OnTick

Source/Runtime/LevelSequence/Public/SequenceMediaController.h, строка 70 · prototype

```
void ALevelSequenceMediaController::OnTick(float DeltaSeconds,float InPlayRate)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456187)

<a id="sym-1456428"></a>

## ALevelSequenceMediaController::OnStartPlaying

Source/Runtime/LevelSequence/Public/SequenceMediaController.h, строка 71 · prototype

```
void ALevelSequenceMediaController::OnStartPlaying(const FQualifiedFrameTime & InStartTime)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456186)

<a id="sym-1456429"></a>

## ALevelSequenceMediaController::OnStopPlaying

Source/Runtime/LevelSequence/Public/SequenceMediaController.h, строка 72 · prototype

```
void ALevelSequenceMediaController::OnStopPlaying(const FQualifiedFrameTime & InStopTime)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456188)

<a id="sym-1456430"></a>

## ALevelSequenceMediaController::OnRequestCurrentTime

Source/Runtime/LevelSequence/Public/SequenceMediaController.h, строка 73 · prototype

```
FFrameTime ALevelSequenceMediaController::OnRequestCurrentTime(const FQualifiedFrameTime & InCurrentTime,float InPlayRate)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456189)

<a id="sym-1456431"></a>

## ALevelSequenceMediaController::OnRep_ServerStartTimeSeconds

Source/Runtime/LevelSequence/Public/SequenceMediaController.h, строка 78 · prototype

```
void ALevelSequenceMediaController::OnRep_ServerStartTimeSeconds()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456181)

<a id="sym-1456432"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.cpp, строка 16 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAudioMixerSDL,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1456433"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY(LogAudioMixerSDL)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1456434"></a>

## Audio::OnBufferEndWrapper

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.cpp, строка 23 · function

```
void SDLCALL Audio::OnBufferEndWrapper(void * UserData,SDL_AudioStream * Stream,int AdditionalAmount,int TotalAmount)
```

AST · строки 23–38

```
25 Если (AdditionalAmount > 0)
27   Объявляет — FMixerPlatformSDL* MixerPlatform = (FMixerPlatformSDL*)UserData;
28   Объявляет — int OutputBufferByteLength = MixerPlatform->GetOutputBufferByteLength();
30   Объявляет — Uint8* Data = SDL_stack_alloc(Uint8, OutputBufferByteLength);
31   Если (Data)
33     Вызывает MixerPlatform->HandleOnBufferEnd(Data, OutputBufferByteLength)
34     Вызывает SDL_PutAudioStreamData(Stream, Data, OutputBufferByteLength)
35     Вызывает SDL_stack_free(data)
```

<a id="sym-1456435"></a>

## Audio::FMixerPlatformSDL::FMixerPlatformSDL

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.cpp, строка 40 · function

```
Audio::FMixerPlatformSDL::FMixerPlatformSDL()
```

AST · строки 40–48

```
41 Инициализирует — : AudioDeviceID(INDEX_NONE) , AudioStream(nullptr) , OutputBuffer(nullptr) , OutputBufferByteLength(0) , bSuspended(false) , bInitialized(false)
47 Пустое тело функции.
```

<a id="sym-1456436"></a>

## Audio::FMixerPlatformSDL::~FMixerPlatformSDL

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.cpp, строка 50 · function

```
Audio::FMixerPlatformSDL::~FMixerPlatformSDL()
```

AST · строки 50–56

```
52 Если (bInitialized)
54   Вызывает TeardownHardware()
```

<a id="sym-1456437"></a>

## Audio::FMixerPlatformSDL::InitializeHardware

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.cpp, строка 58 · function

```
bool Audio::FMixerPlatformSDL::InitializeHardware()
```

AST · строки 58–93

```
60 Если (bInitialized)
62   Вызывает UE_LOGF(LogAudioMixerSDL, Error, "SDL Audio already initialized.")
63   Возвращает false
67 Если (FParse::Param(FCommandLine::Get(), TEXT("RenderOffScreen")) && !getenv("SDL_AUDIODRIVER"))
69   Вызывает UE_LOGF(LogAudioMixerSDL, Log, "Hinting SDL to use 'dummy' audio driver.")
70   Вызывает SDL_SetHint(SDL_HINT_AUDIO_DRIVER, "dummy")
74 Объявляет — int32 Result = SDL_InitSubSystem(SDL_INIT_AUDIO);
75 Если (Result < 0)
77   Вызывает UE_LOGF(LogAudioMixerSDL, Error, "SDL_InitSubSystem create failed: %d", Result)
78   Возвращает false
81 Объявляет — const char* DriverName = SDL_GetCurrentAudioDriver();
82 Вызывает UE_LOGF(LogAudioMixerSDL, Display, "Initialized SDL using %ls platform API backend.", ANSI_TO_TCHAR(DriverName))
84 Если (IAudioMixer::ShouldRecycleThreads())
88   Вызывает CreateNullDeviceThread([] {}, 1.0f, true)
91 Записывает в bInitialized значение true
92 Возвращает true
```

<a id="sym-1456438"></a>

## Audio::FMixerPlatformSDL::InitializeHardware::__anonbe3db29a0102

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.cpp, строка 88 · function

```
Audio::FMixerPlatformSDL::InitializeHardware::__anonbe3db29a0102
```

Лямбда AST · строки 88–88

```
88 Захват лямбды — []
88 Пустое тело функции.
```

<a id="sym-1456439"></a>

## Audio::FMixerPlatformSDL::TeardownHardware

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.cpp, строка 95 · function

```
bool Audio::FMixerPlatformSDL::TeardownHardware()
```

AST · строки 95–110

```
97 Если (!bInitialized)
99   Возвращает true
102 Вызывает StopAudioStream()
103 Вызывает CloseAudioStream()
106 Вызывает SDL_QuitSubSystem(SDL_INIT_AUDIO)
107 Записывает в bInitialized значение false
109 Возвращает true
```

<a id="sym-1456440"></a>

## Audio::FMixerPlatformSDL::IsInitialized

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.cpp, строка 112 · function

```
bool Audio::FMixerPlatformSDL::IsInitialized() const
```

AST · строки 112–115

```
114 Возвращает bInitialized
```

<a id="sym-1456441"></a>

## Audio::FMixerPlatformSDL::GetNumOutputDevices

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.cpp, строка 117 · function

```
bool Audio::FMixerPlatformSDL::GetNumOutputDevices(uint32 & OutNumOutputDevices)
```

AST · строки 117–130

```
119 Если (!bInitialized)
121   Вызывает UE_LOGF(LogAudioMixerSDL, Error, "SDL3 Audio is not initialized.")
122   Возвращает false
125 Объявляет — int NumDevices = 0;
126 Объявляет — SDL_AudioDeviceID* Devices = SDL_GetAudioPlaybackDevices(&NumDevices);
127 Записывает в OutNumOutputDevices значение NumDevices
128 Вызывает SDL_free(Devices)
129 Возвращает true
```

<a id="sym-1456442"></a>

## Audio::FMixerPlatformSDL::GetOutputDeviceInfo

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.cpp, строка 132 · function

```
bool Audio::FMixerPlatformSDL::GetOutputDeviceInfo(const uint32 InDeviceID,FAudioPlatformDeviceInfo & OutInfo)
```

AST · строки 132–181

```
134 Объявляет — FAudioPlatformSettings PlatformSettings = GetPlatformSettings();
135 Записывает в AudioSpec значение { GetPlatformAudioFormat(), GetPlatformChannels(), PlatformSettings.SampleRate }
137 Объявляет — FString DeviceName;
138 Объявляет — int NumDevices = 0;
139 Объявляет — SDL_AudioDeviceID* Devices = SDL_GetAudioPlaybackDevices(&NumDevices);
141 Если (NumDevices)
143   Объявляет — SDL_AudioDeviceID DevId;
145   Если (InDeviceID != AUDIO_MIXER_DEFAULT_DEVICE_INDEX)
147     Записывает в DevId значение Devices[InDeviceID]
149   Иначе
151     Записывает в DevId значение SDL_AUDIO_DEVICE_DEFAULT_PLAYBACK
154   Объявляет — const char* AudioDeviceName = nullptr;
156   Записывает в AudioDeviceName значение SDL_GetAudioDeviceName(DevId)
157   Записывает в DeviceName значение ANSI_TO_TCHAR(AudioDeviceName)
159   Вызывает SDL_free(Devices)
160   Записывает в Devices значение nullptr
167 Записывает в OutInfo.DeviceId значение DeviceName
168 Записывает в OutInfo.Name значение DeviceName
169 Записывает в OutInfo.SampleRate значение PlatformSettings.SampleRate
170 Записывает в OutInfo.Format значение GetAudioStreamFormat()
171 Записывает в OutInfo.NumChannels значение FMath::Min<int32>(static_cast<int32>(GetPlatformChannels()), AUDIO_MIXER_MAX_OUTPUT_CHANNELS)
174 Вызывает OutInfo.OutputChannelArray.Reset()
175 Цикл — for (int32 i = 0; i < OutInfo.NumChannels; ++i)
177   Вызывает OutInfo.OutputChannelArray.Add(EAudioMixerChannel::Type(i))
180 Возвращает true
```

<a id="sym-1456443"></a>

## Audio::FMixerPlatformSDL::GetDefaultOutputDeviceIndex

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.cpp, строка 183 · function

```
bool Audio::FMixerPlatformSDL::GetDefaultOutputDeviceIndex(uint32 & OutDefaultDeviceIndex) const
```

AST · строки 183–188

```
186 Записывает в OutDefaultDeviceIndex значение AUDIO_MIXER_DEFAULT_DEVICE_INDEX
187 Возвращает true
```

<a id="sym-1456444"></a>

## Audio::FMixerPlatformSDL::OpenAudioStream

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.cpp, строка 190 · function

```
bool Audio::FMixerPlatformSDL::OpenAudioStream(const FAudioMixerOpenStreamParams & Params)
```

AST · строки 190–275

```
192 Если (!bInitialized || AudioStreamInfo.StreamState != EAudioOutputStreamState::Closed)
194   Возвращает false
197 Объявляет — int NumOutputDevices = 0;
198 Объявляет — SDL_AudioDeviceID* Devices = SDL_GetAudioPlaybackDevices(&NumOutputDevices);
199 Если (!Devices || NumOutputDevices == 0)
201   Возвращает false
204 Записывает в OpenStreamParams значение Params
206 Если (OpenStreamParams.OutputDeviceIndex!= AUDIO_MIXER_DEFAULT_DEVICE_INDEX)
208   Записывает в AudioDeviceID значение Devices[OpenStreamParams.OutputDeviceIndex]
210 Иначе
212   Записывает в AudioDeviceID значение SDL_AUDIO_DEVICE_DEFAULT_PLAYBACK
214 Вызывает SDL_free(Devices)
215 Записывает в Devices значение nullptr
217 Вызывает AudioStreamInfo.Reset()
218 Записывает в AudioStreamInfo.AudioMixer значение OpenStreamParams.AudioMixer
219 Записывает в AudioStreamInfo.NumOutputFrames значение OpenStreamParams.NumFrames
220 Записывает в AudioStreamInfo.NumBuffers значение OpenStreamParams.NumBuffers
221 Записывает в AudioStreamInfo.DeviceInfo.SampleRate значение OpenStreamParams.SampleRate
224 Если (NumOutputDevices > 0)
226   Если (!GetOutputDeviceInfo(AudioStreamInfo.OutputDeviceIndex, AudioStreamInfo.DeviceInfo))
228     Возвращает false
231   Записывает в AudioStreamInfo.OutputDeviceIndex значение OpenStreamParams.OutputDeviceIndex
233   Записывает в AudioSpec.format значение GetPlatformAudioFormat()
234   Записывает в AudioSpec.freq значение Params.SampleRate
235   Записывает в AudioSpec.channels значение AudioStreamInfo.DeviceInfo.NumChannels
237   Объявляет — const char* DeviceName = nullptr;
238   Записывает в DeviceName значение SDL_GetAudioDeviceName(AudioDeviceID)
241   Объявляет — FString CurrentDeviceNameString = GetCurrentDeviceName();
242   Если (OpenStreamParams.OutputDeviceIndex != AUDIO_MIXER_DEFAULT_DEVICE_INDEX || CurrentDeviceNameString.Len() <= 0)
244     Вызывает UE_LOGF(LogAudioMixerSDL, Log, "Opening %ls audio device (device index %d)", DeviceName ? ANSI_TO_TCHAR(DeviceName) : TEXT("default"), OpenStreamParams.OutputDeviceIndex)
246   Иначе
248     Вызывает UE_LOGF(LogAudioMixerSDL, Log, "Opening overridden '%ls' audio device (device index %d)", *CurrentDeviceNameString, OpenStreamParams.OutputDeviceIndex)
251   Записывает в AudioStream значение SDL_OpenAudioDeviceStream(AudioDeviceID, &AudioSpec, OnBufferEndWrapper, (void*)this)
253   Если (!AudioStream)
255     Объявляет — const char* ErrorText = SDL_GetError();
256     Вызывает UE_LOGF(LogAudioMixerSDL, Error, "%ls", ANSI_TO_TCHAR(ErrorText))
257     Возвращает false
261   Записывает в OutputBufferByteLength значение OpenStreamParams.NumFrames * AudioStreamInfo.DeviceInfo.NumChannels * GetAudioStreamChannelSize()
263 Иначе
266   Записывает в AudioStreamInfo.DeviceInfo.OutputChannelArray значение { EAudioMixerChannel::FrontLeft, EAudioMixerChannel::FrontRight }
267   Записывает в AudioStreamInfo.DeviceInfo.NumChannels значение 2
268   Записывает в AudioStreamInfo.DeviceInfo.Format значение EAudioMixerStreamDataFormat::Float
271 Записывает в bInitialized значение true
272 Записывает в AudioStreamInfo.StreamState значение EAudioOutputStreamState::Open
274 Возвращает true
```

<a id="sym-1456445"></a>

## Audio::FMixerPlatformSDL::CloseAudioStream

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.cpp, строка 277 · function

```
bool Audio::FMixerPlatformSDL::CloseAudioStream()
```

AST · строки 277–301

```
279 Если (AudioStreamInfo.StreamState == EAudioOutputStreamState::Closed)
281   Возвращает false
284 Если (!StopAudioStream())
286   Возвращает false
289 Если (AudioStream != nullptr)
291   Объявляет — FScopeLock ScopedLock(&OutputBufferMutex);
293   Вызывает SDL_DestroyAudioStream(AudioStream)
294   Записывает в AudioStream значение nullptr
295   Записывает в OutputBuffer значение nullptr
296   Записывает в OutputBufferByteLength значение 0
299 Записывает в AudioStreamInfo.StreamState значение EAudioOutputStreamState::Closed
300 Возвращает true
```

<a id="sym-1456446"></a>

## Audio::FMixerPlatformSDL::StartAudioStream

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.cpp, строка 303 · function

```
bool Audio::FMixerPlatformSDL::StartAudioStream()
```

AST · строки 303–327

```
305 Если (!bInitialized || (AudioStreamInfo.StreamState != EAudioOutputStreamState::Open && AudioStreamInfo.StreamState != EAudioOutputStreamState::Stopped))
307   Возвращает false
311 Вызывает BeginGeneratingAudio()
313 Если (AudioStream != nullptr)
316   Вызывает SDL_ResumeAudioStreamDevice(AudioStream)
318 Иначе
320   Вызывает check(!bIsUsingNullDevice)
321   Вызывает StartRunningNullDevice()
324 Записывает в AudioStreamInfo.StreamState значение EAudioOutputStreamState::Running
326 Возвращает true
```

<a id="sym-1456447"></a>

## Audio::FMixerPlatformSDL::StopAudioStream

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.cpp, строка 329 · function

```
bool Audio::FMixerPlatformSDL::StopAudioStream()
```

AST · строки 329–358

```
331 Если (!bInitialized)
333   Возвращает false
336 Если (AudioStreamInfo.StreamState != EAudioOutputStreamState::Stopped && AudioStreamInfo.StreamState != EAudioOutputStreamState::Closed)
338   Если (AudioStream != nullptr)
341     Вызывает SDL_PauseAudioStreamDevice(AudioStream)
343   Иначе
345     Вызывает check(bIsUsingNullDevice)
346     Вызывает StopRunningNullDevice()
349   Если (AudioStreamInfo.StreamState == EAudioOutputStreamState::Running)
351     Вызывает StopGeneratingAudio()
354   Вызывает check(AudioStreamInfo.StreamState == EAudioOutputStreamState::Stopped)
357 Возвращает true
```

<a id="sym-1456448"></a>

## Audio::FMixerPlatformSDL::GetPlatformDeviceInfo

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.cpp, строка 360 · function

```
FAudioPlatformDeviceInfo Audio::FMixerPlatformSDL::GetPlatformDeviceInfo() const
```

AST · строки 360–363

```
362 Возвращает AudioStreamInfo.DeviceInfo
```

<a id="sym-1456449"></a>

## Audio::FMixerPlatformSDL::SubmitBuffer

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.cpp, строка 365 · function

```
void Audio::FMixerPlatformSDL::SubmitBuffer(const uint8 * Buffer)
```

AST · строки 365–374

```
368 Объявляет — FScopeLock ScopedLock(&OutputBufferMutex);
370 Если (OutputBuffer)
372   Вызывает FMemory::Memcpy(OutputBuffer, Buffer, OutputBufferByteLength)
```

<a id="sym-1456450"></a>

## Audio::FMixerPlatformSDL::HandleOnBufferEnd

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.cpp, строка 376 · function

```
void Audio::FMixerPlatformSDL::HandleOnBufferEnd(uint8 * InOutputBuffer,int32 InOutputBufferByteLength)
```

AST · строки 376–387

```
378 Если (!bIsDeviceInitialized)
380   Завершает вызов без значения
383 Записывает в OutputBuffer значение InOutputBuffer
384 Вызывает check(InOutputBufferByteLength == OutputBufferByteLength)
386 Вызывает ReadNextBuffer()
```

<a id="sym-1456451"></a>

## Audio::FMixerPlatformSDL::GetDefaultDeviceName

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.cpp, строка 389 · function

```
FString Audio::FMixerPlatformSDL::GetDefaultDeviceName()
```

AST · строки 389–393

```
391 Объявляет — static FString DefaultName("Default SDL Audio Device.");
392 Возвращает DefaultName
```

<a id="sym-1456452"></a>

## Audio::FMixerPlatformSDL::ResumeContext

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.cpp, строка 395 · function

```
void Audio::FMixerPlatformSDL::ResumeContext()
```

AST · строки 395–407

```
397 Если (bSuspended)
399   Если (AudioStream != nullptr)
401     Вызывает SDL_ResumeAudioStreamDevice(AudioStream)
402     Вызывает UE_LOGF(LogAudioMixerSDL, Display, "Resuming Audio")
403     Записывает в bSuspended значение false
```

<a id="sym-1456453"></a>

## Audio::FMixerPlatformSDL::SuspendContext

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.cpp, строка 409 · function

```
void Audio::FMixerPlatformSDL::SuspendContext()
```

AST · строки 409–420

```
411 Если (!bSuspended)
413   Если (AudioStream != nullptr)
415     Вызывает SDL_PauseAudioStreamDevice(AudioStream)
416     Вызывает UE_LOGF(LogAudioMixerSDL, Display, "Suspending Audio")
417     Записывает в bSuspended значение true
```

<a id="sym-1456454"></a>

## Audio::FMixerPlatformSDL::GetPlatformSettings

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.cpp, строка 422 · function

```
FAudioPlatformSettings Audio::FMixerPlatformSDL::GetPlatformSettings() const
```

AST · строки 422–430

```
424 Ветка препроцессора — #if PLATFORM_UNIX
425   Возвращает FAudioPlatformSettings::GetPlatformSettings(FPlatformProperties::GetRuntimeSettingsClassName())
426   Ветка препроцессора — #else
428     Возвращает FAudioPlatformSettings()
```

<a id="sym-1456455"></a>

## Audio::FMixerPlatformSDL::FMixerPlatformSDL

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.h, строка 20 · prototype

```
Audio::FMixerPlatformSDL::FMixerPlatformSDL()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456435)

<a id="sym-1456456"></a>

## Audio::FMixerPlatformSDL::~FMixerPlatformSDL

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.h, строка 21 · prototype

```
Audio::FMixerPlatformSDL::~FMixerPlatformSDL()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456436)

<a id="sym-1456457"></a>

## Audio::FMixerPlatformSDL::GetPlatformApi

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.h, строка 24 · function

```
FString Audio::FMixerPlatformSDL::GetPlatformApi() const
```

Возвращает результат TEXT с аргументами "SDL3". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает TEXT("SDL3")
```

<a id="sym-1456458"></a>

## Audio::FMixerPlatformSDL::InitializeHardware

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.h, строка 25 · prototype

```
bool Audio::FMixerPlatformSDL::InitializeHardware()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456437)

<a id="sym-1456459"></a>

## Audio::FMixerPlatformSDL::TeardownHardware

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.h, строка 26 · prototype

```
bool Audio::FMixerPlatformSDL::TeardownHardware()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456439)

<a id="sym-1456460"></a>

## Audio::FMixerPlatformSDL::IsInitialized

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.h, строка 27 · prototype

```
bool Audio::FMixerPlatformSDL::IsInitialized() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456440)

<a id="sym-1456461"></a>

## Audio::FMixerPlatformSDL::GetNumOutputDevices

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.h, строка 28 · prototype

```
bool Audio::FMixerPlatformSDL::GetNumOutputDevices(uint32 & OutNumOutputDevices)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456441)

<a id="sym-1456462"></a>

## Audio::FMixerPlatformSDL::GetOutputDeviceInfo

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.h, строка 29 · prototype

```
bool Audio::FMixerPlatformSDL::GetOutputDeviceInfo(const uint32 InDeviceIndex,FAudioPlatformDeviceInfo & OutInfo)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456442)

<a id="sym-1456463"></a>

## Audio::FMixerPlatformSDL::GetDefaultOutputDeviceIndex

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.h, строка 30 · prototype

```
bool Audio::FMixerPlatformSDL::GetDefaultOutputDeviceIndex(uint32 & OutDefaultDeviceIndex) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456443)

<a id="sym-1456464"></a>

## Audio::FMixerPlatformSDL::OpenAudioStream

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.h, строка 31 · prototype

```
bool Audio::FMixerPlatformSDL::OpenAudioStream(const FAudioMixerOpenStreamParams & Params)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456444)

<a id="sym-1456465"></a>

## Audio::FMixerPlatformSDL::CloseAudioStream

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.h, строка 32 · prototype

```
bool Audio::FMixerPlatformSDL::CloseAudioStream()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456445)

<a id="sym-1456466"></a>

## Audio::FMixerPlatformSDL::StartAudioStream

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.h, строка 33 · prototype

```
bool Audio::FMixerPlatformSDL::StartAudioStream()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456446)

<a id="sym-1456467"></a>

## Audio::FMixerPlatformSDL::StopAudioStream

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.h, строка 34 · prototype

```
bool Audio::FMixerPlatformSDL::StopAudioStream()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456447)

<a id="sym-1456468"></a>

## Audio::FMixerPlatformSDL::GetPlatformDeviceInfo

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.h, строка 35 · prototype

```
FAudioPlatformDeviceInfo Audio::FMixerPlatformSDL::GetPlatformDeviceInfo() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456448)

<a id="sym-1456469"></a>

## Audio::FMixerPlatformSDL::SubmitBuffer

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.h, строка 36 · prototype

```
void Audio::FMixerPlatformSDL::SubmitBuffer(const uint8 * Buffer)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456449)

<a id="sym-1456470"></a>

## Audio::FMixerPlatformSDL::GetDefaultDeviceName

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.h, строка 37 · prototype

```
FString Audio::FMixerPlatformSDL::GetDefaultDeviceName()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456451)

<a id="sym-1456471"></a>

## Audio::FMixerPlatformSDL::GetPlatformSettings

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.h, строка 38 · prototype

```
FAudioPlatformSettings Audio::FMixerPlatformSDL::GetPlatformSettings() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456454)

<a id="sym-1456472"></a>

## Audio::FMixerPlatformSDL::ResumeContext

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.h, строка 39 · prototype

```
void Audio::FMixerPlatformSDL::ResumeContext()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456452)

<a id="sym-1456473"></a>

## Audio::FMixerPlatformSDL::SuspendContext

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.h, строка 40 · prototype

```
void Audio::FMixerPlatformSDL::SuspendContext()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456453)

<a id="sym-1456474"></a>

## Audio::FMixerPlatformSDL::HandleOnBufferEnd

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.h, строка 43 · prototype

```
void Audio::FMixerPlatformSDL::HandleOnBufferEnd(uint8 * InOutputBuffer,int32 InOutputBufferLength)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456450)

<a id="sym-1456475"></a>

## Audio::FMixerPlatformSDL::GetPlatformAudioFormat

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.h, строка 45 · function

```
SDL_AudioFormat Audio::FMixerPlatformSDL::GetPlatformAudioFormat()
```

AST · строки 45–45

```
45 Возвращает SDL_AUDIO_F32LE
```

<a id="sym-1456476"></a>

## Audio::FMixerPlatformSDL::GetPlatformChannels

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.h, строка 46 · function

```
Uint8 Audio::FMixerPlatformSDL::GetPlatformChannels()
```

AST · строки 46–46

```
46 Возвращает 6
```

<a id="sym-1456477"></a>

## Audio::FMixerPlatformSDL::GetAudioStreamFormat

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.h, строка 47 · function

```
EAudioMixerStreamDataFormat::Type Audio::FMixerPlatformSDL::GetAudioStreamFormat()
```

AST · строки 47–47

```
47 Возвращает EAudioMixerStreamDataFormat::Float
```

<a id="sym-1456478"></a>

## Audio::FMixerPlatformSDL::GetAudioStreamChannelSize

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.h, строка 48 · function

```
int32 Audio::FMixerPlatformSDL::GetAudioStreamChannelSize()
```

Возвращает результат sizeof с аргументами float. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает sizeof(float)
```

<a id="sym-1456479"></a>

## Audio::FMixerPlatformSDL::GetOutputBufferByteLength

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerPlatformSDL.h, строка 49 · function

```
int32 Audio::FMixerPlatformSDL::GetOutputBufferByteLength()
```

AST · строки 49–49

```
49 Возвращает OutputBufferByteLength
```

<a id="sym-1456480"></a>

## FAudioMixerModuleSDL::IsAudioMixerModule

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerSDL.cpp, строка 13 · function

```
bool FAudioMixerModuleSDL::IsAudioMixerModule() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 13–13

```
13 Возвращает true
```

<a id="sym-1456481"></a>

## FAudioMixerModuleSDL::StartupModule

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerSDL.cpp, строка 15 · function

```
void FAudioMixerModuleSDL::StartupModule()
```

AST · строки 15–20

```
17 Вызывает IAudioDeviceModule::StartupModule()
19 Вызывает FModuleManager::Get().LoadModuleChecked(TEXT("AudioMixerCore"))
```

<a id="sym-1456482"></a>

## FAudioMixerModuleSDL::CreateAudioDevice

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerSDL.cpp, строка 22 · function

```
FAudioDevice * FAudioMixerModuleSDL::CreateAudioDevice()
```

AST · строки 22–25

```
24 Возвращает new Audio::FMixerDevice(new Audio::FAudioMixerPlatformSDL())
```

<a id="sym-1456483"></a>

## FAudioMixerModuleSDL::CreateAudioMixerPlatformInterface

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerSDL.cpp, строка 27 · function

```
Audio::IAudioMixerPlatformInterface * FAudioMixerModuleSDL::CreateAudioMixerPlatformInterface()
```

AST · строки 27–30

```
29 Возвращает new Audio::FAudioMixerPlatformSDL()
```

<a id="sym-1456484"></a>

## IMPLEMENT_MODULE

Source/Runtime/Linux/AudioMixerSDL/Private/AudioMixerSDL.cpp, строка 33 · prototype

```
IMPLEMENT_MODULE(FAudioMixerModuleSDL,AudioMixerSDL)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1456485"></a>

## FAnimNode_LiveLinkPose::FAnimNode_LiveLinkPose

Source/Runtime/LiveLinkAnimationCore/Private/AnimNode_LiveLinkPose.cpp, строка 17 · function

```
FAnimNode_LiveLinkPose::FAnimNode_LiveLinkPose()
```

AST · строки 17–23

```
18 Инициализирует — : RetargetAsset(ULiveLinkRemapAsset::StaticClass()) , CurrentRetargetAsset(nullptr) , LiveLinkClient_AnyThread(nullptr) , CachedDeltaTime(0.0f)
22 Пустое тело функции.
```

<a id="sym-1456486"></a>

## FAnimNode_LiveLinkPose::OnInitializeAnimInstance

Source/Runtime/LiveLinkAnimationCore/Private/AnimNode_LiveLinkPose.cpp, строка 25 · function

```
void FAnimNode_LiveLinkPose::OnInitializeAnimInstance(const FAnimInstanceProxy * InProxy,const UAnimInstance * InAnimInstance)
```

AST · строки 25–30

```
27 Записывает в CurrentRetargetAsset значение nullptr
29 Вызывает Super::OnInitializeAnimInstance(InProxy, InAnimInstance)
```

<a id="sym-1456487"></a>

## FAnimNode_LiveLinkPose::BuildPoseFromAnimData

Source/Runtime/LiveLinkAnimationCore/Private/AnimNode_LiveLinkPose.cpp, строка 32 · function

```
void FAnimNode_LiveLinkPose::BuildPoseFromAnimData(const FLiveLinkSubjectFrameData & LiveLinkData,FPoseContext & Output)
```

AST · строки 32–46

```
34 Объявляет — const FLiveLinkSkeletonStaticData* SkeletonData = LiveLinkData.StaticData.Cast<FLiveLinkSkeletonStaticData>();
35 Объявляет — const FLiveLinkAnimationFrameData* FrameData = LiveLinkData.FrameData.Cast<FLiveLinkAnimationFrameData>();
36 Вызывает check(SkeletonData)
37 Вызывает check(FrameData)
39 Если (FrameData->Transforms.Num() || FrameData->PropertyValues.Num())
41   Вызывает CurrentRetargetAsset->BuildPoseFromAnimationData(CachedDeltaTime, SkeletonData, FrameData, Output.Pose)
42   Вызывает CurrentRetargetAsset->BuildPoseAndCurveFromBaseData(CachedDeltaTime, SkeletonData, FrameData, Output.Pose, Output.Curve)
45 Записывает в CachedDeltaTime значение 0.f
```

<a id="sym-1456488"></a>

## FAnimNode_LiveLinkPose::BuildPoseFromCurveData

Source/Runtime/LiveLinkAnimationCore/Private/AnimNode_LiveLinkPose.cpp, строка 48 · function

```
void FAnimNode_LiveLinkPose::BuildPoseFromCurveData(const FLiveLinkSubjectFrameData & LiveLinkData,FPoseContext & Output)
```

AST · строки 48–60

```
50 Объявляет — const FLiveLinkBaseStaticData* BaseStaticData = LiveLinkData.StaticData.Cast<FLiveLinkBaseStaticData>();
51 Объявляет — const FLiveLinkBaseFrameData* BaseFrameData = LiveLinkData.FrameData.Cast<FLiveLinkBaseFrameData>();
52 Вызывает check(BaseStaticData)
53 Вызывает check(BaseFrameData)
55 Если (BaseFrameData->PropertyValues.Num())
57   Вызывает CurrentRetargetAsset->BuildPoseAndCurveFromBaseData(CachedDeltaTime, BaseStaticData, BaseFrameData, Output.Pose, Output.Curve)
59 Записывает в CachedDeltaTime значение 0.f
```

<a id="sym-1456489"></a>

## FAnimNode_LiveLinkPose::Initialize_AnyThread

Source/Runtime/LiveLinkAnimationCore/Private/AnimNode_LiveLinkPose.cpp, строка 62 · function

```
void FAnimNode_LiveLinkPose::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST · строки 62–70

```
64 Вызывает InputPose.Initialize(Context)
66 Если (CachedLiveLinkData.IsValid() == false)
68   Записывает в CachedLiveLinkData значение MakeShared<FLiveLinkSubjectFrameData>()
```

<a id="sym-1456490"></a>

## FAnimNode_LiveLinkPose::PreUpdate

Source/Runtime/LiveLinkAnimationCore/Private/AnimNode_LiveLinkPose.cpp, строка 72 · function

```
void FAnimNode_LiveLinkPose::PreUpdate(const UAnimInstance * InAnimInstance)
```

AST · строки 72–95

```
74 Объявляет — ILiveLinkClient* ThisFrameClient = nullptr;
75 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
76 Если (ModularFeatures.IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
78   Записывает в ThisFrameClient значение &IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName)
80 Записывает в LiveLinkClient_AnyThread значение ThisFrameClient
83 Объявляет — UClass* RetargetAssetPtr = RetargetAsset.Get();
84 Если (!RetargetAssetPtr || RetargetAssetPtr->HasAnyClassFlags(CLASS_Abstract))
86   Записывает в RetargetAssetPtr значение ULiveLinkRemapAsset::StaticClass()
87   Записывает в RetargetAsset значение RetargetAssetPtr
90 Если (!CurrentRetargetAsset || RetargetAssetPtr != CurrentRetargetAsset->GetClass())
92   Записывает в CurrentRetargetAsset значение NewObject<ULiveLinkRetargetAsset>(const_cast<UAnimInstance*>(InAnimInstance), RetargetAssetPtr)
93   Вызывает CurrentRetargetAsset->Initialize()
```

<a id="sym-1456491"></a>

## FAnimNode_LiveLinkPose::Update_AnyThread

Source/Runtime/LiveLinkAnimationCore/Private/AnimNode_LiveLinkPose.cpp, строка 97 · function

```
void FAnimNode_LiveLinkPose::Update_AnyThread(const FAnimationUpdateContext & Context)
```

AST · строки 97–107

```
99 Вызывает InputPose.Update(Context)
101 Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
104 Обновляет CachedDeltaTime операцией += с Context.GetDeltaTime()
106 Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("SubjectName"), LiveLinkSubjectName.Name)
```

<a id="sym-1456492"></a>

## FAnimNode_LiveLinkPose::Evaluate_AnyThread

Source/Runtime/LiveLinkAnimationCore/Private/AnimNode_LiveLinkPose.cpp, строка 109 · function

```
void FAnimNode_LiveLinkPose::Evaluate_AnyThread(FPoseContext & Output)
```

AST · строки 109–168

```
111 Вызывает InputPose.Evaluate(Output)
113 Если (!LiveLinkClient_AnyThread || !CurrentRetargetAsset)
115   Завершает вызов без значения
118 Объявляет — FLiveLinkSubjectFrameData SubjectFrameData;
120 Если (bDoLiveLinkEvaluation)
123   Записывает в CachedEvaluatedRole значение nullptr
125   Объявляет — TSubclassOf<ULiveLinkRole> SubjectRole = LiveLinkClient_AnyThread->GetSubjectRole_AnyThread(LiveLinkSubjectName);
126   Если (SubjectRole)
128     Если (LiveLinkClient_AnyThread->DoesSubjectSupportsRole_AnyThread(LiveLinkSubjectName, ULiveLinkAnimationRole::StaticClass()))
131       Если (LiveLinkClient_AnyThread->EvaluateFrame_AnyThread(LiveLinkSubjectName, ULiveLinkAnimationRole::StaticClass(), SubjectFrameData))
133         Вызывает BuildPoseFromAnimData(SubjectFrameData, Output)
135         Записывает в CachedEvaluatedRole значение ULiveLinkAnimationRole::StaticClass()
138     Иначе
138       Если (LiveLinkClient_AnyThread->DoesSubjectSupportsRole_AnyThread(LiveLinkSubjectName, ULiveLinkBasicRole::StaticClass()))
141         Если (LiveLinkClient_AnyThread->EvaluateFrame_AnyThread(LiveLinkSubjectName, ULiveLinkBasicRole::StaticClass(), SubjectFrameData))
143           Вызывает BuildPoseFromCurveData(SubjectFrameData, Output)
145           Записывает в CachedEvaluatedRole значение ULiveLinkBasicRole::StaticClass()
150     Записывает в CachedLiveLinkData->StaticData значение MoveTemp(SubjectFrameData.StaticData)
151     Записывает в CachedLiveLinkData->FrameData значение MoveTemp(SubjectFrameData.FrameData)
154 Иначе
156   Если (CachedLiveLinkData && CachedEvaluatedRole)
158     Если (CachedEvaluatedRole == ULiveLinkAnimationRole::StaticClass())
160       Вызывает BuildPoseFromAnimData(*CachedLiveLinkData, Output)
162     Иначе
162       Если (CachedEvaluatedRole == ULiveLinkBasicRole::StaticClass())
164         Вызывает BuildPoseFromCurveData(*CachedLiveLinkData, Output)
```

<a id="sym-1456493"></a>

## FAnimNode_LiveLinkPose::CacheBones_AnyThread

Source/Runtime/LiveLinkAnimationCore/Private/AnimNode_LiveLinkPose.cpp, строка 170 · function

```
void FAnimNode_LiveLinkPose::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

AST · строки 170–174

```
172 Вызывает Super::CacheBones_AnyThread(Context)
173 Вызывает InputPose.CacheBones(Context)
```

<a id="sym-1456494"></a>

## FAnimNode_LiveLinkPose::GatherDebugData

Source/Runtime/LiveLinkAnimationCore/Private/AnimNode_LiveLinkPose.cpp, строка 176 · function

```
void FAnimNode_LiveLinkPose::GatherDebugData(FNodeDebugData & DebugData)
```

AST · строки 176–182

```
178 Объявляет — FString DebugLine = FString::Printf(TEXT("LiveLink - SubjectName: %s"), *LiveLinkSubjectName.ToString());
180 Вызывает DebugData.AddDebugItem(DebugLine)
181 Вызывает InputPose.GatherDebugData(DebugData)
```

<a id="sym-1456495"></a>

## FAnimNode_LiveLinkPose::Serialize

Source/Runtime/LiveLinkAnimationCore/Private/AnimNode_LiveLinkPose.cpp, строка 184 · function

```
bool FAnimNode_LiveLinkPose::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 184–209

```
186 Вызывает Ar.UsingCustomVersion(FLiveLinkCustomVersion::GUID)
188 Объявляет — UScriptStruct* Struct = FAnimNode_LiveLinkPose::StaticStruct();
190 Если (Ar.IsLoading() || Ar.IsSaving())
192   Вызывает Struct->SerializeTaggedProperties(Ar, (uint8*)this, Struct, nullptr)
195 Ветка препроцессора — #if WITH_EDITORONLY_DATA
197   Если (Ar.IsLoading())
199     Если (Ar.CustomVer(FLiveLinkCustomVersion::GUID) < FLiveLinkCustomVersion::NewLiveLinkRoleSystem)
201       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS LiveLinkSubjectName.Name = SubjectName_DEPRECATED;
203       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
208 Возвращает true
```

<a id="sym-1456496"></a>

## IMPLEMENT_MODULE

Source/Runtime/LiveLinkAnimationCore/Private/LiveLinkAnimationCoreModule.cpp, строка 5 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,LiveLinkAnimationCore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1456497"></a>

## FLiveLinkInstanceProxy::Initialize

Source/Runtime/LiveLinkAnimationCore/Private/LiveLinkInstance.cpp, строка 7 · function

```
void FLiveLinkInstanceProxy::Initialize(UAnimInstance * InAnimInstance)
```

AST · строки 7–14

```
9 Вызывает FAnimInstanceProxy::Initialize(InAnimInstance)
12 Объявляет — FAnimationInitializeContext InitContext(this);
13 Вызывает PoseNode.Initialize_AnyThread(InitContext)
```

<a id="sym-1456498"></a>

## FLiveLinkInstanceProxy::PreUpdate

Source/Runtime/LiveLinkAnimationCore/Private/LiveLinkInstance.cpp, строка 16 · function

```
void FLiveLinkInstanceProxy::PreUpdate(UAnimInstance * InAnimInstance,float DeltaSeconds)
```

AST · строки 16–24

```
18 Вызывает Super::PreUpdate(InAnimInstance, DeltaSeconds)
20 Если (PoseNode.HasPreUpdate())
22   Вызывает PoseNode.PreUpdate(InAnimInstance)
```

<a id="sym-1456499"></a>

## FLiveLinkInstanceProxy::Evaluate

Source/Runtime/LiveLinkAnimationCore/Private/LiveLinkInstance.cpp, строка 26 · function

```
bool FLiveLinkInstanceProxy::Evaluate(FPoseContext & Output)
```

AST · строки 26–31

```
28 Вызывает PoseNode.Evaluate_AnyThread(Output)
30 Возвращает true
```

<a id="sym-1456500"></a>

## FLiveLinkInstanceProxy::UpdateAnimationNode

Source/Runtime/LiveLinkAnimationCore/Private/LiveLinkInstance.cpp, строка 33 · function

```
void FLiveLinkInstanceProxy::UpdateAnimationNode(const FAnimationUpdateContext & InContext)
```

AST · строки 33–43

```
35 Вызывает UpdateCounter.Increment()
37 Вызывает PoseNode.Update_AnyThread(InContext)
39 Если (ULiveLinkInstance* Instance = Cast<ULiveLinkInstance>(GetAnimInstanceObject()))
41   Записывает в Instance->CurrentRetargetAsset значение PoseNode.CurrentRetargetAsset
```

<a id="sym-1456501"></a>

## ULiveLinkInstance::CreateAnimInstanceProxy

Source/Runtime/LiveLinkAnimationCore/Private/LiveLinkInstance.cpp, строка 45 · function

```
FAnimInstanceProxy * ULiveLinkInstance::CreateAnimInstanceProxy()
```

AST · строки 45–48

```
47 Возвращает new FLiveLinkInstanceProxy(this)
```

<a id="sym-1456502"></a>

## ULiveLinkInstance::DestroyAnimInstanceProxy

Source/Runtime/LiveLinkAnimationCore/Private/LiveLinkInstance.cpp, строка 50 · function

```
void ULiveLinkInstance::DestroyAnimInstanceProxy(FAnimInstanceProxy * InProxy)
```

AST · строки 50–54

```
52 Вызывает Super::DestroyAnimInstanceProxy(InProxy)
53 Записывает в CurrentRetargetAsset значение nullptr
```

<a id="sym-1456503"></a>

## ULiveLinkRemapAsset::ULiveLinkRemapAsset

Source/Runtime/LiveLinkAnimationCore/Private/LiveLinkRemapAsset.cpp, строка 15 · function

```
ULiveLinkRemapAsset::ULiveLinkRemapAsset(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–25

```
16 Инициализирует — : Super(ObjectInitializer)
18 Ветка препроцессора — #if WITH_EDITOR
19   Объявляет — UBlueprint* Blueprint = Cast<UBlueprint>(GetClass()->ClassGeneratedBy);
20   Если (Blueprint)
22     Записывает в OnBlueprintCompiledDelegate значение Blueprint->OnCompiled().AddUObject(this, &ULiveLinkRemapAsset::OnBlueprintClassCompiled)
```

<a id="sym-1456504"></a>

## ULiveLinkRemapAsset::BeginDestroy

Source/Runtime/LiveLinkAnimationCore/Private/LiveLinkRemapAsset.cpp, строка 27 · function

```
void ULiveLinkRemapAsset::BeginDestroy()
```

AST · строки 27–41

```
29 Ветка препроцессора — #if WITH_EDITOR
30   Если (OnBlueprintCompiledDelegate.IsValid())
32     Если (UBlueprint* Blueprint = Cast<UBlueprint>(GetClass()->ClassGeneratedBy))
34       Вызывает Blueprint->OnCompiled().Remove(OnBlueprintCompiledDelegate)
36     Вызывает OnBlueprintCompiledDelegate.Reset()
40 Вызывает Super::BeginDestroy()
```

<a id="sym-1456505"></a>

## ULiveLinkRemapAsset::OnBlueprintClassCompiled

Source/Runtime/LiveLinkAnimationCore/Private/LiveLinkRemapAsset.cpp, строка 43 · function

```
void ULiveLinkRemapAsset::OnBlueprintClassCompiled(UBlueprint * TargetBlueprint)
```

AST · строки 43–47

```
45 Вызывает BoneNameMap.Reset()
46 Вызывает CurveNameMap.Reset()
```

<a id="sym-1456506"></a>

## MakeCurveMapFromFrame

Source/Runtime/LiveLinkAnimationCore/Private/LiveLinkRemapAsset.cpp, строка 49 · function

```
void MakeCurveMapFromFrame(const FCompactPose & InPose,const FLiveLinkBaseStaticData * InBaseStaticData,const FLiveLinkBaseFrameData * InFrameData,const TArray<FName,TMemStackAllocator<>> & TransformedCurveNames,TMap<FName,float> & OutCurveMap)
```

AST · строки 49–65

```
51 Вызывает OutCurveMap.Reset()
52 Вызывает OutCurveMap.Reserve(InFrameData->PropertyValues.Num())
54 Если (InBaseStaticData->PropertyNames.Num() == InFrameData->PropertyValues.Num())
56   Цикл — for (int32 CurveIdx = 0; CurveIdx < InBaseStaticData->PropertyNames.Num(); ++CurveIdx)
58     Объявляет — const float PropertyValue = InFrameData->PropertyValues[CurveIdx];
59     Если (FMath::IsFinite(PropertyValue))
61       Записывает в OutCurveMap.Add(TransformedCurveNames[CurveIdx]) значение PropertyValue
```

<a id="sym-1456507"></a>

## ULiveLinkRemapAsset::BuildPoseFromAnimationData

Source/Runtime/LiveLinkAnimationCore/Private/LiveLinkRemapAsset.cpp, строка 67 · function

```
void ULiveLinkRemapAsset::BuildPoseFromAnimationData(float DeltaTime,const FLiveLinkSkeletonStaticData * InSkeletonData,const FLiveLinkAnimationFrameData * InFrameData,FCompactPose & OutPose)
```

AST · строки 67–105

```
69 Объявляет — const TArray<FName>& SourceBoneNames = InSkeletonData->BoneNames;
71 Объявляет — TArray<FName, TMemStackAllocator<>> TransformedBoneNames;
72 Вызывает TransformedBoneNames.Reserve(SourceBoneNames.Num())
74 Перебор — for (const FName& SrcBoneName : SourceBoneNames)
76   Объявляет — FName* TargetBoneName = BoneNameMap.Find(SrcBoneName);
77   Если (TargetBoneName == nullptr)
79     Объявляет — FName NewName = GetRemappedBoneName(SrcBoneName);
80     Вызывает TransformedBoneNames.Add(NewName)
81     Вызывает BoneNameMap.Add(SrcBoneName, NewName)
83   Иначе
85     Вызывает TransformedBoneNames.Add(*TargetBoneName)
89 Цикл — for (int32 i = 0; i < TransformedBoneNames.Num(); ++i)
91   Объявляет — FName BoneName = TransformedBoneNames[i];
93   Объявляет — FTransform BoneTransform = InFrameData->Transforms[i];
95   Объявляет — int32 MeshIndex = OutPose.GetBoneContainer().GetPoseBoneIndexForBoneName(BoneName);
96   Если (MeshIndex != INDEX_NONE)
98     Объявляет — FCompactPoseBoneIndex CPIndex = OutPose.GetBoneContainer().MakeCompactPoseIndex(FMeshPoseBoneIndex(MeshIndex));
99     Если (CPIndex != INDEX_NONE)
101       Записывает в OutPose[CPIndex] значение BoneTransform
```

<a id="sym-1456508"></a>

## ULiveLinkRemapAsset::BuildPoseAndCurveFromBaseData

Source/Runtime/LiveLinkAnimationCore/Private/LiveLinkRemapAsset.cpp, строка 107 · function

```
void ULiveLinkRemapAsset::BuildPoseAndCurveFromBaseData(float DeltaTime,const FLiveLinkBaseStaticData * InBaseStaticData,const FLiveLinkBaseFrameData * InBaseFrameData,FCompactPose & OutPose,FBlendedCurve & OutCurve)
```

AST · строки 107–135

```
109 Объявляет — const TArray<FName>& SourceCurveNames = InBaseStaticData->PropertyNames;
110 Объявляет — TArray<FName, TMemStackAllocator<>> TransformedCurveNames;
111 Вызывает TransformedCurveNames.Reserve(SourceCurveNames.Num())
113 Перебор — for (const FName& SrcCurveName : SourceCurveNames)
115   Объявляет — FName* TargetCurveName = CurveNameMap.Find(SrcCurveName);
116   Если (TargetCurveName == nullptr)
118     Объявляет — FName NewName = GetRemappedCurveName(SrcCurveName);
119     Вызывает TransformedCurveNames.Add(NewName)
120     Вызывает CurveNameMap.Add(SrcCurveName, NewName)
122   Иначе
124     Вызывает TransformedCurveNames.Add(*TargetCurveName)
128 Объявляет — TMap<FName, float> BPCurveValues;
130 Вызывает MakeCurveMapFromFrame(OutPose, InBaseStaticData, InBaseFrameData, TransformedCurveNames, BPCurveValues)
132 Вызывает RemapCurveElements(BPCurveValues)
134 Вызывает BuildCurveData(BPCurveValues, OutPose, OutCurve)
```

<a id="sym-1456509"></a>

## ULiveLinkRemapAsset::GetRemappedBoneName_Implementation

Source/Runtime/LiveLinkAnimationCore/Private/LiveLinkRemapAsset.cpp, строка 137 · function

```
FName ULiveLinkRemapAsset::GetRemappedBoneName_Implementation(FName BoneName) const
```

AST · строки 137–140

```
139 Возвращает BoneName
```

<a id="sym-1456510"></a>

## ULiveLinkRemapAsset::GetRemappedCurveName_Implementation

Source/Runtime/LiveLinkAnimationCore/Private/LiveLinkRemapAsset.cpp, строка 142 · function

```
FName ULiveLinkRemapAsset::GetRemappedCurveName_Implementation(FName CurveName) const
```

AST · строки 142–145

```
144 Возвращает CurveName
```

<a id="sym-1456511"></a>

## ULiveLinkRemapAsset::RemapCurveElements_Implementation

Source/Runtime/LiveLinkAnimationCore/Private/LiveLinkRemapAsset.cpp, строка 147 · function

```
void ULiveLinkRemapAsset::RemapCurveElements_Implementation(TMap<FName,float> & CurveItems) const
```

AST · строки 147–149

```
148 Пустое тело функции.
```

<a id="sym-1456512"></a>

## ULiveLinkRetargetAsset::ULiveLinkRetargetAsset

Source/Runtime/LiveLinkAnimationCore/Private/LiveLinkRetargetAsset.cpp, строка 15 · function

```
ULiveLinkRetargetAsset::ULiveLinkRetargetAsset(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–18

```
16 Инициализирует — : Super(ObjectInitializer)
17 Пустое тело функции.
```

<a id="sym-1456513"></a>

## ULiveLinkRetargetAsset::ApplyCurveValue

Source/Runtime/LiveLinkAnimationCore/Private/LiveLinkRetargetAsset.cpp, строка 20 · function

```
void ULiveLinkRetargetAsset::ApplyCurveValue(const USkeleton * Skeleton,const FName CurveName,const float CurveValue,FBlendedCurve & OutCurve) const
```

Передаёт управление OutCurve.Set с аргументами CurveName, CurveValue. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает OutCurve.Set(CurveName, CurveValue)
```

<a id="sym-1456514"></a>

## ULiveLinkRetargetAsset::BuildCurveData

Source/Runtime/LiveLinkAnimationCore/Private/LiveLinkRetargetAsset.cpp, строка 25 · function

```
void ULiveLinkRetargetAsset::BuildCurveData(const FLiveLinkSkeletonStaticData * InSkeletonData,const FLiveLinkAnimationFrameData * InFrameData,const FCompactPose & InPose,FBlendedCurve & OutCurve) const
```

AST · строки 25–53

```
27 Объявляет — const USkeleton* Skeleton = InPose.GetBoneContainer().GetSkeletonAsset();
29 Если (InSkeletonData->PropertyNames.Num() == InFrameData->PropertyValues.Num())
31   Объявляет — auto GetCurveNameFromIndex = [InSkeletonData](int32 InCurveIndex) { return InSkeletonData->PropertyNames[InCurveIndex]; };
36   Объявляет — auto GetCurveValueFromIndex = [InFrameData](int32 InCurveIndex) { const float Curve = InFrameData->PropertyValues[InCurveIndex]; if (FMath::IsFinite(Curve)) { return InFrameData->PropertyValues[InCurveIndex]; } else { return 0.0f; } };
49   Объявляет — FBlendedCurve Curve;
50   Вызывает UE::Anim::FCurveUtils::BuildUnsorted(Curve, InSkeletonData->PropertyNames.Num(), GetCurveNameFromIndex, GetCurveValueFromIndex)
51   Вызывает OutCurve.Combine(Curve)
```

<a id="sym-1456515"></a>

## ULiveLinkRetargetAsset::BuildCurveData::__anon3c98a3650102

Source/Runtime/LiveLinkAnimationCore/Private/LiveLinkRetargetAsset.cpp, строка 32 · function

```
ULiveLinkRetargetAsset::BuildCurveData::__anon3c98a3650102(int32 InCurveIndex)
```

Лямбда AST · строки 32–34

```
31 Захват лямбды — [InSkeletonData]
33 Возвращает InSkeletonData->PropertyNames[InCurveIndex]
```

<a id="sym-1456516"></a>

## ULiveLinkRetargetAsset::BuildCurveData::__anon3c98a3650202

Source/Runtime/LiveLinkAnimationCore/Private/LiveLinkRetargetAsset.cpp, строка 37 · function

```
ULiveLinkRetargetAsset::BuildCurveData::__anon3c98a3650202(int32 InCurveIndex)
```

Лямбда AST · строки 37–47

```
36 Захват лямбды — [InFrameData]
38 Объявляет — const float Curve = InFrameData->PropertyValues[InCurveIndex];
39 Если (FMath::IsFinite(Curve))
41   Возвращает InFrameData->PropertyValues[InCurveIndex]
43 Иначе
45   Возвращает 0.0f
```

<a id="sym-1456517"></a>

## ULiveLinkRetargetAsset::BuildCurveData

Source/Runtime/LiveLinkAnimationCore/Private/LiveLinkRetargetAsset.cpp, строка 55 · function

```
void ULiveLinkRetargetAsset::BuildCurveData(const TMap<FName,float> & CurveMap,const FCompactPose & InPose,FBlendedCurve & OutCurve) const
```

AST · строки 55–60

```
57 Объявляет — FBlendedCurve Curve;
58 Вызывает UE::Anim::FCurveUtils::BuildUnsorted(Curve, CurveMap)
59 Вызывает OutCurve.Combine(Curve)
```

<a id="sym-1456518"></a>

## FAnimNode_LiveLinkPose::FAnimNode_LiveLinkPose

Source/Runtime/LiveLinkAnimationCore/Public/AnimNode_LiveLinkPose.h, строка 50 · prototype

```
FAnimNode_LiveLinkPose::FAnimNode_LiveLinkPose()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456485)

<a id="sym-1456519"></a>

## FAnimNode_LiveLinkPose::Initialize_AnyThread

Source/Runtime/LiveLinkAnimationCore/Public/AnimNode_LiveLinkPose.h, строка 53 · prototype

```
void FAnimNode_LiveLinkPose::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456489)

Комментарий исходника

```
~ FAnimNode_Base interface
```

<a id="sym-1456520"></a>

## FAnimNode_LiveLinkPose::CacheBones_AnyThread

Source/Runtime/LiveLinkAnimationCore/Public/AnimNode_LiveLinkPose.h, строка 54 · prototype

```
void FAnimNode_LiveLinkPose::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456493)

<a id="sym-1456521"></a>

## FAnimNode_LiveLinkPose::Update_AnyThread

Source/Runtime/LiveLinkAnimationCore/Public/AnimNode_LiveLinkPose.h, строка 55 · prototype

```
void FAnimNode_LiveLinkPose::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456491)

<a id="sym-1456522"></a>

## FAnimNode_LiveLinkPose::Evaluate_AnyThread

Source/Runtime/LiveLinkAnimationCore/Public/AnimNode_LiveLinkPose.h, строка 56 · prototype

```
void FAnimNode_LiveLinkPose::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456492)

<a id="sym-1456523"></a>

## FAnimNode_LiveLinkPose::HasPreUpdate

Source/Runtime/LiveLinkAnimationCore/Public/AnimNode_LiveLinkPose.h, строка 57 · function

```
bool FAnimNode_LiveLinkPose::HasPreUpdate() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 57–57

```
57 Возвращает true
```

<a id="sym-1456524"></a>

## FAnimNode_LiveLinkPose::PreUpdate

Source/Runtime/LiveLinkAnimationCore/Public/AnimNode_LiveLinkPose.h, строка 58 · prototype

```
void FAnimNode_LiveLinkPose::PreUpdate(const UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456490)

<a id="sym-1456525"></a>

## FAnimNode_LiveLinkPose::GatherDebugData

Source/Runtime/LiveLinkAnimationCore/Public/AnimNode_LiveLinkPose.h, строка 59 · prototype

```
void FAnimNode_LiveLinkPose::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456494)

<a id="sym-1456526"></a>

## FAnimNode_LiveLinkPose::Serialize

Source/Runtime/LiveLinkAnimationCore/Public/AnimNode_LiveLinkPose.h, строка 62 · prototype

```
bool FAnimNode_LiveLinkPose::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456495)

<a id="sym-1456527"></a>

## FAnimNode_LiveLinkPose::OnInitializeAnimInstance

Source/Runtime/LiveLinkAnimationCore/Public/AnimNode_LiveLinkPose.h, строка 65 · prototype

```
void FAnimNode_LiveLinkPose::OnInitializeAnimInstance(const FAnimInstanceProxy * InProxy,const UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456486)

<a id="sym-1456528"></a>

## FAnimNode_LiveLinkPose::BuildPoseFromAnimData

Source/Runtime/LiveLinkAnimationCore/Public/AnimNode_LiveLinkPose.h, строка 68 · prototype

```
void FAnimNode_LiveLinkPose::BuildPoseFromAnimData(const FLiveLinkSubjectFrameData & LiveLinkData,FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456487)

Комментарий исходника

```
Build output pose using evaluated LiveLink animation data
```

<a id="sym-1456529"></a>

## FAnimNode_LiveLinkPose::BuildPoseFromCurveData

Source/Runtime/LiveLinkAnimationCore/Public/AnimNode_LiveLinkPose.h, строка 71 · prototype

```
void FAnimNode_LiveLinkPose::BuildPoseFromCurveData(const FLiveLinkSubjectFrameData & LiveLinkData,FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456488)

Комментарий исходника

```
Build output pose using evaluated LiveLink curve (Basic Role) data
```

<a id="sym-1456530"></a>

## FLiveLinkInstanceProxy::FLiveLinkInstanceProxy

Source/Runtime/LiveLinkAnimationCore/Public/LiveLinkInstance.h, строка 22 · function

```
FLiveLinkInstanceProxy::FLiveLinkInstanceProxy()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-1456531"></a>

## FLiveLinkInstanceProxy::FLiveLinkInstanceProxy

Source/Runtime/LiveLinkAnimationCore/Public/LiveLinkInstance.h, строка 26 · function

```
FLiveLinkInstanceProxy::FLiveLinkInstanceProxy(UAnimInstance * InAnimInstance)
```

AST · строки 26–29

```
27 Инициализирует — : FAnimInstanceProxy(InAnimInstance)
28 Пустое тело функции.
```

<a id="sym-1456532"></a>

## FLiveLinkInstanceProxy::Initialize

Source/Runtime/LiveLinkAnimationCore/Public/LiveLinkInstance.h, строка 31 · prototype

```
void FLiveLinkInstanceProxy::Initialize(UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456497)

<a id="sym-1456533"></a>

## FLiveLinkInstanceProxy::PreUpdate

Source/Runtime/LiveLinkAnimationCore/Public/LiveLinkInstance.h, строка 32 · prototype

```
void FLiveLinkInstanceProxy::PreUpdate(UAnimInstance * InAnimInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456498)

<a id="sym-1456534"></a>

## FLiveLinkInstanceProxy::Evaluate

Source/Runtime/LiveLinkAnimationCore/Public/LiveLinkInstance.h, строка 33 · prototype

```
bool FLiveLinkInstanceProxy::Evaluate(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456499)

<a id="sym-1456535"></a>

## FLiveLinkInstanceProxy::UpdateAnimationNode

Source/Runtime/LiveLinkAnimationCore/Public/LiveLinkInstance.h, строка 34 · prototype

```
void FLiveLinkInstanceProxy::UpdateAnimationNode(const FAnimationUpdateContext & InContext)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456500)

<a id="sym-1456536"></a>

## ULiveLinkInstance::SetSubject

Source/Runtime/LiveLinkAnimationCore/Public/LiveLinkInstance.h, строка 48 · function

```
void ULiveLinkInstance::SetSubject(FLiveLinkSubjectName SubjectName)
```

AST · строки 48–51

```
50 Записывает в GetProxyOnGameThread<FLiveLinkInstanceProxy>().PoseNode.LiveLinkSubjectName значение SubjectName
```

<a id="sym-1456537"></a>

## ULiveLinkInstance::SetRetargetAsset

Source/Runtime/LiveLinkAnimationCore/Public/LiveLinkInstance.h, строка 54 · function

```
void ULiveLinkInstance::SetRetargetAsset(TSubclassOf<ULiveLinkRetargetAsset> RetargetAsset)
```

AST · строки 54–57

```
56 Записывает в GetProxyOnGameThread<FLiveLinkInstanceProxy>().PoseNode.RetargetAsset значение RetargetAsset
```

<a id="sym-1456538"></a>

## ULiveLinkInstance::EnableLiveLinkEvaluation

Source/Runtime/LiveLinkAnimationCore/Public/LiveLinkInstance.h, строка 60 · function

```
void ULiveLinkInstance::EnableLiveLinkEvaluation(bool bDoEnable)
```

AST · строки 60–63

```
62 Записывает в GetProxyOnGameThread<FLiveLinkInstanceProxy>().PoseNode.bDoLiveLinkEvaluation значение bDoEnable
```

<a id="sym-1456539"></a>

## ULiveLinkInstance::GetEnableLiveLinkEvaluation

Source/Runtime/LiveLinkAnimationCore/Public/LiveLinkInstance.h, строка 65 · function

```
bool ULiveLinkInstance::GetEnableLiveLinkEvaluation()
```

AST · строки 65–68

```
67 Возвращает GetProxyOnGameThread<FLiveLinkInstanceProxy>().PoseNode.bDoLiveLinkEvaluation
```

<a id="sym-1456540"></a>

## ULiveLinkInstance::CreateAnimInstanceProxy

Source/Runtime/LiveLinkAnimationCore/Public/LiveLinkInstance.h, строка 71 · prototype

```
FAnimInstanceProxy * ULiveLinkInstance::CreateAnimInstanceProxy()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456501)

<a id="sym-1456541"></a>

## ULiveLinkInstance::DestroyAnimInstanceProxy

Source/Runtime/LiveLinkAnimationCore/Public/LiveLinkInstance.h, строка 72 · prototype

```
void ULiveLinkInstance::DestroyAnimInstanceProxy(FAnimInstanceProxy * InProxy)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456502)

<a id="sym-1456542"></a>

## ULiveLinkRemapAsset::~ULiveLinkRemapAsset

Source/Runtime/LiveLinkAnimationCore/Public/LiveLinkRemapAsset.h, строка 30 · prototype

```
ULiveLinkRemapAsset::~ULiveLinkRemapAsset()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1456543"></a>

## ULiveLinkRemapAsset::BeginDestroy

Source/Runtime/LiveLinkAnimationCore/Public/LiveLinkRemapAsset.h, строка 33 · prototype

```
void ULiveLinkRemapAsset::BeginDestroy()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456504)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1456544"></a>

## ULiveLinkRemapAsset::BuildPoseFromAnimationData

Source/Runtime/LiveLinkAnimationCore/Public/LiveLinkRemapAsset.h, строка 37 · prototype

```
void ULiveLinkRemapAsset::BuildPoseFromAnimationData(float DeltaTime,const FLiveLinkSkeletonStaticData * InSkeletonData,const FLiveLinkAnimationFrameData * InFrameData,FCompactPose & OutPose)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456507)

Комментарий исходника

```
~ Begin ULiveLinkRetargetAsset interface
```

<a id="sym-1456545"></a>

## ULiveLinkRemapAsset::BuildPoseAndCurveFromBaseData

Source/Runtime/LiveLinkAnimationCore/Public/LiveLinkRemapAsset.h, строка 38 · prototype

```
void ULiveLinkRemapAsset::BuildPoseAndCurveFromBaseData(float DeltaTime,const FLiveLinkBaseStaticData * InBaseStaticData,const FLiveLinkBaseFrameData * InBaseFrameData,FCompactPose & OutPose,FBlendedCurve & OutCurve)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456508)

<a id="sym-1456546"></a>

## ULiveLinkRemapAsset::GetRemappedBoneName

Source/Runtime/LiveLinkAnimationCore/Public/LiveLinkRemapAsset.h, строка 43 · prototype

```
FName ULiveLinkRemapAsset::GetRemappedBoneName(FName BoneName) const
```

Явное объявление · строки 43–43

```
43 Событие ULiveLinkRemapAsset::GetRemappedBoneName допускает переопределение в Blueprint. Нативная точка реализации — GetRemappedBoneName_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1457.md#sym-1456509)

<a id="sym-1456547"></a>

## ULiveLinkRemapAsset::GetRemappedCurveName

Source/Runtime/LiveLinkAnimationCore/Public/LiveLinkRemapAsset.h, строка 47 · prototype

```
FName ULiveLinkRemapAsset::GetRemappedCurveName(FName CurveName) const
```

Явное объявление · строки 47–47

```
47 Событие ULiveLinkRemapAsset::GetRemappedCurveName допускает переопределение в Blueprint. Нативная точка реализации — GetRemappedCurveName_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1457.md#sym-1456510)

<a id="sym-1456548"></a>

## ULiveLinkRemapAsset::RemapCurveElements

Source/Runtime/LiveLinkAnimationCore/Public/LiveLinkRemapAsset.h, строка 51 · prototype

```
void ULiveLinkRemapAsset::RemapCurveElements(TMap<FName,float> & CurveItems) const
```

Явное объявление · строки 51–51

```
51 Событие ULiveLinkRemapAsset::RemapCurveElements допускает переопределение в Blueprint. Нативная точка реализации — RemapCurveElements_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1457.md#sym-1456511)

<a id="sym-1456549"></a>

## ULiveLinkRemapAsset::OnBlueprintClassCompiled

Source/Runtime/LiveLinkAnimationCore/Public/LiveLinkRemapAsset.h, строка 55 · prototype

```
void ULiveLinkRemapAsset::OnBlueprintClassCompiled(UBlueprint * TargetBlueprint)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456505)

<a id="sym-1456550"></a>

## ULiveLinkRetargetAsset::ApplyCurveValue

Source/Runtime/LiveLinkAnimationCore/Public/LiveLinkRetargetAsset.h, строка 29 · prototype

```
void ULiveLinkRetargetAsset::ApplyCurveValue(const USkeleton * Skeleton,const FName CurveName,const float CurveValue,FBlendedCurve & OutCurve) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456513)

Комментарий исходника

```
Takes the supplied curve name and value and applies it to the blended curve (as approriate given the supplied skeleton
```

<a id="sym-1456551"></a>

## ULiveLinkRetargetAsset::BuildCurveData

Source/Runtime/LiveLinkAnimationCore/Public/LiveLinkRetargetAsset.h, строка 32 · prototype

```
void ULiveLinkRetargetAsset::BuildCurveData(const FLiveLinkSkeletonStaticData * InSkeletonData,const FLiveLinkAnimationFrameData * InFrameData,const FCompactPose & InPose,FBlendedCurve & OutCurve) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456514)

Комментарий исходника

```
Builds curve data into OutCurve from the supplied live link frame
```

<a id="sym-1456552"></a>

## ULiveLinkRetargetAsset::BuildCurveData

Source/Runtime/LiveLinkAnimationCore/Public/LiveLinkRetargetAsset.h, строка 35 · prototype

```
void ULiveLinkRetargetAsset::BuildCurveData(const TMap<FName,float> & CurveMap,const FCompactPose & InPose,FBlendedCurve & OutCurve) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456517)

Комментарий исходника

```
Builds curve data into OutCurve from the supplied map of curve name to float
```

<a id="sym-1456553"></a>

## ULiveLinkRetargetAsset::Initialize

Source/Runtime/LiveLinkAnimationCore/Public/LiveLinkRetargetAsset.h, строка 38 · function

```
void ULiveLinkRetargetAsset::Initialize()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1456554"></a>

## ULiveLinkRetargetAsset::BuildPoseFromAnimationData

Source/Runtime/LiveLinkAnimationCore/Public/LiveLinkRetargetAsset.h, строка 41 · function

```
void ULiveLinkRetargetAsset::BuildPoseFromAnimationData(float DeltaTime,const FLiveLinkSkeletonStaticData * InSkeletonData,const FLiveLinkAnimationFrameData * InFrameData,FCompactPose & OutPose)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1456555"></a>

## ULiveLinkRetargetAsset::BuildPoseAndCurveFromBaseData

Source/Runtime/LiveLinkAnimationCore/Public/LiveLinkRetargetAsset.h, строка 44 · function

```
void ULiveLinkRetargetAsset::BuildPoseAndCurveFromBaseData(float DeltaTime,const FLiveLinkBaseStaticData * InBaseStaticData,const FLiveLinkBaseFrameData * InBaseFrameData,FCompactPose & OutPose,FBlendedCurve & OutCurve)
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1456556"></a>

## ILiveLinkSubject::EvaluateFrame

Source/Runtime/LiveLinkInterface/Private/ILiveLinkSubject.cpp, строка 9 · function

```
bool ILiveLinkSubject::EvaluateFrame(TSubclassOf<ULiveLinkRole> InDesiredRole,FLiveLinkSubjectFrameData & OutFrame)
```

AST · строки 9–50

```
11 Объявляет — TSubclassOf<ULiveLinkRole> Role = GetRole();
12 Если (Role == nullptr)
14   Объявляет — static const FName NAME_InvalidRole = "ILiveLinkSubject_InvalidRole";
15   Вызывает FLiveLinkLog::WarningOnce(NAME_InvalidRole, GetSubjectKey(), TEXT("Can't evaluate frame for '%s'. No role has been set."), *GetSubjectKey().SubjectName.ToString())
16   Возвращает false
19 Если (InDesiredRole == nullptr)
21   Объявляет — static const FName NAME_InvalidRequestedRole = "ILiveLinkSubject_InvalidRequestedRole";
22   Вызывает FLiveLinkLog::WarningOnce(NAME_InvalidRequestedRole, GetSubjectKey(), TEXT("Can't evaluate frame for '%s'. The requested role is invalid."), *GetSubjectKey().SubjectName.ToString())
23   Возвращает false
26 Если (!HasValidFrameSnapshot())
28   Объявляет — static const FName NAME_HasValidFrameSnapshot = "ILiveLinkSubject_HasValidFrameSnapshot";
29   Вызывает FLiveLinkLog::InfoOnce(NAME_HasValidFrameSnapshot, GetSubjectKey(), TEXT("Can't evaluate frame for '%s'. No data was available."), *GetSubjectKey().SubjectName.ToString())
30   Возвращает false
33 Если (Role == InDesiredRole || Role->IsChildOf(InDesiredRole))
36   Вызывает OutFrame.StaticData.InitializeWith(GetFrameSnapshot().StaticData)
37   Вызывает OutFrame.FrameData.InitializeWith(GetFrameSnapshot().FrameData)
38   Возвращает true
41 Объявляет — const bool bSuccess = Translate(this, InDesiredRole, GetFrameSnapshot().StaticData, GetFrameSnapshot().FrameData, OutFrame);
42 Если (!bSuccess)
44   Объявляет — static FName NAME_CantTranslate = "ILiveLinkSubject_CantTranslate";
45   Вызывает NAME_CantTranslate.SetNumber(GetTypeHash(InDesiredRole->GetFName()))
46   Вызывает FLiveLinkLog::WarningOnce(NAME_CantTranslate, GetSubjectKey(), TEXT("Can't evaluate frame for '%s'. The requested role is '%s' and no translators was able to translate it."), *GetSubjectKey().SubjectName.ToString(), *InDesiredRole->GetName())
49 Возвращает bSuccess
```

<a id="sym-1456557"></a>

## ILiveLinkSubject::SupportsRole

Source/Runtime/LiveLinkInterface/Private/ILiveLinkSubject.cpp, строка 53 · function

```
bool ILiveLinkSubject::SupportsRole(TSubclassOf<ULiveLinkRole> InDesiredRole) const
```

AST · строки 53–70

```
55 Если (GetRole() == InDesiredRole || GetRole()->IsChildOf(InDesiredRole))
57   Возвращает true
60 Перебор — for (ULiveLinkFrameTranslator::FWorkerSharedPtr Translator : GetFrameTranslators())
62   Вызывает check(Translator.IsValid())
63   Если (Translator->CanTranslate(InDesiredRole))
65     Возвращает true
69 Возвращает false
```

<a id="sym-1456558"></a>

## ILiveLinkSubject::Translate

Source/Runtime/LiveLinkInterface/Private/ILiveLinkSubject.cpp, строка 73 · function

```
bool ILiveLinkSubject::Translate(const ILiveLinkSubject * InLinkSubject,TSubclassOf<ULiveLinkRole> InDesiredRole,const FLiveLinkStaticDataStruct & InStaticData,const FLiveLinkFrameDataStruct & InFrameData,FLiveLinkSubjectFrameData & OutFrame)
```

AST · строки 73–102

```
76 Объявляет — bool bFound = false;
77 Перебор — for (ULiveLinkFrameTranslator::FWorkerSharedPtr Translator : InLinkSubject->GetFrameTranslators())
79   Вызывает check(Translator.IsValid())
80   Если (Translator->GetToRole() == InDesiredRole)
82     Вызывает Translator->Translate(InStaticData, InFrameData, OutFrame)
83     Записывает в bFound значение true
84     Выходит из ближайшего цикла или switch — break;
88 Если (!bFound)
90   Перебор — for (ULiveLinkFrameTranslator::FWorkerSharedPtr Translator : InLinkSubject->GetFrameTranslators())
92     Если (Translator->CanTranslate(InDesiredRole))
94       Вызывает Translator->Translate(InStaticData, InFrameData, OutFrame)
95       Записывает в bFound значение true
96       Выходит из ближайшего цикла или switch — break;
101 Возвращает bFound
```

<a id="sym-1456559"></a>

## ULiveLinkCurveRemapSettings::PostEditChangeProperty

Source/Runtime/LiveLinkInterface/Private/LiveLinkCurveRemapSettings.cpp, строка 10 · function

```
void ULiveLinkCurveRemapSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 10–18

```
12 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
15 Объявляет — FString DefaultFileName = GetClass()->GetDefaultConfigFilename();
16 Вызывает SaveConfig(CPF_Config, *DefaultFileName)
17 Вызывает GConfig->Flush(false, DefaultFileName)
```

<a id="sym-1456560"></a>

## ILiveLinkFrameTranslatorWorker::CanTranslate

Source/Runtime/LiveLinkInterface/Private/LiveLinkFrameTranslator.cpp, строка 8 · function

```
bool ILiveLinkFrameTranslatorWorker::CanTranslate(TSubclassOf<ULiveLinkRole> InToRole) const
```

AST · строки 8–12

```
10 Объявляет — TSubclassOf<ULiveLinkRole> ToRole = GetToRole();
11 Возвращает InToRole.Get() && ToRole.Get() && ToRole->IsChildOf(InToRole.Get())
```

<a id="sym-1456561"></a>

## ULiveLinkFrameTranslator::CanTranslate

Source/Runtime/LiveLinkInterface/Private/LiveLinkFrameTranslator.cpp, строка 15 · function

```
bool ULiveLinkFrameTranslator::CanTranslate(TSubclassOf<ULiveLinkRole> InToRole) const
```

AST · строки 15–19

```
17 Объявляет — TSubclassOf<ULiveLinkRole> ToRole = GetToRole();
18 Возвращает InToRole.Get() && ToRole.Get() && ToRole->IsChildOf(InToRole.Get())
```

<a id="sym-1456562"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/LiveLinkInterface/Private/LiveLinkModule.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogLiveLinkRoles)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1456563"></a>

## FLiveLinkInterfaceModule::SupportsDynamicReloading

Source/Runtime/LiveLinkInterface/Private/LiveLinkModule.cpp, строка 15 · function

```
bool FLiveLinkInterfaceModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 15–18

```
17 Возвращает false
```

<a id="sym-1456564"></a>

## IMPLEMENT_MODULE

Source/Runtime/LiveLinkInterface/Private/LiveLinkModule.cpp, строка 21 · prototype

```
IMPLEMENT_MODULE(FLiveLinkInterfaceModule,LiveLinkInterface)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1456565"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/LiveLinkInterface/Private/LiveLinkPrivate.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLiveLinkRoles,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1456566"></a>

## ULiveLinkRole::GetDisplayName

Source/Runtime/LiveLinkInterface/Private/LiveLinkRoleTrait.cpp, строка 7 · function

```
FText ULiveLinkRole::GetDisplayName() const
```

AST · строки 7–14

```
9 Ветка препроцессора — #if WITH_EDITOR
10   Возвращает GetClass()->GetDisplayNameText()
11   Ветка препроцессора — #else
12     Возвращает FText::FromName(GetClass()->GetFName())
```

<a id="sym-1456567"></a>

## LiveLinkRoleTemplate::GetTArrayClasses

Source/Runtime/LiveLinkInterface/Private/LiveLinkRoleTrait.cpp, строка 19 · function

```
TArray<TSubclassOf<T>> LiveLinkRoleTemplate::GetTArrayClasses()
```

AST · строки 19–30

```
21 Объявляет — TArray<TSubclassOf<T>> Results;
22 Цикл — for (TObjectIterator<UClass> Itt; Itt; ++Itt)
24   Если (Itt->IsChildOf(T::StaticClass()) && !Itt->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated))
26     Вызывает Results.Add(*Itt)
29 Возвращает Results
```

<a id="sym-1456568"></a>

## LiveLinkRoleTemplate::GetTArrayClasses

Source/Runtime/LiveLinkInterface/Private/LiveLinkRoleTrait.cpp, строка 33 · function

```
TArray<TSubclassOf<T>> LiveLinkRoleTemplate::GetTArrayClasses(TSubclassOf<ULiveLinkRole> Role)
```

AST · строки 33–52

```
35 Объявляет — TArray<TSubclassOf<T>> Results;
36 Если (Role.Get())
38   Цикл — for (TObjectIterator<UClass> Itt; Itt; ++Itt)
40     Если (Itt->IsChildOf(T::StaticClass()) && !Itt->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated))
42       Объявляет — TSubclassOf<ULiveLinkRole> ClassRole = Itt->GetDefaultObject<T>()->GetRole();
43       Вызывает check(ClassRole.Get())
44       Если (ClassRole == Role)
46         Вызывает Results.Add(*Itt)
51 Возвращает Results
```

<a id="sym-1456569"></a>

## LiveLinkRoleTemplate::GetTClasses

Source/Runtime/LiveLinkInterface/Private/LiveLinkRoleTrait.cpp, строка 55 · function

```
TSubclassOf<T> LiveLinkRoleTemplate::GetTClasses(TSubclassOf<ULiveLinkRole> Role)
```

AST · строки 55–73

```
57 Если (Role.Get())
59   Цикл — for (TObjectIterator<UClass> Itt; Itt; ++Itt)
61     Если (Itt->IsChildOf(T::StaticClass()) && !Itt->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated))
63       Объявляет — TSubclassOf<ULiveLinkRole> ClassRole = Itt->GetDefaultObject<T>()->GetRole();
64       Вызывает check(ClassRole.Get())
65       Если (ClassRole == Role)
67         Возвращает *Itt
72 Возвращает nullptr
```

<a id="sym-1456570"></a>

## FLiveLinkRoleTrait::GetRoles

Source/Runtime/LiveLinkInterface/Private/LiveLinkRoleTrait.cpp, строка 77 · function

```
TArray<TSubclassOf<ULiveLinkRole>> FLiveLinkRoleTrait::GetRoles()
```

AST · строки 77–88

```
79 Объявляет — TArray<TSubclassOf<ULiveLinkRole>> Results;
80 Цикл — for (TObjectIterator<UClass> Itt; Itt; ++Itt)
82   Если (Itt->IsChildOf(ULiveLinkRole::StaticClass()) && !Itt->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated))
84     Вызывает Results.Add(*Itt)
87 Возвращает Results
```

<a id="sym-1456571"></a>

## FLiveLinkRoleTrait::GetFrameInterpolationProcessorClasses

Source/Runtime/LiveLinkInterface/Private/LiveLinkRoleTrait.cpp, строка 91 · function

```
TArray<TSubclassOf<ULiveLinkFrameInterpolationProcessor>> FLiveLinkRoleTrait::GetFrameInterpolationProcessorClasses(TSubclassOf<ULiveLinkRole> Role)
```

AST · строки 91–94

```
93 Возвращает LiveLinkRoleTemplate::GetTArrayClasses<ULiveLinkFrameInterpolationProcessor>(Role)
```

<a id="sym-1456572"></a>

## FLiveLinkRoleTrait::GetFramePreProcessorClasses

Source/Runtime/LiveLinkInterface/Private/LiveLinkRoleTrait.cpp, строка 97 · function

```
TArray<TSubclassOf<ULiveLinkFramePreProcessor>> FLiveLinkRoleTrait::GetFramePreProcessorClasses(TSubclassOf<ULiveLinkRole> Role)
```

AST · строки 97–100

```
99 Возвращает LiveLinkRoleTemplate::GetTArrayClasses<ULiveLinkFramePreProcessor>(Role)
```

<a id="sym-1456573"></a>

## FLiveLinkRoleTrait::GetFrameTranslatorClassesTo

Source/Runtime/LiveLinkInterface/Private/LiveLinkRoleTrait.cpp, строка 103 · function

```
TArray<TSubclassOf<ULiveLinkFrameTranslator>> FLiveLinkRoleTrait::GetFrameTranslatorClassesTo(TSubclassOf<ULiveLinkRole> Role)
```

AST · строки 103–120

```
105 Объявляет — TArray<TSubclassOf<ULiveLinkFrameTranslator>> Results;
106 Если (Role.Get())
108   Цикл — for (TObjectIterator<UClass> Itt; Itt; ++Itt)
110     Если (Itt->IsChildOf(ULiveLinkFrameTranslator::StaticClass()) && !Itt->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated))
112       Если (Itt->GetDefaultObject<ULiveLinkFrameTranslator>()->GetToRole() == Role)
114         Вызывает Results.Add(*Itt)
119 Возвращает Results
```

<a id="sym-1456574"></a>

## FLiveLinkRoleTrait::GetFrameTranslatorClassesFrom

Source/Runtime/LiveLinkInterface/Private/LiveLinkRoleTrait.cpp, строка 122 · function

```
TArray<TSubclassOf<ULiveLinkFrameTranslator>> FLiveLinkRoleTrait::GetFrameTranslatorClassesFrom(TSubclassOf<ULiveLinkRole> Role)
```

AST · строки 122–140

```
124 Объявляет — TArray<TSubclassOf<ULiveLinkFrameTranslator>> Results;
125 Если (Role.Get())
127   Цикл — for (TObjectIterator<UClass> Itt; Itt; ++Itt)
129     Если (Itt->IsChildOf(ULiveLinkFrameTranslator::StaticClass()) && !Itt->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated))
131       Если (Itt->GetDefaultObject<ULiveLinkFrameTranslator>()->GetFromRole() == Role)
133         Вызывает Results.Add(*Itt)
139 Возвращает Results
```

<a id="sym-1456575"></a>

## FLiveLinkRoleTrait::GetVirtualSubjectClasses

Source/Runtime/LiveLinkInterface/Private/LiveLinkRoleTrait.cpp, строка 143 · function

```
TArray<TSubclassOf<ULiveLinkVirtualSubject>> FLiveLinkRoleTrait::GetVirtualSubjectClasses()
```

AST · строки 143–146

```
145 Возвращает LiveLinkRoleTemplate::GetTArrayClasses<ULiveLinkVirtualSubject>()
```

<a id="sym-1456576"></a>

## FLiveLinkRoleTrait::GetVirtualSubjectClasses

Source/Runtime/LiveLinkInterface/Private/LiveLinkRoleTrait.cpp, строка 148 · function

```
TArray<TSubclassOf<ULiveLinkVirtualSubject>> FLiveLinkRoleTrait::GetVirtualSubjectClasses(TSubclassOf<ULiveLinkRole> Role)
```

AST · строки 148–151

```
150 Возвращает LiveLinkRoleTemplate::GetTArrayClasses<ULiveLinkVirtualSubject>(Role)
```

<a id="sym-1456577"></a>

## FLiveLinkRoleTrait::GetControllerClass

Source/Runtime/LiveLinkInterface/Private/LiveLinkRoleTrait.cpp, строка 154 · function

```
TSubclassOf<ULiveLinkController> FLiveLinkRoleTrait::GetControllerClass(TSubclassOf<ULiveLinkRole> Role)
```

AST · строки 154–157

```
156 Возвращает LiveLinkRoleTemplate::GetTClasses<ULiveLinkController>(Role)
```

<a id="sym-1456578"></a>

## FLiveLinkRoleTrait::Validate

Source/Runtime/LiveLinkInterface/Private/LiveLinkRoleTrait.cpp, строка 160 · function

```
bool FLiveLinkRoleTrait::Validate(TSubclassOf<ULiveLinkRole> Role,const FLiveLinkStaticDataStruct & StaticData)
```

AST · строки 160–168

```
162 Объявляет — UClass* RoleClass = Role.Get();
163 Если (RoleClass && StaticData.GetStruct())
165   Возвращает StaticData.GetStruct() == RoleClass->GetDefaultObject<ULiveLinkRole>()->GetStaticDataStruct()
167 Возвращает false
```

<a id="sym-1456579"></a>

## FLiveLinkRoleTrait::Validate

Source/Runtime/LiveLinkInterface/Private/LiveLinkRoleTrait.cpp, строка 170 · function

```
bool FLiveLinkRoleTrait::Validate(TSubclassOf<ULiveLinkRole> Role,const FLiveLinkFrameDataStruct & FrameData)
```

AST · строки 170–178

```
172 Объявляет — UClass* RoleClass = Role.Get();
173 Если (RoleClass && FrameData.GetStruct())
175   Возвращает FrameData.GetStruct() == RoleClass->GetDefaultObject<ULiveLinkRole>()->GetFrameDataStruct()
177 Возвращает false
```

<a id="sym-1456580"></a>

## ULiveLinkSourceFactory::BuildCreationPanel

Source/Runtime/LiveLinkInterface/Private/LiveLinkSourceFactory.cpp, строка 10 · function

```
TSharedPtr<SWidget> ULiveLinkSourceFactory::BuildCreationPanel(FOnLiveLinkSourceCreated OnLiveLinkSourceCreated) const
```

AST · строки 10–13

```
12 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-1456581"></a>

## ULiveLinkSourceFactory::CreateSourceCreationPanel

Source/Runtime/LiveLinkInterface/Private/LiveLinkSourceFactory.cpp, строка 15 · function

```
TSharedPtr<SWidget> ULiveLinkSourceFactory::CreateSourceCreationPanel()
```

AST · строки 15–18

```
17 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-1456582"></a>

## ULiveLinkSourceFactory::OnSourceCreationPanelClosed

Source/Runtime/LiveLinkInterface/Private/LiveLinkSourceFactory.cpp, строка 20 · function

```
TSharedPtr<ILiveLinkSource> ULiveLinkSourceFactory::OnSourceCreationPanelClosed(bool bMakeSource)
```

AST · строки 20–23

```
22 Возвращает TSharedPtr<ILiveLinkSource>()
```

<a id="sym-1456583"></a>

## ULiveLinkSourceFactory::CreateSource

Source/Runtime/LiveLinkInterface/Private/LiveLinkSourceFactory.cpp, строка 25 · function

```
TSharedPtr<ILiveLinkSource> ULiveLinkSourceFactory::CreateSource(const FLiveLinkSourcePreset & SourcePreset)
```

AST · строки 25–29

```
27 Вызывает check(SourcePreset.Settings)
28 Возвращает CreateSource(SourcePreset.Settings->ConnectionString)
```

<a id="sym-1456584"></a>

## ULiveLinkSourceSettings::ULiveLinkSourceSettings

Source/Runtime/LiveLinkInterface/Private/LiveLinkSourceSettings.cpp, строка 9 · function

```
ULiveLinkSourceSettings::ULiveLinkSourceSettings()
```

AST · строки 9–15

```
11 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
13   Записывает в BufferSettings.MaxNumberOfFrameToBuffered значение GetDefault<ULiveLinkDefaultSourceSettings>()->DefaultSourceFrameBufferSize
```

<a id="sym-1456585"></a>

## ULiveLinkSourceSettings::GetSourceNameOverride

Source/Runtime/LiveLinkInterface/Private/LiveLinkSourceSettings.cpp, строка 17 · function

```
FText ULiveLinkSourceSettings::GetSourceNameOverride(ULiveLinkSubjectSettings * SubjectSettings,FText SourceType)
```

AST · строки 17–24

```
19 Если (!SubjectSettings->OriginalSourceName.IsNone())
21   Возвращает FText::Format(INVTEXT("{0} ({1})"), FText::FromName(SubjectSettings->OriginalSourceName), SourceType)
23 Возвращает SourceType
```

<a id="sym-1456586"></a>

## ULiveLinkSourceSettings::Serialize

Source/Runtime/LiveLinkInterface/Private/LiveLinkSourceSettings.cpp, строка 26 · function

```
void ULiveLinkSourceSettings::Serialize(FArchive & Ar)
```

AST · строки 26–31

```
28 Вызывает Super::Serialize(Ar)
30 Вызывает Ar.UsingCustomVersion(FEnterpriseObjectVersion::GUID)
```

<a id="sym-1456587"></a>

## ULiveLinkSourceSettings::CanEditChange

Source/Runtime/LiveLinkInterface/Private/LiveLinkSourceSettings.cpp, строка 34 · function

```
bool ULiveLinkSourceSettings::CanEditChange(const FProperty * InProperty) const
```

AST · строки 34–56

```
36 Если (Super::CanEditChange(InProperty))
38   Если (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(FLiveLinkSourceBufferManagementSettings, TimecodeFrameOffset) || InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(FLiveLinkSourceBufferManagementSettings, ValidTimecodeFrame) || InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(FLiveLinkSourceBufferManagementSettings, bValidTimecodeFrameEnabled) || InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(FLiveLinkSourceBufferManagementSettings, bUseTimecodeSmoothLatest))
43     Возвращает Mode == ELiveLinkSourceMode::Timecode
46   Если (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(FLiveLinkSourceBufferManagementSettings, ValidEngineTime) || InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(FLiveLinkSourceBufferManagementSettings, EngineTimeOffset) || InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(FLiveLinkSourceBufferManagementSettings, bValidEngineTimeEnabled))
50     Возвращает Mode == ELiveLinkSourceMode::EngineTime
53   Возвращает true
55 Возвращает false
```

<a id="sym-1456588"></a>

## ULiveLinkSubjectSettings::ULiveLinkSubjectSettings

Source/Runtime/LiveLinkInterface/Private/LiveLinkSubjectSettings.cpp, строка 16 · function

```
ULiveLinkSubjectSettings::ULiveLinkSubjectSettings()
```

AST · строки 16–22

```
18 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
20   Записывает в bRebroadcastSubject значение GetDefault<ULiveLinkDefaultSubjectSettings>()->bRebroadcastSubjectsByDefault
```

<a id="sym-1456589"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/LiveLinkInterface/Private/LiveLinkSubjectSettings.cpp, строка 25 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogLiveLinkSubjectSettings,Warning,Warning)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1456590"></a>

## ULiveLinkSubjectSettings::ValidateProcessors

Source/Runtime/LiveLinkInterface/Private/LiveLinkSubjectSettings.cpp, строка 28 · function

```
bool ULiveLinkSubjectSettings::ValidateProcessors()
```

AST · строки 28–92

```
30 Объявляет — UClass* RoleClass = Role.Get();
31 Если (RoleClass == nullptr)
33   Вызывает PreProcessors.Reset()
34   Записывает в InterpolationProcessor значение nullptr
35   Вызывает Translators.Reset()
36   Возвращает false
38 Иначе
40   Объявляет — bool bValidProcessors = true;
41   Цикл — for (int32 Index = 0; Index < PreProcessors.Num(); ++Index)
43     Если (ULiveLinkFramePreProcessor* PreProcessor = PreProcessors[Index])
45       Вызывает check(PreProcessor->GetRole() != nullptr)
46       Если (!RoleClass->IsChildOf(PreProcessor->GetRole()))
48         Вызывает UE_LOGF(LogLiveLinkSubjectSettings, Warning, "Role '%ls' is not supported by pre processors '%ls'", *RoleClass->GetName(), *PreProcessor->GetName())
49         Записывает в PreProcessors[Index] значение nullptr
50         Записывает в bValidProcessors значение false
55   Если (InterpolationProcessor)
57     Вызывает check(InterpolationProcessor->GetRole() != nullptr)
58     Если (!RoleClass->IsChildOf(InterpolationProcessor->GetRole()))
60       Вызывает UE_LOGF(LogLiveLinkSubjectSettings, Warning, "Role '%ls' is not supported by interpolation '%ls'", *RoleClass->GetName(), *InterpolationProcessor->GetName())
61       Записывает в InterpolationProcessor значение nullptr
62       Записывает в bValidProcessors значение false
66   Цикл — for (int32 Index = 0; Index < Translators.Num(); ++Index)
68     Если (ULiveLinkFrameTranslator* Translator = Translators[Index])
70       Вызывает check(Translator->GetFromRole() != nullptr)
71       Если (!RoleClass->IsChildOf(Translator->GetFromRole()))
73         Вызывает UE_LOGF(LogLiveLinkSubjectSettings, Warning, "Role '%ls' is not supported by translator '%ls'", *RoleClass->GetName(), *Translator->GetName())
74         Записывает в Translators[Index] значение nullptr
75         Записывает в bValidProcessors значение false
80   Если (Remapper)
82     Если (!RoleClass->IsChildOf(Remapper->GetSupportedRole()))
84       Вызывает UE_LOGF(LogLiveLinkSubjectSettings, Warning, "Role '%ls' is not supported by remapper '%ls', only %ls is supported", *RoleClass->GetName(), *Remapper->GetName(), *Remapper->GetSupportedRole()->GetName())
85       Записывает в Remapper значение nullptr
86       Записывает в bValidProcessors значение false
90   Возвращает bValidProcessors
```

<a id="sym-1456591"></a>

## ULiveLinkSubjectSettings::PreEditChange

Source/Runtime/LiveLinkInterface/Private/LiveLinkSubjectSettings.cpp, строка 96 · function

```
void ULiveLinkSubjectSettings::PreEditChange(FProperty * Property)
```

AST · строки 96–102

```
98 Если (Property && Property->GetName() == GET_MEMBER_NAME_CHECKED(ULiveLinkSubjectSettings, Remapper))
100   Записывает в RemapperBeingReset значение TStrongObjectPtr<ULiveLinkSubjectRemapper>(Remapper)
```

<a id="sym-1456592"></a>

## ULiveLinkSubjectSettings::PostEditChangeChainProperty

Source/Runtime/LiveLinkInterface/Private/LiveLinkSubjectSettings.cpp, строка 104 · function

```
void ULiveLinkSubjectSettings::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 104–130

```
106 Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ULiveLinkSubjectSettings, PreProcessors) || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ULiveLinkSubjectSettings, InterpolationProcessor) || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ULiveLinkSubjectSettings, Translators) || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ULiveLinkSubjectSettings, Remapper))
111   Вызывает ValidateProcessors()
113   Если (Remapper && !Remapper->BoneNameMap.Num())
115     Вызывает Remapper->Initialize(Key)
118   Объявляет — ILiveLinkClient& LiveLinkClient = static_cast<ILiveLinkClient&>(IModularFeatures::Get().GetModularFeature<ILiveLinkClient&>(ILiveLinkClient::ModularFeatureName));
120   Если (!Remapper && RemapperBeingReset)
123     Вызывает LiveLinkClient.ClearOverrideStaticData_AnyThread(Key)
127 Вызывает RemapperBeingReset.Reset()
129 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
```

<a id="sym-1456593"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/LiveLinkInterface/Private/LiveLinkVirtualSubject.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogLiveLinkVirtualSubject,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1456594"></a>

## ULiveLinkVirtualSubject::Initialize

Source/Runtime/LiveLinkInterface/Private/LiveLinkVirtualSubject.cpp, строка 12 · function

```
void ULiveLinkVirtualSubject::Initialize(FLiveLinkSubjectKey InSubjectKey,TSubclassOf<ULiveLinkRole> InRole,ILiveLinkClient * InLiveLinkClient)
```

AST · строки 12–20

```
16 Вызывает check(Role == InRole)
18 Записывает в SubjectKey значение InSubjectKey
19 Записывает в LiveLinkClient значение InLiveLinkClient
```

<a id="sym-1456595"></a>

## ULiveLinkVirtualSubject::Update

Source/Runtime/LiveLinkInterface/Private/LiveLinkVirtualSubject.cpp, строка 22 · function

```
void ULiveLinkVirtualSubject::Update()
```

AST · строки 22–29

```
25 Вызывает InvalidateStaticData()
26 Вызывает InvalidateFrameData()
28 Вызывает UpdateTranslatorsForThisFrame()
```

<a id="sym-1456596"></a>

## ULiveLinkVirtualSubject::EvaluateFrame

Source/Runtime/LiveLinkInterface/Private/LiveLinkVirtualSubject.cpp, строка 32 · function

```
bool ULiveLinkVirtualSubject::EvaluateFrame(TSubclassOf<ULiveLinkRole> InDesiredRole,FLiveLinkSubjectFrameData & OutFrame)
```

AST · строки 32–37

```
35 Объявляет — FScopeLock Lock(&SnapshotAccessCriticalSection);
36 Возвращает ILiveLinkSubject::EvaluateFrame(InDesiredRole, OutFrame)
```

<a id="sym-1456597"></a>

## ULiveLinkVirtualSubject::ClearFrames

Source/Runtime/LiveLinkInterface/Private/LiveLinkVirtualSubject.cpp, строка 39 · function

```
void ULiveLinkVirtualSubject::ClearFrames()
```

AST · строки 39–43

```
41 Объявляет — FScopeLock Lock(&SnapshotAccessCriticalSection);
42 Вызывает CurrentFrameSnapshot.StaticData.Reset()
```

<a id="sym-1456598"></a>

## ULiveLinkVirtualSubject::HasValidFrameSnapshot

Source/Runtime/LiveLinkInterface/Private/LiveLinkVirtualSubject.cpp, строка 46 · function

```
bool ULiveLinkVirtualSubject::HasValidFrameSnapshot() const
```

AST · строки 46–49

```
48 Возвращает CurrentFrameSnapshot.StaticData.IsValid() && CurrentFrameSnapshot.FrameData.IsValid()
```

<a id="sym-1456599"></a>

## ULiveLinkVirtualSubject::GetFrameTimes

Source/Runtime/LiveLinkInterface/Private/LiveLinkVirtualSubject.cpp, строка 51 · function

```
TArray<FLiveLinkTime> ULiveLinkVirtualSubject::GetFrameTimes() const
```

AST · строки 51–61

```
53 Если (!HasValidFrameSnapshot())
55   Возвращает TArray<FLiveLinkTime>()
58 Объявляет — TArray<FLiveLinkTime> Result;
59 Вызывает Result.Emplace(CurrentFrameSnapshot.FrameData.GetBaseData()->WorldTime.GetOffsettedTime(), CurrentFrameSnapshot.FrameData.GetBaseData()->MetaData.SceneTime)
60 Возвращает Result
```

<a id="sym-1456600"></a>

## ULiveLinkVirtualSubject::IsPaused

Source/Runtime/LiveLinkInterface/Private/LiveLinkVirtualSubject.cpp, строка 63 · function

```
bool ULiveLinkVirtualSubject::IsPaused() const
```

AST · строки 63–66

```
65 Возвращает bPaused
```

<a id="sym-1456601"></a>

## ULiveLinkVirtualSubject::PauseSubject

Source/Runtime/LiveLinkInterface/Private/LiveLinkVirtualSubject.cpp, строка 68 · function

```
void ULiveLinkVirtualSubject::PauseSubject()
```

Выполняет присваивание bPaused из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 68–71

```
70 Записывает в bPaused значение true
```

<a id="sym-1456602"></a>

## ULiveLinkVirtualSubject::UnpauseSubject

Source/Runtime/LiveLinkInterface/Private/LiveLinkVirtualSubject.cpp, строка 73 · function

```
void ULiveLinkVirtualSubject::UnpauseSubject()
```

Выполняет присваивание bPaused из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 73–76

```
75 Записывает в bPaused значение false
```

<a id="sym-1456603"></a>

## ULiveLinkVirtualSubject::HasValidStaticData

Source/Runtime/LiveLinkInterface/Private/LiveLinkVirtualSubject.cpp, строка 78 · function

```
bool ULiveLinkVirtualSubject::HasValidStaticData() const
```

Возвращает результат CurrentFrameSnapshot.StaticData.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает CurrentFrameSnapshot.StaticData.IsValid()
```

<a id="sym-1456604"></a>

## ULiveLinkVirtualSubject::HasValidFrameData

Source/Runtime/LiveLinkInterface/Private/LiveLinkVirtualSubject.cpp, строка 83 · function

```
bool ULiveLinkVirtualSubject::HasValidFrameData() const
```

Возвращает результат CurrentFrameSnapshot.FrameData.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает CurrentFrameSnapshot.FrameData.IsValid()
```

<a id="sym-1456605"></a>

## ULiveLinkVirtualSubject::DependsOnSubject

Source/Runtime/LiveLinkInterface/Private/LiveLinkVirtualSubject.cpp, строка 88 · function

```
bool ULiveLinkVirtualSubject::DependsOnSubject(FName SubjectName) const
```

Возвращает результат Subjects.Contains с аргументами SubjectName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает Subjects.Contains(SubjectName)
```

<a id="sym-1456606"></a>

## ULiveLinkVirtualSubject::GetState

Source/Runtime/LiveLinkInterface/Private/LiveLinkVirtualSubject.cpp, строка 93 · function

```
ELiveLinkSubjectState ULiveLinkVirtualSubject::GetState() const
```

AST · строки 93–107

```
95 Если (IsPaused())
97   Возвращает ELiveLinkSubjectState::Paused
99 Иначе
99   Если (HasValidFrameSnapshot())
101     Возвращает ELiveLinkSubjectState::Connected
103   Иначе
105     Возвращает ELiveLinkSubjectState::InvalidOrDisabled
```

<a id="sym-1456607"></a>

## ULiveLinkVirtualSubject::UpdateTranslatorsForThisFrame

Source/Runtime/LiveLinkInterface/Private/LiveLinkVirtualSubject.cpp, строка 109 · function

```
void ULiveLinkVirtualSubject::UpdateTranslatorsForThisFrame()
```

AST · строки 109–124

```
112 Вызывает CurrentFrameTranslators.Reset()
113 Перебор — for (ULiveLinkFrameTranslator* Translator : FrameTranslators)
115   Если (Translator)
117     Объявляет — ULiveLinkFrameTranslator::FWorkerSharedPtr NewTranslator = Translator->FetchWorker();
118     Если (NewTranslator.IsValid())
120       Вызывает CurrentFrameTranslators.Add(NewTranslator)
```

<a id="sym-1456608"></a>

## ULiveLinkVirtualSubject::UpdateStaticDataSnapshot

Source/Runtime/LiveLinkInterface/Private/LiveLinkVirtualSubject.cpp, строка 126 · function

```
void ULiveLinkVirtualSubject::UpdateStaticDataSnapshot(FLiveLinkStaticDataStruct && NewStaticData)
```

AST · строки 126–130

```
128 Объявляет — FScopeLock Lock(&SnapshotAccessCriticalSection);
129 Записывает в CurrentFrameSnapshot.StaticData значение MoveTemp(NewStaticData)
```

<a id="sym-1456609"></a>

## ULiveLinkVirtualSubject::UpdateFrameDataSnapshot

Source/Runtime/LiveLinkInterface/Private/LiveLinkVirtualSubject.cpp, строка 132 · function

```
void ULiveLinkVirtualSubject::UpdateFrameDataSnapshot(FLiveLinkFrameDataStruct && NewFrameData)
```

AST · строки 132–136

```
134 Объявляет — FScopeLock Lock(&SnapshotAccessCriticalSection);
135 Записывает в CurrentFrameSnapshot.FrameData значение MoveTemp(NewFrameData)
```

<a id="sym-1456610"></a>

## ULiveLinkVirtualSubject::InvalidateStaticData

Source/Runtime/LiveLinkInterface/Private/LiveLinkVirtualSubject.cpp, строка 138 · function

```
void ULiveLinkVirtualSubject::InvalidateStaticData()
```

AST · строки 138–142

```
140 Объявляет — FScopeLock Lock(&SnapshotAccessCriticalSection);
141 Вызывает CurrentFrameSnapshot.StaticData.Reset()
```

<a id="sym-1456611"></a>

## ULiveLinkVirtualSubject::InvalidateFrameData

Source/Runtime/LiveLinkInterface/Private/LiveLinkVirtualSubject.cpp, строка 144 · function

```
void ULiveLinkVirtualSubject::InvalidateFrameData()
```

AST · строки 144–148

```
146 Объявляет — FScopeLock Lock(&SnapshotAccessCriticalSection);
147 Вызывает CurrentFrameSnapshot.FrameData.Reset()
```

<a id="sym-1456612"></a>

## ULiveLinkVirtualSubject::ValidateTranslators

Source/Runtime/LiveLinkInterface/Private/LiveLinkVirtualSubject.cpp, строка 150 · function

```
bool ULiveLinkVirtualSubject::ValidateTranslators()
```

AST · строки 150–176

```
152 Объявляет — UClass* RoleClass = Role.Get();
153 Если (RoleClass == nullptr)
155   Вызывает FrameTranslators.Reset()
156   Возвращает false
158 Иначе
160   Цикл — for (int32 Index = 0; Index < FrameTranslators.Num(); ++Index)
162     Если (ULiveLinkFrameTranslator* Translator = FrameTranslators[Index])
164       Вызывает check(Translator->GetFromRole() != nullptr)
165       Если (!RoleClass->IsChildOf(Translator->GetFromRole()))
167         Вызывает UE_LOGF(LogLiveLinkVirtualSubject, Warning, "Role '%ls' is not supported by translator '%ls'", *RoleClass->GetName(), *Translator->GetName())
168         Записывает в FrameTranslators[Index] значение nullptr
169         Возвращает false
175 Возвращает true
```

<a id="sym-1456613"></a>

## ULiveLinkVirtualSubject::PostEditChangeProperty

Source/Runtime/LiveLinkInterface/Private/LiveLinkVirtualSubject.cpp, строка 179 · function

```
void ULiveLinkVirtualSubject::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 179–188

```
181 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
183 Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ULiveLinkVirtualSubject, FrameTranslators))
185   Вызывает ValidateTranslators()
186   Вызывает SetStaticDataAsRebroadcasted(false)
```

<a id="sym-1456614"></a>

## FCachedSubjectFrame::FCachedSubjectFrame

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationBlueprintStructs.cpp, строка 12 · function

```
FCachedSubjectFrame::FCachedSubjectFrame()
```

AST · строки 12–16

```
13 Инициализирует — : bHaveCachedCurves(false)
14 Пустое тело функции.
```

<a id="sym-1456615"></a>

## FCachedSubjectFrame::FCachedSubjectFrame

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationBlueprintStructs.cpp, строка 18 · function

```
FCachedSubjectFrame::FCachedSubjectFrame(const FLiveLinkSkeletonStaticData * InStaticData,const FLiveLinkAnimationFrameData * InAnimData)
```

AST · строки 18–35

```
19 Инициализирует — : bHaveCachedCurves(false)
21 Записывает в SourceSkeletonData значение *InStaticData
22 Записывает в SourceAnimationFrameData значение *InAnimData
24 Объявляет — const int32 NumTransforms = InAnimData->Transforms.Num();
25 Вызывает check(InStaticData->BoneNames.Num() == NumTransforms)
26 Вызывает check(InStaticData->BoneParents.Num() == NumTransforms)
27 Вызывает check(InStaticData->PropertyNames.Num() == InAnimData->PropertyValues.Num())
28 Вызывает CachedRootSpaceTransforms.SetNum(NumTransforms)
29 Вызывает CachedChildTransformIndices.SetNum(NumTransforms)
30 Цикл — for (int32 i = 0; i < NumTransforms; ++i)
32   Записывает в CachedRootSpaceTransforms[i].Key значение false
33   Записывает в CachedChildTransformIndices[i].Key значение false
```

<a id="sym-1456616"></a>

## FCachedSubjectFrame::SetCurvesFromCache

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationBlueprintStructs.cpp, строка 37 · function

```
void FCachedSubjectFrame::SetCurvesFromCache(TMap<FName,float> & OutCurves) const
```

AST · строки 37–45

```
39 Если (!bHaveCachedCurves)
42   Вызывает CacheCurves()
44 Записывает в OutCurves значение CachedCurves
```

<a id="sym-1456617"></a>

## FCachedSubjectFrame::GetCurveValueByName

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationBlueprintStructs.cpp, строка 47 · function

```
bool FCachedSubjectFrame::GetCurveValueByName(FName InCurveName,float & OutCurveValue) const
```

AST · строки 47–63

```
49 Если (!bHaveCachedCurves)
52   Вызывает CacheCurves()
54 Если (const float* ValuePtr = CachedCurves.Find(InCurveName))
56   Если (FMath::IsFinite(*ValuePtr))
58     Записывает в OutCurveValue значение *ValuePtr
59     Возвращает true
62 Возвращает false
```

<a id="sym-1456618"></a>

## FCachedSubjectFrame::GetSubjectMetadata

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationBlueprintStructs.cpp, строка 65 · function

```
void FCachedSubjectFrame::GetSubjectMetadata(FSubjectMetadata & OutSubjectMetadata) const
```

AST с фрагментами · строки 65–73

```
67 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS OutSubjectMetadata.StringMetadata = SourceAnimationFrameData.MetaData.StringMetaData;
69 Объявляет — FQualifiedFrameTime QualifiedFrameTime = SourceAnimationFrameData.MetaData.SceneTime;
70 Записывает в OutSubjectMetadata.SceneTimecode значение FTimecode::FromFrameNumber(QualifiedFrameTime.Time.FrameNumber, QualifiedFrameTime.Rate, false)
71 Записывает в OutSubjectMetadata.SceneFramerate значение QualifiedFrameTime.Rate
72 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1456619"></a>

## FCachedSubjectFrame::GetNumberOfTransforms

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationBlueprintStructs.cpp, строка 75 · function

```
int32 FCachedSubjectFrame::GetNumberOfTransforms() const
```

Возвращает результат SourceAnimationFrameData.Transforms.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает SourceAnimationFrameData.Transforms.Num()
```

<a id="sym-1456620"></a>

## FCachedSubjectFrame::GetTransformNames

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationBlueprintStructs.cpp, строка 80 · function

```
void FCachedSubjectFrame::GetTransformNames(TArray<FName> & OutTransformNames) const
```

AST · строки 80–83

```
82 Записывает в OutTransformNames значение SourceSkeletonData.GetBoneNames()
```

<a id="sym-1456621"></a>

## FCachedSubjectFrame::GetTransformName

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationBlueprintStructs.cpp, строка 85 · function

```
void FCachedSubjectFrame::GetTransformName(const int32 InTransformIndex,FName & OutName) const
```

AST · строки 85–95

```
87 Если (IsValidTransformIndex(InTransformIndex))
89   Записывает в OutName значение SourceSkeletonData.GetBoneNames()[InTransformIndex]
91 Иначе
93   Записывает в OutName значение TEXT("None")
```

<a id="sym-1456622"></a>

## FCachedSubjectFrame::GetTransformIndexFromName

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationBlueprintStructs.cpp, строка 97 · function

```
int32 FCachedSubjectFrame::GetTransformIndexFromName(FName InTransformName) const
```

AST · строки 97–100

```
99 Возвращает SourceSkeletonData.GetBoneNames().IndexOfByKey(InTransformName)
```

<a id="sym-1456623"></a>

## FCachedSubjectFrame::GetParentTransformIndex

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationBlueprintStructs.cpp, строка 102 · function

```
int32 FCachedSubjectFrame::GetParentTransformIndex(const int32 InTransformIndex) const
```

AST · строки 102–112

```
104 Если (IsValidTransformIndex(InTransformIndex))
106   Возвращает SourceSkeletonData.GetBoneParents()[InTransformIndex]
108 Иначе
110   Возвращает -1
```

<a id="sym-1456624"></a>

## FCachedSubjectFrame::GetChildTransformIndices

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationBlueprintStructs.cpp, строка 114 · function

```
void FCachedSubjectFrame::GetChildTransformIndices(const int32 InTransformIndex,TArray<int32> & OutChildIndices) const
```

AST · строки 114–137

```
116 Вызывает OutChildIndices.Reset()
117 Если (IsValidTransformIndex(InTransformIndex))
119   Объявляет — TPair<bool, TArray<int32>>& ChildIndicesCache = CachedChildTransformIndices[InTransformIndex];
120   Объявляет — bool bHasValidCache = ChildIndicesCache.Key;
121   Объявляет — TArray<int32>& CachedChildIndices = ChildIndicesCache.Value;
122   Если (!bHasValidCache)
125     Объявляет — const TArray<int32>& BoneParents = SourceSkeletonData.GetBoneParents();
126     Цикл — for (int32 ChildIndex = 0; ChildIndex < BoneParents.Num(); ++ChildIndex)
128       Если (BoneParents[ChildIndex] == InTransformIndex)
130         Вызывает CachedChildIndices.Emplace(ChildIndex)
133     Записывает в ChildIndicesCache.Key значение true
135   Записывает в OutChildIndices значение CachedChildIndices
```

<a id="sym-1456625"></a>

## FCachedSubjectFrame::GetTransformParentSpace

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationBlueprintStructs.cpp, строка 139 · function

```
void FCachedSubjectFrame::GetTransformParentSpace(const int32 InTransformIndex,FTransform & OutTransform) const
```

AST · строки 139–148

```
142 Записывает в OutTransform значение FTransform::Identity
144 Если (IsValidTransformIndex(InTransformIndex))
146   Записывает в OutTransform значение SourceAnimationFrameData.Transforms[InTransformIndex]
```

<a id="sym-1456626"></a>

## FCachedSubjectFrame::GetTransformRootSpace

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationBlueprintStructs.cpp, строка 150 · function

```
void FCachedSubjectFrame::GetTransformRootSpace(const int32 InTransformIndex,FTransform & OutTransform) const
```

AST · строки 150–181

```
153 Записывает в OutTransform значение FTransform::Identity
154 Если (IsValidTransformIndex(InTransformIndex))
156   Объявляет — TPair<bool, FTransform>& RootSpaceCache = CachedRootSpaceTransforms[InTransformIndex];
157   Объявляет — bool bHasValidCache = RootSpaceCache.Key;
159   Если (bHasValidCache)
161     Записывает в OutTransform значение RootSpaceCache.Value
164   Иначе
166     Объявляет — const TArray<int32>& BoneParents = SourceSkeletonData.GetBoneParents();
167     Объявляет — int32 ParentIndex = BoneParents[InTransformIndex];
169     Объявляет — const FTransform& LocalSpaceTransform = SourceAnimationFrameData.Transforms[InTransformIndex];
171     Объявляет — FTransform ParentRootSpaceTransform;
172     Вызывает GetTransformRootSpace(ParentIndex, ParentRootSpaceTransform)
174     Записывает в OutTransform значение LocalSpaceTransform * ParentRootSpaceTransform
177     Записывает в RootSpaceCache.Key значение true
178     Записывает в RootSpaceCache.Value значение OutTransform
```

<a id="sym-1456627"></a>

## FCachedSubjectFrame::GetRootIndex

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationBlueprintStructs.cpp, строка 183 · function

```
int32 FCachedSubjectFrame::GetRootIndex() const
```

AST · строки 183–187

```
185 Объявляет — const TArray<int32>& BoneParents = SourceSkeletonData.GetBoneParents();
186 Возвращает BoneParents.IndexOfByPredicate([](const int32& ParentIndex) { return ParentIndex < 0; })
```

<a id="sym-1456628"></a>

## FCachedSubjectFrame::GetRootIndex::__anonc889f6100102

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationBlueprintStructs.cpp, строка 186 · function

```
FCachedSubjectFrame::GetRootIndex::__anonc889f6100102(const int32& ParentIndex)
```

Лямбда AST · строки 186–186

```
186 Захват лямбды — []
186 Возвращает ParentIndex < 0
```

<a id="sym-1456629"></a>

## FCachedSubjectFrame::CacheCurves

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationBlueprintStructs.cpp, строка 189 · function

```
void FCachedSubjectFrame::CacheCurves() const
```

AST · строки 189–205

```
191 Записывает в bHaveCachedCurves значение false
192 Вызывает CachedCurves.Reset()
194 Объявляет — const TArray<FName>& CurveNames = SourceSkeletonData.PropertyNames;
195 Если (CurveNames.Num() == SourceAnimationFrameData.PropertyValues.Num())
197   Вызывает CachedCurves.Reserve(CurveNames.Num())
198   Цикл — for (int32 CurveIdx = 0; CurveIdx < CurveNames.Num(); ++CurveIdx)
200     Вызывает CachedCurves.Add(CurveNames[CurveIdx], SourceAnimationFrameData.PropertyValues[CurveIdx])
203   Записывает в bHaveCachedCurves значение true
```

<a id="sym-1456630"></a>

## FCachedSubjectFrame::IsValidTransformIndex

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationBlueprintStructs.cpp, строка 207 · function

```
bool FCachedSubjectFrame::IsValidTransformIndex(int32 InTransformIndex) const
```

AST · строки 207–210

```
209 Возвращает (InTransformIndex >= 0) && (InTransformIndex < SourceAnimationFrameData.Transforms.Num())
```

<a id="sym-1456631"></a>

## FLiveLinkTransform::FLiveLinkTransform

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationBlueprintStructs.cpp, строка 214 · function

```
FLiveLinkTransform::FLiveLinkTransform()
```

AST · строки 214–220

```
217 Инициализирует — : TransformIndex(-1)
218 Пустое тело функции.
```

<a id="sym-1456632"></a>

## FLiveLinkTransform::GetName

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationBlueprintStructs.cpp, строка 222 · function

```
void FLiveLinkTransform::GetName(FName & OutName) const
```

AST · строки 222–228

```
224 Если (CachedFrame.IsValid())
226   Вызывает CachedFrame->GetTransformName(TransformIndex, OutName)
```

<a id="sym-1456633"></a>

## FLiveLinkTransform::GetTransformParentSpace

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationBlueprintStructs.cpp, строка 230 · function

```
void FLiveLinkTransform::GetTransformParentSpace(FTransform & OutTransform) const
```

AST · строки 230–236

```
232 Если (CachedFrame.IsValid())
234   Вызывает CachedFrame->GetTransformParentSpace(TransformIndex, OutTransform)
```

<a id="sym-1456634"></a>

## FLiveLinkTransform::GetTransformRootSpace

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationBlueprintStructs.cpp, строка 238 · function

```
void FLiveLinkTransform::GetTransformRootSpace(FTransform & OutTransform) const
```

AST · строки 238–244

```
240 Если (CachedFrame.IsValid())
242   Вызывает CachedFrame->GetTransformRootSpace(TransformIndex, OutTransform)
```

<a id="sym-1456635"></a>

## FLiveLinkTransform::HasParent

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationBlueprintStructs.cpp, строка 246 · function

```
bool FLiveLinkTransform::HasParent() const
```

AST · строки 246–256

```
248 Если (CachedFrame.IsValid())
250   Возвращает CachedFrame->GetParentTransformIndex(TransformIndex) >= 0
252 Иначе
254   Возвращает false
```

<a id="sym-1456636"></a>

## FLiveLinkTransform::GetParent

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationBlueprintStructs.cpp, строка 258 · function

```
void FLiveLinkTransform::GetParent(FLiveLinkTransform & OutParentTransform) const
```

AST · строки 258–266

```
260 Если (CachedFrame.IsValid())
262   Объявляет — int32 ParentIndex = CachedFrame->GetParentTransformIndex(TransformIndex);
263   Вызывает OutParentTransform.SetCachedFrame(CachedFrame)
264   Вызывает OutParentTransform.SetTransformIndex(ParentIndex)
```

<a id="sym-1456637"></a>

## FLiveLinkTransform::GetChildCount

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationBlueprintStructs.cpp, строка 268 · function

```
int32 FLiveLinkTransform::GetChildCount() const
```

AST · строки 268–280

```
270 Если (CachedFrame.IsValid())
272   Объявляет — TArray<int32> ChildIndices;
273   Вызывает CachedFrame->GetChildTransformIndices(TransformIndex, ChildIndices)
274   Возвращает ChildIndices.Num()
276 Иначе
278   Возвращает 0
```

<a id="sym-1456638"></a>

## FLiveLinkTransform::GetChildren

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationBlueprintStructs.cpp, строка 282 · function

```
void FLiveLinkTransform::GetChildren(TArray<FLiveLinkTransform> & OutChildTransforms) const
```

AST · строки 282–296

```
284 Вызывает OutChildTransforms.Reset()
285 Если (CachedFrame.IsValid())
287   Объявляет — TArray<int32> ChildIndices;
288   Вызывает CachedFrame->GetChildTransformIndices(TransformIndex, ChildIndices)
289   Перебор — for (const int32 ChildIndex : ChildIndices)
291     Объявляет — int32 NewIndex = OutChildTransforms.AddDefaulted();
292     Вызывает OutChildTransforms[NewIndex].SetCachedFrame(CachedFrame)
293     Вызывает OutChildTransforms[NewIndex].SetTransformIndex(ChildIndex)
```

<a id="sym-1456639"></a>

## FLiveLinkTransform::SetCachedFrame

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationBlueprintStructs.cpp, строка 298 · function

```
void FLiveLinkTransform::SetCachedFrame(TSharedPtr<FCachedSubjectFrame> InCachedFrame)
```

Выполняет присваивание CachedFrame из InCachedFrame. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 298–301

```
300 Записывает в CachedFrame значение InCachedFrame
```

<a id="sym-1456640"></a>

## FLiveLinkTransform::SetTransformIndex

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationBlueprintStructs.cpp, строка 303 · function

```
void FLiveLinkTransform::SetTransformIndex(const int32 InTransformIndex)
```

Выполняет присваивание TransformIndex из InTransformIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 303–306

```
305 Записывает в TransformIndex значение InTransformIndex
```

<a id="sym-1456641"></a>

## FLiveLinkTransform::GetTransformIndex

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationBlueprintStructs.cpp, строка 308 · function

```
int32 FLiveLinkTransform::GetTransformIndex() const
```

AST · строки 308–311

```
310 Возвращает TransformIndex
```

<a id="sym-1456642"></a>

## FSubjectFrameHandle::GetCurves

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationBlueprintStructs.cpp, строка 315 · function

```
void FSubjectFrameHandle::GetCurves(TMap<FName,float> & OutCurves) const
```

AST · строки 315–321

```
317 Если (CachedFrame.IsValid())
319   Вызывает CachedFrame->SetCurvesFromCache(OutCurves)
```

<a id="sym-1456643"></a>

## FSubjectFrameHandle::GetCurveValueByName

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationBlueprintStructs.cpp, строка 323 · function

```
bool FSubjectFrameHandle::GetCurveValueByName(FName CurveName,float & CurveValue) const
```

AST · строки 323–330

```
325 Если (CachedFrame.IsValid())
327   Возвращает CachedFrame->GetCurveValueByName(CurveName, CurveValue)
329 Возвращает false
```

<a id="sym-1456644"></a>

## FSubjectFrameHandle::GetSubjectMetadata

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationBlueprintStructs.cpp, строка 332 · function

```
void FSubjectFrameHandle::GetSubjectMetadata(FSubjectMetadata & OutMetadata) const
```

AST · строки 332–338

```
334 Если (CachedFrame.IsValid())
336   Вызывает CachedFrame->GetSubjectMetadata(OutMetadata)
```

<a id="sym-1456645"></a>

## FSubjectFrameHandle::GetNumberOfTransforms

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationBlueprintStructs.cpp, строка 340 · function

```
int32 FSubjectFrameHandle::GetNumberOfTransforms() const
```

AST · строки 340–350

```
342 Если (CachedFrame.IsValid())
344   Возвращает CachedFrame->GetNumberOfTransforms()
346 Иначе
348   Возвращает 0
```

<a id="sym-1456646"></a>

## FSubjectFrameHandle::GetTransformNames

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationBlueprintStructs.cpp, строка 352 · function

```
void FSubjectFrameHandle::GetTransformNames(TArray<FName> & OutTransformNames) const
```

AST · строки 352–358

```
354 Если (CachedFrame.IsValid())
356   Вызывает CachedFrame->GetTransformNames(OutTransformNames)
```

<a id="sym-1456647"></a>

## FSubjectFrameHandle::GetRootTransform

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationBlueprintStructs.cpp, строка 360 · function

```
void FSubjectFrameHandle::GetRootTransform(FLiveLinkTransform & OutLiveLinkTransform) const
```

AST · строки 360–367

```
362 Вызывает OutLiveLinkTransform.SetCachedFrame(CachedFrame)
363 Если (CachedFrame.IsValid())
365   Вызывает OutLiveLinkTransform.SetTransformIndex(CachedFrame->GetRootIndex())
```

<a id="sym-1456648"></a>

## FSubjectFrameHandle::GetTransformByIndex

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationBlueprintStructs.cpp, строка 369 · function

```
void FSubjectFrameHandle::GetTransformByIndex(int32 InTransformIndex,FLiveLinkTransform & OutLiveLinkTransform) const
```

AST · строки 369–377

```
371 Вызывает OutLiveLinkTransform.SetCachedFrame(CachedFrame)
372 Если (CachedFrame.IsValid())
374   Вызывает OutLiveLinkTransform.SetCachedFrame(CachedFrame)
375   Вызывает OutLiveLinkTransform.SetTransformIndex(InTransformIndex)
```

<a id="sym-1456649"></a>

## FSubjectFrameHandle::GetTransformByName

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationBlueprintStructs.cpp, строка 379 · function

```
void FSubjectFrameHandle::GetTransformByName(FName InTransformName,FLiveLinkTransform & OutLiveLinkTransform) const
```

AST · строки 379–388

```
381 Вызывает OutLiveLinkTransform.SetCachedFrame(CachedFrame)
382 Если (CachedFrame.IsValid())
384   Объявляет — int32 TransformIndex = CachedFrame->GetTransformIndexFromName(InTransformName);
385   Вызывает OutLiveLinkTransform.SetCachedFrame(CachedFrame)
386   Вызывает OutLiveLinkTransform.SetTransformIndex(TransformIndex)
```

<a id="sym-1456650"></a>

## FSubjectFrameHandle::GetSourceSkeletonStaticData

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationBlueprintStructs.cpp, строка 390 · function

```
const FLiveLinkSkeletonStaticData * FSubjectFrameHandle::GetSourceSkeletonStaticData() const
```

AST · строки 390–397

```
392 Если (CachedFrame.IsValid())
394   Возвращает &CachedFrame->GetSourceSkeletonData()
396 Возвращает nullptr
```

<a id="sym-1456651"></a>

## FSubjectFrameHandle::GetSourceAnimationFrameData

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationBlueprintStructs.cpp, строка 399 · function

```
const FLiveLinkAnimationFrameData * FSubjectFrameHandle::GetSourceAnimationFrameData() const
```

AST · строки 399–406

```
401 Если (CachedFrame.IsValid())
403   Возвращает &CachedFrame->GetSourceAnimationFrameData()
405 Возвращает nullptr
```

<a id="sym-1456652"></a>

## FSubjectFrameHandle::SetCachedFrame

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationBlueprintStructs.cpp, строка 408 · function

```
void FSubjectFrameHandle::SetCachedFrame(TSharedPtr<FCachedSubjectFrame> InCachedFrame)
```

Выполняет присваивание CachedFrame из InCachedFrame. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 408–411

```
410 Записывает в CachedFrame значение InCachedFrame
```

<a id="sym-1456653"></a>

## ULiveLinkAnimationRole::GetStaticDataStruct

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationRole.cpp, строка 21 · function

```
UScriptStruct * ULiveLinkAnimationRole::GetStaticDataStruct() const
```

Возвращает результат FLiveLinkSkeletonStaticData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает FLiveLinkSkeletonStaticData::StaticStruct()
```

<a id="sym-1456654"></a>

## ULiveLinkAnimationRole::GetFrameDataStruct

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationRole.cpp, строка 26 · function

```
UScriptStruct * ULiveLinkAnimationRole::GetFrameDataStruct() const
```

Возвращает результат FLiveLinkAnimationFrameData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает FLiveLinkAnimationFrameData::StaticStruct()
```

<a id="sym-1456655"></a>

## ULiveLinkAnimationRole::GetBlueprintDataStruct

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationRole.cpp, строка 31 · function

```
UScriptStruct * ULiveLinkAnimationRole::GetBlueprintDataStruct() const
```

Возвращает результат FSubjectFrameHandle::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает FSubjectFrameHandle::StaticStruct()
```

<a id="sym-1456656"></a>

## ULiveLinkAnimationRole::InitializeBlueprintData

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationRole.cpp, строка 36 · function

```
bool ULiveLinkAnimationRole::InitializeBlueprintData(const FLiveLinkSubjectFrameData & InSourceData,FLiveLinkBlueprintDataStruct & OutBlueprintData) const
```

AST · строки 36–50

```
38 Объявляет — bool bSuccess = false;
40 Объявляет — FSubjectFrameHandle* AnimationFrameHandle = OutBlueprintData.Cast<FSubjectFrameHandle>();
41 Объявляет — const FLiveLinkSkeletonStaticData* StaticData = InSourceData.StaticData.Cast<FLiveLinkSkeletonStaticData>();
42 Объявляет — const FLiveLinkAnimationFrameData* FrameData = InSourceData.FrameData.Cast<FLiveLinkAnimationFrameData>();
43 Если (AnimationFrameHandle && StaticData && FrameData)
45   Вызывает AnimationFrameHandle->SetCachedFrame(MakeShared<FCachedSubjectFrame>(StaticData, FrameData))
46   Записывает в bSuccess значение true
49 Возвращает bSuccess
```

<a id="sym-1456657"></a>

## ULiveLinkAnimationRole::GetDisplayName

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationRole.cpp, строка 52 · function

```
FText ULiveLinkAnimationRole::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AnimationRole", "Animation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает LOCTEXT("AnimationRole", "Animation")
```

<a id="sym-1456658"></a>

## ULiveLinkAnimationRole::IsStaticDataValid

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationRole.cpp, строка 57 · function

```
bool ULiveLinkAnimationRole::IsStaticDataValid(const FLiveLinkStaticDataStruct & InStaticData,bool & bOutShouldLogWarning) const
```

AST · строки 57–66

```
59 Объявляет — bool bResult = Super::IsStaticDataValid(InStaticData, bOutShouldLogWarning);
60 Если (bResult)
62   Объявляет — const FLiveLinkSkeletonStaticData* StaticData = InStaticData.Cast<FLiveLinkSkeletonStaticData>();
63   Записывает в bResult значение StaticData && StaticData->BoneParents.Num() == StaticData->BoneNames.Num()
65 Возвращает bResult
```

<a id="sym-1456659"></a>

## ULiveLinkAnimationRole::IsFrameDataValid

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkAnimationRole.cpp, строка 69 · function

```
bool ULiveLinkAnimationRole::IsFrameDataValid(const FLiveLinkStaticDataStruct & InStaticData,const FLiveLinkFrameDataStruct & InFrameData,bool & bOutShouldLogWarning) const
```

AST · строки 69–79

```
71 Объявляет — bool bResult = Super::IsFrameDataValid(InStaticData, InFrameData, bOutShouldLogWarning);
72 Если (bResult)
74   Объявляет — const FLiveLinkSkeletonStaticData* StaticData = InStaticData.Cast<FLiveLinkSkeletonStaticData>();
75   Объявляет — const FLiveLinkAnimationFrameData* FrameData = InFrameData.Cast<FLiveLinkAnimationFrameData>();
76   Записывает в bResult значение StaticData && FrameData && StaticData->BoneNames.Num() == FrameData->Transforms.Num()
78 Возвращает bResult
```

<a id="sym-1456660"></a>

## ULiveLinkBasicRole::GetStaticDataStruct

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkBasicRole.cpp, строка 13 · function

```
UScriptStruct * ULiveLinkBasicRole::GetStaticDataStruct() const
```

Возвращает результат FLiveLinkBaseStaticData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает FLiveLinkBaseStaticData::StaticStruct()
```

<a id="sym-1456661"></a>

## ULiveLinkBasicRole::GetFrameDataStruct

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkBasicRole.cpp, строка 18 · function

```
UScriptStruct * ULiveLinkBasicRole::GetFrameDataStruct() const
```

Возвращает результат FLiveLinkBaseFrameData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает FLiveLinkBaseFrameData::StaticStruct()
```

<a id="sym-1456662"></a>

## ULiveLinkBasicRole::GetBlueprintDataStruct

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkBasicRole.cpp, строка 23 · function

```
UScriptStruct * ULiveLinkBasicRole::GetBlueprintDataStruct() const
```

Возвращает результат FLiveLinkBasicBlueprintData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает FLiveLinkBasicBlueprintData::StaticStruct()
```

<a id="sym-1456663"></a>

## ULiveLinkBasicRole::InitializeBlueprintData

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkBasicRole.cpp, строка 28 · function

```
bool ULiveLinkBasicRole::InitializeBlueprintData(const FLiveLinkSubjectFrameData & InSourceData,FLiveLinkBlueprintDataStruct & OutBlueprintData) const
```

AST · строки 28–43

```
30 Объявляет — bool bSuccess = false;
32 Объявляет — FLiveLinkBasicBlueprintData* BlueprintData = OutBlueprintData.Cast<FLiveLinkBasicBlueprintData>();
33 Объявляет — const FLiveLinkBaseStaticData* StaticData = InSourceData.StaticData.Cast<FLiveLinkBaseStaticData>();
34 Объявляет — const FLiveLinkBaseFrameData* FrameData = InSourceData.FrameData.Cast<FLiveLinkBaseFrameData>();
35 Если (BlueprintData && StaticData && FrameData)
37   Вызывает GetStaticDataStruct()->CopyScriptStruct(&BlueprintData->StaticData, StaticData)
38   Вызывает GetFrameDataStruct()->CopyScriptStruct(&BlueprintData->FrameData, FrameData)
39   Записывает в bSuccess значение true
42 Возвращает bSuccess
```

<a id="sym-1456664"></a>

## ULiveLinkBasicRole::GetDisplayName

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkBasicRole.cpp, строка 45 · function

```
FText ULiveLinkBasicRole::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "BasicRole", "Basic". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает LOCTEXT("BasicRole", "Basic")
```

<a id="sym-1456665"></a>

## ULiveLinkBasicRole::IsFrameDataValid

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkBasicRole.cpp, строка 50 · function

```
bool ULiveLinkBasicRole::IsFrameDataValid(const FLiveLinkStaticDataStruct & InStaticData,const FLiveLinkFrameDataStruct & InFrameData,bool & bOutShouldLogWarning) const
```

AST · строки 50–60

```
52 Объявляет — bool bResult = Super::IsFrameDataValid(InStaticData, InFrameData, bOutShouldLogWarning);
53 Если (bResult)
55   Объявляет — const FLiveLinkBaseStaticData* StaticData = InStaticData.Cast<FLiveLinkBaseStaticData>();
56   Объявляет — const FLiveLinkBaseFrameData* FrameData = InFrameData.Cast<FLiveLinkBaseFrameData>();
57   Записывает в bResult значение StaticData && FrameData && StaticData->PropertyNames.Num() == FrameData->PropertyValues.Num()
59 Возвращает bResult
```

<a id="sym-1456666"></a>

## ULiveLinkCameraRole::GetStaticDataStruct

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkCameraRole.cpp, строка 10 · function

```
UScriptStruct * ULiveLinkCameraRole::GetStaticDataStruct() const
```

Возвращает результат FLiveLinkCameraStaticData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает FLiveLinkCameraStaticData::StaticStruct()
```

<a id="sym-1456667"></a>

## ULiveLinkCameraRole::GetFrameDataStruct

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkCameraRole.cpp, строка 15 · function

```
UScriptStruct * ULiveLinkCameraRole::GetFrameDataStruct() const
```

Возвращает результат FLiveLinkCameraFrameData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает FLiveLinkCameraFrameData::StaticStruct()
```

<a id="sym-1456668"></a>

## ULiveLinkCameraRole::GetBlueprintDataStruct

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkCameraRole.cpp, строка 20 · function

```
UScriptStruct * ULiveLinkCameraRole::GetBlueprintDataStruct() const
```

Возвращает результат FLiveLinkCameraBlueprintData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает FLiveLinkCameraBlueprintData::StaticStruct()
```

<a id="sym-1456669"></a>

## ULiveLinkCameraRole::InitializeBlueprintData

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkCameraRole.cpp, строка 25 · function

```
bool ULiveLinkCameraRole::InitializeBlueprintData(const FLiveLinkSubjectFrameData & InSourceData,FLiveLinkBlueprintDataStruct & OutBlueprintData) const
```

AST · строки 25–40

```
27 Объявляет — bool bSuccess = false;
29 Объявляет — FLiveLinkCameraBlueprintData* BlueprintData = OutBlueprintData.Cast<FLiveLinkCameraBlueprintData>();
30 Объявляет — const FLiveLinkCameraStaticData* StaticData = InSourceData.StaticData.Cast<FLiveLinkCameraStaticData>();
31 Объявляет — const FLiveLinkCameraFrameData* FrameData = InSourceData.FrameData.Cast<FLiveLinkCameraFrameData>();
32 Если (BlueprintData && StaticData && FrameData)
34   Вызывает GetStaticDataStruct()->CopyScriptStruct(&BlueprintData->StaticData, StaticData)
35   Вызывает GetFrameDataStruct()->CopyScriptStruct(&BlueprintData->FrameData, FrameData)
36   Записывает в bSuccess значение true
39 Возвращает bSuccess
```

<a id="sym-1456670"></a>

## ULiveLinkCameraRole::GetDisplayName

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkCameraRole.cpp, строка 42 · function

```
FText ULiveLinkCameraRole::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "CameraRole", "Camera". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает LOCTEXT("CameraRole", "Camera")
```

<a id="sym-1456671"></a>

## ULiveLinkCharacterRole::GetStaticDataStruct

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkCharacterRole.cpp, строка 21 · function

```
UScriptStruct * ULiveLinkCharacterRole::GetStaticDataStruct() const
```

Возвращает результат FLiveLinkCharacterStaticData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает FLiveLinkCharacterStaticData::StaticStruct()
```

<a id="sym-1456672"></a>

## ULiveLinkCharacterRole::GetFrameDataStruct

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkCharacterRole.cpp, строка 26 · function

```
UScriptStruct * ULiveLinkCharacterRole::GetFrameDataStruct() const
```

Возвращает результат FLiveLinkCharacterFrameData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает FLiveLinkCharacterFrameData::StaticStruct()
```

<a id="sym-1456673"></a>

## ULiveLinkCharacterRole::GetBlueprintDataStruct

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkCharacterRole.cpp, строка 31 · function

```
UScriptStruct * ULiveLinkCharacterRole::GetBlueprintDataStruct() const
```

Возвращает результат FSubjectFrameHandle::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает FSubjectFrameHandle::StaticStruct()
```

<a id="sym-1456674"></a>

## ULiveLinkCharacterRole::GetDisplayName

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkCharacterRole.cpp, строка 36 · function

```
FText ULiveLinkCharacterRole::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "CharacterRole", "Character". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает LOCTEXT("CharacterRole", "Character")
```

<a id="sym-1456675"></a>

## ULiveLinkCharacterRole::IsStaticDataValid

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkCharacterRole.cpp, строка 41 · function

```
bool ULiveLinkCharacterRole::IsStaticDataValid(const FLiveLinkStaticDataStruct & InStaticData,bool & bOutShouldLogWarning) const
```

AST · строки 41–50

```
43 Объявляет — bool bResult = Super::IsStaticDataValid(InStaticData, bOutShouldLogWarning);
44 Если (bResult)
46   Объявляет — const FLiveLinkSkeletonStaticData* StaticData = InStaticData.Cast<FLiveLinkSkeletonStaticData>();
47   Записывает в bResult значение StaticData && StaticData->BoneParents.Num() == StaticData->BoneNames.Num()
49 Возвращает bResult
```

<a id="sym-1456676"></a>

## ULiveLinkCharacterRole::IsFrameDataValid

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkCharacterRole.cpp, строка 53 · function

```
bool ULiveLinkCharacterRole::IsFrameDataValid(const FLiveLinkStaticDataStruct & InStaticData,const FLiveLinkFrameDataStruct & InFrameData,bool & bOutShouldLogWarning) const
```

AST · строки 53–63

```
55 Объявляет — bool bResult = Super::IsFrameDataValid(InStaticData, InFrameData, bOutShouldLogWarning);
56 Если (bResult)
58   Объявляет — const FLiveLinkSkeletonStaticData* StaticData = InStaticData.Cast<FLiveLinkSkeletonStaticData>();
59   Объявляет — const FLiveLinkAnimationFrameData* FrameData = InFrameData.Cast<FLiveLinkAnimationFrameData>();
60   Записывает в bResult значение StaticData && FrameData && StaticData->BoneNames.Num() == FrameData->Transforms.Num()
62 Возвращает bResult
```

<a id="sym-1456677"></a>

## ULiveLinkInputDeviceRole::GetStaticDataStruct

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkInputDeviceRole.cpp, строка 11 · function

```
UScriptStruct * ULiveLinkInputDeviceRole::GetStaticDataStruct() const
```

Возвращает результат FLiveLinkGamepadInputDeviceStaticData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает FLiveLinkGamepadInputDeviceStaticData::StaticStruct()
```

<a id="sym-1456678"></a>

## ULiveLinkInputDeviceRole::GetFrameDataStruct

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkInputDeviceRole.cpp, строка 16 · function

```
UScriptStruct * ULiveLinkInputDeviceRole::GetFrameDataStruct() const
```

Возвращает результат FLiveLinkGamepadInputDeviceFrameData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает FLiveLinkGamepadInputDeviceFrameData::StaticStruct()
```

<a id="sym-1456679"></a>

## ULiveLinkInputDeviceRole::GetBlueprintDataStruct

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkInputDeviceRole.cpp, строка 21 · function

```
UScriptStruct * ULiveLinkInputDeviceRole::GetBlueprintDataStruct() const
```

Возвращает результат FLiveLinkGamepadInputDeviceBlueprintData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает FLiveLinkGamepadInputDeviceBlueprintData::StaticStruct()
```

<a id="sym-1456680"></a>

## ULiveLinkInputDeviceRole::InitializeBlueprintData

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkInputDeviceRole.cpp, строка 26 · function

```
bool ULiveLinkInputDeviceRole::InitializeBlueprintData(const FLiveLinkSubjectFrameData & InSourceData,FLiveLinkBlueprintDataStruct & OutBlueprintData) const
```

AST · строки 26–41

```
28 Объявляет — bool bSuccess = false;
30 Объявляет — FLiveLinkGamepadInputDeviceBlueprintData* BlueprintData = OutBlueprintData.Cast<FLiveLinkGamepadInputDeviceBlueprintData>();
31 Объявляет — const FLiveLinkGamepadInputDeviceStaticData* StaticData = InSourceData.StaticData.Cast<FLiveLinkGamepadInputDeviceStaticData>();
32 Объявляет — const FLiveLinkGamepadInputDeviceFrameData* FrameData = InSourceData.FrameData.Cast<FLiveLinkGamepadInputDeviceFrameData>();
33 Если (BlueprintData && StaticData && FrameData)
35   Вызывает GetStaticDataStruct()->CopyScriptStruct(&BlueprintData->StaticData, StaticData)
36   Вызывает GetFrameDataStruct()->CopyScriptStruct(&BlueprintData->FrameData, FrameData)
37   Записывает в bSuccess значение true
40 Возвращает bSuccess
```

<a id="sym-1456681"></a>

## ULiveLinkInputDeviceRole::GetDisplayName

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkInputDeviceRole.cpp, строка 43 · function

```
FText ULiveLinkInputDeviceRole::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "LiveLinkInputDevice", "Live Link Input Device". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает LOCTEXT("LiveLinkInputDevice", "Live Link Input Device")
```

<a id="sym-1456682"></a>

## ULiveLinkLightRole::GetStaticDataStruct

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkLightRole.cpp, строка 11 · function

```
UScriptStruct * ULiveLinkLightRole::GetStaticDataStruct() const
```

Возвращает результат FLiveLinkLightStaticData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает FLiveLinkLightStaticData::StaticStruct()
```

<a id="sym-1456683"></a>

## ULiveLinkLightRole::GetFrameDataStruct

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkLightRole.cpp, строка 16 · function

```
UScriptStruct * ULiveLinkLightRole::GetFrameDataStruct() const
```

Возвращает результат FLiveLinkLightFrameData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает FLiveLinkLightFrameData::StaticStruct()
```

<a id="sym-1456684"></a>

## ULiveLinkLightRole::GetBlueprintDataStruct

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkLightRole.cpp, строка 21 · function

```
UScriptStruct * ULiveLinkLightRole::GetBlueprintDataStruct() const
```

Возвращает результат FLiveLinkLightBlueprintData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает FLiveLinkLightBlueprintData::StaticStruct()
```

<a id="sym-1456685"></a>

## ULiveLinkLightRole::InitializeBlueprintData

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkLightRole.cpp, строка 26 · function

```
bool ULiveLinkLightRole::InitializeBlueprintData(const FLiveLinkSubjectFrameData & InSourceData,FLiveLinkBlueprintDataStruct & OutBlueprintData) const
```

AST · строки 26–41

```
28 Объявляет — bool bSuccess = false;
30 Объявляет — FLiveLinkLightBlueprintData* BlueprintData = OutBlueprintData.Cast<FLiveLinkLightBlueprintData>();
31 Объявляет — const FLiveLinkLightStaticData* StaticData = InSourceData.StaticData.Cast<FLiveLinkLightStaticData>();
32 Объявляет — const FLiveLinkLightFrameData* FrameData = InSourceData.FrameData.Cast<FLiveLinkLightFrameData>();
33 Если (BlueprintData && StaticData && FrameData)
35   Вызывает GetStaticDataStruct()->CopyScriptStruct(&BlueprintData->StaticData, StaticData)
36   Вызывает GetFrameDataStruct()->CopyScriptStruct(&BlueprintData->FrameData, FrameData)
37   Записывает в bSuccess значение true
40 Возвращает bSuccess
```

<a id="sym-1456686"></a>

## ULiveLinkLightRole::GetDisplayName

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkLightRole.cpp, строка 43 · function

```
FText ULiveLinkLightRole::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "LightRole", "Light". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает LOCTEXT("LightRole", "Light")
```

<a id="sym-1456687"></a>

## ULiveLinkLocatorRole::GetStaticDataStruct

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkLocatorRole.cpp, строка 14 · function

```
UScriptStruct * ULiveLinkLocatorRole::GetStaticDataStruct() const
```

Возвращает результат FLiveLinkLocatorStaticData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает FLiveLinkLocatorStaticData::StaticStruct()
```

<a id="sym-1456688"></a>

## ULiveLinkLocatorRole::GetFrameDataStruct

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkLocatorRole.cpp, строка 19 · function

```
UScriptStruct * ULiveLinkLocatorRole::GetFrameDataStruct() const
```

Возвращает результат FLiveLinkLocatorFrameData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает FLiveLinkLocatorFrameData::StaticStruct()
```

<a id="sym-1456689"></a>

## ULiveLinkLocatorRole::GetBlueprintDataStruct

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkLocatorRole.cpp, строка 24 · function

```
UScriptStruct * ULiveLinkLocatorRole::GetBlueprintDataStruct() const
```

Возвращает результат FLiveLinkLocatorBlueprintData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает FLiveLinkLocatorBlueprintData::StaticStruct()
```

<a id="sym-1456690"></a>

## ULiveLinkLocatorRole::InitializeBlueprintData

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkLocatorRole.cpp, строка 29 · function

```
bool ULiveLinkLocatorRole::InitializeBlueprintData(const FLiveLinkSubjectFrameData & InSourceData,FLiveLinkBlueprintDataStruct & OutBlueprintData) const
```

AST · строки 29–44

```
32 Объявляет — bool bSuccess = false;
34 Объявляет — FLiveLinkLocatorBlueprintData* BlueprintData = OutBlueprintData.Cast<FLiveLinkLocatorBlueprintData>();
35 Объявляет — const FLiveLinkLocatorStaticData* StaticData = InSourceData.StaticData.Cast<FLiveLinkLocatorStaticData>();
36 Объявляет — const FLiveLinkLocatorFrameData* FrameData = InSourceData.FrameData.Cast<FLiveLinkLocatorFrameData>();
37 Если (BlueprintData && StaticData && FrameData)
39   Вызывает GetStaticDataStruct()->CopyScriptStruct(&BlueprintData->StaticData, StaticData)
40   Вызывает GetFrameDataStruct()->CopyScriptStruct(&BlueprintData->FrameData, FrameData)
41   Записывает в bSuccess значение true
43 Возвращает bSuccess
```

<a id="sym-1456691"></a>

## ULiveLinkLocatorRole::GetDisplayName

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkLocatorRole.cpp, строка 46 · function

```
FText ULiveLinkLocatorRole::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "LiveLinkLocator", "Locator". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает LOCTEXT("LiveLinkLocator", "Locator")
```

<a id="sym-1456692"></a>

## ULiveLinkLocatorRole::IsFrameDataValid

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkLocatorRole.cpp, строка 51 · function

```
bool ULiveLinkLocatorRole::IsFrameDataValid(const FLiveLinkStaticDataStruct & InStaticData,const FLiveLinkFrameDataStruct & InFrameData,bool & bOutShouldLogWarning) const
```

AST · строки 51–72

```
53 Объявляет — bool bResult = Super::IsFrameDataValid(InStaticData, InFrameData, bOutShouldLogWarning);
54 Если (bResult)
56   Объявляет — const FLiveLinkLocatorStaticData* StaticData = InStaticData.Cast<FLiveLinkLocatorStaticData>();
57   Объявляет — const FLiveLinkLocatorFrameData* FrameData = InFrameData.Cast<FLiveLinkLocatorFrameData>();
58   Если (!StaticData->bUnlabelledData)
60     Записывает в bResult значение StaticData && FrameData && StaticData->LocatorNames.Num() == FrameData->Locators.Num()
62   Иначе
62     Если (StaticData->LocatorNames.Num()>0 && StaticData->bUnlabelledData)
64       Записывает в bResult значение false
66     Иначе
68       Записывает в bResult значение StaticData->bUnlabelledData
71 Возвращает bResult
```

<a id="sym-1456693"></a>

## ULiveLinkTransformRole::GetStaticDataStruct

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkTransformRole.cpp, строка 10 · function

```
UScriptStruct * ULiveLinkTransformRole::GetStaticDataStruct() const
```

Возвращает результат FLiveLinkTransformStaticData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает FLiveLinkTransformStaticData::StaticStruct()
```

<a id="sym-1456694"></a>

## ULiveLinkTransformRole::GetFrameDataStruct

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkTransformRole.cpp, строка 15 · function

```
UScriptStruct * ULiveLinkTransformRole::GetFrameDataStruct() const
```

Возвращает результат FLiveLinkTransformFrameData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает FLiveLinkTransformFrameData::StaticStruct()
```

<a id="sym-1456695"></a>

## ULiveLinkTransformRole::GetBlueprintDataStruct

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkTransformRole.cpp, строка 20 · function

```
UScriptStruct * ULiveLinkTransformRole::GetBlueprintDataStruct() const
```

Возвращает результат FLiveLinkTransformBlueprintData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает FLiveLinkTransformBlueprintData::StaticStruct()
```

<a id="sym-1456696"></a>

## ULiveLinkTransformRole::InitializeBlueprintData

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkTransformRole.cpp, строка 25 · function

```
bool ULiveLinkTransformRole::InitializeBlueprintData(const FLiveLinkSubjectFrameData & InSourceData,FLiveLinkBlueprintDataStruct & OutBlueprintData) const
```

AST · строки 25–40

```
27 Объявляет — bool bSuccess = false;
29 Объявляет — FLiveLinkTransformBlueprintData* BlueprintData = OutBlueprintData.Cast<FLiveLinkTransformBlueprintData>();
30 Объявляет — const FLiveLinkTransformStaticData* StaticData = InSourceData.StaticData.Cast<FLiveLinkTransformStaticData>();
31 Объявляет — const FLiveLinkTransformFrameData* FrameData = InSourceData.FrameData.Cast<FLiveLinkTransformFrameData>();
32 Если (BlueprintData && StaticData && FrameData)
34   Вызывает GetStaticDataStruct()->CopyScriptStruct(&BlueprintData->StaticData, StaticData)
35   Вызывает GetFrameDataStruct()->CopyScriptStruct(&BlueprintData->FrameData, FrameData)
36   Записывает в bSuccess значение true
39 Возвращает bSuccess
```

<a id="sym-1456697"></a>

## ULiveLinkTransformRole::GetDisplayName

Source/Runtime/LiveLinkInterface/Private/Roles/LiveLinkTransformRole.cpp, строка 42 · function

```
FText ULiveLinkTransformRole::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "TransformRole", "Transform". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает LOCTEXT("TransformRole", "Transform")
```

<a id="sym-1456698"></a>

## DECLARE_TS_MULTICAST_DELEGATE_OneParam

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 44 · prototype

```
DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnLiveLinkSourceChangedDelegate,FGuid)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-1456699"></a>

## DECLARE_TS_MULTICAST_DELEGATE_OneParam

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 45 · prototype

```
DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnLiveLinkSubjectChangedDelegate,FLiveLinkSubjectKey)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-1456700"></a>

## DECLARE_TS_MULTICAST_DELEGATE_OneParam

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 46 · prototype

```
DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnLiveLinkSubjectStaticDataReceived,const FLiveLinkStaticDataStruct &)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-1456701"></a>

## DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 52 · prototype

```
DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FOnLiveLinkSubjectEnabledDelegate,FLiveLinkSubjectKey,bool)
```

[Одноимённые определения макроса](macros.md#macro-379)

<a id="sym-1456702"></a>

## ILiveLinkClient::~ILiveLinkClient

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 65 · prototype

```
ILiveLinkClient::~ILiveLinkClient()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1456703"></a>

## ILiveLinkClient::AddSource

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 70 · prototype

```
FGuid ILiveLinkClient::AddSource(TSharedPtr<ILiveLinkSource> Source)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456704"></a>

## ILiveLinkClient::AddVirtualSubjectSource

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 73 · prototype

```
FGuid ILiveLinkClient::AddVirtualSubjectSource(FName SourceName)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456705"></a>

## ILiveLinkClient::CreateSource

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 76 · prototype

```
bool ILiveLinkClient::CreateSource(const FLiveLinkSourcePreset & SourcePreset)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456706"></a>

## ILiveLinkClient::RemoveSource

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 79 · prototype

```
void ILiveLinkClient::RemoveSource(TSharedPtr<ILiveLinkSource> Source)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456707"></a>

## ILiveLinkClient::RemoveSource

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 82 · prototype

```
void ILiveLinkClient::RemoveSource(FGuid SourceGuid)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456708"></a>

## ILiveLinkClient::HasSourceBeenAdded

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 85 · prototype

```
bool ILiveLinkClient::HasSourceBeenAdded(TSharedPtr<ILiveLinkSource> Source) const
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456709"></a>

## ILiveLinkClient::GetSources

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 92 · prototype

```
TArray<FGuid> ILiveLinkClient::GetSources(bool bEvenIfPendingKill=false) const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456710"></a>

## ILiveLinkClient::GetVirtualSources

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 99 · prototype

```
TArray<FGuid> ILiveLinkClient::GetVirtualSources(bool bEvenIfPendingKill=false) const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456711"></a>

## ILiveLinkClient::GetSourcePreset

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 102 · prototype

```
FLiveLinkSourcePreset ILiveLinkClient::GetSourcePreset(FGuid SourceGuid,UObject * DuplicatedObjectOuter) const
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456712"></a>

## ILiveLinkClient::GetSourceType

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 105 · prototype

```
FText ILiveLinkClient::GetSourceType(FGuid SourceGuid) const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456713"></a>

## ILiveLinkClient::GetSourceStatus

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 108 · prototype

```
FText ILiveLinkClient::GetSourceStatus(FGuid EntryGuid) const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456714"></a>

## ILiveLinkClient::GetSourceToolTip

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 111 · prototype

```
FText ILiveLinkClient::GetSourceToolTip(FGuid EntryGuid) const
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456715"></a>

## ILiveLinkClient::GetSourceMachineName

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 114 · prototype

```
FText ILiveLinkClient::GetSourceMachineName(FGuid EntryGuid) const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456716"></a>

## ILiveLinkClient::IsSourceStillValid

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 117 · prototype

```
bool ILiveLinkClient::IsSourceStillValid(FGuid EntryGuid) const
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456717"></a>

## ILiveLinkClient::PushSubjectStaticData_AnyThread

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 120 · prototype

```
void ILiveLinkClient::PushSubjectStaticData_AnyThread(const FLiveLinkSubjectKey & SubjectKey,TSubclassOf<ULiveLinkRole> Role,FLiveLinkStaticDataStruct && StaticData)
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456718"></a>

## ILiveLinkClient::PushSubjectFrameData_AnyThread

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 123 · prototype

```
void ILiveLinkClient::PushSubjectFrameData_AnyThread(const FLiveLinkSubjectKey & SubjectKey,FLiveLinkFrameDataStruct && FrameData)
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456719"></a>

## ILiveLinkClient::CreateSubject

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 126 · prototype

```
bool ILiveLinkClient::CreateSubject(const FLiveLinkSubjectPreset & SubjectPreset)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456720"></a>

## ILiveLinkClient::AddVirtualSubject

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 129 · prototype

```
bool ILiveLinkClient::AddVirtualSubject(const FLiveLinkSubjectKey & VirtualSubjectKey,TSubclassOf<ULiveLinkVirtualSubject> VirtualSubjectClass)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456721"></a>

## ILiveLinkClient::RemoveVirtualSubject

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 132 · prototype

```
void ILiveLinkClient::RemoveVirtualSubject(const FLiveLinkSubjectKey & VirtualSubjectKey)
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456722"></a>

## ILiveLinkClient::RemoveSubject_AnyThread

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 135 · prototype

```
void ILiveLinkClient::RemoveSubject_AnyThread(const FLiveLinkSubjectKey & SubjectName)
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456723"></a>

## ILiveLinkClient::PauseSubject_AnyThread

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 138 · prototype

```
void ILiveLinkClient::PauseSubject_AnyThread(FLiveLinkSubjectName SubjectName)
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456724"></a>

## ILiveLinkClient::UnpauseSubject_AnyThread

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 141 · prototype

```
void ILiveLinkClient::UnpauseSubject_AnyThread(FLiveLinkSubjectName SubjectName)
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456725"></a>

## ILiveLinkClient::ClearSubjectsFrames_AnyThread

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 144 · prototype

```
void ILiveLinkClient::ClearSubjectsFrames_AnyThread(FLiveLinkSubjectName SubjectName)
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456726"></a>

## ILiveLinkClient::ClearSubjectsFrames_AnyThread

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 147 · prototype

```
void ILiveLinkClient::ClearSubjectsFrames_AnyThread(const FLiveLinkSubjectKey & SubjectKey)
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456727"></a>

## ILiveLinkClient::ClearAllSubjectsFrames_AnyThread

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 150 · prototype

```
void ILiveLinkClient::ClearAllSubjectsFrames_AnyThread()
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456728"></a>

## ILiveLinkClient::GetSubjectRole_AnyThread

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 153 · prototype

```
TSubclassOf<ULiveLinkRole> ILiveLinkClient::GetSubjectRole_AnyThread(const FLiveLinkSubjectKey & SubjectKey) const
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456729"></a>

## ILiveLinkClient::GetSubjectRole_AnyThread

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 156 · prototype

```
TSubclassOf<ULiveLinkRole> ILiveLinkClient::GetSubjectRole_AnyThread(FLiveLinkSubjectName SubjectName) const
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456730"></a>

## ILiveLinkClient::GetSubjectTranslatedRole_AnyThread

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 162 · prototype

```
TSubclassOf<ULiveLinkRole> ILiveLinkClient::GetSubjectTranslatedRole_AnyThread(const FLiveLinkSubjectKey & SubjectKey) const
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456731"></a>

## ILiveLinkClient::DoesSubjectSupportsRole_AnyThread

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 165 · prototype

```
bool ILiveLinkClient::DoesSubjectSupportsRole_AnyThread(const FLiveLinkSubjectKey & SubjectKey,TSubclassOf<ULiveLinkRole> SupportedRole) const
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456732"></a>

## ILiveLinkClient::DoesSubjectSupportsRole_AnyThread

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 168 · prototype

```
bool ILiveLinkClient::DoesSubjectSupportsRole_AnyThread(FLiveLinkSubjectName SubjectName,TSubclassOf<ULiveLinkRole> SupportedRole) const
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456733"></a>

## ILiveLinkClient::GetSubjectPreset

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 171 · prototype

```
FLiveLinkSubjectPreset ILiveLinkClient::GetSubjectPreset(const FLiveLinkSubjectKey & SubjectKey,UObject * DuplicatedObjectOuter) const
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456734"></a>

## ILiveLinkClient::GetSubjects

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 174 · prototype

```
TArray<FLiveLinkSubjectKey> ILiveLinkClient::GetSubjects(bool bIncludeDisabledSubject,bool bIncludeVirtualSubject) const
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456735"></a>

## ILiveLinkClient::IsSubjectValid

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 177 · prototype

```
bool ILiveLinkClient::IsSubjectValid(const FLiveLinkSubjectKey & SubjectKey) const
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456736"></a>

## ILiveLinkClient::IsSubjectValid

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 180 · prototype

```
bool ILiveLinkClient::IsSubjectValid(FLiveLinkSubjectName SubjectName) const
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456737"></a>

## ILiveLinkClient::IsSubjectEnabled

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 188 · prototype

```
bool ILiveLinkClient::IsSubjectEnabled(const FLiveLinkSubjectKey & SubjectKey,bool bForThisFrame) const
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456738"></a>

## ILiveLinkClient::IsSubjectEnabled

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 196 · prototype

```
bool ILiveLinkClient::IsSubjectEnabled(FLiveLinkSubjectName SubjectName) const
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456739"></a>

## ILiveLinkClient::SetSubjectEnabled

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 205 · prototype

```
void ILiveLinkClient::SetSubjectEnabled(const FLiveLinkSubjectKey & SubjectKey,bool bEnabled)
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456740"></a>

## ILiveLinkClient::SetSubjectEnabled

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 214 · prototype

```
void ILiveLinkClient::SetSubjectEnabled(FLiveLinkSubjectName SubjectName,bool bEnabled)
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456741"></a>

## ILiveLinkClient::IsSubjectTimeSynchronized

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 217 · prototype

```
bool ILiveLinkClient::IsSubjectTimeSynchronized(const FLiveLinkSubjectKey & SubjectKey) const
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456742"></a>

## ILiveLinkClient::IsSubjectTimeSynchronized

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 220 · prototype

```
bool ILiveLinkClient::IsSubjectTimeSynchronized(FLiveLinkSubjectName SubjectName) const
```

Явное объявление · строки 220–220

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456743"></a>

## ILiveLinkClient::IsVirtualSubject

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 223 · prototype

```
bool ILiveLinkClient::IsVirtualSubject(const FLiveLinkSubjectKey & SubjectKey) const
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456744"></a>

## ILiveLinkClient::GetSubjectState

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 226 · prototype

```
ELiveLinkSubjectState ILiveLinkClient::GetSubjectState(FLiveLinkSubjectName InSubjectName) const
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456745"></a>

## ILiveLinkClient::GetSubjectsSupportingRole

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 229 · prototype

```
TArray<FLiveLinkSubjectKey> ILiveLinkClient::GetSubjectsSupportingRole(TSubclassOf<ULiveLinkRole> SupportedRole,bool bIncludeDisabledSubject,bool bIncludeVirtualSubject) const
```

Явное объявление · строки 229–229

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456746"></a>

## ILiveLinkClient::GetSubjectFrameTimes

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 235 · prototype

```
TArray<FLiveLinkTime> ILiveLinkClient::GetSubjectFrameTimes(const FLiveLinkSubjectKey & SubjectKey) const
```

Явное объявление · строки 235–235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456747"></a>

## ILiveLinkClient::GetSourceSettings

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 240 · prototype

```
ULiveLinkSourceSettings * ILiveLinkClient::GetSourceSettings(const FGuid & SourceKey) const
```

Явное объявление · строки 240–240

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456748"></a>

## ILiveLinkClient::GetSubjectFrameTimes

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 246 · prototype

```
TArray<FLiveLinkTime> ILiveLinkClient::GetSubjectFrameTimes(FLiveLinkSubjectName SubjectName) const
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456749"></a>

## ILiveLinkClient::GetSubjectSettings

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 252 · prototype

```
UObject * ILiveLinkClient::GetSubjectSettings(const FLiveLinkSubjectKey & SubjectKey) const
```

Явное объявление · строки 252–252

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456750"></a>

## ILiveLinkClient::GetSourceNameOverride

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 255 · prototype

```
FText ILiveLinkClient::GetSourceNameOverride(const FLiveLinkSubjectKey & SubjectKey) const
```

Явное объявление · строки 255–255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456751"></a>

## ILiveLinkClient::GetSubjectDisplayName

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 258 · prototype

```
FText ILiveLinkClient::GetSubjectDisplayName(const FLiveLinkSubjectKey & SubjectKey) const
```

Явное объявление · строки 258–258

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456752"></a>

## ILiveLinkClient::GetSubjectStaticData_AnyThread

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 265 · prototype

```
const FLiveLinkStaticDataStruct * ILiveLinkClient::GetSubjectStaticData_AnyThread(const FLiveLinkSubjectKey & InSubjectKey,bool bGetOverrideData=true) const
```

Явное объявление · строки 265–265

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456753"></a>

## ILiveLinkClient::EvaluateFrameFromSource_AnyThread

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 273 · prototype

```
bool ILiveLinkClient::EvaluateFrameFromSource_AnyThread(const FLiveLinkSubjectKey & SubjectKey,TSubclassOf<ULiveLinkRole> Role,FLiveLinkSubjectFrameData & OutFrame)
```

Явное объявление · строки 273–273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456754"></a>

## ILiveLinkClient::EvaluateFrame_AnyThread

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 282 · prototype

```
bool ILiveLinkClient::EvaluateFrame_AnyThread(FLiveLinkSubjectName SubjectName,TSubclassOf<ULiveLinkRole> Role,FLiveLinkSubjectFrameData & OutFrame)
```

Явное объявление · строки 282–282

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456755"></a>

## ILiveLinkClient::EvaluateFrameAtWorldTime_AnyThread

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 292 · prototype

```
bool ILiveLinkClient::EvaluateFrameAtWorldTime_AnyThread(FLiveLinkSubjectName SubjectName,double WorldTime,TSubclassOf<ULiveLinkRole> DesiredRole,FLiveLinkSubjectFrameData & OutFrame)
```

Явное объявление · строки 292–292

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456756"></a>

## ILiveLinkClient::EvaluateFrameAtSceneTime_AnyThread

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 295 · function

```
bool ILiveLinkClient::EvaluateFrameAtSceneTime_AnyThread(FLiveLinkSubjectName SubjectName,const FTimecode & SceneTime,TSubclassOf<ULiveLinkRole> DesiredRole,FLiveLinkSubjectFrameData & OutFrame)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 295–295

```
295 Возвращает false
```

<a id="sym-1456757"></a>

## ILiveLinkClient::EvaluateFrameAtSceneTime_AnyThread

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 305 · prototype

```
bool ILiveLinkClient::EvaluateFrameAtSceneTime_AnyThread(FLiveLinkSubjectName SubjectName,const FQualifiedFrameTime & SceneTime,TSubclassOf<ULiveLinkRole> DesiredRole,FLiveLinkSubjectFrameData & OutFrame)
```

Явное объявление · строки 305–305

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456758"></a>

## ILiveLinkClient::OnLiveLinkTicked

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 308 · prototype

```
FSimpleMulticastDelegate & ILiveLinkClient::OnLiveLinkTicked()
```

Явное объявление · строки 308–308

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456759"></a>

## ILiveLinkClient::ForceTick

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 313 · prototype

```
void ILiveLinkClient::ForceTick()
```

Явное объявление · строки 313–313

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456760"></a>

## ILiveLinkClient::HasPendingSubjectFrames

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 316 · prototype

```
bool ILiveLinkClient::HasPendingSubjectFrames()
```

Явное объявление · строки 316–316

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456761"></a>

## ILiveLinkClient::ClearOverrideStaticData_AnyThread

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 319 · prototype

```
void ILiveLinkClient::ClearOverrideStaticData_AnyThread(const FLiveLinkSubjectKey & InSubjectKey)
```

Явное объявление · строки 319–319

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456762"></a>

## ILiveLinkClient::OnLiveLinkSourcesChanged

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 322 · prototype

```
FSimpleMulticastDelegate & ILiveLinkClient::OnLiveLinkSourcesChanged()
```

Явное объявление · строки 322–322

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456763"></a>

## ILiveLinkClient::OnLiveLinkSubjectsChanged

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 325 · prototype

```
FSimpleMulticastDelegate & ILiveLinkClient::OnLiveLinkSubjectsChanged()
```

Явное объявление · строки 325–325

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456764"></a>

## ILiveLinkClient::OnLiveLinkSourceAdded

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 328 · prototype

```
FOnLiveLinkSourceChangedDelegate & ILiveLinkClient::OnLiveLinkSourceAdded()
```

Явное объявление · строки 328–328

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456765"></a>

## ILiveLinkClient::OnLiveLinkSourceRemoved

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 331 · prototype

```
FOnLiveLinkSourceChangedDelegate & ILiveLinkClient::OnLiveLinkSourceRemoved()
```

Явное объявление · строки 331–331

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456766"></a>

## ILiveLinkClient::OnLiveLinkSubjectAdded

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 334 · prototype

```
FOnLiveLinkSubjectChangedDelegate & ILiveLinkClient::OnLiveLinkSubjectAdded()
```

Явное объявление · строки 334–334

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456767"></a>

## ILiveLinkClient::OnLiveLinkSubjectRemoved

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 337 · prototype

```
FOnLiveLinkSubjectChangedDelegate & ILiveLinkClient::OnLiveLinkSubjectRemoved()
```

Явное объявление · строки 337–337

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456768"></a>

## ILiveLinkClient::OnLiveLinkSubjectStateChanged

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 340 · prototype

```
FOnLiveLinkSubjectStateChanged & ILiveLinkClient::OnLiveLinkSubjectStateChanged()
```

Явное объявление · строки 340–340

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456769"></a>

## ILiveLinkClient::OnLiveLinkSubjectEnabledChanged

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 343 · prototype

```
FOnLiveLinkSubjectEnabledDelegate & ILiveLinkClient::OnLiveLinkSubjectEnabledChanged()
```

Явное объявление · строки 343–343

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456770"></a>

## ILiveLinkClient::OnLiveLinkSubjectEvaluated

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 347 · prototype

```
FOnLiveLinkSubjectEvaluated & ILiveLinkClient::OnLiveLinkSubjectEvaluated()
```

Явное объявление · строки 347–347

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456771"></a>

## ILiveLinkClient::RegisterForFrameDataReceived

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 355 · prototype

```
void ILiveLinkClient::RegisterForFrameDataReceived(const FLiveLinkSubjectKey & InSubjectKey,const FOnLiveLinkSubjectStaticDataReceived::FDelegate & OnStaticDataReceived_AnyThread,const FOnLiveLinkSubjectFrameDataReceived::FDelegate & OnFrameDataReceived_AnyThread,FDelegateHandle & OutStaticDataReceivedHandle,FDelegateHandle & OutFrameDataReceivedHandleconst)
```

Явное объявление · строки 355–355

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456772"></a>

## ILiveLinkClient::UnregisterForFrameDataReceived

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 357 · prototype

```
void ILiveLinkClient::UnregisterForFrameDataReceived(const FLiveLinkSubjectKey & InSubjectKey,FDelegateHandle InStaticDataReceivedHandle,FDelegateHandle InFrameDataReceivedHandle)
```

Явное объявление · строки 357–357

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456773"></a>

## ILiveLinkClient::RegisterForSubjectFrames

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 366 · prototype

```
bool ILiveLinkClient::RegisterForSubjectFrames(FLiveLinkSubjectName SubjectName,const FOnLiveLinkSubjectStaticDataAdded::FDelegate & OnStaticDataAdded,const FOnLiveLinkSubjectFrameDataAdded::FDelegate & OnFrameDataAddedd,FDelegateHandle & OutStaticDataAddedHandle,FDelegateHandle & OutFrameDataAddeddHandle,TSubclassOf<ULiveLinkRole> & OutSubjectRole,FLiveLinkStaticDataStruct * OutStaticData=nullptr)
```

Явное объявление · строки 366–366

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456774"></a>

## ILiveLinkClient::UnregisterSubjectFramesHandle

Source/Runtime/LiveLinkInterface/Public/ILiveLinkClient.h, строка 369 · prototype

```
void ILiveLinkClient::UnregisterSubjectFramesHandle(FLiveLinkSubjectName SubjectName,FDelegateHandle StaticDataAddedHandle,FDelegateHandle FrameDataAddedHandle)
```

Явное объявление · строки 369–369

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456775"></a>

## ILiveLinkSource::~ILiveLinkSource

Source/Runtime/LiveLinkInterface/Public/ILiveLinkSource.h, строка 18 · prototype

```
ILiveLinkSource::~ILiveLinkSource()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1456776"></a>

## ILiveLinkSource::ReceiveClient

Source/Runtime/LiveLinkInterface/Public/ILiveLinkSource.h, строка 21 · prototype

```
void ILiveLinkSource::ReceiveClient(ILiveLinkClient * InClient,FGuid InSourceGuid)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456777"></a>

## ILiveLinkSource::InitializeSettings

Source/Runtime/LiveLinkInterface/Public/ILiveLinkSource.h, строка 27 · function

```
void ILiveLinkSource::InitializeSettings(ULiveLinkSourceSettings * Settings)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1456778"></a>

## ILiveLinkSource::Update

Source/Runtime/LiveLinkInterface/Public/ILiveLinkSource.h, строка 33 · function

```
void ILiveLinkSource::Update()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1456779"></a>

## ILiveLinkSource::CanBeDisplayedInUI

Source/Runtime/LiveLinkInterface/Public/ILiveLinkSource.h, строка 36 · function

```
bool ILiveLinkSource::CanBeDisplayedInUI() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-1456780"></a>

## ILiveLinkSource::IsSourceStillValid

Source/Runtime/LiveLinkInterface/Public/ILiveLinkSource.h, строка 39 · prototype

```
bool ILiveLinkSource::IsSourceStillValid() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456781"></a>

## ILiveLinkSource::RequestSourceShutdown

Source/Runtime/LiveLinkInterface/Public/ILiveLinkSource.h, строка 46 · prototype

```
bool ILiveLinkSource::RequestSourceShutdown()
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456782"></a>

## ILiveLinkSource::GetSourceType

Source/Runtime/LiveLinkInterface/Public/ILiveLinkSource.h, строка 49 · prototype

```
FText ILiveLinkSource::GetSourceType() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456783"></a>

## ILiveLinkSource::GetSourceMachineName

Source/Runtime/LiveLinkInterface/Public/ILiveLinkSource.h, строка 52 · prototype

```
FText ILiveLinkSource::GetSourceMachineName() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456784"></a>

## ILiveLinkSource::GetSourceStatus

Source/Runtime/LiveLinkInterface/Public/ILiveLinkSource.h, строка 56 · prototype

```
FText ILiveLinkSource::GetSourceStatus() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456785"></a>

## ILiveLinkSource::GetSourceToolTip

Source/Runtime/LiveLinkInterface/Public/ILiveLinkSource.h, строка 61 · function

```
FText ILiveLinkSource::GetSourceToolTip() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает FText::GetEmpty()
```

<a id="sym-1456786"></a>

## ILiveLinkSource::GetSettingsClass

Source/Runtime/LiveLinkInterface/Public/ILiveLinkSource.h, строка 67 · function

```
TSubclassOf<ULiveLinkSourceSettings> ILiveLinkSource::GetSettingsClass() const
```

Возвращает результат ULiveLinkSourceSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает ULiveLinkSourceSettings::StaticClass()
```

<a id="sym-1456787"></a>

## ILiveLinkSource::GetCustomSettingsClass

Source/Runtime/LiveLinkInterface/Public/ILiveLinkSource.h, строка 69 · function

```
UClass * ILiveLinkSource::GetCustomSettingsClass() const
```

AST · строки 69–69

```
69 Возвращает GetSettingsClass().Get()
```

<a id="sym-1456788"></a>

## ILiveLinkSource::OnSettingsChanged

Source/Runtime/LiveLinkInterface/Public/ILiveLinkSource.h, строка 72 · function

```
void ILiveLinkSource::OnSettingsChanged(ULiveLinkSourceSettings * Settings,const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-1456789"></a>

## FLiveLinkSourceHandle::FLiveLinkSourceHandle

Source/Runtime/LiveLinkInterface/Public/ILiveLinkSource.h, строка 81 · prototype

```
GENERATED_USTRUCT_BODY () FLiveLinkSourceHandle::FLiveLinkSourceHandle()
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1456790"></a>

## FLiveLinkSourceHandle::~FLiveLinkSourceHandle

Source/Runtime/LiveLinkInterface/Public/ILiveLinkSource.h, строка 82 · prototype

```
FLiveLinkSourceHandle::~FLiveLinkSourceHandle()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1456791"></a>

## FLiveLinkSourceHandle::SetSourcePointer

Source/Runtime/LiveLinkInterface/Public/ILiveLinkSource.h, строка 84 · function

```
void FLiveLinkSourceHandle::SetSourcePointer(TSharedPtr<ILiveLinkSource> InSourcePointer)
```

Выполняет присваивание SourcePointer из InSourcePointer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 84–87

```
86 Записывает в SourcePointer значение InSourcePointer
```

<a id="sym-1456792"></a>

## ILiveLinkSubject::~ILiveLinkSubject

Source/Runtime/LiveLinkInterface/Public/ILiveLinkSubject.h, строка 28 · prototype

```
ILiveLinkSubject::~ILiveLinkSubject()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1456793"></a>

## ILiveLinkSubject::Initialize

Source/Runtime/LiveLinkInterface/Public/ILiveLinkSubject.h, строка 29 · prototype

```
void ILiveLinkSubject::Initialize(FLiveLinkSubjectKey SubjectKey,TSubclassOf<ULiveLinkRole> Role,ILiveLinkClient * LiveLinkClient)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456794"></a>

## ILiveLinkSubject::Update

Source/Runtime/LiveLinkInterface/Public/ILiveLinkSubject.h, строка 30 · prototype

```
void ILiveLinkSubject::Update()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456795"></a>

## ILiveLinkSubject::EvaluateFrame

Source/Runtime/LiveLinkInterface/Public/ILiveLinkSubject.h, строка 31 · prototype

```
bool ILiveLinkSubject::EvaluateFrame(TSubclassOf<ULiveLinkRole> InDesiredRole,FLiveLinkSubjectFrameData & OutFrame)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456556)

<a id="sym-1456796"></a>

## ILiveLinkSubject::ClearFrames

Source/Runtime/LiveLinkInterface/Public/ILiveLinkSubject.h, строка 32 · prototype

```
void ILiveLinkSubject::ClearFrames()
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456797"></a>

## ILiveLinkSubject::GetSubjectKey

Source/Runtime/LiveLinkInterface/Public/ILiveLinkSubject.h, строка 34 · prototype

```
FLiveLinkSubjectKey ILiveLinkSubject::GetSubjectKey() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456798"></a>

## ILiveLinkSubject::GetRole

Source/Runtime/LiveLinkInterface/Public/ILiveLinkSubject.h, строка 35 · prototype

```
TSubclassOf<ULiveLinkRole> ILiveLinkSubject::GetRole() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456799"></a>

## ILiveLinkSubject::SupportsRole

Source/Runtime/LiveLinkInterface/Public/ILiveLinkSubject.h, строка 36 · prototype

```
bool ILiveLinkSubject::SupportsRole(TSubclassOf<ULiveLinkRole> InDesiredRole) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456557)

<a id="sym-1456800"></a>

## ILiveLinkSubject::HasValidFrameSnapshot

Source/Runtime/LiveLinkInterface/Public/ILiveLinkSubject.h, строка 38 · prototype

```
bool ILiveLinkSubject::HasValidFrameSnapshot() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456801"></a>

## ILiveLinkSubject::GetStaticData

Source/Runtime/LiveLinkInterface/Public/ILiveLinkSubject.h, строка 39 · prototype

```
FLiveLinkStaticDataStruct & ILiveLinkSubject::GetStaticData(bool bGetOverrideData=true)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456802"></a>

## ILiveLinkSubject::GetStaticData

Source/Runtime/LiveLinkInterface/Public/ILiveLinkSubject.h, строка 40 · prototype

```
const FLiveLinkStaticDataStruct & ILiveLinkSubject::GetStaticData() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456803"></a>

## ILiveLinkSubject::GetFrameTimes

Source/Runtime/LiveLinkInterface/Public/ILiveLinkSubject.h, строка 41 · prototype

```
TArray<FLiveLinkTime> ILiveLinkSubject::GetFrameTimes() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456804"></a>

## ILiveLinkSubject::GetFrameTranslators

Source/Runtime/LiveLinkInterface/Public/ILiveLinkSubject.h, строка 44 · prototype

```
const TArray<ULiveLinkFrameTranslator::FWorkerSharedPtr> ILiveLinkSubject::GetFrameTranslators() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456805"></a>

## ILiveLinkSubject::GetFrameRemapper

Source/Runtime/LiveLinkInterface/Public/ILiveLinkSubject.h, строка 47 · prototype

```
const ULiveLinkSubjectRemapper::FWorkerSharedPtr ILiveLinkSubject::GetFrameRemapper() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456806"></a>

## ILiveLinkSubject::IsRebroadcasted

Source/Runtime/LiveLinkInterface/Public/ILiveLinkSubject.h, строка 50 · prototype

```
bool ILiveLinkSubject::IsRebroadcasted() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456807"></a>

## ILiveLinkSubject::HasStaticDataBeenRebroadcasted

Source/Runtime/LiveLinkInterface/Public/ILiveLinkSubject.h, строка 53 · prototype

```
bool ILiveLinkSubject::HasStaticDataBeenRebroadcasted() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456808"></a>

## ILiveLinkSubject::SetStaticDataAsRebroadcasted

Source/Runtime/LiveLinkInterface/Public/ILiveLinkSubject.h, строка 56 · prototype

```
void ILiveLinkSubject::SetStaticDataAsRebroadcasted(const bool bInSent)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456809"></a>

## ILiveLinkSubject::PreprocessFrame

Source/Runtime/LiveLinkInterface/Public/ILiveLinkSubject.h, строка 60 · function

```
void ILiveLinkSubject::PreprocessFrame(FLiveLinkFrameDataStruct & InOutFrameData)
```

Границы Ctags · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-1456810"></a>

## ILiveLinkSubject::PreprocessFrame

Source/Runtime/LiveLinkInterface/Public/ILiveLinkSubject.h, строка 63 · function

```
void ILiveLinkSubject::PreprocessFrame(const FLiveLinkStaticDataStruct & InStaticData,FLiveLinkFrameDataStruct & InOutFrameData)
```

Границы Ctags · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-1456811"></a>

## ILiveLinkSubject::RemapFrame

Source/Runtime/LiveLinkInterface/Public/ILiveLinkSubject.h, строка 66 · function

```
void ILiveLinkSubject::RemapFrame(FLiveLinkSkeletonStaticData & InOutSkeletonData,FLiveLinkAnimationFrameData & InOutFrameData)
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-1456812"></a>

## ILiveLinkSubject::IsPaused

Source/Runtime/LiveLinkInterface/Public/ILiveLinkSubject.h, строка 69 · prototype

```
bool ILiveLinkSubject::IsPaused() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456813"></a>

## ILiveLinkSubject::PauseSubject

Source/Runtime/LiveLinkInterface/Public/ILiveLinkSubject.h, строка 72 · prototype

```
void ILiveLinkSubject::PauseSubject()
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456814"></a>

## ILiveLinkSubject::UnpauseSubject

Source/Runtime/LiveLinkInterface/Public/ILiveLinkSubject.h, строка 75 · prototype

```
void ILiveLinkSubject::UnpauseSubject()
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456815"></a>

## ILiveLinkSubject::GetSnapshotFrameId

Source/Runtime/LiveLinkInterface/Public/ILiveLinkSubject.h, строка 78 · function

```
FLiveLinkFrameIdentifier ILiveLinkSubject::GetSnapshotFrameId() const
```

AST · строки 78–85

```
80 Если (HasValidFrameSnapshot())
82   Возвращает GetFrameSnapshot().FrameData.GetBaseData()->FrameId
84 Возвращает INDEX_NONE
```

<a id="sym-1456816"></a>

## ILiveLinkSubject::GetFrameSnapshot

Source/Runtime/LiveLinkInterface/Public/ILiveLinkSubject.h, строка 88 · prototype

```
const FLiveLinkSubjectFrameData & ILiveLinkSubject::GetFrameSnapshot() const
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456817"></a>

## ILiveLinkSubject::Translate

Source/Runtime/LiveLinkInterface/Public/ILiveLinkSubject.h, строка 91 · prototype

```
bool ILiveLinkSubject::Translate(const ILiveLinkSubject * LinkSubject,TSubclassOf<ULiveLinkRole> DesiredRole,const FLiveLinkStaticDataStruct & StaticData,const FLiveLinkFrameDataStruct & FrameData,FLiveLinkSubjectFrameData & OutFrame)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456558)

<a id="sym-1456818"></a>

## ULiveLinkController::GetRole

Source/Runtime/LiveLinkInterface/Public/LiveLinkController.h, строка 26 · prototype

```
TSubclassOf<ULiveLinkRole> ULiveLinkController::GetRole() const
```

Явное объявление · строки 26–26

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1456819"></a>

## ULiveLinkController::OnRegistered

Source/Runtime/LiveLinkInterface/Public/LiveLinkController.h, строка 29 · function

```
void ULiveLinkController::OnRegistered()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1456820"></a>

## ULiveLinkController::Tick

Source/Runtime/LiveLinkInterface/Public/LiveLinkController.h, строка 32 · function

```
void ULiveLinkController::Tick(float DeltaTime,const FLiveLinkSubjectRepresentation & SubjectRepresentation)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1456821"></a>

## ULiveLinkController::InitializeInEditor

Source/Runtime/LiveLinkInterface/Public/LiveLinkController.h, строка 35 · function

```
void ULiveLinkController::InitializeInEditor(UObject * FromObject)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1456822"></a>

## FLiveLinkCurveConversionSettings::GENERATED_USTRUCT_BODY

Source/Runtime/LiveLinkInterface/Public/LiveLinkCurveRemapSettings.h, строка 21 · prototype

```
FLiveLinkCurveConversionSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1456823"></a>

## ULiveLinkCurveRemapSettings::PostEditChangeProperty

Source/Runtime/LiveLinkInterface/Public/LiveLinkCurveRemapSettings.h, строка 39 · prototype

```
void ULiveLinkCurveRemapSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456559)

Комментарий исходника

```
UObject override so we can change this setting when changed in editor
```

<a id="sym-1456824"></a>

## FLiveLinkCustomVersion::FLiveLinkCustomVersion

Source/Runtime/LiveLinkInterface/Public/LiveLinkCustomVersion.h, строка 29 · function

```
FLiveLinkCustomVersion::FLiveLinkCustomVersion()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1456825"></a>

## ILiveLinkFrameInterpolationProcessorWorker::GetRole

Source/Runtime/LiveLinkInterface/Public/LiveLinkFrameInterpolationProcessor.h, строка 48 · prototype

```
TSubclassOf<ULiveLinkRole> ILiveLinkFrameInterpolationProcessorWorker::GetRole() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456826"></a>

## ILiveLinkFrameInterpolationProcessorWorker::Interpolate

Source/Runtime/LiveLinkInterface/Public/LiveLinkFrameInterpolationProcessor.h, строка 50 · prototype

```
void ILiveLinkFrameInterpolationProcessorWorker::Interpolate(double InTime,const FLiveLinkStaticDataStruct & InStaticData,const TArray<FLiveLinkFrameDataStruct> & InSourceFrames,FLiveLinkSubjectFrameData & OutBlendedFrame,FLiveLinkInterpolationInfo & OutInterpolationInfo)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456827"></a>

## ILiveLinkFrameInterpolationProcessorWorker::Interpolate

Source/Runtime/LiveLinkInterface/Public/LiveLinkFrameInterpolationProcessor.h, строка 51 · prototype

```
void ILiveLinkFrameInterpolationProcessorWorker::Interpolate(const FQualifiedFrameTime & InTime,const FLiveLinkStaticDataStruct & InStaticData,const TArray<FLiveLinkFrameDataStruct> & InSourceFrames,FLiveLinkSubjectFrameData & OutBlendedFrame,FLiveLinkInterpolationInfo & OutInterpolationInfo)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456828"></a>

## ULiveLinkFrameInterpolationProcessor::GetRole

Source/Runtime/LiveLinkInterface/Public/LiveLinkFrameInterpolationProcessor.h, строка 68 · prototype

```
TSubclassOf<ULiveLinkRole> ULiveLinkFrameInterpolationProcessor::GetRole() const
```

Явное объявление · строки 68–68

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1456829"></a>

## ULiveLinkFrameInterpolationProcessor::FetchWorker

Source/Runtime/LiveLinkInterface/Public/LiveLinkFrameInterpolationProcessor.h, строка 69 · prototype

```
FWorkerSharedPtr ULiveLinkFrameInterpolationProcessor::FetchWorker()
```

Явное объявление · строки 69–69

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1456830"></a>

## ILiveLinkFramePreProcessorWorker::~ILiveLinkFramePreProcessorWorker

Source/Runtime/LiveLinkInterface/Public/LiveLinkFramePreProcessor.h, строка 24 · prototype

```
ILiveLinkFramePreProcessorWorker::~ILiveLinkFramePreProcessorWorker()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1456831"></a>

## ILiveLinkFramePreProcessorWorker::GetRole

Source/Runtime/LiveLinkInterface/Public/LiveLinkFramePreProcessor.h, строка 25 · prototype

```
TSubclassOf<ULiveLinkRole> ILiveLinkFramePreProcessorWorker::GetRole() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456832"></a>

## ILiveLinkFramePreProcessorWorker::PreProcessFrame

Source/Runtime/LiveLinkInterface/Public/LiveLinkFramePreProcessor.h, строка 28 · function

```
bool ILiveLinkFramePreProcessorWorker::PreProcessFrame(FLiveLinkFrameDataStruct & InOutFrame) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–28

```
28 Возвращает true
```

<a id="sym-1456833"></a>

## ILiveLinkFramePreProcessorWorker::PreProcessFrame

Source/Runtime/LiveLinkInterface/Public/LiveLinkFramePreProcessor.h, строка 31 · function

```
bool ILiveLinkFramePreProcessorWorker::PreProcessFrame(const FLiveLinkStaticDataStruct & InStaticData,FLiveLinkFrameDataStruct & InOutFrame)
```

Возвращает результат PreProcessFrame с аргументами InOutFrame. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает PreProcessFrame(InOutFrame)
```

<a id="sym-1456834"></a>

## ULiveLinkFramePreProcessor::GetRole

Source/Runtime/LiveLinkInterface/Public/LiveLinkFramePreProcessor.h, строка 48 · prototype

```
TSubclassOf<ULiveLinkRole> ULiveLinkFramePreProcessor::GetRole() const
```

Явное объявление · строки 48–48

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1456835"></a>

## ULiveLinkFramePreProcessor::FetchWorker

Source/Runtime/LiveLinkInterface/Public/LiveLinkFramePreProcessor.h, строка 49 · prototype

```
FWorkerSharedPtr ULiveLinkFramePreProcessor::FetchWorker()
```

Явное объявление · строки 49–49

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1456836"></a>

## ILiveLinkFrameTranslatorWorker::CanTranslate

Source/Runtime/LiveLinkInterface/Public/LiveLinkFrameTranslator.h, строка 28 · prototype

```
bool ILiveLinkFrameTranslatorWorker::CanTranslate(TSubclassOf<ULiveLinkRole> ToRole) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456560)

<a id="sym-1456837"></a>

## ILiveLinkFrameTranslatorWorker::GetFromRole

Source/Runtime/LiveLinkInterface/Public/LiveLinkFrameTranslator.h, строка 29 · prototype

```
TSubclassOf<ULiveLinkRole> ILiveLinkFrameTranslatorWorker::GetFromRole() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456838"></a>

## ILiveLinkFrameTranslatorWorker::GetToRole

Source/Runtime/LiveLinkInterface/Public/LiveLinkFrameTranslator.h, строка 30 · prototype

```
TSubclassOf<ULiveLinkRole> ILiveLinkFrameTranslatorWorker::GetToRole() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456839"></a>

## ILiveLinkFrameTranslatorWorker::Translate

Source/Runtime/LiveLinkInterface/Public/LiveLinkFrameTranslator.h, строка 31 · prototype

```
bool ILiveLinkFrameTranslatorWorker::Translate(const FLiveLinkStaticDataStruct & InStaticData,const FLiveLinkFrameDataStruct & InFrameData,FLiveLinkSubjectFrameData & OutTranslatedFrame) const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456840"></a>

## ULiveLinkFrameTranslator::CanTranslate

Source/Runtime/LiveLinkInterface/Public/LiveLinkFrameTranslator.h, строка 47 · prototype

```
bool ULiveLinkFrameTranslator::CanTranslate(TSubclassOf<ULiveLinkRole> ToRole) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456561)

<a id="sym-1456841"></a>

## ULiveLinkFrameTranslator::GetFromRole

Source/Runtime/LiveLinkInterface/Public/LiveLinkFrameTranslator.h, строка 49 · prototype

```
TSubclassOf<ULiveLinkRole> ULiveLinkFrameTranslator::GetFromRole() const
```

Явное объявление · строки 49–49

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1456842"></a>

## ULiveLinkFrameTranslator::GetToRole

Source/Runtime/LiveLinkInterface/Public/LiveLinkFrameTranslator.h, строка 50 · prototype

```
TSubclassOf<ULiveLinkRole> ULiveLinkFrameTranslator::GetToRole() const
```

Явное объявление · строки 50–50

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1456843"></a>

## ULiveLinkFrameTranslator::FetchWorker

Source/Runtime/LiveLinkInterface/Public/LiveLinkFrameTranslator.h, строка 51 · prototype

```
FWorkerSharedPtr ULiveLinkFrameTranslator::FetchWorker()
```

Явное объявление · строки 51–51

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1456844"></a>

## ILiveLinkRecordingSession::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/LiveLinkInterface/Public/LiveLinkHub/ILiveLinkRecordingSession.h, строка 14 · prototype

```
ILiveLinkRecordingSession::DECLARE_MULTICAST_DELEGATE_OneParam(FOnSessionStringChanged,FStringView)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSessionStringChanged,FStringView). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1456845"></a>

## ILiveLinkRecordingSession::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/LiveLinkInterface/Public/LiveLinkHub/ILiveLinkRecordingSession.h, строка 15 · prototype

```
ILiveLinkRecordingSession::DECLARE_MULTICAST_DELEGATE_OneParam(FOnSessionIntChanged,int32)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSessionIntChanged,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1456846"></a>

## ILiveLinkRecordingSession::GetModularFeatureName

Source/Runtime/LiveLinkInterface/Public/LiveLinkHub/ILiveLinkRecordingSession.h, строка 18 · function

```
FName ILiveLinkRecordingSession::GetModularFeatureName()
```

AST · строки 18–22

```
20 Объявляет — static const FName ModularFeatureName("LiveLinkRecordingSession");
21 Возвращает ModularFeatureName
```

<a id="sym-1456847"></a>

## ILiveLinkRecordingSession::Get

Source/Runtime/LiveLinkInterface/Public/LiveLinkHub/ILiveLinkRecordingSession.h, строка 25 · function

```
ILiveLinkRecordingSession & ILiveLinkRecordingSession::Get()
```

Границы Ctags · строки 25–31

```
27 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
28 Вызывает check(ModularFeatures.IsModularFeatureAvailable(GetModularFeatureName()))
29 Вызывает ensure(ModularFeatures.GetModularFeatureImplementationCount(GetModularFeatureName()) == 1)
30 Возвращает ModularFeatures.GetModularFeature<ILiveLinkRecordingSession>(GetModularFeatureName())
```

<a id="sym-1456848"></a>

## ILiveLinkRecordingSession::GetSessionName

Source/Runtime/LiveLinkInterface/Public/LiveLinkHub/ILiveLinkRecordingSession.h, строка 33 · prototype

```
FString ILiveLinkRecordingSession::GetSessionName() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456849"></a>

## ILiveLinkRecordingSession::GetSlateName

Source/Runtime/LiveLinkInterface/Public/LiveLinkHub/ILiveLinkRecordingSession.h, строка 34 · prototype

```
FString ILiveLinkRecordingSession::GetSlateName() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456850"></a>

## ILiveLinkRecordingSession::GetTakeNumber

Source/Runtime/LiveLinkInterface/Public/LiveLinkHub/ILiveLinkRecordingSession.h, строка 35 · prototype

```
int32 ILiveLinkRecordingSession::GetTakeNumber() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456851"></a>

## ILiveLinkRecordingSession::SetSessionName

Source/Runtime/LiveLinkInterface/Public/LiveLinkHub/ILiveLinkRecordingSession.h, строка 37 · prototype

```
bool ILiveLinkRecordingSession::SetSessionName(FStringView InSessionName)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456852"></a>

## ILiveLinkRecordingSession::SetSlateName

Source/Runtime/LiveLinkInterface/Public/LiveLinkHub/ILiveLinkRecordingSession.h, строка 38 · prototype

```
bool ILiveLinkRecordingSession::SetSlateName(FStringView InSlateName)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456853"></a>

## ILiveLinkRecordingSession::SetTakeNumber

Source/Runtime/LiveLinkInterface/Public/LiveLinkHub/ILiveLinkRecordingSession.h, строка 39 · prototype

```
bool ILiveLinkRecordingSession::SetTakeNumber(int32 InTakeNumber)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456854"></a>

## ILiveLinkRecordingSession::OnSessionNameChanged

Source/Runtime/LiveLinkInterface/Public/LiveLinkHub/ILiveLinkRecordingSession.h, строка 41 · prototype

```
FOnSessionStringChanged & ILiveLinkRecordingSession::OnSessionNameChanged()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456855"></a>

## ILiveLinkRecordingSession::OnSlateNameChanged

Source/Runtime/LiveLinkInterface/Public/LiveLinkHub/ILiveLinkRecordingSession.h, строка 42 · prototype

```
FOnSessionStringChanged & ILiveLinkRecordingSession::OnSlateNameChanged()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456856"></a>

## ILiveLinkRecordingSession::OnTakeNumberChanged

Source/Runtime/LiveLinkInterface/Public/LiveLinkHub/ILiveLinkRecordingSession.h, строка 43 · prototype

```
FOnSessionIntChanged & ILiveLinkRecordingSession::OnTakeNumberChanged()
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456857"></a>

## ILiveLinkRecordingSession::IsRecording

Source/Runtime/LiveLinkInterface/Public/LiveLinkHub/ILiveLinkRecordingSession.h, строка 45 · prototype

```
bool ILiveLinkRecordingSession::IsRecording() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456858"></a>

## ILiveLinkRecordingSession::OnRecordingStarted

Source/Runtime/LiveLinkInterface/Public/LiveLinkHub/ILiveLinkRecordingSession.h, строка 47 · prototype

```
FSimpleMulticastDelegate & ILiveLinkRecordingSession::OnRecordingStarted()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456859"></a>

## ILiveLinkRecordingSession::OnRecordingStopped

Source/Runtime/LiveLinkInterface/Public/LiveLinkHub/ILiveLinkRecordingSession.h, строка 48 · prototype

```
FSimpleMulticastDelegate & ILiveLinkRecordingSession::OnRecordingStopped()
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456860"></a>

## ILiveLinkRecordingSession::CanRecord

Source/Runtime/LiveLinkInterface/Public/LiveLinkHub/ILiveLinkRecordingSession.h, строка 50 · prototype

```
bool ILiveLinkRecordingSession::CanRecord() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456861"></a>

## ILiveLinkRecordingSession::StartRecording

Source/Runtime/LiveLinkInterface/Public/LiveLinkHub/ILiveLinkRecordingSession.h, строка 51 · prototype

```
bool ILiveLinkRecordingSession::StartRecording()
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456862"></a>

## ILiveLinkRecordingSession::StopRecording

Source/Runtime/LiveLinkInterface/Public/LiveLinkHub/ILiveLinkRecordingSession.h, строка 52 · prototype

```
bool ILiveLinkRecordingSession::StopRecording()
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456863"></a>

## ILiveLinkHubSessionExtraDataHandler::GetExtraDataClass

Source/Runtime/LiveLinkInterface/Public/LiveLinkHub/LiveLinkHubSessionExtraData.h, строка 23 · prototype

```
TSubclassOf<ULiveLinkHubSessionExtraData> ILiveLinkHubSessionExtraDataHandler::GetExtraDataClass() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456864"></a>

## ILiveLinkHubSessionExtraDataHandler::OnExtraDataSessionSaving

Source/Runtime/LiveLinkInterface/Public/LiveLinkHub/LiveLinkHubSessionExtraData.h, строка 26 · prototype

```
void ILiveLinkHubSessionExtraDataHandler::OnExtraDataSessionSaving(ULiveLinkHubSessionExtraData * InExtraData)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456865"></a>

## ILiveLinkHubSessionExtraDataHandler::OnExtraDataSessionLoaded

Source/Runtime/LiveLinkInterface/Public/LiveLinkHub/LiveLinkHubSessionExtraData.h, строка 29 · prototype

```
void ILiveLinkHubSessionExtraDataHandler::OnExtraDataSessionLoaded(const ULiveLinkHubSessionExtraData * InExtraData)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456866"></a>

## ILiveLinkHubSessionExtraDataHandler::GetModularFeatureName

Source/Runtime/LiveLinkInterface/Public/LiveLinkHub/LiveLinkHubSessionExtraData.h, строка 33 · function

```
FName ILiveLinkHubSessionExtraDataHandler::GetModularFeatureName()
```

AST · строки 33–37

```
35 Объявляет — static const FName ModularFeatureName("LiveLinkHubSessionExtraDataHandler");
36 Возвращает ModularFeatureName
```

<a id="sym-1456867"></a>

## ILiveLinkHubSessionExtraDataHandler::RegisterExtraDataHandler

Source/Runtime/LiveLinkInterface/Public/LiveLinkHub/LiveLinkHubSessionExtraData.h, строка 40 · function

```
void ILiveLinkHubSessionExtraDataHandler::RegisterExtraDataHandler()
```

AST · строки 40–43

```
42 Вызывает IModularFeatures::Get().RegisterModularFeature(GetModularFeatureName(), this)
```

<a id="sym-1456868"></a>

## ILiveLinkHubSessionExtraDataHandler::UnregisterExtraDataHandler

Source/Runtime/LiveLinkInterface/Public/LiveLinkHub/LiveLinkHubSessionExtraData.h, строка 46 · function

```
void ILiveLinkHubSessionExtraDataHandler::UnregisterExtraDataHandler()
```

AST · строки 46–49

```
48 Вызывает IModularFeatures::Get().UnregisterModularFeature(GetModularFeatureName(), this)
```

<a id="sym-1456869"></a>

## ILiveLinkHubSessionExtraDataHandler::GetRegisteredHandlers

Source/Runtime/LiveLinkInterface/Public/LiveLinkHub/LiveLinkHubSessionExtraData.h, строка 52 · function

```
TArray<ILiveLinkHubSessionExtraDataHandler * > ILiveLinkHubSessionExtraDataHandler::GetRegisteredHandlers()
```

AST · строки 52–56

```
54 Возвращает IModularFeatures::Get().GetModularFeatureImplementations<ILiveLinkHubSessionExtraDataHandler>( ILiveLinkHubSessionExtraDataHandler::GetModularFeatureName())
```

<a id="sym-1456870"></a>

## FLiveLinkLog::Error

Source/Runtime/LiveLinkInterface/Public/LiveLinkLog.h, строка 28 · function

```
void FLiveLinkLog::Error(UE::Core::TCheckedFormatString<FString::FmtCharType,ArgsType...> Format,ArgsType...Args)
```

AST · строки 28–31

```
30 Вызывает Log_Internal(EMessageSeverity::Error, NAME_None, FLiveLinkSubjectKey(), Format, Args...)
```

<a id="sym-1456871"></a>

## FLiveLinkLog::ErrorOnce

Source/Runtime/LiveLinkInterface/Public/LiveLinkLog.h, строка 38 · function

```
void FLiveLinkLog::ErrorOnce(FName MessageID,const FLiveLinkSubjectKey & SubjectKey,UE::Core::TCheckedFormatString<FString::FmtCharType,ArgsType...> Format,ArgsType...Args)
```

Передаёт управление Log_Internal с аргументами EMessageSeverity::Error, MessageID, SubjectKey, Format, Args.... Сам вызов записан как отдельная инструкция.

AST · строки 38–44

```
43 Вызывает Log_Internal(EMessageSeverity::Error, MessageID, SubjectKey, Format, Args...)
```

<a id="sym-1456872"></a>

## FLiveLinkLog::Warning

Source/Runtime/LiveLinkInterface/Public/LiveLinkLog.h, строка 48 · function

```
void FLiveLinkLog::Warning(UE::Core::TCheckedFormatString<FString::FmtCharType,ArgsType...> Format,ArgsType...Args)
```

AST · строки 48–51

```
50 Вызывает Log_Internal(EMessageSeverity::Warning, NAME_None, FLiveLinkSubjectKey(), Format, Args...)
```

<a id="sym-1456873"></a>

## FLiveLinkLog::WarningOnce

Source/Runtime/LiveLinkInterface/Public/LiveLinkLog.h, строка 58 · function

```
void FLiveLinkLog::WarningOnce(FName MessageID,const FLiveLinkSubjectKey & SubjectKey,UE::Core::TCheckedFormatString<FString::FmtCharType,ArgsType...> Format,ArgsType...Args)
```

Передаёт управление Log_Internal с аргументами EMessageSeverity::Warning, MessageID, SubjectKey, Format, Args.... Сам вызов записан как отдельная инструкция.

AST · строки 58–64

```
63 Вызывает Log_Internal(EMessageSeverity::Warning, MessageID, SubjectKey, Format, Args...)
```

<a id="sym-1456874"></a>

## FLiveLinkLog::Info

Source/Runtime/LiveLinkInterface/Public/LiveLinkLog.h, строка 68 · function

```
void FLiveLinkLog::Info(UE::Core::TCheckedFormatString<FString::FmtCharType,ArgsType...> Format,ArgsType...Args)
```

AST · строки 68–71

```
70 Вызывает Log_Internal(EMessageSeverity::Info, NAME_None, FLiveLinkSubjectKey(), Format, Args...)
```

<a id="sym-1456875"></a>

## FLiveLinkLog::InfoOnce

Source/Runtime/LiveLinkInterface/Public/LiveLinkLog.h, строка 78 · function

```
void FLiveLinkLog::InfoOnce(FName MessageID,const FLiveLinkSubjectKey & SubjectKey,UE::Core::TCheckedFormatString<FString::FmtCharType,ArgsType...> Format,ArgsType...Args)
```

Передаёт управление Log_Internal с аргументами EMessageSeverity::Info, MessageID, SubjectKey, Format, Args.... Сам вызов записан как отдельная инструкция.

AST · строки 78–84

```
83 Вызывает Log_Internal(EMessageSeverity::Info, MessageID, SubjectKey, Format, Args...)
```

<a id="sym-1456876"></a>

## FLiveLinkLog::TokenizedMessage

Source/Runtime/LiveLinkInterface/Public/LiveLinkLog.h, строка 91 · function

```
TSharedPtr<FTokenizedMessage> FLiveLinkLog::TokenizedMessage(EMessageSeverity::Type Severity,UE::Core::TCheckedFormatString<FString::FmtCharType,ArgsType...> Format,ArgsType...Args)
```

AST · строки 91–96

```
95 Возвращает CreateTokenizedMessage_Internal(Severity, NAME_None, FLiveLinkSubjectKey(), Format, Args...)
```

<a id="sym-1456877"></a>

## FLiveLinkLog::TokenizedMessageOnce

Source/Runtime/LiveLinkInterface/Public/LiveLinkLog.h, строка 104 · function

```
TSharedPtr<FTokenizedMessage> FLiveLinkLog::TokenizedMessageOnce(EMessageSeverity::Type Severity,FName MessageID,const FLiveLinkSubjectKey & SubjectKey,UE::Core::TCheckedFormatString<FString::FmtCharType,ArgsType...> Format,ArgsType...Args)
```

Возвращает результат CreateTokenizedMessage_Internal с аргументами Severity, MessageID, SubjectKey, Format, Args.... Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–111

```
110 Возвращает CreateTokenizedMessage_Internal(Severity, MessageID, SubjectKey, Format, Args...)
```

<a id="sym-1456878"></a>

## FLiveLinkLog::GetInstance

Source/Runtime/LiveLinkInterface/Public/LiveLinkLog.h, строка 113 · function

```
FLiveLinkLog * FLiveLinkLog::GetInstance()
```

Возвращает результат Instance.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает Instance.Get()
```

<a id="sym-1456879"></a>

## FLiveLinkLog::~FLiveLinkLog

Source/Runtime/LiveLinkInterface/Public/LiveLinkLog.h, строка 117 · prototype

```
FLiveLinkLog::~FLiveLinkLog()
```

Явное объявление · строки 117–117

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1456880"></a>

## FLiveLinkLog::GetOccurrence

Source/Runtime/LiveLinkInterface/Public/LiveLinkLog.h, строка 120 · prototype

```
TPair<int32,FTimespan> FLiveLinkLog::GetOccurrence(FName MessageID,FLiveLinkSubjectKey SubjectKey) const
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456881"></a>

## FLiveLinkLog::GetSelectedOccurrence

Source/Runtime/LiveLinkInterface/Public/LiveLinkLog.h, строка 123 · prototype

```
TPair<int32,FTimespan> FLiveLinkLog::GetSelectedOccurrence() const
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456882"></a>

## FLiveLinkLog::GetLogCount

Source/Runtime/LiveLinkInterface/Public/LiveLinkLog.h, строка 126 · prototype

```
void FLiveLinkLog::GetLogCount(int32 & OutErrorCount,int32 & OutWarningCount,int32 & OutInfoCount) const
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456883"></a>

## FLiveLinkLog::Log_Internal

Source/Runtime/LiveLinkInterface/Public/LiveLinkLog.h, строка 130 · function

```
void FLiveLinkLog::Log_Internal(EMessageSeverity::Type Severity,FName MessageID,const FLiveLinkSubjectKey & SubjectKey,UE::Core::TCheckedFormatString<FString::FmtCharType,ArgsType...> Format,ArgsType...Args)
```

AST · строки 130–142

```
136 Ветка препроцессора — #if ENABLE_LIVELINK_LOGGING
137   Если (Instance)
139     Вызывает Instance->LogMessage(Severity, MessageID, SubjectKey, FString::Printf(Format, Args...))
```

<a id="sym-1456884"></a>

## FLiveLinkLog::CreateTokenizedMessage_Internal

Source/Runtime/LiveLinkInterface/Public/LiveLinkLog.h, строка 145 · function

```
TSharedPtr<FTokenizedMessage> FLiveLinkLog::CreateTokenizedMessage_Internal(EMessageSeverity::Type Severity,FName MessageID,const FLiveLinkSubjectKey & SubjectKey,UE::Core::TCheckedFormatString<FString::FmtCharType,ArgsType...> Format,ArgsType...Args)
```

AST · строки 145–158

```
151 Ветка препроцессора — #if ENABLE_LIVELINK_LOGGING
152   Если (Instance)
154     Возвращает Instance->CreateTokenizedMessage(Severity, MessageID, SubjectKey, FString::Printf(Format, Args...))
157 Возвращает TSharedPtr<FTokenizedMessage>()
```

<a id="sym-1456885"></a>

## FLiveLinkLog::LogMessage

Source/Runtime/LiveLinkInterface/Public/LiveLinkLog.h, строка 161 · prototype

```
void FLiveLinkLog::LogMessage(EMessageSeverity::Type Severity,FName MessageID,const FLiveLinkSubjectKey & SubjectKey,FString && Message)
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456886"></a>

## FLiveLinkLog::CreateTokenizedMessage

Source/Runtime/LiveLinkInterface/Public/LiveLinkLog.h, строка 162 · prototype

```
TSharedPtr<FTokenizedMessage> FLiveLinkLog::CreateTokenizedMessage(EMessageSeverity::Type Severity,FName MessageID,const FLiveLinkSubjectKey & SubjectKey,FString && Message)
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1456887"></a>

## FLiveLinkRefSkeleton::GENERATED_USTRUCT_BODY

Source/Runtime/LiveLinkInterface/Public/LiveLinkRefSkeleton.h, строка 15 · function

```
FLiveLinkRefSkeleton::GENERATED_USTRUCT_BODY()
```

Выполняет присваивание BoneNames из InBoneNames. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 15–18

```
18 Записывает в BoneNames значение InBoneNames
```

<a id="sym-1456888"></a>

## FLiveLinkRefSkeleton::GetBoneNames

Source/Runtime/LiveLinkInterface/Public/LiveLinkRefSkeleton.h, строка 21 · function

```
const TArray<FName> & FLiveLinkRefSkeleton::GetBoneNames() const
```

Границы Ctags · строки 21–21

```
21 Возвращает BoneNames
```

<a id="sym-1456889"></a>

## FLiveLinkRefSkeleton::SetBoneParents

Source/Runtime/LiveLinkInterface/Public/LiveLinkRefSkeleton.h, строка 24 · function

```
void FLiveLinkRefSkeleton::SetBoneParents(const TArray<int32> InBoneParents)
```

Выполняет присваивание BoneParents из InBoneParents. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 24–24

```
24 Записывает в BoneParents значение InBoneParents
```

<a id="sym-1456890"></a>

## FLiveLinkRefSkeleton::GetBoneParents

Source/Runtime/LiveLinkInterface/Public/LiveLinkRefSkeleton.h, строка 27 · function

```
const TArray<int32> & FLiveLinkRefSkeleton::GetBoneParents() const
```

Границы Ctags · строки 27–27

```
27 Возвращает BoneParents
```

<a id="sym-1456891"></a>

## ULiveLinkRole::GetStaticDataStruct

Source/Runtime/LiveLinkInterface/Public/LiveLinkRole.h, строка 22 · prototype

```
UScriptStruct * ULiveLinkRole::GetStaticDataStruct() const
```

Явное объявление · строки 22–22

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1456892"></a>

## ULiveLinkRole::GetFrameDataStruct

Source/Runtime/LiveLinkInterface/Public/LiveLinkRole.h, строка 23 · prototype

```
UScriptStruct * ULiveLinkRole::GetFrameDataStruct() const
```

Явное объявление · строки 23–23

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1456893"></a>

## ULiveLinkRole::GetBlueprintDataStruct

Source/Runtime/LiveLinkInterface/Public/LiveLinkRole.h, строка 24 · prototype

```
UScriptStruct * ULiveLinkRole::GetBlueprintDataStruct() const
```

Явное объявление · строки 24–24

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1456894"></a>

## ULiveLinkRole::InitializeBlueprintData

Source/Runtime/LiveLinkInterface/Public/LiveLinkRole.h, строка 26 · prototype

```
bool ULiveLinkRole::InitializeBlueprintData(const FLiveLinkSubjectFrameData & InSourceData,FLiveLinkBlueprintDataStruct & OutBlueprintData) const
```

Явное объявление · строки 26–26

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1456895"></a>

## ULiveLinkRole::GetDisplayName

Source/Runtime/LiveLinkInterface/Public/LiveLinkRole.h, строка 28 · prototype

```
FText ULiveLinkRole::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456566)

<a id="sym-1456896"></a>

## ULiveLinkRole::IsStaticDataValid

Source/Runtime/LiveLinkInterface/Public/LiveLinkRole.h, строка 29 · function

```
bool ULiveLinkRole::IsStaticDataValid(const FLiveLinkStaticDataStruct & InStaticData,bool & bOutShouldLogWarning) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-1456897"></a>

## ULiveLinkRole::IsFrameDataValid

Source/Runtime/LiveLinkInterface/Public/LiveLinkRole.h, строка 30 · function

```
bool ULiveLinkRole::IsFrameDataValid(const FLiveLinkStaticDataStruct & InStaticData,const FLiveLinkFrameDataStruct & InFrameData,bool & bOutShouldLogWarning) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-1456898"></a>

## FLiveLinkSubjectRepresentation::FLiveLinkSubjectRepresentation

Source/Runtime/LiveLinkInterface/Public/LiveLinkRole.h, строка 39 · prototype

```
FLiveLinkSubjectRepresentation::FLiveLinkSubjectRepresentation()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1456899"></a>

## FLiveLinkSubjectRepresentation::FLiveLinkSubjectRepresentation

Source/Runtime/LiveLinkInterface/Public/LiveLinkRole.h, строка 40 · function

```
FLiveLinkSubjectRepresentation::FLiveLinkSubjectRepresentation(const FLiveLinkSubjectName & InSubject,const TSubclassOf<ULiveLinkRole> & InRole)
```

AST · строки 40–42

```
41 Инициализирует — : Subject(InSubject), Role(InRole)
42 Пустое тело функции.
```

<a id="sym-1456900"></a>

## FLiveLinkSubjectRepresentation::operator ==

Source/Runtime/LiveLinkInterface/Public/LiveLinkRole.h, строка 50 · function

```
bool FLiveLinkSubjectRepresentation::operator ==(const FLiveLinkSubjectRepresentation & Other) const
```

AST · строки 50–50

```
50 Возвращает Subject == Other.Subject && Role == Other.Role
```

<a id="sym-1456901"></a>

## FLiveLinkRoleTrait::GetRoles

Source/Runtime/LiveLinkInterface/Public/LiveLinkRoleTrait.h, строка 28 · prototype

```
TArray<TSubclassOf<ULiveLinkRole>> FLiveLinkRoleTrait::GetRoles()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456570)

Комментарий исходника

```
Get the list of all the LiveLinkRole.
```

<a id="sym-1456902"></a>

## FLiveLinkRoleTrait::GetFrameInterpolationProcessorClasses

Source/Runtime/LiveLinkInterface/Public/LiveLinkRoleTrait.h, строка 31 · prototype

```
TArray<TSubclassOf<ULiveLinkFrameInterpolationProcessor>> FLiveLinkRoleTrait::GetFrameInterpolationProcessorClasses(TSubclassOf<ULiveLinkRole> Role)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456571)

Комментарий исходника

```
Get the list of all the Frame Interpolation Processor for the Role.
```

<a id="sym-1456903"></a>

## FLiveLinkRoleTrait::GetFramePreProcessorClasses

Source/Runtime/LiveLinkInterface/Public/LiveLinkRoleTrait.h, строка 34 · prototype

```
TArray<TSubclassOf<ULiveLinkFramePreProcessor>> FLiveLinkRoleTrait::GetFramePreProcessorClasses(TSubclassOf<ULiveLinkRole> Role)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456572)

Комментарий исходника

```
Get the list of all the Frame Pre Processor for the Role.
```

<a id="sym-1456904"></a>

## FLiveLinkRoleTrait::GetFrameTranslatorClassesTo

Source/Runtime/LiveLinkInterface/Public/LiveLinkRoleTrait.h, строка 37 · prototype

```
TArray<TSubclassOf<ULiveLinkFrameTranslator>> FLiveLinkRoleTrait::GetFrameTranslatorClassesTo(TSubclassOf<ULiveLinkRole> Role)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456573)

Комментарий исходника

```
Get the list of all the Frame Translator to convert into a Role.
```

<a id="sym-1456905"></a>

## FLiveLinkRoleTrait::GetFrameTranslatorClassesFrom

Source/Runtime/LiveLinkInterface/Public/LiveLinkRoleTrait.h, строка 40 · prototype

```
TArray<TSubclassOf<ULiveLinkFrameTranslator>> FLiveLinkRoleTrait::GetFrameTranslatorClassesFrom(TSubclassOf<ULiveLinkRole> Role)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456574)

Комментарий исходника

```
Get the list of all the Frame Translator to convert from a Role.
```

<a id="sym-1456906"></a>

## FLiveLinkRoleTrait::GetVirtualSubjectClasses

Source/Runtime/LiveLinkInterface/Public/LiveLinkRoleTrait.h, строка 43 · prototype

```
TArray<TSubclassOf<ULiveLinkVirtualSubject>> FLiveLinkRoleTrait::GetVirtualSubjectClasses()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456575)

Комментарий исходника

```
Get the list of all the Frame Virtual Subject for a Role.
```

<a id="sym-1456907"></a>

## FLiveLinkRoleTrait::GetVirtualSubjectClasses

Source/Runtime/LiveLinkInterface/Public/LiveLinkRoleTrait.h, строка 44 · prototype

```
TArray<TSubclassOf<ULiveLinkVirtualSubject>> FLiveLinkRoleTrait::GetVirtualSubjectClasses(TSubclassOf<ULiveLinkRole> Role)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456576)

<a id="sym-1456908"></a>

## FLiveLinkRoleTrait::GetControllerClass

Source/Runtime/LiveLinkInterface/Public/LiveLinkRoleTrait.h, строка 47 · prototype

```
TSubclassOf<ULiveLinkController> FLiveLinkRoleTrait::GetControllerClass(TSubclassOf<ULiveLinkRole> Role)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456577)

Комментарий исходника

```
Get the Controller class for a Role.
```

<a id="sym-1456909"></a>

## FLiveLinkRoleTrait::Validate

Source/Runtime/LiveLinkInterface/Public/LiveLinkRoleTrait.h, строка 50 · prototype

```
bool FLiveLinkRoleTrait::Validate(TSubclassOf<ULiveLinkRole> Role,const FLiveLinkStaticDataStruct & StaticData)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456578)

Комментарий исходника

```
Return true if the StaticData matches the Role static data type.
```

<a id="sym-1456910"></a>

## FLiveLinkRoleTrait::Validate

Source/Runtime/LiveLinkInterface/Public/LiveLinkRoleTrait.h, строка 53 · prototype

```
bool FLiveLinkRoleTrait::Validate(TSubclassOf<ULiveLinkRole> Role,const FLiveLinkFrameDataStruct & FrameData)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456579)

Комментарий исходника

```
Return true if the FrameData matches the Role frame data type.
```

<a id="sym-1456911"></a>

## ULiveLinkSourceFactory::GetSourceDisplayName

Source/Runtime/LiveLinkInterface/Public/LiveLinkSourceFactory.h, строка 33 · prototype

```
FText ULiveLinkSourceFactory::GetSourceDisplayName() const
```

Явное объявление · строки 33–33

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1456912"></a>

## ULiveLinkSourceFactory::GetSourceTooltip

Source/Runtime/LiveLinkInterface/Public/LiveLinkSourceFactory.h, строка 36 · prototype

```
FText ULiveLinkSourceFactory::GetSourceTooltip() const
```

Явное объявление · строки 36–36

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1456913"></a>

## ULiveLinkSourceFactory::CreateSourceCreationPanel

Source/Runtime/LiveLinkInterface/Public/LiveLinkSourceFactory.h, строка 39 · prototype

```
TSharedPtr<SWidget> ULiveLinkSourceFactory::CreateSourceCreationPanel()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456581)

<a id="sym-1456914"></a>

## ULiveLinkSourceFactory::OnSourceCreationPanelClosed

Source/Runtime/LiveLinkInterface/Public/LiveLinkSourceFactory.h, строка 42 · prototype

```
TSharedPtr<ILiveLinkSource> ULiveLinkSourceFactory::OnSourceCreationPanelClosed(bool bMakeSource)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456582)

<a id="sym-1456915"></a>

## ULiveLinkSourceFactory::GetMenuType

Source/Runtime/LiveLinkInterface/Public/LiveLinkSourceFactory.h, строка 55 · function

```
EMenuType ULiveLinkSourceFactory::GetMenuType() const
```

AST · строки 55–55

```
55 Возвращает EMenuType::Disabled
```

<a id="sym-1456916"></a>

## ULiveLinkSourceFactory::DECLARE_DELEGATE_TwoParams

Source/Runtime/LiveLinkInterface/Public/LiveLinkSourceFactory.h, строка 57 · prototype

```
ULiveLinkSourceFactory::DECLARE_DELEGATE_TwoParams(FOnLiveLinkSourceCreated,TSharedPtr<ILiveLinkSource>,FString)
```

Явное объявление · строки 57–57

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLiveLinkSourceCreated,TSharedPtr<ILiveLinkSource>,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1456917"></a>

## ULiveLinkSourceFactory::BuildCreationPanel

Source/Runtime/LiveLinkInterface/Public/LiveLinkSourceFactory.h, строка 64 · prototype

```
TSharedPtr<SWidget> ULiveLinkSourceFactory::BuildCreationPanel(FOnLiveLinkSourceCreated OnLiveLinkSourceCreated) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456580)

Комментарий исходника

```
Create a widget responsible for the creation of a Live Link source.
@param OnLiveLinkSourceCreated Callback to call when the source has been created by the custom UI.
@return The subpanel UI created by the factory.
```

<a id="sym-1456918"></a>

## ULiveLinkSourceFactory::CreateSource

Source/Runtime/LiveLinkInterface/Public/LiveLinkSourceFactory.h, строка 67 · prototype

```
TSharedPtr<ILiveLinkSource> ULiveLinkSourceFactory::CreateSource(const FString & ConnectionString) const
```

Явное объявление · строки 67–67

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1456919"></a>

## ULiveLinkSourceFactory::CreateSource

Source/Runtime/LiveLinkInterface/Public/LiveLinkSourceFactory.h, строка 70 · prototype

```
TSharedPtr<ILiveLinkSource> ULiveLinkSourceFactory::CreateSource(const FLiveLinkSourcePreset & SourcePreset)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456583)

Комментарий исходника

```
Override this method in child classes to allow creating a source with more context from the source preset.
```

<a id="sym-1456920"></a>

## ULiveLinkSourceFactory::IsEnabled

Source/Runtime/LiveLinkInterface/Public/LiveLinkSourceFactory.h, строка 73 · function

```
bool ULiveLinkSourceFactory::IsEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 73–73

```
73 Возвращает true
```

<a id="sym-1456921"></a>

## ULiveLinkSourceSettings::ULiveLinkSourceSettings

Source/Runtime/LiveLinkInterface/Public/LiveLinkSourceSettings.h, строка 166 · prototype

```
ULiveLinkSourceSettings::ULiveLinkSourceSettings()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456584)

<a id="sym-1456922"></a>

## ULiveLinkSourceSettings::GetSourceNameOverride

Source/Runtime/LiveLinkInterface/Public/LiveLinkSourceSettings.h, строка 206 · prototype

```
FText ULiveLinkSourceSettings::GetSourceNameOverride(class ULiveLinkSubjectSettings * SubjectSettings,FText SourceType)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456585)

Комментарий исходника

```
Get the source name that should be displayed in the UI, based on the subject's source name override and the source type.
```

<a id="sym-1456923"></a>

## ULiveLinkSourceSettings::Serialize

Source/Runtime/LiveLinkInterface/Public/LiveLinkSourceSettings.h, строка 208 · prototype

```
void ULiveLinkSourceSettings::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456586)

<a id="sym-1456924"></a>

## ULiveLinkSourceSettings::CanEditChange

Source/Runtime/LiveLinkInterface/Public/LiveLinkSourceSettings.h, строка 211 · prototype

```
bool ULiveLinkSourceSettings::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456587)

<a id="sym-1456925"></a>

## FLiveLinkTimeSynchronizationSettings::FLiveLinkTimeSynchronizationSettings

Source/Runtime/LiveLinkInterface/Public/LiveLinkSourceSettings.h, строка 222 · function

```
FLiveLinkTimeSynchronizationSettings::FLiveLinkTimeSynchronizationSettings()
```

AST · строки 222–222

```
222 Инициализирует — : FrameRate(60, 1)
222 Пустое тело функции.
```

<a id="sym-1456926"></a>

## FLiveLinkInterpolationSettings::FLiveLinkInterpolationSettings

Source/Runtime/LiveLinkInterface/Public/LiveLinkSourceSettings.h, строка 244 · function

```
FLiveLinkInterpolationSettings::FLiveLinkInterpolationSettings()
```

AST · строки 244–247

```
245 Инициализирует — : bUseInterpolation_DEPRECATED(false) , InterpolationOffset(0.5f)
247 Пустое тело функции.
```

<a id="sym-1456927"></a>

## ILiveLinkSubjectRemapperWorker::~ILiveLinkSubjectRemapperWorker

Source/Runtime/LiveLinkInterface/Public/LiveLinkSubjectRemapper.h, строка 20 · prototype

```
ILiveLinkSubjectRemapperWorker::~ILiveLinkSubjectRemapperWorker()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1456928"></a>

## ILiveLinkSubjectRemapperWorker::RemapStaticData

Source/Runtime/LiveLinkInterface/Public/LiveLinkSubjectRemapper.h, строка 23 · function

```
void ILiveLinkSubjectRemapperWorker::RemapStaticData(FLiveLinkStaticDataStruct & InOutStaticData)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1456929"></a>

## ILiveLinkSubjectRemapperWorker::RemapFrameData

Source/Runtime/LiveLinkInterface/Public/LiveLinkSubjectRemapper.h, строка 26 · function

```
void ILiveLinkSubjectRemapperWorker::RemapFrameData(const FLiveLinkStaticDataStruct & InStaticData,FLiveLinkFrameDataStruct & InOutFrameData)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1456930"></a>

## ILiveLinkSubjectRemapperWorker::IsRemapperCompatible

Source/Runtime/LiveLinkInterface/Public/LiveLinkSubjectRemapper.h, строка 29 · function

```
bool ILiveLinkSubjectRemapperWorker::IsRemapperCompatible(const FLiveLinkStaticDataStruct & InStaticData)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-1456931"></a>

## ULiveLinkSubjectRemapper::CreateWorker

Source/Runtime/LiveLinkInterface/Public/LiveLinkSubjectRemapper.h, строка 44 · prototype

```
FWorkerSharedPtr ULiveLinkSubjectRemapper::CreateWorker()
```

Явное объявление · строки 44–44

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1456932"></a>

## ULiveLinkSubjectRemapper::GetWorker

Source/Runtime/LiveLinkInterface/Public/LiveLinkSubjectRemapper.h, строка 50 · prototype

```
FWorkerSharedPtr ULiveLinkSubjectRemapper::GetWorker() const
```

Явное объявление · строки 50–50

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1456933"></a>

## ULiveLinkSubjectRemapper::Initialize

Source/Runtime/LiveLinkInterface/Public/LiveLinkSubjectRemapper.h, строка 55 · function

```
void ULiveLinkSubjectRemapper::Initialize(const FLiveLinkSubjectKey & SubjectKey)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1456934"></a>

## ULiveLinkSubjectRemapper::GetSupportedRole

Source/Runtime/LiveLinkInterface/Public/LiveLinkSubjectRemapper.h, строка 58 · prototype

```
TSubclassOf<ULiveLinkRole> ULiveLinkSubjectRemapper::GetSupportedRole() const
```

Явное объявление · строки 58–58

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1456935"></a>

## ULiveLinkSubjectRemapper::IsValidRemapper

Source/Runtime/LiveLinkInterface/Public/LiveLinkSubjectRemapper.h, строка 61 · prototype

```
bool ULiveLinkSubjectRemapper::IsValidRemapper() const
```

Явное объявление · строки 61–61

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1456936"></a>

## ULiveLinkSubjectSettings::ULiveLinkSubjectSettings

Source/Runtime/LiveLinkInterface/Public/LiveLinkSubjectSettings.h, строка 58 · prototype

```
ULiveLinkSubjectSettings::ULiveLinkSubjectSettings()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456588)

<a id="sym-1456937"></a>

## ULiveLinkSubjectSettings::Initialize

Source/Runtime/LiveLinkInterface/Public/LiveLinkSubjectSettings.h, строка 61 · function

```
void ULiveLinkSubjectSettings::Initialize(FLiveLinkSubjectKey InSubjectKey)
```

AST · строки 61–64

```
63 Записывает в Key значение MoveTemp(InSubjectKey)
```

<a id="sym-1456938"></a>

## ULiveLinkSubjectSettings::GetRebroadcastName

Source/Runtime/LiveLinkInterface/Public/LiveLinkSubjectSettings.h, строка 67 · function

```
FName ULiveLinkSubjectSettings::GetRebroadcastName() const
```

AST · строки 67–70

```
69 Возвращает Key.SubjectName.Name
```

<a id="sym-1456939"></a>

## ULiveLinkSubjectSettings::GetDisplayName

Source/Runtime/LiveLinkInterface/Public/LiveLinkSubjectSettings.h, строка 72 · function

```
FText ULiveLinkSubjectSettings::GetDisplayName() const
```

Возвращает результат FText::FromName с аргументами Key.SubjectName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает FText::FromName(Key.SubjectName)
```

<a id="sym-1456940"></a>

## ULiveLinkSubjectSettings::ValidateProcessors

Source/Runtime/LiveLinkInterface/Public/LiveLinkSubjectSettings.h, строка 111 · prototype

```
bool ULiveLinkSubjectSettings::ValidateProcessors()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456590)

Комментарий исходника

```
Validate PreProcessors, Translators and Interpolation processors. Usually called after a property change event.
Will revert a given change if it does not match the current subject role.
```

<a id="sym-1456941"></a>

## ULiveLinkSubjectSettings::PreEditChange

Source/Runtime/LiveLinkInterface/Public/LiveLinkSubjectSettings.h, строка 116 · prototype

```
void ULiveLinkSubjectSettings::PreEditChange(FProperty * Property)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456591)

<a id="sym-1456942"></a>

## ULiveLinkSubjectSettings::PostEditChangeChainProperty

Source/Runtime/LiveLinkInterface/Public/LiveLinkSubjectSettings.h, строка 117 · prototype

```
void ULiveLinkSubjectSettings::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456592)

<a id="sym-1456943"></a>

## FLiveLinkSubjectName::FLiveLinkSubjectName

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 44 · prototype

```
FLiveLinkSubjectName::FLiveLinkSubjectName()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1456944"></a>

## FLiveLinkSubjectName::FLiveLinkSubjectName

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 45 · function

```
FLiveLinkSubjectName::FLiveLinkSubjectName(FName InName)
```

AST · строки 45–45

```
45 Инициализирует — : Name(InName)
45 Пустое тело функции.
```

<a id="sym-1456945"></a>

## FLiveLinkSubjectName::FLiveLinkSubjectName

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 46 · function

```
FLiveLinkSubjectName::FLiveLinkSubjectName(EName InName)
```

AST · строки 46–46

```
46 Инициализирует — : Name(InName)
46 Пустое тело функции.
```

<a id="sym-1456946"></a>

## FLiveLinkSubjectName::IsNone

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 52 · function

```
bool FLiveLinkSubjectName::IsNone() const
```

Возвращает результат Name.IsNone без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает Name.IsNone()
```

<a id="sym-1456947"></a>

## FLiveLinkSubjectName::ToString

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 53 · function

```
FString FLiveLinkSubjectName::ToString() const
```

Возвращает результат Name.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает Name.ToString()
```

<a id="sym-1456948"></a>

## FLiveLinkSubjectName::operator FName&

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 56 · function

```
FLiveLinkSubjectName::operator FName&()
```

Границы Ctags · строки 56–56

```
56 Возвращает Name
```

<a id="sym-1456949"></a>

## FLiveLinkSubjectName::operator const FName&

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 57 · function

```
FLiveLinkSubjectName::operator const FName&() const
```

Границы Ctags · строки 57–57

```
57 Возвращает Name
```

<a id="sym-1456950"></a>

## FLiveLinkSubjectName::operator ==

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 59 · function

```
bool FLiveLinkSubjectName::operator ==(const FLiveLinkSubjectName & Other) const
```

Результат определяет оператор == для левого операнда Name и правого операнда Other.Name.

AST · строки 59–59

```
59 Возвращает Name == Other.Name
```

<a id="sym-1456951"></a>

## FLiveLinkSubjectName::operator ==

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 60 · function

```
bool FLiveLinkSubjectName::operator ==(const FName Other) const
```

Результат определяет оператор == для левого операнда Name и правого операнда Other.

AST · строки 60–60

```
60 Возвращает Name == Other
```

<a id="sym-1456952"></a>

## operator <<

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 62 · function

```
FArchive & operator <<(FArchive & Ar,FLiveLinkSubjectName & InSubjectName)
```

Границы Ctags · строки 62–66

```
64 Операция — Ar << InSubjectName.Name
65 Возвращает Ar
```

<a id="sym-1456953"></a>

## GetTypeHash

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 68 · function

```
uint32 GetTypeHash(const FLiveLinkSubjectName & Value)
```

Возвращает результат GetTypeHash с аргументами Value.Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает GetTypeHash(Value.Name)
```

<a id="sym-1456954"></a>

## FLiveLinkSubjectKey::FLiveLinkSubjectKey

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 89 · prototype

```
FLiveLinkSubjectKey::FLiveLinkSubjectKey()
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1456955"></a>

## FLiveLinkSubjectKey::FLiveLinkSubjectKey

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 90 · function

```
FLiveLinkSubjectKey::FLiveLinkSubjectKey(FGuid InSource,FName InSubjectName)
```

AST · строки 90–90

```
90 Инициализирует — : Source(InSource), SubjectName(InSubjectName)
90 Пустое тело функции.
```

<a id="sym-1456956"></a>

## FLiveLinkSubjectKey::operator ==

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 92 · function

```
bool FLiveLinkSubjectKey::operator ==(const FLiveLinkSubjectKey & Other) const
```

AST · строки 92–92

```
92 Возвращает SubjectName == Other.SubjectName && Source == Other.Source
```

<a id="sym-1456957"></a>

## FLiveLinkSubjectKey::operator !=

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 93 · function

```
bool FLiveLinkSubjectKey::operator !=(const FLiveLinkSubjectKey & Other) const
```

AST · строки 93–93

```
93 Возвращает !(*this == Other)
```

<a id="sym-1456958"></a>

## operator <<

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 95 · function

```
FArchive & operator <<(FArchive & Ar,FLiveLinkSubjectKey & InSubjectKey)
```

Границы Ctags · строки 95–100

```
97 Операция — Ar << InSubjectKey.Source
98 Операция — Ar << InSubjectKey.SubjectName
99 Возвращает Ar
```

<a id="sym-1456959"></a>

## GetTypeHash

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 102 · function

```
uint32 GetTypeHash(const FLiveLinkSubjectKey & SubjectKey)
```

AST · строки 102–105

```
104 Возвращает GetTypeHash(SubjectKey.Source) + GetTypeHash(SubjectKey.SubjectName.Name) * 13
```

<a id="sym-1456960"></a>

## FLiveLinkWorldTime::FLiveLinkWorldTime

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 116 · function

```
FLiveLinkWorldTime::FLiveLinkWorldTime()
```

AST · строки 116–120

```
117 Инициализирует — : Offset(0.0)
119 Записывает в Time значение FPlatformTime::Seconds()
```

<a id="sym-1456961"></a>

## FLiveLinkWorldTime::FLiveLinkWorldTime

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 122 · function

```
FLiveLinkWorldTime::FLiveLinkWorldTime(const double InTime)
```

AST · строки 122–127

```
123 Инициализирует — : Time(InTime)
126 Записывает в Offset значение FPlatformTime::Seconds() - InTime
```

<a id="sym-1456962"></a>

## FLiveLinkWorldTime::FLiveLinkWorldTime

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 129 · function

```
FLiveLinkWorldTime::FLiveLinkWorldTime(const double InTime,const double InOffset)
```

AST · строки 129–133

```
130 Инициализирует — : Time(InTime) , Offset(InOffset)
132 Пустое тело функции.
```

<a id="sym-1456963"></a>

## FLiveLinkWorldTime::GetSourceTime

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 136 · function

```
double FLiveLinkWorldTime::GetSourceTime() const
```

AST · строки 136–139

```
138 Возвращает Time
```

<a id="sym-1456964"></a>

## FLiveLinkWorldTime::GetOffset

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 142 · function

```
double FLiveLinkWorldTime::GetOffset() const
```

AST · строки 142–145

```
144 Возвращает Offset
```

<a id="sym-1456965"></a>

## FLiveLinkWorldTime::GetOffsettedTime

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 148 · function

```
double FLiveLinkWorldTime::GetOffsettedTime() const
```

AST · строки 148–151

```
150 Возвращает Time + Offset
```

<a id="sym-1456966"></a>

## FLiveLinkWorldTime::SetClockOffset

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 154 · function

```
void FLiveLinkWorldTime::SetClockOffset(double ClockOffset)
```

Выполняет присваивание Offset из ClockOffset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 154–157

```
156 Записывает в Offset значение ClockOffset
```

<a id="sym-1456967"></a>

## FLiveLinkTime::FLiveLinkTime

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 182 · function

```
FLiveLinkTime::FLiveLinkTime()
```

AST · строки 182–186

```
183 Инициализирует — : WorldTime(0.0) , SceneTime()
185 Пустое тело функции.
```

<a id="sym-1456968"></a>

## FLiveLinkTime::FLiveLinkTime

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 188 · function

```
FLiveLinkTime::FLiveLinkTime(double InWorldTime,const FQualifiedFrameTime & InSceneTime)
```

AST · строки 188–192

```
189 Инициализирует — : WorldTime(InWorldTime) , SceneTime(InSceneTime)
191 Пустое тело функции.
```

<a id="sym-1456969"></a>

## FLiveLinkBaseFrameData::GetLiveLinkTime

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 240 · function

```
FLiveLinkTime FLiveLinkBaseFrameData::GetLiveLinkTime() const
```

AST · строки 240–240

```
240 Возвращает FLiveLinkTime(WorldTime.GetOffsettedTime(), MetaData.SceneTime)
```

<a id="sym-1456970"></a>

## FLiveLinkBaseStaticData::FindPropertyValue

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 265 · function

```
bool FLiveLinkBaseStaticData::FindPropertyValue(const FLiveLinkBaseFrameData & FrameData,const FName PropertyName,float & OutValue) const
```

AST · строки 265–277

```
267 Если (PropertyNames.Num() == FrameData.PropertyValues.Num())
269   Объявляет — const int32 FoundIndex = PropertyNames.Find(PropertyName);
270   Если (FoundIndex != INDEX_NONE)
272     Записывает в OutValue значение FrameData.PropertyValues[FoundIndex]
273     Возвращает true
276 Возвращает false
```

<a id="sym-1456971"></a>

## FLiveLinkBaseBlueprintData::FLiveLinkBaseBlueprintData

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 290 · prototype

```
FLiveLinkBaseBlueprintData::FLiveLinkBaseBlueprintData()
```

Явное объявление · строки 290–290

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1456972"></a>

## FLiveLinkBaseBlueprintData::~FLiveLinkBaseBlueprintData

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 292 · prototype

```
FLiveLinkBaseBlueprintData::~FLiveLinkBaseBlueprintData()
```

Явное объявление · строки 292–292

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1456973"></a>

## FLiveLinkBaseDataStruct::FLiveLinkBaseDataStruct

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 304 · prototype

```
FLiveLinkBaseDataStruct::FLiveLinkBaseDataStruct()
```

Явное объявление · строки 304–304

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1456974"></a>

## FLiveLinkBaseDataStruct::FLiveLinkBaseDataStruct

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 307 · function

```
FLiveLinkBaseDataStruct::FLiveLinkBaseDataStruct(const UScriptStruct * InType,BaseType * InData)
```

AST · строки 307–310

```
308 Инициализирует — : WrappedStruct(InType, reinterpret_cast<uint8*>(InData))
309 Пустое тело функции.
```

<a id="sym-1456975"></a>

## FLiveLinkBaseDataStruct::FLiveLinkBaseDataStruct

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 313 · function

```
FLiveLinkBaseDataStruct::FLiveLinkBaseDataStruct(const UScriptStruct * InType)
```

AST · строки 313–316

```
314 Инициализирует — : WrappedStruct(InType)
315 Пустое тело функции.
```

<a id="sym-1456976"></a>

## FLiveLinkBaseDataStruct::FLiveLinkBaseDataStruct

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 318 · function

```
FLiveLinkBaseDataStruct::FLiveLinkBaseDataStruct(FLiveLinkBaseDataStruct && InOther)
```

AST · строки 318–321

```
319 Инициализирует — : WrappedStruct(MoveTemp(InOther.WrappedStruct))
320 Пустое тело функции.
```

<a id="sym-1456977"></a>

## FLiveLinkBaseDataStruct::IsValid

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 324 · function

```
bool FLiveLinkBaseDataStruct::IsValid() const
```

AST · строки 324–327

```
326 Возвращает GetBaseData() != nullptr
```

<a id="sym-1456978"></a>

## FLiveLinkBaseDataStruct::Reset

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 329 · function

```
void FLiveLinkBaseDataStruct::Reset()
```

Передаёт управление WrappedStruct.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 329–332

```
331 Вызывает WrappedStruct.Reset()
```

<a id="sym-1456979"></a>

## FLiveLinkBaseDataStruct::GetBaseData

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 334 · function

```
BaseType * FLiveLinkBaseDataStruct::GetBaseData()
```

AST · строки 334–337

```
336 Возвращает reinterpret_cast<BaseType*>(WrappedStruct.GetStructMemory())
```

<a id="sym-1456980"></a>

## FLiveLinkBaseDataStruct::GetBaseData

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 339 · function

```
const BaseType * FLiveLinkBaseDataStruct::GetBaseData() const
```

AST · строки 339–342

```
341 Возвращает reinterpret_cast<const BaseType*>(WrappedStruct.GetStructMemory())
```

<a id="sym-1456981"></a>

## FLiveLinkBaseDataStruct::GetStruct

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 344 · function

```
const UScriptStruct * FLiveLinkBaseDataStruct::GetStruct() const
```

AST · строки 344–347

```
346 Возвращает ::Cast<const UScriptStruct>(WrappedStruct.GetStruct())
```

<a id="sym-1456982"></a>

## FLiveLinkBaseDataStruct::InitializeWith

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 354 · function

```
void FLiveLinkBaseDataStruct::InitializeWith(const DataType * InData)
```

AST · строки 354–358

```
356 Операция — static_assert(TIsDerivedFrom<typename TRemoveReference<DataType>::Type, BaseType>::IsDerived, "'DataType' template parameter must be derived from 'BaseType' to InitializeWith.");
357 Вызывает InitializeWith(DataType::StaticStruct(), InData)
```

<a id="sym-1456983"></a>

## FLiveLinkBaseDataStruct::InitializeWith

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 364 · function

```
void FLiveLinkBaseDataStruct::InitializeWith(const UScriptStruct * InOtherStruct,const BaseType * InData)
```

AST · строки 364–374

```
366 Вызывает check(InOtherStruct)
369 Вызывает WrappedStruct.Initialize(InOtherStruct)
370 Если (InData)
372   Вызывает GetStruct()->CopyScriptStruct(GetBaseData(), InData)
```

<a id="sym-1456984"></a>

## FLiveLinkBaseDataStruct::InitializeWith

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 380 · function

```
void FLiveLinkBaseDataStruct::InitializeWith(const FLiveLinkBaseDataStruct & InOther)
```

AST · строки 380–388

```
383 Вызывает WrappedStruct.Initialize(InOther.GetStruct())
384 Если (InOther.GetBaseData())
386   Вызывает GetStruct()->CopyScriptStruct(GetBaseData(), InOther.GetBaseData())
```

<a id="sym-1456985"></a>

## FLiveLinkBaseDataStruct::CloneData

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 390 · function

```
BaseType * FLiveLinkBaseDataStruct::CloneData() const
```

AST · строки 390–400

```
392 Объявляет — BaseType* DataStruct = nullptr;
393 Если (const UScriptStruct* ScriptStructPtr = ::Cast<UScriptStruct>(WrappedStruct.GetStruct()))
395   Записывает в DataStruct значение (BaseType*)FMemory::Malloc(ScriptStructPtr->GetStructureSize() ? ScriptStructPtr->GetStructureSize() : 1)
396   Вызывает ScriptStructPtr->InitializeStruct(DataStruct)
397   Вызывает ScriptStructPtr->CopyScriptStruct(DataStruct, GetBaseData())
399 Возвращает DataStruct
```

<a id="sym-1456986"></a>

## FLiveLinkBaseDataStruct::Cast

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 403 · function

```
Type * FLiveLinkBaseDataStruct::Cast()
```

AST · строки 403–406

```
405 Возвращает FCastImpl<Type>::Cast(GetStruct(), GetBaseData())
```

<a id="sym-1456987"></a>

## FLiveLinkBaseDataStruct::Cast

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 409 · function

```
const Type * FLiveLinkBaseDataStruct::Cast() const
```

AST · строки 409–412

```
411 Возвращает FCastImpl<Type>::ConstCast(GetStruct(), GetBaseData())
```

<a id="sym-1456988"></a>

## FLiveLinkBaseDataStruct::operator =

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 414 · function

```
FLiveLinkBaseDataStruct & FLiveLinkBaseDataStruct::operator =(FLiveLinkBaseDataStruct && InOther)
```

Границы Ctags · строки 414–418

```
416 Записывает в WrappedStruct значение MoveTemp(InOther.WrappedStruct)
417 Возвращает *this
```

<a id="sym-1456989"></a>

## FLiveLinkBaseDataStruct::operator ==

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 420 · function

```
bool FLiveLinkBaseDataStruct::operator ==(const FLiveLinkBaseDataStruct & Other) const
```

AST · строки 420–431

```
422 Если (Other.GetStruct() == GetStruct())
424   Если (GetBaseData())
426     Возвращает GetStruct()->CompareScriptStruct(GetBaseData(), Other.GetBaseData(), PPF_None)
428   Возвращает Other.GetBaseData() == nullptr
430 Возвращает false
```

<a id="sym-1456990"></a>

## FLiveLinkBaseDataStruct::operator !=

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 433 · function

```
bool FLiveLinkBaseDataStruct::operator !=(const FLiveLinkBaseDataStruct & Other) const
```

AST · строки 433–436

```
435 Возвращает !(*this == Other)
```

<a id="sym-1456991"></a>

## operator <<

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 438 · function

```
FArchive & operator <<(FArchive & Ar,FLiveLinkBaseDataStruct & InStruct)
```

Границы Ctags · строки 438–473

```
440 Если (Ar.IsLoading())
442   Объявляет — FString StructPath;
443   Операция — Ar << StructPath
444   Если (!StructPath.IsEmpty())
446     Объявляет — UScriptStruct* ScriptStructPtr = FindObject<UScriptStruct>(nullptr, *StructPath, EFindObjectFlags::None);
447     Если (ScriptStructPtr == nullptr || !ScriptStructPtr->IsChildOf(TBaseStructure<BaseType>::Get()))
449       Вызывает Ar.SetError()
450       Возвращает Ar
452     Вызывает InStruct.WrappedStruct.Initialize(ScriptStructPtr)
453     Вызывает ScriptStructPtr->SerializeItem(Ar, InStruct.GetBaseData(), nullptr)
457 Иначе
459   Объявляет — FString StructPath;
460   Если (UScriptStruct* ScriptStructPtr = const_cast<UScriptStruct*>(::Cast<UScriptStruct>(InStruct.GetStruct())))
462     Записывает в StructPath значение ScriptStructPtr->GetPathName()
463     Операция — Ar << StructPath
464     Вызывает ScriptStructPtr->SerializeItem(Ar, InStruct.GetBaseData(), nullptr)
466   Иначе
468     Операция — Ar << StructPath
472 Возвращает Ar
```

<a id="sym-1456992"></a>

## FLiveLinkBaseDataStruct::FCastImpl::Cast

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 479 · function

```
Type * FLiveLinkBaseDataStruct::FCastImpl::Cast(const UScriptStruct * ScriptStruct,BaseType * BaseData)
```

AST · строки 479–494

```
481 Если (std::is_same_v<Type, BaseType>)
483   Возвращает StaticCast<Type*>(BaseData)
485 Иначе
487   Операция — static_assert(TIsDerivedFrom<typename TRemoveReference<Type>::Type, BaseType>::IsDerived, "'Type' template parameter must be derived from 'BaseType' to Cast.");
488   Если (ScriptStruct && ScriptStruct->IsChildOf(Type::StaticStruct()))
490     Возвращает StaticCast<Type*>(BaseData)
492   Возвращает nullptr
```

<a id="sym-1456993"></a>

## FLiveLinkBaseDataStruct::FCastImpl::ConstCast

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 495 · function

```
const Type * FLiveLinkBaseDataStruct::FCastImpl::ConstCast(const UScriptStruct * ScriptStruct,const BaseType * BaseData)
```

AST · строки 495–505

```
497 Если (std::is_same_v<Type, BaseType>)
499   Возвращает StaticCast<const Type*>(BaseData)
501 Иначе
503   Возвращает const_cast<const Type*>(Cast(ScriptStruct, const_cast<BaseType*>(BaseData)))
```

<a id="sym-1456994"></a>

## FLiveLinkFrameRate::IsValid

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 544 · function

```
bool FLiveLinkFrameRate::IsValid() const
```

Результат определяет оператор > для левого операнда Denominator и правого операнда 0.

AST · строки 544–547

```
546 Возвращает Denominator > 0
```

<a id="sym-1456995"></a>

## FLiveLinkTimeCode_Base_DEPRECATED::FLiveLinkTimeCode_Base_DEPRECATED

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 582 · function

```
FLiveLinkTimeCode_Base_DEPRECATED::FLiveLinkTimeCode_Base_DEPRECATED()
```

AST · строки 582–584

```
583 Инициализирует — : Seconds(0), Frames(0), FrameRate()
584 Пустое тело функции.
```

<a id="sym-1456996"></a>

## FLiveLinkTimeCode_Base_DEPRECATED::FLiveLinkTimeCode_Base_DEPRECATED

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 586 · function

```
FLiveLinkTimeCode_Base_DEPRECATED::FLiveLinkTimeCode_Base_DEPRECATED(const int32 InSeconds,const int32 InFrames,const FLiveLinkFrameRate & InFrameRate)
```

AST · строки 586–588

```
587 Инициализирует — : Seconds(InSeconds), Frames(InFrames), FrameRate(InFrameRate)
588 Пустое тело функции.
```

<a id="sym-1456997"></a>

## FLiveLinkTimeCode::operator FQualifiedFrameTime

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 602 · function

```
FLiveLinkTimeCode::operator FQualifiedFrameTime() const
```

Границы Ctags · строки 602–607

```
604 Объявляет — int32 TotalFrameNumber = (int32)FMath::RoundToZero(Seconds * (FrameRate.Numerator / (double)FrameRate.Denominator)) + Frames;
605 Объявляет — FFrameTime FrameTime = FFrameTime(TotalFrameNumber);
606 Возвращает FQualifiedFrameTime(FrameTime, FrameRate)
```

<a id="sym-1456998"></a>

## FLiveLinkTimeCode::operator =

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 609 · function

```
FLiveLinkTimeCode & FLiveLinkTimeCode::operator =(const FQualifiedFrameTime & InFrameTime)
```

Границы Ctags · строки 609–619

```
611 Объявляет — const int32 NumberOfFramesInSecond = FMath::CeilToInt32(InFrameTime.Rate.AsDecimal());
612 Объявляет — const int32 NumberOfFrames = (int32)(FMath::RoundToZero(InFrameTime.Time.AsDecimal()));
614 Записывает в Seconds значение (int32)FMath::RoundToZero(NumberOfFrames / (double)NumberOfFramesInSecond)
615 Записывает в Frames значение NumberOfFrames % NumberOfFramesInSecond
616 Записывает в FrameRate значение FLiveLinkFrameRate(InFrameTime.Rate.Numerator, InFrameTime.Rate.Denominator)
618 Возвращает *this
```

<a id="sym-1456999"></a>

## FLiveLinkCurveElement::FLiveLinkCurveElement

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 631 · function

```
FLiveLinkCurveElement::FLiveLinkCurveElement()
```

AST · строки 631–634

```
632 Инициализирует — : CurveName(NAME_None) , CurveValue(0.f)
634 Пустое тело функции.
```

<a id="sym-1457000"></a>

## FLiveLinkCurveElement::FLiveLinkCurveElement

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 636 · function

```
FLiveLinkCurveElement::FLiveLinkCurveElement(FName InCurveName,float InCurveValue)
```

AST · строки 636–639

```
637 Инициализирует — : CurveName(InCurveName) , CurveValue(InCurveValue)
639 Пустое тело функции.
```

