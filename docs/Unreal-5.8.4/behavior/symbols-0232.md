# Записи 231001–232000

[По модулям](README.md) · [Предыдущий том](symbols-0231.md) · [Следующий том](symbols-0233.md)

<a id="sym-231001"></a>

## FDaySequenceActorPreview::OnBeginPIE

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.cpp, строка 327 · function

```
void FDaySequenceActorPreview::OnBeginPIE(bool)
```

Передаёт управление EnablePreview с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 327–330

```
329 Вызывает EnablePreview(false)
```

<a id="sym-231002"></a>

## FDaySequenceActorPreview::OnWorldCleanup

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.cpp, строка 332 · function

```
void FDaySequenceActorPreview::OnWorldCleanup(UWorld * World,bool bSessionEnded,bool bCleanupResources)
```

AST · строки 332–338

```
334 Если (World && World->WorldType == EWorldType::Editor)
336   Вызывает EnablePreview(false)
```

<a id="sym-231003"></a>

## FDaySequenceActorPreview::UpdateLevelEditorViewports

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.cpp, строка 340 · function

```
void FDaySequenceActorPreview::UpdateLevelEditorViewports()
```

AST · строки 340–368

```
342 Если (!GEditor)
344   Завершает вызов без значения
348 Объявляет — const bool bIsInPIEOrSimulate = GEditor->PlayWorld != NULL || GEditor->bIsSimulatingInEditor;
349 Если (bIsInPIEOrSimulate)
351   Завершает вызов без значения
357 Перебор — for (FEditorViewportClient* LevelVC : GEditor->GetLevelViewportClients())
359   Если (LevelVC)
361     Если (!LevelVC->IsRealtime())
363       Вызывает LevelVC->RequestRealTimeFrames(1)
365     Вызывает LevelVC->Invalidate()
```

<a id="sym-231004"></a>

## FDaySequenceActorPreview::Register

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.cpp, строка 370 · function

```
void FDaySequenceActorPreview::Register()
```

AST · строки 370–377

```
372 Вызывает FDaySequenceEditorToolkit::OnToolkitPostMapChanged().AddRaw(this, &FDaySequenceActorPreview::OnDaySequenceToolkitPostMapChanged)
373 Вызывает FEditorDelegates::MapChange.AddRaw(this, &FDaySequenceActorPreview::OnMapChanged)
374 Вызывает FEditorDelegates::BeginPIE.AddRaw(this, &FDaySequenceActorPreview::OnBeginPIE)
375 Вызывает FCoreDelegates::OnEnginePreExit.AddRaw(this, &FDaySequenceActorPreview::Deregister)
376 Вызывает FWorldDelegates::OnWorldCleanup.AddRaw(this, &FDaySequenceActorPreview::OnWorldCleanup)
```

<a id="sym-231005"></a>

## FDaySequenceActorPreview::Deregister

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.cpp, строка 379 · function

```
void FDaySequenceActorPreview::Deregister()
```

AST · строки 379–409

```
381 Вызывает FDaySequenceEditorToolkit::OnToolkitPostMapChanged().RemoveAll(this)
382 Вызывает FEditorDelegates::MapChange.RemoveAll(this)
383 Вызывает FEditorDelegates::BeginPIE.RemoveAll(this)
384 Вызывает FWorldDelegates::OnWorldCleanup.RemoveAll(this)
386 Если (GEditor)
388   Если (const UWorld* World = GEditor->GetEditorWorldContext().World())
390     Если (UDaySequenceSubsystem* DaySubsystem = World->GetSubsystem<UDaySequenceSubsystem>())
392       Вызывает DaySubsystem->OnDaySequenceActorSetEvent.RemoveAll(this)
396   Вызывает GEditor->OnBlueprintPreCompile().RemoveAll(this)
397   Вызывает GEditor->OnEditorClose().RemoveAll(this)
408 Вызывает DaySequenceActor.Reset()
```

<a id="sym-231006"></a>

## FDaySequenceActorPreview::MakeTransportControls

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.cpp, строка 411 · function

```
TSharedRef<SWidget> FDaySequenceActorPreview::MakeTransportControls(bool bExtended) const
```

AST · строки 411–415

```
413 Объявляет — const TSharedPtr<ISequencer> Sequencer = DaySequencePreviewToolkit.IsValid() ? DaySequencePreviewToolkit.Pin()->GetSequencer() : nullptr;
414 Возвращает Sequencer ? Sequencer->MakeTransportControls(bExtended) : SNullWidget::NullWidget
```

<a id="sym-231007"></a>

## FDaySequenceActorPreview::UpdateDetails

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.cpp, строка 417 · function

```
void FDaySequenceActorPreview::UpdateDetails()
```

AST · строки 417–429

```
419 Объявляет — FPropertyEditorModule& EditModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
420 Объявляет — static const FName DetailsTabIdentifiers[] = { "LevelEditorSelectionDetails", "LevelEditorSelectionDetails2", "LevelEditorSelectionDetails3", "LevelEditorSelectionDetails4" };
421 Перебор — for (const FName& DetailsTabIdentifier : DetailsTabIdentifiers)
423   Объявляет — TSharedPtr<IDetailsView> DetailsView = EditModule.FindDetailView(DetailsTabIdentifier);
424   Если (DetailsView.IsValid())
426     Вызывает DetailsView->ForceRefresh()
```

<a id="sym-231008"></a>

## FDaySequenceActorPreview::IsTickable

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.cpp, строка 443 · function

```
bool FDaySequenceActorPreview::IsTickable() const
```

AST · строки 443–446

```
445 Возвращает GIsRunning && GEditor && GEditor->PlayWorld == nullptr && !IsPreviewEnabled()
```

<a id="sym-231009"></a>

## FDaySequenceActorPreview::GetStatId

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.cpp, строка 448 · function

```
TStatId FDaySequenceActorPreview::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FDaySequenceActorPreview, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 448–451

```
450 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FDaySequenceActorPreview, STATGROUP_Tickables)
```

<a id="sym-231010"></a>

## FDaySequenceActorPreview::Tick

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.cpp, строка 453 · function

```
void FDaySequenceActorPreview::Tick(float DeltaTime)
```

AST · строки 453–464

```
455 Если (!DaySequenceActor.IsValid())
457   Вызывает UpdateActorPreview()
460 Если (IsValid() && !FDaySequenceEditorToolkit::HasOpenSequenceEditorToolkits())
462   Вызывает EnablePreview(true)
```

<a id="sym-231011"></a>

## FDaySequenceActorPreview::~FDaySequenceActorPreview

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.h, строка 20 · prototype

```
FDaySequenceActorPreview::~FDaySequenceActorPreview()
```

[Разбор связанной реализации](symbols-0231.md#sym-230982)

<a id="sym-231012"></a>

## FDaySequenceActorPreview::IsValid

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.h, строка 23 · prototype

```
bool FDaySequenceActorPreview::IsValid() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230984)

Комментарий исходника

```
@return true if the current state has a valid DaySequence actor.
```

<a id="sym-231013"></a>

## FDaySequenceActorPreview::GetPreviewActor

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.h, строка 26 · prototype

```
TWeakObjectPtr<ADaySequenceActor> FDaySequenceActorPreview::GetPreviewActor() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230985)

Комментарий исходника

```
@return Weak pointer to the DaySequence actor.
```

<a id="sym-231014"></a>

## FDaySequenceActorPreview::GetPreviewSequencer

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.h, строка 29 · prototype

```
TWeakPtr<ISequencer> FDaySequenceActorPreview::GetPreviewSequencer() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230986)

Комментарий исходника

```
@return Weak pointer to the sequencer instance hosting the DaySequence actor preview.
```

<a id="sym-231015"></a>

## FDaySequenceActorPreview::GetPreviewTime

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.h, строка 32 · prototype

```
float FDaySequenceActorPreview::GetPreviewTime() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230987)

Комментарий исходника

```
@return float, the preview time in hours
```

<a id="sym-231016"></a>

## FDaySequenceActorPreview::SetPreviewTime

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.h, строка 39 · prototype

```
void FDaySequenceActorPreview::SetPreviewTime(float PreviewTime)
```

[Разбор связанной реализации](symbols-0231.md#sym-230988)

Комментарий исходника

```
Sets the preview time on the preview sequencer instance.

@param PreviewTime the time to set in hours.
```

<a id="sym-231017"></a>

## FDaySequenceActorPreview::IsPreviewEnabled

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.h, строка 42 · prototype

```
bool FDaySequenceActorPreview::IsPreviewEnabled() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230989)

Комментарий исходника

```
@return true if there is an active preview.
```

<a id="sym-231018"></a>

## FDaySequenceActorPreview::GetDayLength

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.h, строка 45 · prototype

```
float FDaySequenceActorPreview::GetDayLength() const
```

[Разбор связанной реализации](symbols-0231.md#sym-230990)

Комментарий исходника

```
@return the length of a game day in hours.
```

<a id="sym-231019"></a>

## FDaySequenceActorPreview::EnablePreview

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.h, строка 53 · prototype

```
void FDaySequenceActorPreview::EnablePreview(bool bEnable)
```

[Разбор связанной реализации](symbols-0231.md#sym-230991)

Комментарий исходника

```
Enables/disables the actor preview for the current DaySequence actor. This will only
enable actor preview if there are no active Sequence Editor toolkits.

@param bEnable if true, initializes a new preview, otherwise shuts down any active preview.
```

<a id="sym-231020"></a>

## FDaySequenceActorPreview::Register

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.h, строка 56 · prototype

```
void FDaySequenceActorPreview::Register()
```

[Разбор связанной реализации](symbols-0232.md#sym-231004)

Комментарий исходника

```
Register actor preview state delegates.
```

<a id="sym-231021"></a>

## FDaySequenceActorPreview::Deregister

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.h, строка 59 · prototype

```
void FDaySequenceActorPreview::Deregister()
```

[Разбор связанной реализации](symbols-0232.md#sym-231005)

Комментарий исходника

```
Deregister actor preview state delegates.
```

<a id="sym-231022"></a>

## FDaySequenceActorPreview::MakeTransportControls

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.h, строка 67 · prototype

```
TSharedRef<SWidget> FDaySequenceActorPreview::MakeTransportControls(bool bExtended) const
```

[Разбор связанной реализации](symbols-0232.md#sym-231006)

Комментарий исходника

```
Utility function to generate transport controls for the preview sequencer.

@param bExtended if true, add extended Sequencer playback controls
@return transport control widget if preview sequencer is valid, SNullWidget otherwise.
```

<a id="sym-231023"></a>

## FDaySequenceActorPreview::UpdateActorPreview

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.h, строка 71 · prototype

```
void FDaySequenceActorPreview::UpdateActorPreview()
```

[Разбор связанной реализации](symbols-0231.md#sym-230983)

Комментарий исходника

```
Synchronize the actor preview state to the editor world.
```

<a id="sym-231024"></a>

## FDaySequenceActorPreview::ClosePreviewToolkit

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.h, строка 74 · prototype

```
void FDaySequenceActorPreview::ClosePreviewToolkit()
```

[Разбор связанной реализации](symbols-0231.md#sym-230993)

Комментарий исходника

```
Close the active preview toolkit.
```

<a id="sym-231025"></a>

## FDaySequenceActorPreview::UpdateLevelEditorViewports

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.h, строка 80 · prototype

```
void FDaySequenceActorPreview::UpdateLevelEditorViewports()
```

[Разбор связанной реализации](symbols-0232.md#sym-231003)

Комментарий исходника

```
Invalidate level editor viewports to ensure a tick is fired to process
any invalidated main sequences on the active DaySequenceActor.
```

<a id="sym-231026"></a>

## FDaySequenceActorPreview::OnTimeOfDayPreviewChanged

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.h, строка 82 · prototype

```
void FDaySequenceActorPreview::OnTimeOfDayPreviewChanged(float PreviewHours)
```

[Разбор связанной реализации](symbols-0231.md#sym-230995)

<a id="sym-231027"></a>

## FDaySequenceActorPreview::OnBlueprintPreCompile

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.h, строка 83 · prototype

```
void FDaySequenceActorPreview::OnBlueprintPreCompile(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-0231.md#sym-230994)

<a id="sym-231028"></a>

## FDaySequenceActorPreview::OnPreRootSequenceChanged

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.h, строка 84 · prototype

```
void FDaySequenceActorPreview::OnPreRootSequenceChanged()
```

[Разбор связанной реализации](symbols-0231.md#sym-230996)

<a id="sym-231029"></a>

## FDaySequenceActorPreview::OnPostRootSequenceChanged

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.h, строка 85 · prototype

```
void FDaySequenceActorPreview::OnPostRootSequenceChanged()
```

[Разбор связанной реализации](symbols-0231.md#sym-230997)

<a id="sym-231030"></a>

## FDaySequenceActorPreview::OnDaySequenceToolkitPostMapChanged

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.h, строка 86 · prototype

```
void FDaySequenceActorPreview::OnDaySequenceToolkitPostMapChanged()
```

[Разбор связанной реализации](symbols-0231.md#sym-230998)

<a id="sym-231031"></a>

## FDaySequenceActorPreview::OnMapChanged

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.h, строка 87 · prototype

```
void FDaySequenceActorPreview::OnMapChanged(uint32 MapChangeFlags)
```

[Разбор связанной реализации](symbols-0231.md#sym-230999)

<a id="sym-231032"></a>

## FDaySequenceActorPreview::OnGlobalTimeChanged

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.h, строка 88 · prototype

```
void FDaySequenceActorPreview::OnGlobalTimeChanged()
```

[Разбор связанной реализации](symbols-0231.md#sym-231000)

<a id="sym-231033"></a>

## FDaySequenceActorPreview::OnBeginPIE

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.h, строка 89 · prototype

```
void FDaySequenceActorPreview::OnBeginPIE(bool bSimulate)
```

[Разбор связанной реализации](symbols-0232.md#sym-231001)

<a id="sym-231034"></a>

## FDaySequenceActorPreview::OnWorldCleanup

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.h, строка 90 · prototype

```
void FDaySequenceActorPreview::OnWorldCleanup(UWorld * World,bool bSessionEnded,bool bCleanupResources)
```

[Разбор связанной реализации](symbols-0232.md#sym-231002)

<a id="sym-231035"></a>

## FDaySequenceActorPreview::Tick

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.h, строка 93 · prototype

```
void FDaySequenceActorPreview::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0232.md#sym-231010)

Комментарий исходника

```
~ Begin FTickableEditorObject interface
```

<a id="sym-231036"></a>

## FDaySequenceActorPreview::GetTickableTickType

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.h, строка 94 · function

```
ETickableTickType FDaySequenceActorPreview::GetTickableTickType() const
```

AST · строки 94–94

```
94 Возвращает ETickableTickType::Conditional
```

<a id="sym-231037"></a>

## FDaySequenceActorPreview::IsTickable

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.h, строка 95 · prototype

```
bool FDaySequenceActorPreview::IsTickable() const
```

[Разбор связанной реализации](symbols-0232.md#sym-231008)

<a id="sym-231038"></a>

## FDaySequenceActorPreview::GetStatId

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.h, строка 96 · prototype

```
TStatId FDaySequenceActorPreview::GetStatId() const
```

[Разбор связанной реализации](symbols-0232.md#sym-231009)

<a id="sym-231039"></a>

## FDaySequenceActorPreview::UpdateDetails

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceActorPreview.h, строка 100 · prototype

```
void FDaySequenceActorPreview::UpdateDetails()
```

[Разбор связанной реализации](symbols-0232.md#sym-231007)

<a id="sym-231040"></a>

## FDaySequenceConditionSetCustomization::MakeInstance

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceConditionSetCustomization.cpp, строка 13 · function

```
TSharedRef<IPropertyTypeCustomization> FDaySequenceConditionSetCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FDaySequenceConditionSetCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает MakeShareable(new FDaySequenceConditionSetCustomization)
```

<a id="sym-231041"></a>

## FDaySequenceConditionSetCustomization::CustomizeHeader

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceConditionSetCustomization.cpp, строка 18 · function

```
void FDaySequenceConditionSetCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 18–34

```
20 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .VAlign(VAlign_Center) [ SNew(SBox) [ SNew(SDaySequenceConditionSetCombo) .StructPropertyHandle(StructPropertyHandle) ] ]
```

<a id="sym-231042"></a>

## FDaySequenceConditionSetCustomization::CustomizeChildren

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceConditionSetCustomization.cpp, строка 36 · function

```
void FDaySequenceConditionSetCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 36–37

```
37 Пустое тело функции.
```

<a id="sym-231043"></a>

## FDaySequenceEditorActorBinding::FDaySequenceEditorActorBinding

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorActorBinding.cpp, строка 24 · function

```
FDaySequenceEditorActorBinding::FDaySequenceEditorActorBinding(TSharedRef<ISequencer> InSequencer)
```

AST · строки 24–27

```
25 Инициализирует — : Sequencer(InSequencer)
26 Пустое тело функции.
```

<a id="sym-231044"></a>

## FDaySequenceEditorActorBinding::GetDisplayName

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorActorBinding.cpp, строка 29 · function

```
FText FDaySequenceEditorActorBinding::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DaySequenceEditorActorBinding_DisplayName", "Day Sequence Specialized Binding". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает LOCTEXT("DaySequenceEditorActorBinding_DisplayName", "Day Sequence Specialized Binding")
```

<a id="sym-231045"></a>

## FDaySequenceEditorActorBinding::BuildSequencerAddMenu

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorActorBinding.cpp, строка 34 · function

```
void FDaySequenceEditorActorBinding::BuildSequencerAddMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 34–43

```
36 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AddActor_Label", "Actor To Sequencer"), LOCTEXT("AddActor_ToolTip", "Allow sequencer to possess an actor that already exists in the current level"), FNewMenuDelegate::CreateRaw(this, &FDaySequenceEditorActorBinding::AddPossessActorMenuExtensions), false /*bInOpenSubMenuOnClick*/, FSlateIcon("DaySequenceStyle", "DaySequenceEditor.PossessNewActor") )
```

<a id="sym-231046"></a>

## FDaySequenceEditorActorBinding::SupportsSequence

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorActorBinding.cpp, строка 45 · function

```
bool FDaySequenceEditorActorBinding::SupportsSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 45–48

```
47 Возвращает InSequence->GetClass() == UDaySequence::StaticClass()
```

<a id="sym-231047"></a>

## FDaySequenceEditorActorBinding::AddPossessActorMenuExtensions

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorActorBinding.cpp, строка 50 · function

```
void FDaySequenceEditorActorBinding::AddPossessActorMenuExtensions(FMenuBuilder & MenuBuilder)
```

AST · строки 50–155

```
58 Объявляет — TSet<UObject*> ExistingPossessedObjects;
59 Если (Sequencer.IsValid())
61   Объявляет — UMovieSceneSequence* MovieSceneSequence = Sequencer.Pin()->GetFocusedMovieSceneSequence();
62   Объявляет — UMovieScene* MovieScene = MovieSceneSequence->GetMovieScene();
63   Если (MovieScene)
65     Цикл — for (int32 Index = 0; Index < MovieScene->GetPossessableCount(); Index++)
67       Объявляет — FMovieScenePossessable& Possessable = MovieScene->GetPossessable(Index);
68       Объявляет — TArray<UObject*, TInlineAllocator<1>> BoundObjects;
69       Вызывает MovieSceneSequence->LocateBoundObjects(Possessable.GetGuid(), UE::UniversalObjectLocator::FResolveParams(Sequencer.Pin()->GetPlaybackContext()), Sequencer.Pin()->GetSharedPlaybackState(), BoundObjects)
72       Вызывает ExistingPossessedObjects.Append(BoundObjects)
77 Объявляет — auto IsActorValidForPossession = [=](const AActor* InActor, TSet<UObject*> InPossessedObjectSet) { return !InPossessedObjectSet.Contains((UObject*)InActor); };
83 Объявляет — TArray<AActor*> ActorsValidForPossession;
84 Вызывает GEditor->GetSelectedActors()->GetSelectedObjects(ActorsValidForPossession)
85 Вызывает ActorsValidForPossession.RemoveAll([&](AActor* In){ return !IsActorValidForPossession(In, ExistingPossessedObjects); })
87 Объявляет — FText SelectedLabel;
88 Объявляет — FSlateIcon ActorIcon = FSlateIconFinder::FindIconForClass(AActor::StaticClass());
89 Если (ActorsValidForPossession.Num() == 1)
91   Записывает в SelectedLabel значение FText::Format(LOCTEXT("AddSpecificActor", "Add '{0}'"), FText::FromString(ActorsValidForPossession[0]->GetActorLabel()))
92   Записывает в ActorIcon значение FSlateIconFinder::FindIconForClass(ActorsValidForPossession[0]->GetClass())
94 Иначе
94   Если (ActorsValidForPossession.Num() > 1)
96     Записывает в SelectedLabel значение FText::Format(LOCTEXT("AddCurrentActorSelection", "Add Current Selection ({0} actors)"), FText::AsNumber(ActorsValidForPossession.Num()))
99 Если (!SelectedLabel.IsEmpty())
102   Вызывает MenuBuilder.AddMenuEntry(SelectedLabel, FText(), ActorIcon, FExecuteAction::CreateLambda([this, ActorsValidForPossession]{ FSlateApplication::Get().DismissAllMenus(); AddActorsToSequencer(ActorsValidForPossession.GetData(), ActorsValidForPossession.Num()); }))
109 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("EmptyBinding", "New Empty Binding"), LOCTEXT("EmptyBindingTooltip", "Add a new empty binding to Sequencer which can be connected to an object or actor afterwards in the Binding Properties"), FSlateIcon(), // TODO: empty icon? FExecuteAction::CreateLambda([this] { FSlateApplication::Get().DismissAllMenus(); Sequencer.Pin()->AddEmptyBinding(); }))
117 Вызывает MenuBuilder.BeginSection("ChooseActorSection", LOCTEXT("ChooseActor", "Choose Actor:"))
120 Объявляет — FSceneOutlinerInitializationOptions InitOptions;
123 Записывает в InitOptions.bShowHeaderRow значение false
124 Записывает в InitOptions.bShowSearchBox значение true
125 Записывает в InitOptions.bShowCreateNewFolder значение false
126 Записывает в InitOptions.bFocusSearchBoxWhenOpened значение true
127 Записывает в InitOptions.bShowTransient значение true
130 Вызывает InitOptions.ColumnMap.Add(FSceneOutlinerBuiltInColumnTypes::Label(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 0))
133 Вызывает InitOptions.Filters->AddFilterPredicate<FActorTreeItem>(FActorTreeItem::FFilterPredicate::CreateLambda(IsActorValidForPossession, ExistingPossessedObjects))
137 Объявляет — FSceneOutlinerModule& SceneOutlinerModule = FModuleManager::LoadModuleChecked<FSceneOutlinerModule>("SceneOutliner");
138 Объявляет — TSharedRef< SWidget > MiniSceneOutliner = SNew(SBox) .MaxDesiredHeight(400.0f) .WidthOverride(300.0f) [ SceneOutlinerModule.CreateActorPicker( InitOptions, FOnActorPicked::CreateLambda([this](AActor* Actor){ // Create a new binding for this actor FSlateApplication::Get().DismissAllMenus(); AddActorsToSequencer(&Actor, 1); }) ) ];
153 Вызывает MenuBuilder.AddWidget(MiniSceneOutliner, FText::GetEmpty(), true)
154 Вызывает MenuBuilder.EndSection()
```

<a id="sym-231048"></a>

## FDaySequenceEditorActorBinding::AddPossessActorMenuExtensions::__anonf1a743f30102

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorActorBinding.cpp, строка 78 · function

```
FDaySequenceEditorActorBinding::AddPossessActorMenuExtensions::__anonf1a743f30102(const AActor* InActor, TSet<UObject*> InPossessedObjectSet)
```

Лямбда AST · строки 78–80

```
77 Захват лямбды — [=]
79 Возвращает !InPossessedObjectSet.Contains((UObject*)InActor)
```

<a id="sym-231049"></a>

## FDaySequenceEditorActorBinding::AddPossessActorMenuExtensions::__anonf1a743f30202

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorActorBinding.cpp, строка 85 · function

```
FDaySequenceEditorActorBinding::AddPossessActorMenuExtensions::__anonf1a743f30202(AActor* In)
```

Лямбда AST · строки 85–85

```
85 Захват лямбды — [&]
85 Возвращает !IsActorValidForPossession(In, ExistingPossessedObjects)
```

<a id="sym-231050"></a>

## FDaySequenceEditorActorBinding::AddPossessActorMenuExtensions::__anonf1a743f30302

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorActorBinding.cpp, строка 102 · function

```
FDaySequenceEditorActorBinding::AddPossessActorMenuExtensions::__anonf1a743f30302
```

Лямбда AST · строки 102–105

```
102 Захват лямбды — [this, ActorsValidForPossession]
103 Вызывает FSlateApplication::Get().DismissAllMenus()
104 Вызывает AddActorsToSequencer(ActorsValidForPossession.GetData(), ActorsValidForPossession.Num())
```

<a id="sym-231051"></a>

## FDaySequenceEditorActorBinding::AddPossessActorMenuExtensions::__anonf1a743f30402

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorActorBinding.cpp, строка 112 · function

```
FDaySequenceEditorActorBinding::AddPossessActorMenuExtensions::__anonf1a743f30402
```

Лямбда AST · строки 112–115

```
112 Захват лямбды — [this]
113 Вызывает FSlateApplication::Get().DismissAllMenus()
114 Вызывает Sequencer.Pin()->AddEmptyBinding()
```

<a id="sym-231052"></a>

## FDaySequenceEditorActorBinding::AddPossessActorMenuExtensions::__anonf1a743f30502

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorActorBinding.cpp, строка 145 · function

```
FDaySequenceEditorActorBinding::AddPossessActorMenuExtensions::__anonf1a743f30502(AActor* Actor)
```

Лямбда AST · строки 145–149

```
145 Захват лямбды — [this]
147 Вызывает FSlateApplication::Get().DismissAllMenus()
148 Вызывает AddActorsToSequencer(&Actor, 1)
```

<a id="sym-231053"></a>

## FDaySequenceEditorActorBinding::AddActorsToSequencer

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorActorBinding.cpp, строка 157 · function

```
void FDaySequenceEditorActorBinding::AddActorsToSequencer(AActor * const * InActors,int32 NumActors)
```

AST · строки 157–170

```
159 Объявляет — TArray<TWeakObjectPtr<AActor>> Actors;
161 Цикл с условием — while (NumActors--)
163   Объявляет — AActor* ThisActor = *InActors;
164   Вызывает Actors.Add(ThisActor)
166   Операция — InActors++
169 Вызывает Sequencer.Pin()->AddActors(Actors)
```

<a id="sym-231054"></a>

## FDaySequenceEditorActorBinding::FDaySequenceEditorActorBinding

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorActorBinding.h, строка 15 · prototype

```
FDaySequenceEditorActorBinding::FDaySequenceEditorActorBinding(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0232.md#sym-231043)

<a id="sym-231055"></a>

## FDaySequenceEditorActorBinding::GetDisplayName

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorActorBinding.h, строка 18 · prototype

```
FText FDaySequenceEditorActorBinding::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0232.md#sym-231044)

Комментарий исходника

```
ISequencerEditorObjectBinding interface
```

<a id="sym-231056"></a>

## FDaySequenceEditorActorBinding::BuildSequencerAddMenu

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorActorBinding.h, строка 19 · prototype

```
void FDaySequenceEditorActorBinding::BuildSequencerAddMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0232.md#sym-231045)

<a id="sym-231057"></a>

## FDaySequenceEditorActorBinding::SupportsSequence

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorActorBinding.h, строка 20 · prototype

```
bool FDaySequenceEditorActorBinding::SupportsSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0232.md#sym-231046)

<a id="sym-231058"></a>

## FDaySequenceEditorActorBinding::AddPossessActorMenuExtensions

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorActorBinding.h, строка 25 · prototype

```
void FDaySequenceEditorActorBinding::AddPossessActorMenuExtensions(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0232.md#sym-231047)

Комментарий исходника

```
Menu extension callback for the add menu
```

<a id="sym-231059"></a>

## FDaySequenceEditorActorBinding::AddActorsToSequencer

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorActorBinding.h, строка 28 · prototype

```
void FDaySequenceEditorActorBinding::AddActorsToSequencer(AActor * const * InActors,int32 NumActors)
```

[Разбор связанной реализации](symbols-0232.md#sym-231053)

Комментарий исходника

```
Add the specified actors to the sequencer
```

<a id="sym-231060"></a>

## FDaySequenceEditorActorSpawner::CreateObjectSpawner

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorActorSpawner.cpp, строка 28 · function

```
TSharedRef<IMovieSceneObjectSpawner> FDaySequenceEditorActorSpawner::CreateObjectSpawner()
```

Возвращает результат MakeShareable с аргументами new FDaySequenceEditorActorSpawner. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает MakeShareable(new FDaySequenceEditorActorSpawner)
```

<a id="sym-231061"></a>

## DaySequenceEditorActorSpawnerLocals::PlaceActorInFrontOfCamera

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorActorSpawner.cpp, строка 37 · function

```
void DaySequenceEditorActorSpawnerLocals::PlaceActorInFrontOfCamera(AActor * ActorCDO)
```

AST · строки 37–66

```
40 Если ((GCurrentLevelEditingViewportClient != nullptr) && GCurrentLevelEditingViewportClient->IsPerspective())
43   Объявляет — const bool bIsViewportShowingPIEWorld = GCurrentLevelEditingViewportClient->GetWorld()->GetOutermost()->HasAnyPackageFlags(PKG_PlayInEditor);
44   Если (!bIsViewportShowingPIEWorld)
48     Объявляет — const float DistanceFromCamera = 50.0f;
52     Объявляет — const FVector& CameraLocation = GCurrentLevelEditingViewportClient->GetViewLocation();
53     Объявляет — FRotator CameraRotation = GCurrentLevelEditingViewportClient->GetViewRotation();
54     Объявляет — const FVector CameraDirection = CameraRotation.Vector();
56     Объявляет — FVector NewLocation = CameraLocation + CameraDirection * (DistanceFromCamera + GetDefault<ULevelEditorViewportSettings>()->BackgroundDropDistance);
57     Вызывает FSnappingUtils::SnapPointToGrid(NewLocation, FVector::ZeroVector)
59     Записывает в CameraRotation.Roll значение 0.f
60     Записывает в CameraRotation.Pitch значение 0.f
62     Вызывает ActorCDO->SetActorRelativeLocation(NewLocation)
63     Вызывает ActorCDO->SetActorRelativeRotation(CameraRotation)
```

<a id="sym-231062"></a>

## FDaySequenceEditorActorSpawner::CreateNewSpawnableType

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorActorSpawner.cpp, строка 69 · function

```
TValueOrError<FNewSpawnable,FText> FDaySequenceEditorActorSpawner::CreateNewSpawnableType(UObject & SourceObject,UMovieScene & OwnerMovieScene,UActorFactory * ActorFactory)
```

AST · строки 69–196

```
71 Объявляет — FNewSpawnable NewSpawnable(nullptr, FName::NameToDisplayString(SourceObject.GetName(), false));
73 Объявляет — const FName TemplateName = MakeUniqueObjectName(&OwnerMovieScene, UObject::StaticClass(), SourceObject.GetFName());
75 Объявляет — FText ErrorText;
78 Если (AActor* Actor = Cast<AActor>(&SourceObject))
82   Объявляет — const bool bWasTransactional = Actor->HasAnyFlags(RF_Transactional);
83   Если (!bWasTransactional)
85     Вызывает Actor->SetFlags(RF_Transactional)
88   Объявляет — AActor* SpawnedActor = Cast<AActor>(StaticDuplicateObject(Actor, &OwnerMovieScene, TemplateName, RF_AllFlags));
89   Записывает в SpawnedActor->bIsEditorPreviewActor значение false
90   Записывает в NewSpawnable.ObjectTemplate значение SpawnedActor
91   Записывает в NewSpawnable.Name значение Actor->GetActorLabel()
93   Если (!bWasTransactional)
95     Вызывает Actor->ClearFlags(RF_Transactional)
100 Иначе
100   Если (UBlueprint* SourceBlueprint = Cast<UBlueprint>(&SourceObject))
102     Если (!OwnerMovieScene.GetClass()->IsChildOf(SourceBlueprint->GeneratedClass->ClassWithin))
104       Записывает в ErrorText значение FText::Format(LOCTEXT("ClassWithin", "Unable to add spawnable for class of type '{0}' since it has a required outer class '{1}'."), FText::FromString(SourceObject.GetName()), FText::FromString(SourceBlueprint->GeneratedClass->ClassWithin->GetName()))
105       Возвращает MakeError(ErrorText)
108     Записывает в NewSpawnable.ObjectTemplate значение NewObject<UObject>(&OwnerMovieScene, SourceBlueprint->GeneratedClass, TemplateName, RF_Transactional)
111   Иначе
111     Если (UBlueprintGeneratedClass* SourceBlueprintGeneratedClass = Cast<UBlueprintGeneratedClass>(&SourceObject))
113       Если (UBlueprint* BlueprintGeneratedBy = Cast<UBlueprint>(SourceBlueprintGeneratedClass->ClassGeneratedBy))
115         Если (!OwnerMovieScene.GetClass()->IsChildOf(BlueprintGeneratedBy->GeneratedClass->ClassWithin))
117           Записывает в ErrorText значение FText::Format(LOCTEXT("ClassWithin", "Unable to add spawnable for class of type '{0}' since it has a required outer class '{1}'."), FText::FromString(SourceObject.GetName()), FText::FromString(BlueprintGeneratedBy->GeneratedClass->ClassWithin->GetName()))
118           Возвращает MakeError(ErrorText)
121         Записывает в NewSpawnable.ObjectTemplate значение NewObject<UObject>(&OwnerMovieScene, BlueprintGeneratedBy->GeneratedClass, TemplateName, RF_Transactional)
126     Иначе
128       Объявляет — UActorFactory* FactoryToUse = ActorFactory ? ActorFactory : FActorFactoryAssetProxy::GetFactoryForAssetObject(&SourceObject);
129       Если (!FactoryToUse)
131         Записывает в ErrorText значение FText::Format(LOCTEXT("CouldNotFindFactory", "Unable to create spawnable from asset '{0}' - no valid factory could be found."), FText::FromString(SourceObject.GetName()))
134       Если (FactoryToUse)
136         Если (!FactoryToUse->CanCreateActorFrom(FAssetData(&SourceObject), ErrorText))
138           Если (!ErrorText.IsEmpty())
140             Записывает в ErrorText значение FText::Format(LOCTEXT("CannotCreateActorFromAsset_Ex", "Unable to create spawnable from  asset '{0}'. {1}."), FText::FromString(SourceObject.GetName()), ErrorText)
142           Иначе
144             Записывает в ErrorText значение FText::Format(LOCTEXT("CannotCreateActorFromAsset", "Unable to create spawnable from  asset '{0}'."), FText::FromString(SourceObject.GetName()))
148         Объявляет — UWorld* World = GCurrentLevelEditingViewportClient ? GCurrentLevelEditingViewportClient->GetWorld() : nullptr;
149         Если (World)
151           Объявляет — const FName ActorName = MakeUniqueObjectName(World->PersistentLevel, FactoryToUse->NewActorClass->StaticClass(), TemplateName);
153           Объявляет — FActorSpawnParameters SpawnParams;
154           Записывает в SpawnParams.ObjectFlags значение RF_Transient | RF_Transactional
155           Записывает в SpawnParams.Name значение ActorName
157           Объявляет — AActor* Instance = FactoryToUse->CreateActor(&SourceObject, World->PersistentLevel, FTransform(), SpawnParams);
158           Если (Instance)
160             Записывает в Instance->bIsEditorPreviewActor значение false
161             Записывает в NewSpawnable.ObjectTemplate значение StaticDuplicateObject(Instance, &OwnerMovieScene, TemplateName, RF_AllFlags & ~RF_Transient)
163             Объявляет — const bool bNetForce = false;
164             Объявляет — const bool bShouldModifyLevel = false;
165             Вызывает World->DestroyActor(Instance, bNetForce, bShouldModifyLevel)
171 Если (!NewSpawnable.ObjectTemplate || !NewSpawnable.ObjectTemplate->IsA<AActor>())
173   Если (UClass* InClass = Cast<UClass>(&SourceObject))
175     Если (!InClass->IsChildOf(AActor::StaticClass()))
177       Записывает в ErrorText значение FText::Format(LOCTEXT("NotAnActorClass", "Unable to add spawnable for class of type '{0}' since it is not a valid actor class."), FText::FromString(InClass->GetName()))
178       Возвращает MakeError(ErrorText)
181     Записывает в NewSpawnable.ObjectTemplate значение NewObject<UObject>(&OwnerMovieScene, InClass, TemplateName, RF_Transactional)
184   Если (!NewSpawnable.ObjectTemplate || !NewSpawnable.ObjectTemplate->IsA<AActor>())
186     Если (ErrorText.IsEmpty())
188       Записывает в ErrorText значение FText::Format(LOCTEXT("UnknownClassError", "Unable to create a new spawnable object from {0}."), FText::FromString(SourceObject.GetName()))
191     Возвращает MakeError(ErrorText)
195 Возвращает MakeValue(NewSpawnable)
```

<a id="sym-231063"></a>

## FDaySequenceEditorActorSpawner::CanSetupDefaultsForSpawnable

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorActorSpawner.cpp, строка 198 · function

```
bool FDaySequenceEditorActorSpawner::CanSetupDefaultsForSpawnable(UObject * SpawnedObject) const
```

AST · строки 198–206

```
200 Если (SpawnedObject == nullptr)
202   Возвращает true
205 Возвращает FDaySequenceActorSpawner::CanSetupDefaultsForSpawnable(SpawnedObject)
```

<a id="sym-231064"></a>

## FDaySequenceEditorActorSpawner::SetupDefaultsForSpawnable

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorActorSpawner.cpp, строка 208 · function

```
void FDaySequenceEditorActorSpawner::SetupDefaultsForSpawnable(UObject * SpawnedObject,const FGuid & Guid,const TOptional<FTransformData> & TransformData,TSharedRef<ISequencer> Sequencer,USequencerSettings * Settings)
```

AST · строки 208–298

```
210 Объявляет — TOptional<FTransformData> DefaultTransform = TransformData;
212 Объявляет — AActor* SpawnedActor = Cast<AActor>(SpawnedObject);
213 Если (SpawnedActor)
216   Если (Settings->GetSpawnPosition() == SSP_PlaceInFrontOfCamera)
218     Вызывает DaySequenceEditorActorSpawnerLocals::PlaceActorInFrontOfCamera(SpawnedActor)
220   Вызывает DefaultTransform.Reset()
221   Вызывает DefaultTransform.Emplace()
222   Записывает в DefaultTransform->Translation значение SpawnedActor->GetActorLocation()
223   Записывает в DefaultTransform->Rotation значение SpawnedActor->GetActorRotation()
224   Записывает в DefaultTransform->Scale значение FVector(1.0f, 1.0f, 1.0f)
226   Вызывает Sequencer->OnActorAddedToSequencer().Broadcast(SpawnedActor, Guid)
228   Объявляет — const bool bNotifySelectionChanged = true;
229   Объявляет — const bool bDeselectBSP = true;
230   Объявляет — const bool bWarnAboutTooManyActors = false;
231   Объявляет — const bool bSelectEvenIfHidden = false;
233   Вызывает GEditor->SelectNone(bNotifySelectionChanged, bDeselectBSP, bWarnAboutTooManyActors)
234   Вызывает GEditor->SelectActor(SpawnedActor, true, bNotifySelectionChanged, bSelectEvenIfHidden)
237 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
238 Объявляет — UMovieScene* OwnerMovieScene = Sequence->GetMovieScene();
241 Объявляет — UMovieSceneSpawnTrack* SpawnTrack = Cast<UMovieSceneSpawnTrack>(OwnerMovieScene->FindTrack(UMovieSceneSpawnTrack::StaticClass(), Guid, NAME_None));
242 Если (!SpawnTrack)
244   Записывает в SpawnTrack значение Cast<UMovieSceneSpawnTrack>(OwnerMovieScene->AddTrack(UMovieSceneSpawnTrack::StaticClass(), Guid))
247 Если (SpawnTrack)
249   Объявляет — UMovieSceneBoolSection* SpawnSection = Cast<UMovieSceneBoolSection>(SpawnTrack->CreateNewSection());
250   Вызывает SpawnSection->GetChannel().SetDefault(true)
251   Если (Sequencer->GetInfiniteKeyAreas())
253     Вызывает SpawnSection->SetRange(TRange<FFrameNumber>::All())
255   Вызывает SpawnTrack->AddSection(*SpawnSection)
256   Вызывает SpawnTrack->SetObjectId(Guid)
260 Если (DefaultTransform.IsSet())
262   Объявляет — UMovieScene3DTransformTrack* TransformTrack = Cast<UMovieScene3DTransformTrack>(OwnerMovieScene->FindTrack(UMovieScene3DTransformTrack::StaticClass(), Guid, "Transform"));
263   Если (!TransformTrack)
265     Записывает в TransformTrack значение Cast<UMovieScene3DTransformTrack>(OwnerMovieScene->AddTrack(UMovieScene3DTransformTrack::StaticClass(), Guid))
268   Если (TransformTrack && TransformTrack->GetAllSections().Num() == 0)
270     Объявляет — UMovieScene3DTransformSection* TransformSection = Cast<UMovieScene3DTransformSection>(TransformTrack->CreateNewSection());
271     Вызывает TransformTrack->AddSection(*TransformSection)
273     Объявляет — FVector Location = DefaultTransform->Translation;
274     Объявляет — FVector Rotation = DefaultTransform->Rotation.Euler();
275     Объявляет — FVector Scale = DefaultTransform->Scale;
278     Если (Sequencer->GetInfiniteKeyAreas())
280       Вызывает TransformSection->SetRange(TRange<FFrameNumber>::All())
284     Объявляет — TArrayView<FMovieSceneDoubleChannel*> DoubleChannels = TransformSection->GetChannelProxy().GetChannels<FMovieSceneDoubleChannel>();
285     Вызывает DoubleChannels[0]->SetDefault(Location.X)
286     Вызывает DoubleChannels[1]->SetDefault(Location.Y)
287     Вызывает DoubleChannels[2]->SetDefault(Location.Z)
289     Вызывает DoubleChannels[3]->SetDefault(Rotation.X)
290     Вызывает DoubleChannels[4]->SetDefault(Rotation.Y)
291     Вызывает DoubleChannels[5]->SetDefault(Rotation.Z)
293     Вызывает DoubleChannels[6]->SetDefault(Scale.X)
294     Вызывает DoubleChannels[7]->SetDefault(Scale.Y)
295     Вызывает DoubleChannels[8]->SetDefault(Scale.Z)
```

<a id="sym-231065"></a>

## FDaySequenceEditorActorSpawner::CreateObjectSpawner

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorActorSpawner.h, строка 12 · prototype

```
TSharedRef<IMovieSceneObjectSpawner> FDaySequenceEditorActorSpawner::CreateObjectSpawner()
```

[Разбор связанной реализации](symbols-0232.md#sym-231060)

<a id="sym-231066"></a>

## FDaySequenceEditorActorSpawner::IsEditor

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorActorSpawner.h, строка 15 · function

```
bool FDaySequenceEditorActorSpawner::IsEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 15–15

```
15 Возвращает true
```

<a id="sym-231067"></a>

## FDaySequenceEditorActorSpawner::CreateNewSpawnableType

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorActorSpawner.h, строка 17 · prototype

```
TValueOrError<FNewSpawnable,FText> FDaySequenceEditorActorSpawner::CreateNewSpawnableType(UObject & SourceObject,UMovieScene & OwnerMovieScene,UActorFactory * ActorFactory=nullptr)
```

[Разбор связанной реализации](symbols-0232.md#sym-231062)

<a id="sym-231068"></a>

## FDaySequenceEditorActorSpawner::SetupDefaultsForSpawnable

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorActorSpawner.h, строка 18 · prototype

```
void FDaySequenceEditorActorSpawner::SetupDefaultsForSpawnable(UObject * SpawnedObject,const FGuid & Guid,const TOptional<FTransformData> & TransformData,TSharedRef<ISequencer> Sequencer,USequencerSettings * Settings)
```

[Разбор связанной реализации](symbols-0232.md#sym-231064)

<a id="sym-231069"></a>

## FDaySequenceEditorActorSpawner::CanSetupDefaultsForSpawnable

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorActorSpawner.h, строка 19 · prototype

```
bool FDaySequenceEditorActorSpawner::CanSetupDefaultsForSpawnable(UObject * SpawnedObject) const
```

[Разбор связанной реализации](symbols-0232.md#sym-231063)

<a id="sym-231070"></a>

## FDaySequenceEditorCommands::RegisterCommands

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorCommands.cpp, строка 7 · function

```
void FDaySequenceEditorCommands::RegisterCommands()
```

AST · строки 7–28

```
9 Вызывает UI_COMMAND(OverrideInitialTimeOfDay, "Override Initial Time of Day", "Use the current preview time as the initial time of day in PIE", EUserInterfaceActionType::ToggleButton, FInputChord())
10 Вызывает UI_COMMAND(OverrideRunDayCycle, "Freeze Time in PIE", "Pauses the day cycle when starting PIE", EUserInterfaceActionType::ToggleButton, FInputChord())
12 Вызывает UI_COMMAND(SelectDaySequenceActor, "Select Day Sequence Actor", "Selects the Day Sequence Actor", EUserInterfaceActionType::Button, FInputChord())
13 Вызывает UI_COMMAND(RefreshDaySequenceActor, "Refresh Day Sequence Actor", "Refreshes the Main Sequence in the Day Sequence Actor", EUserInterfaceActionType::Button, FInputChord())
14 Вызывает UI_COMMAND(OpenDaySequenceActor, "Open Day Sequence Actor", "Opens the Day Sequence Actor blueprint", EUserInterfaceActionType::Button, FInputChord())
15 Вызывает UI_COMMAND(OpenRootSequence, "Open Root Sequence", "Opens the root sequence on the Day Sequence Actor", EUserInterfaceActionType::Button, FInputChord())
17 Вызывает UI_COMMAND(SnapSectionsToTimelineUsingSourceTimecode, "Snap Sections to Timeline using Source Timecode", "Snap selected sections to the position in the timeline matching their source timecode", EUserInterfaceActionType::Button, FInputChord())
18 Вызывает UI_COMMAND(SyncSectionsUsingSourceTimecode, "Sync Sections using Source Timecode", "Synchronize sections to the first selected section using source timecode", EUserInterfaceActionType::Button, FInputChord())
20 Вызывает UI_COMMAND(BakeTransform, "Bake Transform", "Bake transform in world space, removing any existing transform and attach tracks", EUserInterfaceActionType::Button, FInputChord())
21 Вызывает UI_COMMAND(FixActorReferences, "Fix Actor References", "Try to automatically fix up broken actor bindings", EUserInterfaceActionType::Button, FInputChord())
23 Вызывает UI_COMMAND(AddActorsToBinding, "Add Selected", "Add selected actors to this track", EUserInterfaceActionType::Button, FInputChord())
24 Вызывает UI_COMMAND(RemoveActorsFromBinding, "Remove Selected", "Remove selected actors from this track", EUserInterfaceActionType::Button, FInputChord())
25 Вызывает UI_COMMAND(ReplaceBindingWithActors, "Replace with Selected", "Replace the object binding with selected actors", EUserInterfaceActionType::Button, FInputChord())
26 Вызывает UI_COMMAND(RemoveAllBindings, "Remove All", "Remove all bound actors from this track", EUserInterfaceActionType::Button, FInputChord())
27 Вызывает UI_COMMAND(RemoveInvalidBindings, "Remove Missing", "Remove missing objects bound to this track", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-231071"></a>

## FDaySequenceEditorCommands::FDaySequenceEditorCommands

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorCommands.h, строка 12 · function

```
FDaySequenceEditorCommands::FDaySequenceEditorCommands()
```

AST · строки 12–15

```
13 Инициализирует — : TCommands<FDaySequenceEditorCommands>(TEXT("DaySequence"), NSLOCTEXT("Contexts", "DaySequence", "DaySequence Plugin"), NAME_None, FDaySequenceEditorStyle::GetStyleSetName())
14 Пустое тело функции.
```

<a id="sym-231072"></a>

## FDaySequenceEditorCommands::RegisterCommands

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorCommands.h, строка 18 · prototype

```
void FDaySequenceEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0232.md#sym-231070)

Комментарий исходника

```
TCommands<> interface
```

<a id="sym-231073"></a>

## FDaySequenceEditorModule::StartupModule

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 71 · prototype

```
void FDaySequenceEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0232.md#sym-231110)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-231074"></a>

## FDaySequenceEditorModule::ShutdownModule

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 72 · prototype

```
void FDaySequenceEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0232.md#sym-231122)

<a id="sym-231075"></a>

## FDaySequenceEditorModule::AddReferencedObjects

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 75 · prototype

```
void FDaySequenceEditorModule::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0232.md#sym-231123)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-231076"></a>

## FDaySequenceEditorModule::GetReferencerName

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 76 · prototype

```
FString FDaySequenceEditorModule::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0232.md#sym-231124)

<a id="sym-231077"></a>

## FDaySequenceEditorModule::OnComputePlaybackContext

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 79 · prototype

```
FAllowPlaybackContext & FDaySequenceEditorModule::OnComputePlaybackContext()
```

[Разбор связанной реализации](symbols-0232.md#sym-231125)

Комментарий исходника

```
IDaySequenceEditorModule interface
```

<a id="sym-231078"></a>

## FDaySequenceEditorModule::GetDaySequenceActorPreview

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 80 · prototype

```
FDaySequenceActorPreview & FDaySequenceEditorModule::GetDaySequenceActorPreview()
```

[Разбор связанной реализации](symbols-0232.md#sym-231126)

<a id="sym-231079"></a>

## FDaySequenceEditorModule::OnPreSelectDaySequenceActor

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 81 · prototype

```
FPreSelectDaySequenceActor & FDaySequenceEditorModule::OnPreSelectDaySequenceActor()
```

[Разбор связанной реализации](symbols-0232.md#sym-231127)

<a id="sym-231080"></a>

## FDaySequenceEditorModule::OnPostSelectDaySequenceActor

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 82 · prototype

```
FPostSelectDaySequenceActor & FDaySequenceEditorModule::OnPostSelectDaySequenceActor()
```

[Разбор связанной реализации](symbols-0232.md#sym-231128)

<a id="sym-231081"></a>

## FDaySequenceEditorModule::IsDaySequenceActorPreviewEnabled

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 84 · prototype

```
bool FDaySequenceEditorModule::IsDaySequenceActorPreviewEnabled() const
```

[Разбор связанной реализации](symbols-0232.md#sym-231129)

<a id="sym-231082"></a>

## FDaySequenceEditorModule::OnOpenRootSequence

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 85 · prototype

```
void FDaySequenceEditorModule::OnOpenRootSequence()
```

[Разбор связанной реализации](symbols-0232.md#sym-231130)

<a id="sym-231083"></a>

## FDaySequenceEditorModule::CanOpenRootSequence

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 86 · prototype

```
bool FDaySequenceEditorModule::CanOpenRootSequence() const
```

[Разбор связанной реализации](symbols-0232.md#sym-231132)

<a id="sym-231084"></a>

## FDaySequenceEditorModule::OnSelectDaySequenceActor

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 87 · prototype

```
void FDaySequenceEditorModule::OnSelectDaySequenceActor()
```

[Разбор связанной реализации](symbols-0232.md#sym-231133)

<a id="sym-231085"></a>

## FDaySequenceEditorModule::CanSelectDaySequenceActor

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 88 · prototype

```
bool FDaySequenceEditorModule::CanSelectDaySequenceActor() const
```

[Разбор связанной реализации](symbols-0232.md#sym-231134)

<a id="sym-231086"></a>

## FDaySequenceEditorModule::OnRefreshDaySequenceActor

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 89 · prototype

```
void FDaySequenceEditorModule::OnRefreshDaySequenceActor()
```

[Разбор связанной реализации](symbols-0232.md#sym-231135)

<a id="sym-231087"></a>

## FDaySequenceEditorModule::CanRefreshDaySequenceActor

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 90 · prototype

```
bool FDaySequenceEditorModule::CanRefreshDaySequenceActor() const
```

[Разбор связанной реализации](symbols-0232.md#sym-231136)

<a id="sym-231088"></a>

## FDaySequenceEditorModule::OnOpenDaySequenceActor

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 91 · prototype

```
void FDaySequenceEditorModule::OnOpenDaySequenceActor() const
```

[Разбор связанной реализации](symbols-0232.md#sym-231137)

<a id="sym-231089"></a>

## FDaySequenceEditorModule::CanOpenDaySequenceActor

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 92 · prototype

```
bool FDaySequenceEditorModule::CanOpenDaySequenceActor() const
```

[Разбор связанной реализации](symbols-0232.md#sym-231138)

<a id="sym-231090"></a>

## FDaySequenceEditorModule::OnCreateActorBinding

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 93 · prototype

```
TSharedRef<ISequencerEditorObjectBinding> FDaySequenceEditorModule::OnCreateActorBinding(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0232.md#sym-231160)

<a id="sym-231091"></a>

## FDaySequenceEditorModule::OnCreateSpecializedBinding

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 94 · prototype

```
TSharedRef<ISequencerEditorObjectBinding> FDaySequenceEditorModule::OnCreateSpecializedBinding(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0232.md#sym-231161)

<a id="sym-231092"></a>

## FDaySequenceEditorModule::RegisterPropertySection

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 96 · prototype

```
TSharedPtr<FPropertySection> FDaySequenceEditorModule::RegisterPropertySection(FPropertyEditorModule & PropertyModule,FName ClassName,FName SectionName,FText DisplayName)
```

[Разбор связанной реализации](symbols-0232.md#sym-231139)

<a id="sym-231093"></a>

## FDaySequenceEditorModule::RegisterModulePropertySections

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 97 · prototype

```
void FDaySequenceEditorModule::RegisterModulePropertySections()
```

[Разбор связанной реализации](symbols-0232.md#sym-231154)

<a id="sym-231094"></a>

## FDaySequenceEditorModule::DeregisterModulePropertySections

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 98 · prototype

```
void FDaySequenceEditorModule::DeregisterModulePropertySections()
```

[Разбор связанной реализации](symbols-0232.md#sym-231155)

<a id="sym-231095"></a>

## FDaySequenceEditorModule::RegisterMenus

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 101 · prototype

```
void FDaySequenceEditorModule::RegisterMenus()
```

[Разбор связанной реализации](symbols-0232.md#sym-231140)

<a id="sym-231096"></a>

## FDaySequenceEditorModule::DeregisterMenus

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 102 · prototype

```
void FDaySequenceEditorModule::DeregisterMenus()
```

[Разбор связанной реализации](symbols-0232.md#sym-231144)

<a id="sym-231097"></a>

## FDaySequenceEditorModule::RegisterEditorObjectBindings

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 104 · prototype

```
void FDaySequenceEditorModule::RegisterEditorObjectBindings()
```

[Разбор связанной реализации](symbols-0232.md#sym-231156)

<a id="sym-231098"></a>

## FDaySequenceEditorModule::DeregisterEditorObjectBindings

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 105 · prototype

```
void FDaySequenceEditorModule::DeregisterEditorObjectBindings()
```

[Разбор связанной реализации](symbols-0232.md#sym-231157)

<a id="sym-231099"></a>

## FDaySequenceEditorModule::RegisterEditorActorSpawner

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 107 · prototype

```
void FDaySequenceEditorModule::RegisterEditorActorSpawner()
```

[Разбор связанной реализации](symbols-0232.md#sym-231158)

<a id="sym-231100"></a>

## FDaySequenceEditorModule::DeregisterEditorActorSpawner

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 108 · prototype

```
void FDaySequenceEditorModule::DeregisterEditorActorSpawner()
```

[Разбор связанной реализации](symbols-0232.md#sym-231159)

<a id="sym-231101"></a>

## FDaySequenceEditorModule::RegisterSequenceEditor

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 110 · prototype

```
void FDaySequenceEditorModule::RegisterSequenceEditor()
```

[Разбор связанной реализации](symbols-0232.md#sym-231162)

<a id="sym-231102"></a>

## FDaySequenceEditorModule::DeregisterSequenceEditor

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 111 · prototype

```
void FDaySequenceEditorModule::DeregisterSequenceEditor()
```

[Разбор связанной реализации](symbols-0232.md#sym-231163)

<a id="sym-231103"></a>

## FDaySequenceEditorModule::RegisterSettings

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 113 · prototype

```
void FDaySequenceEditorModule::RegisterSettings()
```

[Разбор связанной реализации](symbols-0232.md#sym-231164)

<a id="sym-231104"></a>

## FDaySequenceEditorModule::DeregisterSettings

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 114 · prototype

```
void FDaySequenceEditorModule::DeregisterSettings()
```

[Разбор связанной реализации](symbols-0232.md#sym-231165)

<a id="sym-231105"></a>

## FDaySequenceEditorModule::CreateDaySequenceViewportMenu

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 116 · prototype

```
void FDaySequenceEditorModule::CreateDaySequenceViewportMenu(UToolMenu * Menu)
```

[Разбор связанной реализации](symbols-0232.md#sym-231145)

<a id="sym-231106"></a>

## FDaySequenceEditorModule::IsMenuVisible

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 119 · prototype

```
bool FDaySequenceEditorModule::IsMenuVisible()
```

[Разбор связанной реализации](symbols-0232.md#sym-231146)

Комментарий исходника

```
Shared widget functions
```

<a id="sym-231107"></a>

## FDaySequenceEditorModule::CreateTimeOfDayWidget

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 120 · prototype

```
TSharedRef<SWidget> FDaySequenceEditorModule::CreateTimeOfDayWidget() const
```

[Разбор связанной реализации](symbols-0232.md#sym-231147)

<a id="sym-231108"></a>

## FDaySequenceEditorModule::CreateDaySequencePreviewWidget

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 122 · prototype

```
TSharedRef<SWidget> FDaySequenceEditorModule::CreateDaySequencePreviewWidget()
```

[Разбор связанной реализации](symbols-0232.md#sym-231148)

<a id="sym-231109"></a>

## FDaySequenceEditorModule::OnEditorCameraMoved

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 124 · prototype

```
void FDaySequenceEditorModule::OnEditorCameraMoved(const FVector & Location,const FRotator & Rotation,ELevelViewportType Type,int32 ViewIndex)
```

[Разбор связанной реализации](symbols-0232.md#sym-231166)

<a id="sym-231110"></a>

## FDaySequenceEditorModule::StartupModule

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 162 · function

```
void FDaySequenceEditorModule::StartupModule()
```

AST · строки 162–296

```
166 Вызывает FDaySequenceEditorStyle::Initialize()
167 Вызывает FDaySequenceEditorCommands::Register()
169 Записывает в OnEditorCameraMovedHandle значение FEditorDelegates::OnEditorCameraMoved.AddRaw(this, &FDaySequenceEditorModule::OnEditorCameraMoved)
171 Записывает в OnBeginPIEHandle значение FEditorDelegates::BeginPIE.AddLambda([](bool bIsSimulating) { UDaySequenceModifierComponent::SetIsSimulating(bIsSimulating); })
176 Записывает в OnEndPIEHandle значение FEditorDelegates::EndPIE.AddLambda([](bool) { UDaySequenceModifierComponent::SetIsSimulating(false); })
181 Записывает в OnSwitchPIEAndSIEHandle значение FEditorDelegates::OnSwitchBeginPIEAndSIE.AddLambda([](bool bIsSimulating) { UDaySequenceModifierComponent::SetIsSimulating(bIsSimulating); })
186 Записывает в OnSubSectionRemovedHandle значение ADaySequenceActor::OnSubSectionRemovedEvent.AddLambda([](const UMovieSceneSubSection* RemovedSubSection) { FDaySequenceEditorToolkit::IterateOpenToolkits([RemovedSubSection](const FDaySequenceEditorToolkit& Toolkit) { if (!Toolkit.IsActorPreview()) { // In rare cases a focused subsection can be removed right as an evaluation is triggered, // breaking assumptions in core Sequencer code that the focused subsequence is always valid. // Any time a subsection is removed we should enforce this assumption. if (const TSharedPtr<ISequencer> ToolkitSequencer = Toolkit.GetSequencer()) { const UMovieSceneSequence* FocusedSequence = ToolkitSequencer->GetFocusedMovieSceneSequence(); const UMovieSceneSequence* RemovedSequence = RemovedSubSection ? RemovedSubSection->GetSequence() : nullptr; if (!FocusedSequence || FocusedSequence == RemovedSequence) { ToolkitSequencer->PopToSequenceInstance(ToolkitSequencer->GetRootTemplateID()); } } // Break out of iteration now that we found a sequence editor return false; } // Continue looking for sequence editor toolkit return true; }); })
215 Записывает в PluginCommands значение MakeShareable(new FUICommandList)
217 Вызывает PluginCommands->MapAction( FDaySequenceEditorCommands::Get().OverrideInitialTimeOfDay, FExecuteAction::CreateLambda([this]() { // Propagate to listeners if bOverrideInitialTimeOfDay is toggled. Preview time is unchanged. if (ADaySequenceActor* PreviewActor = DaySequenceActorPreview.GetPreviewActor().Get()) { PreviewActor->SetOverrideInitialTimeOfDay(!PreviewActor->GetOverrideInitialTimeOfDay()); } }), FCanExecuteAction::CreateLambda([](){ return true; }), FIsActionChecked::CreateLambda([this]() { // Poll for bOverrideInitialTimeOfDay if (const ADaySequenceActor* PreviewActor = DaySequenceActorPreview.GetPreviewActor().Get()) { return PreviewActor->GetOverrideInitialTimeOfDay(); } return false; }))
238 Вызывает PluginCommands->MapAction( FDaySequenceEditorCommands::Get().OverrideRunDayCycle, FExecuteAction::CreateLambda([this]() { // Propagate to listeners if bOverrideRunDayCycle is toggled. if (ADaySequenceActor* PreviewActor = DaySequenceActorPreview.GetPreviewActor().Get()) { PreviewActor->SetOverrideRunDayCycle(!PreviewActor->GetOverrideRunDayCycle()); } }), FCanExecuteAction::CreateLambda([](){ return true; }), FIsActionChecked::CreateLambda([this]() { // Poll for bOverrideRunDayCycle if (const ADaySequenceActor* PreviewActor = DaySequenceActorPreview.GetPreviewActor().Get()) { return PreviewActor->GetOverrideRunDayCycle(); } return false; }))
260 Вызывает PluginCommands->MapAction( FDaySequenceEditorCommands::Get().OpenRootSequence, FExecuteAction::CreateRaw(this, &FDaySequenceEditorModule::OnOpenRootSequence), FCanExecuteAction::CreateRaw(this, &FDaySequenceEditorModule::CanOpenRootSequence))
264 Вызывает PluginCommands->MapAction( FDaySequenceEditorCommands::Get().SelectDaySequenceActor, FExecuteAction::CreateRaw(this, &FDaySequenceEditorModule::OnSelectDaySequenceActor), FCanExecuteAction::CreateRaw(this, &FDaySequenceEditorModule::CanSelectDaySequenceActor))
268 Вызывает PluginCommands->MapAction( FDaySequenceEditorCommands::Get().RefreshDaySequenceActor, FExecuteAction::CreateRaw(this, &FDaySequenceEditorModule::OnRefreshDaySequenceActor), FCanExecuteAction::CreateRaw(this, &FDaySequenceEditorModule::CanRefreshDaySequenceActor))
272 Вызывает PluginCommands->MapAction( FDaySequenceEditorCommands::Get().OpenDaySequenceActor, FExecuteAction::CreateRaw(this, &FDaySequenceEditorModule::OnOpenDaySequenceActor), FCanExecuteAction::CreateRaw(this, &FDaySequenceEditorModule::CanOpenDaySequenceActor))
277 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FDaySequenceEditorModule::RegisterMenus))
279 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>(PropertyEditorModuleName);
280 Вызывает PropertyModule.RegisterCustomClassLayout(DaySequenceActorClassName, FOnGetDetailCustomizationInstance::CreateStatic(&FDaySequenceActorDetails::MakeInstance))
281 Вызывает PropertyModule.RegisterCustomClassLayout(EnvironmentLightingActorClassName, FOnGetDetailCustomizationInstance::CreateStatic(&FEnvironmentLightingActorDetails::MakeInstance))
282 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(DaySequenceConditionSetName, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FDaySequenceConditionSetCustomization::MakeInstance))
283 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(DaySequenceTimeName, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FDaySequenceTimeDetailsCustomization::MakeInstance))
285 Вызывает RegisterModulePropertySections()
287 Вызывает RegisterEditorObjectBindings()
289 Вызывает RegisterEditorActorSpawner()
291 Вызывает RegisterSettings()
293 Вызывает RegisterSequenceEditor()
295 Вызывает DaySequenceActorPreview.Register()
```

<a id="sym-231111"></a>

## FDaySequenceEditorModule::StartupModule::__anon1c92ce050102

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 172 · function

```
FDaySequenceEditorModule::StartupModule::__anon1c92ce050102(bool bIsSimulating)
```

Лямбда AST · строки 172–174

```
171 Захват лямбды — []
173 Вызывает UDaySequenceModifierComponent::SetIsSimulating(bIsSimulating)
```

<a id="sym-231112"></a>

## FDaySequenceEditorModule::StartupModule::__anon1c92ce050202

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 177 · function

```
FDaySequenceEditorModule::StartupModule::__anon1c92ce050202(bool)
```

Лямбда AST · строки 177–179

```
176 Захват лямбды — []
178 Вызывает UDaySequenceModifierComponent::SetIsSimulating(false)
```

<a id="sym-231113"></a>

## FDaySequenceEditorModule::StartupModule::__anon1c92ce050302

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 182 · function

```
FDaySequenceEditorModule::StartupModule::__anon1c92ce050302(bool bIsSimulating)
```

Лямбда AST · строки 182–184

```
181 Захват лямбды — []
183 Вызывает UDaySequenceModifierComponent::SetIsSimulating(bIsSimulating)
```

<a id="sym-231114"></a>

## FDaySequenceEditorModule::StartupModule::__anon1c92ce050402

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 187 · function

```
FDaySequenceEditorModule::StartupModule::__anon1c92ce050402(const UMovieSceneSubSection* RemovedSubSection)
```

Лямбда AST · строки 187–213

```
186 Захват лямбды — []
188 Вызывает FDaySequenceEditorToolkit::IterateOpenToolkits([RemovedSubSection](const FDaySequenceEditorToolkit& Toolkit) { if (!Toolkit.IsActorPreview()) { // In rare cases a focused subsection can be removed right as an evaluation is triggered, // breaking assumptions in core Sequencer code that the focused subsequence is always valid. // Any time a subsection is removed we should enforce this assumption. if (const TSharedPtr<ISequencer> ToolkitSequencer = Toolkit.GetSequencer()) { const UMovieSceneSequence* FocusedSequence = ToolkitSequencer->GetFocusedMovieSceneSequence(); const UMovieSceneSequence* RemovedSequence = RemovedSubSection ? RemovedSubSection->GetSequence() : nullptr; if (!FocusedSequence || FocusedSequence == RemovedSequence) { ToolkitSequencer->PopToSequenceInstance(ToolkitSequencer->GetRootTemplateID()); } } // Break out of iteration now that we found a sequence editor return false; } // Continue looking for sequence editor toolkit return true; })
```

<a id="sym-231115"></a>

## FDaySequenceEditorModule::StartupModule::__anon1c92ce050402::__anon1c92ce050502

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 189 · function

```
FDaySequenceEditorModule::StartupModule::__anon1c92ce050402::__anon1c92ce050502(const FDaySequenceEditorToolkit& Toolkit)
```

Лямбда AST · строки 189–212

```
188 Захват лямбды — [RemovedSubSection]
190 Если (!Toolkit.IsActorPreview())
195   Если (const TSharedPtr<ISequencer> ToolkitSequencer = Toolkit.GetSequencer())
197     Объявляет — const UMovieSceneSequence* FocusedSequence = ToolkitSequencer->GetFocusedMovieSceneSequence();
198     Объявляет — const UMovieSceneSequence* RemovedSequence = RemovedSubSection ? RemovedSubSection->GetSequence() : nullptr;
200     Если (!FocusedSequence || FocusedSequence == RemovedSequence)
202       Вызывает ToolkitSequencer->PopToSequenceInstance(ToolkitSequencer->GetRootTemplateID())
207   Возвращает false
211 Возвращает true
```

<a id="sym-231116"></a>

## FDaySequenceEditorModule::StartupModule::__anon1c92ce050602

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 220 · function

```
FDaySequenceEditorModule::StartupModule::__anon1c92ce050602()
```

Лямбда AST · строки 220–226

```
219 Захват лямбды — [this]
222 Если (ADaySequenceActor* PreviewActor = DaySequenceActorPreview.GetPreviewActor().Get())
224   Вызывает PreviewActor->SetOverrideInitialTimeOfDay(!PreviewActor->GetOverrideInitialTimeOfDay())
```

<a id="sym-231117"></a>

## FDaySequenceEditorModule::StartupModule::__anon1c92ce050702

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 227 · function

```
FDaySequenceEditorModule::StartupModule::__anon1c92ce050702()
```

Лямбда AST · строки 227–227

```
227 Захват лямбды — []
227 Возвращает true
```

<a id="sym-231118"></a>

## FDaySequenceEditorModule::StartupModule::__anon1c92ce050802

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 229 · function

```
FDaySequenceEditorModule::StartupModule::__anon1c92ce050802()
```

Лямбда AST · строки 229–237

```
228 Захват лямбды — [this]
231 Если (const ADaySequenceActor* PreviewActor = DaySequenceActorPreview.GetPreviewActor().Get())
233   Возвращает PreviewActor->GetOverrideInitialTimeOfDay()
236 Возвращает false
```

<a id="sym-231119"></a>

## FDaySequenceEditorModule::StartupModule::__anon1c92ce050902

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 241 · function

```
FDaySequenceEditorModule::StartupModule::__anon1c92ce050902()
```

Лямбда AST · строки 241–247

```
240 Захват лямбды — [this]
243 Если (ADaySequenceActor* PreviewActor = DaySequenceActorPreview.GetPreviewActor().Get())
245   Вызывает PreviewActor->SetOverrideRunDayCycle(!PreviewActor->GetOverrideRunDayCycle())
```

<a id="sym-231120"></a>

## FDaySequenceEditorModule::StartupModule::__anon1c92ce050a02

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 248 · function

```
FDaySequenceEditorModule::StartupModule::__anon1c92ce050a02()
```

Лямбда AST · строки 248–248

```
248 Захват лямбды — []
248 Возвращает true
```

<a id="sym-231121"></a>

## FDaySequenceEditorModule::StartupModule::__anon1c92ce050b02

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 250 · function

```
FDaySequenceEditorModule::StartupModule::__anon1c92ce050b02()
```

Лямбда AST · строки 250–258

```
249 Захват лямбды — [this]
252 Если (const ADaySequenceActor* PreviewActor = DaySequenceActorPreview.GetPreviewActor().Get())
254   Возвращает PreviewActor->GetOverrideRunDayCycle()
257 Возвращает false
```

<a id="sym-231122"></a>

## FDaySequenceEditorModule::ShutdownModule

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 298 · function

```
void FDaySequenceEditorModule::ShutdownModule()
```

AST · строки 298–340

```
300 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
302 Вызывает FEditorDelegates::OnEditorCameraMoved.Remove(OnEditorCameraMovedHandle)
304 Вызывает FEditorDelegates::BeginPIE.Remove(OnBeginPIEHandle)
306 Вызывает FEditorDelegates::EndPIE.Remove(OnEndPIEHandle)
308 Вызывает FEditorDelegates::OnSwitchBeginPIEAndSIE.Remove(OnSwitchPIEAndSIEHandle)
310 Вызывает ADaySequenceActor::OnSubSectionRemovedEvent.Remove(OnSubSectionRemovedHandle)
312 Если (FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>(PropertyEditorModuleName))
314   Вызывает PropertyModule->UnregisterCustomClassLayout(DaySequenceActorClassName)
315   Вызывает PropertyModule->UnregisterCustomClassLayout(EnvironmentLightingActorClassName)
316   Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(DaySequenceConditionSetName)
319 Вызывает DaySequenceActorPreview.Deregister()
321 Вызывает DeregisterSequenceEditor()
323 Вызывает DeregisterSettings()
325 Вызывает DeregisterEditorActorSpawner()
327 Вызывает DeregisterEditorObjectBindings()
329 Вызывает DeregisterModulePropertySections()
331 Вызывает DeregisterMenus()
333 Вызывает UToolMenus::UnRegisterStartupCallback(this)
335 Вызывает UToolMenus::UnregisterOwner(this)
337 Вызывает FDaySequenceEditorStyle::Shutdown()
339 Вызывает FDaySequenceEditorCommands::Unregister()
```

<a id="sym-231123"></a>

## FDaySequenceEditorModule::AddReferencedObjects

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 342 · function

```
void FDaySequenceEditorModule::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 342–348

```
344 Если (Settings)
346   Вызывает Collector.AddReferencedObject(Settings)
```

<a id="sym-231124"></a>

## FDaySequenceEditorModule::GetReferencerName

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 350 · function

```
FString FDaySequenceEditorModule::GetReferencerName() const
```

AST · строки 350–353

```
352 Возвращает "FDaySequenceEditorModule"
```

<a id="sym-231125"></a>

## FDaySequenceEditorModule::OnComputePlaybackContext

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 355 · function

```
FDaySequenceEditorModule::FAllowPlaybackContext & FDaySequenceEditorModule::OnComputePlaybackContext()
```

Границы Ctags · строки 355–358

```
357 Возвращает OnComputePlaybackContextDelegate
```

<a id="sym-231126"></a>

## FDaySequenceEditorModule::GetDaySequenceActorPreview

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 360 · function

```
FDaySequenceActorPreview & FDaySequenceEditorModule::GetDaySequenceActorPreview()
```

Границы Ctags · строки 360–363

```
362 Возвращает DaySequenceActorPreview
```

<a id="sym-231127"></a>

## FDaySequenceEditorModule::OnPreSelectDaySequenceActor

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 365 · function

```
IDaySequenceEditorModule::FPreSelectDaySequenceActor & FDaySequenceEditorModule::OnPreSelectDaySequenceActor()
```

Границы Ctags · строки 365–368

```
367 Возвращает OnPreSelectDaySequenceActorDelegate
```

<a id="sym-231128"></a>

## FDaySequenceEditorModule::OnPostSelectDaySequenceActor

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 370 · function

```
IDaySequenceEditorModule::FPostSelectDaySequenceActor & FDaySequenceEditorModule::OnPostSelectDaySequenceActor()
```

Границы Ctags · строки 370–373

```
372 Возвращает OnPostSelectDaySequenceActorDelegate
```

<a id="sym-231129"></a>

## FDaySequenceEditorModule::IsDaySequenceActorPreviewEnabled

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 375 · function

```
bool FDaySequenceEditorModule::IsDaySequenceActorPreviewEnabled() const
```

Возвращает результат DaySequenceActorPreview.IsPreviewEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 375–378

```
377 Возвращает DaySequenceActorPreview.IsPreviewEnabled()
```

<a id="sym-231130"></a>

## FDaySequenceEditorModule::OnOpenRootSequence

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 380 · function

```
void FDaySequenceEditorModule::OnOpenRootSequence()
```

AST · строки 380–421

```
382 Если (GEditor)
384   Объявляет — const UDaySequenceSubsystem* DaySubsystem = GEditor->GetEditorWorldContext().World()->GetSubsystem<UDaySequenceSubsystem>();
385   Если (ADaySequenceActor* DayActor = DaySubsystem->GetDaySequenceActor())
387     Если (UObject* LoadedObject = DayActor->GetRootSequence())
389       Объявляет — FFrameTime InitialGlobalTime;
394       Если (DaySequenceActorPreview.IsPreviewEnabled())
396         Записывает в InitialGlobalTime значение DaySequenceActorPreview.GetPreviewSequencer().Pin()->GetGlobalTime().Time
397         Вызывает DaySequenceActorPreview.EnablePreview(false)
400       Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(LoadedObject)
403       Вызывает FDaySequenceEditorToolkit::IterateOpenToolkits([InitialGlobalTime](FDaySequenceEditorToolkit& Toolkit) { if (!Toolkit.IsActorPreview()) { // One time propagation of preview actor time for initializing the sequence editor const TSharedPtr<ISequencer> ToolkitSequencer = Toolkit.GetSequencer(); ToolkitSequencer->SetGlobalTime(InitialGlobalTime); // Break out of iteration now that we found a sequence editor return false; } // Continue looking for sequence editor toolkit return true; })
```

<a id="sym-231131"></a>

## FDaySequenceEditorModule::OnOpenRootSequence::__anon1c92ce050c02

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 404 · function

```
FDaySequenceEditorModule::OnOpenRootSequence::__anon1c92ce050c02(FDaySequenceEditorToolkit& Toolkit)
```

Лямбда AST · строки 404–417

```
403 Захват лямбды — [InitialGlobalTime]
405 Если (!Toolkit.IsActorPreview())
408   Объявляет — const TSharedPtr<ISequencer> ToolkitSequencer = Toolkit.GetSequencer();
409   Вызывает ToolkitSequencer->SetGlobalTime(InitialGlobalTime)
412   Возвращает false
416 Возвращает true
```

<a id="sym-231132"></a>

## FDaySequenceEditorModule::CanOpenRootSequence

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 423 · function

```
bool FDaySequenceEditorModule::CanOpenRootSequence() const
```

AST · строки 423–432

```
425 Если (GEditor)
427   Объявляет — const UDaySequenceSubsystem* DaySubsystem = GEditor->GetEditorWorldContext().World()->GetSubsystem<UDaySequenceSubsystem>();
428   Объявляет — const ADaySequenceActor* DayActor = DaySubsystem->GetDaySequenceActor();
429   Возвращает DayActor && DayActor->GetRootSequence()
431 Возвращает false
```

<a id="sym-231133"></a>

## FDaySequenceEditorModule::OnSelectDaySequenceActor

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 434 · function

```
void FDaySequenceEditorModule::OnSelectDaySequenceActor()
```

AST · строки 434–447

```
436 Вызывает OnPreSelectDaySequenceActorDelegate.Broadcast()
438 Если (GEditor)
440   Объявляет — const UDaySequenceSubsystem* DaySubsystem = GEditor->GetEditorWorldContext().World()->GetSubsystem<UDaySequenceSubsystem>();
441   Вызывает GEditor->GetSelectedActors()->Modify()
442   Вызывает GEditor->SelectNone(true, true)
443   Вызывает GEditor->SelectActor(DaySubsystem->GetDaySequenceActor(), true, true)
446 Вызывает OnPostSelectDaySequenceActorDelegate.Broadcast()
```

<a id="sym-231134"></a>

## FDaySequenceEditorModule::CanSelectDaySequenceActor

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 449 · function

```
bool FDaySequenceEditorModule::CanSelectDaySequenceActor() const
```

AST · строки 449–458

```
451 Если (GEditor)
453   Объявляет — const UDaySequenceSubsystem* DaySubsystem = GEditor->GetEditorWorldContext().World()->GetSubsystem<UDaySequenceSubsystem>();
454   Объявляет — const ADaySequenceActor* DayActor = DaySubsystem->GetDaySequenceActor();
455   Возвращает DayActor != nullptr
457 Возвращает false
```

<a id="sym-231135"></a>

## FDaySequenceEditorModule::OnRefreshDaySequenceActor

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 460 · function

```
void FDaySequenceEditorModule::OnRefreshDaySequenceActor()
```

AST · строки 460–467

```
462 Объявляет — const UDaySequenceSubsystem* DaySubsystem = GEditor->GetEditorWorldContext().World()->GetSubsystem<UDaySequenceSubsystem>();
463 Если (ADaySequenceActor* DayActor = DaySubsystem->GetDaySequenceActor())
465   Вызывает DayActor->UpdateRootSequence(ADaySequenceActor::EUpdateRootSequenceMode::Reinitialize)
```

<a id="sym-231136"></a>

## FDaySequenceEditorModule::CanRefreshDaySequenceActor

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 469 · function

```
bool FDaySequenceEditorModule::CanRefreshDaySequenceActor() const
```

AST · строки 469–477

```
471 Если (GEditor)
473   Объявляет — const UDaySequenceSubsystem* DaySubsystem = GEditor->GetEditorWorldContext().World()->GetSubsystem<UDaySequenceSubsystem>();
474   Возвращает DaySubsystem->GetDaySequenceActor() != nullptr
476 Возвращает false
```

<a id="sym-231137"></a>

## FDaySequenceEditorModule::OnOpenDaySequenceActor

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 479 · function

```
void FDaySequenceEditorModule::OnOpenDaySequenceActor() const
```

AST · строки 479–492

```
481 Если (GEditor)
483   Объявляет — const UDaySequenceSubsystem* DaySubsystem = GEditor->GetEditorWorldContext().World()->GetSubsystem<UDaySequenceSubsystem>();
484   Объявляет — const ADaySequenceActor* DayActor = DaySubsystem ? DaySubsystem->GetDaySequenceActor() : nullptr;
485   Объявляет — const UClass* DayClass = DayActor ? DayActor->GetClass() : nullptr;
486   Объявляет — const UBlueprint* DayBlueprint = DayClass ? Cast<UBlueprint>(DayClass->ClassGeneratedBy) : nullptr;
487   Если (DayBlueprint)
489     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(DayBlueprint)
```

<a id="sym-231138"></a>

## FDaySequenceEditorModule::CanOpenDaySequenceActor

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 494 · function

```
bool FDaySequenceEditorModule::CanOpenDaySequenceActor() const
```

AST · строки 494–503

```
496 Если (GEditor)
498   Объявляет — const UDaySequenceSubsystem* DaySubsystem = GEditor->GetEditorWorldContext().World()->GetSubsystem<UDaySequenceSubsystem>();
499   Объявляет — const ADaySequenceActor* DayActor = DaySubsystem->GetDaySequenceActor();
500   Возвращает DayActor && DayActor->GetClass() && Cast<UBlueprint>(DayActor->GetClass()->ClassGeneratedBy)
502 Возвращает false
```

<a id="sym-231139"></a>

## FDaySequenceEditorModule::RegisterPropertySection

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 505 · function

```
TSharedPtr<FPropertySection> FDaySequenceEditorModule::RegisterPropertySection(FPropertyEditorModule & PropertyModule,FName ClassName,FName SectionName,FText DisplayName)
```

AST · строки 505–510

```
507 Объявляет — TSharedRef<FPropertySection> PropertySection = PropertyModule.FindOrCreateSection(ClassName, SectionName, DisplayName);
508 Вызывает RegisteredPropertySections.Add(ClassName, SectionName)
509 Возвращает PropertySection
```

<a id="sym-231140"></a>

## FDaySequenceEditorModule::RegisterMenus

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 512 · function

```
void FDaySequenceEditorModule::RegisterMenus()
```

AST · строки 512–538

```
515 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
518 Объявляет — UToolMenu* ViewportMenu = UToolMenus::Get()->ExtendMenu("DaySequence.ViewportToolBar");
519 Вызывает ViewportMenu->AddDynamicSection("DynamicSection", FNewToolMenuDelegate::CreateLambda([this](UToolMenu* InMenu) { CreateDaySequenceViewportMenu(InMenu); }))
526 Объявляет — UToolMenu* ToolbarMenu = UToolMenus::Get()->ExtendMenu("LevelEditor.ViewportToolBar");
528 Вызывает ToolbarMenu->FindOrAddSection("Left").AddEntry(FToolMenuEntry::InitComboButton( "TimeOfDay", FToolUIActionChoice(FUIAction(FExecuteAction(), FCanExecuteAction(), FGetActionCheckState(), FIsActionButtonVisible::CreateLambda([]() { return IsMenuVisible(); }))), FNewToolMenuChoice(FOnGetContent::CreateRaw(this, &FDaySequenceEditorModule::CreateTimeOfDayWidget)), TAttribute<FText>::CreateLambda([]() { return UE::DaySequence::CVarShowToolbarMenuLabel.GetValueOnAnyThread() ? LOCTEXT("DaySequenceMenuLabel", "Time of Day") : FText::GetEmpty(); }), FText::GetEmpty(), FSlateIcon(FDaySequenceEditorStyle::GetStyleSetName(), "DaySequenceEditor.ViewportToolBar") ))
```

<a id="sym-231141"></a>

## FDaySequenceEditorModule::RegisterMenus::__anon1c92ce050d02

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 520 · function

```
FDaySequenceEditorModule::RegisterMenus::__anon1c92ce050d02(UToolMenu* InMenu)
```

Лямбда AST · строки 520–522

```
519 Захват лямбды — [this]
521 Вызывает CreateDaySequenceViewportMenu(InMenu)
```

<a id="sym-231142"></a>

## FDaySequenceEditorModule::RegisterMenus::__anon1c92ce050e02

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 530 · function

```
FDaySequenceEditorModule::RegisterMenus::__anon1c92ce050e02()
```

Лямбда AST · строки 530–530

```
530 Захват лямбды — []
530 Возвращает IsMenuVisible()
```

<a id="sym-231143"></a>

## FDaySequenceEditorModule::RegisterMenus::__anon1c92ce050f02

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 532 · function

```
FDaySequenceEditorModule::RegisterMenus::__anon1c92ce050f02()
```

Лямбда AST · строки 532–532

```
532 Захват лямбды — []
532 Возвращает UE::DaySequence::CVarShowToolbarMenuLabel.GetValueOnAnyThread() ? LOCTEXT("DaySequenceMenuLabel", "Time of Day") : FText::GetEmpty()
```

<a id="sym-231144"></a>

## FDaySequenceEditorModule::DeregisterMenus

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 540 · function

```
void FDaySequenceEditorModule::DeregisterMenus()
```

AST · строки 540–549

```
542 Если (GEditor)
544   Если (UPanelExtensionSubsystem* PanelExtensionSubsystem = GEditor->GetEditorSubsystem<UPanelExtensionSubsystem>())
546     Вызывает PanelExtensionSubsystem->UnregisterPanelFactory(DaySequenceViewportToolBarExtensionName)
```

<a id="sym-231145"></a>

## FDaySequenceEditorModule::CreateDaySequenceViewportMenu

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 551 · function

```
void FDaySequenceEditorModule::CreateDaySequenceViewportMenu(UToolMenu * Menu)
```

AST · строки 551–569

```
554 Объявляет — FToolMenuSection& Section = Menu->AddSection("DaySequencePreview", LOCTEXT("DaySequencePreviewHeader", "Preview"));
555 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget("DaySequencePreviewTime", CreateDaySequencePreviewWidget(), LOCTEXT("DaySequencePreviewTime","Time")))
558 Объявляет — FToolMenuSection& Section = Menu->AddSection("DaySequencePIESettings", LOCTEXT("DaySequencePIESettingsHeader", "PIE Settings"));
559 Вызывает Section.AddEntry(FToolMenuEntry::InitMenuEntryWithCommandList(FDaySequenceEditorCommands::Get().OverrideInitialTimeOfDay, PluginCommands))
560 Вызывает Section.AddEntry(FToolMenuEntry::InitMenuEntryWithCommandList(FDaySequenceEditorCommands::Get().OverrideRunDayCycle, PluginCommands))
563 Объявляет — FToolMenuSection& Section = Menu->AddSection("DaySequenceActions", LOCTEXT("DaySequenceActionsHeader", "Actions"));
564 Вызывает Section.AddEntry(FToolMenuEntry::InitMenuEntryWithCommandList(FDaySequenceEditorCommands::Get().OpenRootSequence, PluginCommands))
565 Вызывает Section.AddEntry(FToolMenuEntry::InitMenuEntryWithCommandList(FDaySequenceEditorCommands::Get().SelectDaySequenceActor, PluginCommands))
566 Вызывает Section.AddEntry(FToolMenuEntry::InitMenuEntryWithCommandList(FDaySequenceEditorCommands::Get().RefreshDaySequenceActor, PluginCommands))
567 Вызывает Section.AddEntry(FToolMenuEntry::InitMenuEntryWithCommandList(FDaySequenceEditorCommands::Get().OpenDaySequenceActor, PluginCommands))
```

<a id="sym-231146"></a>

## FDaySequenceEditorModule::IsMenuVisible

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 571 · function

```
bool FDaySequenceEditorModule::IsMenuVisible()
```

AST · строки 571–583

```
573 Объявляет — bool Result = false;
574 Если (!UE::GetIsEditorLoadingPackage() && GEditor)
576   Если (const UWorld* World = GEditor->GetEditorWorldContext().World())
578     Объявляет — const UDaySequenceSubsystem* TODSubsystem = World->GetSubsystem<UDaySequenceSubsystem>();
579     Записывает в Result значение TODSubsystem && TODSubsystem->GetDaySequenceActor()
582 Возвращает Result
```

<a id="sym-231147"></a>

## FDaySequenceEditorModule::CreateTimeOfDayWidget

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 585 · function

```
TSharedRef<SWidget> FDaySequenceEditorModule::CreateTimeOfDayWidget() const
```

AST · строки 585–595

```
587 Объявляет — static const FName MenuName("DaySequence.ViewportToolBar");
588 Если (!UToolMenus::Get()->IsMenuRegistered(MenuName))
590   Вызывает UToolMenus::Get()->RegisterMenu(MenuName)
593 Объявляет — const FToolMenuContext MenuContext(PluginCommands, TSharedPtr<FExtender>());
594 Возвращает UToolMenus::Get()->GenerateWidget(MenuName, MenuContext)
```

<a id="sym-231148"></a>

## FDaySequenceEditorModule::CreateDaySequencePreviewWidget

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 597 · function

```
TSharedRef<SWidget> FDaySequenceEditorModule::CreateDaySequencePreviewWidget()
```

AST · строки 597–646

```
599 Возвращает SNew( SBox ) .HAlign( HAlign_Left ) [ SNew( SBox ) .Padding( FMargin(4.0f, 0.0f, 0.0f, 0.0f) ) .WidthOverride( 240.0f ) [ SNew ( SBorder ) .BorderImage(FAppStyle::Get().GetBrush("Menu.WidgetBorder")) .Padding(FMargin(1.0f)) [ SNew(SSpinBox<float>) .Style(&FAppStyle::Get(), "Menu.SpinBox") .Font( FAppStyle::GetFontStyle( TEXT( "MenuItem.Font" ) ) ) .IsEnabled_Lambda([this]() { return IsDaySequenceActorPreviewEnabled(); }) .Delta(0.03125f) // 1/32 .MinValue(0.f) .MaxValue(DaySequenceActorPreview.GetDayLength()) .Value_Lambda([this]() { return DaySequenceActorPreview.GetPreviewTime(); }) .OnValueChanged_Lambda([this](float NewValue) { if (ADaySequenceActor* PreviewActor = DaySequenceActorPreview.GetPreviewActor().Get()) { // Updates PreviewActor's preview time (which will then update DaySequenceActorPreview's preview time) and broadcasts OnOverrideInitialTimeOfDayChanged. PreviewActor->SetOverrideInitialTimeOfDay(PreviewActor->GetOverrideInitialTimeOfDay(), NewValue); } }) .OnBeginSliderMovement_Lambda([this]() { // Disable Slate throttling during slider drag to ensure immediate // Lumen updates while scrubbing the time. FSlateThrottleManager::Get().DisableThrottle(true); }) .OnEndSliderMovement_Lambda([this](float) { FSlateThrottleManager::Get().DisableThrottle(false); }) ] ] ]
```

<a id="sym-231149"></a>

## FDaySequenceEditorModule::CreateDaySequencePreviewWidget::__anon1c92ce051002

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 615 · function

```
FDaySequenceEditorModule::CreateDaySequencePreviewWidget::__anon1c92ce051002()
```

Лямбда AST · строки 615–617

```
614 Захват лямбды — [this]
616 Возвращает IsDaySequenceActorPreviewEnabled()
```

<a id="sym-231150"></a>

## FDaySequenceEditorModule::CreateDaySequencePreviewWidget::__anon1c92ce051102

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 622 · function

```
FDaySequenceEditorModule::CreateDaySequencePreviewWidget::__anon1c92ce051102()
```

Лямбда AST · строки 622–624

```
621 Захват лямбды — [this]
623 Возвращает DaySequenceActorPreview.GetPreviewTime()
```

<a id="sym-231151"></a>

## FDaySequenceEditorModule::CreateDaySequencePreviewWidget::__anon1c92ce051202

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 626 · function

```
FDaySequenceEditorModule::CreateDaySequencePreviewWidget::__anon1c92ce051202(float NewValue)
```

Лямбда AST · строки 626–632

```
625 Захват лямбды — [this]
627 Если (ADaySequenceActor* PreviewActor = DaySequenceActorPreview.GetPreviewActor().Get())
630   Вызывает PreviewActor->SetOverrideInitialTimeOfDay(PreviewActor->GetOverrideInitialTimeOfDay(), NewValue)
```

<a id="sym-231152"></a>

## FDaySequenceEditorModule::CreateDaySequencePreviewWidget::__anon1c92ce051302

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 634 · function

```
FDaySequenceEditorModule::CreateDaySequencePreviewWidget::__anon1c92ce051302()
```

Лямбда AST · строки 634–638

```
633 Захват лямбды — [this]
637 Вызывает FSlateThrottleManager::Get().DisableThrottle(true)
```

<a id="sym-231153"></a>

## FDaySequenceEditorModule::CreateDaySequencePreviewWidget::__anon1c92ce051402

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 640 · function

```
FDaySequenceEditorModule::CreateDaySequencePreviewWidget::__anon1c92ce051402(float)
```

Лямбда AST · строки 640–642

```
639 Захват лямбды — [this]
641 Вызывает FSlateThrottleManager::Get().DisableThrottle(false)
```

<a id="sym-231154"></a>

## FDaySequenceEditorModule::RegisterModulePropertySections

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 648 · function

```
void FDaySequenceEditorModule::RegisterModulePropertySections()
```

AST · строки 648–658

```
650 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(PropertyEditorModuleName);
652 Объявляет — TSharedPtr<FPropertySection> Section = RegisterPropertySection(PropertyModule, "DaySequenceActor", "General", LOCTEXT("General", "General"));
653 Вызывает Section->AddCategory("Sequence")
654 Вызывает Section->AddCategory("Preview")
655 Вызывает Section->AddCategory("RuntimeDayCycle")
656 Вызывает Section->AddCategory("BindingOverrides")
```

<a id="sym-231155"></a>

## FDaySequenceEditorModule::DeregisterModulePropertySections

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 660 · function

```
void FDaySequenceEditorModule::DeregisterModulePropertySections()
```

AST · строки 660–673

```
662 Объявляет — FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>(PropertyEditorModuleName);
663 Если (!PropertyModule)
665   Завершает вызов без значения
668 Цикл — for (TMultiMap<FName, FName>::TIterator PropertySectionIterator = RegisteredPropertySections.CreateIterator(); PropertySectionIterator; ++PropertySectionIterator)
670   Вызывает PropertyModule->RemoveSection(PropertySectionIterator->Key, PropertySectionIterator->Value)
671   Вызывает PropertySectionIterator.RemoveCurrent()
```

<a id="sym-231156"></a>

## FDaySequenceEditorModule::RegisterEditorObjectBindings

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 676 · function

```
void FDaySequenceEditorModule::RegisterEditorObjectBindings()
```

AST · строки 676–682

```
678 Объявляет — ISequencerModule& SequencerModule = FModuleManager::LoadModuleChecked<ISequencerModule>("Sequencer");
679 Записывает в ActorBindingDelegateHandle значение SequencerModule.RegisterEditorObjectBinding(FOnCreateEditorObjectBinding::CreateStatic(&FDaySequenceEditorModule::OnCreateActorBinding))
680 Записывает в SpecializedBindingDelegateHandle значение SequencerModule.RegisterEditorObjectBinding(FOnCreateEditorObjectBinding::CreateStatic(&FDaySequenceEditorModule::OnCreateSpecializedBinding))
```

<a id="sym-231157"></a>

## FDaySequenceEditorModule::DeregisterEditorObjectBindings

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 685 · function

```
void FDaySequenceEditorModule::DeregisterEditorObjectBindings()
```

AST · строки 685–693

```
687 Объявляет — ISequencerModule* SequencerModule = FModuleManager::GetModulePtr<ISequencerModule>("Sequencer");
688 Если (SequencerModule)
690   Вызывает SequencerModule->UnRegisterEditorObjectBinding(ActorBindingDelegateHandle)
691   Вызывает SequencerModule->UnRegisterEditorObjectBinding(SpecializedBindingDelegateHandle)
```

<a id="sym-231158"></a>

## FDaySequenceEditorModule::RegisterEditorActorSpawner

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 695 · function

```
void FDaySequenceEditorModule::RegisterEditorActorSpawner()
```

AST · строки 695–699

```
697 Объявляет — IDaySequenceModule& DaySequenceModule = FModuleManager::LoadModuleChecked<IDaySequenceModule>("DaySequence");
698 Записывает в EditorActorSpawnerDelegateHandle значение DaySequenceModule.RegisterObjectSpawner(FOnCreateMovieSceneObjectSpawner::CreateStatic(&FDaySequenceEditorActorSpawner::CreateObjectSpawner))
```

<a id="sym-231159"></a>

## FDaySequenceEditorModule::DeregisterEditorActorSpawner

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 701 · function

```
void FDaySequenceEditorModule::DeregisterEditorActorSpawner()
```

AST · строки 701–708

```
703 Объявляет — IDaySequenceModule* DaySequenceModule = FModuleManager::GetModulePtr<IDaySequenceModule>("DaySequence");
704 Если (DaySequenceModule)
706   Вызывает DaySequenceModule->UnregisterObjectSpawner(EditorActorSpawnerDelegateHandle)
```

<a id="sym-231160"></a>

## FDaySequenceEditorModule::OnCreateActorBinding

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 711 · function

```
TSharedRef<ISequencerEditorObjectBinding> FDaySequenceEditorModule::OnCreateActorBinding(TSharedRef<ISequencer> InSequencer)
```

AST · строки 711–714

```
713 Возвращает MakeShareable(new FDaySequenceEditorActorBinding(InSequencer))
```

<a id="sym-231161"></a>

## FDaySequenceEditorModule::OnCreateSpecializedBinding

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 716 · function

```
TSharedRef<ISequencerEditorObjectBinding> FDaySequenceEditorModule::OnCreateSpecializedBinding(TSharedRef<ISequencer> InSequencer)
```

AST · строки 716–719

```
718 Возвращает MakeShareable(new FDaySequenceEditorSpecializedBinding(InSequencer))
```

<a id="sym-231162"></a>

## FDaySequenceEditorModule::RegisterSequenceEditor

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 721 · function

```
void FDaySequenceEditorModule::RegisterSequenceEditor()
```

AST · строки 721–727

```
723 Объявляет — ISequencerModule& SequencerModule = FModuleManager::LoadModuleChecked<ISequencerModule>("Sequencer");
724 Записывает в SequenceEditorHandle значение SequencerModule.RegisterSequenceEditor(UDaySequence::StaticClass(), MakeUnique<FMovieSceneSequenceEditor_DaySequence>())
726 Записывает в DaySequenceTrackCreateEditorHandle значение SequencerModule.RegisterTrackEditor( FOnCreateTrackEditor::CreateStatic( &FDaySequenceTrackEditor::CreateTrackEditor ) )
```

<a id="sym-231163"></a>

## FDaySequenceEditorModule::DeregisterSequenceEditor

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 729 · function

```
void FDaySequenceEditorModule::DeregisterSequenceEditor()
```

AST · строки 729–738

```
731 Объявляет — ISequencerModule* SequencerModule = FModuleManager::GetModulePtr<ISequencerModule>("Sequencer");
732 Если (SequencerModule)
734   Вызывает SequencerModule->UnregisterSequenceEditor(SequenceEditorHandle)
736   Вызывает SequencerModule->UnRegisterTrackEditor( DaySequenceTrackCreateEditorHandle )
```

<a id="sym-231164"></a>

## FDaySequenceEditorModule::RegisterSettings

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 741 · function

```
void FDaySequenceEditorModule::RegisterSettings()
```

AST · строки 741–760

```
743 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
745 Если (SettingsModule != nullptr)
747   Вызывает SettingsModule->RegisterSettings("Project", "Plugins", "DaySequenceEditor", LOCTEXT("DaySequenceEditorProjectSettingsName", "Day Sequence Editor"), LOCTEXT("DaySequenceEditorProjectSettingsDescription", "Configure the Day Sequence Editor."), GetMutableDefault<UDaySequenceEditorSettings>() )
753   Записывает в Settings значение USequencerSettingsContainer::GetOrCreate<USequencerSettings>(TEXT("DaySequenceEditor"))
755   Вызывает SettingsModule->RegisterSettings("Editor", "ContentEditors", "DaySequenceEditor", LOCTEXT("DaySequenceEditorSettingsName", "Day Sequence Editor"), LOCTEXT("DaySequenceEditorSettingsDescription", "Configure the look and feel of the Day Sequence Editor."), Settings)
```

<a id="sym-231165"></a>

## FDaySequenceEditorModule::DeregisterSettings

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 763 · function

```
void FDaySequenceEditorModule::DeregisterSettings()
```

AST · строки 763–771

```
765 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
766 Если (SettingsModule != nullptr)
768   Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "DaySequenceEditor")
769   Вызывает SettingsModule->UnregisterSettings("Editor", "ContentEditors", "DaySequenceEditor")
```

<a id="sym-231166"></a>

## FDaySequenceEditorModule::OnEditorCameraMoved

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorModule.cpp, строка 773 · function

```
void FDaySequenceEditorModule::OnEditorCameraMoved(const FVector & Location,const FRotator & Rotation,ELevelViewportType Type,int32 ViewIndex)
```

AST · строки 773–779

```
775 Если (Type == LVT_Perspective)
777   Вызывает UDaySequenceModifierComponent::SetVolumePreviewLocation(Location)
```

<a id="sym-231167"></a>

## UDaySequenceEditorSettings::UDaySequenceEditorSettings

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorSettings.cpp, строка 7 · function

```
UDaySequenceEditorSettings::UDaySequenceEditorSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–12

```
8 Инициализирует — : Super(ObjectInitializer)
10 Записывает в bAutoBindToSimulate значение true
11 Записывает в bAutoBindToPIE значение true
```

<a id="sym-231168"></a>

## UDaySequenceEditorSettings::UDaySequenceEditorSettings

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorSettings.h, строка 63 · prototype

```
UDaySequenceEditorSettings::UDaySequenceEditorSettings(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0232.md#sym-231167)

<a id="sym-231169"></a>

## FDaySequenceEditorSpawnRegister::FDaySequenceEditorSpawnRegister

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorSpawnRegister.cpp, строка 26 · function

```
FDaySequenceEditorSpawnRegister::FDaySequenceEditorSpawnRegister()
```

AST · строки 26–39

```
28 Записывает в bShouldClearSelectionCache значение true
30 Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
31 Записывает в OnActorSelectionChangedHandle значение LevelEditor.OnActorSelectionChanged().AddRaw(this, &FDaySequenceEditorSpawnRegister::HandleActorSelectionChanged)
33 Ветка препроцессора — #if WITH_EDITOR
34   Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddRaw(this, &FDaySequenceEditorSpawnRegister::OnObjectsReplaced)
36   Записывает в OnObjectModifiedHandle значение FCoreUObjectDelegates::OnObjectModified.AddRaw(this, &FDaySequenceEditorSpawnRegister::OnObjectModified)
37   Записывает в OnObjectSavedHandle значение FCoreUObjectDelegates::OnObjectPreSave.AddRaw(this, &FDaySequenceEditorSpawnRegister::OnPreObjectSaved)
```

<a id="sym-231170"></a>

## FDaySequenceEditorSpawnRegister::~FDaySequenceEditorSpawnRegister

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorSpawnRegister.cpp, строка 42 · function

```
FDaySequenceEditorSpawnRegister::~FDaySequenceEditorSpawnRegister()
```

AST · строки 42–61

```
44 Если (FLevelEditorModule* LevelEditor = FModuleManager::GetModulePtr<FLevelEditorModule>("LevelEditor"))
46   Вызывает LevelEditor->OnActorSelectionChanged().Remove(OnActorSelectionChangedHandle)
49 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
50 Если (Sequencer.IsValid())
52   Вызывает Sequencer->OnPreSave().RemoveAll(this)
53   Вызывает Sequencer->OnActivateSequence().RemoveAll(this)
56 Ветка препроцессора — #if WITH_EDITOR
57   Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
58   Вызывает FCoreUObjectDelegates::OnObjectModified.Remove(OnObjectModifiedHandle)
59   Вызывает FCoreUObjectDelegates::OnObjectPreSave.Remove(OnObjectSavedHandle)
```

<a id="sym-231171"></a>

## FDaySequenceEditorSpawnRegister::SpawnObject

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorSpawnRegister.cpp, строка 67 · function

```
UObject * FDaySequenceEditorSpawnRegister::SpawnObject(FMovieSceneSpawnable & Spawnable,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 67–89

```
69 Объявляет — TGuardValue<bool> Guard(bShouldClearSelectionCache, false);
71 Объявляет — UObject* NewObject = FDaySequenceSpawnRegister::SpawnObject(Spawnable, TemplateID, SharedPlaybackState);
73 Если (AActor* NewActor = Cast<AActor>(NewObject))
76   Записывает в NewActor->bReplayRewindable значение true
79   Вызывает TrackedObjects.Add(NewActor, FTrackedObjectState(TemplateID, Spawnable.GetGuid()))
82   Если (SelectedSpawnedObjects.Contains(FMovieSceneSpawnRegisterKey(TemplateID, Spawnable.GetGuid(), 0)))
84     Вызывает GEditor->SelectActor(NewActor, true /*bSelected*/, true /*bNotify*/)
88 Возвращает NewObject
```

<a id="sym-231172"></a>

## FDaySequenceEditorSpawnRegister::PreDestroyObject

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorSpawnRegister.cpp, строка 92 · function

```
void FDaySequenceEditorSpawnRegister::PreDestroyObject(UObject & Object,const FGuid & BindingId,int32 BindingIndex,FMovieSceneSequenceIDRef TemplateID)
```

AST · строки 92–126

```
94 Объявляет — TGuardValue<bool> Guard(bShouldClearSelectionCache, false);
96 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
98 Объявляет — UMovieSceneSequence* Sequence = Sequencer.IsValid() ? Sequencer->GetEvaluationTemplate().GetSequence(TemplateID) : nullptr;
99 Объявляет — FMovieSceneSpawnable* Spawnable = Sequence && Sequence->GetMovieScene() ? Sequence->GetMovieScene()->FindSpawnable(BindingId) : nullptr;
100 Объявляет — UObject* SpawnedObject = FindSpawnedObject(BindingId, TemplateID, BindingIndex).Get();
102 Если (SpawnedObject && Spawnable)
104   Объявляет — const FTrackedObjectState* TrackedState = TrackedObjects.Find(&Object);
105   Если (TrackedState && TrackedState->bHasBeenModified)
108     Вызывает SaveDefaultSpawnableStateImpl(*Spawnable, Sequence, SpawnedObject, Sequencer->GetSharedPlaybackState())
110     Вызывает Sequence->MarkPackageDirty()
115 Объявляет — AActor* Actor = Cast<AActor>(&Object);
116 Если (Actor && GEditor->GetSelectedActors()->IsSelected(Actor))
118   Вызывает SelectedSpawnedObjects.Add(FMovieSceneSpawnRegisterKey(TemplateID, BindingId, 0))
119   Вызывает GEditor->SelectActor(Actor, false /*bSelected*/, true /*bNotify*/)
122 Объявляет — FObjectKey ThisObject(&Object);
123 Вызывает TrackedObjects.Remove(ThisObject)
125 Вызывает FDaySequenceSpawnRegister::PreDestroyObject(Object, BindingId, BindingIndex, TemplateID)
```

<a id="sym-231173"></a>

## FDaySequenceEditorSpawnRegister::SaveDefaultSpawnableState

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorSpawnRegister.cpp, строка 129 · function

```
void FDaySequenceEditorSpawnRegister::SaveDefaultSpawnableState(FMovieSceneSpawnable & Spawnable,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 129–132

```
131 Вызывает SaveDefaultSpawnableState(Spawnable.GetGuid(), 0, TemplateID, SharedPlaybackState)
```

<a id="sym-231174"></a>

## FDaySequenceEditorSpawnRegister::SaveDefaultSpawnableState

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorSpawnRegister.cpp, строка 134 · function

```
void FDaySequenceEditorSpawnRegister::SaveDefaultSpawnableState(const FGuid & BindingId,int32 BindingIndex,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 134–147

```
136 Объявляет — UMovieSceneSequence* Sequence = SharedPlaybackState->GetSequence(TemplateID);
138 Объявляет — UObject* Object = FindSpawnedObject(BindingId, TemplateID, BindingIndex).Get();
139 Если (Object && Sequence)
141   Если (FMovieSceneSpawnable* Spawnable = Sequence->GetMovieScene()->FindSpawnable(BindingId))
143     Вызывает SaveDefaultSpawnableStateImpl(*Spawnable, Sequence, Object, SharedPlaybackState)
144     Вызывает Sequence->MarkPackageDirty()
```

<a id="sym-231175"></a>

## FDaySequenceEditorSpawnRegister::SaveDefaultSpawnableStateImpl

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorSpawnRegister.cpp, строка 150 · function

```
void FDaySequenceEditorSpawnRegister::SaveDefaultSpawnableStateImpl(FMovieSceneSpawnable & Spawnable,UMovieSceneSequence * Sequence,UObject * SpawnedObject,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 150–186

```
152 Объявляет — IMovieScenePlayer* Player = UE::MovieScene::FPlayerIndexPlaybackCapability::GetPlayer(SharedPlaybackState);
154 Объявляет — FMovieSceneAnimTypeID SpawnablesTypeID = UMovieSceneSpawnablesSystem::GetAnimTypeID();
155 Объявляет — auto RestorePredicate = [SpawnablesTypeID](FMovieSceneAnimTypeID TypeID){ return TypeID != SpawnablesTypeID; };
157 Если (AActor* Actor = Cast<AActor>(SpawnedObject))
160   Перебор — for (UActorComponent* Component : TInlineComponentArray<UActorComponent*>(Actor))
162     Если (Component)
164       Вызывает Player->PreAnimatedState.RestorePreAnimatedState(*Component, RestorePredicate)
170 Вызывает Player->PreAnimatedState.RestorePreAnimatedState(*SpawnedObject, RestorePredicate)
173 Вызывает Spawnable.CopyObjectTemplate(*SpawnedObject, *Sequence)
175 Если (FTrackedObjectState* TrackedState = TrackedObjects.Find(SpawnedObject))
177   Записывает в TrackedState->bHasBeenModified значение false
180 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
181 Если (Sequencer.IsValid())
183   Вызывает Sequencer->RequestInvalidateCachedData()
184   Вызывает Sequencer->RequestEvaluate()
```

<a id="sym-231176"></a>

## FDaySequenceEditorSpawnRegister::SaveDefaultSpawnableStateImpl::__anonc32afa0d0102

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorSpawnRegister.cpp, строка 155 · function

```
FDaySequenceEditorSpawnRegister::SaveDefaultSpawnableStateImpl::__anonc32afa0d0102(FMovieSceneAnimTypeID TypeID)
```

Лямбда AST · строки 155–155

```
155 Захват лямбды — [SpawnablesTypeID]
155 Возвращает TypeID != SpawnablesTypeID
```

<a id="sym-231177"></a>

## FDaySequenceEditorSpawnRegister::SetSequencer

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorSpawnRegister.cpp, строка 191 · function

```
void FDaySequenceEditorSpawnRegister::SetSequencer(const TSharedPtr<ISequencer> & Sequencer)
```

Выполняет присваивание WeakSequencer из Sequencer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 191–194

```
193 Записывает в WeakSequencer значение Sequencer
```

<a id="sym-231178"></a>

## FDaySequenceEditorSpawnRegister::HandleActorSelectionChanged

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorSpawnRegister.cpp, строка 200 · function

```
void FDaySequenceEditorSpawnRegister::HandleActorSelectionChanged(const TArray<UObject * > & NewSelection,bool bForceRefresh)
```

AST · строки 200–206

```
202 Если (bShouldClearSelectionCache)
204   Вызывает SelectedSpawnedObjects.Reset()
```

<a id="sym-231179"></a>

## FDaySequenceEditorSpawnRegister::OnObjectsReplaced

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorSpawnRegister.cpp, строка 208 · function

```
void FDaySequenceEditorSpawnRegister::OnObjectsReplaced(const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

AST · строки 208–232

```
210 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
211 Если (!Sequencer.IsValid())
213   Завершает вызов без значения
216 Перебор — for (auto& Pair : Register)
218   Объявляет — TWeakObjectPtr<>& WeakObject = Pair.Value.Object;
219   Объявляет — UObject* SpawnedObject = WeakObject.Get();
220   Если (UObject* NewObject = OldToNewInstanceMap.FindRef(SpawnedObject))
223     Записывает в WeakObject значение NewObject
226     Вызывает NewObject->SetFlags(RF_Transient)
229     Вызывает Sequencer->GetEvaluationState()->Invalidate(Pair.Key.BindingId, Pair.Key.TemplateID)
```

<a id="sym-231180"></a>

## FDaySequenceEditorSpawnRegister::OnObjectModified

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorSpawnRegister.cpp, строка 234 · function

```
void FDaySequenceEditorSpawnRegister::OnObjectModified(UObject * ModifiedObject)
```

AST · строки 234–255

```
236 Объявляет — FTrackedObjectState* TrackedState = TrackedObjects.Find(ModifiedObject);
237 Цикл с условием — while (!TrackedState && ModifiedObject)
239   Записывает в TrackedState значение TrackedObjects.Find(ModifiedObject)
240   Записывает в ModifiedObject значение ModifiedObject->GetOuter()
243 Если (TrackedState)
245   Записывает в TrackedState->bHasBeenModified значение true
247   Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
248   Объявляет — UMovieSceneSequence* OwningSequence = Sequencer.IsValid() ? Sequencer->GetEvaluationTemplate().GetSequence(TrackedState->TemplateID) : nullptr;
249   Если (OwningSequence)
251     Вызывает OwningSequence->MarkPackageDirty()
252     Вызывает SequencesWithModifiedObjects.Add(OwningSequence)
```

<a id="sym-231181"></a>

## FDaySequenceEditorSpawnRegister::OnPreObjectSaved

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorSpawnRegister.cpp, строка 257 · function

```
void FDaySequenceEditorSpawnRegister::OnPreObjectSaved(UObject * Object,FObjectPreSaveContext SaveContext)
```

AST · строки 257–284

```
259 Объявляет — UMovieSceneSequence* SequenceBeingSaved = Cast<UMovieSceneSequence>(Object);
260 Если (SequenceBeingSaved && SequencesWithModifiedObjects.Contains(SequenceBeingSaved))
262   Объявляет — UMovieScene* MovieSceneBeingSaved = SequenceBeingSaved->GetMovieScene();
267   Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
269   Если (Sequencer.IsValid())
271     Перебор — for (const TTuple<FObjectKey, FTrackedObjectState>& Pair : TrackedObjects)
273       Объявляет — UObject* SpawnedObject = Pair.Key.ResolveObjectPtr();
274       Объявляет — UMovieSceneSequence* ThisSequence = Sequencer->GetEvaluationTemplate().GetSequence(Pair.Value.TemplateID);
275       Объявляет — FMovieSceneSpawnable* Spawnable = MovieSceneBeingSaved->FindSpawnable(Pair.Value.ObjectBindingID);
277       Если (SpawnedObject && Spawnable && ThisSequence == SequenceBeingSaved)
279         Вызывает SaveDefaultSpawnableStateImpl(*Spawnable, ThisSequence, SpawnedObject, Sequencer->GetSharedPlaybackState())
```

<a id="sym-231182"></a>

## FDaySequenceEditorSpawnRegister::CreateNewSpawnableType

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorSpawnRegister.cpp, строка 288 · function

```
TValueOrError<FNewSpawnable,FText> FDaySequenceEditorSpawnRegister::CreateNewSpawnableType(UObject & SourceObject,UMovieScene & OwnerMovieScene,UActorFactory * ActorFactory)
```

AST · строки 288–300

```
290 Перебор — for (TSharedPtr<IMovieSceneObjectSpawner> MovieSceneObjectSpawner : MovieSceneObjectSpawners)
292   Объявляет — TValueOrError<FNewSpawnable, FText> Result = MovieSceneObjectSpawner->CreateNewSpawnableType(SourceObject, OwnerMovieScene, ActorFactory);
293   Если (Result.IsValid())
295     Возвращает Result
299 Возвращает MakeError(LOCTEXT("NoSpawnerFound", "No spawner found to create new spawnable type"))
```

<a id="sym-231183"></a>

## FDaySequenceEditorSpawnRegister::SetupDefaultsForSpawnable

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorSpawnRegister.cpp, строка 302 · function

```
void FDaySequenceEditorSpawnRegister::SetupDefaultsForSpawnable(UObject * SpawnedObject,const FGuid & Guid,const TOptional<FTransformData> & TransformData,TSharedRef<ISequencer> Sequencer,USequencerSettings * Settings)
```

AST · строки 302–312

```
304 Перебор — for (TSharedPtr<IMovieSceneObjectSpawner> MovieSceneObjectSpawner : MovieSceneObjectSpawners)
306   Если (MovieSceneObjectSpawner->CanSetupDefaultsForSpawnable(SpawnedObject))
308     Вызывает MovieSceneObjectSpawner->SetupDefaultsForSpawnable(SpawnedObject, Guid, TransformData, Sequencer, Settings)
309     Завершает вызов без значения
```

<a id="sym-231184"></a>

## FDaySequenceEditorSpawnRegister::HandleConvertPossessableToSpawnable

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorSpawnRegister.cpp, строка 314 · function

```
void FDaySequenceEditorSpawnRegister::HandleConvertPossessableToSpawnable(UObject * OldObject,TSharedRef<const FSharedPlaybackState> SharedPlaybackState,TOptional<FTransformData> & OutTransformData)
```

AST · строки 314–339

```
318 Объявляет — AActor* OldActor = Cast<AActor>(OldObject);
319 Если (OldActor)
321   Если (OldActor->GetRootComponent())
323     Вызывает OutTransformData.Emplace()
324     Записывает в OutTransformData->Translation значение OldActor->GetRootComponent()->GetRelativeLocation()
325     Записывает в OutTransformData->Rotation значение OldActor->GetRootComponent()->GetRelativeRotation()
326     Записывает в OutTransformData->Scale значение OldActor->GetRootComponent()->GetRelativeScale3D()
329   Вызывает GEditor->SelectActor(OldActor, false, true)
330   Объявляет — UObject* PlaybackContext = SharedPlaybackState->GetPlaybackContext();
331   Объявляет — UWorld* World = PlaybackContext ? PlaybackContext->GetWorld() : nullptr;
332   Если (World)
334     Вызывает World->EditorDestroyActor(OldActor, true)
336     Вызывает GEditor->BroadcastLevelActorListChanged()
```

<a id="sym-231185"></a>

## FDaySequenceEditorSpawnRegister::CanConvertSpawnableToPossessable

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorSpawnRegister.cpp, строка 341 · function

```
bool FDaySequenceEditorSpawnRegister::CanConvertSpawnableToPossessable(FMovieSceneSpawnable & Spawnable) const
```

AST · строки 341–354

```
343 Перебор — for (TSharedPtr<IMovieSceneObjectSpawner> MovieSceneObjectSpawner : MovieSceneObjectSpawners)
345   Объявляет — UObject* ObjectTemplate = Spawnable.GetObjectTemplate();
347   Если (ObjectTemplate && ObjectTemplate->IsA(MovieSceneObjectSpawner->GetSupportedTemplateType()))
349     Возвращает MovieSceneObjectSpawner->CanConvertSpawnableToPossessable(Spawnable)
353 Возвращает false
```

<a id="sym-231186"></a>

## FDaySequenceEditorSpecializedBinding::FDaySequenceEditorSpecializedBinding

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorSpecializedBinding.cpp, строка 11 · function

```
FDaySequenceEditorSpecializedBinding::FDaySequenceEditorSpecializedBinding(TSharedRef<ISequencer> InSequencer)
```

AST · строки 11–14

```
12 Инициализирует — : Sequencer(InSequencer)
13 Пустое тело функции.
```

<a id="sym-231187"></a>

## FDaySequenceEditorSpecializedBinding::GetDisplayName

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorSpecializedBinding.cpp, строка 16 · function

```
FText FDaySequenceEditorSpecializedBinding::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DaySequenceEditorSpecializedBinding_DisplayName", "Day Sequence Specialized Binding". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает LOCTEXT("DaySequenceEditorSpecializedBinding_DisplayName", "Day Sequence Specialized Binding")
```

<a id="sym-231188"></a>

## FDaySequenceEditorSpecializedBinding::BuildSequencerAddMenu

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorSpecializedBinding.cpp, строка 21 · function

```
void FDaySequenceEditorSpecializedBinding::BuildSequencerAddMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 21–29

```
24 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("SpecializedBindingLabel", "Specialized Bindings"), LOCTEXT("SpecializedBindingToolTip", "Add specialized binding types which have special resolution rules"), FNewMenuDelegate::CreateRaw(this, &FDaySequenceEditorSpecializedBinding::AddSpecializedBindingMenuExtensions) )
```

<a id="sym-231189"></a>

## FDaySequenceEditorSpecializedBinding::SupportsSequence

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorSpecializedBinding.cpp, строка 31 · function

```
bool FDaySequenceEditorSpecializedBinding::SupportsSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 31–34

```
33 Возвращает InSequence->GetClass() == UDaySequence::StaticClass()
```

<a id="sym-231190"></a>

## FDaySequenceEditorSpecializedBinding::AddSpecializedBindingMenuExtensions

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorSpecializedBinding.cpp, строка 36 · function

```
void FDaySequenceEditorSpecializedBinding::AddSpecializedBindingMenuExtensions(FMenuBuilder & MenuBuilder)
```

AST · строки 36–84

```
39 Объявляет — auto GetAddBindingAction = [WeakSequencer = Sequencer](EDaySequenceBindingReferenceSpecialization Specialization) { FUIAction Action; Action.ExecuteAction = FExecuteAction::CreateLambda([WeakSequencer, Specialization]() { if (const TSharedPtr<ISequencer> PinnedSequencer = WeakSequencer.Pin()) { if (UDaySequence* FocusedSequence = Cast<UDaySequence>(PinnedSequencer->GetFocusedMovieSceneSequence())) { return FocusedSequence->AddSpecializedBinding(Specialization); } } }); Action.CanExecuteAction = FCanExecuteAction::CreateLambda([WeakSequencer, Specialization]() { if (const TSharedPtr<ISequencer> PinnedSequencer = WeakSequencer.Pin()) { if (const UDaySequence* FocusedSequence = Cast<UDaySequence>(PinnedSequencer->GetFocusedMovieSceneSequence())) { // only allow creation if binding type isn't present already return !FocusedSequence->GetSpecializedBinding(Specialization).IsValid(); } } return false; }); return Action; };
72 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("RootActorBindingLabel", "Root Day Sequence Actor Binding"), LOCTEXT("RootActorBindingTooltip", "Add a new root actor binding. This allows a sequence to animate a generic day sequence actor."), FSlateIcon(), GetAddBindingAction(EDaySequenceBindingReferenceSpecialization::Root) )
79 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("CameraModifierBindingLabel", "Camera Modifier Binding"), LOCTEXT("CameraModifierBindingTooltip", "Add a new camera modifier binding. This allows a sequence to animate post process effects for local players."), FSlateIcon(), GetAddBindingAction(EDaySequenceBindingReferenceSpecialization::CameraModifier) )
```

<a id="sym-231191"></a>

## FDaySequenceEditorSpecializedBinding::AddSpecializedBindingMenuExtensions::__anona15df9270102

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorSpecializedBinding.cpp, строка 40 · function

```
FDaySequenceEditorSpecializedBinding::AddSpecializedBindingMenuExtensions::__anona15df9270102(EDaySequenceBindingReferenceSpecialization Specialization)
```

Лямбда AST · строки 40–69

```
39 Захват лямбды — [WeakSequencer = Sequencer]
41 Объявляет — FUIAction Action;
43 Записывает в Action.ExecuteAction значение FExecuteAction::CreateLambda([WeakSequencer, Specialization]() { if (const TSharedPtr<ISequencer> PinnedSequencer = WeakSequencer.Pin()) { if (UDaySequence* FocusedSequence = Cast<UDaySequence>(PinnedSequencer->GetFocusedMovieSceneSequence())) { return FocusedSequence->AddSpecializedBinding(Specialization); } } })
54 Записывает в Action.CanExecuteAction значение FCanExecuteAction::CreateLambda([WeakSequencer, Specialization]() { if (const TSharedPtr<ISequencer> PinnedSequencer = WeakSequencer.Pin()) { if (const UDaySequence* FocusedSequence = Cast<UDaySequence>(PinnedSequencer->GetFocusedMovieSceneSequence())) { // only allow creation if binding type isn't present already return !FocusedSequence->GetSpecializedBinding(Specialization).IsValid(); } } return false; })
68 Возвращает Action
```

<a id="sym-231192"></a>

## FDaySequenceEditorSpecializedBinding::AddSpecializedBindingMenuExtensions::__anona15df9270102::__anona15df9270202

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorSpecializedBinding.cpp, строка 44 · function

```
FDaySequenceEditorSpecializedBinding::AddSpecializedBindingMenuExtensions::__anona15df9270102::__anona15df9270202()
```

Лямбда AST · строки 44–52

```
43 Захват лямбды — [WeakSequencer, Specialization]
45 Если (const TSharedPtr<ISequencer> PinnedSequencer = WeakSequencer.Pin())
47   Если (UDaySequence* FocusedSequence = Cast<UDaySequence>(PinnedSequencer->GetFocusedMovieSceneSequence()))
49     Возвращает FocusedSequence->AddSpecializedBinding(Specialization)
```

<a id="sym-231193"></a>

## FDaySequenceEditorSpecializedBinding::AddSpecializedBindingMenuExtensions::__anona15df9270102::__anona15df9270302

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorSpecializedBinding.cpp, строка 55 · function

```
FDaySequenceEditorSpecializedBinding::AddSpecializedBindingMenuExtensions::__anona15df9270102::__anona15df9270302()
```

Лямбда AST · строки 55–66

```
54 Захват лямбды — [WeakSequencer, Specialization]
56 Если (const TSharedPtr<ISequencer> PinnedSequencer = WeakSequencer.Pin())
58   Если (const UDaySequence* FocusedSequence = Cast<UDaySequence>(PinnedSequencer->GetFocusedMovieSceneSequence()))
61     Возвращает !FocusedSequence->GetSpecializedBinding(Specialization).IsValid()
65 Возвращает false
```

<a id="sym-231194"></a>

## FDaySequenceEditorSpecializedBinding::FDaySequenceEditorSpecializedBinding

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorSpecializedBinding.h, строка 15 · prototype

```
FDaySequenceEditorSpecializedBinding::FDaySequenceEditorSpecializedBinding(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0232.md#sym-231186)

<a id="sym-231195"></a>

## FDaySequenceEditorSpecializedBinding::GetDisplayName

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorSpecializedBinding.h, строка 18 · prototype

```
FText FDaySequenceEditorSpecializedBinding::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0232.md#sym-231187)

Комментарий исходника

```
ISequencerEditorObjectBinding interface
```

<a id="sym-231196"></a>

## FDaySequenceEditorSpecializedBinding::BuildSequencerAddMenu

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorSpecializedBinding.h, строка 19 · prototype

```
void FDaySequenceEditorSpecializedBinding::BuildSequencerAddMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0232.md#sym-231188)

<a id="sym-231197"></a>

## FDaySequenceEditorSpecializedBinding::SupportsSequence

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorSpecializedBinding.h, строка 20 · prototype

```
bool FDaySequenceEditorSpecializedBinding::SupportsSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0232.md#sym-231189)

<a id="sym-231198"></a>

## FDaySequenceEditorSpecializedBinding::AddSpecializedBindingMenuExtensions

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorSpecializedBinding.h, строка 25 · prototype

```
void FDaySequenceEditorSpecializedBinding::AddSpecializedBindingMenuExtensions(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0232.md#sym-231190)

Комментарий исходника

```
Menu extension callback for the specialized binding menu
```

<a id="sym-231199"></a>

## FDaySequenceEditorStyle::Initialize

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorStyle.cpp, строка 20 · function

```
void FDaySequenceEditorStyle::Initialize()
```

AST · строки 20–27

```
22 Если (!StyleInstance.IsValid())
24   Записывает в StyleInstance значение Create()
25   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleInstance)
```

<a id="sym-231200"></a>

## FDaySequenceEditorStyle::Shutdown

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorStyle.cpp, строка 29 · function

```
void FDaySequenceEditorStyle::Shutdown()
```

AST · строки 29–34

```
31 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleInstance)
32 Вызывает ensure(StyleInstance.IsUnique())
33 Вызывает StyleInstance.Reset()
```

<a id="sym-231201"></a>

## FDaySequenceEditorStyle::GetStyleSetName

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorStyle.cpp, строка 36 · function

```
FName FDaySequenceEditorStyle::GetStyleSetName()
```

AST · строки 36–40

```
38 Объявляет — static FName StyleSetName(TEXT("DaySequenceStyle"));
39 Возвращает StyleSetName
```

<a id="sym-231202"></a>

## FDaySequenceEditorStyle::Create

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorStyle.cpp, строка 48 · function

```
TSharedRef<FSlateStyleSet> FDaySequenceEditorStyle::Create()
```

AST · строки 48–62

```
50 Объявляет — TSharedRef<FSlateStyleSet> Style = MakeShareable(new FSlateStyleSet("DaySequenceStyle"));
51 Вызывает Style->SetContentRoot(IPluginManager::Get().FindPlugin("DaySequence")->GetBaseDir() / TEXT("Resources"))
52 Вызывает Style->SetCoreContentRoot(FPaths::EngineContentDir())
54 Вызывает Style->Set("DaySequenceEditor.OpenDaySequenceEditor", new IMAGE_BRUSH_SVG("LightBulb", Icon20x20))
55 Вызывает Style->Set("DaySequenceEditor.PossessNewActor", new FSlateImageBrush(Style->RootToCoreContentDir("Editor/Slate/Sequencer/Dropdown_icons/Icon_Actor_To_Sequencer_16x.png"), Icon16x16))
56 Вызывает Style->Set("DaySequenceEditor.PossessNewActor.Small", new FSlateImageBrush(Style->RootToCoreContentDir("Editor/Slate/Sequencer/Dropdown_icons/Icon_Actor_To_Sequencer_16x.png"), Icon16x16))
57 Вызывает Style->Set("DaySequenceEditor.ViewportToolBar", new FSlateVectorImageBrush(Style->RootToCoreContentDir("Editor/Slate/Starship/Common/Atmosphere.svg"), Icon16x16))
58 Вызывает Style->Set("ClassIcon.DaySequenceActor", new FSlateVectorImageBrush(RootToContentDir("DayNightCycle", TEXT(".svg")), Icon16x16, FSlateColor(EStyleColor::Foreground)))
59 Вызывает Style->Set("ClassThumbnail.DaySequenceActor", new FSlateVectorImageBrush(RootToContentDir("DayNightCycle", TEXT(".svg")), Icon64x64, FSlateColor(EStyleColor::Foreground)))
61 Возвращает Style
```

<a id="sym-231203"></a>

## FDaySequenceEditorStyle::ReloadTextures

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorStyle.cpp, строка 65 · function

```
void FDaySequenceEditorStyle::ReloadTextures()
```

AST · строки 65–71

```
67 Если (FSlateApplication::IsInitialized())
69   Вызывает FSlateApplication::Get().GetRenderer()->ReloadTextureResources()
```

<a id="sym-231204"></a>

## FDaySequenceEditorStyle::Get

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorStyle.cpp, строка 73 · function

```
TSharedRef<ISlateStyle> FDaySequenceEditorStyle::Get()
```

Возвращает результат StyleInstance.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает StyleInstance.ToSharedRef()
```

<a id="sym-231205"></a>

## FDaySequenceEditorStyle::Initialize

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorStyle.h, строка 12 · prototype

```
void FDaySequenceEditorStyle::Initialize()
```

[Разбор связанной реализации](symbols-0232.md#sym-231199)

<a id="sym-231206"></a>

## FDaySequenceEditorStyle::Shutdown

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorStyle.h, строка 13 · prototype

```
void FDaySequenceEditorStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0232.md#sym-231200)

<a id="sym-231207"></a>

## FDaySequenceEditorStyle::ReloadTextures

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorStyle.h, строка 16 · prototype

```
void FDaySequenceEditorStyle::ReloadTextures()
```

[Разбор связанной реализации](symbols-0232.md#sym-231203)

Комментарий исходника

```
Reloads textures used by slate renderer
```

<a id="sym-231208"></a>

## FDaySequenceEditorStyle::Get

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorStyle.h, строка 19 · prototype

```
TSharedRef<ISlateStyle> FDaySequenceEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0232.md#sym-231204)

Комментарий исходника

```
@return The Slate style set for the Shooter game
```

<a id="sym-231209"></a>

## FDaySequenceEditorStyle::GetStyleSetName

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorStyle.h, строка 21 · prototype

```
FName FDaySequenceEditorStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0232.md#sym-231201)

<a id="sym-231210"></a>

## FDaySequenceEditorStyle::Create

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorStyle.h, строка 24 · prototype

```
TSharedRef<class FSlateStyleSet> FDaySequenceEditorStyle::Create()
```

[Разбор связанной реализации](symbols-0232.md#sym-231202)

<a id="sym-231211"></a>

## FDaySequenceEditorToolkit::IterateOpenToolkits

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.cpp, строка 57 · function

```
void FDaySequenceEditorToolkit::IterateOpenToolkits(TFunctionRef<bool (FDaySequenceEditorToolkit &)> Iter)
```

AST · строки 57–66

```
59 Перебор — for (FDaySequenceEditorToolkit* Toolkit : OpenToolkits)
61   Если (!Iter(*Toolkit))
63     Завершает вызов без значения
```

<a id="sym-231212"></a>

## FDaySequenceEditorToolkit::CloseOpenToolkits

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.cpp, строка 68 · function

```
void FDaySequenceEditorToolkit::CloseOpenToolkits(TFunctionRef<bool (FDaySequenceEditorToolkit &)> Iter)
```

AST · строки 68–78

```
70 Цикл — for (int Idx = OpenToolkits.Num()-1; Idx >= 0; --Idx)
72   Объявляет — FDaySequenceEditorToolkit* Toolkit = OpenToolkits[Idx];
73   Если (Toolkit && Iter(*Toolkit))
75     Вызывает Toolkit->CloseWindow(EAssetEditorCloseReason::AssetEditorHostClosed)
```

<a id="sym-231213"></a>

## FDaySequenceEditorToolkit::HasOpenSequenceEditorToolkits

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.cpp, строка 80 · function

```
bool FDaySequenceEditorToolkit::HasOpenSequenceEditorToolkits()
```

AST · строки 80–89

```
82 Объявляет — bool bResult = false;
83 Вызывает IterateOpenToolkits([&bResult](FDaySequenceEditorToolkit& Toolkit) { bResult = !Toolkit.IsActorPreview(); return !bResult; })
88 Возвращает bResult
```

<a id="sym-231214"></a>

## FDaySequenceEditorToolkit::HasOpenSequenceEditorToolkits::__anonc8adb4a50102

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.cpp, строка 84 · function

```
FDaySequenceEditorToolkit::HasOpenSequenceEditorToolkits::__anonc8adb4a50102(FDaySequenceEditorToolkit& Toolkit)
```

Лямбда AST · строки 84–87

```
83 Захват лямбды — [&bResult]
85 Записывает в bResult значение !Toolkit.IsActorPreview()
86 Возвращает !bResult
```

<a id="sym-231215"></a>

## FDaySequenceEditorToolkit::HasOpenActorPreviewToolkits

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.cpp, строка 91 · function

```
bool FDaySequenceEditorToolkit::HasOpenActorPreviewToolkits()
```

AST · строки 91–100

```
93 Объявляет — bool bResult = false;
94 Вызывает IterateOpenToolkits([&bResult](FDaySequenceEditorToolkit& Toolkit) { bResult = Toolkit.IsActorPreview(); return !bResult; })
99 Возвращает bResult
```

<a id="sym-231216"></a>

## FDaySequenceEditorToolkit::HasOpenActorPreviewToolkits::__anonc8adb4a50202

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.cpp, строка 95 · function

```
FDaySequenceEditorToolkit::HasOpenActorPreviewToolkits::__anonc8adb4a50202(FDaySequenceEditorToolkit& Toolkit)
```

Лямбда AST · строки 95–98

```
94 Захват лямбды — [&bResult]
96 Записывает в bResult значение Toolkit.IsActorPreview()
97 Возвращает !bResult
```

<a id="sym-231217"></a>

## FDaySequenceEditorToolkit::OnOpened

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.cpp, строка 102 · function

```
FDaySequenceEditorToolkit::FDaySequenceEditorToolkitOpened & FDaySequenceEditorToolkit::OnOpened()
```

Границы Ctags · строки 102–106

```
104 Объявляет — static FDaySequenceEditorToolkitOpened OnOpenedEvent;
105 Возвращает OnOpenedEvent
```

<a id="sym-231218"></a>

## FDaySequenceEditorToolkit::OnClosed

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.cpp, строка 108 · function

```
FDaySequenceEditorToolkit::FDaySequenceEditorToolkitClosed & FDaySequenceEditorToolkit::OnClosed()
```

Границы Ctags · строки 108–112

```
110 Объявляет — static FDaySequenceEditorToolkitClosed OnClosedEvent;
111 Возвращает OnClosedEvent
```

<a id="sym-231219"></a>

## FDaySequenceEditorToolkit::OnDestroyed

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.cpp, строка 114 · function

```
FDaySequenceEditorToolkit::FDaySequenceEditorToolkitDestroyed & FDaySequenceEditorToolkit::OnDestroyed()
```

Границы Ctags · строки 114–118

```
116 Объявляет — static FDaySequenceEditorToolkitDestroyed OnDestroyedEvent;
117 Возвращает OnDestroyedEvent
```

<a id="sym-231220"></a>

## FDaySequenceEditorToolkit::OnToolkitPostMapChanged

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.cpp, строка 120 · function

```
FDaySequenceEditorToolkit::FDaySequenceEditorToolkitPostMapChanged & FDaySequenceEditorToolkit::OnToolkitPostMapChanged()
```

Границы Ctags · строки 120–124

```
122 Объявляет — static FDaySequenceEditorToolkitPostMapChanged OnPostMapChangedEvent;
123 Возвращает OnPostMapChangedEvent
```

<a id="sym-231221"></a>

## FDaySequenceEditorToolkit::FDaySequenceEditorToolkit

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.cpp, строка 129 · function

```
FDaySequenceEditorToolkit::FDaySequenceEditorToolkit(const TSharedRef<ISlateStyle> & InStyle)
```

AST · строки 129–133

```
130 Инициализирует — : Style(InStyle)
132 Вызывает OpenToolkits.Add(this)
```

<a id="sym-231222"></a>

## FDaySequenceEditorToolkit::~FDaySequenceEditorToolkit

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.cpp, строка 136 · function

```
FDaySequenceEditorToolkit::~FDaySequenceEditorToolkit()
```

AST · строки 136–174

```
138 Вызывает OpenToolkits.Remove(this)
140 Если (FModuleManager::Get().IsModuleLoaded(TEXT("LevelEditor")))
142   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
147   Если (!IsActorPreview())
149     Вызывает LevelEditorModule.AttachSequencer(SNullWidget::NullWidget, nullptr)
151   Вызывает FLevelEditorSequencerIntegration::Get().RemoveSequencer(Sequencer.ToSharedRef())
154   Вызывает LevelEditorModule.OnMapChanged().RemoveAll(this)
157 Вызывает Sequencer->Close()
162 Если (RootActor)
169   Записывает в RootActor->bForceDisableDayInterpCurve значение false
170   Вызывает RootActor->UpdateRootSequenceOnTick(ADaySequenceActor::EUpdateRootSequenceMode::Reinitialize)
173 Вызывает OnDestroyed().Broadcast(*this)
```

<a id="sym-231223"></a>

## FDaySequenceEditorToolkit::Initialize

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.cpp, строка 180 · function

```
void FDaySequenceEditorToolkit::Initialize(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UDaySequence * InDaySequence)
```

AST · строки 180–227

```
182 Если (!InitToolkitHost.IsValid() || !InDaySequence)
184   Завершает вызов без значения
188 Вызывает CloseOpenToolkits([this](FDaySequenceEditorToolkit& Toolkit) { return &Toolkit != this; })
193 Записывает в DaySequence значение InDaySequence
194 Записывает в RootActor значение Cast<ADaySequenceActor>(InDaySequence->GetOuter())
196 Если (RootActor)
198   Записывает в RootActor->bForceDisableDayInterpCurve значение true
201 Записывает в PlaybackContext значение MakeShared<FDaySequencePlaybackContext>(InDaySequence)
202 Объявляет — TSharedRef<FDaySequenceEditorSpawnRegister> SpawnRegister = MakeShareable(new FDaySequenceEditorSpawnRegister);
204 Объявляет — FSequencerInitParams SequencerInitParams;
206 Записывает в SequencerInitParams.RootSequence значение DaySequence
207 Записывает в SequencerInitParams.bEditWithinLevelEditor значение true
208 Записывает в SequencerInitParams.ToolkitHost значение InitToolkitHost
209 Записывает в SequencerInitParams.SpawnRegister значение SpawnRegister
211 Вызывает SequencerInitParams.PlaybackContext.Bind(PlaybackContext.ToSharedRef(), &FDaySequencePlaybackContext::GetPlaybackContextAsObject)
212 Вызывает SequencerInitParams.PlaybackClient.Bind(PlaybackContext.ToSharedRef(), &FDaySequencePlaybackContext::GetPlaybackClientAsInterface)
214 Записывает в SequencerInitParams.ViewParams.UniqueName значение "DaySequenceEditor"
215 Записывает в SequencerInitParams.ViewParams.ScrubberStyle значение ESequencerScrubberStyle::FrameBlock
216 Вызывает SequencerInitParams.ViewParams.OnReceivedFocus.BindRaw(this, &FDaySequenceEditorToolkit::OnSequencerReceivedFocus)
217 Вызывает SequencerInitParams.ViewParams.OnInitToolMenuContext.BindRaw(this, &FDaySequenceEditorToolkit::OnInitToolMenuContext)
218 Записывает в SequencerInitParams.ViewParams.bReadOnly значение false
220 Записывает в SequencerInitParams.HostCapabilities.bSupportsCurveEditor значение true
221 Записывает в SequencerInitParams.HostCapabilities.bSupportsSaveMovieSceneAsset значение true
222 Записывает в SequencerInitParams.HostCapabilities.bSupportsRecording значение true
223 Записывает в SequencerInitParams.HostCapabilities.bSupportsRenderMovie значение true
226 Вызывает InitializeInternal(Mode, InitToolkitHost, SequencerInitParams, SpawnRegister)
```

<a id="sym-231224"></a>

## FDaySequenceEditorToolkit::Initialize::__anonc8adb4a50302

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.cpp, строка 189 · function

```
FDaySequenceEditorToolkit::Initialize::__anonc8adb4a50302(FDaySequenceEditorToolkit& Toolkit)
```

Лямбда AST · строки 189–191

```
188 Захват лямбды — [this]
190 Возвращает &Toolkit != this
```

<a id="sym-231225"></a>

## FDaySequenceEditorToolkit::InitializeActorPreview

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.cpp, строка 229 · function

```
void FDaySequenceEditorToolkit::InitializeActorPreview(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,ADaySequenceActor * InDayActor)
```

AST · строки 229–273

```
231 Если (!InitToolkitHost.IsValid())
233   Завершает вызов без значения
236 Записывает в PreviewActor значение InDayActor
239 Вызывает CloseOpenToolkits([this](const FDaySequenceEditorToolkit& Toolkit) { return &Toolkit != this; })
244 Объявляет — UDaySequence* InDaySequence = InDayActor->GetRootSequence();
246 Записывает в DaySequence значение InDaySequence
247 Записывает в PlaybackContext значение MakeShared<FDaySequencePlaybackContext>(InDaySequence)
248 Объявляет — TSharedRef<FDaySequenceEditorSpawnRegister> SpawnRegister = MakeShareable(new FDaySequenceEditorSpawnRegister);
250 Объявляет — FSequencerInitParams SequencerInitParams;
252 Записывает в SequencerInitParams.RootSequence значение DaySequence
253 Записывает в SequencerInitParams.bEditWithinLevelEditor значение true
254 Записывает в SequencerInitParams.ToolkitHost значение InitToolkitHost
255 Записывает в SequencerInitParams.SpawnRegister значение SpawnRegister
257 Вызывает SequencerInitParams.PlaybackContext.Bind(PlaybackContext.ToSharedRef(), &FDaySequencePlaybackContext::GetPlaybackContextAsObject)
258 Вызывает SequencerInitParams.PlaybackClient.Bind(PlaybackContext.ToSharedRef(), &FDaySequencePlaybackContext::GetPlaybackClientAsInterface)
260 Записывает в SequencerInitParams.ViewParams.UniqueName значение "DaySequenceEditor"
261 Записывает в SequencerInitParams.ViewParams.ScrubberStyle значение ESequencerScrubberStyle::FrameBlock
262 Вызывает SequencerInitParams.ViewParams.OnReceivedFocus.BindRaw(this, &FDaySequenceEditorToolkit::OnSequencerReceivedFocus)
263 Вызывает SequencerInitParams.ViewParams.OnInitToolMenuContext.BindRaw(this, &FDaySequenceEditorToolkit::OnInitToolMenuContext)
264 Записывает в SequencerInitParams.ViewParams.bReadOnly значение true
266 Записывает в SequencerInitParams.HostCapabilities.bSupportsCurveEditor значение false
267 Записывает в SequencerInitParams.HostCapabilities.bSupportsSaveMovieSceneAsset значение false
268 Записывает в SequencerInitParams.HostCapabilities.bSupportsRecording значение false
269 Записывает в SequencerInitParams.HostCapabilities.bSupportsRenderMovie значение false
272 Вызывает InitializeInternal(Mode, InitToolkitHost, SequencerInitParams, SpawnRegister)
```

<a id="sym-231226"></a>

## FDaySequenceEditorToolkit::InitializeActorPreview::__anonc8adb4a50402

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.cpp, строка 240 · function

```
FDaySequenceEditorToolkit::InitializeActorPreview::__anonc8adb4a50402(const FDaySequenceEditorToolkit& Toolkit)
```

Лямбда AST · строки 240–242

```
239 Захват лямбды — [this]
241 Возвращает &Toolkit != this
```

<a id="sym-231227"></a>

## FDaySequenceEditorToolkit::InitializeInternal

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.cpp, строка 275 · function

```
void FDaySequenceEditorToolkit::InitializeInternal(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,const FSequencerInitParams & SequencerInitParams,TSharedRef<FDaySequenceEditorSpawnRegister> & SpawnRegister)
```

AST · строки 275–362

```
282 Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_DaySequenceEditor") ->AddArea ( FTabManager::NewPrimaryArea() ->Split ( FTabManager::NewStack() ->AddTab(SequencerMainTabId, ETabState::OpenedTab) ) );
293 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
294 Объявляет — const bool bCreateDefaultToolbar = false;
296 Вызывает FAssetEditorToolkit::InitAssetEditor(Mode, InitToolkitHost, SequencerDefs::SequencerAppIdentifier, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, DaySequence)
298 Вызывает ExtendSequencerToolbar("Sequencer.MainToolBar")
301 Записывает в Sequencer значение FModuleManager::LoadModuleChecked<ISequencerModule>("Sequencer").CreateSequencer(SequencerInitParams)
302 Вызывает SpawnRegister->SetSequencer(Sequencer)
303 Вызывает Sequencer->OnActorAddedToSequencer().AddSP(this, &FDaySequenceEditorToolkit::HandleActorAddedToSequencer)
306 Если (const ADaySequenceActor* DayActor = RootActor ? RootActor : PreviewActor)
308   Объявляет — const UMovieScene* MovieScene = SequencerInitParams.RootSequence->GetMovieScene();
309   Объявляет — const float SequenceDurationHours = MovieScene->GetTickResolution().AsSeconds(MovieScene->GetPlaybackRange().GetUpperBoundValue()) / 3600.f;
310   Объявляет — const float DesiredDurationHours = DayActor->GetTimeOfDay();
311   Вызывает Sequencer->SetPlaybackSpeed(SequenceDurationHours / DesiredDurationHours)
314 Объявляет — const bool bIsSequenceEditor = !IsActorPreview();
316 Вызывает Sequencer->OnGlobalTimeChanged().AddSP(this, &FDaySequenceEditorToolkit::OnGlobalTimeChanged)
318 Объявляет — FLevelEditorSequencerIntegrationOptions Options;
319 Записывает в Options.bRequiresLevelEvents значение true
320 Записывает в Options.bRequiresActorEvents значение true
321 Записывает в Options.bForceRefreshDetails значение bIsSequenceEditor
322 Записывает в Options.bAttachOutlinerColumns значение bIsSequenceEditor
323 Записывает в Options.bActivateSequencerEdMode значение bIsSequenceEditor
324 Записывает в Options.bSyncBindingsToActorLabels значение bIsSequenceEditor
326 Вызывает FLevelEditorSequencerIntegration::Get().AddSequencer(Sequencer.ToSharedRef(), Options)
329 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
331 Если (bIsSequenceEditor)
334   Объявляет — TSharedPtr<SDockTab> DockTab = LevelEditorModule.AttachSequencer(Sequencer->GetSequencerWidget(), SharedThis(this));
335   Если (DockTab.IsValid())
337     Объявляет — TAttribute<FText> LabelSuffix = TAttribute<FText>(this, &FDaySequenceEditorToolkit::GetTabSuffix);
338     Вызывает DockTab->SetTabLabelSuffix(LabelSuffix)
341   Если (RootActor)
343     Вызывает RootActor->GetOnPostRootSequenceChanged().AddSPLambda(this, [this]() { if (IsValid(RootActor)) { if (UDaySequence* CurrentDaySequence = RootActor->GetRootSequence(); CurrentDaySequence && CurrentDaySequence != DaySequence) { Sequencer->ResetToNewRootSequence(*CurrentDaySequence); DaySequence = CurrentDaySequence; } } })
359 Вызывает LevelEditorModule.OnMapChanged().AddRaw(this, &FDaySequenceEditorToolkit::HandleMapChanged)
361 Вызывает FDaySequenceEditorToolkit::OnOpened().Broadcast(*this)
```

<a id="sym-231228"></a>

## FDaySequenceEditorToolkit::InitializeInternal::__anonc8adb4a50502

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.cpp, строка 344 · function

```
FDaySequenceEditorToolkit::InitializeInternal::__anonc8adb4a50502()
```

Лямбда AST · строки 344–353

```
343 Захват лямбды — [this]
345 Если (IsValid(RootActor))
347   Если (UDaySequence* CurrentDaySequence = RootActor->GetRootSequence(); CurrentDaySequence && CurrentDaySequence != DaySequence)
349     Вызывает Sequencer->ResetToNewRootSequence(*CurrentDaySequence)
350     Записывает в DaySequence значение CurrentDaySequence
```

<a id="sym-231229"></a>

## FDaySequenceEditorToolkit::GetBaseToolkitName

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.cpp, строка 368 · function

```
FText FDaySequenceEditorToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Day Sequence Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 368–371

```
370 Возвращает LOCTEXT("AppLabel", "Day Sequence Editor")
```

<a id="sym-231230"></a>

## FDaySequenceEditorToolkit::GetToolkitFName

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.cpp, строка 374 · function

```
FName FDaySequenceEditorToolkit::GetToolkitFName() const
```

AST · строки 374–378

```
376 Объявляет — static FName SequencerName("DaySequenceEditor");
377 Возвращает SequencerName
```

<a id="sym-231231"></a>

## FDaySequenceEditorToolkit::GetWorldCentricTabColorScale

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.cpp, строка 381 · function

```
FLinearColor FDaySequenceEditorToolkit::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.7f, 0.0f, 0.0f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 381–384

```
383 Возвращает FLinearColor(0.7f, 0.0f, 0.0f, 0.5f)
```

<a id="sym-231232"></a>

## FDaySequenceEditorToolkit::GetWorldCentricTabPrefix

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.cpp, строка 387 · function

```
FString FDaySequenceEditorToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 387–390

```
389 Возвращает LOCTEXT("WorldCentricTabPrefix", "Sequencer ").ToString()
```

<a id="sym-231233"></a>

## FDaySequenceEditorToolkit::GetTabSuffix

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.cpp, строка 393 · function

```
FText FDaySequenceEditorToolkit::GetTabSuffix() const
```

AST · строки 393–409

```
395 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
397 Если (Sequence == nullptr)
399   Возвращает FText::GetEmpty()
402 Объявляет — const bool bIsDirty = Sequence->GetMovieScene()->GetOuter()->GetOutermost()->IsDirty();
403 Если (bIsDirty)
405   Возвращает LOCTEXT("TabSuffixAsterix", "*")
408 Возвращает FText::GetEmpty()
```

<a id="sym-231234"></a>

## FDaySequenceEditorToolkit::ExtendSequencerToolbar

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.cpp, строка 415 · function

```
void FDaySequenceEditorToolkit::ExtendSequencerToolbar(FName InToolMenuName)
```

AST · строки 415–443

```
417 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
419 Объявляет — UToolMenu* ToolMenu = UToolMenus::Get()->ExtendMenu(InToolMenuName);
421 Объявляет — const FToolMenuInsert SectionInsertLocation("BaseCommands", EToolMenuInsertType::Before);
424 Вызывает ToolMenu->AddDynamicSection("DaySequenceEditorDynamic", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { UDaySequenceEditorMenuContext* DaySequenceEditorMenuContext = InMenu->FindContext<UDaySequenceEditorMenuContext>(); if (DaySequenceEditorMenuContext && DaySequenceEditorMenuContext->Toolkit.IsValid()) { const FName SequencerToolbarStyleName = "SequencerToolbar"; FToolMenuEntry PlaybackContextEntry = FToolMenuEntry::InitWidget( "PlaybackContext", DaySequenceEditorMenuContext->Toolkit.Pin()->PlaybackContext->BuildWorldPickerCombo(), LOCTEXT("PlaybackContext", "PlaybackContext") ); PlaybackContextEntry.StyleNameOverride = SequencerToolbarStyleName; FToolMenuSection& Section = InMenu->AddSection("DaySequenceEditor"); Section.AddEntry(PlaybackContextEntry); } }), SectionInsertLocation)
```

<a id="sym-231235"></a>

## FDaySequenceEditorToolkit::ExtendSequencerToolbar::__anonc8adb4a50602

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.cpp, строка 425 · function

```
FDaySequenceEditorToolkit::ExtendSequencerToolbar::__anonc8adb4a50602(UToolMenu* InMenu)
```

Лямбда AST · строки 425–441

```
424 Захват лямбды — []
426 Объявляет — UDaySequenceEditorMenuContext* DaySequenceEditorMenuContext = InMenu->FindContext<UDaySequenceEditorMenuContext>();
427 Если (DaySequenceEditorMenuContext && DaySequenceEditorMenuContext->Toolkit.IsValid())
429   Объявляет — const FName SequencerToolbarStyleName = "SequencerToolbar";
431   Объявляет — FToolMenuEntry PlaybackContextEntry = FToolMenuEntry::InitWidget( "PlaybackContext", DaySequenceEditorMenuContext->Toolkit.Pin()->PlaybackContext->BuildWorldPickerCombo(), LOCTEXT("PlaybackContext", "PlaybackContext") );
436   Записывает в PlaybackContextEntry.StyleNameOverride значение SequencerToolbarStyleName
438   Объявляет — FToolMenuSection& Section = InMenu->AddSection("DaySequenceEditor");
439   Вызывает Section.AddEntry(PlaybackContextEntry)
```

<a id="sym-231236"></a>

## FDaySequenceEditorToolkit::AddDefaultTracksForActor

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.cpp, строка 445 · function

```
void FDaySequenceEditorToolkit::AddDefaultTracksForActor(AActor & Actor,const FGuid Binding)
```

AST · строки 445–709

```
448 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
450 Если (Sequence == nullptr)
452   Завершает вызов без значения
455 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
457 Если (MovieScene == nullptr)
459   Завершает вызов без значения
466 Объявляет — auto CreateDefaultTrackSection = [this, &Actor](UMovieSceneTrack* InNewTrack, UObject* InComponent) { // Track class permissions can deny track creation. (UMovieScene::IsTrackClassAllowed) if (!InNewTrack) { return; } #if WITH_EDITORONLY_DATA if (!InNewTrack->SupportsDefaultSections()) { return; } #endif UMovieSceneSection* NewSection; if (InNewTrack->GetAllSections().Num() > 0) { NewSection = InNewTrack->GetAllSections()[0]; } else { NewSection = InNewTrack->CreateNewSection(); InNewTrack->AddSection(*NewSection); } // @todo sequencer: hack: setting defaults for transform tracks if (InNewTrack->IsA(UMovieScene3DTransformTrack::StaticClass()) && Sequencer->GetAutoSetTrackDefaults()) { auto TransformSection = Cast<UMovieScene3DTransformSection>(NewSection); FVector Location = Actor.GetActorLocation(); FRotator Rotation = Actor.GetActorRotation(); FVector Scale = Actor.GetActorScale(); if (USceneComponent* SceneComponent = Cast<USceneComponent>(InComponent)) { FTransform ActorRelativeTransform = SceneComponent->GetRelativeTransform(); Location = ActorRelativeTransform.GetTranslation(); Rotation = ActorRelativeTransform.GetRotation().Rotator(); Scale = ActorRelativeTransform.GetScale3D(); } TArrayView<FMovieSceneDoubleChannel*> DoubleChannels = TransformSection->GetChannelProxy().GetChannels<FMovieSceneDoubleChannel>(); DoubleChannels[0]->SetDefault(Location.X); DoubleChannels[1]->SetDefault(Location.Y); DoubleChannels[2]->SetDefault(Location.Z); DoubleChannels[3]->SetDefault(Rotation.Euler().X); DoubleChannels[4]->SetDefault(Rotation.Euler().Y); DoubleChannels[5]->SetDefault(Rotation.Euler().Z); DoubleChannels[6]->SetDefault(Scale.X); DoubleChannels[7]->SetDefault(Scale.Y); DoubleChannels[8]->SetDefault(Scale.Z); } if (GetSequencer()->GetInfiniteKeyAreas()) { NewSection->SetRange(TRange<FFrameNumber>::All()); } };
531 Перебор — for (const FDaySequenceTrackSettings& TrackSettings : GetDefault<UDaySequenceEditorSettings>()->TrackSettings)
533   Объявляет — UClass* MatchingActorClass = TrackSettings.MatchingActorClass.ResolveClass();
535   Если ((MatchingActorClass == nullptr) || !Actor.IsA(MatchingActorClass))
537     Переходит к следующей итерации — continue;
541   Перебор — for (const FSoftClassPath& DefaultTrack : TrackSettings.DefaultTracks)
543     Объявляет — UClass* TrackClass = DefaultTrack.ResolveClass();
546     Перебор — for (const FDaySequenceTrackSettings& ExcludeTrackSettings : GetDefault<UDaySequenceEditorSettings>()->TrackSettings)
548       Объявляет — UClass* ExcludeMatchingActorClass = ExcludeTrackSettings.MatchingActorClass.ResolveClass();
550       Если ((ExcludeMatchingActorClass == nullptr) || !Actor.IsA(ExcludeMatchingActorClass))
552         Переходит к следующей итерации — continue;
555       Перебор — for (const FSoftClassPath& ExcludeDefaultTrack : ExcludeTrackSettings.ExcludeDefaultTracks)
557         Если (ExcludeDefaultTrack == DefaultTrack)
559           Записывает в TrackClass значение nullptr
560           Выходит из ближайшего цикла или switch — break;
565     Если (TrackClass != nullptr)
567       Объявляет — UMovieSceneTrack* NewTrack = MovieScene->FindTrack(TrackClass, Binding);
568       Если (!NewTrack)
570         Записывает в NewTrack значение MovieScene->AddTrack(TrackClass, Binding)
572       Вызывает CreateDefaultTrackSection(NewTrack, Actor.GetRootComponent())
577   Объявляет — TMap<UObject*, TArray<FString> > ExcludePropertyTracksMap;
578   Перебор — for (const FDaySequenceTrackSettings& ExcludeTrackSettings : GetDefault<UDaySequenceEditorSettings>()->TrackSettings)
580     Объявляет — UClass* ExcludeMatchingActorClass = ExcludeTrackSettings.MatchingActorClass.ResolveClass();
582     Если ((ExcludeMatchingActorClass == nullptr) || !Actor.IsA(ExcludeMatchingActorClass))
584       Переходит к следующей итерации — continue;
587     Перебор — for (const FDaySequencePropertyTrackSettings& PropertyTrackSettings : ExcludeTrackSettings.ExcludeDefaultPropertyTracks)
589       Объявляет — UObject* PropertyOwner = &Actor;
592       Объявляет — TArray<FString> ComponentNames;
593       Вызывает PropertyTrackSettings.ComponentPath.ParseIntoArray(ComponentNames, TEXT("."))
595       Перебор — for (const FString& ComponentName : ComponentNames)
597         Записывает в PropertyOwner значение FindObjectFast<UObject>(PropertyOwner, *ComponentName)
599         Если (PropertyOwner == nullptr)
601           Переходит к следующей итерации — continue;
605       Если (PropertyOwner)
607         Объявляет — TArray<FString> PropertyNames;
608         Вызывает PropertyTrackSettings.PropertyPath.ParseIntoArray(PropertyNames, TEXT("."))
610         Вызывает ExcludePropertyTracksMap.Add(PropertyOwner, PropertyNames)
616   Перебор — for (const FDaySequencePropertyTrackSettings& PropertyTrackSettings : TrackSettings.DefaultPropertyTracks)
618     Объявляет — TSharedRef<FPropertyPath> PropertyPath = FPropertyPath::CreateEmpty();
619     Объявляет — UObject* PropertyOwner = &Actor;
622     Объявляет — TArray<FString> ComponentNames;
623     Вызывает PropertyTrackSettings.ComponentPath.ParseIntoArray(ComponentNames, TEXT("."))
625     Перебор — for (const FString& ComponentName : ComponentNames)
627       Записывает в PropertyOwner значение FindObjectFast<UObject>(PropertyOwner, *ComponentName)
629       Если (PropertyOwner == nullptr)
631         Завершает вызов без значения
635     Объявляет — UStruct* PropertyOwnerClass = PropertyOwner->GetClass();
638     Объявляет — TArray<FString> PropertyNames;
639     Вызывает PropertyTrackSettings.PropertyPath.ParseIntoArray(PropertyNames, TEXT("."))
641     Объявляет — bool bReplaceWithTransformTrack = false;
642     Перебор — for (const FString& PropertyName : PropertyNames)
645       Если (ExcludePropertyTracksMap.Contains(PropertyOwner) && ExcludePropertyTracksMap[PropertyOwner].Contains(PropertyName))
647         Записывает в PropertyPath значение FPropertyPath::CreateEmpty()
648         Выходит из ближайшего цикла или switch — break;
651       Объявляет — FProperty* Property = PropertyOwnerClass->FindPropertyByName(*PropertyName);
653       Если (Property != nullptr)
655         Вызывает PropertyPath->AddProperty(FPropertyInfo(Property))
658         Если (PropertyOwner->IsA(USceneComponent::StaticClass()) && (PropertyName == TEXT("RelativeLocation") || PropertyName == TEXT("RelativeRotation") || PropertyName == TEXT("RelativeScale3D")))
661           Записывает в bReplaceWithTransformTrack значение true
662           Выходит из ближайшего цикла или switch — break;
666       Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(Property);
668       Если (StructProperty != nullptr)
670         Записывает в PropertyOwnerClass значение StructProperty->Struct
671         Переходит к следующей итерации — continue;
674       Объявляет — FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property);
676       Если (ObjectProperty != nullptr)
678         Записывает в PropertyOwnerClass значение ObjectProperty->PropertyClass
679         Переходит к следующей итерации — continue;
682       Выходит из ближайшего цикла или switch — break;
685     Если (bReplaceWithTransformTrack)
687       Объявляет — FGuid ComponentBinding = Sequencer->GetHandleToObject(PropertyOwner);
688       Объявляет — UClass* TrackClass = UMovieScene3DTransformTrack::StaticClass();
689       Объявляет — UMovieSceneTrack* NewTrack = MovieScene->FindTrack(TrackClass, ComponentBinding);
690       Если (!NewTrack)
692         Записывает в NewTrack значение MovieScene->AddTrack(TrackClass, ComponentBinding)
693         Вызывает CreateDefaultTrackSection(NewTrack, PropertyOwner)
695       Переходит к следующей итерации — continue;
698     Если (!Sequencer->CanKeyProperty(FCanKeyPropertyParams(PropertyOwner->GetClass(), *PropertyPath)))
700       Переходит к следующей итерации — continue;
704     Объявляет — FKeyPropertyParams KeyPropertyParams(TArrayBuilder<UObject*>().Add(PropertyOwner), *PropertyPath, ESequencerKeyMode::ManualKey);
706     Вызывает Sequencer->KeyProperty(KeyPropertyParams)
```

<a id="sym-231237"></a>

## FDaySequenceEditorToolkit::AddDefaultTracksForActor::__anonc8adb4a50702

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.cpp, строка 467 · function

```
FDaySequenceEditorToolkit::AddDefaultTracksForActor::__anonc8adb4a50702(UMovieSceneTrack* InNewTrack, UObject* InComponent)
```

Лямбда AST · строки 467–528

```
466 Захват лямбды — [this, &Actor]
469 Если (!InNewTrack)
471   Завершает вызов без значения
474 Ветка препроцессора — #if WITH_EDITORONLY_DATA
475   Если (!InNewTrack->SupportsDefaultSections())
477     Завершает вызов без значения
481 Объявляет — UMovieSceneSection* NewSection;
482 Если (InNewTrack->GetAllSections().Num() > 0)
484   Записывает в NewSection значение InNewTrack->GetAllSections()[0]
486 Иначе
488   Записывает в NewSection значение InNewTrack->CreateNewSection()
489   Вызывает InNewTrack->AddSection(*NewSection)
493 Если (InNewTrack->IsA(UMovieScene3DTransformTrack::StaticClass()) && Sequencer->GetAutoSetTrackDefaults())
495   Объявляет — auto TransformSection = Cast<UMovieScene3DTransformSection>(NewSection);
497   Объявляет — FVector Location = Actor.GetActorLocation();
498   Объявляет — FRotator Rotation = Actor.GetActorRotation();
499   Объявляет — FVector Scale = Actor.GetActorScale();
501   Если (USceneComponent* SceneComponent = Cast<USceneComponent>(InComponent))
503     Объявляет — FTransform ActorRelativeTransform = SceneComponent->GetRelativeTransform();
505     Записывает в Location значение ActorRelativeTransform.GetTranslation()
506     Записывает в Rotation значение ActorRelativeTransform.GetRotation().Rotator()
507     Записывает в Scale значение ActorRelativeTransform.GetScale3D()
510   Объявляет — TArrayView<FMovieSceneDoubleChannel*> DoubleChannels = TransformSection->GetChannelProxy().GetChannels<FMovieSceneDoubleChannel>();
511   Вызывает DoubleChannels[0]->SetDefault(Location.X)
512   Вызывает DoubleChannels[1]->SetDefault(Location.Y)
513   Вызывает DoubleChannels[2]->SetDefault(Location.Z)
515   Вызывает DoubleChannels[3]->SetDefault(Rotation.Euler().X)
516   Вызывает DoubleChannels[4]->SetDefault(Rotation.Euler().Y)
517   Вызывает DoubleChannels[5]->SetDefault(Rotation.Euler().Z)
519   Вызывает DoubleChannels[6]->SetDefault(Scale.X)
520   Вызывает DoubleChannels[7]->SetDefault(Scale.Y)
521   Вызывает DoubleChannels[8]->SetDefault(Scale.Z)
524 Если (GetSequencer()->GetInfiniteKeyAreas())
526   Вызывает NewSection->SetRange(TRange<FFrameNumber>::All())
```

<a id="sym-231238"></a>

## FDaySequenceEditorToolkit::OnSequencerReceivedFocus

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.cpp, строка 715 · function

```
void FDaySequenceEditorToolkit::OnSequencerReceivedFocus()
```

AST · строки 715–721

```
717 Если (Sequencer.IsValid())
719   Вызывает FLevelEditorSequencerIntegration::Get().OnSequencerReceivedFocus(Sequencer.ToSharedRef())
```

<a id="sym-231239"></a>

## FDaySequenceEditorToolkit::OnInitToolMenuContext

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.cpp, строка 723 · function

```
void FDaySequenceEditorToolkit::OnInitToolMenuContext(FToolMenuContext & MenuContext)
```

AST · строки 723–728

```
725 Объявляет — UDaySequenceEditorMenuContext* DaySequenceEditorMenuContext = NewObject<UDaySequenceEditorMenuContext>();
726 Записывает в DaySequenceEditorMenuContext->Toolkit значение SharedThis(this)
727 Вызывает MenuContext.AddObject(DaySequenceEditorMenuContext)
```

<a id="sym-231240"></a>

## FDaySequenceEditorToolkit::HandleActorAddedToSequencer

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.cpp, строка 731 · function

```
void FDaySequenceEditorToolkit::HandleActorAddedToSequencer(AActor * Actor,const FGuid Binding)
```

Передаёт управление AddDefaultTracksForActor с аргументами *Actor, Binding. Сам вызов записан как отдельная инструкция.

AST · строки 731–734

```
733 Вызывает AddDefaultTracksForActor(*Actor, Binding)
```

<a id="sym-231241"></a>

## FDaySequenceEditorToolkit::HandleMapChanged

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.cpp, строка 736 · function

```
void FDaySequenceEditorToolkit::HandleMapChanged(class UWorld * NewWorld,EMapChangeType MapChangeType)
```

AST · строки 736–746

```
739 Если ( ( MapChangeType == EMapChangeType::LoadMap || MapChangeType == EMapChangeType::NewMap || MapChangeType == EMapChangeType::TearDownWorld) )
741   Вызывает Sequencer->GetSpawnRegister().CleanUp(*Sequencer)
742   Вызывает CloseWindow(EAssetEditorCloseReason::AssetUnloadingOrInvalid)
744   Вызывает OnToolkitPostMapChanged().Broadcast()
```

<a id="sym-231242"></a>

## FDaySequenceEditorToolkit::HandleTabManagerSpawnTab

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.cpp, строка 749 · function

```
TSharedRef<SDockTab> FDaySequenceEditorToolkit::HandleTabManagerSpawnTab(const FSpawnTabArgs & Args)
```

AST · строки 749–765

```
751 Объявляет — TSharedPtr<SWidget> TabWidget = SNullWidget::NullWidget;
753 Если (Args.GetTabId() == SequencerMainTabId)
755   Записывает в TabWidget значение Sequencer->GetSequencerWidget()
758 Возвращает SNew(SDockTab) .Label(LOCTEXT("SequencerMainTitle", "Sequencer")) .TabColorScale(GetTabColorScale()) .TabRole(ETabRole::PanelTab) [ TabWidget.ToSharedRef() ]
```

<a id="sym-231243"></a>

## FDaySequenceEditorToolkit::OnClose

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.cpp, строка 767 · function

```
void FDaySequenceEditorToolkit::OnClose()
```

AST · строки 767–773

```
770 Записывает в DaySequence значение nullptr
771 Вызывает OpenToolkits.Remove(this)
772 Вызывает OnClosed().Broadcast(*this)
```

<a id="sym-231244"></a>

## FDaySequenceEditorToolkit::CanFindInContentBrowser

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.cpp, строка 775 · function

```
bool FDaySequenceEditorToolkit::CanFindInContentBrowser() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 775–779

```
778 Возвращает false
```

<a id="sym-231245"></a>

## FDaySequenceEditorToolkit::OnGlobalTimeChanged

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.cpp, строка 781 · function

```
void FDaySequenceEditorToolkit::OnGlobalTimeChanged()
```

AST · строки 781–798

```
785 Если (ADaySequenceActor* DayActor = RootActor ? RootActor : PreviewActor)
789   Объявляет — const FFrameNumber LowerBound = Sequencer->GetRootMovieSceneSequence()->GetMovieScene()->GetPlaybackRange().GetLowerBoundValue();
790   Объявляет — const FFrameNumber UpperBound = Sequencer->GetRootMovieSceneSequence()->GetMovieScene()->GetPlaybackRange().GetUpperBoundValue();
791   Объявляет — const int32 Range = UpperBound.Value - LowerBound.Value;
792   Объявляет — const int32 CurrentTimeOffset = Sequencer->GetGlobalTime().Time.FrameNumber.Value - LowerBound.Value;
793   Объявляет — const float NormalizedTime = static_cast<float>(CurrentTimeOffset) / Range;
795   Объявляет — const float GameTimeHours = NormalizedTime * DayActor->GetDayLength();
796   Вызывает DayActor->ConditionalSetTimeOfDayPreview(GameTimeHours)
```

<a id="sym-231246"></a>

## FDaySequenceEditorToolkit::FDaySequenceEditorToolkit

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.h, строка 40 · prototype

```
FDaySequenceEditorToolkit::FDaySequenceEditorToolkit(const TSharedRef<ISlateStyle> & InStyle)
```

[Разбор связанной реализации](symbols-0232.md#sym-231221)

Комментарий исходника

```
Creates and initializes a new instance.

@param InStyle The style set to use.
```

<a id="sym-231247"></a>

## FDaySequenceEditorToolkit::~FDaySequenceEditorToolkit

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.h, строка 43 · prototype

```
FDaySequenceEditorToolkit::~FDaySequenceEditorToolkit()
```

[Разбор связанной реализации](symbols-0232.md#sym-231222)

Комментарий исходника

```
Virtual destructor
```

<a id="sym-231248"></a>

## FDaySequenceEditorToolkit::IterateOpenToolkits

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.h, строка 48 · prototype

```
void FDaySequenceEditorToolkit::IterateOpenToolkits(TFunctionRef<bool (FDaySequenceEditorToolkit &)> Iter)
```

[Разбор связанной реализации](symbols-0232.md#sym-231211)

Комментарий исходника

```
Iterate all open Day sequence editor toolkits
```

<a id="sym-231249"></a>

## FDaySequenceEditorToolkit::CloseOpenToolkits

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.h, строка 51 · prototype

```
void FDaySequenceEditorToolkit::CloseOpenToolkits(TFunctionRef<bool (FDaySequenceEditorToolkit &)> Iter)
```

[Разбор связанной реализации](symbols-0232.md#sym-231212)

Комментарий исходника

```
Iterates over the open toolkits and closes them if Iter returns true.
```

<a id="sym-231250"></a>

## FDaySequenceEditorToolkit::HasOpenSequenceEditorToolkits

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.h, строка 54 · prototype

```
bool FDaySequenceEditorToolkit::HasOpenSequenceEditorToolkits()
```

[Разбор связанной реализации](symbols-0232.md#sym-231213)

Комментарий исходника

```
@return true if any open toolkits are hosted by the sequence editor.
```

<a id="sym-231251"></a>

## FDaySequenceEditorToolkit::HasOpenActorPreviewToolkits

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.h, строка 57 · prototype

```
bool FDaySequenceEditorToolkit::HasOpenActorPreviewToolkits()
```

[Разбор связанной реализации](symbols-0232.md#sym-231215)

Комментарий исходника

```
@return true if any open toolkits are actor preview.
```

<a id="sym-231252"></a>

## FDaySequenceEditorToolkit::DECLARE_EVENT_OneParam

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.h, строка 60 · prototype

```
FDaySequenceEditorToolkit::DECLARE_EVENT_OneParam(FDaySequenceEditorToolkit,FDaySequenceEditorToolkitOpened,FDaySequenceEditorToolkit &)
```

Явное объявление · строки 60–60

```
Объявляет событие. Аргументы объявления — (FDaySequenceEditorToolkit,FDaySequenceEditorToolkitOpened,FDaySequenceEditorToolkit &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-231253"></a>

## FDaySequenceEditorToolkit::OnOpened

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.h, строка 61 · prototype

```
FDaySequenceEditorToolkitOpened & FDaySequenceEditorToolkit::OnOpened()
```

[Разбор связанной реализации](symbols-0232.md#sym-231217)

<a id="sym-231254"></a>

## FDaySequenceEditorToolkit::DECLARE_EVENT_OneParam

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.h, строка 64 · prototype

```
FDaySequenceEditorToolkit::DECLARE_EVENT_OneParam(FDaySequenceEditorToolkit,FDaySequenceEditorToolkitClosed,FDaySequenceEditorToolkit &)
```

Явное объявление · строки 64–64

```
Объявляет событие. Аргументы объявления — (FDaySequenceEditorToolkit,FDaySequenceEditorToolkitClosed,FDaySequenceEditorToolkit &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-231255"></a>

## FDaySequenceEditorToolkit::OnClosed

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.h, строка 65 · prototype

```
FDaySequenceEditorToolkitClosed & FDaySequenceEditorToolkit::OnClosed()
```

[Разбор связанной реализации](symbols-0232.md#sym-231218)

<a id="sym-231256"></a>

## FDaySequenceEditorToolkit::DECLARE_EVENT_OneParam

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.h, строка 68 · prototype

```
FDaySequenceEditorToolkit::DECLARE_EVENT_OneParam(FDaySequenceEditorToolkit,FDaySequenceEditorToolkitDestroyed,FDaySequenceEditorToolkit &)
```

Явное объявление · строки 68–68

```
Объявляет событие. Аргументы объявления — (FDaySequenceEditorToolkit,FDaySequenceEditorToolkitDestroyed,FDaySequenceEditorToolkit &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-231257"></a>

## FDaySequenceEditorToolkit::OnDestroyed

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.h, строка 69 · prototype

```
FDaySequenceEditorToolkitDestroyed & FDaySequenceEditorToolkit::OnDestroyed()
```

[Разбор связанной реализации](symbols-0232.md#sym-231219)

<a id="sym-231258"></a>

## FDaySequenceEditorToolkit::DECLARE_EVENT

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.h, строка 72 · prototype

```
FDaySequenceEditorToolkit::DECLARE_EVENT(FDaySequenceEditorToolkit,FDaySequenceEditorToolkitPostMapChanged)
```

Явное объявление · строки 72–72

```
Объявляет событие. Аргументы объявления — (FDaySequenceEditorToolkit,FDaySequenceEditorToolkitPostMapChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-231259"></a>

## FDaySequenceEditorToolkit::OnToolkitPostMapChanged

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.h, строка 73 · prototype

```
FDaySequenceEditorToolkitPostMapChanged & FDaySequenceEditorToolkit::OnToolkitPostMapChanged()
```

[Разбор связанной реализации](symbols-0232.md#sym-231220)

<a id="sym-231260"></a>

## FDaySequenceEditorToolkit::Initialize

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.h, строка 84 · prototype

```
void FDaySequenceEditorToolkit::Initialize(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UDaySequence * InDaySequence)
```

[Разбор связанной реализации](symbols-0232.md#sym-231223)

Комментарий исходника

```
Initialize this asset editor.

@param Mode Asset editing mode for this editor (standalone or world-centric).
@param InitToolkitHost When Mode is WorldCentric, this is the level editor instance to spawn this editor within.
@param InDaySequence The animation to edit.
```

<a id="sym-231261"></a>

## FDaySequenceEditorToolkit::InitializeActorPreview

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.h, строка 89 · prototype

```
void FDaySequenceEditorToolkit::InitializeActorPreview(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,ADaySequenceActor * InDayActor)
```

[Разбор связанной реализации](symbols-0232.md#sym-231225)

Комментарий исходника

```
Initialize a read-only asset editor for previewing a DaySequenceActor.
```

<a id="sym-231262"></a>

## FDaySequenceEditorToolkit::IsActive

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.h, строка 92 · function

```
bool FDaySequenceEditorToolkit::IsActive() const
```

Результат определяет оператор != для левого операнда DaySequence и правого операнда nullptr.

AST · строки 92–96

```
95 Возвращает DaySequence != nullptr
```

<a id="sym-231263"></a>

## FDaySequenceEditorToolkit::IsActorPreview

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.h, строка 99 · function

```
bool FDaySequenceEditorToolkit::IsActorPreview() const
```

Результат определяет оператор != для левого операнда PreviewActor и правого операнда nullptr.

AST · строки 99–102

```
101 Возвращает PreviewActor != nullptr
```

<a id="sym-231264"></a>

## FDaySequenceEditorToolkit::GetSequencer

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.h, строка 109 · function

```
TSharedPtr<ISequencer> FDaySequenceEditorToolkit::GetSequencer() const
```

AST · строки 109–112

```
111 Возвращает Sequencer
```

<a id="sym-231265"></a>

## FDaySequenceEditorToolkit::AddReferencedObjects

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.h, строка 117 · function

```
void FDaySequenceEditorToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами DaySequence. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает Collector.AddReferencedObject(DaySequence)
```

<a id="sym-231266"></a>

## FDaySequenceEditorToolkit::GetReferencerName

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.h, строка 121 · function

```
FString FDaySequenceEditorToolkit::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FDaySequenceEditorToolkit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает TEXT("FDaySequenceEditorToolkit")
```

<a id="sym-231267"></a>

## FDaySequenceEditorToolkit::OnClose

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.h, строка 126 · prototype

```
void FDaySequenceEditorToolkit::OnClose()
```

[Разбор связанной реализации](symbols-0232.md#sym-231243)

<a id="sym-231268"></a>

## FDaySequenceEditorToolkit::CanFindInContentBrowser

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.h, строка 127 · prototype

```
bool FDaySequenceEditorToolkit::CanFindInContentBrowser() const
```

[Разбор связанной реализации](symbols-0232.md#sym-231244)

<a id="sym-231269"></a>

## FDaySequenceEditorToolkit::CanSaveAsset

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.h, строка 128 · function

```
bool FDaySequenceEditorToolkit::CanSaveAsset() const
```

AST · строки 128–128

```
128 Возвращает !IsActorPreview()
```

<a id="sym-231270"></a>

## FDaySequenceEditorToolkit::CanSaveAssetAs

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.h, строка 129 · function

```
bool FDaySequenceEditorToolkit::CanSaveAssetAs() const
```

AST · строки 129–129

```
129 Возвращает !IsActorPreview()
```

<a id="sym-231271"></a>

## FDaySequenceEditorToolkit::GetBaseToolkitName

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.h, строка 135 · prototype

```
FText FDaySequenceEditorToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0232.md#sym-231229)

<a id="sym-231272"></a>

## FDaySequenceEditorToolkit::GetToolkitFName

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.h, строка 136 · prototype

```
FName FDaySequenceEditorToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0232.md#sym-231230)

<a id="sym-231273"></a>

## FDaySequenceEditorToolkit::GetWorldCentricTabColorScale

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.h, строка 137 · prototype

```
FLinearColor FDaySequenceEditorToolkit::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0232.md#sym-231231)

<a id="sym-231274"></a>

## FDaySequenceEditorToolkit::GetWorldCentricTabPrefix

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.h, строка 138 · prototype

```
FString FDaySequenceEditorToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0232.md#sym-231232)

<a id="sym-231275"></a>

## FDaySequenceEditorToolkit::GetTabSuffix

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.h, строка 139 · prototype

```
FText FDaySequenceEditorToolkit::GetTabSuffix() const
```

[Разбор связанной реализации](symbols-0232.md#sym-231233)

<a id="sym-231276"></a>

## FDaySequenceEditorToolkit::IncludeAssetInRestoreOpenAssetsPrompt

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.h, строка 142 · function

```
bool FDaySequenceEditorToolkit::IncludeAssetInRestoreOpenAssetsPrompt() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 142–142

```
142 Возвращает false
```

<a id="sym-231277"></a>

## FDaySequenceEditorToolkit::AddDefaultTracksForActor

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.h, строка 147 · prototype

```
void FDaySequenceEditorToolkit::AddDefaultTracksForActor(AActor & Actor,const FGuid Binding)
```

[Разбор связанной реализации](symbols-0232.md#sym-231236)

Комментарий исходника

```
Add default movie scene tracks for the given actor.
```

<a id="sym-231278"></a>

## FDaySequenceEditorToolkit::OnSequencerReceivedFocus

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.h, строка 150 · prototype

```
void FDaySequenceEditorToolkit::OnSequencerReceivedFocus()
```

[Разбор связанной реализации](symbols-0232.md#sym-231238)

Комментарий исходника

```
Called whenever sequencer has received focus
```

<a id="sym-231279"></a>

## FDaySequenceEditorToolkit::OnInitToolMenuContext

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.h, строка 153 · prototype

```
void FDaySequenceEditorToolkit::OnInitToolMenuContext(FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-0232.md#sym-231239)

Комментарий исходника

```
Called whenever sequencer in initializing tool menu context
```

<a id="sym-231280"></a>

## FDaySequenceEditorToolkit::InitializeInternal

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.h, строка 156 · prototype

```
void FDaySequenceEditorToolkit::InitializeInternal(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,const FSequencerInitParams & SequencerInitParams,TSharedRef<FDaySequenceEditorSpawnRegister> & SpawnRegister)
```

[Разбор связанной реализации](symbols-0232.md#sym-231227)

<a id="sym-231281"></a>

## FDaySequenceEditorToolkit::ExtendSequencerToolbar

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.h, строка 162 · prototype

```
void FDaySequenceEditorToolkit::ExtendSequencerToolbar(FName InToolMenuName)
```

[Разбор связанной реализации](symbols-0232.md#sym-231234)

<a id="sym-231282"></a>

## FDaySequenceEditorToolkit::HandleMapChanged

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.h, строка 165 · prototype

```
void FDaySequenceEditorToolkit::HandleMapChanged(UWorld * NewWorld,EMapChangeType MapChangeType)
```

[Разбор связанной реализации](symbols-0232.md#sym-231241)

Комментарий исходника

```
Callback for map changes.
```

<a id="sym-231283"></a>

## FDaySequenceEditorToolkit::HandleMenuExtensibilityGetExtender

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.h, строка 168 · prototype

```
TSharedRef<FExtender> FDaySequenceEditorToolkit::HandleMenuExtensibilityGetExtender(const TSharedRef<FUICommandList> CommandList,const TArray<UObject * > ContextSensitiveObjects)
```

Комментарий исходника

```
Callback for the menu extensibility manager.
```

<a id="sym-231284"></a>

## FDaySequenceEditorToolkit::HandleTabManagerSpawnTab

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.h, строка 171 · prototype

```
TSharedRef<SDockTab> FDaySequenceEditorToolkit::HandleTabManagerSpawnTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0232.md#sym-231242)

Комментарий исходника

```
Callback for spawning tabs.
```

<a id="sym-231285"></a>

## FDaySequenceEditorToolkit::HandleActorAddedToSequencer

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.h, строка 174 · prototype

```
void FDaySequenceEditorToolkit::HandleActorAddedToSequencer(AActor * Actor,const FGuid Binding)
```

[Разбор связанной реализации](symbols-0232.md#sym-231240)

Комментарий исходника

```
Callback for actor added to sequencer.
```

<a id="sym-231286"></a>

## FDaySequenceEditorToolkit::OnGlobalTimeChanged

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceEditorToolkit.h, строка 177 · prototype

```
void FDaySequenceEditorToolkit::OnGlobalTimeChanged()
```

[Разбор связанной реализации](symbols-0232.md#sym-231245)

Комментарий исходника

```
Callback for keeping Day Sequence Actor preview time correct when editing a day sequence asset.
```

<a id="sym-231287"></a>

## UDaySequenceFactoryNew::UDaySequenceFactoryNew

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceFactoryNew.cpp, строка 16 · function

```
UDaySequenceFactoryNew::UDaySequenceFactoryNew()
```

AST · строки 16–21

```
18 Записывает в bCreateNew значение true
19 Записывает в bEditAfterNew значение true
20 Записывает в SupportedClass значение UDaySequence::StaticClass()
```

<a id="sym-231288"></a>

## UDaySequenceFactoryNew::FactoryCreateNew

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceFactoryNew.cpp, строка 24 · function

```
UObject * UDaySequenceFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 24–36

```
26 Объявляет — UDaySequence* NewDaySequence = NewObject<UDaySequence>(InParent, Name, Flags|RF_Transactional);
27 Вызывает NewDaySequence->Initialize()
30 Объявляет — const UMovieSceneToolsProjectSettings* ProjectSettings = GetDefault<UMovieSceneToolsProjectSettings>();
31 Объявляет — const FFrameRate TickResolution = NewDaySequence->GetMovieScene()->GetTickResolution();
32 Вызывает NewDaySequence->GetMovieScene()->SetPlaybackRange((ProjectSettings->DefaultStartTime*TickResolution).FloorToFrame(), (ProjectSettings->DefaultDuration*TickResolution).FloorToFrame().Value)
34 Вызывает AddDefaultBindings(NewDaySequence)
35 Возвращает NewDaySequence
```

<a id="sym-231289"></a>

## UDaySequenceFactoryNew::ShouldShowInNewMenu

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceFactoryNew.cpp, строка 39 · function

```
bool UDaySequenceFactoryNew::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–42

```
41 Возвращает true
```

<a id="sym-231290"></a>

## UDaySequenceFactoryNew::AddDefaultBindings

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceFactoryNew.cpp, строка 44 · function

```
void UDaySequenceFactoryNew::AddDefaultBindings(UDaySequence * NewDaySequence)
```

AST · строки 44–53

```
46 Объявляет — static const FString DefaultBindingName = LOCTEXT("DefaultBindingName", "Root Day Sequence Actor").ToString();
48 Объявляет — UMovieScene* MovieScene = NewDaySequence->GetMovieScene();
51 Объявляет — FGuid PossessableGuid = MovieScene->AddPossessable(DefaultBindingName, ADaySequenceActor::StaticClass());
52 Вызывает NewDaySequence->AddDefaultBinding(PossessableGuid)
```

<a id="sym-231291"></a>

## UDaySequenceFactoryNew::UDaySequenceFactoryNew

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceFactoryNew.h, строка 17 · prototype

```
UDaySequenceFactoryNew::UDaySequenceFactoryNew()
```

[Разбор связанной реализации](symbols-0232.md#sym-231287)

<a id="sym-231292"></a>

## UDaySequenceFactoryNew::FactoryCreateNew

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceFactoryNew.h, строка 20 · prototype

```
UObject * UDaySequenceFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0232.md#sym-231288)

Комментарий исходника

```
UFactory Interface
```

<a id="sym-231293"></a>

## UDaySequenceFactoryNew::ShouldShowInNewMenu

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceFactoryNew.h, строка 21 · prototype

```
bool UDaySequenceFactoryNew::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0232.md#sym-231289)

<a id="sym-231294"></a>

## UDaySequenceFactoryNew::AddDefaultBindings

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceFactoryNew.h, строка 25 · prototype

```
void UDaySequenceFactoryNew::AddDefaultBindings(UDaySequence * NewDaySequence)
```

[Разбор связанной реализации](symbols-0232.md#sym-231290)

<a id="sym-231295"></a>

## SDaySequenceContextPicker::DECLARE_DELEGATE_OneParam

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.cpp, строка 31 · prototype

```
SDaySequenceContextPicker::DECLARE_DELEGATE_OneParam(FOnSetPlaybackContext,ADaySequenceActor *)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSetPlaybackContext,ADaySequenceActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-231296"></a>

## SDaySequenceContextPicker::SLATE_BEGIN_ARGS

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.cpp, строка 33 · function

```
SDaySequenceContextPicker::SLATE_BEGIN_ARGS(SDaySequenceContextPicker)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-231297"></a>

## SDaySequenceContextPicker::SLATE_ATTRIBUTE

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.cpp, строка 36 · prototype

```
SDaySequenceContextPicker::SLATE_ATTRIBUTE(UDaySequence *,Owner)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Attribute for retrieving the bound Day sequence
```

<a id="sym-231298"></a>

## SDaySequenceContextPicker::BuildWorldPickerMenu

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.cpp, строка 50 · prototype

```
TSharedRef<SWidget> SDaySequenceContextPicker::BuildWorldPickerMenu()
```

[Разбор связанной реализации](symbols-0232.md#sym-231327)

<a id="sym-231299"></a>

## SDaySequenceContextPicker::GetContextDescription

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.cpp, строка 52 · prototype

```
FText SDaySequenceContextPicker::GetContextDescription(const ADaySequenceActor * Context)
```

[Разбор связанной реализации](symbols-0232.md#sym-231325)

<a id="sym-231300"></a>

## SDaySequenceContextPicker::GetWorldDescription

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.cpp, строка 53 · prototype

```
FText SDaySequenceContextPicker::GetWorldDescription(const UWorld * World)
```

[Разбор связанной реализации](symbols-0232.md#sym-231326)

<a id="sym-231301"></a>

## SDaySequenceContextPicker::GetCurrentContextText

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.cpp, строка 55 · function

```
FText SDaySequenceContextPicker::GetCurrentContextText() const
```

AST · строки 55–59

```
57 Объявляет — const ADaySequenceActor* CurrentContext = PlaybackContextAttribute.Get();
58 Возвращает GetContextDescription(CurrentContext)
```

<a id="sym-231302"></a>

## SDaySequenceContextPicker::GetBorderBrush

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.cpp, строка 61 · function

```
const FSlateBrush * SDaySequenceContextPicker::GetBorderBrush() const
```

AST · строки 61–76

```
63 Объявляет — const ADaySequenceActor* CurrentContext = PlaybackContextAttribute.Get();
64 Если (CurrentContext)
66   Объявляет — UWorld* CurrentWorld = CurrentContext->GetWorld();
67   Вызывает check(CurrentWorld)
69   Если (CurrentWorld->WorldType == EWorldType::PIE)
71     Возвращает GEditor->bIsSimulatingInEditor ? FAppStyle::GetBrush("LevelViewport.StartingSimulateBorder") : FAppStyle::GetBrush("LevelViewport.StartingPlayInEditorBorder")
75 Возвращает FStyleDefaults::GetNoBrush()
```

<a id="sym-231303"></a>

## SDaySequenceContextPicker::ToggleAutoPIE

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.cpp, строка 78 · function

```
void SDaySequenceContextPicker::ToggleAutoPIE() const
```

AST · строки 78–85

```
80 Объявляет — UDaySequenceEditorSettings* Settings = GetMutableDefault<UDaySequenceEditorSettings>();
81 Записывает в Settings->bAutoBindToPIE значение !Settings->bAutoBindToPIE
82 Вызывает Settings->SaveConfig()
84 Вызывает OnSetPlaybackContextEvent.ExecuteIfBound(nullptr)
```

<a id="sym-231304"></a>

## SDaySequenceContextPicker::IsAutoPIEChecked

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.cpp, строка 87 · function

```
bool SDaySequenceContextPicker::IsAutoPIEChecked() const
```

AST · строки 87–90

```
89 Возвращает GetDefault<UDaySequenceEditorSettings>()->bAutoBindToPIE
```

<a id="sym-231305"></a>

## SDaySequenceContextPicker::ToggleAutoSimulate

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.cpp, строка 92 · function

```
void SDaySequenceContextPicker::ToggleAutoSimulate() const
```

AST · строки 92–99

```
94 Объявляет — UDaySequenceEditorSettings* Settings = GetMutableDefault<UDaySequenceEditorSettings>();
95 Записывает в Settings->bAutoBindToSimulate значение !Settings->bAutoBindToSimulate
96 Вызывает Settings->SaveConfig()
98 Вызывает OnSetPlaybackContextEvent.ExecuteIfBound(nullptr)
```

<a id="sym-231306"></a>

## SDaySequenceContextPicker::IsAutoSimulateChecked

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.cpp, строка 101 · function

```
bool SDaySequenceContextPicker::IsAutoSimulateChecked() const
```

AST · строки 101–104

```
103 Возвращает GetDefault<UDaySequenceEditorSettings>()->bAutoBindToSimulate
```

<a id="sym-231307"></a>

## SDaySequenceContextPicker::OnSetPlaybackContext

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.cpp, строка 106 · function

```
void SDaySequenceContextPicker::OnSetPlaybackContext(TWeakObjectPtr<ADaySequenceActor> InContext)
```

AST · строки 106–112

```
108 Если (ADaySequenceActor* NewContext = InContext.Get())
110   Вызывает OnSetPlaybackContextEvent.ExecuteIfBound(NewContext)
```

<a id="sym-231308"></a>

## SDaySequenceContextPicker::IsCurrentPlaybackContext

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.cpp, строка 114 · function

```
bool SDaySequenceContextPicker::IsCurrentPlaybackContext(TWeakObjectPtr<ADaySequenceActor> InContext)
```

AST · строки 114–118

```
116 Объявляет — ADaySequenceActor* Context = PlaybackContextAttribute.Get();
117 Возвращает (InContext == Context)
```

<a id="sym-231309"></a>

## UE::MovieScene::FindDaySequenceActors

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.cpp, строка 134 · function

```
void UE::MovieScene::FindDaySequenceActors(const UWorld * InWorld,const UDaySequence * InDaySequence,TArray<ADaySequenceActor * > & OutActors)
```

AST · строки 134–160

```
136 Объявляет — ADaySequenceActor* Fallback = nullptr;
138 Перебор — for (const ULevel* Level : InWorld->GetLevels())
140   Перебор — for (AActor* Actor : Level->Actors)
142     Объявляет — ADaySequenceActor* DayActor = Cast<ADaySequenceActor>(Actor);
143     Если (!DayActor)
145       Переходит к следующей итерации — continue;
148     Записывает в Fallback значение DayActor
149     Если (DayActor->GetRootSequence() == InDaySequence || DayActor->ContainsDaySequence(InDaySequence))
151       Вызывает OutActors.Add(DayActor)
156 Если (OutActors.Num() == 0 && Fallback != nullptr)
158   Вызывает OutActors.Add(Fallback)
```

<a id="sym-231310"></a>

## FDaySequencePlaybackContext::FDaySequencePlaybackContext

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.cpp, строка 165 · function

```
FDaySequencePlaybackContext::FDaySequencePlaybackContext(UDaySequence * InDaySequence)
```

AST · строки 165–180

```
166 Инициализирует — : DaySequence(InDaySequence)
168 Вызывает FEditorDelegates::MapChange.AddRaw(this, &FDaySequencePlaybackContext::OnMapChange)
169 Вызывает FEditorDelegates::PreBeginPIE.AddRaw(this, &FDaySequencePlaybackContext::OnPieEvent)
170 Вызывает FEditorDelegates::BeginPIE.AddRaw(this, &FDaySequencePlaybackContext::OnPieEvent)
171 Вызывает FEditorDelegates::PostPIEStarted.AddRaw(this, &FDaySequencePlaybackContext::OnPieEvent)
172 Вызывает FEditorDelegates::PrePIEEnded.AddRaw(this, &FDaySequencePlaybackContext::OnPieEvent)
173 Вызывает FEditorDelegates::EndPIE.AddRaw(this, &FDaySequencePlaybackContext::OnPieEvent)
175 Если (GEngine)
177   Вызывает GEngine->OnWorldAdded().AddRaw(this, &FDaySequencePlaybackContext::OnWorldListChanged)
178   Вызывает GEngine->OnWorldDestroyed().AddRaw(this, &FDaySequencePlaybackContext::OnWorldListChanged)
```

<a id="sym-231311"></a>

## FDaySequencePlaybackContext::~FDaySequencePlaybackContext

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.cpp, строка 182 · function

```
FDaySequencePlaybackContext::~FDaySequencePlaybackContext()
```

AST · строки 182–196

```
184 Вызывает FEditorDelegates::MapChange.RemoveAll(this)
185 Вызывает FEditorDelegates::PreBeginPIE.RemoveAll(this)
186 Вызывает FEditorDelegates::BeginPIE.RemoveAll(this)
187 Вызывает FEditorDelegates::PostPIEStarted.RemoveAll(this)
188 Вызывает FEditorDelegates::PrePIEEnded.RemoveAll(this)
189 Вызывает FEditorDelegates::EndPIE.RemoveAll(this)
191 Если (GEngine)
193   Вызывает GEngine->OnWorldAdded().RemoveAll(this)
194   Вызывает GEngine->OnWorldDestroyed().RemoveAll(this)
```

<a id="sym-231312"></a>

## FDaySequencePlaybackContext::OnPieEvent

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.cpp, строка 198 · function

```
void FDaySequencePlaybackContext::OnPieEvent(bool)
```

Выполняет присваивание WeakCurrentContext из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 198–201

```
200 Записывает в WeakCurrentContext значение nullptr
```

<a id="sym-231313"></a>

## FDaySequencePlaybackContext::OnMapChange

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.cpp, строка 203 · function

```
void FDaySequencePlaybackContext::OnMapChange(uint32)
```

Выполняет присваивание WeakCurrentContext из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 203–206

```
205 Записывает в WeakCurrentContext значение nullptr
```

<a id="sym-231314"></a>

## FDaySequencePlaybackContext::OnWorldListChanged

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.cpp, строка 208 · function

```
void FDaySequencePlaybackContext::OnWorldListChanged(UWorld *)
```

Выполняет присваивание WeakCurrentContext из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 208–211

```
210 Записывает в WeakCurrentContext значение nullptr
```

<a id="sym-231315"></a>

## FDaySequencePlaybackContext::GetDaySequence

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.cpp, строка 213 · function

```
UDaySequence * FDaySequencePlaybackContext::GetDaySequence() const
```

Возвращает результат DaySequence.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–216

```
215 Возвращает DaySequence.Get()
```

<a id="sym-231316"></a>

## FDaySequencePlaybackContext::GetPlaybackContext

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.cpp, строка 218 · function

```
ADaySequenceActor * FDaySequencePlaybackContext::GetPlaybackContext() const
```

AST · строки 218–222

```
220 Вызывает UpdateCachedContext()
221 Возвращает WeakCurrentContext.Get()
```

<a id="sym-231317"></a>

## FDaySequencePlaybackContext::GetPlaybackContextAsObject

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.cpp, строка 224 · function

```
UObject * FDaySequencePlaybackContext::GetPlaybackContextAsObject() const
```

Возвращает результат GetPlaybackContext без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает GetPlaybackContext()
```

<a id="sym-231318"></a>

## FDaySequencePlaybackContext::GetPlaybackClient

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.cpp, строка 229 · function

```
ADaySequenceActor * FDaySequencePlaybackContext::GetPlaybackClient() const
```

AST · строки 229–233

```
231 Вызывает UpdateCachedContext()
232 Возвращает WeakCurrentContext.Get()
```

<a id="sym-231319"></a>

## FDaySequencePlaybackContext::GetPlaybackClientAsInterface

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.cpp, строка 235 · function

```
IMovieScenePlaybackClient * FDaySequencePlaybackContext::GetPlaybackClientAsInterface() const
```

Возвращает результат GetPlaybackClient без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–238

```
237 Возвращает GetPlaybackClient()
```

<a id="sym-231320"></a>

## FDaySequencePlaybackContext::OverrideWith

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.cpp, строка 240 · function

```
void FDaySequencePlaybackContext::OverrideWith(ADaySequenceActor * InNewContext)
```

Выполняет присваивание WeakCurrentContext из InNewContext. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 240–244

```
243 Записывает в WeakCurrentContext значение InNewContext
```

<a id="sym-231321"></a>

## FDaySequencePlaybackContext::BuildWorldPickerCombo

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.cpp, строка 246 · function

```
TSharedRef<SWidget> FDaySequencePlaybackContext::BuildWorldPickerCombo()
```

AST · строки 246–252

```
248 Возвращает SNew(SDaySequenceContextPicker) .Owner(this, &FDaySequencePlaybackContext::GetDaySequence) .OnGetPlaybackContext(this, &FDaySequencePlaybackContext::GetPlaybackContext) .OnSetPlaybackContext(this, &FDaySequencePlaybackContext::OverrideWith)
```

<a id="sym-231322"></a>

## FDaySequencePlaybackContext::ComputePlaybackContext

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.cpp, строка 254 · function

```
ADaySequenceActor * FDaySequencePlaybackContext::ComputePlaybackContext(const UDaySequence * InDaySequence)
```

AST · строки 254–312

```
256 Объявляет — const UDaySequenceEditorSettings* Settings = GetDefault<UDaySequenceEditorSettings>();
257 Объявляет — IMovieSceneCaptureDialogModule* CaptureDialogModule = FModuleManager::GetModulePtr<IMovieSceneCaptureDialogModule>("MovieSceneCaptureDialog");
261 Объявляет — bool bAllowPlaybackContextBinding = true;
262 Объявляет — IDaySequenceEditorModule* DaySequenceEditorModule = FModuleManager::GetModulePtr<IDaySequenceEditorModule>("DaySequenceEditor");
263 Если (DaySequenceEditorModule)
265   Вызывает DaySequenceEditorModule->OnComputePlaybackContext().Broadcast(bAllowPlaybackContextBinding)
268 Объявляет — UWorld* RecordingWorld = CaptureDialogModule ? CaptureDialogModule->GetCurrentlyRecordingWorld() : nullptr;
271 Объявляет — const bool bIsSimulatingInEditor = GEditor && GEditor->bIsSimulatingInEditor;
272 Объявляет — const bool bIsPIEValid = (!bIsSimulatingInEditor && Settings->bAutoBindToPIE) || ( bIsSimulatingInEditor && Settings->bAutoBindToSimulate);
274 Объявляет — UWorld* EditorWorld = nullptr;
277 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
279   Если (Context.WorldType == EWorldType::PIE)
281     Объявляет — UWorld* ThisWorld = Context.World();
282     Объявляет — const bool bIsServerWorld = (ThisWorld && ThisWorld->GetNetDriver() && ThisWorld->GetNetDriver()->IsServer());
283     Если (bIsPIEValid && bAllowPlaybackContextBinding && RecordingWorld != ThisWorld && !bIsServerWorld)
285       Объявляет — TArray<ADaySequenceActor*> DaySequenceActors;
286       Вызывает UE::MovieScene::FindDaySequenceActors(ThisWorld, InDaySequence, DaySequenceActors)
288       Если (DaySequenceActors.Num() > 0)
290         Возвращает DaySequenceActors[0]
294   Иначе
294     Если (Context.WorldType == EWorldType::Editor)
296       Записывает в EditorWorld значение Context.World()
300 Если (ensure(EditorWorld))
302   Объявляет — TArray<ADaySequenceActor*> DaySequenceActors;
303   Вызывает UE::MovieScene::FindDaySequenceActors(EditorWorld, InDaySequence, DaySequenceActors)
305   Если (DaySequenceActors.Num() > 0)
307     Возвращает DaySequenceActors[0]
311 Возвращает nullptr
```

<a id="sym-231323"></a>

## FDaySequencePlaybackContext::UpdateCachedContext

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.cpp, строка 314 · function

```
void FDaySequencePlaybackContext::UpdateCachedContext() const
```

AST · строки 314–322

```
316 Если (WeakCurrentContext.Get() != nullptr)
318   Завершает вызов без значения
321 Записывает в WeakCurrentContext значение ComputePlaybackContext(DaySequence.Get())
```

<a id="sym-231324"></a>

## SDaySequenceContextPicker::Construct

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.cpp, строка 324 · function

```
void SDaySequenceContextPicker::Construct(const FArguments & InArgs)
```

AST · строки 324–355

```
326 Записывает в OwnerAttribute значение InArgs._Owner
327 Записывает в PlaybackContextAttribute значение InArgs._OnGetPlaybackContext
328 Записывает в OnSetPlaybackContextEvent значение InArgs._OnSetPlaybackContext
330 Вызывает check(OwnerAttribute.IsSet())
331 Вызывает check(PlaybackContextAttribute.IsSet())
332 Вызывает check(OnSetPlaybackContextEvent.IsBound())
334 Операция — ChildSlot .Padding(0.0f) [ SNew(SBorder) .BorderImage(this, &SDaySequenceContextPicker::GetBorderBrush) .Padding(FMargin(4.f, 0.f)) [ SNew(SComboButton) .ContentPadding(0) .ForegroundColor(FSlateColor::UseForeground()) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButton") .OnGetMenuContent(this, &SDaySequenceContextPicker::BuildWorldPickerMenu) .ToolTipText(FText::Format(LOCTEXT("WorldPickerTextFomrat", "'{0}': The actor to use for previewing the effects of this day sequence."), GetCurrentContextText())) .ButtonContent() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.World")) ] ] ]
```

<a id="sym-231325"></a>

## SDaySequenceContextPicker::GetContextDescription

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.cpp, строка 357 · function

```
FText SDaySequenceContextPicker::GetContextDescription(const ADaySequenceActor * Context)
```

AST · строки 357–372

```
359 Если (!Context)
361   Возвращает LOCTEXT("InvalidPlaybackContext", "<< invalid >>")
364 Объявляет — UWorld* World = Context->GetWorld();
365 Объявляет — const FText WorldDescription = GetWorldDescription(World);
367 Возвращает FText::Format( LOCTEXT("PlaybackContextDescription", "{0} ({1})"), FText::FromString(Context->GetName()), WorldDescription )
```

<a id="sym-231326"></a>

## SDaySequenceContextPicker::GetWorldDescription

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.cpp, строка 374 · function

```
FText SDaySequenceContextPicker::GetWorldDescription(const UWorld * World)
```

AST · строки 374–401

```
376 Объявляет — FText PostFix;
377 Если (World->WorldType == EWorldType::PIE)
379   Выбор ветви — switch(World->GetNetMode())
381     Ветка NM_Client
382       Записывает в PostFix значение FText::Format(LOCTEXT("ClientPostfixFormat", " (Client {0})"), FText::AsNumber(World->GetOutermost()->GetPIEInstanceID() - 1))
383       Выходит из ближайшего цикла или switch — break;
384     Ветка NM_DedicatedServer
385     Ветка NM_ListenServer
386       Записывает в PostFix значение LOCTEXT("ServerPostfix", " (Server)")
387       Выходит из ближайшего цикла или switch — break;
388     Ветка NM_Standalone
389       Записывает в PostFix значение GEditor->bIsSimulatingInEditor ? LOCTEXT("SimulateInEditorPostfix", " (Simulate)") : LOCTEXT("PlayInEditorPostfix", " (PIE)")
390       Выходит из ближайшего цикла или switch — break;
391     Ветка default
392       Выходит из ближайшего цикла или switch — break;
395 Иначе
395   Если (World->WorldType == EWorldType::Editor)
397     Записывает в PostFix значение LOCTEXT("EditorPostfix", " (Editor)")
400 Возвращает FText::Format(LOCTEXT("WorldFormat", "{0}{1}"), FText::FromString(World->GetFName().GetPlainNameString()), PostFix)
```

<a id="sym-231327"></a>

## SDaySequenceContextPicker::BuildWorldPickerMenu

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.cpp, строка 403 · function

```
TSharedRef<SWidget> SDaySequenceContextPicker::BuildWorldPickerMenu()
```

AST · строки 403–507

```
405 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
407 Объявляет — const UDaySequence* DaySequence = OwnerAttribute.Get();
409 Объявляет — const UDaySequenceEditorSettings* Settings = GetDefault<UDaySequenceEditorSettings>();
410 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("ActorsHeader", "Actors"))
412 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
414   Объявляет — UWorld* World = Context.World();
415   Если (World == nullptr || (Context.WorldType != EWorldType::PIE && Context.WorldType != EWorldType::Editor))
417     Переходит к следующей итерации — continue;
420   Объявляет — bool bFoundActors = false;
421   Если (DaySequence)
423     Объявляет — TArray<ADaySequenceActor*> DaySequenceActors;
424     Вызывает UE::MovieScene::FindDaySequenceActors(World, DaySequence, DaySequenceActors)
425     Записывает в bFoundActors значение DaySequenceActors.Num() > 0
427     Перебор — for (ADaySequenceActor* DaySequenceActor : DaySequenceActors)
429       Вызывает MenuBuilder.AddMenuEntry( GetContextDescription(DaySequenceActor), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( this, &SDaySequenceContextPicker::OnSetPlaybackContext, MakeWeakObjectPtr(DaySequenceActor)), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SDaySequenceContextPicker::IsCurrentPlaybackContext, MakeWeakObjectPtr(DaySequenceActor)) ), NAME_None, EUserInterfaceActionType::RadioButton )
450   Если (!bFoundActors)
452     Вызывает MenuBuilder.AddMenuEntry( GetContextDescription(nullptr), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( this, &SDaySequenceContextPicker::OnSetPlaybackContext, MakeWeakObjectPtr<ADaySequenceActor>(nullptr)), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SDaySequenceContextPicker::IsCurrentPlaybackContext, MakeWeakObjectPtr<ADaySequenceActor>(nullptr)) ), NAME_None, EUserInterfaceActionType::RadioButton )
473 Вызывает MenuBuilder.EndSection()
476 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("OptionsHeader", "Options"))
478 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AutoBindPIE_Label", "Auto Bind to PIE"), LOCTEXT("AutoBindPIE_Tip", "Automatically binds an active Sequencer window to the current PIE world, if available."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SDaySequenceContextPicker::ToggleAutoPIE), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDaySequenceContextPicker::IsAutoPIEChecked) ), NAME_None, EUserInterfaceActionType::ToggleButton )
491 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AutoBindSimulate_Label", "Auto Bind to Simulate"), LOCTEXT("AutoBindSimulate_Tip", "Automatically binds an active Sequencer window to the current Simulate world, if available."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SDaySequenceContextPicker::ToggleAutoSimulate), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDaySequenceContextPicker::IsAutoSimulateChecked) ), NAME_None, EUserInterfaceActionType::ToggleButton )
504 Вызывает MenuBuilder.EndSection()
506 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-231328"></a>

## FDaySequencePlaybackContext::FDaySequencePlaybackContext

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.h, строка 21 · prototype

```
FDaySequencePlaybackContext::FDaySequencePlaybackContext(UDaySequence * InDaySequence)
```

[Разбор связанной реализации](symbols-0232.md#sym-231310)

<a id="sym-231329"></a>

## FDaySequencePlaybackContext::~FDaySequencePlaybackContext

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.h, строка 22 · prototype

```
FDaySequencePlaybackContext::~FDaySequencePlaybackContext()
```

[Разбор связанной реализации](symbols-0232.md#sym-231311)

<a id="sym-231330"></a>

## FDaySequencePlaybackContext::GetDaySequence

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.h, строка 27 · prototype

```
UDaySequence * FDaySequencePlaybackContext::GetDaySequence() const
```

[Разбор связанной реализации](symbols-0232.md#sym-231315)

Комментарий исходника

```
Gets the Day sequence for which we are trying to find the context.
```

<a id="sym-231331"></a>

## FDaySequencePlaybackContext::BuildWorldPickerCombo

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.h, строка 32 · prototype

```
TSharedRef<SWidget> FDaySequencePlaybackContext::BuildWorldPickerCombo()
```

[Разбор связанной реализации](symbols-0232.md#sym-231321)

Комментарий исходника

```
Build a world picker widget that allows the user to choose a world, and exit the auto-bind settings
```

<a id="sym-231332"></a>

## FDaySequencePlaybackContext::GetPlaybackContext

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.h, строка 37 · prototype

```
ADaySequenceActor * FDaySequencePlaybackContext::GetPlaybackContext() const
```

[Разбор связанной реализации](symbols-0232.md#sym-231316)

Комментарий исходника

```
Resolve the current world context pointer. Can never be nullptr.
```

<a id="sym-231333"></a>

## FDaySequencePlaybackContext::GetPlaybackContextAsObject

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.h, строка 42 · prototype

```
UObject * FDaySequencePlaybackContext::GetPlaybackContextAsObject() const
```

[Разбор связанной реализации](symbols-0232.md#sym-231317)

Комментарий исходника

```
Returns GetPlaybackContext as a plain object.
```

<a id="sym-231334"></a>

## FDaySequencePlaybackContext::GetPlaybackClient

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.h, строка 47 · prototype

```
ADaySequenceActor * FDaySequencePlaybackContext::GetPlaybackClient() const
```

[Разбор связанной реализации](symbols-0232.md#sym-231318)

Комментарий исходника

```
Resolve the current playback client. May be nullptr.
```

<a id="sym-231335"></a>

## FDaySequencePlaybackContext::GetPlaybackClientAsInterface

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.h, строка 52 · prototype

```
IMovieScenePlaybackClient * FDaySequencePlaybackContext::GetPlaybackClientAsInterface() const
```

[Разбор связанной реализации](symbols-0232.md#sym-231319)

Комментарий исходника

```
Returns GetPlaybackClient as an interface pointer.
```

<a id="sym-231336"></a>

## FDaySequencePlaybackContext::OverrideWith

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.h, строка 58 · prototype

```
void FDaySequencePlaybackContext::OverrideWith(ADaySequenceActor * InNewClient)
```

[Разбор связанной реализации](symbols-0232.md#sym-231320)

Комментарий исходника

```
Specify a new world to use as the context. Persists until the next PIE or map change event.
May be null, in which case the context will be recomputed automatically
```

<a id="sym-231337"></a>

## FDaySequencePlaybackContext::ComputePlaybackContext

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.h, строка 66 · prototype

```
ADaySequenceActor * FDaySequencePlaybackContext::ComputePlaybackContext(const UDaySequence * InDaySequence)
```

[Разбор связанной реализации](symbols-0232.md#sym-231322)

Комментарий исходника

```
Compute the new playback context based on the user's current auto-bind settings.
Will use the first encountered PIE or Simulate world if possible, else the Editor world as a fallback
```

<a id="sym-231338"></a>

## FDaySequencePlaybackContext::UpdateCachedContext

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.h, строка 71 · prototype

```
void FDaySequencePlaybackContext::UpdateCachedContext() const
```

[Разбор связанной реализации](symbols-0232.md#sym-231323)

Комментарий исходника

```
Update the cached context and client pointers if needed.
```

<a id="sym-231339"></a>

## FDaySequencePlaybackContext::OnPieEvent

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.h, строка 73 · prototype

```
void FDaySequencePlaybackContext::OnPieEvent(bool)
```

[Разбор связанной реализации](symbols-0232.md#sym-231312)

<a id="sym-231340"></a>

## FDaySequencePlaybackContext::OnMapChange

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.h, строка 74 · prototype

```
void FDaySequencePlaybackContext::OnMapChange(uint32)
```

[Разбор связанной реализации](symbols-0232.md#sym-231313)

<a id="sym-231341"></a>

## FDaySequencePlaybackContext::OnWorldListChanged

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequencePlaybackContext.h, строка 75 · prototype

```
void FDaySequencePlaybackContext::OnWorldListChanged(UWorld *)
```

[Разбор связанной реализации](symbols-0232.md#sym-231314)

<a id="sym-231342"></a>

## FDaySequenceTimeDetailsCustomization::CustomizeChildren

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceTimeDetailsCustomization.cpp, строка 30 · function

```
void FDaySequenceTimeDetailsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 30–53

```
32 Записывает в TimeProperty значение PropertyHandle
34 Операция — ChildBuilder.AddProperty(PropertyHandle) .CustomWidget() .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SEditableTextBox) .Text(this, &FDaySequenceTimeDetailsCustomization::OnGetTimeText) .OnTextCommitted(this, &FDaySequenceTimeDetailsCustomization::OnTimeTextCommitted) .SelectAllTextWhenFocused(true) .RevertTextOnEscape(true) .Font(IDetailLayoutBuilder::GetDetailFont()) .IsReadOnly_Lambda([this]() { return TimeProperty.IsValid() ? !TimeProperty->IsEditable() : false; }) ]
```

<a id="sym-231343"></a>

## FDaySequenceTimeDetailsCustomization::CustomizeChildren::__anon9cfdf9860102

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceTimeDetailsCustomization.cpp, строка 49 · function

```
FDaySequenceTimeDetailsCustomization::CustomizeChildren::__anon9cfdf9860102()
```

Лямбда AST · строки 49–51

```
48 Захват лямбды — [this]
50 Возвращает TimeProperty.IsValid() ? !TimeProperty->IsEditable() : false
```

<a id="sym-231344"></a>

## FDaySequenceTimeDetailsCustomization::OnGetTimeText

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceTimeDetailsCustomization.cpp, строка 55 · function

```
FText FDaySequenceTimeDetailsCustomization::OnGetTimeText() const
```

AST · строки 55–67

```
57 Объявляет — TArray<void*> RawData;
58 Вызывает TimeProperty->AccessRawData(RawData)
60 Если (RawData.Num())
62   Объявляет — FString CurrentValue = ((FDaySequenceTime*)RawData[0])->ToString();
63   Возвращает FText::FromString(CurrentValue)
66 Возвращает FText::GetEmpty()
```

<a id="sym-231345"></a>

## FDaySequenceTimeDetailsCustomization::OnTimeTextCommitted

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceTimeDetailsCustomization.cpp, строка 69 · function

```
void FDaySequenceTimeDetailsCustomization::OnTimeTextCommitted(const FText & InText,ETextCommit::Type CommitInfo)
```

AST · строки 69–100

```
71 Объявляет — TArray<void*> RawData;
72 Вызывает TimeProperty->AccessRawData(RawData)
74 Если (RawData.Num())
76   Объявляет — TArray<FString> Splits;
77   Вызывает InText.ToString().ParseIntoArray(Splits, TEXT(":"))
79   Объявляет — const int NumSplits = Splits.Num();
80   Если (NumSplits > 0 && NumSplits <= 3)
82     Вызывает GEditor->BeginTransaction(FText::Format(LOCTEXT("SetTimeProperty", "Edit {0}"), TimeProperty->GetPropertyDisplayName()))
84     Вызывает TimeProperty->NotifyPreChange()
86     Записывает в ((FDaySequenceTime*)RawData[0])->Hours значение FCString::Atoi(*Splits[0])
87     Записывает в ((FDaySequenceTime*)RawData[0])->Minutes значение NumSplits > 1 ? FCString::Atoi(*Splits[1]) : 0
88     Записывает в ((FDaySequenceTime*)RawData[0])->Seconds значение NumSplits > 2 ? FCString::Atoi(*Splits[2]) : 0
90     Вызывает TimeProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
91     Вызывает TimeProperty->NotifyFinishedChangingProperties()
93     Вызывает GEditor->EndTransaction()
95   Иначе
97     Вызывает UE_LOGF(LogTemp, Error, "Unexpected time format. Expected 1-3 values, got %d", Splits.Num())
```

<a id="sym-231346"></a>

## FDaySequenceTrackEditor::FDaySequenceTrackEditor

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceTrackEditor.cpp, строка 8 · function

```
FDaySequenceTrackEditor::FDaySequenceTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 8–11

```
9 Инициализирует — : FSubTrackEditor(InSequencer)
10 Пустое тело функции.
```

<a id="sym-231347"></a>

## FDaySequenceTrackEditor::~FDaySequenceTrackEditor

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceTrackEditor.cpp, строка 13 · function

```
FDaySequenceTrackEditor::~FDaySequenceTrackEditor()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-231348"></a>

## FDaySequenceTrackEditor::CreateTrackEditor

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceTrackEditor.cpp, строка 17 · function

```
TSharedRef<ISequencerTrackEditor> FDaySequenceTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 17–20

```
19 Возвращает MakeShareable(new FDaySequenceTrackEditor(InSequencer))
```

<a id="sym-231349"></a>

## FDaySequenceTrackEditor::SupportsSequence

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceTrackEditor.cpp, строка 23 · function

```
bool FDaySequenceTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 23–27

```
25 Объявляет — const ETrackSupport TrackSupported = InSequence ? InSequence->IsTrackSupported(UDaySequenceTrack::StaticClass()) : ETrackSupport::NotSupported;
26 Возвращает TrackSupported == ETrackSupport::Supported
```

<a id="sym-231350"></a>

## FDaySequenceTrackEditor::GetSubTrackClass

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceTrackEditor.cpp, строка 30 · function

```
TSubclassOf<UMovieSceneSubTrack> FDaySequenceTrackEditor::GetSubTrackClass() const
```

Возвращает результат UDaySequenceTrack::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает UDaySequenceTrack::StaticClass()
```

<a id="sym-231351"></a>

## FDaySequenceTrackEditor::GetSupportedSequenceClassPaths

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceTrackEditor.cpp, строка 35 · function

```
void FDaySequenceTrackEditor::GetSupportedSequenceClassPaths(TArray<FTopLevelAssetPath> & ClassPaths) const
```

AST · строки 35–38

```
37 Вызывает ClassPaths.Add(FTopLevelAssetPath(TEXT("/Script/DaySequence"), TEXT("DaySequence")))
```

<a id="sym-231352"></a>

## FDaySequenceTrackEditor::FDaySequenceTrackEditor

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceTrackEditor.h, строка 10 · prototype

```
FDaySequenceTrackEditor::FDaySequenceTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0232.md#sym-231346)

<a id="sym-231353"></a>

## FDaySequenceTrackEditor::CreateTrackEditor

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceTrackEditor.h, строка 19 · prototype

```
TSharedRef<ISequencerTrackEditor> FDaySequenceTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-0232.md#sym-231348)

Комментарий исходника

```
Creates an instance of this class.  Called by a sequencer 

@param OwningSequencer The sequencer instance to be used by this tool
@return The new instance of this class
```

<a id="sym-231354"></a>

## FDaySequenceTrackEditor::SupportsSequence

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceTrackEditor.h, строка 23 · prototype

```
bool FDaySequenceTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0232.md#sym-231349)

Комментарий исходника

```
ISequencerTrackEditor interface
```

<a id="sym-231355"></a>

## FDaySequenceTrackEditor::GetSubTrackClass

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceTrackEditor.h, строка 26 · prototype

```
TSubclassOf<UMovieSceneSubTrack> FDaySequenceTrackEditor::GetSubTrackClass() const
```

[Разбор связанной реализации](symbols-0232.md#sym-231350)

Комментарий исходника

```
FSubTrackEditor interface
```

<a id="sym-231356"></a>

## FDaySequenceTrackEditor::GetSupportedSequenceClassPaths

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/DaySequenceTrackEditor.h, строка 27 · prototype

```
void FDaySequenceTrackEditor::GetSupportedSequenceClassPaths(TArray<FTopLevelAssetPath> & ClassPaths) const
```

[Разбор связанной реализации](symbols-0232.md#sym-231351)

<a id="sym-231357"></a>

## UEditableDaySequenceConditionSet::UEditableDaySequenceConditionSet

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/EditableDaySequenceConditionSet.cpp, строка 7 · function

```
UEditableDaySequenceConditionSet::UEditableDaySequenceConditionSet()
```

AST · строки 7–14

```
8 Инициализирует — : ConditionsProperty(nullptr)
10 Если (!IsTemplate())
12   Записывает в ConditionsProperty значение FindFProperty<FProperty>(GetClass(), TEXT("ConditionSet"))
```

<a id="sym-231358"></a>

## UEditableDaySequenceConditionSet::SetConditions

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/EditableDaySequenceConditionSet.cpp, строка 16 · function

```
void UEditableDaySequenceConditionSet::SetConditions(const FDaySequenceConditionSet::FConditionValueMap & InConditions)
```

Выполняет присваивание ConditionSet.Conditions из InConditions. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 16–19

```
18 Записывает в ConditionSet.Conditions значение InConditions
```

<a id="sym-231359"></a>

## UEditableDaySequenceConditionSet::GetConditions

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/EditableDaySequenceConditionSet.cpp, строка 21 · function

```
FDaySequenceConditionSet::FConditionValueMap & UEditableDaySequenceConditionSet::GetConditions()
```

Границы Ctags · строки 21–24

```
23 Возвращает ConditionSet.Conditions
```

<a id="sym-231360"></a>

## UEditableDaySequenceConditionSet::GetConditionSetExportText

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/EditableDaySequenceConditionSet.cpp, строка 26 · function

```
FString UEditableDaySequenceConditionSet::GetConditionSetExportText()
```

AST · строки 26–36

```
28 Вызывает ConditionsPropertyAsString.Reset()
30 Если (ConditionsProperty)
32   Вызывает ConditionsProperty->ExportTextItem_Direct(ConditionsPropertyAsString, &ConditionSet, &ConditionSet, this, 0)
35 Возвращает ConditionsPropertyAsString
```

<a id="sym-231361"></a>

## UEditableDaySequenceConditionSet::UEditableDaySequenceConditionSet

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/EditableDaySequenceConditionSet.h, строка 15 · prototype

```
UEditableDaySequenceConditionSet::UEditableDaySequenceConditionSet()
```

[Разбор связанной реализации](symbols-0232.md#sym-231357)

<a id="sym-231362"></a>

## UEditableDaySequenceConditionSet::SetConditions

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/EditableDaySequenceConditionSet.h, строка 17 · prototype

```
void UEditableDaySequenceConditionSet::SetConditions(const FDaySequenceConditionSet::FConditionValueMap & InConditions)
```

[Разбор связанной реализации](symbols-0232.md#sym-231358)

<a id="sym-231363"></a>

## UEditableDaySequenceConditionSet::GetConditions

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/EditableDaySequenceConditionSet.h, строка 18 · prototype

```
FDaySequenceConditionSet::FConditionValueMap & UEditableDaySequenceConditionSet::GetConditions()
```

[Разбор связанной реализации](symbols-0232.md#sym-231359)

<a id="sym-231364"></a>

## UEditableDaySequenceConditionSet::GetConditionSetExportText

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/EditableDaySequenceConditionSet.h, строка 20 · prototype

```
FString UEditableDaySequenceConditionSet::GetConditionSetExportText()
```

[Разбор связанной реализации](symbols-0232.md#sym-231360)

<a id="sym-231365"></a>

## FEnvironmentLightingActorDetails::MakeInstance

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/EnvironmentLightingActorDetails.cpp, строка 6 · function

```
TSharedRef<IDetailCustomization> FEnvironmentLightingActorDetails::MakeInstance()
```

AST · строки 6–9

```
8 Возвращает MakeShared<FEnvironmentLightingActorDetails>()
```

<a id="sym-231366"></a>

## FEnvironmentLightingActorDetails::CustomizeDetails

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/EnvironmentLightingActorDetails.cpp, строка 11 · function

```
void FEnvironmentLightingActorDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 11–27

```
14 Вызывает DetailLayout.HideCategory("Environment")
16 Вызывает DetailLayout.HideCategory("Rendering")
17 Вызывает DetailLayout.HideCategory("Physics")
18 Вызывает DetailLayout.HideCategory("HLOD")
19 Вызывает DetailLayout.HideCategory("Activation")
20 Вызывает DetailLayout.HideCategory("Input")
21 Вызывает DetailLayout.HideCategory("Collision")
22 Вызывает DetailLayout.HideCategory("Actor")
23 Вызывает DetailLayout.HideCategory("Lod")
24 Вызывает DetailLayout.HideCategory("Cooking")
25 Вызывает DetailLayout.HideCategory("DataLayers")
26 Вызывает DetailLayout.HideCategory("WorldPartition")
```

<a id="sym-231367"></a>

## FEnvironmentLightingActorDetails::MakeInstance

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/EnvironmentLightingActorDetails.h, строка 13 · prototype

```
TSharedRef<IDetailCustomization> FEnvironmentLightingActorDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0232.md#sym-231365)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-231368"></a>

## FEnvironmentLightingActorDetails::CustomizeDetails

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/EnvironmentLightingActorDetails.h, строка 17 · prototype

```
void FEnvironmentLightingActorDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0232.md#sym-231366)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-231369"></a>

## FMovieSceneSequenceEditor_DaySequence::CanCreateEvents

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/MovieSceneSequenceEditor_DaySequence.h, строка 17 · function

```
bool FMovieSceneSequenceEditor_DaySequence::CanCreateEvents(UMovieSceneSequence * InSequence) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 17–20

```
19 Возвращает true
```

<a id="sym-231370"></a>

## FMovieSceneSequenceEditor_DaySequence::CanCreateDirectorBlueprint

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/MovieSceneSequenceEditor_DaySequence.h, строка 22 · function

```
bool FMovieSceneSequenceEditor_DaySequence::CanCreateDirectorBlueprint(UMovieSceneSequence * Sequence) const
```

AST · строки 22–36

```
24 Ветка препроцессора — #if WITH_EDITOR
25   Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
26   Объявляет — const TSharedPtr<IClassViewerFilter>& GlobalClassFilter = ClassViewerModule.GetGlobalClassViewerFilter();
27   Объявляет — TSharedRef<FClassViewerFilterFuncs> ClassFilterFuncs = ClassViewerModule.CreateFilterFuncs();
28   Объявляет — FClassViewerInitializationOptions ClassViewerOptions = {};
30   Если (GlobalClassFilter.IsValid())
32     Возвращает GlobalClassFilter->IsClassAllowed(ClassViewerOptions, UDaySequenceDirector::StaticClass(), ClassFilterFuncs)
35 Возвращает true
```

<a id="sym-231371"></a>

## FMovieSceneSequenceEditor_DaySequence::GetBlueprintForSequence

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/MovieSceneSequenceEditor_DaySequence.h, строка 38 · function

```
UBlueprint * FMovieSceneSequenceEditor_DaySequence::GetBlueprintForSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 38–42

```
40 Объявляет — UDaySequence* DaySequence = CastChecked<UDaySequence>(InSequence);
41 Возвращает DaySequence->GetDirectorBlueprint()
```

<a id="sym-231372"></a>

## FMovieSceneSequenceEditor_DaySequence::CreateBlueprintForSequence

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/MovieSceneSequenceEditor_DaySequence.h, строка 44 · function

```
UBlueprint * FMovieSceneSequenceEditor_DaySequence::CreateBlueprintForSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 44–59

```
46 Объявляет — UBlueprint* Blueprint = GetBlueprintForSequence(InSequence);
47 Если (!ensureMsgf(!Blueprint, TEXT("Should not call CreateBlueprintForSequence when one already exists")))
49   Возвращает Blueprint
52 Объявляет — UDaySequence* DaySequence = CastChecked<UDaySequence>(InSequence);
54 Записывает в Blueprint значение FKismetEditorUtilities::CreateBlueprint(UDaySequenceDirector::StaticClass(), InSequence, FName(*DaySequence->GetDirectorBlueprintName()), BPTYPE_Normal, UBlueprint::StaticClass(), UBlueprintGeneratedClass::StaticClass())
55 Вызывает Blueprint->ClearFlags(RF_Standalone)
57 Вызывает DaySequence->SetDirectorBlueprint(Blueprint)
58 Возвращает Blueprint
```

<a id="sym-231373"></a>

## SLATE_IMPLEMENT_WIDGET

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetCombo.cpp, строка 24 · function

```
SLATE_IMPLEMENT_WIDGET(SDaySequenceConditionSetCombo)
```

Границы Ctags · строки 24–28

```
26 Пустое тело функции.
```

<a id="sym-231374"></a>

## SDaySequenceConditionSetCombo::Construct

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetCombo.cpp, строка 30 · function

```
void SDaySequenceConditionSetCombo::Construct(const FArguments & InArgs)
```

AST · строки 30–119

```
32 Записывает в StructPropertyHandle значение InArgs._StructPropertyHandle
34 Вызывает HelperConditionSet.Reset(NewObject<UEditableDaySequenceConditionSet>(GetTransientPackage(), NAME_None, RF_Transient))
36 Если (StructPropertyHandle.IsValid() && StructPropertyHandle->IsValidHandle())
38   Вызывает StructPropertyHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &SDaySequenceConditionSetCombo::RefreshListView))
39   Вызывает RefreshListView()
41   Объявляет — TWeakPtr<SDaySequenceConditionSetCombo> WeakSelf = StaticCastWeakPtr<SDaySequenceConditionSetCombo>(AsWeak());
43   Записывает в ActiveConditionTagsListView значение SNew(SListView<UClass*>) .ListItemsSource(&ActiveConditionTags) .SelectionMode(ESelectionMode::None) .ListViewStyle(&FAppStyle::Get().GetWidgetStyle<FTableViewStyle>("SimpleListView")) .OnGenerateRow(this, &SDaySequenceConditionSetCombo::OnGenerateRow) .Visibility_Lambda([WeakSelf]() { if (const TSharedPtr<SDaySequenceConditionSetCombo> Self = WeakSelf.Pin()) { return Self->ActiveConditionTags.Num() > 0 ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; })
57   Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Top) [ SAssignNew(ComboButton, SComboButton) .HasDownArrow(true) .VAlign(VAlign_Top) .ContentPadding(0) .OnGetMenuContent(this, &SDaySequenceConditionSetCombo::OnGetMenuContent) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Top) [ SNew(SHorizontalBox) // Condition Tag List + SHorizontalBox::Slot() .VAlign(VAlign_Top) .AutoWidth() [ ActiveConditionTagsListView.ToSharedRef() ] // Empty indicator + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(4, 2)) [ SNew(SBox) .HeightOverride(SDaySequenceConditionTagChip::ChipHeight) .VAlign(VAlign_Center) .Padding(0, 0, 8, 0) .Visibility_Lambda([WeakSelf]() { if (const TSharedPtr<SDaySequenceConditionSetCombo> Self = WeakSelf.Pin()) { return Self->ActiveConditionTags.Num() > 0 ? EVisibility::Collapsed : EVisibility::Visible; } return EVisibility::Collapsed; }) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Font(FAppStyle::GetFontStyle( TEXT("PropertyWindow.NormalFont"))) .Text(LOCTEXT("DaySequenceConditionSetCombo_Empty", "Empty")) .ToolTipText(LOCTEXT("DaySequenceConditionSetCombo_EmptyTooltip", "Empty Condition Set")) ] ] ] ] ] ]
```

<a id="sym-231375"></a>

## SDaySequenceConditionSetCombo::Construct::__anone60370ee0102

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetCombo.cpp, строка 49 · function

```
SDaySequenceConditionSetCombo::Construct::__anone60370ee0102()
```

Лямбда AST · строки 49–55

```
48 Захват лямбды — [WeakSelf]
50 Если (const TSharedPtr<SDaySequenceConditionSetCombo> Self = WeakSelf.Pin())
52   Возвращает Self->ActiveConditionTags.Num() > 0 ? EVisibility::Visible : EVisibility::Collapsed
54 Возвращает EVisibility::Collapsed
```

<a id="sym-231376"></a>

## SDaySequenceConditionSetCombo::Construct::__anone60370ee0202

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetCombo.cpp, строка 99 · function

```
SDaySequenceConditionSetCombo::Construct::__anone60370ee0202()
```

Лямбда AST · строки 99–105

```
98 Захват лямбды — [WeakSelf]
100 Если (const TSharedPtr<SDaySequenceConditionSetCombo> Self = WeakSelf.Pin())
102   Возвращает Self->ActiveConditionTags.Num() > 0 ? EVisibility::Collapsed : EVisibility::Visible
104 Возвращает EVisibility::Collapsed
```

<a id="sym-231377"></a>

## SDaySequenceConditionSetCombo::OnGenerateRow

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetCombo.cpp, строка 121 · function

```
TSharedRef<ITableRow> SDaySequenceConditionSetCombo::OnGenerateRow(UClass * InCondition,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 121–138

```
123 Возвращает SNew(STableRow<UClass*>, OwnerTable) .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("SimpleTableView.Row")) .Padding(FMargin(0,2)) [ SNew(SDaySequenceConditionTagChip) .TagClass(InCondition) .Text(FText::FromString(Cast<UDaySequenceConditionTag>(InCondition->GetDefaultObject())->GetConditionName())) .ToolTipText(FText::FromString(InCondition->GetClassPathName().ToString())) .OnClearPressed(this, &SDaySequenceConditionSetCombo::OnClearTagClicked, InCondition) .OnExpectedValueChanged(this, &SDaySequenceConditionSetCombo::OnConditionExpectedValueChanged) .ExpectedValue_Lambda([this, InCondition]() { return GetConditionExpectedValue(InCondition); }) ]
```

<a id="sym-231378"></a>

## SDaySequenceConditionSetCombo::OnGenerateRow::__anone60370ee0302

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetCombo.cpp, строка 134 · function

```
SDaySequenceConditionSetCombo::OnGenerateRow::__anone60370ee0302()
```

Лямбда AST · строки 134–136

```
133 Захват лямбды — [this, InCondition]
135 Возвращает GetConditionExpectedValue(InCondition)
```

<a id="sym-231379"></a>

## SDaySequenceConditionSetCombo::OnGetMenuContent

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetCombo.cpp, строка 140 · function

```
TSharedRef<SWidget> SDaySequenceConditionSetCombo::OnGetMenuContent()
```

AST · строки 140–148

```
142 Записывает в TagPicker значение SNew(SDaySequenceConditionSetPicker) .StructPropertyHandle(StructPropertyHandle)
145 Вызывает ComboButton->SetMenuContentWidgetToFocus(TagPicker)
147 Возвращает TagPicker.ToSharedRef()
```

<a id="sym-231380"></a>

## SDaySequenceConditionSetCombo::OnClearTagClicked

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetCombo.cpp, строка 150 · function

```
FReply SDaySequenceConditionSetCombo::OnClearTagClicked(UClass * InCondition)
```

AST · строки 150–161

```
152 Вызывает HelperConditionSet->GetConditions().Remove(TSubclassOf<UDaySequenceConditionTag>(InCondition))
155 Объявляет — const FString OutString = HelperConditionSet->GetConditionSetExportText();
156 Вызывает StructPropertyHandle->SetValueFromFormattedString(OutString)
158 Вызывает RefreshListView()
160 Возвращает FReply::Handled()
```

<a id="sym-231381"></a>

## SDaySequenceConditionSetCombo::OnConditionExpectedValueChanged

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetCombo.cpp, строка 163 · function

```
void SDaySequenceConditionSetCombo::OnConditionExpectedValueChanged(UClass * InCondition,bool bNewPassValue)
```

AST · строки 163–185

```
165 Вызывает StructPropertyHandle->NotifyPreChange()
167 Объявляет — void* StructPointer = nullptr;
168 Если (StructPropertyHandle->GetValueData(StructPointer) == FPropertyAccess::Success && StructPointer)
170   Объявляет — FDaySequenceConditionSet& ConditionSet = *static_cast<FDaySequenceConditionSet*>(StructPointer);
171   Объявляет — FDaySequenceConditionSet::FConditionValueMap& Conditions = ConditionSet.Conditions;
173   Объявляет — const TSubclassOf<UDaySequenceConditionTag> Subclass(InCondition);
174   Объявляет — bool* ExpectedValue = Conditions.Find(Subclass);
177   Если (*Subclass && ExpectedValue)
179     Записывает в *ExpectedValue значение bNewPassValue
180     Вызывает StructPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
184 Вызывает StructPropertyHandle->NotifyFinishedChangingProperties()
```

<a id="sym-231382"></a>

## SDaySequenceConditionSetCombo::GetConditionExpectedValue

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetCombo.cpp, строка 187 · function

```
bool SDaySequenceConditionSetCombo::GetConditionExpectedValue(UClass * InCondition)
```

AST · строки 187–206

```
189 Объявляет — void* StructPointer = nullptr;
190 Если (StructPropertyHandle->GetValueData(StructPointer) == FPropertyAccess::Success && StructPointer)
192   Объявляет — FDaySequenceConditionSet& ConditionSet = *static_cast<FDaySequenceConditionSet*>(StructPointer);
193   Объявляет — FDaySequenceConditionSet::FConditionValueMap& Conditions = ConditionSet.Conditions;
195   Объявляет — const TSubclassOf<UDaySequenceConditionTag> Subclass(InCondition);
196   Объявляет — const bool* ExpectedValue = Conditions.Find(Subclass);
199   Если (*Subclass && ExpectedValue)
201     Возвращает *ExpectedValue
205 Возвращает true
```

<a id="sym-231383"></a>

## SDaySequenceConditionSetCombo::RefreshListView

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetCombo.cpp, строка 208 · function

```
void SDaySequenceConditionSetCombo::RefreshListView()
```

AST · строки 208–245

```
210 Вызывает ActiveConditionTags.Reset()
213 Объявляет — void* StructPointer = nullptr;
214 Если (StructPropertyHandle->GetValueData(StructPointer) == FPropertyAccess::Success && StructPointer)
216   Объявляет — FDaySequenceConditionSet& ConditionSet = *static_cast<FDaySequenceConditionSet*>(StructPointer);
217   Объявляет — FDaySequenceConditionSet::FConditionValueMap& Conditions = ConditionSet.Conditions;
219   Вызывает HelperConditionSet->SetConditions(Conditions)
221   Перебор — for (TTuple<TSubclassOf<UDaySequenceConditionTag>, bool>& Element : Conditions)
223     Объявляет — TSubclassOf<UDaySequenceConditionTag>& Subclass = Element.Key;
224     Вызывает ActiveConditionTags.AddUnique(*Subclass)
229 Вызывает Algo::Sort(ActiveConditionTags, [](const UClass* LHS, const UClass* RHS) { const TObjectPtr<UDaySequenceConditionTag> LHSCDO = Cast<UDaySequenceConditionTag>(LHS->GetDefaultObject()); const TObjectPtr<UDaySequenceConditionTag> RHSCDO = Cast<UDaySequenceConditionTag>(RHS->GetDefaultObject()); check (IsValid(LHSCDO) && IsValid(RHSCDO)); return LHSCDO->GetConditionName() < RHSCDO->GetConditionName(); })
240 Если (ActiveConditionTagsListView.IsValid())
242   Вызывает ActiveConditionTagsListView->SetItemsSource(&ActiveConditionTags)
243   Вызывает ActiveConditionTagsListView->RequestListRefresh()
```

<a id="sym-231384"></a>

## SDaySequenceConditionSetCombo::RefreshListView::__anone60370ee0402

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetCombo.cpp, строка 230 · function

```
SDaySequenceConditionSetCombo::RefreshListView::__anone60370ee0402(const UClass* LHS, const UClass* RHS)
```

Лямбда AST · строки 230–237

```
229 Захват лямбды — []
231 Объявляет — const TObjectPtr<UDaySequenceConditionTag> LHSCDO = Cast<UDaySequenceConditionTag>(LHS->GetDefaultObject());
232 Объявляет — const TObjectPtr<UDaySequenceConditionTag> RHSCDO = Cast<UDaySequenceConditionTag>(RHS->GetDefaultObject());
234 Вызывает check (IsValid(LHSCDO) && IsValid(RHSCDO))
236 Возвращает LHSCDO->GetConditionName() < RHSCDO->GetConditionName()
```

<a id="sym-231385"></a>

## SDaySequenceConditionSetCombo::SLATE_BEGIN_ARGS

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetCombo.h, строка 28 · function

```
SDaySequenceConditionSetCombo::SLATE_BEGIN_ARGS(SDaySequenceConditionSetCombo)
```

AST · строки 28–30

```
29 Инициализирует — : _StructPropertyHandle(nullptr)
30 Пустое тело функции.
```

<a id="sym-231386"></a>

## SDaySequenceConditionSetCombo::SLATE_ARGUMENT

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetCombo.h, строка 32 · prototype

```
SDaySequenceConditionSetCombo::SLATE_ARGUMENT(TSharedPtr<IPropertyHandle>,StructPropertyHandle)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Used for writing changes to the condition set being edited.
```

<a id="sym-231387"></a>

## SDaySequenceConditionSetCombo::Construct

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetCombo.h, строка 35 · prototype

```
void SDaySequenceConditionSetCombo::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0232.md#sym-231374)

<a id="sym-231388"></a>

## SDaySequenceConditionSetCombo::OnGenerateRow

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetCombo.h, строка 39 · prototype

```
TSharedRef<ITableRow> SDaySequenceConditionSetCombo::OnGenerateRow(UClass * InCondition,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0232.md#sym-231377)

Комментарий исходника

```
Returns a table row with an SDaySequenceConditionTagChip.
```

<a id="sym-231389"></a>

## SDaySequenceConditionSetCombo::OnGetMenuContent

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetCombo.h, строка 42 · prototype

```
TSharedRef<SWidget> SDaySequenceConditionSetCombo::OnGetMenuContent()
```

[Разбор связанной реализации](symbols-0232.md#sym-231379)

Комментарий исходника

```
Instantiates the tag picker and sets it as the widget to focus for the ComboButton.
```

<a id="sym-231390"></a>

## SDaySequenceConditionSetCombo::OnClearTagClicked

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetCombo.h, строка 45 · prototype

```
FReply SDaySequenceConditionSetCombo::OnClearTagClicked(UClass * InCondition)
```

[Разбор связанной реализации](symbols-0232.md#sym-231380)

Комментарий исходника

```
Bound to/called via SDaySequenceConditionTagChip::OnClearPressed. Removes TagToClear from condition set.
```

<a id="sym-231391"></a>

## SDaySequenceConditionSetCombo::OnConditionExpectedValueChanged

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetCombo.h, строка 48 · prototype

```
void SDaySequenceConditionSetCombo::OnConditionExpectedValueChanged(UClass * InCondition,bool bNewPassValue)
```

[Разбор связанной реализации](symbols-0232.md#sym-231381)

Комментарий исходника

```
Bound to/called via SDaySequenceConditionTagChip::OnExpectedValueChanged. Sets the expected value for TagToModify to bNewPassValue.
```

<a id="sym-231392"></a>

## SDaySequenceConditionSetCombo::GetConditionExpectedValue

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetCombo.h, строка 50 · prototype

```
bool SDaySequenceConditionSetCombo::GetConditionExpectedValue(UClass * InCondition)
```

[Разбор связанной реализации](symbols-0232.md#sym-231382)

<a id="sym-231393"></a>

## SDaySequenceConditionSetCombo::RefreshListView

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetCombo.h, строка 53 · prototype

```
void SDaySequenceConditionSetCombo::RefreshListView()
```

[Разбор связанной реализации](symbols-0232.md#sym-231383)

Комментарий исходника

```
Populates ActiveConditionTags with the conditions currently active on the condition set.
```

<a id="sym-231394"></a>

## SDaySequenceConditionSetPicker::Construct

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetPicker.cpp, строка 35 · function

```
void SDaySequenceConditionSetPicker::Construct(const FArguments & InArgs)
```

AST · строки 35–55

```
37 Записывает в StructPropertyHandle значение InArgs._StructPropertyHandle
39 Если (StructPropertyHandle.IsValid() && StructPropertyHandle->IsValidHandle())
41   Вызывает PopulateVisibleClasses()
43   Вызывает HelperConditionSet.Reset(NewObject<UEditableDaySequenceConditionSet>(GetTransientPackage(), NAME_None, RF_Transient))
45   Вызывает StructPropertyHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &SDaySequenceConditionSetPicker::PopulateCheckedTags))
46   Вызывает PopulateCheckedTags()
48   Вызывает OnSearchStringChanged(FText())
50   Операция — ChildSlot [ GetChildWidget() ]
```

<a id="sym-231395"></a>

## SDaySequenceConditionSetPicker::GetChildWidget

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetPicker.cpp, строка 57 · function

```
TSharedRef<SWidget> SDaySequenceConditionSetPicker::GetChildWidget()
```

AST · строки 57–105

```
59 Объявляет — const TSharedRef<SWidget> MenuContent = SNew(SBox) [ SNew(SVerticalBox) // Search box +SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Top) [ SAssignNew(ConditionSearchBox, SSearchBox) .HintText(LOCTEXT("DaySequenceConditionSetPicker_SearchBoxHint", "Search Condition Tags")) .OnTextChanged(this, &SDaySequenceConditionSetPicker::OnSearchStringChanged) ] // List of tags +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(VisibleConditionTagsListView, SListView<UClass*>) .ListItemsSource(&VisibleConditionTags) .OnGenerateRow(this, &SDaySequenceConditionSetPicker::OnGenerateRow) .SelectionMode(ESelectionMode::None) .ListViewStyle(&FAppStyle::Get().GetWidgetStyle<FTableViewStyle>("SimpleListView")) ] ];
87 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection*/false, nullptr);
89 Вызывает MenuBuilder.BeginSection(FName(), LOCTEXT("SectionConditionSet", "Condition Set"))
91 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DaySequenceConditionSetPicker_ClearAllTags", "Clear All Tags"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.X"), FUIAction(FExecuteAction::CreateRaw(this, &SDaySequenceConditionSetPicker::OnUncheckAllTags)) )
96 Вызывает MenuBuilder.AddSeparator()
98 Вызывает MenuBuilder.AddWidget(MenuContent, FText::GetEmpty(), true)
100 Вызывает MenuBuilder.EndSection()
104 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-231396"></a>

## SDaySequenceConditionSetPicker::OnGenerateRow

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetPicker.cpp, строка 107 · function

```
TSharedRef<ITableRow> SDaySequenceConditionSetPicker::OnGenerateRow(UClass * InTag,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 107–139

```
109 Если (const TObjectPtr<UDaySequenceConditionTag> SubclassCDO = Cast<UDaySequenceConditionTag>(InTag->GetDefaultObject()))
111   Возвращает SNew(STableRow<UClass*>, OwnerTable) [ SNew(SCheckBox) .OnCheckStateChanged_Lambda([this, InTag](ECheckBoxState NewState) { if (NewState == ECheckBoxState::Checked) { OnTagChecked(InTag); } else if (NewState == ECheckBoxState::Unchecked) { OnTagUnchecked(InTag); } }) .IsChecked_Lambda([this, InTag]() { return IsTagChecked(InTag); }) .ToolTipText(FText::FromString(InTag->GetClassPathName().ToString())) .Content() [ SNew(STextBlock) .Text(FText::FromString(SubclassCDO->GetConditionName())) ] ]
138 Возвращает SNew(STableRow<UClass*>, OwnerTable)
```

<a id="sym-231397"></a>

## SDaySequenceConditionSetPicker::OnGenerateRow::__anon87a7be5c0102

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetPicker.cpp, строка 115 · function

```
SDaySequenceConditionSetPicker::OnGenerateRow::__anon87a7be5c0102(ECheckBoxState NewState)
```

Лямбда AST · строки 115–124

```
114 Захват лямбды — [this, InTag]
116 Если (NewState == ECheckBoxState::Checked)
118   Вызывает OnTagChecked(InTag)
120 Иначе
120   Если (NewState == ECheckBoxState::Unchecked)
122     Вызывает OnTagUnchecked(InTag)
```

<a id="sym-231398"></a>

## SDaySequenceConditionSetPicker::OnGenerateRow::__anon87a7be5c0202

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetPicker.cpp, строка 126 · function

```
SDaySequenceConditionSetPicker::OnGenerateRow::__anon87a7be5c0202()
```

Лямбда AST · строки 126–128

```
125 Захват лямбды — [this, InTag]
127 Возвращает IsTagChecked(InTag)
```

<a id="sym-231399"></a>

## SDaySequenceConditionSetPicker::OnSearchStringChanged

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetPicker.cpp, строка 141 · function

```
void SDaySequenceConditionSetPicker::OnSearchStringChanged(const FText & NewString)
```

AST · строки 141–145

```
143 Записывает в SearchString значение NewString.ToString()
144 Вызывает RefreshListView()
```

<a id="sym-231400"></a>

## SDaySequenceConditionSetPicker::RefreshListView

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetPicker.cpp, строка 147 · function

```
void SDaySequenceConditionSetPicker::RefreshListView()
```

AST · строки 147–180

```
149 Вызывает VisibleConditionTags.Empty()
152 Перебор — for (UClass* Subclass : AllConditionTags)
154   Если (const TObjectPtr<UDaySequenceConditionTag> SubclassCDO = Cast<UDaySequenceConditionTag>(Subclass->GetDefaultObject()))
156     Если (SearchString.IsEmpty() || SubclassCDO->GetConditionName().Contains(SearchString))
158       Вызывает VisibleConditionTags.AddUnique(Subclass)
164 Вызывает Algo::Sort(VisibleConditionTags, [](const UClass* LHS, const UClass* RHS) { const TObjectPtr<UDaySequenceConditionTag> LHSCDO = Cast<UDaySequenceConditionTag>(LHS->GetDefaultObject()); const TObjectPtr<UDaySequenceConditionTag> RHSCDO = Cast<UDaySequenceConditionTag>(RHS->GetDefaultObject()); check (IsValid(LHSCDO) && IsValid(RHSCDO)); return LHSCDO->GetConditionName() < RHSCDO->GetConditionName(); })
175 Если (VisibleConditionTagsListView.IsValid())
177   Вызывает VisibleConditionTagsListView->SetItemsSource(&VisibleConditionTags)
178   Вызывает VisibleConditionTagsListView->RequestListRefresh()
```

<a id="sym-231401"></a>

## SDaySequenceConditionSetPicker::RefreshListView::__anon87a7be5c0302

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetPicker.cpp, строка 165 · function

```
SDaySequenceConditionSetPicker::RefreshListView::__anon87a7be5c0302(const UClass* LHS, const UClass* RHS)
```

Лямбда AST · строки 165–172

```
164 Захват лямбды — []
166 Объявляет — const TObjectPtr<UDaySequenceConditionTag> LHSCDO = Cast<UDaySequenceConditionTag>(LHS->GetDefaultObject());
167 Объявляет — const TObjectPtr<UDaySequenceConditionTag> RHSCDO = Cast<UDaySequenceConditionTag>(RHS->GetDefaultObject());
169 Вызывает check (IsValid(LHSCDO) && IsValid(RHSCDO))
171 Возвращает LHSCDO->GetConditionName() < RHSCDO->GetConditionName()
```

<a id="sym-231402"></a>

## SDaySequenceConditionSetPicker::PopulateVisibleClasses

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetPicker.cpp, строка 182 · function

```
void SDaySequenceConditionSetPicker::PopulateVisibleClasses()
```

AST · строки 182–246

```
184 Объявляет — const IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
185 Объявляет — const FTopLevelAssetPath BaseAssetPath = UDaySequenceConditionTag::StaticClass()->GetClassPathName();
186 Объявляет — TArray<FTopLevelAssetPath> NativeAssetPaths;
187 Вызывает NativeAssetPaths.AddUnique(BaseAssetPath)
189 Вызывает AllConditionTags.Reset()
193 Объявляет — const UClass* ParentClass = UDaySequenceConditionTag::StaticClass();
195 Объявляет — auto IsNativeSubclass = [ParentClass](const UClass* InClass) { return InClass->IsChildOf(ParentClass) && InClass != ParentClass && (InClass->ClassFlags & CLASS_Native) != CLASS_None; };
202 Цикл — for (TObjectIterator<UClass> It; It; ++It)
204   Если (UClass* CurrentClass = *It; CurrentClass && IsNativeSubclass(CurrentClass))
206     Вызывает AllConditionTags.Add(CurrentClass)
207     Объявляет — const FTopLevelAssetPath CurrentClassPath(CurrentClass->GetPathName());
208     Вызывает NativeAssetPaths.Add(CurrentClassPath)
215 Объявляет — FARFilter Filter;
216 Вызывает Filter.ClassPaths.Add(UBlueprint::StaticClass()->GetClassPathName())
217 Вызывает Filter.ClassPaths.Add(UBlueprintGeneratedClass::StaticClass()->GetClassPathName())
218 Записывает в Filter.bRecursiveClasses значение true
219 Вызывает Filter.TagsAndValues.Add(FBlueprintTags::NativeParentClassPath)
221 Вызывает AssetRegistry.EnumerateAssets(Filter, [this, NativeAssetPaths](const FAssetData& Data) { for (auto CurrentAssetPath : NativeAssetPaths) { if (Data.TagsAndValues.FindTag(FBlueprintTags::NativeParentClassPath).AsExportPath().ToTopLevelAssetPath() == CurrentAssetPath) { if (const UBlueprint* AssetAsBlueprint = Cast<UBlueprint>(Data.GetAsset())) { if (const TSubclassOf<UDaySequenceConditionTag> GeneratedClassAsConditionClass = *AssetAsBlueprint->GeneratedClass) { AllConditionTags.AddUnique(GeneratedClassAsConditionClass); } } else if (UBlueprintGeneratedClass* AssetAsBlueprintGeneratedClass = Cast<UBlueprintGeneratedClass>(Data.GetAsset())) { if (AssetAsBlueprintGeneratedClass->IsChildOf(UDaySequenceConditionTag::StaticClass())) { AllConditionTags.Add(AssetAsBlueprintGeneratedClass); } } } } return true; // Returning false will halt the enumeration })
```

<a id="sym-231403"></a>

## SDaySequenceConditionSetPicker::PopulateVisibleClasses::__anon87a7be5c0402

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetPicker.cpp, строка 196 · function

```
SDaySequenceConditionSetPicker::PopulateVisibleClasses::__anon87a7be5c0402(const UClass* InClass)
```

Лямбда AST · строки 196–200

```
195 Захват лямбды — [ParentClass]
197 Возвращает InClass->IsChildOf(ParentClass) && InClass != ParentClass && (InClass->ClassFlags & CLASS_Native) != CLASS_None
```

<a id="sym-231404"></a>

## SDaySequenceConditionSetPicker::PopulateVisibleClasses::__anon87a7be5c0502

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetPicker.cpp, строка 222 · function

```
SDaySequenceConditionSetPicker::PopulateVisibleClasses::__anon87a7be5c0502(const FAssetData& Data)
```

Лямбда AST · строки 222–244

```
221 Захват лямбды — [this, NativeAssetPaths]
223 Перебор — for (auto CurrentAssetPath : NativeAssetPaths)
225   Если (Data.TagsAndValues.FindTag(FBlueprintTags::NativeParentClassPath).AsExportPath().ToTopLevelAssetPath() == CurrentAssetPath)
227     Если (const UBlueprint* AssetAsBlueprint = Cast<UBlueprint>(Data.GetAsset()))
229       Если (const TSubclassOf<UDaySequenceConditionTag> GeneratedClassAsConditionClass = *AssetAsBlueprint->GeneratedClass)
231         Вызывает AllConditionTags.AddUnique(GeneratedClassAsConditionClass)
234     Иначе
234       Если (UBlueprintGeneratedClass* AssetAsBlueprintGeneratedClass = Cast<UBlueprintGeneratedClass>(Data.GetAsset()))
236         Если (AssetAsBlueprintGeneratedClass->IsChildOf(UDaySequenceConditionTag::StaticClass()))
238           Вызывает AllConditionTags.Add(AssetAsBlueprintGeneratedClass)
243 Возвращает true
```

<a id="sym-231405"></a>

## SDaySequenceConditionSetPicker::PopulateCheckedTags

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetPicker.cpp, строка 248 · function

```
void SDaySequenceConditionSetPicker::PopulateCheckedTags()
```

AST · строки 248–272

```
251 Перебор — for (UClass* Condition : AllConditionTags)
253   Записывает в CheckedTags.FindOrAdd(Condition) значение false
257 Объявляет — void* StructPointer = nullptr;
258 Если (StructPropertyHandle->GetValueData(StructPointer) == FPropertyAccess::Success && StructPointer)
260   Объявляет — FDaySequenceConditionSet& ConditionSet = *static_cast<FDaySequenceConditionSet*>(StructPointer);
261   Объявляет — FDaySequenceConditionSet::FConditionValueMap& Conditions = ConditionSet.Conditions;
263   Вызывает HelperConditionSet->SetConditions(Conditions)
266   Перебор — for (TTuple<TSubclassOf<UDaySequenceConditionTag>, bool>& Element : Conditions)
268     Объявляет — TSubclassOf<UDaySequenceConditionTag>& Subclass = Element.Key;
269     Записывает в CheckedTags[Subclass] значение true
```

<a id="sym-231406"></a>

## SDaySequenceConditionSetPicker::IsTagChecked

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetPicker.cpp, строка 274 · function

```
ECheckBoxState SDaySequenceConditionSetPicker::IsTagChecked(UClass * InTag)
```

AST · строки 274–278

```
277 Возвращает CheckedTags.FindOrAdd(InTag) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-231407"></a>

## SDaySequenceConditionSetPicker::OnTagChecked

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetPicker.cpp, строка 280 · function

```
void SDaySequenceConditionSetPicker::OnTagChecked(UClass * InTag)
```

AST · строки 280–285

```
282 Записывает в CheckedTags.FindOrAdd(InTag) значение true
283 Записывает в HelperConditionSet->GetConditions().FindOrAdd(InTag) значение true
284 Вызывает FlushHelperConditionSet()
```

<a id="sym-231408"></a>

## SDaySequenceConditionSetPicker::OnTagUnchecked

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetPicker.cpp, строка 287 · function

```
void SDaySequenceConditionSetPicker::OnTagUnchecked(UClass * InTag)
```

AST · строки 287–292

```
289 Записывает в CheckedTags.FindOrAdd(InTag) значение false
290 Вызывает HelperConditionSet->GetConditions().Remove(InTag)
291 Вызывает FlushHelperConditionSet()
```

<a id="sym-231409"></a>

## SDaySequenceConditionSetPicker::OnUncheckAllTags

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetPicker.cpp, строка 294 · function

```
void SDaySequenceConditionSetPicker::OnUncheckAllTags()
```

AST · строки 294–299

```
296 Вызывает Algo::ForEach(AllConditionTags, [this](UClass* Condition) { CheckedTags.FindOrAdd(Condition) = false; })
297 Вызывает HelperConditionSet->GetConditions().Empty()
298 Вызывает FlushHelperConditionSet()
```

<a id="sym-231410"></a>

## SDaySequenceConditionSetPicker::OnUncheckAllTags::__anon87a7be5c0602

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetPicker.cpp, строка 296 · function

```
SDaySequenceConditionSetPicker::OnUncheckAllTags::__anon87a7be5c0602(UClass* Condition)
```

Лямбда AST · строки 296–296

```
296 Захват лямбды — [this]
296 Записывает в CheckedTags.FindOrAdd(Condition) значение false
```

<a id="sym-231411"></a>

## SDaySequenceConditionSetPicker::FlushHelperConditionSet

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetPicker.cpp, строка 301 · function

```
void SDaySequenceConditionSetPicker::FlushHelperConditionSet() const
```

AST · строки 301–306

```
304 Объявляет — const FString OutString = HelperConditionSet->GetConditionSetExportText();
305 Вызывает StructPropertyHandle->SetValueFromFormattedString(OutString)
```

<a id="sym-231412"></a>

## SDaySequenceConditionSetPicker::SLATE_BEGIN_ARGS

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetPicker.h, строка 28 · function

```
SDaySequenceConditionSetPicker::SLATE_BEGIN_ARGS(SDaySequenceConditionSetPicker)
```

AST · строки 28–30

```
29 Инициализирует — : _StructPropertyHandle(nullptr)
30 Пустое тело функции.
```

<a id="sym-231413"></a>

## SDaySequenceConditionSetPicker::SLATE_ARGUMENT

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetPicker.h, строка 32 · prototype

```
SDaySequenceConditionSetPicker::SLATE_ARGUMENT(TSharedPtr<IPropertyHandle>,StructPropertyHandle)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Used for writing changes to the condition set being edited.
```

<a id="sym-231414"></a>

## SDaySequenceConditionSetPicker::GetChildWidget

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetPicker.h, строка 39 · prototype

```
TSharedRef<SWidget> SDaySequenceConditionSetPicker::GetChildWidget()
```

[Разбор связанной реализации](symbols-0232.md#sym-231395)

<a id="sym-231415"></a>

## SDaySequenceConditionSetPicker::OnGenerateRow

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetPicker.h, строка 40 · prototype

```
TSharedRef<ITableRow> SDaySequenceConditionSetPicker::OnGenerateRow(UClass * InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0232.md#sym-231396)

<a id="sym-231416"></a>

## SDaySequenceConditionSetPicker::OnSearchStringChanged

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetPicker.h, строка 43 · prototype

```
void SDaySequenceConditionSetPicker::OnSearchStringChanged(const FText & NewString)
```

[Разбор связанной реализации](symbols-0232.md#sym-231399)

Комментарий исходника

```
Members for tracking and using search text.
```

<a id="sym-231417"></a>

## SDaySequenceConditionSetPicker::RefreshListView

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetPicker.h, строка 48 · prototype

```
void SDaySequenceConditionSetPicker::RefreshListView()
```

[Разбор связанной реализации](symbols-0232.md#sym-231400)

Комментарий исходника

```
Populate VisibleConditionTags with the correct subset of AllConditionTags given our current search text.
```

<a id="sym-231418"></a>

## SDaySequenceConditionSetPicker::PopulateVisibleClasses

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetPicker.h, строка 55 · prototype

```
void SDaySequenceConditionSetPicker::PopulateVisibleClasses()
```

[Разбор связанной реализации](symbols-0232.md#sym-231402)

Комментарий исходника

```
Queries the asset registry to get all known condition tags.
```

<a id="sym-231419"></a>

## SDaySequenceConditionSetPicker::IsTagChecked

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetPicker.h, строка 61 · prototype

```
ECheckBoxState SDaySequenceConditionSetPicker::IsTagChecked(UClass * InTag)
```

[Разбор связанной реализации](symbols-0232.md#sym-231406)

Комментарий исходника

```
Functions for querying the condition set for information about a particular tag.
```

<a id="sym-231420"></a>

## SDaySequenceConditionSetPicker::PopulateCheckedTags

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetPicker.h, строка 62 · prototype

```
void SDaySequenceConditionSetPicker::PopulateCheckedTags()
```

[Разбор связанной реализации](symbols-0232.md#sym-231405)

<a id="sym-231421"></a>

## SDaySequenceConditionSetPicker::OnTagChecked

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetPicker.h, строка 66 · prototype

```
void SDaySequenceConditionSetPicker::OnTagChecked(UClass * NodeChecked)
```

[Разбор связанной реализации](symbols-0232.md#sym-231407)

Комментарий исходника

```
Functions for adding/removing tags to/from the condition set.
```

<a id="sym-231422"></a>

## SDaySequenceConditionSetPicker::OnTagUnchecked

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetPicker.h, строка 67 · prototype

```
void SDaySequenceConditionSetPicker::OnTagUnchecked(UClass * NodeUnchecked)
```

[Разбор связанной реализации](symbols-0232.md#sym-231408)

<a id="sym-231423"></a>

## SDaySequenceConditionSetPicker::OnUncheckAllTags

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetPicker.h, строка 68 · prototype

```
void SDaySequenceConditionSetPicker::OnUncheckAllTags()
```

[Разбор связанной реализации](symbols-0232.md#sym-231409)

<a id="sym-231424"></a>

## SDaySequenceConditionSetPicker::FlushHelperConditionSet

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionSetPicker.h, строка 71 · prototype

```
void SDaySequenceConditionSetPicker::FlushHelperConditionSet() const
```

[Разбор связанной реализации](symbols-0232.md#sym-231411)

Комментарий исходника

```
Brings the source condition set to parity with HelperConditionSet. Generally called immediately after modifying HelperConditionSet.
```

<a id="sym-231425"></a>

## SLATE_IMPLEMENT_WIDGET

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionTagChip.cpp, строка 20 · function

```
SLATE_IMPLEMENT_WIDGET(SDaySequenceConditionTagChip)
```

Границы Ctags · строки 20–26

```
23 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "Text", TextAttribute, EInvalidateWidgetReason::Layout)
24 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "ToolTipText", ToolTipTextAttribute, EInvalidateWidgetReason::Layout)
25 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "ExpectedValue", ExpectedValueAttribute, EInvalidateWidgetReason::Layout)
```

<a id="sym-231426"></a>

## SDaySequenceConditionTagChip::SDaySequenceConditionTagChip

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionTagChip.cpp, строка 28 · function

```
SDaySequenceConditionTagChip::SDaySequenceConditionTagChip()
```

AST · строки 28–32

```
29 Инициализирует — : ToolTipTextAttribute(*this) , TextAttribute(*this) , ExpectedValueAttribute(*this)
32 Пустое тело функции.
```

<a id="sym-231427"></a>

## SDaySequenceConditionTagChip::Construct

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionTagChip.cpp, строка 34 · function

```
void SDaySequenceConditionTagChip::Construct(const FArguments & InArgs)
```

AST · строки 34–146

```
36 Вызывает ToolTipTextAttribute.Assign(*this, InArgs._ToolTipText)
37 Вызывает TextAttribute.Assign(*this, InArgs._Text)
38 Вызывает ExpectedValueAttribute.Assign(*this, InArgs._ExpectedValue)
39 Записывает в OnClearPressed значение InArgs._OnClearPressed
40 Записывает в OnExpectedValueChanged значение InArgs._OnExpectedValueChanged
41 Записывает в TagClass значение InArgs._TagClass
43 Объявляет — TWeakPtr<SDaySequenceConditionTagChip> WeakSelf = StaticCastWeakPtr<SDaySequenceConditionTagChip>(AsWeak());
45 Операция — ChildSlot [ SNew(SBox) .HeightOverride(ChipHeight) [ SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .OnClicked_Lambda([WeakSelf]() { return FReply::Unhandled(); }) [ SNew(SHorizontalBox) // Expected Value Checkbox + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() .Padding(0.f) [ SNew(SCheckBox) .ToolTipText_Lambda([this]() { return FText::FromString(FString::Printf(TEXT("Determines what value the condition must return for it to be considered 'passing' for this sequence. Current Expected Value: %hs"), ExpectedValueAttribute.Get() ? "True" : "False")); }) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) { OnExpectedValueChanged.Execute(TagClass, NewState == ECheckBoxState::Checked); }) .IsChecked_Lambda([this]() { return ExpectedValueAttribute.Get() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ] // Condition Name + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(10.f, 0.f) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle( TEXT("PropertyWindow.NormalFont"))) .Text_Lambda([WeakSelf]() { const TSharedPtr<SDaySequenceConditionTagChip> Self = WeakSelf.Pin(); return Self.IsValid() ? Self->TextAttribute.Get() : FText::GetEmpty(); }) .ToolTipText_Lambda([WeakSelf]() { const TSharedPtr<SDaySequenceConditionTagChip> Self = WeakSelf.Pin(); return Self.IsValid() ? Self->ToolTipTextAttribute.Get() : FText::GetEmpty(); }) ] // Clear Button + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(0.f) [ SAssignNew(ClearButton, SButton) .Visibility_Lambda([WeakSelf]() { const TSharedPtr<SDaySequenceConditionTagChip> Self = WeakSelf.Pin(); return Self.IsValid() ? EVisibility::Visible : EVisibility::Collapsed; }) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ToolTipText(LOCTEXT("ClearTag", "Clear Tag")) .ContentPadding(0) .OnClicked_Lambda([WeakSelf]() { const TSharedPtr<SDaySequenceConditionTagChip> Self = WeakSelf.Pin(); if (Self.IsValid() && Self->OnClearPressed.IsBound()) { return Self->OnClearPressed.Execute(); } return FReply::Unhandled(); }) [ SNew(SImage) .ColorAndOpacity_Lambda([WeakSelf]() { const TSharedPtr<SDaySequenceConditionTagChip> Self = WeakSelf.Pin(); if (Self.IsValid() && Self->ClearButton.IsValid()) { return Self->ClearButton->IsHovered() ? FStyleColors::White : FStyleColors::Foreground; } return FStyleColors::Foreground; }) .Image(FAppStyle::GetBrush("Icons.X")) .DesiredSizeOverride(FVector2D(12.f, 12.f)) ] ] ] ] ]
```

<a id="sym-231428"></a>

## SDaySequenceConditionTagChip::Construct::__anon6e8756320102

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionTagChip.cpp, строка 54 · function

```
SDaySequenceConditionTagChip::Construct::__anon6e8756320102()
```

Лямбда AST · строки 54–56

```
53 Захват лямбды — [WeakSelf]
55 Возвращает FReply::Unhandled()
```

<a id="sym-231429"></a>

## SDaySequenceConditionTagChip::Construct::__anon6e8756320202

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionTagChip.cpp, строка 69 · function

```
SDaySequenceConditionTagChip::Construct::__anon6e8756320202()
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — [this]
70 Возвращает FText::FromString(FString::Printf(TEXT("Determines what value the condition must return for it to be considered 'passing' for this sequence. Current Expected Value: %hs"), ExpectedValueAttribute.Get() ? "True" : "False"))
```

<a id="sym-231430"></a>

## SDaySequenceConditionTagChip::Construct::__anon6e8756320302

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionTagChip.cpp, строка 73 · function

```
SDaySequenceConditionTagChip::Construct::__anon6e8756320302(ECheckBoxState NewState)
```

Лямбда AST · строки 73–75

```
72 Захват лямбды — [this]
74 Вызывает OnExpectedValueChanged.Execute(TagClass, NewState == ECheckBoxState::Checked)
```

<a id="sym-231431"></a>

## SDaySequenceConditionTagChip::Construct::__anon6e8756320402

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionTagChip.cpp, строка 77 · function

```
SDaySequenceConditionTagChip::Construct::__anon6e8756320402()
```

Лямбда AST · строки 77–79

```
76 Захват лямбды — [this]
78 Возвращает ExpectedValueAttribute.Get() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-231432"></a>

## SDaySequenceConditionTagChip::Construct::__anon6e8756320502

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionTagChip.cpp, строка 91 · function

```
SDaySequenceConditionTagChip::Construct::__anon6e8756320502()
```

Лямбда AST · строки 91–94

```
90 Захват лямбды — [WeakSelf]
92 Объявляет — const TSharedPtr<SDaySequenceConditionTagChip> Self = WeakSelf.Pin();
93 Возвращает Self.IsValid() ? Self->TextAttribute.Get() : FText::GetEmpty()
```

<a id="sym-231433"></a>

## SDaySequenceConditionTagChip::Construct::__anon6e8756320602

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionTagChip.cpp, строка 96 · function

```
SDaySequenceConditionTagChip::Construct::__anon6e8756320602()
```

Лямбда AST · строки 96–99

```
95 Захват лямбды — [WeakSelf]
97 Объявляет — const TSharedPtr<SDaySequenceConditionTagChip> Self = WeakSelf.Pin();
98 Возвращает Self.IsValid() ? Self->ToolTipTextAttribute.Get() : FText::GetEmpty()
```

<a id="sym-231434"></a>

## SDaySequenceConditionTagChip::Construct::__anon6e8756320702

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionTagChip.cpp, строка 111 · function

```
SDaySequenceConditionTagChip::Construct::__anon6e8756320702()
```

Лямбда AST · строки 111–114

```
110 Захват лямбды — [WeakSelf]
112 Объявляет — const TSharedPtr<SDaySequenceConditionTagChip> Self = WeakSelf.Pin();
113 Возвращает Self.IsValid() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-231435"></a>

## SDaySequenceConditionTagChip::Construct::__anon6e8756320802

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionTagChip.cpp, строка 120 · function

```
SDaySequenceConditionTagChip::Construct::__anon6e8756320802()
```

Лямбда AST · строки 120–127

```
119 Захват лямбды — [WeakSelf]
121 Объявляет — const TSharedPtr<SDaySequenceConditionTagChip> Self = WeakSelf.Pin();
122 Если (Self.IsValid() && Self->OnClearPressed.IsBound())
124   Возвращает Self->OnClearPressed.Execute()
126 Возвращает FReply::Unhandled()
```

<a id="sym-231436"></a>

## SDaySequenceConditionTagChip::Construct::__anon6e8756320902

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionTagChip.cpp, строка 131 · function

```
SDaySequenceConditionTagChip::Construct::__anon6e8756320902()
```

Лямбда AST · строки 131–138

```
130 Захват лямбды — [WeakSelf]
132 Объявляет — const TSharedPtr<SDaySequenceConditionTagChip> Self = WeakSelf.Pin();
133 Если (Self.IsValid() && Self->ClearButton.IsValid())
135   Возвращает Self->ClearButton->IsHovered() ? FStyleColors::White : FStyleColors::Foreground
137 Возвращает FStyleColors::Foreground
```

<a id="sym-231437"></a>

## SDaySequenceConditionTagChip::DECLARE_DELEGATE_RetVal

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionTagChip.h, строка 19 · prototype

```
SDaySequenceConditionTagChip::DECLARE_DELEGATE_RetVal(FReply,FOnClearPressed)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnClearPressed). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-231438"></a>

## SDaySequenceConditionTagChip::DECLARE_DELEGATE_TwoParams

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionTagChip.h, строка 20 · function

```
SDaySequenceConditionTagChip::DECLARE_DELEGATE_TwoParams(FOnExpectedValueChanged,UClass *,bool)
```

Границы Ctags · строки 20–23

```
23 Пустое тело функции.
```

<a id="sym-231439"></a>

## SDaySequenceConditionTagChip::SLATE_ARGUMENT

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionTagChip.h, строка 25 · prototype

```
SDaySequenceConditionTagChip::SLATE_ARGUMENT(UClass *,TagClass)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The condition subclass associated with this chip.
```

<a id="sym-231440"></a>

## SDaySequenceConditionTagChip::SDaySequenceConditionTagChip

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionTagChip.h, строка 43 · prototype

```
SDaySequenceConditionTagChip::SDaySequenceConditionTagChip()
```

[Разбор связанной реализации](symbols-0232.md#sym-231426)

<a id="sym-231441"></a>

## SDaySequenceConditionTagChip::Construct

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceConditionTagChip.h, строка 44 · prototype

```
void SDaySequenceConditionTagChip::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0232.md#sym-231427)

<a id="sym-231442"></a>

## SDaySequencePreviewTimeSlider::Construct

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequencePreviewTimeSlider.cpp, строка 13 · function

```
void SDaySequencePreviewTimeSlider::Construct(const FArguments & InArgs)
```

AST · строки 13–68

```
15 Объявляет — IDaySequenceEditorModule* DaySequenceEditorModule = FModuleManager::GetModulePtr<IDaySequenceEditorModule>("DaySequenceEditor");
16 Записывает в DaySequenceActorPreview значение &DaySequenceEditorModule->GetDaySequenceActorPreview()
18 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot().AutoHeight() .Padding(0, 5, 10, 5) [ SNew(SSimpleTimeSlider) .IsEnabled_Lambda([this]() { return DaySequenceActorPreview->IsPreviewEnabled(); }) .AllowPan(false) .AllowZoom(false) .DesiredSize({100,24}) .ViewRange_Lambda([this]() { return TRange<double>(0.,DaySequenceActorPreview->GetDayLength()); }) .ClampRange_Lambda([this]() { return TRange<double>(0.,DaySequenceActorPreview->GetDayLength()); }) .ClampRangeHighlightSize(0.15f) .ClampRangeHighlightColor_Lambda([this]() { return (DaySequenceActorPreview->IsPreviewEnabled() ? FLinearColor::Red.CopyWithNewOpacity(0.5f) : FLinearColor::Gray.CopyWithNewOpacity(0.5f)); }) .ScrubPosition_Lambda([this]() { return DaySequenceActorPreview->GetPreviewTime(); }) // TODO: Hook into FLevelEditorSequencerIntegration to defer details updates (OnBeginDeferUpdates/OnEndDeferUpdates) //.OnBeginScrubberMovement_Lambda([this](){}) //.OnEndScrubberMovement_Lambda([this](){}) .OnScrubPositionChanged_Lambda( [this](double NewScrubTime, bool /*bIsScrubbing*/) { if (ADaySequenceActor* PreviewActor = DaySequenceActorPreview->GetPreviewActor().Get()) { PreviewActor->SetTimeOfDayPreview(NewScrubTime); } }) ] +SVerticalBox::Slot().AutoHeight() .HAlign(HAlign_Center) .Padding(0, 5, 10, 5) [ DaySequenceActorPreview->MakeTransportControls(false) ] ]
```

<a id="sym-231443"></a>

## SDaySequencePreviewTimeSlider::Construct::__anon3c538a9f0102

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequencePreviewTimeSlider.cpp, строка 26 · function

```
SDaySequencePreviewTimeSlider::Construct::__anon3c538a9f0102()
```

Лямбда AST · строки 26–28

```
25 Захват лямбды — [this]
27 Возвращает DaySequenceActorPreview->IsPreviewEnabled()
```

<a id="sym-231444"></a>

## SDaySequencePreviewTimeSlider::Construct::__anon3c538a9f0202

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequencePreviewTimeSlider.cpp, строка 33 · function

```
SDaySequencePreviewTimeSlider::Construct::__anon3c538a9f0202()
```

Лямбда AST · строки 33–35

```
32 Захват лямбды — [this]
34 Возвращает TRange<double>(0.,DaySequenceActorPreview->GetDayLength())
```

<a id="sym-231445"></a>

## SDaySequencePreviewTimeSlider::Construct::__anon3c538a9f0302

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequencePreviewTimeSlider.cpp, строка 37 · function

```
SDaySequencePreviewTimeSlider::Construct::__anon3c538a9f0302()
```

Лямбда AST · строки 37–39

```
36 Захват лямбды — [this]
38 Возвращает TRange<double>(0.,DaySequenceActorPreview->GetDayLength())
```

<a id="sym-231446"></a>

## SDaySequencePreviewTimeSlider::Construct::__anon3c538a9f0402

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequencePreviewTimeSlider.cpp, строка 42 · function

```
SDaySequencePreviewTimeSlider::Construct::__anon3c538a9f0402()
```

Лямбда AST · строки 42–44

```
41 Захват лямбды — [this]
43 Возвращает (DaySequenceActorPreview->IsPreviewEnabled() ? FLinearColor::Red.CopyWithNewOpacity(0.5f) : FLinearColor::Gray.CopyWithNewOpacity(0.5f))
```

<a id="sym-231447"></a>

## SDaySequencePreviewTimeSlider::Construct::__anon3c538a9f0502

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequencePreviewTimeSlider.cpp, строка 46 · function

```
SDaySequencePreviewTimeSlider::Construct::__anon3c538a9f0502()
```

Лямбда AST · строки 46–48

```
45 Захват лямбды — [this]
47 Возвращает DaySequenceActorPreview->GetPreviewTime()
```

<a id="sym-231448"></a>

## SDaySequencePreviewTimeSlider::Construct::__anon3c538a9f0602

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequencePreviewTimeSlider.cpp, строка 54 · function

```
SDaySequencePreviewTimeSlider::Construct::__anon3c538a9f0602(double NewScrubTime, bool )
```

Лямбда AST · строки 54–59

```
53 Захват лямбды — [this]
55 Если (ADaySequenceActor* PreviewActor = DaySequenceActorPreview->GetPreviewActor().Get())
57   Вызывает PreviewActor->SetTimeOfDayPreview(NewScrubTime)
```

<a id="sym-231449"></a>

## SDaySequencePreviewTimeSlider::SLATE_BEGIN_ARGS

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequencePreviewTimeSlider.h, строка 13 · function

```
SDaySequencePreviewTimeSlider::SLATE_BEGIN_ARGS(SDaySequencePreviewTimeSlider)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-231450"></a>

## SDaySequencePreviewTimeSlider::SLATE_END_ARGS

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequencePreviewTimeSlider.h, строка 15 · prototype

```
SDaySequencePreviewTimeSlider::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-231451"></a>

## FDaySequenceSCSEditorUICustomization::HideComponentsFilterBox

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceSettings.cpp, строка 22 · function

```
bool FDaySequenceSCSEditorUICustomization::HideComponentsFilterBox(TArrayView<UObject * > Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–22

```
22 Возвращает true
```

<a id="sym-231452"></a>

## FDaySequenceSCSEditorUICustomization::HideBlueprintButtons

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceSettings.cpp, строка 23 · function

```
bool FDaySequenceSCSEditorUICustomization::HideBlueprintButtons(TArrayView<UObject * > Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–23

```
23 Возвращает true
```

<a id="sym-231453"></a>

## SDaySequenceSettings::Construct

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceSettings.cpp, строка 32 · function

```
void SDaySequenceSettings::Construct(const FArguments & InArgs)
```

AST · строки 32–92

```
34 Вызывает FEditorDelegates::MapChange.AddSP(this, &SDaySequenceSettings::OnMapChanged)
36 Вызывает UpdateDaySequenceActor()
38 Объявляет — TSharedRef<SSubobjectInstanceEditor> SubObjectEditorRef = SNew(SSubobjectInstanceEditor) .ObjectContext(this, &SDaySequenceSettings::GetObjectContext) //.AllowEditing(this, &SActorDetails::GetAllowComponentTreeEditing) .OnSelectionUpdated(this, &SDaySequenceSettings::OnSubobjectEditorTreeViewSelectionChanged);
46 Вызывает SubObjectEditorRef->SetUICustomization(MakeShared<FDaySequenceSCSEditorUICustomization>())
48 Записывает в SubobjectEditor значение SubObjectEditorRef
50 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
52 Объявляет — FDetailsViewArgs DetailsViewArgs;
53 Записывает в DetailsViewArgs.bShowObjectLabel значение false
54 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
56 Объявляет — TSharedRef<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
57 Записывает в ComponentDetailsView значение DetailsView
59 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Top) .Padding(10, 4) .AutoHeight() [ SNew(SSegmentedControl<ESettingsSection>) .OnValueChanged(this, &SDaySequenceSettings::OnSettingsSectionChanged) + SSegmentedControl<ESettingsSection>::Slot(ESettingsSection::Environment) .Text(LOCTEXT("EnvironmentSettings", "Environment")) .ToolTip(LOCTEXT("EnvironmentSettings_ToolTip", "Set up the Day environment")) + SSegmentedControl<ESettingsSection>::Slot(ESettingsSection::TimeOfDay) .Text(LOCTEXT("DaySequenceSettings", "Time of Day")) .ToolTip(LOCTEXT("DaySequenceSettings_ToolTip", "Specify time of day settings")) ] + SVerticalBox::Slot() [ SAssignNew(SettingsSwitcher, SWidgetSwitcher) + SWidgetSwitcher::Slot() [ MakeEnvironmentPanel() ] + SWidgetSwitcher::Slot() [ MakeEditDaySequencePanel() ] ] ]
91 Вызывает SettingsSwitcher->SetActiveWidgetIndex(0)
```

<a id="sym-231454"></a>

## SDaySequenceSettings::OnSettingsSectionChanged

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceSettings.cpp, строка 94 · function

```
void SDaySequenceSettings::OnSettingsSectionChanged(ESettingsSection NewSection)
```

Передаёт управление SettingsSwitcher->SetActiveWidgetIndex с аргументами NewSection == ESettingsSection::Environment ? 0 : 1. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает SettingsSwitcher->SetActiveWidgetIndex(NewSection == ESettingsSection::Environment ? 0 : 1)
```

<a id="sym-231455"></a>

## SDaySequenceSettings::OnMapChanged

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceSettings.cpp, строка 99 · function

```
void SDaySequenceSettings::OnMapChanged(uint32 Flags)
```

AST · строки 99–105

```
101 Если (Flags == MapChangeEventFlags::NewMap)
103   Вызывает UpdateDaySequenceActor()
```

<a id="sym-231456"></a>

## SDaySequenceSettings::GetObjectContext

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceSettings.cpp, строка 107 · function

```
UObject * SDaySequenceSettings::GetObjectContext() const
```

Возвращает результат EditorDaySequenceActor.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает EditorDaySequenceActor.Get()
```

<a id="sym-231457"></a>

## SDaySequenceSettings::UpdateDaySequenceActor

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceSettings.cpp, строка 112 · function

```
void SDaySequenceSettings::UpdateDaySequenceActor()
```

AST · строки 112–121

```
114 Записывает в EditorDaySequenceActor значение nullptr
116 Если (GEditor)
118   Объявляет — UDaySequenceSubsystem* TODSubsystem = GEditor->GetEditorWorldContext().World()->GetSubsystem<UDaySequenceSubsystem>();
119   Записывает в EditorDaySequenceActor значение TODSubsystem->GetDaySequenceActor()
```

<a id="sym-231458"></a>

## SDaySequenceSettings::OnEditDaySequenceClicked

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceSettings.cpp, строка 123 · function

```
FReply SDaySequenceSettings::OnEditDaySequenceClicked()
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает FReply::Handled()
```

<a id="sym-231459"></a>

## SDaySequenceSettings::OnSubobjectEditorTreeViewSelectionChanged

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceSettings.cpp, строка 128 · function

```
void SDaySequenceSettings::OnSubobjectEditorTreeViewSelectionChanged(const TArray<TSharedPtr<FSubobjectEditorTreeNode>> & SelectedNodes)
```

AST · строки 128–142

```
130 Объявляет — TArray<UObject*> Objects;
131 Вызывает Objects.Reserve(SelectedNodes.Num())
133 Перебор — for (const TSharedPtr<FSubobjectEditorTreeNode>& Node : SelectedNodes)
135   Если (const UObject* Object = Node->GetObject())
137     Вызывает Objects.Add(const_cast<UObject*>(Object))
141 Вызывает ComponentDetailsView->SetObjects(Objects)
```

<a id="sym-231460"></a>

## SDaySequenceSettings::MakeEnvironmentPanel

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceSettings.cpp, строка 144 · function

```
TSharedRef<SWidget> SDaySequenceSettings::MakeEnvironmentPanel()
```

AST · строки 144–181

```
146 Вызывает check(SubobjectEditor.IsValid() && ComponentDetailsView.IsValid())
147 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(10, 4, 4, 4) [ SubobjectEditor->GetToolButtonsBox().ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4) .VAlign(VAlign_Center) [ SNew(SPositiveActionButton) .Text(LOCTEXT("EditDaySequence", "Edit Day Sequence")) .OnClicked(this, &SDaySequenceSettings::OnEditDaySequenceClicked) ] ] + SVerticalBox::Slot() [ SNew(SSplitter) .Orientation(Orient_Vertical) + SSplitter::Slot() [ SubobjectEditor.ToSharedRef() ] + SSplitter::Slot() [ ComponentDetailsView.ToSharedRef() ] ]
```

<a id="sym-231461"></a>

## SDaySequenceSettings::MakeEditDaySequencePanel

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceSettings.cpp, строка 183 · function

```
TSharedRef<SWidget> SDaySequenceSettings::MakeEditDaySequencePanel()
```

AST · строки 183–188

```
185 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight()
```

<a id="sym-231462"></a>

## SDaySequenceSettings::SLATE_BEGIN_ARGS

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceSettings.h, строка 17 · function

```
SDaySequenceSettings::SLATE_BEGIN_ARGS(SDaySequenceSettings)
```

AST · строки 17–18

```
18 Пустое тело функции.
```

<a id="sym-231463"></a>

## SDaySequenceSettings::Construct

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceSettings.h, строка 22 · prototype

```
void SDaySequenceSettings::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0232.md#sym-231453)

<a id="sym-231464"></a>

## SDaySequenceSettings::OnSettingsSectionChanged

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceSettings.h, строка 25 · prototype

```
void SDaySequenceSettings::OnSettingsSectionChanged(ESettingsSection NewSection)
```

[Разбор связанной реализации](symbols-0232.md#sym-231454)

<a id="sym-231465"></a>

## SDaySequenceSettings::OnMapChanged

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceSettings.h, строка 26 · prototype

```
void SDaySequenceSettings::OnMapChanged(uint32 Flags)
```

[Разбор связанной реализации](symbols-0232.md#sym-231455)

<a id="sym-231466"></a>

## SDaySequenceSettings::GetObjectContext

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceSettings.h, строка 27 · prototype

```
UObject * SDaySequenceSettings::GetObjectContext() const
```

[Разбор связанной реализации](symbols-0232.md#sym-231456)

<a id="sym-231467"></a>

## SDaySequenceSettings::UpdateDaySequenceActor

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceSettings.h, строка 28 · prototype

```
void SDaySequenceSettings::UpdateDaySequenceActor()
```

[Разбор связанной реализации](symbols-0232.md#sym-231457)

<a id="sym-231468"></a>

## SDaySequenceSettings::OnEditDaySequenceClicked

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceSettings.h, строка 29 · prototype

```
FReply SDaySequenceSettings::OnEditDaySequenceClicked()
```

[Разбор связанной реализации](symbols-0232.md#sym-231458)

<a id="sym-231469"></a>

## SDaySequenceSettings::OnSubobjectEditorTreeViewSelectionChanged

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceSettings.h, строка 30 · prototype

```
void SDaySequenceSettings::OnSubobjectEditorTreeViewSelectionChanged(const TArray<TSharedPtr<FSubobjectEditorTreeNode>> & SelectedNodes)
```

[Разбор связанной реализации](symbols-0232.md#sym-231459)

<a id="sym-231470"></a>

## SDaySequenceSettings::MakeEnvironmentPanel

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceSettings.h, строка 32 · prototype

```
TSharedRef<SWidget> SDaySequenceSettings::MakeEnvironmentPanel()
```

[Разбор связанной реализации](symbols-0232.md#sym-231460)

<a id="sym-231471"></a>

## SDaySequenceSettings::MakeEditDaySequencePanel

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Private/SDaySequenceSettings.h, строка 33 · prototype

```
TSharedRef<SWidget> SDaySequenceSettings::MakeEditDaySequencePanel()
```

[Разбор связанной реализации](symbols-0232.md#sym-231461)

<a id="sym-231472"></a>

## FDaySequenceConditionSetCustomization::MakeInstance

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Public/DaySequenceConditionSetCustomization.h, строка 13 · prototype

```
TSharedRef<IPropertyTypeCustomization> FDaySequenceConditionSetCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0232.md#sym-231040)

<a id="sym-231473"></a>

## FDaySequenceConditionSetCustomization::CustomizeHeader

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Public/DaySequenceConditionSetCustomization.h, строка 16 · prototype

```
void FDaySequenceConditionSetCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0232.md#sym-231041)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-231474"></a>

## FDaySequenceConditionSetCustomization::CustomizeChildren

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Public/DaySequenceConditionSetCustomization.h, строка 17 · prototype

```
void FDaySequenceConditionSetCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0232.md#sym-231042)

<a id="sym-231475"></a>

## FDaySequenceEditorSpawnRegister::FDaySequenceEditorSpawnRegister

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Public/DaySequenceEditorSpawnRegister.h, строка 30 · prototype

```
UE_API FDaySequenceEditorSpawnRegister::FDaySequenceEditorSpawnRegister()
```

[Разбор связанной реализации](symbols-0232.md#sym-231169)

Комментарий исходника

```
Constructor
```

<a id="sym-231476"></a>

## FDaySequenceEditorSpawnRegister::~FDaySequenceEditorSpawnRegister

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Public/DaySequenceEditorSpawnRegister.h, строка 33 · prototype

```
UE_API FDaySequenceEditorSpawnRegister::~FDaySequenceEditorSpawnRegister()
```

[Разбор связанной реализации](symbols-0232.md#sym-231170)

Комментарий исходника

```
Destructor.
```

<a id="sym-231477"></a>

## FDaySequenceEditorSpawnRegister::SetSequencer

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Public/DaySequenceEditorSpawnRegister.h, строка 36 · prototype

```
UE_API void FDaySequenceEditorSpawnRegister::SetSequencer(const TSharedPtr<ISequencer> & Sequencer)
```

[Разбор связанной реализации](symbols-0232.md#sym-231177)

<a id="sym-231478"></a>

## FDaySequenceEditorSpawnRegister::SpawnObject

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Public/DaySequenceEditorSpawnRegister.h, строка 40 · prototype

```
UE_API UObject * FDaySequenceEditorSpawnRegister::SpawnObject(FMovieSceneSpawnable & Spawnable,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-0232.md#sym-231171)

Комментарий исходника

```
FDaySequenceSpawnRegister interface
```

<a id="sym-231479"></a>

## FDaySequenceEditorSpawnRegister::PreDestroyObject

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Public/DaySequenceEditorSpawnRegister.h, строка 41 · prototype

```
UE_API void FDaySequenceEditorSpawnRegister::PreDestroyObject(UObject & Object,const FGuid & BindingId,int32 BindingIndex,FMovieSceneSequenceIDRef TemplateID)
```

[Разбор связанной реализации](symbols-0232.md#sym-231172)

<a id="sym-231480"></a>

## FDaySequenceEditorSpawnRegister::CreateNewSpawnableType

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Public/DaySequenceEditorSpawnRegister.h, строка 43 · prototype

```
UE_API TValueOrError<FNewSpawnable,FText> FDaySequenceEditorSpawnRegister::CreateNewSpawnableType(UObject & SourceObject,UMovieScene & OwnerMovieScene,UActorFactory * ActorFactory=nullptr)
```

[Разбор связанной реализации](symbols-0232.md#sym-231182)

<a id="sym-231481"></a>

## FDaySequenceEditorSpawnRegister::SaveDefaultSpawnableState

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Public/DaySequenceEditorSpawnRegister.h, строка 44 · prototype

```
UE_API void FDaySequenceEditorSpawnRegister::SaveDefaultSpawnableState(FMovieSceneSpawnable & Spawnable,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-0232.md#sym-231173)

<a id="sym-231482"></a>

## FDaySequenceEditorSpawnRegister::SetupDefaultsForSpawnable

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Public/DaySequenceEditorSpawnRegister.h, строка 45 · prototype

```
UE_API void FDaySequenceEditorSpawnRegister::SetupDefaultsForSpawnable(UObject * SpawnedObject,const FGuid & Guid,const TOptional<FTransformData> & TransformData,TSharedRef<ISequencer> Sequencer,USequencerSettings * Settings)
```

[Разбор связанной реализации](symbols-0232.md#sym-231183)

<a id="sym-231483"></a>

## FDaySequenceEditorSpawnRegister::HandleConvertPossessableToSpawnable

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Public/DaySequenceEditorSpawnRegister.h, строка 46 · prototype

```
UE_API void FDaySequenceEditorSpawnRegister::HandleConvertPossessableToSpawnable(UObject * OldObject,TSharedRef<const FSharedPlaybackState> SharedPlaybackState,TOptional<FTransformData> & OutTransformData)
```

[Разбор связанной реализации](symbols-0232.md#sym-231184)

<a id="sym-231484"></a>

## FDaySequenceEditorSpawnRegister::CanConvertSpawnableToPossessable

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Public/DaySequenceEditorSpawnRegister.h, строка 47 · prototype

```
UE_API bool FDaySequenceEditorSpawnRegister::CanConvertSpawnableToPossessable(FMovieSceneSpawnable & Spawnable) const
```

[Разбор связанной реализации](symbols-0232.md#sym-231185)

<a id="sym-231485"></a>

## FDaySequenceEditorSpawnRegister::HandleActorSelectionChanged

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Public/DaySequenceEditorSpawnRegister.h, строка 52 · prototype

```
UE_API void FDaySequenceEditorSpawnRegister::HandleActorSelectionChanged(const TArray<UObject * > & NewSelection,bool bForceRefresh)
```

[Разбор связанной реализации](symbols-0232.md#sym-231178)

Комментарий исходника

```
Called when the editor selection has changed.
```

<a id="sym-231486"></a>

## FDaySequenceEditorSpawnRegister::SaveDefaultSpawnableState

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Public/DaySequenceEditorSpawnRegister.h, строка 56 · prototype

```
UE_API void FDaySequenceEditorSpawnRegister::SaveDefaultSpawnableState(const FGuid & Guid,int32 BindingIndex,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-0232.md#sym-231174)

Комментарий исходника

```
Saves the default state for the specified spawnable, if an instance for it currently exists
```

<a id="sym-231487"></a>

## FDaySequenceEditorSpawnRegister::SaveDefaultSpawnableStateImpl

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Public/DaySequenceEditorSpawnRegister.h, строка 57 · prototype

```
UE_API void FDaySequenceEditorSpawnRegister::SaveDefaultSpawnableStateImpl(FMovieSceneSpawnable & Spawnable,UMovieSceneSequence * Sequence,UObject * SpawnedObject,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-0232.md#sym-231175)

<a id="sym-231488"></a>

## FDaySequenceEditorSpawnRegister::OnObjectsReplaced

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Public/DaySequenceEditorSpawnRegister.h, строка 61 · prototype

```
UE_API void FDaySequenceEditorSpawnRegister::OnObjectsReplaced(const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

[Разбор связанной реализации](symbols-0232.md#sym-231179)

Комментарий исходника

```
Called from the editor when a blueprint object replacement has occurred
```

<a id="sym-231489"></a>

## FDaySequenceEditorSpawnRegister::OnObjectModified

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Public/DaySequenceEditorSpawnRegister.h, строка 64 · prototype

```
UE_API void FDaySequenceEditorSpawnRegister::OnObjectModified(UObject * ModifiedObject)
```

[Разбор связанной реализации](symbols-0232.md#sym-231180)

Комментарий исходника

```
Called whenever an object is modified in the editor
```

<a id="sym-231490"></a>

## FDaySequenceEditorSpawnRegister::OnPreObjectSaved

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Public/DaySequenceEditorSpawnRegister.h, строка 67 · prototype

```
UE_API void FDaySequenceEditorSpawnRegister::OnPreObjectSaved(UObject * Object,FObjectPreSaveContext SaveContext)
```

[Разбор связанной реализации](symbols-0232.md#sym-231181)

Комментарий исходника

```
Called before an object is saved in the editor
```

<a id="sym-231491"></a>

## FDaySequenceEditorSpawnRegister::FTrackedObjectState::FTrackedObjectState

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Public/DaySequenceEditorSpawnRegister.h, строка 72 · function

```
FDaySequenceEditorSpawnRegister::FTrackedObjectState::FTrackedObjectState(FMovieSceneSequenceIDRef InTemplateID,const FGuid & InObjectBindingID)
```

AST · строки 72–72

```
72 Инициализирует — : TemplateID(InTemplateID), ObjectBindingID(InObjectBindingID), bHasBeenModified(false)
72 Пустое тело функции.
```

<a id="sym-231492"></a>

## FDaySequenceTimeDetailsCustomization::MakeInstance

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Public/DaySequenceTimeDetailsCustomization.h, строка 20 · function

```
TSharedRef<IPropertyTypeCustomization> FDaySequenceTimeDetailsCustomization::MakeInstance()
```

AST · строки 20–23

```
22 Возвращает MakeShared<FDaySequenceTimeDetailsCustomization>()
```

<a id="sym-231493"></a>

## FDaySequenceTimeDetailsCustomization::FDaySequenceTimeDetailsCustomization

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Public/DaySequenceTimeDetailsCustomization.h, строка 25 · function

```
FDaySequenceTimeDetailsCustomization::FDaySequenceTimeDetailsCustomization()
```

AST · строки 25–26

```
26 Пустое тело функции.
```

<a id="sym-231494"></a>

## FDaySequenceTimeDetailsCustomization::CustomizeHeader

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Public/DaySequenceTimeDetailsCustomization.h, строка 29 · function

```
void FDaySequenceTimeDetailsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-231495"></a>

## FDaySequenceTimeDetailsCustomization::CustomizeChildren

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Public/DaySequenceTimeDetailsCustomization.h, строка 30 · prototype

```
void FDaySequenceTimeDetailsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0232.md#sym-231342)

<a id="sym-231496"></a>

## FDaySequenceTimeDetailsCustomization::OnGetTimeText

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Public/DaySequenceTimeDetailsCustomization.h, строка 33 · prototype

```
FText FDaySequenceTimeDetailsCustomization::OnGetTimeText() const
```

[Разбор связанной реализации](symbols-0232.md#sym-231344)

<a id="sym-231497"></a>

## FDaySequenceTimeDetailsCustomization::OnTimeTextCommitted

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Public/DaySequenceTimeDetailsCustomization.h, строка 34 · prototype

```
void FDaySequenceTimeDetailsCustomization::OnTimeTextCommitted(const FText & InText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0232.md#sym-231345)

<a id="sym-231498"></a>

## IDaySequenceEditorModule::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Public/IDaySequenceEditorModule.h, строка 15 · prototype

```
IDaySequenceEditorModule::DECLARE_MULTICAST_DELEGATE_OneParam(FAllowPlaybackContext,bool &)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FAllowPlaybackContext,bool &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-231499"></a>

## IDaySequenceEditorModule::OnComputePlaybackContext

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Public/IDaySequenceEditorModule.h, строка 16 · prototype

```
FAllowPlaybackContext & IDaySequenceEditorModule::OnComputePlaybackContext()
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-231500"></a>

## IDaySequenceEditorModule::GetDaySequenceActorPreview

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Public/IDaySequenceEditorModule.h, строка 18 · prototype

```
FDaySequenceActorPreview & IDaySequenceEditorModule::GetDaySequenceActorPreview()
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-231501"></a>

## IDaySequenceEditorModule::DECLARE_MULTICAST_DELEGATE

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Public/IDaySequenceEditorModule.h, строка 20 · prototype

```
IDaySequenceEditorModule::DECLARE_MULTICAST_DELEGATE(FPreSelectDaySequenceActor)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FPreSelectDaySequenceActor). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-231502"></a>

## IDaySequenceEditorModule::OnPreSelectDaySequenceActor

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Public/IDaySequenceEditorModule.h, строка 21 · prototype

```
FPreSelectDaySequenceActor & IDaySequenceEditorModule::OnPreSelectDaySequenceActor()
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-231503"></a>

## IDaySequenceEditorModule::DECLARE_MULTICAST_DELEGATE

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Public/IDaySequenceEditorModule.h, строка 23 · prototype

```
IDaySequenceEditorModule::DECLARE_MULTICAST_DELEGATE(FPostSelectDaySequenceActor)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FPostSelectDaySequenceActor). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-231504"></a>

## IDaySequenceEditorModule::OnPostSelectDaySequenceActor

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Public/IDaySequenceEditorModule.h, строка 24 · prototype

```
FPostSelectDaySequenceActor & IDaySequenceEditorModule::OnPostSelectDaySequenceActor()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-231505"></a>

## IDaySequenceEditorToolkit::GetSequencer

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/Public/IDaySequenceEditorToolkit.h, строка 16 · prototype

```
TSharedPtr<ISequencer> IDaySequenceEditorToolkit::GetSequencer() const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-231506"></a>

## __anon3325979f0102

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 34 · function

```
__anon3325979f0102(const TArray<FString>& Args)
```

Лямбда AST с фрагментами · строки 34–54

```
33 Захват лямбды — []
35 Объявляет — TSharedPtr<IInstallBundleManager> InstallBundleManager = IInstallBundleManager::GetPlatformInstallBundleManager();
36 Если (InstallBundleManager == nullptr)
38   Вызывает LOG_INSTALL_BUNDLE_MAN(Error, TEXT("RequestBundle: InstallBundleManager not found!"))
40 Иначе
40   Если (InstallBundleManager->GetInitState() != EInstallBundleManagerInitState::Succeeded)
42     Вызывает LOG_INSTALL_BUNDLE_MAN(Error, TEXT("RequestBundle: InstallBundleManager not initialized!"))
44   Иначе
44     Если (Args.Num() == 0)
46       Вызывает LOG_INSTALL_BUNDLE_MAN(Display, TEXT("RequestBundle: Usage:\n") TEXT("RequestBundle <BundleName>"))
49     Иначе
51       Вызывает LOG_INSTALL_BUNDLE_MAN(Warning, TEXT("Requesting bundle %s"), *Args[0])
52       Вызывает InstallBundleManager->RequestUpdateContent(FName(*Args[0]), EInstallBundleRequestFlags::Defaults)
```

<a id="sym-231507"></a>

## __anon3325979f0202

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 61 · function

```
__anon3325979f0202(const TArray<FString>& Args)
```

Лямбда AST с фрагментами · строки 61–89

```
60 Захват лямбды — []
62 Объявляет — TSharedPtr<IInstallBundleManager> InstallBundleManager = IInstallBundleManager::GetPlatformInstallBundleManager();
63 Если (InstallBundleManager == nullptr)
65   Вызывает LOG_INSTALL_BUNDLE_MAN(Error, TEXT("RequestReleaseBundle: InstallBundleManager not found!"))
66   Завершает вызов без значения
68 Если (InstallBundleManager->GetInitState() != EInstallBundleManagerInitState::Succeeded)
70   Вызывает LOG_INSTALL_BUNDLE_MAN(Error, TEXT("RequestReleaseBundle: InstallBundleManager not initialized!"))
71   Завершает вызов без значения
73 Если (Args.Num() != 1)
75   Вызывает LOG_INSTALL_BUNDLE_MAN(Display, TEXT("RequestReleaseBundle: Usage:\n") TEXT("RequestReleaseBundle <BundleName>"))
77   Завершает вызов без значения
79 Объявляет — TValueOrError<FInstallBundleCombinedInstallState, EInstallBundleResult> InstallState = InstallBundleManager->GetInstallStateSynchronous(FName(*Args[0]), false);
80 Если (InstallState.HasValue())
82   Вызывает LOG_INSTALL_BUNDLE_MAN(Warning, TEXT("Requesting to uninstall bundle %s"), *Args[0])
83   Вызывает InstallBundleManager->RequestReleaseContent(FName(*Args[0]), EInstallBundleReleaseRequestFlags::ExplicitRemoveList | EInstallBundleReleaseRequestFlags::RemoveFilesIfPossible)
85 Иначе
87   Вызывает LOG_INSTALL_BUNDLE_MAN(Error, TEXT("RequestBundle: InstallBundleManager not found!"))
```

<a id="sym-231508"></a>

## __anon3325979f0302

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 96 · function

```
__anon3325979f0302(const TArray<FString>& Args)
```

Лямбда AST с фрагментами · строки 96–115

```
95 Захват лямбды — []
97 Объявляет — TSharedPtr<IInstallBundleManager> InstallBundleManager = IInstallBundleManager::GetPlatformInstallBundleManager();
98 Если (InstallBundleManager == nullptr)
100   Вызывает LOG_INSTALL_BUNDLE_MAN(Error, TEXT("SetInstallBundleErrorSimulationCommands: InstallBundleManager not found!"))
102 Иначе
102   Если (InstallBundleManager->GetInitState() != EInstallBundleManagerInitState::Succeeded)
104     Вызывает LOG_INSTALL_BUNDLE_MAN(Error, TEXT("SetInstallBundleErrorSimulationCommands: InstallBundleManager not initialized!"))
106   Иначе
106     Если (Args.Num() == 0)
108       Вызывает LOG_INSTALL_BUNDLE_MAN(Display, TEXT("SetInstallBundleErrorSimulationCommands: Usage:\n") TEXT("SetInstallBundleErrorSimulationCommands [-SimulateClientNotLatest, -SimulateContentNotLatest, -SimulateOnCellularNetwork, -SimulateOnLimitedDataNetwork, -SimulateLowDiskSpace_NoRoomForInstall, -SimulateLowDiskSpace_InstallFailure, -SimulateBuildMetaDataDownloadError, -SimulateRemoteBuildMetaDataNotFoundError, -SimulateBuildVerificationError]"))
111     Иначе
113       Вызывает InstallBundleManager->SetErrorSimulationCommands(FString::Join(Args, TEXT(", ")))
```

<a id="sym-231509"></a>

## __anon3325979f0402

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 122 · function

```
__anon3325979f0402()
```

Лямбда AST · строки 122–138

```
121 Захват лямбды — []
123 Объявляет — TSharedPtr<IInstallBundleManager> InstallBundleManager = IInstallBundleManager::GetPlatformInstallBundleManager();
124 Если (InstallBundleManager == nullptr)
126   Вызывает LOG_INSTALL_BUNDLE_MAN(Error, TEXT("FlushInstallBundleCache: InstallBundleManager not found!"))
128 Иначе
128   Если (InstallBundleManager->GetInitState() != EInstallBundleManagerInitState::Succeeded)
130     Вызывает LOG_INSTALL_BUNDLE_MAN(Error, TEXT("FlushInstallBundleCache: InstallBundleManager not initialized!"))
132   Иначе
134     Вызывает InstallBundleManager->FlushCache(FInstallBundleManagerFlushCacheCompleteDelegate::CreateLambda([]() { LOG_INSTALL_BUNDLE_MAN(Log, TEXT("FlushInstallBundleCache: Cache flush complete!")); }))
```

<a id="sym-231510"></a>

## __anon3325979f0402::__anon3325979f0502

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 134 · function

```
__anon3325979f0402::__anon3325979f0502()
```

Лямбда AST · строки 134–136

```
134 Захват лямбды — []
135 Вызывает LOG_INSTALL_BUNDLE_MAN(Log, TEXT("FlushInstallBundleCache: Cache flush complete!"))
```

<a id="sym-231511"></a>

## __anon3325979f0602

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 145 · function

```
__anon3325979f0602(const TArray<FString>& Args)
```

Лямбда AST · строки 145–164

```
144 Захват лямбды — []
146 Объявляет — TSharedPtr<IInstallBundleManager> InstallBundleManager = IInstallBundleManager::GetPlatformInstallBundleManager();
147 Если (InstallBundleManager == nullptr)
149   Вызывает LOG_INSTALL_BUNDLE_MAN(Error, TEXT("InstallBundleCacheStats: InstallBundleManager not found!"))
151 Иначе
151   Если (InstallBundleManager->GetInitState() != EInstallBundleManagerInitState::Succeeded)
153     Вызывает LOG_INSTALL_BUNDLE_MAN(Error, TEXT("InstallBundleCacheStats: InstallBundleManager not initialized!"))
155   Иначе
155     Если (Args.Num() > 0 && Args[0] == TEXT("CSV"))
157       Вызывает InstallBundleManager->GetCacheStats( EInstallBundleCacheStatsFlags::DumpToLog | EInstallBundleCacheStatsFlags::CSVFormat)
160     Иначе
162       Вызывает InstallBundleManager->GetCacheStats(EInstallBundleCacheStatsFlags::DumpToLog)
```

<a id="sym-231512"></a>

## FDefaultInstallBundleManager::GetBundleStatus

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 172 · function

```
FDefaultInstallBundleManager::EBundleState FDefaultInstallBundleManager::GetBundleStatus(const FBundleInfo & BundleInfo) const
```

Возвращает результат BundleInfo.GetBundleStatus с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает BundleInfo.GetBundleStatus(*this)
```

<a id="sym-231513"></a>

## FDefaultInstallBundleManager::SetBundleStatus

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 177 · function

```
void FDefaultInstallBundleManager::SetBundleStatus(FBundleInfo & BundleInfo,EBundleState InBundleState)
```

Передаёт управление BundleInfo.SetBundleStatus с аргументами *this, InBundleState. Сам вызов записан как отдельная инструкция.

AST · строки 177–180

```
179 Вызывает BundleInfo.SetBundleStatus(*this, InBundleState)
```

<a id="sym-231514"></a>

## FDefaultInstallBundleManager::GetMustWaitForPSOCache

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 182 · function

```
bool FDefaultInstallBundleManager::GetMustWaitForPSOCache(const FBundleInfo & BundleInfo) const
```

Возвращает результат BundleInfo.GetMustWaitForPSOCache с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает BundleInfo.GetMustWaitForPSOCache(*this)
```

<a id="sym-231515"></a>

## FDefaultInstallBundleManager::GetInitialShaderPrecompiles

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 187 · function

```
uint32 FDefaultInstallBundleManager::GetInitialShaderPrecompiles(const FBundleInfo & BundleInfo) const
```

Возвращает результат BundleInfo.GetInitialShaderPrecompiles с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–190

```
189 Возвращает BundleInfo.GetInitialShaderPrecompiles(*this)
```

<a id="sym-231516"></a>

## FDefaultInstallBundleManager::SetMustWaitForPSOCache

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 192 · function

```
void FDefaultInstallBundleManager::SetMustWaitForPSOCache(FBundleInfo & BundleInfo,uint32 InNumPSOPrecompilesRemaining)
```

Передаёт управление BundleInfo.SetMustWaitForPSOCache с аргументами *this, InNumPSOPrecompilesRemaining. Сам вызов записан как отдельная инструкция.

AST · строки 192–195

```
194 Вызывает BundleInfo.SetMustWaitForPSOCache(*this, InNumPSOPrecompilesRemaining)
```

<a id="sym-231517"></a>

## LoadKeychainFromInI

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 198 · function

```
void LoadKeychainFromInI(FKeyChain & OutCryptoSettings)
```

AST · строки 198–223

```
200 Объявляет — FConfigFile ConfigFile;
201 Вызывает FConfigContext::ReadIntoLocalFile(ConfigFile, TEXT("Windows")).Load(TEXT("Crypto"))
202 Если (ConfigFile.Num())
204   Объявляет — static const TCHAR* SectionName = TEXT("/Script/CryptoKeys.CryptoKeysSettings");
205   Объявляет — FString EncryptionKeyString;
206   Вызывает ConfigFile.GetString(SectionName, TEXT("EncryptionKey"), EncryptionKeyString)
208   Если (EncryptionKeyString.Len() > 0)
210     Объявляет — TArray<uint8> Key;
211     Вызывает FBase64::Decode(EncryptionKeyString, Key)
212     Вызывает check(Key.Num() == sizeof(FAES::FAESKey::Key))
213     Объявляет — FNamedAESKey NewKey;
214     Записывает в NewKey.Name значение TEXT("Default")
215     Записывает в NewKey.Guid значение FGuid()
216     Вызывает FMemory::Memcpy(NewKey.Key.Key, &Key[0], sizeof(FAES::FAESKey::Key))
217     Вызывает OutCryptoSettings.GetEncryptionKeys().Add(NewKey.Guid, NewKey)
221 Объявляет — FGuid EncryptionKeyOverrideGuid;
222 Вызывает OutCryptoSettings.SetPrincipalEncryptionKey(OutCryptoSettings.GetEncryptionKeys().Find(EncryptionKeyOverrideGuid))
```

<a id="sym-231518"></a>

## FDefaultInstallBundleManager::FContentRequest::~FContentRequest

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 226 · prototype

```
FDefaultInstallBundleManager::FContentRequest::~FContentRequest()
```

Явное объявление · строки 226–226

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-231519"></a>

## FDefaultInstallBundleManager::FDefaultInstallBundleManager

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 228 · function

```
FDefaultInstallBundleManager::FDefaultInstallBundleManager(FInstallBundleSourceFactoryFunction InInstallBundleSourceFactory)
```

AST · строки 228–247

```
229 Инициализирует — : InstallBundleSourceFactory(InInstallBundleSourceFactory ? MoveTemp(InInstallBundleSourceFactory) : InstallBundleManagerUtil::MakeBundleSource ) , PersistentStats(MakeShared<InstallBundleManagerUtil::FPersistentStatContainer>()) , PersistentStateCache(AsyncIOTasks) , AnalyticsProvider(nullptr) , StatsMap(MakeShared<InstallBundleUtil::FContentRequestStatsMap>())
235 Ветка препроцессора — #if WITH_EDITOR
238   Объявляет — FKeyChain KeyChain;
239   Вызывает LoadKeychainFromInI(KeyChain)
240   Вызывает KeyChainUtilities::ApplyEncryptionKeys(KeyChain)
243 Вызывает SetErrorSimulationCommands(FCommandLine::Get())
244 Вызывает SetCommandLineOverrides(FCommandLine::Get())
246 Вызывает CSV_METADATA(TEXT("BundleManager_HasDownloadedContent"), TEXT("0"))
```

<a id="sym-231520"></a>

## FDefaultInstallBundleManager::~FDefaultInstallBundleManager

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 249 · function

```
FDefaultInstallBundleManager::~FDefaultInstallBundleManager()
```

AST · строки 249–260

```
251 Вызывает FTSTicker::RemoveTicker(TickHandle)
252 Вызывает TickHandle.Reset()
254 Вызывает FTSTicker::RemoveTicker(ReportingHandle)
255 Вызывает ReportingHandle.Reset()
257 Вызывает InstallBundleUtil::CleanupInstallBundleAsyncIOTasks(AsyncIOTasks)
259 Вызывает IInstallBundleManager::InstallBundleChunkDownloadMetricsDelegate.RemoveAll(this)
```

<a id="sym-231521"></a>

## FDefaultInstallBundleManager::Initialize

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 262 · function

```
void FDefaultInstallBundleManager::Initialize()
```

AST · строки 262–287

```
264 Записывает в TickHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FDefaultInstallBundleManager::Tick))
265 Записывает в ReportingHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FDefaultInstallBundleManager::TickReporting), 2.0f)
267 Вызывает InitErrorHandlerStack.Push(FInstallBundleManagerInitErrorHandler::CreateLambda( [](EInstallBundleManagerInitResult Error) { // Default Handler, Just keep retrying return EInstallBundleManagerInitErrorHandlerResult::Retry; } ))
275 Если (InitResult == EInstallBundleManagerInitResult::OK)
276   Записывает в InitResult значение Init_DefaultBundleSources()
278 Если (InitResult != EInstallBundleManagerInitResult::OK)
280   Вызывает LOG_INSTALL_BUNDLE_MAN(Warning, TEXT("Unrecoverable Initialization Failure - %s"), LexToString(InitResult))
281   Записывает в bUnrecoverableInitError значение true
283 Иначе
285   Вызывает IInstallBundleManager::InstallBundleChunkDownloadMetricsDelegate.AddSP(this, &FDefaultInstallBundleManager::OnChunkDownloadMetrics)
```

<a id="sym-231522"></a>

## FDefaultInstallBundleManager::Initialize::__anon3325979f0702

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 269 · function

```
FDefaultInstallBundleManager::Initialize::__anon3325979f0702(EInstallBundleManagerInitResult Error)
```

Лямбда AST · строки 269–272

```
268 Захват лямбды — []
271 Возвращает EInstallBundleManagerInitErrorHandlerResult::Retry
```

<a id="sym-231523"></a>

## FDefaultInstallBundleManager::Tick

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 289 · function

```
bool FDefaultInstallBundleManager::Tick(float dt)
```

AST · строки 289–324

```
291 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FDefaultInstallBundleManager_Tick)
293 Вызывает CSV_SCOPED_TIMING_STAT(InstallBundleManager, InstallBundleManager_Tick)
295 Вызывает TickInit()
297 Если (InitState == EInstallBundleManagerInitState::Succeeded && bDelayCheckingForContentPatch)
299   Записывает в bDelayCheckingForContentPatch значение false
300   Вызывает StartContentPatchCheck()
303 Вызывает TickGetContentState()
305 Вызывает TickGetInstallState()
307 Вызывает TickContentRequests()
309 Вызывает TickCacheFlush()
311 Вызывает TickReserveCache()
313 Вызывает TickWaitForShaderCache()
315 Вызывает TickPauseStatus(false)
317 Вызывает TickAsyncIOTasks()
319 Вызывает TickReleaseRequests()
321 Вызывает TickPruneBundleInfo()
323 Возвращает true
```

<a id="sym-231524"></a>

## FDefaultInstallBundleManager::HandleAsyncInitError

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 326 · function

```
EInstallBundleManagerInitErrorHandlerResult FDefaultInstallBundleManager::HandleAsyncInitError(EInstallBundleManagerInitResult InitResultError)
```

AST · строки 326–355

```
328 Вызывает check(InitResultError != EInstallBundleManagerInitResult::OK)
329 Вызывает check(InitErrorHandlerStack.Num() > 0)
331 Объявляет — EInstallBundleManagerInitErrorHandlerResult RetResult = EInstallBundleManagerInitErrorHandlerResult::Retry;
332 Цикл — for (int32 iHandler = 0; iHandler < InitErrorHandlerStack.Num(); ++iHandler)
334   Объявляет — FInstallBundleManagerInitErrorHandler& Handler = InitErrorHandlerStack.Last(iHandler);
336   Объявляет — EInstallBundleManagerInitErrorHandlerResult HandlerResult = EInstallBundleManagerInitErrorHandlerResult::NotHandled;
337   Если (Handler.IsBound())
339     Записывает в HandlerResult значение Handler.Execute(InitResultError)
342   Если (HandlerResult != EInstallBundleManagerInitErrorHandlerResult::NotHandled)
344     Если (HandlerResult == EInstallBundleManagerInitErrorHandlerResult::StopInitialization)
346       Записывает в RetResult значение HandlerResult
347       Выходит из ближайшего цикла или switch — break;
352 Вызывает check(RetResult != EInstallBundleManagerInitErrorHandlerResult::NotHandled)
354 Возвращает RetResult
```

<a id="sym-231525"></a>

## FDefaultInstallBundleManager::TickInit

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 357 · function

```
void FDefaultInstallBundleManager::TickInit()
```

AST · строки 357–509

```
359 Вызывает CSV_SCOPED_TIMING_STAT(InstallBundleManager, InstallBundleManager_TickInit)
361 Объявляет — auto HandleInitStopped = [this]() { LOG_INSTALL_BUNDLE_MAN(Error, TEXT("Initialization Failed - %s"), LexToString(InitResult)); InitState = EInstallBundleManagerInitState::Failed; InitCompleteDelegate.Broadcast(InitResult); };
368 Объявляет — auto GetConfigInitRetryTimeSecondsMin = []() -> double { double InitRetryTimeSecondsMin = 0.1; GConfig->GetDouble(TEXT("InstallBundleManager.MiscSettings"), TEXT("InitRetryTimeSecondsMin"), InitRetryTimeSecondsMin, GInstallBundleIni); if (InitRetryTimeSecondsMin <= 0) { ensureMsgf(false, TEXT("InitRetryTimeSecondsMin must be greater than 0!")); InitRetryTimeSecondsMin = 0.1; } return InitRetryTimeSecondsMin; };
380 Объявляет — auto GetConfigInitRetryTimeSecondsMax = []() -> double { double InitRetryTimeSecondsMax = 5.0; GConfig->GetDouble(TEXT("InstallBundleManager.MiscSettings"), TEXT("InitRetryTimeSecondsMax"), InitRetryTimeSecondsMax, GInstallBundleIni); return InitRetryTimeSecondsMax; };
387 Цикл с условием — while (InitState == EInstallBundleManagerInitState::NotInitialized && InitStepResult == EAsyncInitStepResult::Done)
389   Если (bUnrecoverableInitError)
391     Вызывает HandleInitStopped()
392     Выходит из ближайшего цикла или switch — break;
395   Если (InitResult != EInstallBundleManagerInitResult::OK)
397     Если (LastInitStep != InitStep)
399       Записывает в LastInitStep значение InitStep
402       Записывает в InitRetryTimeDeltaSeconds значение 0
406     Объявляет — const double CurrentTime = FPlatformTime::Seconds();
407     Если (LastInitRetryTimeSeconds <= 0)
409       Записывает в LastInitRetryTimeSeconds значение CurrentTime
412     Если (CurrentTime < LastInitRetryTimeSeconds + InitRetryTimeDeltaSeconds)
414       Выходит из ближайшего цикла или switch — break;
418     Объявляет — const EInstallBundleManagerInitErrorHandlerResult HandlerResult = HandleAsyncInitError(InitResult);
420     Если (InitRetryTimeDeltaSeconds <= 0)
423       Вызывает AsyncInit_FireInitAnlaytic(HandlerResult != EInstallBundleManagerInitErrorHandlerResult::StopInitialization)
426     Если (HandlerResult == EInstallBundleManagerInitErrorHandlerResult::StopInitialization)
428       Вызывает HandleInitStopped()
429       Выходит из ближайшего цикла или switch — break;
432     Если (InitStep != EAsyncInitStep::None)
434       Вызывает LOG_INSTALL_BUNDLE_MAN(Warning, TEXT("Retrying initialization after %s - waited %f seconds"), LexToString(InitResult), InitRetryTimeDeltaSeconds)
437     Объявляет — const double ConfigInitRetryTimeSecondsMin = GetConfigInitRetryTimeSecondsMin();
438     Если (InitRetryTimeDeltaSeconds <= 0)
440       Записывает в InitRetryTimeDeltaSeconds значение ConfigInitRetryTimeSecondsMin
442     Иначе
444       Объявляет — double ConfigInitRetryTimeSecondsMax = GetConfigInitRetryTimeSecondsMax();
445       Если (ConfigInitRetryTimeSecondsMax < ConfigInitRetryTimeSecondsMin)
447         Вызывает ensureMsgf(false, TEXT("InitRetryTimeSecondsMax must be greater than or equal to InitRetryTimeSecondsMin!"))
448         Записывает в ConfigInitRetryTimeSecondsMax значение ConfigInitRetryTimeSecondsMin
451       Записывает в InitRetryTimeDeltaSeconds значение FMath::Min(InitRetryTimeDeltaSeconds * 2.0, ConfigInitRetryTimeSecondsMax)
455   Если (InitResult == EInstallBundleManagerInitResult::OK)
457     Записывает в LastInitRetryTimeSeconds значение 0
458     Записывает в LastInitStep значение InitStep
459     Операция — ++InstallBundleUtil::CastAsUnderlying(InitStep)
462   Записывает в bIsCurrentlyInAsyncInit значение true
463   Выбор ветви — switch (InitStep)
465     Ветка EAsyncInitStep::None
466       Вызывает LOG_INSTALL_BUNDLE_MAN(Fatal, TEXT("Trying to use init state None"))
467       Выходит из ближайшего цикла или switch — break;
468     Ветка EAsyncInitStep::InitBundleSources
469       Записывает в InitResult значение EInstallBundleManagerInitResult::OK
470       Вызывает AsyncInit_InitBundleSources()
471       Выходит из ближайшего цикла или switch — break;
472     Ветка EAsyncInitStep::InitBundleCaches
473       Записывает в InitResult значение EInstallBundleManagerInitResult::OK
474       Вызывает AsyncInit_InitBundleCaches()
475       Выходит из ближайшего цикла или switch — break;
476     Ветка EAsyncInitStep::InitPersisentReportCache
477       Записывает в InitResult значение EInstallBundleManagerInitResult::OK
478       Вызывает AsyncInit_InitPersistentReportCache()
479       Выходит из ближайшего цикла или switch — break;
480     Ветка EAsyncInitStep::QueryBundleInfo
481       Записывает в InitResult значение EInstallBundleManagerInitResult::OK
482       Вызывает AsyncInit_QueryBundleInfo()
483       Выходит из ближайшего цикла или switch — break;
484     Ветка EAsyncInitStep::SetUpdateBundleInfoCallback
485       Записывает в InitResult значение EInstallBundleManagerInitResult::OK
486       Вызывает AsyncInit_SetUpdateBundleInfoCallback()
487       Выходит из ближайшего цикла или switch — break;
488     Ветка EAsyncInitStep::CreateAnalyticsSession
489       Записывает в InitResult значение EInstallBundleManagerInitResult::OK
490       Вызывает AsyncInit_CreateAnalyticsSession()
491       Выходит из ближайшего цикла или switch — break;
492     Ветка EAsyncInitStep::Finishing
493       Вызывает AsyncInit_FireInitAnlaytic(true)
494       Вызывает BundleSourcesToDelete.Empty()
495       Записывает в InitState значение EInstallBundleManagerInitState::Succeeded
496       Вызывает InitCompleteDelegate.Broadcast(InitResult)
497       Выходит из ближайшего цикла или switch — break;
498     Ветка default
499       Вызывает LOG_INSTALL_BUNDLE_MAN(Fatal, TEXT("Unknown Init Step %s"), LexToString(InitStep))
500       Выходит из ближайшего цикла или switch — break;
502   Записывает в bIsCurrentlyInAsyncInit значение false
504   Если (InitResult == EInstallBundleManagerInitResult::OK)
506     Записывает в LastInitRetryTimeSeconds значение 0
```

<a id="sym-231526"></a>

## FDefaultInstallBundleManager::TickInit::__anon3325979f0802

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 362 · function

```
FDefaultInstallBundleManager::TickInit::__anon3325979f0802()
```

Лямбда AST · строки 362–366

```
361 Захват лямбды — [this]
363 Вызывает LOG_INSTALL_BUNDLE_MAN(Error, TEXT("Initialization Failed - %s"), LexToString(InitResult))
364 Записывает в InitState значение EInstallBundleManagerInitState::Failed
365 Вызывает InitCompleteDelegate.Broadcast(InitResult)
```

<a id="sym-231527"></a>

## FDefaultInstallBundleManager::TickInit::__anon3325979f0902

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 369 · function

```
double FDefaultInstallBundleManager::TickInit::__anon3325979f0902()
```

Лямбда AST · строки 369–378

```
368 Захват лямбды — []
370 Объявляет — double InitRetryTimeSecondsMin = 0.1;
371 Вызывает GConfig->GetDouble(TEXT("InstallBundleManager.MiscSettings"), TEXT("InitRetryTimeSecondsMin"), InitRetryTimeSecondsMin, GInstallBundleIni)
372 Если (InitRetryTimeSecondsMin <= 0)
374   Вызывает ensureMsgf(false, TEXT("InitRetryTimeSecondsMin must be greater than 0!"))
375   Записывает в InitRetryTimeSecondsMin значение 0.1
377 Возвращает InitRetryTimeSecondsMin
```

<a id="sym-231528"></a>

## FDefaultInstallBundleManager::TickInit::__anon3325979f0a02

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 381 · function

```
double FDefaultInstallBundleManager::TickInit::__anon3325979f0a02()
```

Лямбда AST · строки 381–385

```
380 Захват лямбды — []
382 Объявляет — double InitRetryTimeSecondsMax = 5.0;
383 Вызывает GConfig->GetDouble(TEXT("InstallBundleManager.MiscSettings"), TEXT("InitRetryTimeSecondsMax"), InitRetryTimeSecondsMax, GInstallBundleIni)
384 Возвращает InitRetryTimeSecondsMax
```

<a id="sym-231529"></a>

## FDefaultInstallBundleManager::TickGetContentState

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 511 · function

```
void FDefaultInstallBundleManager::TickGetContentState()
```

AST · строки 511–630

```
513 Вызывает CSV_SCOPED_TIMING_STAT(InstallBundleManager, InstallBundleManager_TickGetContentState)
515 Выбор ветви — switch (InitState)
517   Ветка EInstallBundleManagerInitState::NotInitialized
518     Завершает вызов без значения
519   Ветка EInstallBundleManagerInitState::Failed
520     Перебор — for (FGetContentStateRequestRef& Request : GetContentStateRequests)
522       Вызывает Request->ExecCallbackIfValid(FInstallBundleCombinedContentState())
524     Вызывает GetContentStateRequests.Empty()
525     Завершает вызов без значения
528 Объявляет — int32 iRequest = 0;
529 Цикл с условием — while (iRequest < GetContentStateRequests.Num())
531   Объявляет — FGetContentStateRequestRef& Request = GetContentStateRequests[iRequest];
534   Если (Request->bCancelled && !Request->Started)
536     Вызывает GetContentStateRequests.RemoveAt(iRequest)
537     Переходит к следующей итерации — continue;
540   Если (!Request->Started && Request->BundleNames.Num() == 0)
542     Объявляет — FInstallBundleCombinedContentState State;
543     Вызывает Request->ExecCallbackIfValid(MoveTemp(State))
544     Вызывает GetContentStateRequests.RemoveAt(iRequest)
545     Переходит к следующей итерации — continue;
548   Если (Request->Started)
551     Если (Request->BundleSourceContentStates.Num() != BundleSources.Num())
553       Операция — ++iRequest
554       Переходит к следующей итерации — continue;
557     Объявляет — FInstallBundleCombinedContentState State;
558     Записывает в State.FreeSpace значение 0
560     Перебор — for (const TPair<FInstallBundleSourceType, FInstallBundleCombinedContentState>& SourcePair : Request->BundleSourceContentStates)
562       Объявляет — const FInstallBundleSourceType SourceType = SourcePair.Key;
563       Объявляет — const FInstallBundleCombinedContentState& SourceState = SourcePair.Value;
566       Вызывает State.CurrentVersion.Add(SourceType, SourceState.CurrentVersion.FindChecked(SourceType))
567       Объявляет — float SourceWeight = BundleSources.FindChecked(SourceType)->GetSourceWeight();
568       Перебор — for (const TPair<FName, FInstallBundleContentState>& StatePair : SourceState.IndividualBundleStates)
570         Объявляет — FInstallBundleContentState* BundleState = State.IndividualBundleStates.Find(StatePair.Key);
571         Если (!BundleState)
573           Записывает в BundleState значение &State.IndividualBundleStates.Add(StatePair.Key)
574           Записывает в BundleState->State значение EInstallBundleInstallState::UpToDate
576         Если (BundleState->State == EInstallBundleInstallState::UpToDate)
578           Записывает в BundleState->State значение StatePair.Value.State
580         Иначе
580           Если (BundleState->State == EInstallBundleInstallState::NotInstalled && StatePair.Value.State != EInstallBundleInstallState::NotInstalled)
582             Записывает в BundleState->State значение EInstallBundleInstallState::NeedsUpdate
585         Если (StatePair.Value.State < BundleState->State)
587           Записывает в BundleState->State значение StatePair.Value.State
590         Обновляет BundleState->Weight операцией += с StatePair.Value.Weight * SourceWeight
591         Вызывает BundleState->Version.Add(SourceType, StatePair.Value.Version.FindChecked(SourceType))
594       Обновляет State.ContentSize операцией += с SourceState.ContentSize
596       Если (SourceState.IndividualBundleStates.Num())
602         Записывает в State.FreeSpace значение FMath::Max(State.FreeSpace, SourceState.FreeSpace)
606     Перебор — for (const TPair<FName, FInstallBundleContentState>& Pair : State.IndividualBundleStates)
608       Объявляет — const FBundleInfo* BundleInfo = BundleInfoMap.Find(Pair.Key);
609       Если (ensure(BundleInfo) && BundleInfo->bContainsIoStoreOnDemandTocs)
611         Вызывает State.BundlesWithIoStoreOnDemand.Add(Pair.Key)
615     Вызывает Request->ExecCallbackIfValid(MoveTemp(State))
616     Вызывает GetContentStateRequests.RemoveAt(iRequest)
617     Переходит к следующей итерации — continue;
620   Записывает в Request->Started значение true
621   Перебор — for (const TPair<FInstallBundleSourceType, TSharedPtr<IInstallBundleSource>>& Pair : BundleSources)
623     Вызывает Pair.Value->GetContentState(Request->BundleNames, Request->Flags, FInstallBundleGetContentStateDelegate::CreateLambda( [Request, SourceType = Pair.Key](FInstallBundleCombinedContentState SourceState) { Request->BundleSourceContentStates.Add(SourceType, MoveTemp(SourceState)); }))
```

<a id="sym-231530"></a>

## FDefaultInstallBundleManager::TickGetContentState::__anon3325979f0b02

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 625 · function

```
FDefaultInstallBundleManager::TickGetContentState::__anon3325979f0b02(FInstallBundleCombinedContentState SourceState)
```

Лямбда AST · строки 625–627

```
624 Захват лямбды — [Request, SourceType = Pair.Key]
626 Вызывает Request->BundleSourceContentStates.Add(SourceType, MoveTemp(SourceState))
```

<a id="sym-231531"></a>

## FDefaultInstallBundleManager::TickGetInstallState

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 632 · function

```
void FDefaultInstallBundleManager::TickGetInstallState()
```

AST · строки 632–662

```
634 Вызывает CSV_SCOPED_TIMING_STAT(InstallBundleManager, InstallBundleManager_TickGetInstallState)
636 Выбор ветви — switch (InitState)
638   Ветка EInstallBundleManagerInitState::NotInitialized
639     Завершает вызов без значения
640   Ветка EInstallBundleManagerInitState::Failed
641     Перебор — for (FGetInstallStateRequestRef& Request : GetInstallStateRequests)
643       Вызывает Request->ExecCallbackIfValid(FInstallBundleCombinedInstallState())
645     Вызывает GetInstallStateRequests.Empty()
646     Завершает вызов без значения
649 Цикл с условием — while (GetInstallStateRequests.Num())
651   Объявляет — FGetInstallStateRequestRef& Request = GetInstallStateRequests[0];
653   Если (Request->bCancelled)
655     Вызывает GetInstallStateRequests.RemoveAt(0)
656     Переходит к следующей итерации — continue;
659   Вызывает Request->ExecCallbackIfValid(GetInstallStateInternal(Request->BundleNames))
660   Вызывает GetInstallStateRequests.RemoveAt(0)
```

<a id="sym-231532"></a>

## FDefaultInstallBundleManager::GetInstallStateInternal

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 664 · function

```
FInstallBundleCombinedInstallState FDefaultInstallBundleManager::GetInstallStateInternal(TArrayView<const FName> BundleNames) const
```

AST · строки 664–703

```
666 Объявляет — FInstallBundleCombinedInstallState RetVal;
667 Вызывает RetVal.IndividualBundleStates.Reserve(BundleNames.Num())
668 Перебор — for (const FName& BundleName : BundleNames)
670   Объявляет — EInstallBundleInstallState InstallState = EInstallBundleInstallState::NotInstalled;
671   Объявляет — const FBundleInfo& BundleInfo = BundleInfoMap.FindChecked(BundleName);
672   Выбор ветви — switch (GetBundleStatus(BundleInfo))
674     Ветка EBundleState::NotInstalled
675       Записывает в InstallState значение EInstallBundleInstallState::NotInstalled
676       Выходит из ближайшего цикла или switch — break;
677     Ветка EBundleState::NeedsUpdate
678       Записывает в InstallState значение EInstallBundleInstallState::NeedsUpdate
679       Выходит из ближайшего цикла или switch — break;
680     Ветка EBundleState::NeedsMount
681       Записывает в InstallState значение EInstallBundleInstallState::UpToDate
682       Выходит из ближайшего цикла или switch — break;
683     Ветка EBundleState::Mounted
684       Записывает в InstallState значение EInstallBundleInstallState::UpToDate
685       Вызывает RetVal.MountedBundles.Add(BundleName)
686       Выходит из ближайшего цикла или switch — break;
687     Ветка default
688       Вызывает ensureMsgf(false, TEXT("Unknown EBundleState"))
689       Выходит из ближайшего цикла или switch — break;
692   Вызывает RetVal.IndividualBundleStates.Add(BundleName, InstallState)
694   Если (BundleInfo.bContainsIoStoreOnDemandTocs)
696     Вызывает RetVal.BundlesWithIoStoreOnDemand.Add(BundleName)
700 Операция — static_assert(InstallBundleUtil::CastToUnderlying(EBundleState::Count) == 4, "");
702 Возвращает RetVal
```

<a id="sym-231533"></a>

## FDefaultInstallBundleManager::CacheHintRequested

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 705 · function

```
void FDefaultInstallBundleManager::CacheHintRequested(FContentRequestRef Request,bool bRequested)
```

AST с фрагментами · строки 705–733

```
707 Операция — ON_SCOPE_EXIT { Request->StepResult = EContentRequestStepResult::Done; }
712 Если (bRequested)
714   Если (Request->bIsCanceled || Request->bDidCacheHintRequested)
716     Завершает вызов без значения
719 Иначе
721   Если (!Request->bDidCacheHintRequested)
723     Завершает вызов без значения
727 Записывает в Request->bDidCacheHintRequested значение bRequested
729 Перебор — for (const TPair<FName, TSharedRef<FInstallBundleCache>>& Pair : BundleCaches)
731   Вызывает Pair.Value->HintRequested(Request->BundleName, bRequested)
```

<a id="sym-231534"></a>

## FDefaultInstallBundleManager::CheckPrereqHasNoPendingCancels

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 735 · function

```
void FDefaultInstallBundleManager::CheckPrereqHasNoPendingCancels(FContentRequestRef Request)
```

AST · строки 735–758

```
737 Если (Request->bIsCanceled)
739   Записывает в Request->StepResult значение EContentRequestStepResult::Done
740   Завершает вызов без значения
743 Перебор — for (const EContentRequestBatch b : TEnumRange<EContentRequestBatch>())
745   Объявляет — const FContentRequestRef* CanceledRequest = ContentRequests[b].FindByPredicate( [BundleName = Request->BundleName](const FContentRequestRef& BatchedRequest) { return BatchedRequest->BundleName == BundleName && BatchedRequest->bIsCanceled; });
750   Если (CanceledRequest)
752     Записывает в Request->StepResult значение EContentRequestStepResult::Waiting
753     Завершает вызов без значения
757 Записывает в Request->StepResult значение EContentRequestStepResult::Done
```

<a id="sym-231535"></a>

## FDefaultInstallBundleManager::CheckPrereqHasNoPendingCancels::__anon3325979f0c02

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 747 · function

```
FDefaultInstallBundleManager::CheckPrereqHasNoPendingCancels::__anon3325979f0c02(const FContentRequestRef& BatchedRequest)
```

Лямбда AST · строки 747–749

```
746 Захват лямбды — [BundleName = Request->BundleName]
748 Возвращает BatchedRequest->BundleName == BundleName && BatchedRequest->bIsCanceled
```

<a id="sym-231536"></a>

## FDefaultInstallBundleManager::CheckPrereqHasNoPendingCancels

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 760 · function

```
void FDefaultInstallBundleManager::CheckPrereqHasNoPendingCancels(FContentReleaseRequestRef Request)
```

AST · строки 760–783

```
762 Если (Request->bIsCanceled)
764   Записывает в Request->StepResult значение EContentRequestStepResult::Done
765   Завершает вызов без значения
768 Перебор — for (const EContentReleaseRequestBatch b : TEnumRange<EContentReleaseRequestBatch>())
770   Объявляет — const FContentReleaseRequestRef* CanceledRequest = ContentReleaseRequests[b].FindByPredicate( [BundleName = Request->BundleName](const FContentReleaseRequestRef& BatchedRequest) { return BatchedRequest->BundleName == BundleName && BatchedRequest->bIsCanceled; });
775   Если (CanceledRequest)
777     Записывает в Request->StepResult значение EContentRequestStepResult::Waiting
778     Завершает вызов без значения
782 Записывает в Request->StepResult значение EContentRequestStepResult::Done
```

<a id="sym-231537"></a>

## FDefaultInstallBundleManager::CheckPrereqHasNoPendingCancels::__anon3325979f0d02

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 772 · function

```
FDefaultInstallBundleManager::CheckPrereqHasNoPendingCancels::__anon3325979f0d02(const FContentReleaseRequestRef& BatchedRequest)
```

Лямбда AST · строки 772–774

```
771 Захват лямбды — [BundleName = Request->BundleName]
773 Возвращает BatchedRequest->BundleName == BundleName && BatchedRequest->bIsCanceled
```

<a id="sym-231538"></a>

## FDefaultInstallBundleManager::CheckPrereqHasNoPendingReleaseRequests

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 785 · function

```
void FDefaultInstallBundleManager::CheckPrereqHasNoPendingReleaseRequests(FContentRequestRef Request)
```

AST · строки 785–811

```
787 Если (Request->bIsCanceled)
789   Записывает в Request->StepResult значение EContentRequestStepResult::Done
790   Завершает вызов без значения
793 Перебор — for (const EContentReleaseRequestBatch b : TEnumRange<EContentReleaseRequestBatch>())
795   Если (b == EContentReleaseRequestBatch::Requested)
796     Переходит к следующей итерации — continue;
798   Объявляет — const FContentReleaseRequestRef* ReleaseRequest = ContentReleaseRequests[b].FindByPredicate( [BundleName = Request->BundleName](const FContentReleaseRequestRef& BatchedRequest) { return BatchedRequest->BundleName == BundleName; });
803   Если (ReleaseRequest)
805     Записывает в Request->StepResult значение EContentRequestStepResult::Waiting
806     Завершает вызов без значения
810 Записывает в Request->StepResult значение EContentRequestStepResult::Done
```

<a id="sym-231539"></a>

## FDefaultInstallBundleManager::CheckPrereqHasNoPendingReleaseRequests::__anon3325979f0e02

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 800 · function

```
FDefaultInstallBundleManager::CheckPrereqHasNoPendingReleaseRequests::__anon3325979f0e02(const FContentReleaseRequestRef& BatchedRequest)
```

Лямбда AST · строки 800–802

```
799 Захват лямбды — [BundleName = Request->BundleName]
801 Возвращает BatchedRequest->BundleName == BundleName
```

<a id="sym-231540"></a>

## FDefaultInstallBundleManager::CheckPrereqHasNoPendingUpdateRequests

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 813 · function

```
void FDefaultInstallBundleManager::CheckPrereqHasNoPendingUpdateRequests(FContentReleaseRequestRef Request)
```

AST · строки 813–839

```
815 Если (Request->bIsCanceled)
817   Записывает в Request->StepResult значение EContentRequestStepResult::Done
818   Завершает вызов без значения
821 Перебор — for (const EContentRequestBatch b : TEnumRange<EContentRequestBatch>())
823   Если (b == EContentRequestBatch::Requested)
824     Переходит к следующей итерации — continue;
826   Объявляет — const FContentRequestRef* UpdateRequest = ContentRequests[b].FindByPredicate( [BundleName = Request->BundleName](const FContentRequestRef& BatchedRequest) { return BatchedRequest->BundleName == BundleName; });
831   Если (UpdateRequest)
833     Записывает в Request->StepResult значение EContentRequestStepResult::Waiting
834     Завершает вызов без значения
838 Записывает в Request->StepResult значение EContentRequestStepResult::Done
```

<a id="sym-231541"></a>

## FDefaultInstallBundleManager::CheckPrereqHasNoPendingUpdateRequests::__anon3325979f0f02

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 828 · function

```
FDefaultInstallBundleManager::CheckPrereqHasNoPendingUpdateRequests::__anon3325979f0f02(const FContentRequestRef& BatchedRequest)
```

Лямбда AST · строки 828–830

```
827 Захват лямбды — [BundleName = Request->BundleName]
829 Возвращает BatchedRequest->BundleName == BundleName
```

<a id="sym-231542"></a>

## FDefaultInstallBundleManager::CheckPrereqLatestClient

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 841 · function

```
void FDefaultInstallBundleManager::CheckPrereqLatestClient(FContentRequestRef Request)
```

AST · строки 841–888

```
843 Если (Request->bIsCanceled)
845   Записывает в Request->StepResult значение EContentRequestStepResult::Done
846   Завершает вызов без значения
849 Объявляет — const FBundleInfo& BundleInfo = BundleInfoMap.FindChecked(Request->BundleName);
850 Объявляет — EBundleState BundleState = GetBundleStatus(BundleInfo);
852 Ветка препроцессора — #if WITH_EDITOR
853   Объявляет — constexpr bool bIsEditorBuild = true;
854   Ветка препроцессора — #else
855     Объявляет — constexpr bool bIsEditorBuild = false;
858 Объявляет — FString ReasonForPatchSkip;
859 Если (bIsEditorBuild)
861   Записывает в ReasonForPatchSkip значение TEXT("With Editor")
863 Иначе
863   Если (!StateSignifiesNeedsInstall(BundleState))
865     Записывает в ReasonForPatchSkip значение TEXT("Content up to date")
867   Иначе
867     Если (bOverrideCommand_SkipPatchCheck)
869       Записывает в ReasonForPatchSkip значение TEXT("bOverrideCommand_SkipPatchCheck set")
871     Иначе
873       Записывает в Request->StepResult значение EContentRequestStepResult::Waiting
875       Вызывает check(!Request->CheckLastestClientDelegateHandle.IsValid())
876       Записывает в Request->CheckLastestClientDelegateHandle значение PatchCheckCompleteDelegate.AddRaw( this, &FDefaultInstallBundleManager::HandlePatchInformationReceived, Request)
878       Вызывает StartPatchCheck()
879       Завершает вызов без значения
882 Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(Request->LogVerbosityOverride, Display, TEXT("Skipped Checking Prereq latest client for Request %s, %s"), *BundleInfo.BundleNameString, *ReasonForPatchSkip)
884 Вызывает InstallBundleManagerAnalytics::FireEvent_BundleLatestClientCheckComplete(AnalyticsProvider.Get(), BundleInfo.BundleNameString, true, ReasonForPatchSkip, true, false)
887 Записывает в Request->StepResult значение EContentRequestStepResult::Done
```

<a id="sym-231543"></a>

## FDefaultInstallBundleManager::HandlePatchInformationReceived

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 890 · function

```
void FDefaultInstallBundleManager::HandlePatchInformationReceived(EInstallBundleManagerPatchCheckResult Result,FContentRequestRef Request)
```

AST · строки 890–922

```
892 Вызывает PatchCheckCompleteDelegate.Remove(Request->CheckLastestClientDelegateHandle)
893 Вызывает Request->CheckLastestClientDelegateHandle.Reset()
895 Ветка препроцессора — #if INSTALL_BUNDLE_ALLOW_ERROR_SIMULATION
896   Если (bSimulateClientNotLatest)
898     Записывает в Result значение EInstallBundleManagerPatchCheckResult::ClientPatchRequired
902 Если (Result == EInstallBundleManagerPatchCheckResult::ClientPatchRequired)
904   Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(Request->LogVerbosityOverride, Display, TEXT("Failed Prereq latest client for Request %s"), *Request->BundleName.ToString())
905   Записывает в Request->Result значение EInstallBundleResult::FailedPrereqRequiresLatestClient
907 Иначе
907   Если (Result == EInstallBundleManagerPatchCheckResult::ContentPatchRequired)
909     Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(Request->LogVerbosityOverride, Display, TEXT("Failed Prereq latest content for Request %s"), *Request->BundleName.ToString())
910     Записывает в Request->Result значение EInstallBundleResult::FailedPrereqRequiresLatestContent
913 Объявляет — bool bRequestFailed = ( Result != EInstallBundleManagerPatchCheckResult::ClientPatchRequired && Result != EInstallBundleManagerPatchCheckResult::ContentPatchRequired && Result != EInstallBundleManagerPatchCheckResult::NoPatchRequired);
917 Вызывает InstallBundleManagerAnalytics::FireEvent_BundleLatestClientCheckComplete(AnalyticsProvider.Get(), Request->BundleName.ToString(), false, TEXT(""), Request->Result == EInstallBundleResult::OK, bRequestFailed)
921 Записывает в Request->StepResult значение EContentRequestStepResult::Done
```

<a id="sym-231544"></a>

## FDefaultInstallBundleManager::DetermineSteps

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 924 · function

```
void FDefaultInstallBundleManager::DetermineSteps(FContentRequestRef Request)
```

AST · строки 924–951

```
926 Вызывает check(Request->Steps.Num() == 0)
927 Вызывает check(Request->iStep == INDEX_NONE)
929 Объявляет — const FBundleInfo& BundleInfo = BundleInfoMap.FindChecked(Request->BundleName);
930 Выбор ветви — switch (GetBundleStatus(BundleInfo))
932   Ветка EBundleState::NotInstalled
933   Ветка EBundleState::NeedsUpdate
934   Ветка EBundleState::NeedsMount
935     Вызывает Request->Steps.Add(EContentRequestState::ReservingCache)
936     Записывает в Request->iOnCanceledStep[EContentRequestBatch::Cache] значение Request->Steps.Add(EContentRequestState::FinishingCache)
937     Вызывает Request->Steps.Add(EContentRequestState::UpdatingBundleSources)
938     Вызывает Request->Steps.Add(EContentRequestState::Mounting)
939   Ветка EBundleState::Mounted
940     Вызывает Request->Steps.Add(EContentRequestState::WaitingForShaderCache)
941     Записывает в Request->iOnCanceledStep[EContentRequestBatch::Install] значение Request->Steps.Add(EContentRequestState::Finishing)
942     Вызывает Request->Steps.Add(EContentRequestState::CleaningUp)
943     Выходит из ближайшего цикла или switch — break;
944   Ветка default
945     Вызывает LOG_INSTALL_BUNDLE_MAN(Fatal, TEXT("Unknown Bundle Status %s"), LexToString(GetBundleStatus(BundleInfo)))
946     Выходит из ближайшего цикла или switch — break;
949 Вызывает check(Request->Steps.Num() > 0)
950 Вызывает check(Request->Steps.Last() == EContentRequestState::CleaningUp)
```

<a id="sym-231545"></a>

## FDefaultInstallBundleManager::AddRequestToInitialBatch

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 953 · function

```
void FDefaultInstallBundleManager::AddRequestToInitialBatch(FContentRequestRef Request)
```

AST · строки 953–973

```
955 Объявляет — FBundleInfo& BundleInfo = BundleInfoMap.FindChecked(Request->BundleName);
957 Объявляет — EContentRequestBatch InitialBatch = EContentRequestBatch::Cache;
958 Выбор ветви — switch (GetBundleStatus(BundleInfo))
960   Ветка EBundleState::NeedsMount
961     Записывает в Request->bShouldSendAnalytics значение false
962     Выходит из ближайшего цикла или switch — break;
964   Ветка EBundleState::Mounted
965     Записывает в InitialBatch значение EContentRequestBatch::Install
966     Записывает в BundleInfo.bReleaseRequired значение true
967     Записывает в Request->bShouldSendAnalytics значение false
968     Выходит из ближайшего цикла или switch — break;
971 Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(Request->LogVerbosityOverride, Verbose, TEXT("Adding Request %s to batch %s"), *BundleInfo.BundleNameString, LexToString(EContentRequestBatch::Cache))
972 Вызывает ContentRequests[InitialBatch].Emplace(MoveTemp(Request))
```

<a id="sym-231546"></a>

## FDefaultInstallBundleManager::ReserveCache

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 975 · function

```
void FDefaultInstallBundleManager::ReserveCache(FContentRequestRef Request)
```

AST · строки 975–980

```
977 Вызывает StatsBegin(Request->GetStatsKey(), EContentRequestState::ReservingCache)
979 Вызывает TryReserveCache(Request)
```

<a id="sym-231547"></a>

## FDefaultInstallBundleManager::TryReserveCache

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 982 · function

```
void FDefaultInstallBundleManager::TryReserveCache(FContentRequestRef Request)
```

AST с фрагментами · строки 982–1093

```
984 Вызывает Request->BundlesToEvictFromSourcesMap.Empty()
985 Записывает в Request->LastCacheReserveResult значение EInstallBundleCacheReserveResult::Success
987 Объявляет — bool bSuccess = true;
988 Объявляет — bool bMustWaitForCacheEvict = false;
989 Объявляет — TMap<FName, EInstallBundleCacheReserveResult> ReserveResults;
990 Вызывает ReserveResults.Reserve(BundleCaches.Num())
992 Объявляет — TSet<FName> EnabledBundleCaches;
994 Объявляет — TArray<TSharedPtr<IInstallBundleSource>> EnabledBundleSources = GetEnabledBundleSourcesForRequest(Request);
995 Перебор — for (const TSharedPtr<IInstallBundleSource>& Source : EnabledBundleSources)
997   Объявляет — FName* BundleCacheName = BundleSourceCaches.Find(Source->GetSourceType());
998   Если (BundleCacheName)
1000     Вызывает EnabledBundleCaches.Add(*BundleCacheName)
1005 Перебор — for (const FName& BundleCacheName : EnabledBundleCaches)
1007   Объявляет — TSharedRef<FInstallBundleCache> BundleCache = BundleCaches.FindRef(BundleCacheName);
1008   Объявляет — FInstallBundleCacheReserveResult Result = BundleCache->Reserve(Request->BundleName);
1009   Вызывает ReserveResults.Add(BundleCacheName, Result.Result)
1010   Выбор ветви — switch (Result.Result)
1012     Ветка EInstallBundleCacheReserveResult::Fail_CacheFull
1013       Записывает в bSuccess значение false
1014       Выходит из ближайшего цикла или switch — break;
1016     Ветка EInstallBundleCacheReserveResult::Fail_NeedsEvict
1017       Перебор — for (TPair<FName, TArray<FInstallBundleSourceType>>& ResultPair : Result.BundlesToEvict)
1020         Объявляет — TArray<FInstallBundleSourceType>& EvictFromSources = Request->BundlesToEvictFromSourcesMap.FindOrAdd(ResultPair.Key);
1021         Вызывает EvictFromSources.Append(MoveTemp(ResultPair.Value))
1023       Выходит из ближайшего цикла или switch — break;
1025     Ветка EInstallBundleCacheReserveResult::Fail_PendingEvict
1026       Записывает в bMustWaitForCacheEvict значение true
1027       Выходит из ближайшего цикла или switch — break;
1029     Ветка EInstallBundleCacheReserveResult::Success
1030       Выходит из ближайшего цикла или switch — break;
1032     Ветка default
1033       Записывает в bSuccess значение false
1034       Выходит из ближайшего цикла или switch — break;
1037   Если (!bSuccess)
1038     Выходит из ближайшего цикла или switch — break;
1041 Если (!bSuccess)
1043   Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(Request->LogVerbosityOverride, Display, TEXT("Failed to reserve cache for Request %s"), *Request->BundleName.ToString())
1045   Перебор — for (const TPair<FName, EInstallBundleCacheReserveResult>& Pair : ReserveResults)
1047     Если (Pair.Value == EInstallBundleCacheReserveResult::Success)
1050       Вызывает verify(BundleCaches.FindChecked(Pair.Key)->Release(Request->BundleName))
1052     Иначе
1052       Если (Pair.Value == EInstallBundleCacheReserveResult::Fail_CacheFull)
1055         Вызывает GetCacheStats(FInstallBundleSourceOrCache(Pair.Key), EInstallBundleCacheStatsFlags::DumpToLog, Request->GetLogVerbosityOverride())
1057         Объявляет — TSharedRef<FInstallBundleCache> Cache = BundleCaches.FindChecked(Pair.Key);
1058         Если (TOptional<FInstallBundleCacheBundleInfo> CacheBundleInfo = Cache->GetBundleInfo(Request->BundleName))
1060           Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(Request->LogVerbosityOverride, Display, TEXT("* Reserve attempt for request %s"), *Request->BundleName.ToString())
1061           Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(Request->LogVerbosityOverride, Display, TEXT("* \tfull size: %" UINT64_FMT), CacheBundleInfo->FullInstallSize)
1062           Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(Request->LogVerbosityOverride, Display, TEXT("* \tcurrent size: %" UINT64_FMT), CacheBundleInfo->CurrentInstallSize)
1067   Записывает в Request->LastCacheReserveResult значение EInstallBundleCacheReserveResult::Fail_CacheFull
1069   Вызывает StatsEnd(Request->GetStatsKey(), EContentRequestState::ReservingCache)
1070   Записывает в Request->Result значение EInstallBundleResult::FailedCacheReserve
1071   Записывает в Request->StepResult значение EContentRequestStepResult::Done
1072   Завершает вызов без значения
1075 Если (bMustWaitForCacheEvict)
1077   Записывает в Request->LastCacheReserveResult значение EInstallBundleCacheReserveResult::Fail_PendingEvict
1078   Записывает в Request->StepResult значение EContentRequestStepResult::Waiting
1079   Завершает вызов без значения
1082 Если (Request->BundlesToEvictFromSourcesMap.Num() == 0)
1084   Вызывает StatsEnd(Request->GetStatsKey(), EContentRequestState::ReservingCache)
1085   Записывает в Request->StepResult значение EContentRequestStepResult::Done
1086   Завершает вызов без значения
1089 Записывает в Request->LastCacheReserveResult значение EInstallBundleCacheReserveResult::Fail_NeedsEvict
1091 Записывает в Request->StepResult значение EContentRequestStepResult::Waiting
1092 Вызывает RequestEviction(Request)
```

<a id="sym-231548"></a>

## FDefaultInstallBundleManager::RequestEviction

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 1095 · function

```
void FDefaultInstallBundleManager::RequestEviction(FCacheEvictionRequestorRef Requestor)
```

AST · строки 1095–1137

```
1097 Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(Requestor->GetLogVerbosityOverride(), Display, TEXT("Attempting to evict %i bundles for %s"), Requestor->BundlesToEvictFromSourcesMap.Num(), *Requestor->GetEvictionRequestorName())
1099 Перебор — for (const TPair<FName, TArray<FInstallBundleSourceType>>& Pair : Requestor->BundlesToEvictFromSourcesMap)
1101   Перебор — for (FInstallBundleSourceType SourceType : Pair.Value)
1103     Объявляет — const TSharedPtr<IInstallBundleSource>& Source = BundleSources.FindChecked(SourceType);
1104     Объявляет — const TSharedRef<FInstallBundleCache>& BundleCache = BundleCaches.FindChecked(BundleSourceCaches.FindChecked(SourceType));
1107     Вызывает verify(BundleCache->SetPendingEvict(Pair.Key))
1109     Объявляет — auto CacheEvictKey = MakeTuple(BundleCache->GetName(), Pair.Key);
1110     Вызывает CachesPendingEvictToSources.FindOrAdd(CacheEvictKey).AddUnique(SourceType)
1112     Объявляет — auto SourceEvictionKey = MakeTuple(SourceType, Pair.Key);
1114     Объявляет — TArray<FCacheEvictionRequestorRef>* CacheEvictionRequestors = PendingCacheEvictions.Find(SourceEvictionKey);
1115     Объявляет — bool bAlreadyRequested = CacheEvictionRequestors != nullptr;
1116     Если (CacheEvictionRequestors == nullptr)
1118       Записывает в CacheEvictionRequestors значение &PendingCacheEvictions.Add(SourceEvictionKey)
1121     Вызывает CacheEvictionRequestors->Add(Requestor)
1123     Если (bAlreadyRequested)
1125       Переходит к следующей итерации — continue;
1128     Объявляет — IInstallBundleSource::FRequestReleaseContentBundleContext RemoveContext;
1129     Записывает в RemoveContext.BundleName значение Pair.Key
1130     Обновляет RemoveContext.Flags операцией |= с EInstallBundleReleaseRequestFlags::RemoveFilesIfPossible
1131     Записывает в RemoveContext.LogVerbosityOverride значение Requestor->GetLogVerbosityOverride()
1132     Вызывает RemoveContext.CompleteCallback.BindRaw(this, &FDefaultInstallBundleManager::CacheEvictionComplete)
1134     Вызывает Source->RequestReleaseContent(MoveTemp(RemoveContext))
```

<a id="sym-231549"></a>

## FDefaultInstallBundleManager::CacheEvictionComplete

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 1139 · function

```
void FDefaultInstallBundleManager::CacheEvictionComplete(TSharedRef<IInstallBundleSource> Source,FInstallBundleSourceReleaseContentResultInfo InResultInfo)
```

AST · строки 1139–1207

```
1141 Объявляет — const TSharedRef<FInstallBundleCache>& BundleCache = BundleCaches.FindChecked(BundleSourceCaches.FindChecked(Source->GetSourceType()));
1143 Объявляет — TOptional<FInstallBundleCacheBundleInfo> CacheInfo = BundleCache->GetBundleInfo(Source->GetSourceType(), InResultInfo.BundleName);
1144 Вызывает check(CacheInfo)
1145 Объявляет — FDateTime TimeStampBeforeEviction = CacheInfo->TimeStamp;
1147 Если (InResultInfo.Result == EInstallBundleReleaseResult::OK)
1151   Объявляет — FBundleInfo& BundleInfo = BundleInfoMap.FindChecked(InResultInfo.BundleName);
1152   Вызывает checkf(GetBundleStatus(BundleInfo) != EBundleState::Mounted, TEXT("Mounted Install Bundles should never be evicted!"))
1153   Вызывает SetBundleStatus(BundleInfo, EBundleState::NotInstalled)
1156   Записывает в CacheInfo->CurrentInstallSize значение 0
1157   Записывает в CacheInfo->InstallOverheadSize значение 0
1158   Записывает в CacheInfo->TimeStamp значение FDateTime::MinValue()
1159   Вызывает BundleCache->AddOrUpdateBundle(Source->GetSourceType(), *CacheInfo)
1163 Объявляет — auto CacheEvictKey = MakeTuple(BundleCache->GetName(), InResultInfo.BundleName);
1164 Объявляет — TArray<FInstallBundleSourceType> SourcesForCache = CachesPendingEvictToSources.FindChecked(CacheEvictKey);
1165 Вызывает SourcesForCache.RemoveSwap(Source->GetSourceType(), EAllowShrinking::No)
1166 Если (SourcesForCache.Num() == 0)
1168   Вызывает CachesPendingEvictToSources.Remove(CacheEvictKey)
1171   Вызывает verify(BundleCache->ClearPendingEvict(InResultInfo.BundleName))
1175 Объявляет — auto SourceEvictionKey = MakeTuple(Source->GetSourceType(), InResultInfo.BundleName);
1176 Объявляет — TArray<FCacheEvictionRequestorRef> CacheEvictionRequestors = PendingCacheEvictions.FindAndRemoveChecked(SourceEvictionKey);
1179 Объявляет — bool bHasContentRequest = Algo::AnyOf(CacheEvictionRequestors, [](const FCacheEvictionRequestorRef& Requestor) -> bool { return Requestor->GetEvictionRequestorType() == ECacheEvictionRequestorType::ContentRequest; });
1184 Если (bHasContentRequest)
1186   Вызывает LOG_INSTALL_BUNDLE_MAN(Verbose, TEXT("Evicted Bundle %s with result %s from %s. TimeStamp: %s"), *InResultInfo.BundleName.ToString(), LexToString(InResultInfo.Result), LexToString(Source->GetSourceType()), *TimeStampBeforeEviction.ToString())
1189   Вызывает InstallBundleManagerAnalytics::FireEvent_BundleEvictedFromCache(AnalyticsProvider.Get(), InResultInfo.BundleName.ToString(), LexToString(Source->GetSourceType()), TimeStampBeforeEviction, LexToString(InResultInfo.Result))
1195 Иначе
1198   Вызывает LOG_INSTALL_BUNDLE_MAN(Verbose, TEXT("Flushed Bundle %s with result %s from %s."), *InResultInfo.BundleName.ToString(), LexToString(InResultInfo.Result), LexToString(Source->GetSourceType()))
1203 Перебор — for (FCacheEvictionRequestorRef& Requestor : CacheEvictionRequestors)
1205   Вызывает CacheEvictionComplete(Source, InResultInfo, MoveTemp(Requestor))
```

<a id="sym-231550"></a>

## FDefaultInstallBundleManager::CacheEvictionComplete::__anon3325979f1002

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 1180 · function

```
bool FDefaultInstallBundleManager::CacheEvictionComplete::__anon3325979f1002(const FCacheEvictionRequestorRef& Requestor)
```

Лямбда AST · строки 1180–1182

```
1179 Захват лямбды — []
1181 Возвращает Requestor->GetEvictionRequestorType() == ECacheEvictionRequestorType::ContentRequest
```

<a id="sym-231551"></a>

## FDefaultInstallBundleManager::CacheEvictionComplete

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 1209 · function

```
void FDefaultInstallBundleManager::CacheEvictionComplete(TSharedRef<IInstallBundleSource> Source,const FInstallBundleSourceReleaseContentResultInfo & InResultInfo,FCacheEvictionRequestorRef Requestor)
```

AST · строки 1209–1245

```
1211 Объявляет — TArray<FInstallBundleSourceType>& EvictFromSources = Requestor->BundlesToEvictFromSourcesMap.FindChecked(InResultInfo.BundleName);
1212 Вызывает EvictFromSources.RemoveSwap(Source->GetSourceType(), EAllowShrinking::No)
1213 Если (EvictFromSources.Num() == 0)
1215   Вызывает Requestor->BundlesToEvictFromSourcesMap.Remove(InResultInfo.BundleName)
1218 Если (Requestor->BundlesToEvictFromSourcesMap.Num() > 0)
1220   Завершает вызов без значения
1223 Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(Requestor->GetLogVerbosityOverride(), Display, TEXT("%s done waiting for all cache evictions!"), *Requestor->GetEvictionRequestorName())
1225 Если (Requestor->GetEvictionRequestorType() == ECacheEvictionRequestorType::ContentRequest)
1227   Объявляет — FContentRequestRef ContentRequest = StaticCastSharedRef<FContentRequest>(Requestor);
1228   Если (ContentRequest->bIsCanceled)
1230     Вызывает StatsEnd(ContentRequest->GetStatsKey(), EContentRequestState::ReservingCache)
1231     Записывает в ContentRequest->StepResult значение EContentRequestStepResult::Done
1233   Иначе
1237     Вызывает TryReserveCache(ContentRequest)
1240 Иначе
1240   Если (Requestor->GetEvictionRequestorType() == ECacheEvictionRequestorType::CacheFlush)
1242     Объявляет — FCacheFlushRequestRef FlushRequest = StaticCastSharedRef<FCacheFlushRequest>(Requestor);
1243     Вызывает FlushRequest->Callback.ExecuteIfBound()
```

<a id="sym-231552"></a>

## FDefaultInstallBundleManager::GetEnabledBundleSourcesForRequest

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 1247 · function

```
TArray<TSharedPtr<IInstallBundleSource>> FDefaultInstallBundleManager::GetEnabledBundleSourcesForRequest(FContentRequestRef Request) const
```

AST · строки 1247–1251

```
1249 Объявляет — const FBundleInfo& BundleInfo = BundleInfoMap.FindChecked(Request->BundleName);
1250 Возвращает GetEnabledBundleSourcesForRequest(BundleInfo)
```

<a id="sym-231553"></a>

## FDefaultInstallBundleManager::GetEnabledBundleSourcesForRequest

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 1253 · function

```
TArray<TSharedPtr<IInstallBundleSource>> FDefaultInstallBundleManager::GetEnabledBundleSourcesForRequest(const FBundleInfo & BundleInfo) const
```

AST · строки 1253–1262

```
1255 Объявляет — TArray<TSharedPtr<IInstallBundleSource>> EnabledSources;
1256 Вызывает EnabledSources.Reserve(BundleInfo.ContributingSources.Num())
1257 Перебор — for (const FBundleSourceRelevance& SourceRel : BundleInfo.ContributingSources)
1259   Вызывает EnabledSources.Add(BundleSources.FindChecked(SourceRel.SourceType))
1261 Возвращает EnabledSources
```

<a id="sym-231554"></a>

## FDefaultInstallBundleManager::UpdateBundleSources

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 1264 · function

```
void FDefaultInstallBundleManager::UpdateBundleSources(FContentRequestRef Request)
```

AST · строки 1264–1290

```
1266 Вызывает StatsBegin(Request->GetStatsKey(), EContentRequestState::UpdatingBundleSources)
1268 Записывает в Request->StepResult значение EContentRequestStepResult::Waiting
1269 Объявляет — TArray<TSharedPtr<IInstallBundleSource>> EnabledBundleSources = GetEnabledBundleSourcesForRequest(Request);
1270 Записывает в Request->RequiredSourceRequestResultsCount значение EnabledBundleSources.Num()
1271 Перебор — for (const TSharedPtr<IInstallBundleSource>& Source : EnabledBundleSources)
1273   Вызывает Request->SourcePauseFlags.Emplace(Source->GetSourceType(), EInstallBundlePauseFlags::None)
1275   Объявляет — IInstallBundleSource::FRequestUpdateContentBundleContext Context;
1276   Записывает в Context.BundleName значение Request->BundleName
1277   Записывает в Context.Flags значение Request->Flags
1278   Записывает в Context.LogVerbosityOverride значение Request->LogVerbosityOverride
1279   Вызывает Context.PausedCallback.BindRaw(this, &FDefaultInstallBundleManager::UpdateBundleSourcePause, Request)
1280   Вызывает Context.CompleteCallback.BindRaw(this, &FDefaultInstallBundleManager::UpdateBundleSourceComplete, Request)
1281   Записывает в Context.RequestSharedContext значение Request->RequestSharedContext
1282   Записывает в Context.StatsCookie значение Request->GetStatsCookie()
1284   Вызывает Source->RequestUpdateContent(MoveTemp(Context))
1289 Записывает в Request->RequestSharedContext значение nullptr
```

<a id="sym-231555"></a>

## FDefaultInstallBundleManager::UpdateBundleSourceComplete

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 1292 · function

```
void FDefaultInstallBundleManager::UpdateBundleSourceComplete(TSharedRef<IInstallBundleSource> Source,FInstallBundleSourceUpdateContentResultInfo InResultInfo,FContentRequestRef Request)
```

AST · строки 1292–1463

```
1294 Объявляет — FInstallBundleSourceType SourceType = Source->GetSourceType();
1296 Вызывает Request->SourcePauseFlags.Remove(SourceType)
1298 Вызывает Request->SourceRequestResults.Emplace(SourceType, MoveTemp(InResultInfo))
1301 Объявляет — TOptional<FInstallBundleSourceProgress> Progress = BundleSources.FindChecked(SourceType)->GetBundleProgress(Request->BundleName);
1302 Если (Progress)
1304   Вызывает Request->CachedSourceProgress.Emplace(SourceType, MoveTemp(*Progress))
1307 Если (Request->SourceRequestResults.Num() != Request->RequiredSourceRequestResultsCount)
1309   Завершает вызов без значения
1312 Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(Request->LogVerbosityOverride, Display, TEXT("Bundle %s done waiting for all bundle sources!"), *Request->BundleName.ToString())
1314 Объявляет — FBundleInfo& BundleInfo = BundleInfoMap.FindChecked(Request->BundleName);
1315 Записывает в BundleInfo.ContentPaths значение {}
1317 Перебор — for (TPair<FInstallBundleSourceType, FInstallBundleSourceUpdateContentResultInfo>& Pair : Request->SourceRequestResults)
1319   Объявляет — FInstallBundleSourceUpdateContentResultInfo& ResultInfo = Pair.Value;
1322   Если (FName* CacheName = BundleSourceCaches.Find(Pair.Key))
1324     Объявляет — const TSharedRef<FInstallBundleCache>& BundleCache = BundleCaches.FindChecked(*CacheName);
1326     Если (TOptional<FInstallBundleCacheBundleInfo> CacheBundleInfo = BundleCache->GetBundleInfo(Pair.Key, Request->BundleName))
1328       Если (ResultInfo.Result == EInstallBundleResult::OK)
1334         Объявляет — const bool bCacheHit = !ResultInfo.bContentWasInstalled;
1335         Если (bCacheHit)
1337           Вызывает InstallBundleManagerAnalytics::FireEvent_BundleCacheHit(AnalyticsProvider.Get(), BundleInfo.BundleNameString, Pair.Key.GetNameStr())
1340         Иначе
1346           Объявляет — const bool bWasPatchRequired = CacheBundleInfo->CurrentInstallSize > 0 || ResultInfo.CurrentInstallSize == 0;
1347           Вызывает InstallBundleManagerAnalytics::FireEvent_BundleCacheMiss(AnalyticsProvider.Get(), BundleInfo.BundleNameString, Pair.Key.GetNameStr(), bWasPatchRequired)
1352         Записывает в CacheBundleInfo->InstallOverheadSize значение 0
1355       Записывает в CacheBundleInfo->CurrentInstallSize значение ResultInfo.CurrentInstallSize
1356       Записывает в CacheBundleInfo->TimeStamp значение ResultInfo.LastAccessTime
1360       Вызывает check(ResultInfo.Result != EInstallBundleResult::OK || CacheBundleInfo->CurrentInstallSize == CacheBundleInfo->FullInstallSize)
1361       Вызывает BundleCache->AddOrUpdateBundle(Pair.Key, *CacheBundleInfo)
1365   Если (Request->Result == EInstallBundleResult::OK && ResultInfo.Result != EInstallBundleResult::OK)
1367     Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(Request->LogVerbosityOverride, Display, TEXT("Bundle %s finished bundle sources with error %s"), *Request->BundleName.ToString(), LexToString(ResultInfo.Result))
1369     Записывает в Request->Result значение ResultInfo.Result
1370     Записывает в Request->OptionalErrorText значение MoveTemp(ResultInfo.OptionalErrorText)
1371     Записывает в Request->OptionalErrorCode значение MoveTemp(ResultInfo.OptionalErrorCode)
1373   Иначе
1373     Если (Request->Result == EInstallBundleResult::OK)
1375       Объявляет — TArray<TUniquePtr<UE::IoStore::FOnDemandMountArgs>> CreatedOnDemandMountArgs;
1376       Перебор — for (FString& ContentPath : ResultInfo.ContentPaths)
1380         Если (ContentPath.EndsWith(TEXTVIEW(".pak")))
1382           Вызывает BundleInfo.ContentPaths.ContentPaths.Emplace(MoveTemp(ContentPath), ResultInfo.MountOptions)
1387         Если (ResultInfo.OnDemandMountArgs.IsEmpty() && ContentPath.EndsWith(TEXTVIEW(".uondemandtoc")))
1389           Объявляет — TUniquePtr<UE::IoStore::FOnDemandMountArgs> MountArgs = MakeUnique<UE::IoStore::FOnDemandMountArgs>();
1390           Записывает в MountArgs->MountId значение Request->BundleName.ToString()
1391           Записывает в MountArgs->FilePath значение ContentPath
1393           Если (EnumHasAnyFlags(ResultInfo.MountOptions.MountFlags, FPakMountOptions::EMountFlags::WithSoftReferences))
1395             Обновляет MountArgs->Options операцией |= с UE::IoStore::EOnDemandMountOptions::WithSoftReferences
1398           Вызывает CreatedOnDemandMountArgs.Add(MoveTemp(MountArgs))
1402       Вызывает Request->OnDemandMountArgs.Append(MoveTemp(CreatedOnDemandMountArgs))
1403       Вызывает Request->OnDemandMountArgs.Append(MoveTemp(ResultInfo.OnDemandMountArgs))
1405       Вызывает BundleInfo.ContentPaths.AdditionalRootDirs.Append(MoveTemp(ResultInfo.AdditionalRootDirs))
1406       Записывает в BundleInfo.ContentPaths.ProjectName значение ResultInfo.ProjectName
1407       Записывает в BundleInfo.ContentPaths.PakOrder значение FMath::Max(BundleInfo.ContentPaths.PakOrder, ResultInfo.PakOrder)
1410   Если (ResultInfo.bContentWasInstalled)
1412     Записывает в Request->bContentWasInstalled значение true
1415 Вызывает Request->SourceRequestResults.Empty()
1418 Вызывает BundleInfo.ContentPaths.ContentPaths.Sort([](const TPair<FString, FPakMountOptions>& A, const TPair<FString, FPakMountOptions>& B) { return A.Key > B.Key; })
1423 Если (BundleInfo.bContainsIoStoreOnDemandTocs)
1425   Вызывает ensureMsgf(!Request->OnDemandMountArgs.IsEmpty(), TEXT("Expected OnDemandMountArgs for bundle %s, check that your bundles sources are configured to match the data being installed. This could also be caused by improper ini settings or CVars."), *Request->BundleName.ToString())
1428 Иначе
1430   Вызывает ensureMsgf(Request->OnDemandMountArgs.IsEmpty(), TEXT("Unexpected OnDemandMountArgs for bundle %s, check that your bundles sources are configured to match the data being installed. This could also be caused by improper ini settings or CVars."), *Request->BundleName.ToString())
1437 Записывает в BundleInfo.ContentPaths.bContainsChunks значение BundleInfo.ContentPaths.ContentPaths.IsEmpty()
1438 Перебор — for (const TPair<FString, FPakMountOptions>& Pair : BundleInfo.ContentPaths.ContentPaths)
1440   Объявляет — const FString& ContentPath = Pair.Key;
1441   Записывает в BundleInfo.ContentPaths.bContainsChunks значение ContentPath.EndsWith(TEXTVIEW(".pak")) && FPlatformMisc::GetPakchunkIndexFromPakFile(ContentPath) != INDEX_NONE
1444   Если (BundleInfo.ContentPaths.bContainsChunks)
1446     Выходит из ближайшего цикла или switch — break;
1450 Если (StateSignifiesNeedsInstall(GetBundleStatus(BundleInfo)))
1452   Если (Request->Result == EInstallBundleResult::OK)
1454     Вызывает SetBundleStatus(BundleInfo, EBundleState::NeedsMount)
1458 Записывает в Request->StepResult значение EContentRequestStepResult::Done
1460 Вызывает StatsEnd(Request->GetStatsKey(), EContentRequestState::UpdatingBundleSources)
1462 Вызывает PersistentStats->UpdateForBundleSource(InResultInfo, SourceType, Request->BundleName.ToString())
```

<a id="sym-231556"></a>

## FDefaultInstallBundleManager::UpdateBundleSourceComplete::__anon3325979f1102

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 1419 · function

```
FDefaultInstallBundleManager::UpdateBundleSourceComplete::__anon3325979f1102(const TPair<FString, FPakMountOptions>& A, const TPair<FString, FPakMountOptions>& B)
```

Лямбда AST · строки 1419–1421

```
1418 Захват лямбды — []
1420 Возвращает A.Key > B.Key
```

<a id="sym-231557"></a>

## FDefaultInstallBundleManager::UpdateBundleSourcePause

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 1465 · function

```
void FDefaultInstallBundleManager::UpdateBundleSourcePause(TSharedRef<IInstallBundleSource> Source,FInstallBundleSourcePauseInfo InPauseInfo,FContentRequestRef Request)
```

AST · строки 1465–1474

```
1467 Объявляет — FInstallBundleSourceType SourceType = Source->GetSourceType();
1469 Записывает в Request->SourcePauseFlags.FindChecked(SourceType) значение InPauseInfo.PauseFlags
1470 Если (InPauseInfo.bDidPauseChange)
1472   Записывает в Request->bForcePauseCallback значение true
```

<a id="sym-231558"></a>

## FDefaultInstallBundleManager::UpdateBundleSources

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 1476 · function

```
void FDefaultInstallBundleManager::UpdateBundleSources(FContentReleaseRequestRef Request)
```

AST · строки 1476–1567

```
1478 Если (Request->bIsCanceled)
1480   Записывает в Request->StepResult значение EContentRequestStepResult::Done
1481   Завершает вызов без значения
1484 Если (EnumHasAnyFlags(Request->Flags, EInstallBundleReleaseRequestFlags::SkipReleaseUnmountOnly))
1486   Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(Request->LogVerbosityOverride, Display, TEXT("Skipping Updated Sources for Release Request %s"), *Request->BundleName.ToString())
1487   Записывает в Request->StepResult значение EContentRequestStepResult::Done
1488   Завершает вызов без значения
1491 Объявляет — FBundleInfo& BundleInfo = BundleInfoMap.FindChecked(Request->BundleName);
1494 Если (BundleInfo.bMountedOnDemandTocs)
1496   Вызывает check(OnDemandIoStore)
1497   Объявляет — const FIoStatus UnmountStatus = OnDemandIoStore->Unmount(Request->BundleName.ToString());
1498   Если (!UnmountStatus.IsOk())
1500     Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(Request->LogVerbosityOverride, Error, TEXT("Error unmounting ondemand toc for bundle '%s' : %s"), *BundleInfo.BundleNameString, *UnmountStatus.ToString())
1503     Записывает в Request->Result значение EInstallBundleReleaseResult::ManifestArchiveError
1504     Записывает в Request->StepResult значение EContentRequestStepResult::Done
1505     Завершает вызов без значения
1508   Записывает в BundleInfo.bMountedOnDemandTocs значение false
1512 Перебор — for (const TPair<FName, TSharedRef<FInstallBundleCache>>& Pair : BundleCaches)
1514   Вызывает Pair.Value->Release(Request->BundleName)
1517 Перебор — for (const TPair<FInstallBundleSourceType, TSharedPtr<IInstallBundleSource>>& Pair : BundleSources)
1519   Если (const FName* CacheName = BundleSourceCaches.Find(Pair.Key))
1521     Если (BundleCaches.FindChecked(*CacheName)->GetBundleInfo(Pair.Key, Request->BundleName))
1523       Вызывает Request->SourceReleaseRequestResults.Emplace(Pair.Key)
1524       Переходит к следующей итерации — continue;
1528   Если (EnumHasAnyFlags(Request->Flags, EInstallBundleReleaseRequestFlags::RemoveFilesIfPossible))
1530     Вызывает Request->SourceRemoveRequestResults.Emplace(Pair.Key)
1532   Иначе
1534     Вызывает Request->SourceReleaseRequestResults.Emplace(Pair.Key)
1538 Вызывает check(Request->SourceReleaseRequestResults.Num() > 0 || Request->SourceRemoveRequestResults.Num() > 0)
1540 Записывает в Request->StepResult значение EContentRequestStepResult::Waiting
1542 Перебор — for (const TPair<FInstallBundleSourceType, TOptional<FInstallBundleSourceReleaseContentResultInfo>>& Pair : Request->SourceRemoveRequestResults)
1544   Объявляет — const TSharedPtr<IInstallBundleSource>& BundleSource = BundleSources.FindChecked(Pair.Key);
1546   Объявляет — IInstallBundleSource::FRequestReleaseContentBundleContext Context;
1547   Записывает в Context.BundleName значение Request->BundleName
1548   Записывает в Context.Flags значение Request->Flags
1549   Записывает в Context.LogVerbosityOverride значение Request->LogVerbosityOverride
1550   Вызывает Context.CompleteCallback.BindRaw(this, &FDefaultInstallBundleManager::UpdateBundleSourceReleaseComplete, Request)
1552   Вызывает BundleSource->RequestReleaseContent(MoveTemp(Context))
1555 Перебор — for (const TPair<FInstallBundleSourceType, TOptional<FInstallBundleSourceReleaseContentResultInfo>>& Pair : Request->SourceReleaseRequestResults)
1557   Объявляет — const TSharedPtr<IInstallBundleSource>& BundleSource = BundleSources.FindChecked(Pair.Key);
1559   Объявляет — IInstallBundleSource::FRequestReleaseContentBundleContext Context;
1560   Записывает в Context.BundleName значение Request->BundleName
1561   Записывает в Context.Flags значение (Request->Flags & ~EInstallBundleReleaseRequestFlags::RemoveFilesIfPossible)
1562   Записывает в Context.LogVerbosityOverride значение Request->LogVerbosityOverride
1563   Вызывает Context.CompleteCallback.BindRaw(this, &FDefaultInstallBundleManager::UpdateBundleSourceReleaseComplete, Request)
1565   Вызывает BundleSource->RequestReleaseContent(MoveTemp(Context))
```

<a id="sym-231559"></a>

## FDefaultInstallBundleManager::UpdateBundleSourceReleaseComplete

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 1569 · function

```
void FDefaultInstallBundleManager::UpdateBundleSourceReleaseComplete(TSharedRef<IInstallBundleSource> Source,FInstallBundleSourceReleaseContentResultInfo InResultInfo,FContentReleaseRequestRef Request)
```

AST · строки 1569–1651

```
1572 Объявляет — TOptional<FInstallBundleSourceReleaseContentResultInfo>* Result = Request->SourceRemoveRequestResults.Find(Source->GetSourceType());
1573 Если (Result == nullptr)
1575   Записывает в Result значение Request->SourceReleaseRequestResults.Find(Source->GetSourceType())
1578 Вызывает check(Result)
1579 Вызывает Result->Emplace(InResultInfo)
1582 Перебор — for (const TPair<FInstallBundleSourceType, TOptional<FInstallBundleSourceReleaseContentResultInfo>>& Pair : Request->SourceRemoveRequestResults)
1584   Если (!Pair.Value)
1586     Завершает вызов без значения
1590 Перебор — for (const TPair<FInstallBundleSourceType, TOptional<FInstallBundleSourceReleaseContentResultInfo>>& Pair : Request->SourceReleaseRequestResults)
1592   Если (!Pair.Value)
1594     Завершает вызов без значения
1598 Объявляет — bool bContentWasRemoved = false;
1599 Перебор — for (const TPair<FInstallBundleSourceType, TOptional<FInstallBundleSourceReleaseContentResultInfo>>& Pair : Request->SourceRemoveRequestResults)
1601   Объявляет — const FInstallBundleSourceReleaseContentResultInfo& ResultInfo = *Pair.Value;
1602   Если (Request->Result == EInstallBundleReleaseResult::OK && ResultInfo.Result != EInstallBundleReleaseResult::OK)
1604     Записывает в Request->Result значение ResultInfo.Result
1607   Если (ResultInfo.bContentWasRemoved)
1609     Записывает в bContentWasRemoved значение true
1613 Перебор — for (const TPair<FInstallBundleSourceType, TOptional<FInstallBundleSourceReleaseContentResultInfo>>& Pair : Request->SourceReleaseRequestResults)
1615   Объявляет — const FInstallBundleSourceReleaseContentResultInfo& ResultInfo = *Pair.Value;
1616   Если (Request->Result == EInstallBundleReleaseResult::OK && ResultInfo.Result != EInstallBundleReleaseResult::OK)
1618     Записывает в Request->Result значение ResultInfo.Result
1621   Если (ResultInfo.bContentWasRemoved)
1624     Записывает в bContentWasRemoved значение true
1628   Если (const FName* CacheName = BundleSourceCaches.Find(Pair.Key))
1630     Объявляет — const TSharedRef<FInstallBundleCache>& BundleCache = BundleCaches.FindChecked(*CacheName);
1631     Если (TOptional<FInstallBundleCacheBundleInfo> CacheInfo = BundleCache->GetBundleInfo(Pair.Key, Request->BundleName))
1633       Записывает в CacheInfo->TimeStamp значение ResultInfo.LastAccessTime
1634       Вызывает BundleCache->AddOrUpdateBundle(Pair.Key, *CacheInfo)
1639 Объявляет — FBundleInfo& BundleInfo = BundleInfoMap.FindChecked(Request->BundleName);
1641 Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(Request->LogVerbosityOverride, Display, TEXT("Release of Bundle %s done waiting for all bundle sources!"), *BundleInfo.BundleNameString)
1643 Если (bContentWasRemoved)
1647   Вызывает SetBundleStatus(BundleInfo, EBundleState::NotInstalled)
1650 Записывает в Request->StepResult значение EContentRequestStepResult::Done
```

<a id="sym-231560"></a>

## FDefaultInstallBundleManager::TickAsyncIOTasks

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 1653 · function

```
void FDefaultInstallBundleManager::TickAsyncIOTasks()
```

AST · строки 1653–1658

```
1655 Вызывает CSV_SCOPED_TIMING_STAT(InstallBundleManager, InstallBundleManager_TickAsyncMountTasks)
1657 Вызывает InstallBundleUtil::FinishInstallBundleAsyncIOTasks(AsyncIOTasks)
```

<a id="sym-231561"></a>

## FDefaultInstallBundleManager::MountPaks

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 1660 · function

```
void FDefaultInstallBundleManager::MountPaks(FContentRequestRef Request)
```

AST · строки 1660–1898

```
1662 Вызывает check(!Request->bIsCanceled && Request->Result == EInstallBundleResult::OK)
1664 Если (EnumHasAnyFlags(Request->Flags, EInstallBundleRequestFlags::SkipMount) && Request->OnDemandMountArgs.IsEmpty())
1666   Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(Request->LogVerbosityOverride, Display, TEXT("Skipping Mounting Paks for Request %s"), *Request->BundleName.ToString())
1668   Записывает в Request->StepResult значение EContentRequestStepResult::Done
1669   Завершает вызов без значения
1672 Вызывает SCOPED_BOOT_TIMING("FDefaultInstallBundleManager::MountPaks")
1673 Вызывает TRACE_BEGIN_REGION(*WriteToString<256>(TEXT("Mount "), FNameBuilder(Request->BundleName)), TEXT("InstallBundles"))
1675 Объявляет — FBundleInfo& BundleInfo = BundleInfoMap.FindChecked(Request->BundleName);
1678 Записывает в Request->StepResult значение EContentRequestStepResult::Waiting
1680 Объявляет — auto MountPaksWorkFunc = [ContentPaths = GetPakMountList(Request, BundleInfo) , PakOrder = BundleInfo.ContentPaths.PakOrder , LogVerbosityOverride = Request->LogVerbosityOverride](TValueOrError<void, UE::UnifiedError::FError>& OutResult) mutable -> bool { return MountPaksInList(ContentPaths, OutResult, LogVerbosityOverride, PakOrder); };
1688 Объявляет — auto OnPakMountCompleteFunc = [this, WeakThis = AsWeak(), Request](bool bMountedPaks, const TValueOrError<void, UE::UnifiedError::FError>& MountResult) mutable { TSharedPtr<IInstallBundleManager> PinnedThis = WeakThis.Pin(); if (!PinnedThis) { return; } FBundleInfo& BundleInfoLambda = BundleInfoMap.FindChecked(Request->BundleName); if (bMountedPaks) { FCoreDelegates::OnOptimizeMemoryUsageForMountedPaks.Execute(); } if (!MountResult.HasValue()) { // TODO: Improve this with FError - currently the error code is lost Request->Result = EInstallBundleResult::InstallError; Request->OptionalErrorText = MountResult.GetError().GetErrorMessage(); Request->StepResult = EContentRequestStepResult::Done; StatsEnd(Request->GetStatsKey(), EContentRequestState::Mounting); TRACE_BOOKMARK(TEXT("Finished Mount Bundle %s"), *Request->BundleName.ToString()); return; } for (const FString& RootDir : BundleInfoLambda.ContentPaths.AdditionalRootDirs) { // TODO: We should have a function to remove these so they don't leak at metaverse scale FPlatformMisc::AddAdditionalRootDirectory(RootDir); } OnPaksMountedInternal(Request, BundleInfoLambda); // Update bundle status SetBundleStatus(BundleInfoLambda, EBundleState::Mounted); StatsEnd(Request->GetStatsKey(), EContentRequestState::Mounting); TRACE_END_REGION(*WriteToString<256>(TEXT("Mount "), FNameBuilder(Request->BundleName))); Request->StepResult = EContentRequestStepResult::Done; };
1731 Объявляет — auto OnPakMountingFunc = [this, WeakThis = AsWeak(), Request]() mutable { TSharedPtr<IInstallBundleManager> PinnedThis = WeakThis.Pin(); if (!PinnedThis) { return; } FBundleInfo& BundleInfoLambda = BundleInfoMap.FindChecked(Request->BundleName); OnPaksMountingInternal(Request, BundleInfoLambda); };
1742 Объявляет — const bool bIsAsyncMount = EnumHasAnyFlags(Request->Flags, EInstallBundleRequestFlags::AsyncMount);
1743 Объявляет — TUniqueFunction<void()> StartMountPaksFunc = [MountPaksWorkFunc = MoveTemp(MountPaksWorkFunc) , OnPakMountCompleteFunc = MoveTemp(OnPakMountCompleteFunc) , OnPakMountingFunc = MoveTemp(OnPakMountingFunc) , bIsAsyncMount]() mutable { if (!bIsAsyncMount) { TValueOrError<void, UE::UnifiedError::FError> MountResult = MakeValue(); OnPakMountingFunc(); const bool bMountedPaks = MountPaksWorkFunc(MountResult); OnPakMountCompleteFunc(bMountedPaks, MountResult); } else { InstallBundleUtil::StartInstallBundleAsyncIOTask( [MountPaksWorkFunc = MoveTemp(MountPaksWorkFunc) , OnPakMountCompleteFunc = MoveTemp(OnPakMountCompleteFunc) , OnPakMountingFunc = MoveTemp(OnPakMountingFunc)]() mutable { TValueOrError<void, UE::UnifiedError::FError> MountResult = MakeValue(); OnPakMountingFunc(); const bool bMountedPaks = MountPaksWorkFunc(MountResult); ExecuteOnGameThread(UE_SOURCE_LOCATION, [OnPakMountCompleteFunc = MoveTemp(OnPakMountCompleteFunc) , MountResult = MoveTemp(MountResult) , bMountedPaks]() mutable { OnPakMountCompleteFunc(bMountedPaks, MountResult); }); }); } };
1782 Если (Request->OnDemandMountArgs.IsEmpty() || BundleInfo.bMountedOnDemandTocs || !AllowIoStoreOnDemandMount(Request, BundleInfo))
1784   Если (EnumHasAnyFlags(Request->Flags, EInstallBundleRequestFlags::SkipMount))
1786     Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(Request->LogVerbosityOverride, Display, TEXT("Skipping Mounting Paks for Request %s"), *Request->BundleName.ToString())
1788     Вызывает TRACE_END_REGION(*WriteToString<256>(TEXT("Mount "), FNameBuilder(Request->BundleName)))
1789     Записывает в Request->StepResult значение EContentRequestStepResult::Done
1790     Завершает вызов без значения
1793   Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(Request->LogVerbosityOverride, Display, TEXT("Mounting Paks for Request %s"), *BundleInfo.BundleNameString)
1794   Вызывает StatsBegin(Request->GetStatsKey(), EContentRequestState::Mounting)
1795   Вызывает StartMountPaksFunc()
1796   Завершает вызов без значения
1799 Если (!OnDemandIoStore)
1801   Записывает в OnDemandIoStore значение UE::IoStore::TryGetOnDemandIoStore()
1802   Если (!OnDemandIoStore)
1804     Записывает в Request->Result значение EInstallBundleResult::InitializationError
1805     Записывает в Request->OptionalErrorCode значение TEXT("IoStoreOnDemand_Not_Found")
1806     Записывает в Request->StepResult значение EContentRequestStepResult::Done
1807     Завершает вызов без значения
1811 Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(Request->LogVerbosityOverride, Display, TEXT("Mounting OnDemand Tocs for Request %s"), *BundleInfo.BundleNameString)
1812 Вызывает StatsBegin(Request->GetStatsKey(), EContentRequestState::Mounting)
1814 Операция — struct FOnDemandMountContext { FContentRequestPtr Request; TArray<UE::IoStore::FOnDemandMountResult> Results; TUniqueFunction<void()> StartMountPaksFunc; TWeakPtr<FDefaultInstallBundleManager> WeakThis; ~FOnDemandMountContext() { ExecuteOnGameThread(UE_SOURCE_LOCATION, [Request = Request , StartMountPaksFunc = MoveTemp(StartMountPaksFunc) , Results = MoveTemp(Results) , WeakThis = MoveTemp(WeakThis)] { TSharedPtr<FDefaultInstallBundleManager> PinnedThis = WeakThis.Pin(); if (!PinnedThis) { return; } for (const UE::IoStore::FOnDemandMountResult& MountResult : Results) { if (!MountResult.Status.IsOk() && MountResult.Status.GetErrorCode() != EIoErrorCode::PendingEncryptionKey) { FString StatusString = MountResult.Status.ToString(); LOG_INSTALL_BUNDLE_MAN(Error, TEXT("Error mounting on demand toc for '%s' : %s"), *Request->BundleName.ToString(), *StatusString); FString ErrorCode = GetIoErrorText(MountResult.Status.GetErrorCode()); ErrorCode.ReplaceCharInline(TEXT(' '), TEXT('_'), ESearchCase::CaseSensitive); PinnedThis->StatsEnd(Request->GetStatsKey(), EContentRequestState::Mounting); TRACE_END_REGION(*WriteToString<256>(TEXT("Mount "), FNameBuilder(Request->BundleName))); Request->Result = EInstallBundleResult::InstallError; Request->OptionalErrorCode = MoveTemp(ErrorCode); Request->OptionalErrorText = FText::AsCultureInvariant(MountResult.Status.ToString()); // IOStore errors aren't localized Request->StepResult = EContentRequestStepResult::Done; return; } } FBundleInfo& BundleInfo = PinnedThis->BundleInfoMap.FindChecked(Request->BundleName); BundleInfo.bMountedOnDemandTocs = true; if (EnumHasAnyFlags(Request->Flags, EInstallBundleRequestFlags::SkipMount)) { LOG_INSTALL_BUNDLE_MAN_OVERRIDE(Request->LogVerbosityOverride, Display, TEXT("Skipping Mounting Paks for Request %s"), *Request->BundleName.ToString()); PinnedThis->StatsEnd(Request->GetStatsKey(), EContentRequestState::Mounting); TRACE_END_REGION(*WriteToString<256>(TEXT("Mount "), FNameBuilder(Request->BundleName))); Request->StepResult = EContentRequestStepResult::Done; return; } LOG_INSTALL_BUNDLE_MAN_OVERRIDE(Request->LogVerbosityOverride, Display, TEXT("Mounting Paks for Request %s"), *BundleInfo.BundleNameString); StartMountPaksFunc(); }); } }
1875 Объявляет — TSharedRef<FOnDemandMountContext> OnDemandMountContext = MakeShared<FOnDemandMountContext>();
1876 Записывает в OnDemandMountContext->Request значение Request
1877 Записывает в OnDemandMountContext->StartMountPaksFunc значение MoveTemp(StartMountPaksFunc)
1878 Записывает в OnDemandMountContext->WeakThis значение StaticCastWeakPtr<FDefaultInstallBundleManager>(AsWeak())
1880 Перебор — for (TUniquePtr<UE::IoStore::FOnDemandMountArgs>& BundleMountArgs : Request->OnDemandMountArgs)
1882   Если (BundleMountArgs->MountId.IsEmpty())
1884     Записывает в BundleMountArgs->MountId значение BundleInfo.BundleNameString
1886   Иначе
1886     Если (!ensureMsgf(BundleMountArgs->MountId == BundleInfo.BundleNameString, TEXT("Expected MountId to match bundle name!")))
1888       Записывает в BundleMountArgs->MountId значение BundleInfo.BundleNameString
1891   Обновляет BundleMountArgs->Options операцией &= с ~UE::IoStore::EOnDemandMountOptions::CallbackOnGameThread
1893   Вызывает UE::IoStore::GetOnDemandIoStore().Mount(MoveTemp(*BundleMountArgs), [OnDemandMountContext](UE::IoStore::FOnDemandMountResult OnDemandMountResult) { OnDemandMountContext->Results.Add(MoveTemp(OnDemandMountResult)); })
```

<a id="sym-231562"></a>

## FDefaultInstallBundleManager::MountPaks::__anon3325979f1202

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 1684 · function

```
bool FDefaultInstallBundleManager::MountPaks::__anon3325979f1202(TValueOrError<void, UE::UnifiedError::FError>& OutResult)
```

Лямбда AST · строки 1684–1686

```
1681 Захват лямбды — [ContentPaths = GetPakMountList(Request, BundleInfo) , PakOrder = BundleInfo.ContentPaths.PakOrder , LogVerbosityOverride = Request->LogVerbosityOverride]
1685 Возвращает MountPaksInList(ContentPaths, OutResult, LogVerbosityOverride, PakOrder)
```

<a id="sym-231563"></a>

## FDefaultInstallBundleManager::MountPaks::__anon3325979f1302

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 1689 · function

```
FDefaultInstallBundleManager::MountPaks::__anon3325979f1302(bool bMountedPaks, const TValueOrError<void, UE::UnifiedError::FError>& MountResult)
```

Лямбда AST · строки 1689–1729

```
1688 Захват лямбды — [this, WeakThis = AsWeak(), Request]
1690 Объявляет — TSharedPtr<IInstallBundleManager> PinnedThis = WeakThis.Pin();
1691 Если (!PinnedThis)
1693   Завершает вызов без значения
1696 Объявляет — FBundleInfo& BundleInfoLambda = BundleInfoMap.FindChecked(Request->BundleName);
1698 Если (bMountedPaks)
1700   Вызывает FCoreDelegates::OnOptimizeMemoryUsageForMountedPaks.Execute()
1703 Если (!MountResult.HasValue())
1706   Записывает в Request->Result значение EInstallBundleResult::InstallError
1707   Записывает в Request->OptionalErrorText значение MountResult.GetError().GetErrorMessage()
1708   Записывает в Request->StepResult значение EContentRequestStepResult::Done
1710   Вызывает StatsEnd(Request->GetStatsKey(), EContentRequestState::Mounting)
1711   Вызывает TRACE_BOOKMARK(TEXT("Finished Mount Bundle %s"), *Request->BundleName.ToString())
1712   Завершает вызов без значения
1715 Перебор — for (const FString& RootDir : BundleInfoLambda.ContentPaths.AdditionalRootDirs)
1718   Вызывает FPlatformMisc::AddAdditionalRootDirectory(RootDir)
1721 Вызывает OnPaksMountedInternal(Request, BundleInfoLambda)
1724 Вызывает SetBundleStatus(BundleInfoLambda, EBundleState::Mounted)
1726 Вызывает StatsEnd(Request->GetStatsKey(), EContentRequestState::Mounting)
1727 Вызывает TRACE_END_REGION(*WriteToString<256>(TEXT("Mount "), FNameBuilder(Request->BundleName)))
1728 Записывает в Request->StepResult значение EContentRequestStepResult::Done
```

<a id="sym-231564"></a>

## FDefaultInstallBundleManager::MountPaks::__anon3325979f1402

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 1732 · function

```
FDefaultInstallBundleManager::MountPaks::__anon3325979f1402()
```

Лямбда AST · строки 1732–1740

```
1731 Захват лямбды — [this, WeakThis = AsWeak(), Request]
1733 Объявляет — TSharedPtr<IInstallBundleManager> PinnedThis = WeakThis.Pin();
1734 Если (!PinnedThis)
1736   Завершает вызов без значения
1738 Объявляет — FBundleInfo& BundleInfoLambda = BundleInfoMap.FindChecked(Request->BundleName);
1739 Вызывает OnPaksMountingInternal(Request, BundleInfoLambda)
```

<a id="sym-231565"></a>

## FDefaultInstallBundleManager::MountPaks::__anon3325979f1502

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 1748 · function

```
FDefaultInstallBundleManager::MountPaks::__anon3325979f1502()
```

Лямбда AST · строки 1748–1775

```
1744 Захват лямбды — [MountPaksWorkFunc = MoveTemp(MountPaksWorkFunc) , OnPakMountCompleteFunc = MoveTemp(OnPakMountCompleteFunc) , OnPakMountingFunc = MoveTemp(OnPakMountingFunc) , bIsAsyncMount]
1749 Если (!bIsAsyncMount)
1751   Объявляет — TValueOrError<void, UE::UnifiedError::FError> MountResult = MakeValue();
1752   Вызывает OnPakMountingFunc()
1753   Объявляет — const bool bMountedPaks = MountPaksWorkFunc(MountResult);
1754   Вызывает OnPakMountCompleteFunc(bMountedPaks, MountResult)
1756 Иначе
1758   Вызывает InstallBundleUtil::StartInstallBundleAsyncIOTask( [MountPaksWorkFunc = MoveTemp(MountPaksWorkFunc) , OnPakMountCompleteFunc = MoveTemp(OnPakMountCompleteFunc) , OnPakMountingFunc = MoveTemp(OnPakMountingFunc)]() mutable { TValueOrError<void, UE::UnifiedError::FError> MountResult = MakeValue(); OnPakMountingFunc(); const bool bMountedPaks = MountPaksWorkFunc(MountResult); ExecuteOnGameThread(UE_SOURCE_LOCATION, [OnPakMountCompleteFunc = MoveTemp(OnPakMountCompleteFunc) , MountResult = MoveTemp(MountResult) , bMountedPaks]() mutable { OnPakMountCompleteFunc(bMountedPaks, MountResult); }); })
```

<a id="sym-231566"></a>

## FDefaultInstallBundleManager::MountPaks::__anon3325979f1502::__anon3325979f1602

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 1762 · function

```
FDefaultInstallBundleManager::MountPaks::__anon3325979f1502::__anon3325979f1602()
```

Лямбда AST · строки 1762–1773

```
1759 Захват лямбды — [MountPaksWorkFunc = MoveTemp(MountPaksWorkFunc) , OnPakMountCompleteFunc = MoveTemp(OnPakMountCompleteFunc) , OnPakMountingFunc = MoveTemp(OnPakMountingFunc)]
1763 Объявляет — TValueOrError<void, UE::UnifiedError::FError> MountResult = MakeValue();
1764 Вызывает OnPakMountingFunc()
1765 Объявляет — const bool bMountedPaks = MountPaksWorkFunc(MountResult);
1766 Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [OnPakMountCompleteFunc = MoveTemp(OnPakMountCompleteFunc) , MountResult = MoveTemp(MountResult) , bMountedPaks]() mutable { OnPakMountCompleteFunc(bMountedPaks, MountResult); })
```

<a id="sym-231567"></a>

## FDefaultInstallBundleManager::MountPaks::__anon3325979f1502::__anon3325979f1602::__anon3325979f1702

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 1770 · function

```
FDefaultInstallBundleManager::MountPaks::__anon3325979f1502::__anon3325979f1602::__anon3325979f1702()
```

Лямбда AST · строки 1770–1772

```
1767 Захват лямбды — [OnPakMountCompleteFunc = MoveTemp(OnPakMountCompleteFunc) , MountResult = MoveTemp(MountResult) , bMountedPaks]
1771 Вызывает OnPakMountCompleteFunc(bMountedPaks, MountResult)
```

<a id="sym-231568"></a>

## FDefaultInstallBundleManager::MountPaks::FOnDemandMountContext::~FOnDemandMountContext

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 1821 · function

```
FDefaultInstallBundleManager::MountPaks::FOnDemandMountContext::~FOnDemandMountContext()
```

AST · строки 1821–1873

```
1823 Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [Request = Request , StartMountPaksFunc = MoveTemp(StartMountPaksFunc) , Results = MoveTemp(Results) , WeakThis = MoveTemp(WeakThis)] { TSharedPtr<FDefaultInstallBundleManager> PinnedThis = WeakThis.Pin(); if (!PinnedThis) { return; } for (const UE::IoStore::FOnDemandMountResult& MountResult : Results) { if (!MountResult.Status.IsOk() && MountResult.Status.GetErrorCode() != EIoErrorCode::PendingEncryptionKey) { FString StatusString = MountResult.Status.ToString(); LOG_INSTALL_BUNDLE_MAN(Error, TEXT("Error mounting on demand toc for '%s' : %s"), *Request->BundleName.ToString(), *StatusString); FString ErrorCode = GetIoErrorText(MountResult.Status.GetErrorCode()); ErrorCode.ReplaceCharInline(TEXT(' '), TEXT('_'), ESearchCase::CaseSensitive); PinnedThis->StatsEnd(Request->GetStatsKey(), EContentRequestState::Mounting); TRACE_END_REGION(*WriteToString<256>(TEXT("Mount "), FNameBuilder(Request->BundleName))); Request->Result = EInstallBundleResult::InstallError; Request->OptionalErrorCode = MoveTemp(ErrorCode); Request->OptionalErrorText = FText::AsCultureInvariant(MountResult.Status.ToString()); // IOStore errors aren't localized Request->StepResult = EContentRequestStepResult::Done; return; } } FBundleInfo& BundleInfo = PinnedThis->BundleInfoMap.FindChecked(Request->BundleName); BundleInfo.bMountedOnDemandTocs = true; if (EnumHasAnyFlags(Request->Flags, EInstallBundleRequestFlags::SkipMount)) { LOG_INSTALL_BUNDLE_MAN_OVERRIDE(Request->LogVerbosityOverride, Display, TEXT("Skipping Mounting Paks for Request %s"), *Request->BundleName.ToString()); PinnedThis->StatsEnd(Request->GetStatsKey(), EContentRequestState::Mounting); TRACE_END_REGION(*WriteToString<256>(TEXT("Mount "), FNameBuilder(Request->BundleName))); Request->StepResult = EContentRequestStepResult::Done; return; } LOG_INSTALL_BUNDLE_MAN_OVERRIDE(Request->LogVerbosityOverride, Display, TEXT("Mounting Paks for Request %s"), *BundleInfo.BundleNameString); StartMountPaksFunc(); })
```

<a id="sym-231569"></a>

## FDefaultInstallBundleManager::MountPaks::FOnDemandMountContext::~FOnDemandMountContext::__anon3325979f1802

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 1828 · function

```
FDefaultInstallBundleManager::MountPaks::FOnDemandMountContext::~FOnDemandMountContext::__anon3325979f1802
```

Лямбда AST · строки 1828–1872

```
1824 Захват лямбды — [Request = Request , StartMountPaksFunc = MoveTemp(StartMountPaksFunc) , Results = MoveTemp(Results) , WeakThis = MoveTemp(WeakThis)]
1829 Объявляет — TSharedPtr<FDefaultInstallBundleManager> PinnedThis = WeakThis.Pin();
1830 Если (!PinnedThis)
1832   Завершает вызов без значения
1835 Перебор — for (const UE::IoStore::FOnDemandMountResult& MountResult : Results)
1837   Если (!MountResult.Status.IsOk() && MountResult.Status.GetErrorCode() != EIoErrorCode::PendingEncryptionKey)
1839     Объявляет — FString StatusString = MountResult.Status.ToString();
1841     Вызывает LOG_INSTALL_BUNDLE_MAN(Error, TEXT("Error mounting on demand toc for '%s' : %s"), *Request->BundleName.ToString(), *StatusString)
1843     Объявляет — FString ErrorCode = GetIoErrorText(MountResult.Status.GetErrorCode());
1844     Вызывает ErrorCode.ReplaceCharInline(TEXT(' '), TEXT('_'), ESearchCase::CaseSensitive)
1846     Вызывает PinnedThis->StatsEnd(Request->GetStatsKey(), EContentRequestState::Mounting)
1847     Вызывает TRACE_END_REGION(*WriteToString<256>(TEXT("Mount "), FNameBuilder(Request->BundleName)))
1849     Записывает в Request->Result значение EInstallBundleResult::InstallError
1850     Записывает в Request->OptionalErrorCode значение MoveTemp(ErrorCode)
1851     Записывает в Request->OptionalErrorText значение FText::AsCultureInvariant(MountResult.Status.ToString())
1852     Записывает в Request->StepResult значение EContentRequestStepResult::Done
1853     Завершает вызов без значения
1857 Объявляет — FBundleInfo& BundleInfo = PinnedThis->BundleInfoMap.FindChecked(Request->BundleName);
1858 Записывает в BundleInfo.bMountedOnDemandTocs значение true
1860 Если (EnumHasAnyFlags(Request->Flags, EInstallBundleRequestFlags::SkipMount))
1862   Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(Request->LogVerbosityOverride, Display, TEXT("Skipping Mounting Paks for Request %s"), *Request->BundleName.ToString())
1864   Вызывает PinnedThis->StatsEnd(Request->GetStatsKey(), EContentRequestState::Mounting)
1865   Вызывает TRACE_END_REGION(*WriteToString<256>(TEXT("Mount "), FNameBuilder(Request->BundleName)))
1866   Записывает в Request->StepResult значение EContentRequestStepResult::Done
1867   Завершает вызов без значения
1870 Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(Request->LogVerbosityOverride, Display, TEXT("Mounting Paks for Request %s"), *BundleInfo.BundleNameString)
1871 Вызывает StartMountPaksFunc()
```

<a id="sym-231570"></a>

## FDefaultInstallBundleManager::MountPaks::__anon3325979f1902

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 1894 · function

```
FDefaultInstallBundleManager::MountPaks::__anon3325979f1902(UE::IoStore::FOnDemandMountResult OnDemandMountResult)
```

Лямбда AST · строки 1894–1896

```
1893 Захват лямбды — [OnDemandMountContext]
1895 Вызывает OnDemandMountContext->Results.Add(MoveTemp(OnDemandMountResult))
```

<a id="sym-231571"></a>

## FDefaultInstallBundleManager::MountPaksInList

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 1900 · function

```
bool FDefaultInstallBundleManager::MountPaksInList(TArrayView<TPair<FString,FPakMountOptions>> Paths,TValueOrError<void,UE::UnifiedError::FError> & OutResult,ELogVerbosity::Type LogVerbosityOverride,const int32 PakOrder)
```

AST · строки 1900–1945

```
1902 Записывает в OutResult значение MakeValue()
1904 Если (Paths.IsEmpty())
1906   Возвращает false
1909 Если (!FCoreDelegates::MountPaksEx.IsBound())
1911   Вызывает ensureMsgf(false, TEXT("Pak files have not been correctly initialized. Use -UsePaks on the cmdline if you are using the UnrealEditor.exe"))
1912   Возвращает false
1915 Объявляет — TArray<UE::FMountPaksExArgs> MountArgs;
1916 Вызывает MountArgs.Reserve(Paths.Num())
1918 Перебор — for (const TPair<FString, FPakMountOptions>& Pair : Paths)
1920   Вызывает MountArgs.Emplace(UE::FMountPaksExArgs { .PakFilePath = *Pair.Key, .Order = PakOrder, .MountOptions = Pair.Value })
1929 Объявляет — const bool bMountedPaks = FCoreDelegates::MountPaksEx.Execute(MountArgs);
1931 Перебор — for (UE::FMountPaksExArgs& Args : MountArgs)
1933   Если (Args.Result.HasError())
1935     Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(LogVerbosityOverride, Error, TEXT("Failed to mount pak %s, error: %s"), Args.PakFilePath, *Args.Result.GetError().GetErrorMessage().ToString())
1937     Если (!OutResult.HasError())
1939       Записывает в OutResult значение MakeError(Args.Result.StealError())
1944 Возвращает bMountedPaks
```

<a id="sym-231572"></a>

## FDefaultInstallBundleManager::UnmountPaks

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 1947 · function

```
void FDefaultInstallBundleManager::UnmountPaks(FContentReleaseRequestRef Request)
```

AST · строки 1947–1987

```
1949 Если (Request->bIsCanceled)
1951   Записывает в Request->StepResult значение EContentRequestStepResult::Done
1952   Завершает вызов без значения
1955 Объявляет — FBundleInfo& BundleInfo = BundleInfoMap.FindChecked(Request->BundleName);
1957 Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(Request->LogVerbosityOverride, Display, TEXT("Unmounting Paks for Release Request %s"), *BundleInfo.BundleNameString)
1959 Если (FCoreDelegates::OnUnmountPak.IsBound())
1961   Перебор — for (const TPair<FString, FPakMountOptions>& Pair : BundleInfo.ContentPaths.ContentPaths)
1963     Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(Request->LogVerbosityOverride, Display, TEXT("Unmounting pak file: %s \n"), *Pair.Key)
1964     Вызывает FCoreDelegates::OnUnmountPak.Execute(Pair.Key)
1968 Если (BundleInfo.bMountedOnDemandTocs)
1970   Записывает в BundleInfo.bMountedOnDemandTocs значение false
1971   Если (UE::IoStore::IOnDemandIoStore* IoStore = UE::IoStore::TryGetOnDemandIoStore())
1973     Если (FIoStatus Status = IoStore->Unmount(Request->BundleName.ToString()); !Status.IsOk())
1975       Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(Request->LogVerbosityOverride, Error, TEXT("Error unmounting ondemand toc for bundle '%s' : %s"), *BundleInfo.BundleNameString, *Status.ToString())
1982 Вызывает OnPaksUnmountedInternal(Request, BundleInfo)
1984 Вызывает SetBundleStatus(BundleInfo, EBundleState::NeedsMount)
1986 Записывает в Request->StepResult значение EContentRequestStepResult::Done
```

<a id="sym-231573"></a>

## FDefaultInstallBundleManager::AllowIoStoreOnDemandMount

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 1989 · function

```
bool FDefaultInstallBundleManager::AllowIoStoreOnDemandMount(FContentRequestRef Request,const FBundleInfo & BundleInfo)
```

AST · строки 1989–1997

```
1991 Если (EnumHasAnyFlags(Request->Flags, EInstallBundleRequestFlags::SkipOnDemandTocMount))
1993   Возвращает false
1996 Возвращает true
```

<a id="sym-231574"></a>

## FDefaultInstallBundleManager::GetPakMountList

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 1999 · function

```
TArray<TPair<FString,FPakMountOptions>> FDefaultInstallBundleManager::GetPakMountList(FContentRequestRef Request,const FBundleInfo & BundleInfo)
```

AST · строки 1999–2002

```
2001 Возвращает BundleInfo.ContentPaths.ContentPaths
```

<a id="sym-231575"></a>

## FDefaultInstallBundleManager::WaitForShaderCache

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 2004 · function

```
void FDefaultInstallBundleManager::WaitForShaderCache(FContentRequestRef Request)
```

AST · строки 2004–2039

```
2006 Если (EnumHasAnyFlags(Request->Flags, EInstallBundleRequestFlags::SkipMount))
2008   Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(Request->LogVerbosityOverride, Display, TEXT("Skipping Waiting for PSO cache for Request %s"), *Request->BundleName.ToString())
2009   Записывает в Request->StepResult значение EContentRequestStepResult::Done
2010   Завершает вызов без значения
2013 Вызывает StatsBegin(Request->GetStatsKey(), EContentRequestState::WaitingForShaderCache)
2014 Вызывает PersistentTimingStatsBegin(Request, InstallBundleUtil::PersistentStats::ETimingStatNames::PSOTime_Real)
2016 Объявляет — int32 NumPrecompilesRemaining = FShaderPipelineCache::NumPrecompilesRemaining();
2018 Объявляет — FBundleInfo& BundleInfo = BundleInfoMap.FindChecked(Request->BundleName);
2019 Если (GetMustWaitForPSOCache(BundleInfo) && NumPrecompilesRemaining > 0)
2021   Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(Request->LogVerbosityOverride, Display, TEXT("Waiting for PSO cache for %s"), *BundleInfo.BundleNameString)
2023   Записывает в Request->StepResult значение EContentRequestStepResult::Waiting
2026   Вызывает Request->KeepAwake.Emplace()
2027   Вызывает Request->ScreenSaveControl.Emplace()
2029 Иначе
2031   Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(Request->LogVerbosityOverride, Display, TEXT("No PSO cache to wait on for %s"), *BundleInfo.BundleNameString)
2033   Вызывает SetMustWaitForPSOCache(BundleInfo, 0)
2035   Вызывает StatsEnd(Request->GetStatsKey(), EContentRequestState::WaitingForShaderCache)
2036   Вызывает PersistentTimingStatsEnd(Request, InstallBundleUtil::PersistentStats::ETimingStatNames::PSOTime_Real)
2037   Записывает в Request->StepResult значение EContentRequestStepResult::Done
```

<a id="sym-231576"></a>

## FDefaultInstallBundleManager::FinishRequest

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 2041 · function

```
void FDefaultInstallBundleManager::FinishRequest(FContentRequestRef Request)
```

AST · строки 2041–2091

```
2043 Вызывает StatsBegin(Request->GetStatsKey(), EContentRequestState::Finishing)
2045 Если (Request->Result == EInstallBundleResult::OK || Request->Result == EInstallBundleResult::UserCancelledError)
2047   Вызывает LOG_INSTALL_BUNDLE_MAN(Display, TEXT("Finishing Request %s with Result %s"), *Request->BundleName.ToString(), LexToString(Request->Result))
2049 Иначе
2051   Вызывает LOG_INSTALL_BUNDLE_MAN(Warning, TEXT("Finishing Request %s with Result %s"), *Request->BundleName.ToString(), LexToString(Request->Result))
2054 Если (Request->Result != EInstallBundleResult::OK)
2056   Объявляет — FBundleInfo& BundleInfo = BundleInfoMap.FindChecked(Request->BundleName);
2058   Если (GetBundleStatus(BundleInfo) != EBundleState::Mounted)
2061     Перебор — for (const TPair<FName, TSharedRef<FInstallBundleCache>>& Pair : BundleCaches)
2063       Вызывает Pair.Value->Release(Request->BundleName)
2068 Объявляет — const bool bCallback = !Request->bIsCanceled || Request->bFinishWhenCanceled;
2069 Если (bCallback)
2071   Объявляет — const FBundleInfo& BundleInfo = BundleInfoMap.FindChecked(Request->BundleName);
2073   Объявляет — FInstallBundleRequestResultInfo ResultInfo;
2074   Записывает в ResultInfo.BundleName значение Request->BundleName
2075   Записывает в ResultInfo.Result значение Request->Result
2076   Записывает в ResultInfo.bIsStartup значение BundleInfo.bIsStartup
2077   Записывает в ResultInfo.bContentWasInstalled значение Request->bContentWasInstalled
2078   Записывает в ResultInfo.bContainsChunks значение BundleInfo.ContentPaths.bContainsChunks
2079   Записывает в ResultInfo.bContainsIoStoreOnDemand значение BundleInfo.bMountedOnDemandTocs
2080   Записывает в ResultInfo.OptionalErrorText значение Request->OptionalErrorText
2081   Записывает в ResultInfo.OptionalErrorCode значение Request->OptionalErrorCode
2083   Вызывает InstallBundleCompleteDelegate.Broadcast(MoveTemp(ResultInfo))
2086 Вызывает StatsEnd(Request->GetStatsKey(), EContentRequestState::Finishing)
2087 Вызывает PersistentTimingStatsEnd(Request, InstallBundleUtil::PersistentStats::ETimingStatNames::TotalTime_Real)
2088 Вызывает StopBundlePersistentStatTracking(Request)
2090 Записывает в Request->StepResult значение EContentRequestStepResult::Done
```

<a id="sym-231577"></a>

## FDefaultInstallBundleManager::FinishRequest

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 2093 · function

```
void FDefaultInstallBundleManager::FinishRequest(FContentReleaseRequestRef Request)
```

AST · строки 2093–2117

```
2095 Объявляет — const FBundleInfo& BundleInfo = BundleInfoMap.FindChecked(Request->BundleName);
2097 Если (Request->Result == EInstallBundleReleaseResult::OK || Request->Result == EInstallBundleReleaseResult::UserCancelledError)
2099   Вызывает LOG_INSTALL_BUNDLE_MAN(Display, TEXT("Finishing Release Request %s with Result %s"), *Request->BundleName.ToString(), LexToString(Request->Result))
2101 Иначе
2103   Вызывает LOG_INSTALL_BUNDLE_MAN(Warning, TEXT("Finishing Release Request %s with Result %s"), *Request->BundleName.ToString(), LexToString(Request->Result))
2106 Объявляет — const bool bCallback = !Request->bIsCanceled || Request->bFinishWhenCanceled;
2107 Если (bCallback)
2109   Объявляет — FInstallBundleReleaseRequestResultInfo ResultInfo;
2110   Записывает в ResultInfo.BundleName значение Request->BundleName
2111   Записывает в ResultInfo.Result значение Request->Result
2113   Вызывает ReleasedDelegate.Broadcast(ResultInfo)
2116 Записывает в Request->StepResult значение EContentRequestStepResult::Done
```

<a id="sym-231578"></a>

## FDefaultInstallBundleManager::TickUpdatePrereqs

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 2119 · function

```
void FDefaultInstallBundleManager::TickUpdatePrereqs()
```

AST · строки 2119–2140

```
2121 Перебор — for (FContentRequestRef& Request : ContentRequests[EContentRequestBatch::Requested])
2123   Если (!Request->Prereqs.IsValidIndex(Request->iPrereq))
2124     Переходит к следующей итерации — continue;
2126   Объявляет — EBundlePrereqs Prereq = Request->Prereqs[Request->iPrereq];
2127   Если (Request->StepResult != EContentRequestStepResult::Waiting)
2128     Переходит к следующей итерации — continue;
2131   Если (Prereq == EBundlePrereqs::HasNoPendingCancels)
2133     Вызывает CheckPrereqHasNoPendingCancels(Request)
2135   Иначе
2135     Если (Prereq == EBundlePrereqs::HasNoPendingReleaseRequests)
2137       Вызывает CheckPrereqHasNoPendingReleaseRequests(Request)
```

<a id="sym-231579"></a>

## FDefaultInstallBundleManager::TickReleasePrereqs

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 2142 · function

```
void FDefaultInstallBundleManager::TickReleasePrereqs()
```

AST · строки 2142–2163

```
2144 Перебор — for (FContentReleaseRequestRef& Request : ContentReleaseRequests[EContentReleaseRequestBatch::Requested])
2146   Если (!Request->Prereqs.IsValidIndex(Request->iPrereq))
2147     Переходит к следующей итерации — continue;
2149   Объявляет — EBundlePrereqs Prereq = Request->Prereqs[Request->iPrereq];
2150   Если (Request->StepResult != EContentRequestStepResult::Waiting)
2151     Переходит к следующей итерации — continue;
2154   Если (Prereq == EBundlePrereqs::HasNoPendingCancels)
2156     Вызывает CheckPrereqHasNoPendingCancels(Request)
2158   Иначе
2158     Если (Prereq == EBundlePrereqs::HasNoPendingUpdateRequests)
2160       Вызывает CheckPrereqHasNoPendingUpdateRequests(Request)
```

<a id="sym-231580"></a>

## FDefaultInstallBundleManager::TickContentRequests

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 2165 · function

```
void FDefaultInstallBundleManager::TickContentRequests()
```

AST · строки 2165–2422

```
2167 Вызывает CSV_SCOPED_TIMING_STAT(InstallBundleManager, InstallBundleManager_TickContentRequests)
2170 Если (InitState != EInstallBundleManagerInitState::Succeeded)
2172   Перебор — for (EContentRequestBatch iBatch : TEnumRange<EContentRequestBatch>())
2174     Вызывает check(ContentRequests[iBatch].Num() == 0)
2177   Завершает вызов без значения
2182 Объявляет — auto ContentRequestBatchSortPredicate = [this](const FContentRequestRef& A, const FContentRequestRef& B) { const FBundleInfo& BundleInfoA = BundleInfoMap.FindChecked(A->BundleName); const FBundleInfo& BundleInfoB = BundleInfoMap.FindChecked(B->BundleName); if (BundleInfoA.Priority == BundleInfoB.Priority) { bool bAValid = A->Steps.IsValidIndex(A->iStep); bool bBValid = B->Steps.IsValidIndex(B->iStep); if (bAValid && bBValid) { EContentRequestState StateA = A->Steps[A->iStep]; EContentRequestState StateB = B->Steps[B->iStep]; return StateA < StateB; } else { return !bAValid && bBValid; } } return BundleInfoA.Priority > BundleInfoB.Priority; };
2207 Вызывает TickUpdatePrereqs()
2209 Перебор — for (FContentRequestRef& Request : ContentRequests[EContentRequestBatch::Requested])
2211   Цикл с условием — while (Request->StepResult == EContentRequestStepResult::Done)
2213     Если (Request->iPrereq == INDEX_NONE)
2215       Вызывает StatsBegin(Request->GetStatsKey())
2216       Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(Request->LogVerbosityOverride, Display, TEXT("Starting Request %s"), *Request->BundleName.ToString())
2220     Вызывает check(Request->iPrereq < Request->Prereqs.Num() - 1)
2221     Операция — ++Request->iPrereq
2222     Объявляет — EBundlePrereqs Prereq = Request->Prereqs[Request->iPrereq];
2223     Выбор ветви — switch (Prereq)
2225       Ветка EBundlePrereqs::CacheHintRequested
2226         Вызывает CacheHintRequested(Request, true)
2227         Выходит из ближайшего цикла или switch — break;
2228       Ветка EBundlePrereqs::RequiresLatestClient
2229         Вызывает CheckPrereqLatestClient(Request)
2230         Выходит из ближайшего цикла или switch — break;
2231       Ветка EBundlePrereqs::HasNoPendingCancels
2232         Вызывает CheckPrereqHasNoPendingCancels(Request)
2233         Выходит из ближайшего цикла или switch — break;
2234       Ветка EBundlePrereqs::HasNoPendingReleaseRequests
2235         Вызывает CheckPrereqHasNoPendingReleaseRequests(Request)
2236         Выходит из ближайшего цикла или switch — break;
2237       Ветка EBundlePrereqs::DetermineSteps
2238         Вызывает DetermineSteps(Request)
2240         Записывает в Request->StepResult значение EContentRequestStepResult::Waiting
2241         Выходит из ближайшего цикла или switch — break;
2242       Ветка default
2243         Вызывает LOG_INSTALL_BUNDLE_MAN(Fatal, TEXT("Unknown or Invalid Bundle Prereq %s"), LexToString(Prereq))
2244         Выходит из ближайшего цикла или switch — break;
2250 Вызывает ContentRequests[EContentRequestBatch::Requested].Sort(ContentRequestBatchSortPredicate)
2251 Цикл с условием — while (ContentRequests[EContentRequestBatch::Requested].Num() > 0)
2253   Объявляет — FContentRequestRef& Request = ContentRequests[EContentRequestBatch::Requested].Last();
2254   Если (!Request->Prereqs.IsValidIndex(Request->iPrereq))
2255     Выходит из ближайшего цикла или switch — break;
2257   Объявляет — EBundlePrereqs Prereq = Request->Prereqs[Request->iPrereq];
2258   Если (Prereq != EBundlePrereqs::DetermineSteps)
2259     Выходит из ближайшего цикла или switch — break;
2261   Вызывает AddRequestToInitialBatch(Request)
2264   Объявляет — bool bSupportsBundleRequestStartedDelegate = false;
2265   Объявляет — TArray<TSharedPtr<IInstallBundleSource>> EnabledBundleSources = GetEnabledBundleSourcesForRequest(Request);
2266   Перебор — for (const TSharedPtr<IInstallBundleSource>& Source : EnabledBundleSources)
2268     Если (Source->SupportsBundleRequestEventDelegates())
2270       Записывает в bSupportsBundleRequestStartedDelegate значение true
2273   Если (!bSupportsBundleRequestStartedDelegate)
2275     Вызывает InstallBundleManagerAnalytics::FireEvent_BundleRequestStarted(AnalyticsProvider.Get(), Request->BundleName.ToString())
2278   Вызывает check(Request->StepResult == EContentRequestStepResult::Waiting)
2279   Записывает в Request->StepResult значение EContentRequestStepResult::Done
2280   Вызывает ContentRequests[EContentRequestBatch::Requested].RemoveAt(ContentRequests[EContentRequestBatch::Requested].Num() - 1)
2283 Перебор — for (FContentRequestRef& Request : ContentRequests[EContentRequestBatch::Cache])
2285   Цикл с условием — while (Request->StepResult == EContentRequestStepResult::Done)
2287     Вызывает check(Request->iStep < Request->Steps.Num() - 1)
2288     Операция — ++Request->iStep
2289     Если (Request->bIsCanceled || Request->Result != EInstallBundleResult::OK)
2291       Если (Request->iStep < Request->iOnCanceledStep[EContentRequestBatch::Cache])
2294         Записывает в Request->iStep значение Request->iOnCanceledStep[EContentRequestBatch::Cache]
2298     Объявляет — EContentRequestState State = Request->Steps[Request->iStep];
2299     Выбор ветви — switch (State)
2301       Ветка EContentRequestState::ReservingCache
2302         Вызывает ReserveCache(Request)
2303         Выходит из ближайшего цикла или switch — break;
2304       Ветка EContentRequestState::FinishingCache
2305         Записывает в Request->StepResult значение EContentRequestStepResult::Waiting
2306         Выходит из ближайшего цикла или switch — break;
2307       Ветка default
2308         Вызывает LOG_INSTALL_BUNDLE_MAN(Fatal, TEXT("Unknown Request State for cache %s"), LexToString(State))
2309         Выходит из ближайшего цикла или switch — break;
2315 Вызывает ContentRequests[EContentRequestBatch::Cache].Sort(ContentRequestBatchSortPredicate)
2316 Цикл с условием — while (ContentRequests[EContentRequestBatch::Cache].Num() > 0)
2318   Объявляет — FContentRequestRef& Request = ContentRequests[EContentRequestBatch::Cache].Last();
2320   Если (!Request->Steps.IsValidIndex(Request->iStep))
2321     Выходит из ближайшего цикла или switch — break;
2323   Объявляет — EContentRequestState State = Request->Steps[Request->iStep];
2324   Если (State != EContentRequestState::FinishingCache)
2325     Выходит из ближайшего цикла или switch — break;
2327   Записывает в Request->StepResult значение EContentRequestStepResult::Done
2329   Объявляет — FBundleInfo& BundleInfo = BundleInfoMap.FindChecked(Request->BundleName);
2330   Записывает в BundleInfo.bReleaseRequired значение true
2332   Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(Request->LogVerbosityOverride, Verbose, TEXT("Moving Request %s from batch %s to batch %s"), *Request->BundleName.ToString(), LexToString(EContentRequestBatch::Cache), LexToString(EContentRequestBatch::Install))
2333   Вызывает ContentRequests[EContentRequestBatch::Install].Add(MoveTemp(Request))
2334   Вызывает ContentRequests[EContentRequestBatch::Cache].RemoveAt(ContentRequests[EContentRequestBatch::Cache].Num() - 1)
2338 Объявляет — const double ContentInstallEndTime = MaxContentInstallTimePerTickMS <= 0 ? DBL_MAX : FPlatformTime::Seconds() + MaxContentInstallTimePerTickMS / 1000.0;
2340 Цикл — for (int i = 0; i < ContentRequests[EContentRequestBatch::Install].Num() && FPlatformTime::Seconds() < ContentInstallEndTime;)
2342   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_TickContentRequests_Install)
2344   Объявляет — bool bRequestComplete = false;
2345   Объявляет — FContentRequestRef& Request = ContentRequests[EContentRequestBatch::Install][i];
2346   Цикл с условием — while (!bRequestComplete && Request->StepResult == EContentRequestStepResult::Done)
2348     Вызывает check(Request->iStep < Request->Steps.Num() - 1)
2349     Операция — ++Request->iStep
2350     Если (Request->bIsCanceled || Request->Result != EInstallBundleResult::OK)
2352       Если (Request->iStep < Request->iOnCanceledStep[EContentRequestBatch::Install])
2355         Записывает в Request->iStep значение Request->iOnCanceledStep[EContentRequestBatch::Install]
2359     Объявляет — EContentRequestState State = Request->Steps[Request->iStep];
2360     Выбор ветви — switch (State)
2362       Ветка EContentRequestState::UpdatingBundleSources
2363         Вызывает UpdateBundleSources(Request)
2364         Выходит из ближайшего цикла или switch — break;
2365       Ветка EContentRequestState::Mounting
2366         Вызывает MountPaks(Request)
2367         Выходит из ближайшего цикла или switch — break;
2368       Ветка EContentRequestState::WaitingForShaderCache
2369         Вызывает WaitForShaderCache(Request)
2370         Выходит из ближайшего цикла или switch — break;
2371       Ветка EContentRequestState::Finishing
2372         Вызывает FinishRequest(Request)
2373         Выходит из ближайшего цикла или switch — break;
2374       Ветка EContentRequestState::CleaningUp
2375         Вызывает StatsEnd(Request->GetStatsKey())
2376         Вызывает LogStats(Request->GetStatsKey(), Request->LogVerbosityOverride)
2378         Вызывает CacheHintRequested(Request, false)
2380         Если (Request->bShouldSendAnalytics || Request->Result != EInstallBundleResult::OK)
2383           Объявляет — auto Data = BundleRequestCompleteInfoMap.Find(Request->BundleName);
2384           Если (Data)
2386             Вызывает InstallBundleManagerAnalytics::FireEvent_BundleRequestCompleteDetailed(AnalyticsProvider.Get(), Request->BundleName.ToString(), Request->bContentWasInstalled, LexToString(Request->Result), StatsMap->FindStatsChecked(Request->GetStatsKey()), *Data, ChunkDownloadInfoMap.Find(Request->BundleName))
2393             Вызывает BundleRequestCompleteInfoMap.Remove(Request->BundleName)
2394             Вызывает ChunkDownloadInfoMap.Remove(Request->BundleName)
2396           Иначе
2398             Вызывает InstallBundleManagerAnalytics::FireEvent_BundleRequestComplete(AnalyticsProvider.Get(), Request->BundleName.ToString(), Request->bContentWasInstalled, LexToString(Request->Result), StatsMap->FindStatsChecked(Request->GetStatsKey()))
2406         Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(Request->LogVerbosityOverride, Display, TEXT("Removing Request %s"), *Request->BundleName.ToString())
2407         Вызывает StatsMap->StatsReset(Request->GetStatsKey())
2408         Вызывает ContentRequests[EContentRequestBatch::Install].RemoveAtSwap(i)
2409         Записывает в bRequestComplete значение true
2410         Выходит из ближайшего цикла или switch — break;
2411       Ветка default
2412         Вызывает LOG_INSTALL_BUNDLE_MAN(Fatal, TEXT("Unknown Request State for install %s"), LexToString(State))
2413         Выходит из ближайшего цикла или switch — break;
2417   Если (!bRequestComplete)
2419     Операция — ++i
```

<a id="sym-231581"></a>

## FDefaultInstallBundleManager::TickContentRequests::__anon3325979f1a02

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 2183 · function

```
FDefaultInstallBundleManager::TickContentRequests::__anon3325979f1a02(const FContentRequestRef& A, const FContentRequestRef& B)
```

Лямбда AST · строки 2183–2205

```
2182 Захват лямбды — [this]
2184 Объявляет — const FBundleInfo& BundleInfoA = BundleInfoMap.FindChecked(A->BundleName);
2185 Объявляет — const FBundleInfo& BundleInfoB = BundleInfoMap.FindChecked(B->BundleName);
2187 Если (BundleInfoA.Priority == BundleInfoB.Priority)
2189   Объявляет — bool bAValid = A->Steps.IsValidIndex(A->iStep);
2190   Объявляет — bool bBValid = B->Steps.IsValidIndex(B->iStep);
2192   Если (bAValid && bBValid)
2194     Объявляет — EContentRequestState StateA = A->Steps[A->iStep];
2195     Объявляет — EContentRequestState StateB = B->Steps[B->iStep];
2196     Возвращает StateA < StateB
2198   Иначе
2200     Возвращает !bAValid && bBValid
2204 Возвращает BundleInfoA.Priority > BundleInfoB.Priority
```

<a id="sym-231582"></a>

## FDefaultInstallBundleManager::DetermineSteps

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 2424 · function

```
void FDefaultInstallBundleManager::DetermineSteps(FContentReleaseRequestRef Request)
```

AST · строки 2424–2449

```
2426 Вызывает check(Request->Steps.Num() == 0)
2427 Вызывает check(Request->iStep == INDEX_NONE)
2429 Объявляет — const FBundleInfo& BundleInfo = BundleInfoMap.FindChecked(Request->BundleName);
2430 Выбор ветви — switch (GetBundleStatus(BundleInfo))
2432   Ветка EBundleState::Mounted
2433     Вызывает Request->Steps.Add(EContentReleaseRequestState::Unmounting)
2434   Ветка EBundleState::NeedsMount
2435   Ветка EBundleState::NeedsUpdate
2436     Вызывает Request->Steps.Add(EContentReleaseRequestState::UpdatingBundleSources)
2437   Ветка EBundleState::NotInstalled
2438     Записывает в Request->iOnCanceledStep[EContentReleaseRequestBatch::Release] значение Request->Steps.Add(EContentReleaseRequestState::Finishing)
2439     Вызывает Request->Steps.Add(EContentReleaseRequestState::CleaningUp)
2440     Выходит из ближайшего цикла или switch — break;
2442   Ветка default
2443     Вызывает LOG_INSTALL_BUNDLE_MAN(Fatal, TEXT("Unknown Bundle Status %s"), LexToString(GetBundleStatus(BundleInfo)))
2444     Выходит из ближайшего цикла или switch — break;
2447 Вызывает check(Request->Steps.Num() > 0)
2448 Вызывает check(Request->Steps.Last() == EContentReleaseRequestState::CleaningUp)
```

<a id="sym-231583"></a>

## FDefaultInstallBundleManager::AddRequestToInitialBatch

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 2451 · function

```
void FDefaultInstallBundleManager::AddRequestToInitialBatch(FContentReleaseRequestRef Request)
```

AST · строки 2451–2460

```
2453 Объявляет — const FBundleInfo& BundleInfo = BundleInfoMap.FindChecked(Request->BundleName);
2456 Объявляет — EContentReleaseRequestBatch InitialBatch = EContentReleaseRequestBatch::Release;
2458 Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(Request->LogVerbosityOverride, Display, TEXT("Adding Release Request %s to batch %s"), *BundleInfo.BundleNameString, LexToString(EContentReleaseRequestBatch::Release))
2459 Вызывает ContentReleaseRequests[InitialBatch].Emplace(MoveTemp(Request))
```

<a id="sym-231584"></a>

## FDefaultInstallBundleManager::TickReleaseRequests

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 2462 · function

```
void FDefaultInstallBundleManager::TickReleaseRequests()
```

AST · строки 2462–2578

```
2464 Вызывает CSV_SCOPED_TIMING_STAT(InstallBundleManager, InstallBundleManager_TickReleaseRequests)
2467 Если (InitState != EInstallBundleManagerInitState::Succeeded)
2469   Перебор — for (EContentReleaseRequestBatch iBatch : TEnumRange<EContentReleaseRequestBatch>())
2471     Вызывает check(ContentReleaseRequests[iBatch].Num() == 0)
2474   Завершает вызов без значения
2477 Вызывает TickReleasePrereqs()
2479 Цикл — for (int i = 0; i < ContentReleaseRequests[EContentReleaseRequestBatch::Requested].Num();)
2481   Объявляет — bool bRequestComplete = false;
2482   Объявляет — const FContentReleaseRequestRef& Request = ContentReleaseRequests[EContentReleaseRequestBatch::Requested][i];
2483   Цикл с условием — while (!bRequestComplete && Request->StepResult == EContentRequestStepResult::Done)
2485     Если (Request->iPrereq == INDEX_NONE)
2487       Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(Request->LogVerbosityOverride, Display, TEXT("Starting Release Request %s"), *Request->BundleName.ToString())
2491     Вызывает check(Request->iPrereq < Request->Prereqs.Num() - 1)
2492     Операция — ++Request->iPrereq
2493     Объявляет — EBundlePrereqs Prereq = Request->Prereqs[Request->iPrereq];
2494     Выбор ветви — switch (Prereq)
2496       Ветка EBundlePrereqs::HasNoPendingCancels
2497         Вызывает CheckPrereqHasNoPendingCancels(Request)
2498         Выходит из ближайшего цикла или switch — break;
2499       Ветка EBundlePrereqs::HasNoPendingUpdateRequests
2500         Вызывает CheckPrereqHasNoPendingUpdateRequests(Request)
2501         Выходит из ближайшего цикла или switch — break;
2502       Ветка EBundlePrereqs::DetermineSteps
2503         Вызывает DetermineSteps(Request)
2504         Вызывает AddRequestToInitialBatch(Request)
2506         Вызывает InstallBundleManagerAnalytics::FireEvent_BundleReleaseRequestStarted(AnalyticsProvider.Get(), Request->BundleName.ToString(), EnumHasAnyFlags(Request->Flags, EInstallBundleReleaseRequestFlags::RemoveFilesIfPossible), EnumHasAnyFlags(Request->Flags, EInstallBundleReleaseRequestFlags::SkipReleaseUnmountOnly))
2511         Вызывает ContentReleaseRequests[EContentReleaseRequestBatch::Requested].RemoveAtSwap(i)
2512         Записывает в bRequestComplete значение true
2513         Выходит из ближайшего цикла или switch — break;
2514       Ветка default
2515         Вызывает LOG_INSTALL_BUNDLE_MAN(Fatal, TEXT("Unknown or Invalid Bundle Release Prereq %s"), LexToString(Prereq))
2516         Выходит из ближайшего цикла или switch — break;
2520   Если (!bRequestComplete)
2522     Операция — ++i
2526 Цикл — for (int i = 0; i < ContentReleaseRequests[EContentReleaseRequestBatch::Release].Num();)
2528   Объявляет — FContentReleaseRequestRef& Request = ContentReleaseRequests[EContentReleaseRequestBatch::Release][i];
2529   Объявляет — bool bRequestComplete = false;
2531   Цикл с условием — while (!bRequestComplete && Request->StepResult == EContentRequestStepResult::Done)
2533     Вызывает check(Request->iStep < Request->Steps.Num() - 1)
2534     Операция — ++Request->iStep
2535     Если (Request->bIsCanceled || Request->Result != EInstallBundleReleaseResult::OK)
2537       Если (Request->iStep < Request->iOnCanceledStep[EContentReleaseRequestBatch::Release])
2540         Записывает в Request->iStep значение Request->iOnCanceledStep[EContentReleaseRequestBatch::Release]
2544     Объявляет — EContentReleaseRequestState State = Request->Steps[Request->iStep];
2545     Выбор ветви — switch (State)
2547       Ветка EContentReleaseRequestState::Unmounting
2548         Вызывает UnmountPaks(Request)
2549         Выходит из ближайшего цикла или switch — break;
2550       Ветка EContentReleaseRequestState::UpdatingBundleSources
2551         Вызывает UpdateBundleSources(Request)
2552         Выходит из ближайшего цикла или switch — break;
2553       Ветка EContentReleaseRequestState::Finishing
2554         Вызывает FinishRequest(Request)
2555         Выходит из ближайшего цикла или switch — break;
2556       Ветка EContentReleaseRequestState::CleaningUp
2557         Вызывает InstallBundleManagerAnalytics::FireEvent_BundleReleaseRequestComplete(AnalyticsProvider.Get(), Request->BundleName.ToString(), EnumHasAnyFlags(Request->Flags, EInstallBundleReleaseRequestFlags::RemoveFilesIfPossible), EnumHasAnyFlags(Request->Flags, EInstallBundleReleaseRequestFlags::SkipReleaseUnmountOnly), LexToString(Request->Result))
2563         Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(Request->LogVerbosityOverride, Display, TEXT("Removing Release Request %s"), *Request->BundleName.ToString())
2564         Вызывает ContentReleaseRequests[EContentReleaseRequestBatch::Release].RemoveAtSwap(i)
2565         Записывает в bRequestComplete значение true
2566         Выходит из ближайшего цикла или switch — break;
2567       Ветка default
2568         Вызывает LOG_INSTALL_BUNDLE_MAN(Fatal, TEXT("Unknown Release Request State for Release %s"), LexToString(State))
2569         Выходит из ближайшего цикла или switch — break;
2573   Если (!bRequestComplete)
2575     Операция — ++i
```

<a id="sym-231585"></a>

## FDefaultInstallBundleManager::TickPruneBundleInfo

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 2580 · function

```
void FDefaultInstallBundleManager::TickPruneBundleInfo()
```

AST · строки 2580–2678

```
2585 Цикл — for (auto It = BundlesInfosToPrune.CreateIterator(); It; ++It)
2587   Объявляет — const FName BundleName = *It;
2588   Объявляет — const FBundleInfo& BundleInfo = BundleInfoMap.FindChecked(BundleName);
2590   Объявляет — const bool bIsRelevant = Algo::AnyOf(BundleInfo.ContributingSources, &FBundleSourceRelevance::bIsRelevant);
2591   Если (bIsRelevant)
2593     Вызывает ensureAlwaysMsgf(false, TEXT("TickPruneBundleInfo - Found relevant bundle in prune list %s"), *BundleInfo.BundleNameString)
2594     Вызывает It.RemoveCurrent()
2595     Переходит к следующей итерации — continue;
2598   Объявляет — bool bIsRequested = false;
2599   Перебор — for (EContentRequestBatch b : TEnumRange<EContentRequestBatch>())
2601     Перебор — for (const FContentRequestRef& QueuedRequest : ContentRequests[b])
2603       Если (QueuedRequest->BundleName == BundleName)
2605         Записывает в bIsRequested значение true
2606         Выходит из ближайшего цикла или switch — break;
2610     Если (bIsRequested)
2611       Выходит из ближайшего цикла или switch — break;
2614   Если (bIsRequested)
2615     Переходит к следующей итерации — continue;
2617   Перебор — for (EContentReleaseRequestBatch b : TEnumRange<EContentReleaseRequestBatch>())
2619     Перебор — for (const FContentReleaseRequestRef& QueuedRequest : ContentReleaseRequests[b])
2621       Если (QueuedRequest->BundleName == BundleName)
2623         Записывает в bIsRequested значение true
2624         Выходит из ближайшего цикла или switch — break;
2628     Если (bIsRequested)
2629       Выходит из ближайшего цикла или switch — break;
2632   Если (bIsRequested)
2633     Переходит к следующей итерации — continue;
2635   Перебор — for (const FGetContentStateRequestRef& Request : GetContentStateRequests)
2637     Если (Request->BundleNames.Contains(BundleName))
2639       Записывает в bIsRequested значение true
2640       Выходит из ближайшего цикла или switch — break;
2644   Если (bIsRequested)
2645     Переходит к следующей итерации — continue;
2647   Перебор — for (const FGetInstallStateRequestRef& Request : GetInstallStateRequests)
2649     Если (Request->BundleNames.Contains(BundleName))
2651       Записывает в bIsRequested значение true
2652       Выходит из ближайшего цикла или switch — break;
2656   Если (bIsRequested)
2657     Переходит к следующей итерации — continue;
2659   Перебор — for (const FBundleSourceRelevance& SourceRelevance : BundleInfo.ContributingSources)
2661     Вызывает BundleSources.FindChecked(SourceRelevance.SourceType)->OnBundleInfoPruned(BundleName)
2662     Если (FName* CacheName = BundleSourceCaches.Find(SourceRelevance.SourceType))
2664       Объявляет — const TSharedRef<FInstallBundleCache>& BundleCache = BundleCaches.FindChecked(*CacheName);
2665       Если (TOptional<FInstallBundleCacheBundleInfo> CacheInfo = BundleCache->GetBundleInfo(SourceRelevance.SourceType, BundleName))
2668         Вызывает check(CacheInfo->CurrentInstallSize == 0)
2671       Вызывает BundleCache->RemoveBundle(SourceRelevance.SourceType, BundleName)
2675   Вызывает BundleInfoMap.Remove(BundleName)
2676   Вызывает It.RemoveCurrent()
```

<a id="sym-231586"></a>

## FDefaultInstallBundleManager::TickReporting

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 2680 · function

```
bool FDefaultInstallBundleManager::TickReporting(float dt)
```

AST · строки 2680–2701

```
2683 Если (bPersistentStateDirty)
2685   Записывает в bPersistentStateDirty значение false
2688   Вызывает PersistentStateCache.SetReport(PersistentState)
2689   Вызывает ReportingDelegate.Broadcast(PersistentState)
2694   Если (!bHasEverUpdatedContent && PersistentState.TotalDownloadSize() > 1024)
2696     Вызывает CSV_METADATA(TEXT("BundleManager_HasDownloadedContent"), TEXT("1"))
2697     Записывает в bHasEverUpdatedContent значение true
2700 Возвращает true
```

<a id="sym-231587"></a>

## FDefaultInstallBundleManager::IterateContentRequests

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 2703 · function

```
void FDefaultInstallBundleManager::IterateContentRequests(TFunctionRef<bool (const FContentRequestRef & QueuedRequest)> OnFound)
```

AST · строки 2703–2724

```
2705 Объявляет — bool bContinue = true;
2706 Перебор — for (EContentRequestBatch iBatch : TEnumRange<EContentRequestBatch>())
2708   Перебор — for (FContentRequestRef& QueuedRequest : ContentRequests[iBatch])
2712     Объявляет — int32 iOnCanceledStep = QueuedRequest->iOnCanceledStep[EContentRequestBatch::Install];
2713     Если (iOnCanceledStep != INDEX_NONE && QueuedRequest->iStep >= iOnCanceledStep)
2714       Переходит к следующей итерации — continue;
2716     Записывает в bContinue значение OnFound(QueuedRequest)
2717     Если (!bContinue)
2718       Выходит из ближайшего цикла или switch — break;
2721   Если (!bContinue)
2722     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-231588"></a>

## FDefaultInstallBundleManager::IterateReleaseRequests

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 2726 · function

```
void FDefaultInstallBundleManager::IterateReleaseRequests(TFunctionRef<bool (const FContentReleaseRequestRef & QueuedRequest)> OnFound)
```

AST · строки 2726–2747

```
2728 Объявляет — bool bContinue = true;
2729 Перебор — for (EContentReleaseRequestBatch b : TEnumRange<EContentReleaseRequestBatch>())
2731   Перебор — for (FContentReleaseRequestRef& QueuedRequest : ContentReleaseRequests[b])
2735     Объявляет — int32 iOnCanceledStep = QueuedRequest->iOnCanceledStep[EContentReleaseRequestBatch::Release];
2736     Если (iOnCanceledStep != INDEX_NONE && QueuedRequest->iStep >= iOnCanceledStep)
2737       Переходит к следующей итерации — continue;
2739     Записывает в bContinue значение OnFound(QueuedRequest)
2740     Если (!bContinue)
2741       Выходит из ближайшего цикла или switch — break;
2744   Если (!bContinue)
2745     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-231589"></a>

## FDefaultInstallBundleManager::IterateContentRequestsForBundle

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 2749 · function

```
void FDefaultInstallBundleManager::IterateContentRequestsForBundle(FName BundleName,TFunctionRef<bool (const FContentRequestRef & QueuedRequest)> OnFound)
```

AST · строки 2749–2773

```
2751 Объявляет — bool bContinue = true;
2752 Перебор — for (EContentRequestBatch iBatch : TEnumRange<EContentRequestBatch>())
2754   Перебор — for (FContentRequestRef& QueuedRequest : ContentRequests[iBatch])
2756     Если (QueuedRequest->BundleName != BundleName)
2757       Переходит к следующей итерации — continue;
2761     Объявляет — int32 iOnCanceledStep = QueuedRequest->iOnCanceledStep[EContentRequestBatch::Install];
2762     Если (iOnCanceledStep != INDEX_NONE && QueuedRequest->iStep >= iOnCanceledStep)
2763       Переходит к следующей итерации — continue;
2765     Записывает в bContinue значение OnFound(QueuedRequest)
2766     Если (!bContinue)
2767       Выходит из ближайшего цикла или switch — break;
2770   Если (!bContinue)
2771     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-231590"></a>

## FDefaultInstallBundleManager::IterateReleaseRequestsForBundle

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 2775 · function

```
void FDefaultInstallBundleManager::IterateReleaseRequestsForBundle(FName BundleName,TFunctionRef<bool (const FContentReleaseRequestRef & QueuedRequest)> OnFound)
```

AST · строки 2775–2799

```
2777 Объявляет — bool bContinue = true;
2778 Перебор — for (EContentReleaseRequestBatch b : TEnumRange<EContentReleaseRequestBatch>())
2780   Перебор — for (FContentReleaseRequestRef& QueuedRequest : ContentReleaseRequests[b])
2782     Если (QueuedRequest->BundleName != BundleName)
2783       Переходит к следующей итерации — continue;
2787     Объявляет — int32 iOnCanceledStep = QueuedRequest->iOnCanceledStep[EContentReleaseRequestBatch::Release];
2788     Если (iOnCanceledStep != INDEX_NONE && QueuedRequest->iStep >= iOnCanceledStep)
2789       Переходит к следующей итерации — continue;
2791     Записывает в bContinue значение OnFound(QueuedRequest)
2792     Если (!bContinue)
2793       Выходит из ближайшего цикла или switch — break;
2796   Если (!bContinue)
2797     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-231591"></a>

## FDefaultInstallBundleManager::TickReserveCache

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 2801 · function

```
void FDefaultInstallBundleManager::TickReserveCache()
```

AST · строки 2801–2817

```
2803 Вызывает CSV_SCOPED_TIMING_STAT(InstallBundleManager, InstallBundleManager_TickReserveCache)
2805 Перебор — for (const FContentRequestRef& Request : ContentRequests[EContentRequestBatch::Cache])
2807   Если (Request->Steps.IsValidIndex(Request->iStep) && Request->Steps[Request->iStep] == EContentRequestState::ReservingCache)
2810     Если (Request->LastCacheReserveResult == EInstallBundleCacheReserveResult::Fail_PendingEvict)
2813       Вызывает TryReserveCache(Request)
```

<a id="sym-231592"></a>

## FDefaultInstallBundleManager::TickCacheFlush

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 2819 · function

```
void FDefaultInstallBundleManager::TickCacheFlush()
```

AST · строки 2819–2946

```
2821 Цикл — for (auto It = CacheFlushRequests.CreateIterator(); It; ++It)
2823   Объявляет — FCacheFlushRequestRef Request = *It;
2826   Объявляет — const TSharedRef<FInstallBundleCache>* pBundleCache = nullptr;
2827   Если (Request->SourceOrCache.HasSubtype<FName>())
2829     Записывает в pBundleCache значение BundleCaches.Find(Request->SourceOrCache.GetSubtype<FName>())
2830     Если (pBundleCache == nullptr)
2833       Вызывает Request->Callback.ExecuteIfBound()
2834       Вызывает It.RemoveCurrent()
2835       Переходит к следующей итерации — continue;
2838   Иначе
2838     Если (Request->SourceOrCache.HasSubtype<FInstallBundleSourceType>())
2840       Если (FName* CacheName = BundleSourceCaches.Find(Request->SourceOrCache.GetSubtype<FInstallBundleSourceType>()))
2842         Записывает в pBundleCache значение BundleCaches.Find(*CacheName)
2845       Если (pBundleCache == nullptr)
2848         Вызывает Request->Callback.ExecuteIfBound()
2849         Вызывает It.RemoveCurrent()
2850         Переходит к следующей итерации — continue;
2853     Иначе
2856       Вызывает check(pBundleCache == nullptr)
2860   Объявляет — bool bIsAnyPotentialEvictionPendingRelease = false;
2861   Объявляет — TMap<FName, TArray<FInstallBundleSourceType>> BundlesToEvictFromSourcesMap;
2862   Если (pBundleCache)
2864     Объявляет — const TSharedRef<FInstallBundleCache>& BundleCache = *pBundleCache;
2869     Вызывает IterateReleaseRequests([this, &BundleCache, &bIsAnyPotentialEvictionPendingRelease](const FContentReleaseRequestRef& QueuedRequest) { if (BundleCache->Contains(QueuedRequest->BundleName)) { bIsAnyPotentialEvictionPendingRelease = true; return false; } return true; })
2879     Если (!bIsAnyPotentialEvictionPendingRelease)
2881       Объявляет — FInstallBundleCacheFlushResult FlushResult;
2882       Если (Request->SourceOrCache.HasSubtype<FInstallBundleSourceType>())
2884         Записывает в FlushResult значение BundleCache->Flush(&Request->SourceOrCache.GetSubtype<FInstallBundleSourceType>())
2886       Иначе
2888         Записывает в FlushResult значение BundleCache->Flush()
2891       Записывает в BundlesToEvictFromSourcesMap значение MoveTemp(FlushResult.BundlesToEvict)
2894   Иначе
2896     Перебор — for (const TPair<FName, TSharedRef<FInstallBundleCache>>& Pair : BundleCaches)
2898       Объявляет — const TSharedRef<FInstallBundleCache>& BundleCache = Pair.Value;
2903       Вызывает IterateReleaseRequests([this, &BundleCache, &bIsAnyPotentialEvictionPendingRelease](const FContentReleaseRequestRef& QueuedRequest) { if (BundleCache->Contains(QueuedRequest->BundleName)) { bIsAnyPotentialEvictionPendingRelease = true; return false; } return true; })
2913       Если (bIsAnyPotentialEvictionPendingRelease)
2915         Выходит из ближайшего цикла или switch — break;
2918       Объявляет — FInstallBundleCacheFlushResult FlushResult = BundleCache->Flush();
2919       Перебор — for (TPair<FName, TArray<FInstallBundleSourceType>>& ResultPair : FlushResult.BundlesToEvict)
2922         Объявляет — TArray<FInstallBundleSourceType>& EvictFromSources = BundlesToEvictFromSourcesMap.FindOrAdd(ResultPair.Key);
2923         Вызывает EvictFromSources.Append(MoveTemp(ResultPair.Value))
2928   Если (bIsAnyPotentialEvictionPendingRelease)
2930     Переходит к следующей итерации — continue;
2934   Если (BundlesToEvictFromSourcesMap.Num() == 0)
2936     Вызывает Request->Callback.ExecuteIfBound()
2937     Вызывает It.RemoveCurrent()
2938     Переходит к следующей итерации — continue;
2942   Записывает в Request->BundlesToEvictFromSourcesMap значение MoveTemp(BundlesToEvictFromSourcesMap)
2943   Вызывает RequestEviction(MoveTemp(Request))
2944   Вызывает It.RemoveCurrent()
```

<a id="sym-231593"></a>

## FDefaultInstallBundleManager::TickCacheFlush::__anon3325979f1b02

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 2870 · function

```
FDefaultInstallBundleManager::TickCacheFlush::__anon3325979f1b02(const FContentReleaseRequestRef& QueuedRequest)
```

Лямбда AST · строки 2870–2877

```
2869 Захват лямбды — [this, &BundleCache, &bIsAnyPotentialEvictionPendingRelease]
2871 Если (BundleCache->Contains(QueuedRequest->BundleName))
2873   Записывает в bIsAnyPotentialEvictionPendingRelease значение true
2874   Возвращает false
2876 Возвращает true
```

<a id="sym-231594"></a>

## FDefaultInstallBundleManager::TickCacheFlush::__anon3325979f1c02

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 2904 · function

```
FDefaultInstallBundleManager::TickCacheFlush::__anon3325979f1c02(const FContentReleaseRequestRef& QueuedRequest)
```

Лямбда AST · строки 2904–2911

```
2903 Захват лямбды — [this, &BundleCache, &bIsAnyPotentialEvictionPendingRelease]
2905 Если (BundleCache->Contains(QueuedRequest->BundleName))
2907   Записывает в bIsAnyPotentialEvictionPendingRelease значение true
2908   Возвращает false
2910 Возвращает true
```

<a id="sym-231595"></a>

## FDefaultInstallBundleManager::TickWaitForShaderCache

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 2948 · function

```
void FDefaultInstallBundleManager::TickWaitForShaderCache()
```

AST · строки 2948–2988

```
2950 Вызывает CSV_SCOPED_TIMING_STAT(InstallBundleManager, InstallBundleManager_TickWaitForShaderCache)
2952 Перебор — for (const FContentRequestRef& Request : ContentRequests[EContentRequestBatch::Install])
2954   Если (Request->Steps.IsValidIndex(Request->iStep) && Request->Steps[Request->iStep] == EContentRequestState::WaitingForShaderCache && Request->StepResult == EContentRequestStepResult::Waiting)
2958     Объявляет — FBundleInfo& BundleInfo = BundleInfoMap.FindChecked(Request->BundleName);
2960     Объявляет — uint32 NumPrecompilesRemaining = FShaderPipelineCache::NumPrecompilesRemaining();
2962     Если (Request->bIsCanceled)
2964       Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(Request->LogVerbosityOverride, Display, TEXT("Canceled Waiting for PSO cache for %s"), *BundleInfo.BundleNameString)
2965       Вызывает StatsEnd(Request->GetStatsKey(), EContentRequestState::WaitingForShaderCache)
2966       Вызывает PersistentTimingStatsEnd(Request, InstallBundleUtil::PersistentStats::ETimingStatNames::PSOTime_Real)
2967       Записывает в Request->StepResult значение EContentRequestStepResult::Done
2969     Иначе
2969       Если (GetMustWaitForPSOCache(BundleInfo) && NumPrecompilesRemaining > 0)
2971         Если (GetInitialShaderPrecompiles(BundleInfo) < NumPrecompilesRemaining)
2973           Вызывает SetMustWaitForPSOCache(BundleInfo, NumPrecompilesRemaining)
2976       Иначе
2978         Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(Request->LogVerbosityOverride, Display, TEXT("Done Waiting for PSO cache for %s"), *BundleInfo.BundleNameString)
2980         Вызывает SetMustWaitForPSOCache(BundleInfo, 0)
2982         Вызывает StatsEnd(Request->GetStatsKey(), EContentRequestState::WaitingForShaderCache)
2983         Вызывает PersistentTimingStatsEnd(Request, InstallBundleUtil::PersistentStats::ETimingStatNames::PSOTime_Real)
2984         Записывает в Request->StepResult значение EContentRequestStepResult::Done
```

<a id="sym-231596"></a>

## FDefaultInstallBundleManager::TickPauseStatus

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 2990 · function

```
void FDefaultInstallBundleManager::TickPauseStatus(bool bForceCallback)
```

AST · строки 2990–3013

```
2992 Вызывает CSV_SCOPED_TIMING_STAT(InstallBundleManager, InstallBundleManager_TickPauseStatus)
2994 Перебор — for (const FContentRequestRef& Request : ContentRequests[EContentRequestBatch::Install])
2996   Объявляет — EInstallBundlePauseFlags PauseFlags = EInstallBundlePauseFlags::None;
2997   Перебор — for (const TPair<FInstallBundleSourceType, EInstallBundlePauseFlags>& Pair : Request->SourcePauseFlags)
2999     Обновляет PauseFlags операцией |= с Pair.Value
3002   Если (bForceCallback || Request->bForcePauseCallback || PauseFlags != Request->LastSentPauseFlags)
3004     Объявляет — FInstallBundlePauseInfo PauseInfo;
3005     Записывает в PauseInfo.BundleName значение Request->BundleName
3006     Записывает в PauseInfo.PauseFlags значение PauseFlags
3007     Вызывает PausedBundleDelegate.Broadcast(MoveTemp(PauseInfo))
3010   Записывает в Request->LastSentPauseFlags значение PauseFlags
3011   Записывает в Request->bForcePauseCallback значение false
```

<a id="sym-231597"></a>

## FDefaultInstallBundleManager::GetBundleDependencies

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 3015 · function

```
TSet<FName> FDefaultInstallBundleManager::GetBundleDependencies(FName InBundleName,bool * bSkippedUnknownBundles) const
```

AST · строки 3015–3051

```
3017 Объявляет — TSet<FName> BundlesToLoad;
3019 Если (bSkippedUnknownBundles)
3021   Записывает в *bSkippedUnknownBundles значение false
3023   Объявляет — TSet<FName> SkippedUnknownBundles;
3024   Перебор — for (const TPair<FInstallBundleSourceType, TSharedPtr<IInstallBundleSource>>& Pair : BundleSources)
3026     Объявляет — TSet<FName> SkippedUnknownBundlesForSource;
3027     Вызывает BundlesToLoad.Append(Pair.Value->GetBundleDependencies(InBundleName, &SkippedUnknownBundlesForSource))
3028     Вызывает SkippedUnknownBundles.Append(SkippedUnknownBundlesForSource)
3033   Перебор — for (const FName& SkippedBundle : SkippedUnknownBundles)
3035     Если (!BundlesToLoad.Contains(SkippedBundle))
3037       Вызывает LOG_INSTALL_BUNDLE_MAN(Verbose, TEXT("Unknown Bundle dependency %s, skipping"), *SkippedBundle.ToString())
3038       Записывает в *bSkippedUnknownBundles значение true
3042 Иначе
3044   Перебор — for (const TPair<FInstallBundleSourceType, TSharedPtr<IInstallBundleSource>>& Pair : BundleSources)
3046     Вызывает BundlesToLoad.Append(Pair.Value->GetBundleDependencies(InBundleName))
3050 Возвращает BundlesToLoad
```

<a id="sym-231598"></a>

## FDefaultInstallBundleManager::GetBundleDependencies

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 3053 · function

```
TSet<FName> FDefaultInstallBundleManager::GetBundleDependencies(TArrayView<const FName> InBundleNames,bool * bSkippedUnknownBundles) const
```

AST · строки 3053–3072

```
3055 Если (bSkippedUnknownBundles)
3057   Записывает в *bSkippedUnknownBundles значение false
3060 Объявляет — TSet<FName> BundlesToLoad;
3061 Перебор — for (const FName& InBundleName : InBundleNames)
3063   Объявляет — bool bSkippedUnknownBundlesForBundle = false;
3064   Вызывает BundlesToLoad.Append(GetBundleDependencies(InBundleName, &bSkippedUnknownBundlesForBundle))
3065   Если (bSkippedUnknownBundles && bSkippedUnknownBundlesForBundle)
3067     Записывает в *bSkippedUnknownBundles значение true
3071 Возвращает BundlesToLoad
```

<a id="sym-231599"></a>

## FDefaultInstallBundleManager::GatherBundlesForRequest

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 3074 · function

```
TSet<FName> FDefaultInstallBundleManager::GatherBundlesForRequest(TArrayView<const FName> InBundleNames,EInstallBundleRequestInfoFlags & OutFlags)
```

AST · строки 3074–3083

```
3076 Объявляет — bool bSkippedUnknownBundles = false;
3077 Объявляет — TSet<FName> BundlesToLoad = GetBundleDependencies(InBundleNames, &bSkippedUnknownBundles);
3078 Если (bSkippedUnknownBundles)
3080   Обновляет OutFlags операцией |= с EInstallBundleRequestInfoFlags::SkippedUnknownBundles
3082 Возвращает BundlesToLoad
```

<a id="sym-231600"></a>

## FDefaultInstallBundleManager::GatherBundlesForRequest

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 3085 · function

```
TSet<FName> FDefaultInstallBundleManager::GatherBundlesForRequest(TArrayView<const FName> InBundleNames)
```

Возвращает результат GetBundleDependencies с аргументами InBundleNames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3085–3088

```
3087 Возвращает GetBundleDependencies(InBundleNames)
```

<a id="sym-231601"></a>

## FDefaultInstallBundleManager::GetBundleSourceFallback

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 3090 · function

```
FInstallBundleSourceType FDefaultInstallBundleManager::GetBundleSourceFallback(FInstallBundleSourceType Type) const
```

AST · строки 3090–3099

```
3092 Объявляет — const FInstallBundleSourceType* Fallback = BundleSourceFallbacks.Find(Type);
3093 Если (Fallback)
3095   Возвращает *Fallback
3098 Возвращает Type
```

<a id="sym-231602"></a>

## FDefaultInstallBundleManager::OnUpdateBundleInfoFromSource

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 3101 · function

```
EInstallBundleSourceUpdateBundleInfoResult FDefaultInstallBundleManager::OnUpdateBundleInfoFromSource(TSharedRef<IInstallBundleSource> Source,FInstallBundleSourceUpdateBundleInfoResult UpdateInfo)
```

AST · строки 3101–3279

```
3103 Если (InitState != EInstallBundleManagerInitState::Succeeded)
3105   Возвращает EInstallBundleSourceUpdateBundleInfoResult::NotInitailized
3108 Объявляет — FInstallBundleSourceType SourceType = Source->GetSourceType();
3110 Объявляет — TSet<FName> ExistingBundles;
3111 Вызывает ExistingBundles.Reserve(UpdateInfo.SourceBundleInfoMap.Num())
3112 Перебор — for (const TPair<FName, FInstallBundleSourceUpdateBundleInfo>& UpdateInfoPair : UpdateInfo.SourceBundleInfoMap)
3114   Объявляет — const FInstallBundleSourceUpdateBundleInfo& SourceBundleInfo = UpdateInfoPair.Value;
3116   Если (FBundleInfo* BundleInfo = BundleInfoMap.Find(UpdateInfoPair.Key))
3118     Если (GetBundleStatus(*BundleInfo) == EBundleState::Mounted)
3120       Возвращает EInstallBundleSourceUpdateBundleInfoResult::AlreadyMounted
3122     Иначе
3124       Вызывает ExistingBundles.Add(UpdateInfoPair.Key)
3128       Объявляет — TOptional<FInstallBundleCacheBundleInfo> CacheInfo;
3129       Если (FName* CacheName = BundleSourceCaches.Find(SourceType))
3131         Объявляет — const TSharedRef<FInstallBundleCache>& BundleCache = BundleCaches.FindChecked(*CacheName);
3132         Записывает в CacheInfo значение BundleCache->GetBundleInfo(SourceType, UpdateInfoPair.Key)
3135       Если (CacheInfo.IsSet() != SourceBundleInfo.bIsCached)
3137         Возвращает EInstallBundleSourceUpdateBundleInfoResult::IllegalCacheStatus
3144 Если (ExistingBundles.Num() > 0)
3146   Объявляет — bool bAlreadyRequested = false;
3148   Вызывает IterateContentRequests([&ExistingBundles, &bAlreadyRequested](const FContentRequestRef& QueuedRequest) { if (ExistingBundles.Contains(QueuedRequest->BundleName)) { bAlreadyRequested = true; return false; } return true; })
3157   Если (bAlreadyRequested)
3159     Возвращает EInstallBundleSourceUpdateBundleInfoResult::AlreadyRequested
3162   Вызывает IterateReleaseRequests([&ExistingBundles, &bAlreadyRequested](const FContentReleaseRequestRef& QueuedRequest) { if (ExistingBundles.Contains(QueuedRequest->BundleName)) { bAlreadyRequested = true; return false; } return true; })
3171   Если (bAlreadyRequested)
3173     Возвращает EInstallBundleSourceUpdateBundleInfoResult::AlreadyRequested
3177 Перебор — for (TPair<FName, FInstallBundleSourceUpdateBundleInfo>& UpdateInfoPair : UpdateInfo.SourceBundleInfoMap)
3179   Объявляет — FInstallBundleSourceUpdateBundleInfo& SourceBundleInfo = UpdateInfoPair.Value;
3181   Объявляет — FBundleInfo& BundleInfo = BundleInfoMap.FindOrAdd(UpdateInfoPair.Key);
3183   Объявляет — bool bIsNewBundle = false;
3184   Если (BundleInfo.BundleNameString.IsEmpty())
3186     Записывает в BundleInfo.BundleNameString значение MoveTemp(SourceBundleInfo.BundleNameString)
3187     Записывает в bIsNewBundle значение true
3190   Если (FName* CacheName = BundleSourceCaches.Find(SourceType))
3192     Объявляет — const TSharedRef<FInstallBundleCache>& BundleCache = BundleCaches.FindChecked(*CacheName);
3194     Если (SourceBundleInfo.bIsCached)
3197       Объявляет — TOptional<FInstallBundleCacheBundleInfo> CacheBundleInfo = BundleCache->GetBundleInfo(SourceType, UpdateInfoPair.Key);
3198       Если (!CacheBundleInfo)
3200         Вызывает CacheBundleInfo.Emplace()
3203       Записывает в CacheBundleInfo->BundleName значение UpdateInfoPair.Key
3204       Записывает в CacheBundleInfo->FullInstallSize значение SourceBundleInfo.FullInstallSize
3205       Записывает в CacheBundleInfo->InstallOverheadSize значение SourceBundleInfo.InstallOverheadSize
3206       Записывает в CacheBundleInfo->TimeStamp значение SourceBundleInfo.LastAccessTime
3207       Записывает в CacheBundleInfo->AgeScalar значение Source->GetSourceCacheAgeScalar()
3208       Вызывает BundleCache->AddOrUpdateBundle(SourceType, *CacheBundleInfo)
3210     Иначе
3213       Вызывает BundleCache->RemoveBundle(SourceType, UpdateInfoPair.Key)
3219   Если (SourceBundleInfo.bContainsIoStoreOnDemandToc)
3221     Записывает в BundleInfo.bContainsIoStoreOnDemandTocs значение true
3224   Если (SourceBundleInfo.Priority < BundleInfo.Priority)
3226     Записывает в BundleInfo.Priority значение SourceBundleInfo.Priority
3229   Если (SourceBundleInfo.BundleContentState != EInstallBundleInstallState::UpToDate)
3231     Вызывает BundleInfo.Prereqs.AddUnique(EBundlePrereqs::RequiresLatestClient)
3234   Если (bIsNewBundle)
3236     Если (SourceBundleInfo.BundleContentState == EInstallBundleInstallState::UpToDate)
3238       Вызывает SetBundleStatus(BundleInfo, EBundleState::NeedsMount)
3240     Иначе
3240       Если (SourceBundleInfo.BundleContentState == EInstallBundleInstallState::NeedsUpdate)
3242         Вызывает SetBundleStatus(BundleInfo, EBundleState::NeedsUpdate)
3245   Иначе
3245     Если (SourceBundleInfo.BundleContentState != EInstallBundleInstallState::UpToDate)
3247       Объявляет — EBundleState BundleStatus = GetBundleStatus(BundleInfo);
3249       Если (SourceBundleInfo.BundleContentState == EInstallBundleInstallState::NotInstalled)
3251         Если (BundleStatus != EBundleState::NotInstalled)
3253           Вызывает SetBundleStatus(BundleInfo, EBundleState::NotInstalled)
3256       Иначе
3256         Если (SourceBundleInfo.BundleContentState == EInstallBundleInstallState::NeedsUpdate)
3258           Если (BundleStatus == EBundleState::NeedsMount)
3260             Вызывает SetBundleStatus(BundleInfo, EBundleState::NeedsUpdate)
3265   Если (FBundleSourceRelevance* SourceRelevance = Algo::FindBy(BundleInfo.ContributingSources, SourceType, &FBundleSourceRelevance::SourceType))
3267     Записывает в SourceRelevance->bIsRelevant значение true
3269   Иначе
3271     Вызывает BundleInfo.ContributingSources.Add(FBundleSourceRelevance{ SourceType, true })
3275   Вызывает BundlesInfosToPrune.Remove(UpdateInfoPair.Key)
3278 Возвращает EInstallBundleSourceUpdateBundleInfoResult::OK
```

<a id="sym-231603"></a>

## FDefaultInstallBundleManager::OnUpdateBundleInfoFromSource::__anon3325979f1d02

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 3149 · function

```
FDefaultInstallBundleManager::OnUpdateBundleInfoFromSource::__anon3325979f1d02(const FContentRequestRef& QueuedRequest)
```

Лямбда AST · строки 3149–3156

```
3148 Захват лямбды — [&ExistingBundles, &bAlreadyRequested]
3150 Если (ExistingBundles.Contains(QueuedRequest->BundleName))
3152   Записывает в bAlreadyRequested значение true
3153   Возвращает false
3155 Возвращает true
```

<a id="sym-231604"></a>

## FDefaultInstallBundleManager::OnUpdateBundleInfoFromSource::__anon3325979f1e02

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 3163 · function

```
FDefaultInstallBundleManager::OnUpdateBundleInfoFromSource::__anon3325979f1e02(const FContentReleaseRequestRef& QueuedRequest)
```

Лямбда AST · строки 3163–3170

```
3162 Захват лямбды — [&ExistingBundles, &bAlreadyRequested]
3164 Если (ExistingBundles.Contains(QueuedRequest->BundleName))
3166   Записывает в bAlreadyRequested значение true
3167   Возвращает false
3169 Возвращает true
```

<a id="sym-231605"></a>

## FDefaultInstallBundleManager::OnBundleLostRelevanceForSource

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 3281 · function

```
void FDefaultInstallBundleManager::OnBundleLostRelevanceForSource(TSharedRef<IInstallBundleSource> Source,TSet<FName> BundleNames)
```

AST · строки 3281–3310

```
3283 Объявляет — FInstallBundleSourceType SourceType = Source->GetSourceType();
3285 Перебор — for (FName BundleName : BundleNames)
3287   Объявляет — FBundleInfo* BundleInfo = BundleInfoMap.Find(BundleName);
3288   Если (BundleInfo == nullptr)
3290     Вызывает ensureAlwaysMsgf(false, TEXT("OnBundleLostRelevanceForSource - Could not find bundle for %s"), *BundleName.ToString())
3291     Переходит к следующей итерации — continue;
3294   Объявляет — FBundleSourceRelevance* SourceRelevance = Algo::FindBy(BundleInfo->ContributingSources, SourceType, &FBundleSourceRelevance::SourceType);
3295   Если (SourceRelevance == nullptr)
3297     Вызывает ensureAlwaysMsgf(false, TEXT("OnBundleLostRelevanceForSource - %s Is not a valid bundle source for bundle %s"), LexToString(SourceType), *BundleInfo->BundleNameString)
3298     Переходит к следующей итерации — continue;
3301   Записывает в SourceRelevance->bIsRelevant значение false
3304   Объявляет — const bool bIsRelevant = Algo::AnyOf(BundleInfo->ContributingSources, &FBundleSourceRelevance::bIsRelevant);
3305   Если (!bIsRelevant)
3307     Вызывает BundlesInfosToPrune.Add(BundleName)
```

<a id="sym-231606"></a>

## FDefaultInstallBundleManager::StartClientPatchCheck

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 3312 · function

```
void FDefaultInstallBundleManager::StartClientPatchCheck()
```

AST · строки 3312–3316

```
3314 Записывает в PatchCheckHandle значение FPatchCheck::Get().GetOnComplete().AddRaw(this, &FDefaultInstallBundleManager::HandleClientPatchCheck)
3315 Вызывает FPatchCheck::Get().StartPatchCheck()
```

<a id="sym-231607"></a>

## FDefaultInstallBundleManager::StartContentPatchCheck

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 3318 · function

```
void FDefaultInstallBundleManager::StartContentPatchCheck()
```

AST · строки 3318–3341

```
3320 Вызывает CSV_SCOPED_TIMING_STAT(InstallBundleManager, InstallBundleManager_StartContentPatchCheck)
3323 Выбор ветви — switch (InitState)
3325   Ветка EInstallBundleManagerInitState::NotInitialized
3326     Записывает в bDelayCheckingForContentPatch значение true
3327     Завершает вызов без значения
3328   Ветка EInstallBundleManagerInitState::Failed
3329     Вызывает PatchCheckCompleteDelegate.Broadcast(EInstallBundleManagerPatchCheckResult::PatchCheckFailure)
3330     Записывает в bIsCheckingForPatch значение false
3331     Завершает вызов без значения
3334 Объявляет — FContentPatchCheckSharedContextRef Context = MakeShared<FContentPatchCheckSharedContext>();
3336 Перебор — for (const TPair<FInstallBundleSourceType, TSharedPtr<IInstallBundleSource>>& Pair : BundleSources)
3338   Объявляет — const TSharedPtr<IInstallBundleSource>& Source = Pair.Value;
3339   Вызывает Source->CheckForContentPatch(FInstallBundleSourceContentPatchResultDelegate::CreateRaw(this, &FDefaultInstallBundleManager::HandleBundleSourceContentPatchCheck, Context))
```

<a id="sym-231608"></a>

## FDefaultInstallBundleManager::HandleClientPatchCheck

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 3343 · function

```
void FDefaultInstallBundleManager::HandleClientPatchCheck(EPatchCheckResult Result)
```

AST · строки 3343–3388

```
3345 Вызывает FPatchCheck::Get().GetOnComplete().Remove(PatchCheckHandle)
3346 Вызывает PatchCheckHandle.Reset()
3348 Объявляет — EInstallBundleManagerPatchCheckResult MyResult = EInstallBundleManagerPatchCheckResult::NoPatchRequired;
3349 Выбор ветви — switch (Result)
3351   Ветка EPatchCheckResult::NoPatchRequired
3352     Записывает в MyResult значение EInstallBundleManagerPatchCheckResult::NoPatchRequired
3353     Выходит из ближайшего цикла или switch — break;
3354   Ветка EPatchCheckResult::PatchRequired
3355     Записывает в MyResult значение EInstallBundleManagerPatchCheckResult::ClientPatchRequired
3356     Выходит из ближайшего цикла или switch — break;
3357   Ветка EPatchCheckResult::NoLoggedInUser
3358     Записывает в MyResult значение EInstallBundleManagerPatchCheckResult::NoLoggedInUser
3359     Выходит из ближайшего цикла или switch — break;
3360   Ветка EPatchCheckResult::PatchCheckFailure
3361     Записывает в MyResult значение EInstallBundleManagerPatchCheckResult::PatchCheckFailure
3362     Выходит из ближайшего цикла или switch — break;
3363   Ветка default
3364     Вызывает ensureAlwaysMsgf(false, TEXT("Unknown EPatchCheckResult"))
3365     Записывает в MyResult значение EInstallBundleManagerPatchCheckResult::PatchCheckFailure
3366     Выходит из ближайшего цикла или switch — break;
3370 Операция — static_assert(InstallBundleUtil::CastToUnderlying(EPatchCheckResult::Count) == 4, "");
3372 Ветка препроцессора — #if INSTALL_BUNDLE_ALLOW_ERROR_SIMULATION
3373   Если (bSimulateClientNotLatest)
3375     Записывает в MyResult значение EInstallBundleManagerPatchCheckResult::ClientPatchRequired
3379 Если (MyResult == EInstallBundleManagerPatchCheckResult::NoPatchRequired)
3381   Вызывает StartContentPatchCheck()
3383 Иначе
3385   Вызывает PatchCheckCompleteDelegate.Broadcast(MyResult)
3386   Записывает в bIsCheckingForPatch значение false
```

<a id="sym-231609"></a>

## FDefaultInstallBundleManager::HandleBundleSourceContentPatchCheck

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 3390 · function

```
void FDefaultInstallBundleManager::HandleBundleSourceContentPatchCheck(TSharedRef<IInstallBundleSource> Source,bool bContentPatchRequired,FContentPatchCheckSharedContextRef Context)
```

AST · строки 3390–3398

```
3392 Вызывает Context->Results.Add(Source->GetSourceType(), bContentPatchRequired)
3394 Если (Context->Results.Num() == BundleSources.Num())
3396   Вызывает HandleContentPatchCheck(Context)
```

<a id="sym-231610"></a>

## FDefaultInstallBundleManager::HandleContentPatchCheck

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 3400 · function

```
void FDefaultInstallBundleManager::HandleContentPatchCheck(FContentPatchCheckSharedContextRef Context)
```

AST · строки 3400–3421

```
3402 Объявляет — EInstallBundleManagerPatchCheckResult MyResult = EInstallBundleManagerPatchCheckResult::NoPatchRequired;
3403 Перебор — for (const TPair<FInstallBundleSourceType, bool>& Pair : Context->Results)
3405   Если (Pair.Value)
3407     Записывает в MyResult значение EInstallBundleManagerPatchCheckResult::ContentPatchRequired
3408     Выходит из ближайшего цикла или switch — break;
3412 Ветка препроцессора — #if INSTALL_BUNDLE_ALLOW_ERROR_SIMULATION
3413   Если (bSimulateContentNotLatest)
3415     Записывает в MyResult значение EInstallBundleManagerPatchCheckResult::ContentPatchRequired
3419 Вызывает PatchCheckCompleteDelegate.Broadcast(MyResult)
3420 Записывает в bIsCheckingForPatch значение false
```

<a id="sym-231611"></a>

## FDefaultInstallBundleManager::HasBundleSource

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 3423 · function

```
bool FDefaultInstallBundleManager::HasBundleSource(FInstallBundleSourceType SourceType) const
```

AST · строки 3423–3429

```
3425 Если (InitState != EInstallBundleManagerInitState::Succeeded)
3426   Возвращает false
3428 Возвращает BundleSources.Contains(SourceType)
```

<a id="sym-231612"></a>

## FDefaultInstallBundleManager::GetBundleSource

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 3431 · function

```
const TSharedPtr<IInstallBundleSource> FDefaultInstallBundleManager::GetBundleSource(FInstallBundleSourceType SourceType) const
```

AST · строки 3431–3438

```
3433 Если (InitState != EInstallBundleManagerInitState::Succeeded)
3434   Возвращает nullptr
3436 Объявляет — const TSharedPtr<IInstallBundleSource>* Found = BundleSources.Find(SourceType);
3437 Возвращает Found ? *Found : nullptr
```

<a id="sym-231613"></a>

## FDefaultInstallBundleManager::PushInitErrorCallback

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 3440 · function

```
FDelegateHandle FDefaultInstallBundleManager::PushInitErrorCallback(FInstallBundleManagerInitErrorHandler Callback)
```

AST · строки 3440–3444

```
3442 Вызывает InitErrorHandlerStack.Push(MoveTemp(Callback))
3443 Возвращает InitErrorHandlerStack.Last().GetHandle()
```

<a id="sym-231614"></a>

## FDefaultInstallBundleManager::PopInitErrorCallback

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 3446 · function

```
void FDefaultInstallBundleManager::PopInitErrorCallback(FDelegateUserObjectConst InUserObject)
```

AST · строки 3446–3462

```
3448 Если (InitErrorHandlerStack.Num() > 1)
3450   Цикл — for (TArray<FInstallBundleManagerInitErrorHandler>::TIterator It = InitErrorHandlerStack.CreateIterator(); It;)
3452     Если (It->IsBoundToObject(InUserObject))
3454       Вызывает It.RemoveCurrent()
3456     Иначе
3458       Операция — ++It
```

<a id="sym-231615"></a>

## FDefaultInstallBundleManager::PopInitErrorCallback

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 3464 · function

```
void FDefaultInstallBundleManager::PopInitErrorCallback(FDelegateHandle Handle)
```

AST · строки 3464–3480

```
3466 Если (InitErrorHandlerStack.Num() > 1)
3468   Цикл — for (TArray<FInstallBundleManagerInitErrorHandler>::TIterator It = InitErrorHandlerStack.CreateIterator(); It;)
3470     Если (It->GetHandle() == Handle)
3472       Вызывает It.RemoveCurrent()
3474     Иначе
3476       Операция — ++It
```

<a id="sym-231616"></a>

## FDefaultInstallBundleManager::PopInitErrorCallback

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 3482 · function

```
void FDefaultInstallBundleManager::PopInitErrorCallback()
```

AST · строки 3482–3488

```
3484 Если (InitErrorHandlerStack.Num() > 1)
3486   Вызывает InitErrorHandlerStack.Pop()
```

<a id="sym-231617"></a>

## FDefaultInstallBundleManager::GetInitState

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 3490 · function

```
EInstallBundleManagerInitState FDefaultInstallBundleManager::GetInitState() const
```

AST · строки 3490–3493

```
3492 Возвращает InitState
```

<a id="sym-231618"></a>

## FDefaultInstallBundleManager::RequestUpdateContent

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 3495 · function

```
TValueOrError<FInstallBundleRequestInfo,EInstallBundleResult> FDefaultInstallBundleManager::RequestUpdateContent(TArrayView<const FName> InBundleNames,EInstallBundleRequestFlags Flags,ELogVerbosity::Type LogVerbosityOverride,InstallBundleUtil::FContentRequestSharedContextPtr RequestSharedContext)
```

AST · строки 3495–3673

```
3500 Вызывает CSV_SCOPED_TIMING_STAT(InstallBundleManager, InstallBundleManager_RequestUpdateContent)
3502 Объявляет — FInstallBundleRequestInfo RetInfo;
3506 Если (bUnrecoverableInitError || InitState == EInstallBundleManagerInitState::Failed)
3508   Возвращает MakeError(EInstallBundleResult::InitializationError)
3511 Если (InitState == EInstallBundleManagerInitState::NotInitialized)
3513   Возвращает MakeError(EInstallBundleResult::InitializationPending)
3516 Объявляет — TSet<FName> BundlesToLoad;
3517 Если (EnumHasAnyFlags(Flags, EInstallBundleRequestFlags::ExplicitUpdateList))
3519   Вызывает BundlesToLoad.Append(InBundleNames)
3521 Иначе
3523   Записывает в BundlesToLoad значение GatherBundlesForRequest(InBundleNames, RetInfo.InfoFlags)
3525 Перебор — for (const FName& BundleName : BundlesToLoad)
3527   Объявляет — const FBundleInfo* BundleInfo = BundleInfoMap.Find(BundleName);
3528   Если (BundleInfo == nullptr)
3530     Обновляет RetInfo.InfoFlags операцией |= с EInstallBundleRequestInfoFlags::SkippedUnknownBundles
3531     Переходит к следующей итерации — continue;
3534   Объявляет — FContentRequestPtr ActiveQueuedRequest;
3535   Вызывает IterateContentRequestsForBundle(BundleName, [&ActiveQueuedRequest](const FContentRequestRef& QueuedRequest) { if (QueuedRequest->bIsCanceled) { // Don't finish the canceled version, we are going to re-enqueue QueuedRequest->bFinishWhenCanceled = false; } else { ActiveQueuedRequest = QueuedRequest; } return true; })
3552   Объявляет — bool bCanceledRelease = CancelReleaseContentInternal(MakeArrayView(&BundleName, 1));
3555   Если (ActiveQueuedRequest == nullptr)
3557     Объявляет — bool bIsFinished = false;
3561     Если (!bCanceledRelease && EnumHasAnyFlags(Flags, EInstallBundleRequestFlags::SkipMount) && GetBundleStatus(*BundleInfo) == EBundleState::NeedsMount)
3563       Объявляет — bool bNeedsCacheReserve = false;
3564       Перебор — for (const FBundleSourceRelevance& SourceRelevance : BundleInfo->ContributingSources)
3566         Если (FName* CacheName = BundleSourceCaches.Find(SourceRelevance.SourceType))
3568           Объявляет — const TSharedRef<FInstallBundleCache>& BundleCache = BundleCaches.FindChecked(*CacheName);
3569           Если (BundleCache->Contains(BundleName) && !BundleCache->IsReserved(BundleName))
3571             Записывает в bNeedsCacheReserve значение true
3572             Выходит из ближайшего цикла или switch — break;
3579       Если (!bNeedsCacheReserve && !BundleInfo->bContainsIoStoreOnDemandTocs)
3581         Обновляет RetInfo.InfoFlags операцией |= с EInstallBundleRequestInfoFlags::SkippedAlreadyUpdatedBundles
3582         Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(LogVerbosityOverride, Verbose, TEXT("RequestUpdateContent Bundle %s  - Already Updated"), *BundleInfo->BundleNameString)
3583         Записывает в bIsFinished значение true
3587     Иначе
3587       Если (!GetMustWaitForPSOCache(*BundleInfo) && GetBundleStatus(*BundleInfo) == EBundleState::Mounted)
3589         Обновляет RetInfo.InfoFlags операцией |= с EInstallBundleRequestInfoFlags::SkippedAlreadyMountedBundles
3590         Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(LogVerbosityOverride, Verbose, TEXT("RequestUpdateContent Bundle %s  - Already Mounted"), *BundleInfo->BundleNameString)
3591         Записывает в bIsFinished значение true
3594     Если (bIsFinished)
3596       Объявляет — FInstallBundleRequestResultInfo& ResultInfo = RetInfo.BundleResults.Emplace_GetRef();
3597       Записывает в ResultInfo.BundleName значение BundleName
3598       Записывает в ResultInfo.Result значение EInstallBundleResult::OK
3599       Записывает в ResultInfo.bIsStartup значение BundleInfo->bIsStartup
3600       Записывает в ResultInfo.bContainsChunks значение BundleInfo->ContentPaths.bContainsChunks
3601       Переходит к следующей итерации — continue;
3606   Объявляет — EInstallBundleSourceBundleSkipReason BundleSourceSkipReason = EInstallBundleSourceBundleSkipReason::None;
3607   Перебор — for (const TPair<FInstallBundleSourceType, TSharedPtr<IInstallBundleSource>>& Pair : BundleSources)
3609     Обновляет BundleSourceSkipReason операцией |= с Pair.Value->GetBundleSkipReason(BundleName)
3611   Если (BundleSourceSkipReason != EInstallBundleSourceBundleSkipReason::None)
3613     Обновляет RetInfo.InfoFlags операцией |= с EInstallBundleRequestInfoFlags::SkippedBundlesDueToBundleSource
3614     Если (EnumHasAnyFlags(BundleSourceSkipReason, EInstallBundleSourceBundleSkipReason::LanguageNotCurrent))
3616       Обновляет RetInfo.InfoFlags операцией |= с EInstallBundleRequestInfoFlags::SkippedUnusableLanguageBundles
3618     Если (EnumHasAnyFlags(BundleSourceSkipReason, EInstallBundleSourceBundleSkipReason::NotValid))
3620       Обновляет RetInfo.InfoFlags операцией |= с EInstallBundleRequestInfoFlags::SkippedInvalidBundles
3622     Переходит к следующей итерации — continue;
3625   Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(LogVerbosityOverride, Display, TEXT("Requesting Bundle %s"), *BundleInfo->BundleNameString)
3628   Если (ActiveQueuedRequest && EnumHasAnyFlags(ActiveQueuedRequest->Flags, EInstallBundleRequestFlags::SkipMount) && !EnumHasAnyFlags(Flags, EInstallBundleRequestFlags::SkipMount))
3633     Обновляет ActiveQueuedRequest->Flags операцией &= с ~EInstallBundleRequestFlags::SkipMount
3635     Ветка препроцессора — #if DO_CHECK
3638       Если (ActiveQueuedRequest->Steps.IsValidIndex(ActiveQueuedRequest->iStep))
3640         Объявляет — EContentRequestState State = ActiveQueuedRequest->Steps[ActiveQueuedRequest->iStep];
3641         Вызывает check(State < EContentRequestState::Mounting)
3646   Если (ActiveQueuedRequest == nullptr)
3648     Объявляет — FContentRequestRef& NewRequest = ContentRequests[EContentRequestBatch::Requested].Emplace_GetRef(MakeShared<FContentRequest>());
3649     Записывает в NewRequest->Flags значение Flags
3650     Записывает в NewRequest->LogVerbosityOverride значение LogVerbosityOverride
3651     Записывает в NewRequest->BundleName значение BundleName
3653     Вызывает NewRequest->Prereqs.Reserve(BundleInfo->Prereqs.Num() + 4)
3654     Вызывает NewRequest->Prereqs.Add(EBundlePrereqs::CacheHintRequested)
3655     Вызывает NewRequest->Prereqs.Append(BundleInfo->Prereqs)
3656     Вызывает NewRequest->Prereqs.Add(EBundlePrereqs::HasNoPendingCancels)
3657     Вызывает NewRequest->Prereqs.Add(EBundlePrereqs::HasNoPendingReleaseRequests)
3658     Вызывает NewRequest->Prereqs.Add(EBundlePrereqs::DetermineSteps)
3660     Если (RequestSharedContext == nullptr)
3662       Записывает в RequestSharedContext значение MakeShared<InstallBundleUtil::FContentRequestSharedContext>()
3664     Записывает в NewRequest->RequestSharedContext значение RequestSharedContext
3667   Обновляет RetInfo.InfoFlags операцией |= с EInstallBundleRequestInfoFlags::EnqueuedBundles
3669   Вызывает RetInfo.BundlesEnqueued.Add(BundleName)
3672 Возвращает MakeValue(RetInfo)
```

<a id="sym-231619"></a>

## FDefaultInstallBundleManager::RequestUpdateContent::__anon3325979f1f02

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 3536 · function

```
FDefaultInstallBundleManager::RequestUpdateContent::__anon3325979f1f02(const FContentRequestRef& QueuedRequest)
```

Лямбда AST · строки 3536–3548

```
3535 Захват лямбды — [&ActiveQueuedRequest]
3537 Если (QueuedRequest->bIsCanceled)
3540   Записывает в QueuedRequest->bFinishWhenCanceled значение false
3542 Иначе
3544   Записывает в ActiveQueuedRequest значение QueuedRequest
3547 Возвращает true
```

<a id="sym-231620"></a>

## FDefaultInstallBundleManager::GetContentState

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 3675 · function

```
FDelegateHandle FDefaultInstallBundleManager::GetContentState(TArrayView<const FName> InBundleNames,EInstallBundleGetContentStateFlags Flags,bool bAddDependencies,FInstallBundleGetContentStateDelegate Callback,FName RequestTag)
```

AST · строки 3675–3717

```
3677 Вызывает CSV_SCOPED_TIMING_STAT(InstallBundleManager, InstallBundleManager_GetContentState)
3679 Объявляет — TSet<FName> AllBundles;
3680 Если (bAddDependencies)
3682   Записывает в AllBundles значение GetBundleDependencies(InBundleNames)
3684 Иначе
3686   Перебор — for (const FName& InBundleName : InBundleNames)
3688     Если (BundleInfoMap.Contains(InBundleName))
3690       Вызывает AllBundles.Add(InBundleName)
3695 Объявляет — FGetContentStateRequestRef& Request = GetContentStateRequests.Emplace_GetRef(MakeShared<FGetContentStateRequest>());
3697 Вызывает Request->BundleNames.Reserve(AllBundles.Num())
3698 Перебор — for (const FName& BundleName : AllBundles)
3700   Объявляет — EInstallBundleSourceBundleSkipReason BundleSourceSkipReason = EInstallBundleSourceBundleSkipReason::None;
3701   Перебор — for (const TPair<FInstallBundleSourceType, TSharedPtr<IInstallBundleSource>>& Pair : BundleSources)
3703     Обновляет BundleSourceSkipReason операцией |= с Pair.Value->GetBundleSkipReason(BundleName)
3706   Если (BundleSourceSkipReason == EInstallBundleSourceBundleSkipReason::None)
3708     Вызывает Request->BundleNames.Add(BundleName)
3712 Вызывает Request->SetCallback(MoveTemp(Callback))
3713 Записывает в Request->RequestTag значение RequestTag
3714 Записывает в Request->Flags значение Flags
3716 Возвращает Request->GetCallbackDelegateHandle()
```

<a id="sym-231621"></a>

## FDefaultInstallBundleManager::CancelAllGetContentStateRequestsForTag

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 3719 · function

```
void FDefaultInstallBundleManager::CancelAllGetContentStateRequestsForTag(FName RequestTag)
```

AST · строки 3719–3729

```
3721 Перебор — for (FGetContentStateRequestRef& Request : GetContentStateRequests)
3723   Если (Request->RequestTag == RequestTag)
3726     Записывает в Request->bCancelled значение true
```

<a id="sym-231622"></a>

## FDefaultInstallBundleManager::CancelAllGetContentStateRequests

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 3731 · function

```
void FDefaultInstallBundleManager::CancelAllGetContentStateRequests(FDelegateHandle Handle)
```

AST · строки 3731–3741

```
3733 Перебор — for (FGetContentStateRequestRef& Request : GetContentStateRequests)
3735   Если (Request->GetCallbackDelegateHandle() == Handle)
3738     Записывает в Request->bCancelled значение true
```

<a id="sym-231623"></a>

## FDefaultInstallBundleManager::GetInstallState

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 3743 · function

```
FDelegateHandle FDefaultInstallBundleManager::GetInstallState(TArrayView<const FName> InBundleNames,bool bAddDependencies,FInstallBundleGetInstallStateDelegate Callback,FName RequestTag)
```

AST · строки 3743–3784

```
3745 Вызывает CSV_SCOPED_TIMING_STAT(InstallBundleManager, InstallBundleManager_GetInstallState)
3747 Объявляет — TSet<FName> AllBundles;
3748 Если (bAddDependencies)
3750   Записывает в AllBundles значение GetBundleDependencies(InBundleNames)
3752 Иначе
3754   Перебор — for (const FName& InBundleName : InBundleNames)
3756     Если (BundleInfoMap.Contains(InBundleName))
3758       Вызывает AllBundles.Add(InBundleName)
3763 Объявляет — FGetInstallStateRequestRef& Request = GetInstallStateRequests.Emplace_GetRef(MakeShared<FGetInstallStateRequest>());
3765 Вызывает Request->BundleNames.Reserve(AllBundles.Num())
3766 Перебор — for (const FName& BundleName : AllBundles)
3768   Объявляет — EInstallBundleSourceBundleSkipReason BundleSourceSkipReason = EInstallBundleSourceBundleSkipReason::None;
3769   Перебор — for (const TPair<FInstallBundleSourceType, TSharedPtr<IInstallBundleSource>>& Pair : BundleSources)
3771     Обновляет BundleSourceSkipReason операцией |= с Pair.Value->GetBundleSkipReason(BundleName)
3774   Если (BundleSourceSkipReason == EInstallBundleSourceBundleSkipReason::None)
3776     Вызывает Request->BundleNames.Add(BundleName)
3780 Вызывает Request->SetCallback(MoveTemp(Callback))
3781 Записывает в Request->RequestTag значение RequestTag
3783 Возвращает Request->GetCallbackDelegateHandle()
```

<a id="sym-231624"></a>

## FDefaultInstallBundleManager::GetInstallStateSynchronous

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 3786 · function

```
TValueOrError<FInstallBundleCombinedInstallState,EInstallBundleResult> FDefaultInstallBundleManager::GetInstallStateSynchronous(TArrayView<const FName> InBundleNames,bool bAddDependencies) const
```

AST · строки 3786–3833

```
3788 Вызывает CSV_SCOPED_TIMING_STAT(InstallBundleManager, InstallBundleManager_GetInstallStateSynchronous)
3790 Если (bUnrecoverableInitError || InitState == EInstallBundleManagerInitState::Failed)
3792   Возвращает MakeError(EInstallBundleResult::InitializationError)
3795 Если (InitState == EInstallBundleManagerInitState::NotInitialized)
3797   Возвращает MakeError(EInstallBundleResult::InitializationPending)
3800 Объявляет — TSet<FName> AllBundles;
3801 Если (bAddDependencies)
3803   Записывает в AllBundles значение GetBundleDependencies(InBundleNames)
3805 Иначе
3807   Перебор — for (const FName& InBundleName : InBundleNames)
3809     Если (BundleInfoMap.Contains(InBundleName))
3811       Вызывает AllBundles.Add(InBundleName)
3816 Объявляет — TArray<FName> RetBundleNames;
3817 Вызывает RetBundleNames.Reserve(AllBundles.Num())
3818 Перебор — for (const FName& BundleName : AllBundles)
3820   Объявляет — EInstallBundleSourceBundleSkipReason BundleSourceSkipReason = EInstallBundleSourceBundleSkipReason::None;
3821   Перебор — for (const TPair<FInstallBundleSourceType, TSharedPtr<IInstallBundleSource>>& Pair : BundleSources)
3823     Обновляет BundleSourceSkipReason операцией |= с Pair.Value->GetBundleSkipReason(BundleName)
3826   Если (BundleSourceSkipReason == EInstallBundleSourceBundleSkipReason::None)
3828     Вызывает RetBundleNames.Add(BundleName)
3832 Возвращает MakeValue(GetInstallStateInternal(RetBundleNames))
```

<a id="sym-231625"></a>

## FDefaultInstallBundleManager::GetAllMountedBundles

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 3835 · function

```
EInstallBundleResult FDefaultInstallBundleManager::GetAllMountedBundles(TArray<FName> & OutBundleNames) const
```

AST · строки 3835–3857

```
3837 Вызывает CSV_SCOPED_TIMING_STAT(InstallBundleManager, InstallBundleManager_GetAllMountedBundles)
3839 Если (bUnrecoverableInitError || InitState == EInstallBundleManagerInitState::Failed)
3841   Возвращает EInstallBundleResult::InitializationError
3843 Если (InitState == EInstallBundleManagerInitState::NotInitialized)
3845   Возвращает EInstallBundleResult::InitializationPending
3848 Вызывает OutBundleNames.Reserve(BundleInfoMap.Num())
3849 Перебор — for (const TPair<FName, FBundleInfo>& BundleInfoPair : BundleInfoMap)
3851   Если (BundleInfoPair.Value.GetBundleStatus(*this) == EBundleState::Mounted)
3853     Вызывает OutBundleNames.Add(BundleInfoPair.Key)
3856 Возвращает EInstallBundleResult::OK
```

<a id="sym-231626"></a>

## FDefaultInstallBundleManager::GetAllBundlesWithState

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 3859 · function

```
EInstallBundleResult FDefaultInstallBundleManager::GetAllBundlesWithState(EInstallBundleInstallState InstallState,TArray<FName> & OutBundleNames) const
```

AST · строки 3859–3900

```
3861 Вызывает CSV_SCOPED_TIMING_STAT(InstallBundleManager, InstallBundleManager_GetAllBundlesWithState)
3863 Если (bUnrecoverableInitError || InitState == EInstallBundleManagerInitState::Failed)
3865   Возвращает EInstallBundleResult::InitializationError
3867 Если (InitState == EInstallBundleManagerInitState::NotInitialized)
3869   Возвращает EInstallBundleResult::InitializationPending
3872 Вызывает OutBundleNames.Reserve(BundleInfoMap.Num())
3873 Перебор — for (const TPair<FName, FBundleInfo>& BundleInfoPair : BundleInfoMap)
3875   Объявляет — EInstallBundleInstallState CurrentBundleState = EInstallBundleInstallState::Count;
3876   Выбор ветви — switch (BundleInfoPair.Value.GetBundleStatus(*this))
3878     Ветка EBundleState::NotInstalled
3879       Записывает в CurrentBundleState значение EInstallBundleInstallState::NotInstalled
3880       Выходит из ближайшего цикла или switch — break;
3881     Ветка EBundleState::NeedsUpdate
3882       Записывает в CurrentBundleState значение EInstallBundleInstallState::NeedsUpdate
3883       Выходит из ближайшего цикла или switch — break;
3884     Ветка EBundleState::NeedsMount
3885       Записывает в CurrentBundleState значение EInstallBundleInstallState::UpToDate
3886       Выходит из ближайшего цикла или switch — break;
3887     Ветка EBundleState::Mounted
3888       Записывает в CurrentBundleState значение EInstallBundleInstallState::UpToDate
3889       Выходит из ближайшего цикла или switch — break;
3890     Ветка EBundleState::Count
3891     Ветка default
3892       Выходит из ближайшего цикла или switch — break;
3894   Если (CurrentBundleState == InstallState)
3896     Вызывает OutBundleNames.Add(BundleInfoPair.Key)
3899 Возвращает EInstallBundleResult::OK
```

<a id="sym-231627"></a>

## FDefaultInstallBundleManager::CancelAllGetInstallStateRequestsForTag

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 3902 · function

```
void FDefaultInstallBundleManager::CancelAllGetInstallStateRequestsForTag(FName RequestTag)
```

AST · строки 3902–3912

```
3904 Перебор — for (FGetInstallStateRequestRef& Request : GetInstallStateRequests)
3906   Если (Request->RequestTag == RequestTag)
3909     Записывает в Request->bCancelled значение true
```

<a id="sym-231628"></a>

## FDefaultInstallBundleManager::CancelAllGetInstallStateRequests

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 3914 · function

```
void FDefaultInstallBundleManager::CancelAllGetInstallStateRequests(FDelegateHandle Handle)
```

AST · строки 3914–3924

```
3916 Перебор — for (FGetInstallStateRequestRef& Request : GetInstallStateRequests)
3918   Если (Request->GetCallbackDelegateHandle() == Handle)
3921     Записывает в Request->bCancelled значение true
```

<a id="sym-231629"></a>

## FDefaultInstallBundleManager::RequestReleaseContent

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 3926 · function

```
TValueOrError<FInstallBundleReleaseRequestInfo,EInstallBundleResult> FDefaultInstallBundleManager::RequestReleaseContent(TArrayView<const FName> ReleaseNames,EInstallBundleReleaseRequestFlags Flags,TArrayView<const FName> KeepNames,ELogVerbosity::Type LogVerbosityOverride)
```

AST · строки 3926–4113

```
3929 Вызывает CSV_SCOPED_TIMING_STAT(InstallBundleManager, InstallBundleManager_RequestReleaseContent)
3931 Объявляет — FInstallBundleReleaseRequestInfo RetInfo;
3935 Если (bUnrecoverableInitError || InitState == EInstallBundleManagerInitState::Failed)
3937   Возвращает MakeError(EInstallBundleResult::InitializationError)
3940 Если (InitState == EInstallBundleManagerInitState::NotInitialized)
3942   Возвращает MakeError(EInstallBundleResult::InitializationPending)
3946 Если (EnumHasAllFlags(Flags, EInstallBundleReleaseRequestFlags::RemoveFilesIfPossible | EInstallBundleReleaseRequestFlags::SkipReleaseUnmountOnly))
3948   Возвращает MakeError(EInstallBundleResult::InstallError)
3951 Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(LogVerbosityOverride, Display, TEXT("RequestReleaseContent"))
3953 Объявляет — TSet<FName> BundlesToKeep = GatherBundlesForRequest(KeepNames, RetInfo.InfoFlags);
3955 Объявляет — TSet<FName> BundlesToRelease;
3956 Если (EnumHasAnyFlags(Flags, EInstallBundleReleaseRequestFlags::ExplicitRemoveList))
3958   Вызывает BundlesToRelease.Append(ReleaseNames)
3960 Иначе
3962   Записывает в BundlesToRelease значение GatherBundlesForRequest(ReleaseNames, RetInfo.InfoFlags)
3966 Перебор — for (const FName& BundleName : BundlesToKeep)
3968   Вызывает BundlesToRelease.Remove(BundleName)
3976 Перебор — for (const FName& BundleName : BundlesToRelease)
3978   Объявляет — const FBundleInfo* BundleInfo = BundleInfoMap.Find(BundleName);
3979   Если (BundleInfo == nullptr)
3981     Обновляет RetInfo.InfoFlags операцией |= с EInstallBundleRequestInfoFlags::SkippedUnknownBundles
3982     Переходит к следующей итерации — continue;
3985   Объявляет — FContentReleaseRequestPtr ActiveQueuedRequest;
3986   Вызывает IterateReleaseRequestsForBundle(BundleName, [&ActiveQueuedRequest](const FContentReleaseRequestRef& QueuedRequest) { if (QueuedRequest->bIsCanceled) { // Don't finish the canceled version, we are going to re-enqueue QueuedRequest->bFinishWhenCanceled = false; } else { ActiveQueuedRequest = QueuedRequest; } return true; })
4003   Объявляет — bool bCanceledUpdate = CancelUpdateContentInternal(MakeArrayView(&BundleName, 1));
4008   Если (ActiveQueuedRequest == nullptr && !bCanceledUpdate)
4010     Если (EnumHasAnyFlags(Flags, EInstallBundleReleaseRequestFlags::SkipReleaseUnmountOnly) && GetBundleStatus(*BundleInfo) != EBundleState::Mounted)
4012       Обновляет RetInfo.InfoFlags операцией |= с EInstallBundleRequestInfoFlags::SkippedAlreadyReleasedBundles
4013       Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(LogVerbosityOverride, Verbose, TEXT("BundlesToRelease Bundle %s  - Already Unmounted"), *BundleInfo->BundleNameString)
4014       Переходит к следующей итерации — continue;
4017     Объявляет — bool bCanSkipRelease = !BundleInfo->bReleaseRequired;
4018     Если (bCanSkipRelease)
4021       Перебор — for (const FBundleSourceRelevance& SourceRelevance : BundleInfo->ContributingSources)
4023         Если (FName* CacheName = BundleSourceCaches.Find(SourceRelevance.SourceType))
4025           Объявляет — const TSharedRef<FInstallBundleCache>& BundleCache = BundleCaches.FindChecked(*CacheName);
4026           Если (BundleCache->IsReserved(BundleName))
4028             Записывает в bCanSkipRelease значение false
4029             Выходит из ближайшего цикла или switch — break;
4035     Если (bCanSkipRelease && !EnumHasAnyFlags(Flags, EInstallBundleReleaseRequestFlags::RemoveFilesIfPossible) && GetBundleStatus(*BundleInfo) != EBundleState::Mounted)
4037       Обновляет RetInfo.InfoFlags операцией |= с EInstallBundleRequestInfoFlags::SkippedAlreadyReleasedBundles
4038       Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(LogVerbosityOverride, Verbose, TEXT("BundlesToRelease Bundle %s  - Already Released"), *BundleInfo->BundleNameString)
4039       Переходит к следующей итерации — continue;
4042     Если (bCanSkipRelease && GetBundleStatus(*BundleInfo) == EBundleState::NotInstalled)
4044       Обновляет RetInfo.InfoFlags операцией |= с EInstallBundleRequestInfoFlags::SkippedAlreadyRemovedBundles
4045       Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(LogVerbosityOverride, Verbose, TEXT("BundlesToRelease Bundle %s  - Already Removed"), *BundleInfo->BundleNameString)
4046       Переходит к следующей итерации — continue;
4054   Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(LogVerbosityOverride, Display, TEXT("Requesting Release of Bundle %s"), *BundleInfo->BundleNameString)
4056   Если (ActiveQueuedRequest)
4058     Если (!EnumHasAnyFlags(ActiveQueuedRequest->Flags, EInstallBundleReleaseRequestFlags::RemoveFilesIfPossible) && EnumHasAnyFlags(Flags, EInstallBundleReleaseRequestFlags::RemoveFilesIfPossible))
4061       Обновляет ActiveQueuedRequest->Flags операцией |= с EInstallBundleReleaseRequestFlags::RemoveFilesIfPossible
4066       Ветка препроцессора — #if DO_CHECK
4069         Если (ActiveQueuedRequest->Steps.IsValidIndex(ActiveQueuedRequest->iStep))
4071           Объявляет — EContentReleaseRequestState State = ActiveQueuedRequest->Steps[ActiveQueuedRequest->iStep];
4072           Вызывает check(State < EContentReleaseRequestState::UpdatingBundleSources)
4077     Если (EnumHasAnyFlags(ActiveQueuedRequest->Flags, EInstallBundleReleaseRequestFlags::SkipReleaseUnmountOnly) && !EnumHasAnyFlags(Flags, EInstallBundleReleaseRequestFlags::SkipReleaseUnmountOnly))
4080       Обновляет ActiveQueuedRequest->Flags операцией &= с ~EInstallBundleReleaseRequestFlags::SkipReleaseUnmountOnly
4082       Ветка препроцессора — #if DO_CHECK
4085         Если (ActiveQueuedRequest->Steps.IsValidIndex(ActiveQueuedRequest->iStep))
4087           Объявляет — EContentReleaseRequestState State = ActiveQueuedRequest->Steps[ActiveQueuedRequest->iStep];
4088           Вызывает check(State < EContentReleaseRequestState::UpdatingBundleSources)
4094   Если (ActiveQueuedRequest == nullptr)
4096     Объявляет — FContentReleaseRequestRef& NewRequest = ContentReleaseRequests[EContentReleaseRequestBatch::Requested].Emplace_GetRef(MakeShared<FContentReleaseRequest>());
4097     Записывает в NewRequest->Flags значение Flags
4098     Записывает в NewRequest->LogVerbosityOverride значение LogVerbosityOverride
4099     Записывает в NewRequest->BundleName значение BundleName
4101     Вызывает NewRequest->Prereqs.Reserve(3)
4102     Вызывает NewRequest->Prereqs.Add(EBundlePrereqs::HasNoPendingCancels)
4103     Вызывает NewRequest->Prereqs.Add(EBundlePrereqs::HasNoPendingUpdateRequests)
4104     Вызывает NewRequest->Prereqs.Add(EBundlePrereqs::DetermineSteps)
4107   Обновляет RetInfo.InfoFlags операцией |= с EInstallBundleRequestInfoFlags::EnqueuedBundles
4109   Вызывает RetInfo.BundlesEnqueued.Add(BundleName)
4112 Возвращает MakeValue(RetInfo)
```

<a id="sym-231630"></a>

## FDefaultInstallBundleManager::RequestReleaseContent::__anon3325979f2002

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 3987 · function

```
FDefaultInstallBundleManager::RequestReleaseContent::__anon3325979f2002(const FContentReleaseRequestRef& QueuedRequest)
```

Лямбда AST · строки 3987–3999

```
3986 Захват лямбды — [&ActiveQueuedRequest]
3988 Если (QueuedRequest->bIsCanceled)
3991   Записывает в QueuedRequest->bFinishWhenCanceled значение false
3993 Иначе
3995   Записывает в ActiveQueuedRequest значение QueuedRequest
3998 Возвращает true
```

<a id="sym-231631"></a>

## FDefaultInstallBundleManager::FlushCache

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 4115 · function

```
EInstallBundleResult FDefaultInstallBundleManager::FlushCache(FInstallBundleSourceOrCache SourceOrCache,FInstallBundleManagerFlushCacheCompleteDelegate Callback,ELogVerbosity::Type LogVerbosityOverride)
```

AST · строки 4115–4137

```
4119 Если (bUnrecoverableInitError || InitState == EInstallBundleManagerInitState::Failed)
4121   Возвращает EInstallBundleResult::InitializationError
4124 Если (InitState == EInstallBundleManagerInitState::NotInitialized)
4126   Возвращает EInstallBundleResult::InitializationPending
4129 Объявляет — FCacheFlushRequestRef Request = MakeShared<FCacheFlushRequest>();
4130 Записывает в Request->SourceOrCache значение SourceOrCache
4131 Записывает в Request->LogVerbosityOverride значение LogVerbosityOverride
4132 Записывает в Request->Callback значение MoveTemp(Callback)
4134 Вызывает CacheFlushRequests.Add(MoveTemp(Request))
4136 Возвращает EInstallBundleResult::OK
```

<a id="sym-231632"></a>

## FDefaultInstallBundleManager::GetCacheStats

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 4139 · function

```
TArray<FInstallBundleCacheStats> FDefaultInstallBundleManager::GetCacheStats(EInstallBundleCacheStatsFlags Flags,ELogVerbosity::Type LogVerbosityOverride)
```

AST · строки 4139–4152

```
4141 Объявляет — TArray<FInstallBundleCacheStats> Stats;
4143 Если (InitState == EInstallBundleManagerInitState::Succeeded)
4145   Перебор — for (const TPair<FName, TSharedRef<FInstallBundleCache>>& Pair : BundleCaches)
4147     Вызывает Stats.Add(Pair.Value->GetStats(Flags, LogVerbosityOverride < ELogVerbosity::Verbose))
4151 Возвращает Stats
```

<a id="sym-231633"></a>

## FDefaultInstallBundleManager::GetCacheStats

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 4154 · function

```
TOptional<FInstallBundleCacheStats> FDefaultInstallBundleManager::GetCacheStats(FInstallBundleSourceOrCache SourceOrCache,EInstallBundleCacheStatsFlags Flags,ELogVerbosity::Type LogVerbosityOverride)
```

AST · строки 4154–4181

```
4156 Объявляет — TOptional<FInstallBundleCacheStats> Stats;
4158 Если (InitState == EInstallBundleManagerInitState::Succeeded)
4160   Объявляет — const TSharedRef<FInstallBundleCache>* pBundleCache = nullptr;
4161   Если (SourceOrCache.HasSubtype<FName>())
4163     Записывает в pBundleCache значение BundleCaches.Find(SourceOrCache.GetSubtype<FName>())
4165   Иначе
4165     Если (SourceOrCache.HasSubtype<FInstallBundleSourceType>())
4167       Если (FName* CacheName = BundleSourceCaches.Find(SourceOrCache.GetSubtype<FInstallBundleSourceType>()))
4169         Записывает в pBundleCache значение BundleCaches.Find(*CacheName)
4173   Если (pBundleCache)
4175     Объявляет — const TSharedRef<FInstallBundleCache>& BundleCache = *pBundleCache;
4176     Вызывает Stats.Emplace(BundleCache->GetStats(Flags, LogVerbosityOverride < ELogVerbosity::Verbose))
4180 Возвращает Stats
```

<a id="sym-231634"></a>

## FDefaultInstallBundleManager::RequestRemoveContentOnNextInit

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 4183 · function

```
void FDefaultInstallBundleManager::RequestRemoveContentOnNextInit(TArrayView<const FName> RemoveNames,TArrayView<const FName> KeepNames)
```

AST · строки 4183–4205

```
4185 Объявляет — TSet<FName> BundlesToRemove = GatherBundlesForRequest(RemoveNames);
4186 Объявляет — TSet<FName> BundlesToKeep = GatherBundlesForRequest(KeepNames);
4189 Перебор — for (const FName& BundleName : BundlesToKeep)
4191   Вызывает BundlesToRemove.Remove(BundleName)
4194 Объявляет — TArray<FString> ConfigBundlesToRemove;
4195 Вызывает GConfig->GetArray(TEXT("InstallBundleManager.UserSettings"), TEXT("RemoveBundleOnInit"), ConfigBundlesToRemove, GGameUserSettingsIni)
4197 Перебор — for (const FName& BundleName : BundlesToRemove)
4199   Вызывает ConfigBundlesToRemove.AddUnique(BundleName.ToString())
4202 Вызывает GConfig->SetArray(TEXT("InstallBundleManager.UserSettings"), TEXT("RemoveBundleOnInit"), ConfigBundlesToRemove, GGameUserSettingsIni)
4204 Вызывает GConfig->Flush(false)
```

<a id="sym-231635"></a>

## FDefaultInstallBundleManager::CancelRequestRemoveContentOnNextInit

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 4207 · function

```
void FDefaultInstallBundleManager::CancelRequestRemoveContentOnNextInit(TArrayView<const FName> BundleNames)
```

AST · строки 4207–4222

```
4209 Объявляет — TSet<FName> BundlesToRemove = GatherBundlesForRequest(BundleNames);
4211 Объявляет — TArray<FString> ConfigBundlesToRemove;
4212 Вызывает GConfig->GetArray(TEXT("InstallBundleManager.UserSettings"), TEXT("RemoveBundleOnInit"), ConfigBundlesToRemove, GGameUserSettingsIni)
4214 Перебор — for (const FName& BundleName : BundlesToRemove)
4216   Вызывает ConfigBundlesToRemove.Remove(BundleName.ToString())
4219 Вызывает GConfig->SetArray(TEXT("InstallBundleManager.UserSettings"), TEXT("RemoveBundleOnInit"), ConfigBundlesToRemove, GGameUserSettingsIni)
4221 Вызывает GConfig->Flush(false)
```

<a id="sym-231636"></a>

## FDefaultInstallBundleManager::GetRequestedRemoveContentOnNextInit

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 4224 · function

```
TArray<FName> FDefaultInstallBundleManager::GetRequestedRemoveContentOnNextInit() const
```

AST · строки 4224–4235

```
4226 Объявляет — TArray<FString> ConfigBundlesToRemove;
4227 Вызывает GConfig->GetArray(TEXT("InstallBundleManager.UserSettings"), TEXT("RemoveBundleOnInit"), ConfigBundlesToRemove, GGameUserSettingsIni)
4229 Объявляет — TArray<FName> ConfigBundleNamesToRemove;
4230 Вызывает Algo::Transform(ConfigBundlesToRemove, ConfigBundleNamesToRemove, [](const FString& Item) { return FName(Item); })
4234 Возвращает ConfigBundleNamesToRemove
```

<a id="sym-231637"></a>

## FDefaultInstallBundleManager::GetRequestedRemoveContentOnNextInit::__anon3325979f2102

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 4230 · function

```
FDefaultInstallBundleManager::GetRequestedRemoveContentOnNextInit::__anon3325979f2102(const FString& Item)
```

Лямбда AST · строки 4230–4232

```
4230 Захват лямбды — []
4231 Возвращает FName(Item)
```

<a id="sym-231638"></a>

## FDefaultInstallBundleManager::CancelUpdateContent

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 4237 · function

```
void FDefaultInstallBundleManager::CancelUpdateContent(TArrayView<const FName> BundleNames)
```

Передаёт управление CancelUpdateContentInternal с аргументами BundleNames. Сам вызов записан как отдельная инструкция.

AST · строки 4237–4240

```
4239 Вызывает CancelUpdateContentInternal(BundleNames)
```

<a id="sym-231639"></a>

## FDefaultInstallBundleManager::CancelUpdateContentInternal

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 4242 · function

```
bool FDefaultInstallBundleManager::CancelUpdateContentInternal(TArrayView<const FName> InBundleNames)
```

AST · строки 4242–4297

```
4244 Объявляет — bool bCancledRequest = false;
4245 Объявляет — TConstArrayView<FName> BundleNames = InBundleNames;
4246 Объявляет — TArray<FName> CurrBundleNames;
4248 Цикл с условием — while (BundleNames.Num() > 0)
4250   Объявляет — TSet<FName> BundleNamesNext;
4251   Перебор — for (EContentRequestBatch b : TEnumRange<EContentRequestBatch>())
4253     Перебор — for (FContentRequestRef& Request : ContentRequests[b])
4255       Если (!BundleNames.Contains(Request->BundleName))
4256         Переходит к следующей итерации — continue;
4258       Записывает в bCancledRequest значение true
4260       Если (Request->bIsCanceled)
4263         Если (Request->Result != EInstallBundleResult::UserCancelledError)
4265           Записывает в Request->Result значение EInstallBundleResult::UserCancelledError
4267         Переходит к следующей итерации — continue;
4270       Если (Request->Steps.IsValidIndex(Request->iStep))
4272         Объявляет — EContentRequestState State = Request->Steps[Request->iStep];
4273         Если (State == EContentRequestState::UpdatingBundleSources)
4275           Перебор — for (const TPair<FInstallBundleSourceType, TSharedPtr<IInstallBundleSource>>& Pair : BundleSources)
4277             Объявляет — TArray<FName> AdditionalBundles;
4278             Вызывает Pair.Value->CancelBundles(BundleNames, AdditionalBundles)
4279             Вызывает BundleNamesNext.Append(AdditionalBundles)
4284       Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(Request->LogVerbosityOverride, Display, TEXT("Canceling Install Request %s Result: %s"), *Request->BundleName.ToString(), LexToString(EInstallBundleResult::UserCancelledError))
4287       Записывает в Request->bIsCanceled значение true
4288       Записывает в Request->Result значение EInstallBundleResult::UserCancelledError
4292   Записывает в CurrBundleNames значение BundleNamesNext.Array()
4293   Записывает в BundleNames значение CurrBundleNames
4296 Возвращает bCancledRequest
```

<a id="sym-231640"></a>

## FDefaultInstallBundleManager::CancelReleaseContentInternal

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 4299 · function

```
bool FDefaultInstallBundleManager::CancelReleaseContentInternal(TArrayView<const FName> BundleNames)
```

AST · строки 4299–4331

```
4301 Объявляет — bool bCancledRequest = false;
4303 Перебор — for (EContentReleaseRequestBatch iBatch : TEnumRange<EContentReleaseRequestBatch>())
4305   Перебор — for (FContentReleaseRequestRef& Request : ContentReleaseRequests[iBatch])
4307     Если (!BundleNames.Contains(Request->BundleName))
4308       Переходит к следующей итерации — continue;
4310     Записывает в bCancledRequest значение true
4312     Если (Request->bIsCanceled)
4315       Если (Request->Result != EInstallBundleReleaseResult::UserCancelledError)
4317         Записывает в Request->Result значение EInstallBundleReleaseResult::UserCancelledError
4319       Переходит к следующей итерации — continue;
4322     Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(Request->LogVerbosityOverride, Display, TEXT("Canceling Release Request %s Result: %s"), *Request->BundleName.ToString(), LexToString(EInstallBundleResult::UserCancelledError))
4325     Записывает в Request->bIsCanceled значение true
4326     Записывает в Request->Result значение EInstallBundleReleaseResult::UserCancelledError
4330 Возвращает bCancledRequest
```

<a id="sym-231641"></a>

## FDefaultInstallBundleManager::PauseUpdateContent

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 4333 · function

```
void FDefaultInstallBundleManager::PauseUpdateContent(TArrayView<const FName> BundleNames)
```

AST · строки 4333–4339

```
4335 Перебор — for (const TPair<FInstallBundleSourceType, TSharedPtr<IInstallBundleSource>>& Pair : BundleSources)
4337   Вызывает Pair.Value->UserPauseBundles(BundleNames)
```

<a id="sym-231642"></a>

## FDefaultInstallBundleManager::ResumeUpdateContent

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 4341 · function

```
void FDefaultInstallBundleManager::ResumeUpdateContent(TArrayView<const FName> BundleNames)
```

AST · строки 4341–4347

```
4343 Перебор — for (const TPair<FInstallBundleSourceType, TSharedPtr<IInstallBundleSource>>& Pair : BundleSources)
4345   Вызывает Pair.Value->UserResumeBundles(BundleNames)
```

<a id="sym-231643"></a>

## FDefaultInstallBundleManager::RequestPausedBundleCallback

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 4349 · function

```
void FDefaultInstallBundleManager::RequestPausedBundleCallback()
```

Передаёт управление TickPauseStatus с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 4349–4352

```
4351 Вызывает TickPauseStatus(true)
```

<a id="sym-231644"></a>

## FDefaultInstallBundleManager::GetBundleProgress

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 4354 · function

```
TOptional<FInstallBundleProgress> FDefaultInstallBundleManager::GetBundleProgress(FName BundleName) const
```

AST · строки 4354–4491

```
4356 Объявляет — TOptional<FInstallBundleProgress> CombinedStatus;
4358 Объявляет — const FBundleInfo* BundleInfo = BundleInfoMap.Find(BundleName);
4359 Если (BundleInfo == nullptr)
4361   Возвращает CombinedStatus
4365 Объявляет — FContentRequestPtr Request;
4366 Объявляет — EContentRequestBatch Batch = EContentRequestBatch::Count;
4367 Перебор — for (EContentRequestBatch iBatch : TEnumRange<EContentRequestBatch>())
4369   Перебор — for (const FContentRequestRef& QueuedRequest : ContentRequests[iBatch])
4371     Если (QueuedRequest->BundleName == BundleName && !QueuedRequest->bIsCanceled)
4373       Записывает в Request значение QueuedRequest
4374       Записывает в Batch значение iBatch
4375       Выходит из ближайшего цикла или switch — break;
4380 Если (Request == nullptr)
4382   Возвращает CombinedStatus
4385 Вызывает CombinedStatus.Emplace()
4386 Записывает в CombinedStatus->BundleName значение BundleName
4387 Перебор — for (const TPair<FInstallBundleSourceType, EInstallBundlePauseFlags>& Pair : Request->SourcePauseFlags)
4389   Обновляет CombinedStatus->PauseFlags операцией |= с Pair.Value
4392 Если (Batch < EContentRequestBatch::Install)
4394   Записывает в CombinedStatus->Status значение EInstallBundleStatus::Requested
4395   Возвращает CombinedStatus
4398 Вызывает check(Batch < EContentRequestBatch::Count)
4400 Записывает в CombinedStatus->Status значение EInstallBundleStatus::Updating
4402 Если (!Request->Steps.IsValidIndex(Request->iStep))
4404   Возвращает CombinedStatus
4407 Объявляет — EContentRequestState State = Request->Steps[Request->iStep];
4410 Перебор — for (const TPair<FInstallBundleSourceType, TSharedPtr<IInstallBundleSource>>& Pair : BundleSources)
4412   Вызывает CombinedStatus->Stats.Append(Pair.Value->GetBundleUpdateStats(BundleName))
4415 Если (State == EContentRequestState::UpdatingBundleSources && Request->Result == EInstallBundleResult::OK)
4418   Перебор — for (const TPair<FInstallBundleSourceType, TSharedPtr<IInstallBundleSource>>& Pair : BundleSources)
4420     Объявляет — TOptional<FInstallBundleSourceProgress> Progress = Pair.Value->GetBundleProgress(BundleName);
4421     Если (Progress)
4423       Вызывает Request->CachedSourceProgress.Emplace(Pair.Key, MoveTemp(*Progress))
4428   Объявляет — float TotalWeight = 0.0f;
4429   Перебор — for (const TPair<FInstallBundleSourceType, FInstallBundleSourceProgress>& Pair : Request->CachedSourceProgress)
4431     Объявляет — const float SourceWeight = BundleSources.FindChecked(Pair.Key)->GetSourceWeight();
4432     Вызывает check(SourceWeight > 0.0f)
4433     Обновляет TotalWeight операцией += с SourceWeight
4434     Обновляет CombinedStatus->BackgroundDownload_Percent операцией += с SourceWeight * Pair.Value.BackgroundDownload_Percent
4435     Обновляет CombinedStatus->InstallOnly_Percent операцией += с SourceWeight * (Pair.Value.InstallOnly_Percent >= 0 ? Pair.Value.InstallOnly_Percent : Pair.Value.Install_Percent)
4436     Обновляет CombinedStatus->Install_Percent операцией += с SourceWeight * Pair.Value.Install_Percent
4439   Если (TotalWeight > 0.0f)
4441     Обновляет CombinedStatus->BackgroundDownload_Percent операцией /= с TotalWeight
4442     Обновляет CombinedStatus->InstallOnly_Percent операцией /= с TotalWeight
4443     Обновляет CombinedStatus->Install_Percent операцией /= с TotalWeight
4445   Иначе
4448     Записывает в CombinedStatus->BackgroundDownload_Percent значение 1.0f
4449     Записывает в CombinedStatus->InstallOnly_Percent значение 1.0f
4450     Записывает в CombinedStatus->Install_Percent значение 1.0f
4453 Иначе
4453   Если (State > EContentRequestState::UpdatingBundleSources && Request->Result == EInstallBundleResult::OK)
4455     Записывает в CombinedStatus->BackgroundDownload_Percent значение 1.0f
4456     Записывает в CombinedStatus->InstallOnly_Percent значение 1.0f
4457     Записывает в CombinedStatus->Install_Percent значение 1.0f
4464 Если (State >= EContentRequestState::WaitingForShaderCache)
4466   Записывает в CombinedStatus->Status значение EInstallBundleStatus::Finishing
4468   Объявляет — const bool MustWaitForPSOCache = GetMustWaitForPSOCache(*BundleInfo);
4469   Объявляет — const uint32 InitialShaderPrecompiles = GetInitialShaderPrecompiles(*BundleInfo);
4470   Объявляет — const uint32 NumPrecompilesRemaining = FShaderPipelineCache::NumPrecompilesRemaining();
4471   Если (MustWaitForPSOCache && InitialShaderPrecompiles > 0)
4473     Записывает в CombinedStatus->Finishing_Percent значение 1.0f - static_cast<float>(NumPrecompilesRemaining) / InitialShaderPrecompiles
4474     Записывает в CombinedStatus->Finishing_Percent значение FMath::Clamp(CombinedStatus->Finishing_Percent, 0.0f, 1.0f)
4476   Иначе
4478     Записывает в CombinedStatus->Finishing_Percent значение 1.0f
4482 Если (State >= EContentRequestState::Finishing)
4484   Если (!Request->bIsCanceled && Request->Result == EInstallBundleResult::OK && GetBundleStatus(*BundleInfo) == EBundleState::Mounted)
4486     Записывает в CombinedStatus->Status значение EInstallBundleStatus::Ready
4490 Возвращает CombinedStatus
```

<a id="sym-231645"></a>

## FDefaultInstallBundleManager::StartSessionPersistentStatTracking

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 4493 · function

```
void FDefaultInstallBundleManager::StartSessionPersistentStatTracking(const FString & SessionName,const TArray<FName> & RequiredBundles,const FString & ExpectedAnalyticsID,bool bForceResetStatData,const FInstallBundleCombinedContentState * State)
```

AST · строки 4493–4562

```
4495 Вызывает LOG_INSTALL_BUNDLE_MAN(Display, TEXT("Attempting to Start Persistent Stat Tracking -- Session:%s"), *SessionName)
4497 Если (ensureAlwaysMsgf((nullptr != State), TEXT("Default Install Bundle Manager expects to ALWAYS pass a FInstallBundleCombinedContentState into StartSessionPersistentStatTracking! Passed in a nullptr for session %s"), *SessionName))
4499   Вызывает PersistentStats->UpdateForContentState(*State, SessionName)
4502 Объявляет — FInstallBundleSourceType BPSSourceType(TEXT("BuildPatchServices"));
4503 Вызывает check(BPSSourceType.IsValid())
4505 Перебор — for (EContentRequestBatch iBatch : TEnumRange<EContentRequestBatch>())
4507   Перебор — for (const FContentRequestRef& QueuedRequest : ContentRequests[iBatch])
4509     Объявляет — const FName CurrentBundleName = QueuedRequest->BundleName;
4510     Если (RequiredBundles.Contains(CurrentBundleName))
4512       Объявляет — const FInstallBundleContentState* ContentState = (nullptr != State) ? State->IndividualBundleStates.Find(CurrentBundleName) : nullptr;
4513       Если (nullptr != ContentState)
4515         Объявляет — FString BundleContentVersion = ContentState->Version.FindRef(BPSSourceType);
4517         Объявляет — FString PreviousVersionCLString;
4518         Если (!BundleContentVersion.Split(TEXT("CL-"), nullptr, &PreviousVersionCLString, ESearchCase::CaseSensitive))
4520           Записывает в PreviousVersionCLString значение TEXT("Unknown")
4523         Объявляет — FString CurrentVersion = (nullptr != State) ? State->CurrentVersion.FindRef(BPSSourceType) : FString();
4524         Если (CurrentVersion.IsEmpty() && AnalyticsProvider)
4527           Записывает в CurrentVersion значение AnalyticsProvider->GetSessionID()
4530         Объявляет — const FString AnalyticsID = PreviousVersionCLString + TEXT("_to_") + CurrentVersion;
4531         Вызывает StartBundlePersistentStatTracking(QueuedRequest, AnalyticsID)
4533       Иначе
4535         Вызывает LOG_INSTALL_BUNDLE_MAN(Warning, TEXT("Could not start bundle persistent stat tracking with an accurate AnalyticsID! We could not find an entry for it in the IndividualBundleStates even though it was a required bundle to track! Starting with generic Analytics ID to hope for the best!"))
4536         Вызывает StartBundlePersistentStatTracking(QueuedRequest)
4542 Объявляет — const InstallBundleUtil::PersistentStats::FSessionPersistentStats* FoundSessionStat = PersistentStats->GetSessionStat(SessionName);
4545 Если ((nullptr == FoundSessionStat) || !(FoundSessionStat->IsActive()))
4547   Вызывает LOG_INSTALL_BUNDLE_MAN(Display, TEXT("Starting PersistentStat Tracking -- Session:%s"), *SessionName)
4548   Вызывает PersistentStats->StartSessionPersistentStatTracking(SessionName, RequiredBundles, ExpectedAnalyticsID, bForceResetStatData)
4551   Вызывает PersistentStats->StartSessionPersistentStatTimer(SessionName, InstallBundleUtil::PersistentStats::ETimingStatNames::TotalTime_Real)
4554   Вызывает PersistentStats->IncrementSessionPersistentCounter(SessionName, InstallBundleUtil::PersistentStats::ECountStatNames::NumResumedFromLaunch)
4556 Иначе
4558   Вызывает LOG_INSTALL_BUNDLE_MAN(Display, TEXT("NOT Starting PersistentStat Tracking -- Session:%s as it was already active!"), *SessionName)
4560   Вызывает PersistentStats->AddRequiredBundlesForSession(SessionName, RequiredBundles)
```

<a id="sym-231646"></a>

## FDefaultInstallBundleManager::StopSessionPersistentStatTracking

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 4564 · function

```
void FDefaultInstallBundleManager::StopSessionPersistentStatTracking(const FString & SessionName)
```

AST · строки 4564–4568

```
4566 Вызывает LOG_INSTALL_BUNDLE_MAN(Display, TEXT("Stopping PersistentStat Tracking -- Session:%s"), *SessionName)
4567 Вызывает PersistentStats->StopSessionPersistentStatTracking(SessionName)
```

<a id="sym-231647"></a>

## FDefaultInstallBundleManager::StartBundlePersistentStatTracking

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 4570 · function

```
void FDefaultInstallBundleManager::StartBundlePersistentStatTracking(TSharedRef<FContentRequest> ContentRequest,const FString & ExpectedAnalyticsID,bool bForceResetStatData)
```

AST · строки 4570–4588

```
4573 Если (EnumHasAnyFlags(ContentRequest->Flags, EInstallBundleRequestFlags::TrackPersistentBundleStats))
4577   Объявляет — const InstallBundleUtil::PersistentStats::FBundlePersistentStats* FoundBundleStat = PersistentStats->GetBundleStat(ContentRequest->BundleName);
4578   Если ((nullptr == FoundBundleStat) || !FoundBundleStat->IsActive())
4580     Вызывает LOG_INSTALL_BUNDLE_MAN(Display, TEXT("Starting PersistentStat Tracking -- BUNDLE:%s"), *ContentRequest->BundleName.ToString())
4581     Вызывает PersistentStats->StartBundlePersistentStatTracking(ContentRequest->BundleName, ExpectedAnalyticsID, bForceResetStatData)
4583   Иначе
4585     Вызывает LOG_INSTALL_BUNDLE_MAN(Display, TEXT("NOT Starting PersistentStat Tracking -- BUNDLE:%s as it was already started"), *ContentRequest->BundleName.ToString())
```

<a id="sym-231648"></a>

## FDefaultInstallBundleManager::GetDebugText

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 4591 · function

```
void FDefaultInstallBundleManager::GetDebugText(TArray<FString> & Output)
```

AST · строки 4591–4597

```
4593 Перебор — for (const TPair<FInstallBundleSourceType, TSharedPtr<IInstallBundleSource>>& Pair : BundleSources)
4595   Вызывает Pair.Value->GetDebugText(Output)
```

<a id="sym-231649"></a>

## FDefaultInstallBundleManager::StopBundlePersistentStatTracking

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 4600 · function

```
void FDefaultInstallBundleManager::StopBundlePersistentStatTracking(TSharedRef<FContentRequest> ContentRequest)
```

AST · строки 4600–4608

```
4603 Если (EnumHasAnyFlags(ContentRequest->Flags, EInstallBundleRequestFlags::TrackPersistentBundleStats))
4605   Вызывает LOG_INSTALL_BUNDLE_MAN(Display, TEXT("Stopping PersistentStat Tracking -- BUNDLE:%s"), *ContentRequest->BundleName.ToString())
4606   Вызывает PersistentStats->StopBundlePersistentStatTracking(ContentRequest->BundleName)
```

<a id="sym-231650"></a>

## FDefaultInstallBundleManager::PersistentTimingStatsBegin

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 4610 · function

```
void FDefaultInstallBundleManager::PersistentTimingStatsBegin(TSharedRef<FContentRequest> ContentRequest,InstallBundleUtil::PersistentStats::ETimingStatNames TimerStatName)
```

AST · строки 4610–4617

```
4612 Если (EnumHasAnyFlags(ContentRequest->Flags, EInstallBundleRequestFlags::TrackPersistentBundleStats))
4614   Вызывает LOG_INSTALL_BUNDLE_MAN(Display, TEXT("Starting Persistent Timer -- BUNDLE:%s , Timer:%s"), *ContentRequest->BundleName.ToString(), *LexToString(TimerStatName))
4615   Вызывает PersistentStats->StartBundlePersistentStatTimer(ContentRequest->BundleName, TimerStatName)
```

<a id="sym-231651"></a>

## FDefaultInstallBundleManager::PersistentTimingStatsEnd

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 4619 · function

```
void FDefaultInstallBundleManager::PersistentTimingStatsEnd(TSharedRef<FContentRequest> ContentRequest,InstallBundleUtil::PersistentStats::ETimingStatNames TimerStatName)
```

AST · строки 4619–4626

```
4621 Если (EnumHasAnyFlags(ContentRequest->Flags, EInstallBundleRequestFlags::TrackPersistentBundleStats))
4623   Вызывает LOG_INSTALL_BUNDLE_MAN(Display, TEXT("Stopping Persistent Timer -- BUNDLE:%s , Timer:%s"), *ContentRequest->BundleName.ToString(), *LexToString(TimerStatName))
4624   Вызывает PersistentStats->StopBundlePersistentStatTimer(ContentRequest->BundleName, TimerStatName)
```

<a id="sym-231652"></a>

## FDefaultInstallBundleManager::GetModifyableContentRequestFlags

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 4628 · function

```
EInstallBundleRequestFlags FDefaultInstallBundleManager::GetModifyableContentRequestFlags() const
```

AST · строки 4628–4637

```
4630 Объявляет — EInstallBundleRequestFlags Result = EInstallBundleRequestFlags::None;
4631 Перебор — for (const TPair<FInstallBundleSourceType, TSharedPtr<IInstallBundleSource>>& Pair : BundleSources)
4633   Обновляет Result операцией |= с Pair.Value->GetModifyableContentRequestFlags()
4636 Возвращает Result
```

<a id="sym-231653"></a>

## FDefaultInstallBundleManager::UpdateContentRequestFlags

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 4639 · function

```
void FDefaultInstallBundleManager::UpdateContentRequestFlags(TArrayView<const FName> BundleNames,EInstallBundleRequestFlags AddFlags,EInstallBundleRequestFlags RemoveFlags)
```

AST · строки 4639–4646

```
4641 Перебор — for (const TPair<FInstallBundleSourceType, TSharedPtr<IInstallBundleSource>>& Pair : BundleSources)
4643   Объявляет — EInstallBundleRequestFlags AllowedFlags = Pair.Value->GetModifyableContentRequestFlags();
4644   Вызывает Pair.Value->UpdateContentRequestFlags(BundleNames, AddFlags & AllowedFlags, RemoveFlags & AllowedFlags)
```

<a id="sym-231654"></a>

## FDefaultInstallBundleManager::SetCellularPreference

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 4648 · function

```
void FDefaultInstallBundleManager::SetCellularPreference(int32 Value)
```

AST · строки 4648–4654

```
4650 Перебор — for (const TPair<FInstallBundleSourceType, TSharedPtr<IInstallBundleSource>>& Pair : BundleSources)
4652   Вызывает Pair.Value->SetCellularPreference(Value)
```

<a id="sym-231655"></a>

## FDefaultInstallBundleManager::SetLimitedDataPreference

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 4656 · function

```
void FDefaultInstallBundleManager::SetLimitedDataPreference(int32 Value)
```

AST · строки 4656–4662

```
4658 Перебор — for (const TPair<FInstallBundleSourceType, TSharedPtr<IInstallBundleSource>>& Pair : BundleSources)
4660   Вызывает Pair.Value->SetLimitedDataPreference(Value)
```

<a id="sym-231656"></a>

## FDefaultInstallBundleManager::SetCacheSize

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 4664 · function

```
void FDefaultInstallBundleManager::SetCacheSize(FName CacheName,uint64 CacheSize)
```

AST · строки 4664–4670

```
4666 Если (ensureMsgf(!BundleCaches.Contains(CacheName), TEXT("FDefaultInstallBundleManager::SetCacheSize is only supported prior to initialization, for now")))
4668   Вызывает BundleCacheSizeOverrides.Add(CacheName, CacheSize)
```

<a id="sym-231657"></a>

## FDefaultInstallBundleManager::StartPatchCheck

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 4672 · function

```
void FDefaultInstallBundleManager::StartPatchCheck()
```

AST · строки 4672–4680

```
4674 Если (bIsCheckingForPatch)
4675   Завершает вызов без значения
4677 Записывает в bIsCheckingForPatch значение true
4679 Вызывает StartClientPatchCheck()
```

<a id="sym-231658"></a>

## FDefaultInstallBundleManager::AddEnvironmentWantsPatchCheckBackCompatDelegate

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 4682 · function

```
void FDefaultInstallBundleManager::AddEnvironmentWantsPatchCheckBackCompatDelegate(FName Tag,FInstallBundleManagerEnvironmentWantsPatchCheck Delegate)
```

AST · строки 4682–4685

```
4684 Вызывает FPatchCheck::Get().AddEnvironmentWantsPatchCheckBackCompatDelegate(Tag, Delegate)
```

<a id="sym-231659"></a>

## FDefaultInstallBundleManager::RemoveEnvironmentWantsPatchCheckBackCompatDelegate

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 4687 · function

```
void FDefaultInstallBundleManager::RemoveEnvironmentWantsPatchCheckBackCompatDelegate(FName Tag)
```

AST · строки 4687–4690

```
4689 Вызывает FPatchCheck::Get().RemoveEnvironmentWantsPatchCheckBackCompatDelegate(Tag)
```

<a id="sym-231660"></a>

## FDefaultInstallBundleManager::SupportsEarlyStartupPatching

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 4692 · function

```
bool FDefaultInstallBundleManager::SupportsEarlyStartupPatching() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4692–4695

```
4694 Возвращает false
```

<a id="sym-231661"></a>

## FDefaultInstallBundleManager::IsNullInterface

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 4697 · function

```
bool FDefaultInstallBundleManager::IsNullInterface() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4697–4700

```
4699 Возвращает false
```

<a id="sym-231662"></a>

## FDefaultInstallBundleManager::SetErrorSimulationCommands

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 4702 · function

```
void FDefaultInstallBundleManager::SetErrorSimulationCommands(const FString & CommandLine)
```

AST · строки 4702–4715

```
4704 Ветка препроцессора — #if INSTALL_BUNDLE_ALLOW_ERROR_SIMULATION
4705   Если (FParse::Param(*CommandLine, TEXT("SimulateClientNotLatest")))
4706     Записывает в bSimulateClientNotLatest значение true
4707   Если (FParse::Param(*CommandLine, TEXT("SimulateContentNotLatest")))
4708     Записывает в bSimulateContentNotLatest значение true
4711 Перебор — for (const TPair<FInstallBundleSourceType, TSharedPtr<IInstallBundleSource>>& Pair : BundleSources)
4713   Вызывает Pair.Value->SetErrorSimulationCommands(CommandLine)
```

<a id="sym-231663"></a>

## FDefaultInstallBundleManager::SetCommandLineOverrides

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 4717 · function

```
void FDefaultInstallBundleManager::SetCommandLineOverrides(const FString & CommandLine)
```

AST · строки 4717–4721

```
4719 Если (FParse::Param(*CommandLine, TEXT("bDebugCommand_SkipPatchCheck")) || FParse::Param(*CommandLine, TEXT("SkipPatchCheck")))
4720   Записывает в bOverrideCommand_SkipPatchCheck значение true
```

<a id="sym-231664"></a>

## FDefaultInstallBundleManager::GetAnalyticsProvider

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 4723 · function

```
TSharedPtr<IAnalyticsProviderET> FDefaultInstallBundleManager::GetAnalyticsProvider() const
```

AST · строки 4723–4726

```
4725 Возвращает AnalyticsProvider
```

<a id="sym-231665"></a>

## FDefaultInstallBundleManager::Init_DefaultBundleSources

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 4728 · function

```
EInstallBundleManagerInitResult FDefaultInstallBundleManager::Init_DefaultBundleSources()
```

AST · строки 4728–4781

```
4730 Объявляет — TArray<FString> ConfgSources;
4731 Объявляет — TMap<FString, FString> ConfigFallbackSources;
4732 Если (!InstallBundleUtil::GetConfiguredBundleSources(ConfgSources, ConfigFallbackSources))
4734   Возвращает EInstallBundleManagerInitResult::ConfigurationError
4737 Вызывает BundleSourceFallbacks.Empty(ConfigFallbackSources.Num())
4738 Перебор — for (const TPair<FString, FString>& ConfigFallback : ConfigFallbackSources)
4740   Объявляет — FInstallBundleSourceType Key(ConfigFallback.Key);
4741   Объявляет — FInstallBundleSourceType Value(ConfigFallback.Value);
4742   Если (!Key.IsValid() || !Value.IsValid())
4744     Вызывает ensureAlwaysMsgf(false, TEXT("Malformed entry in InstallBundleManager.FallbackBundleSources"))
4745     Возвращает EInstallBundleManagerInitResult::ConfigurationError
4748   Вызывает BundleSourceFallbacks.Add(Key, Value)
4751 Объявляет — TArray<FInstallBundleSourceType> SourcesToCreate;
4752 Вызывает SourcesToCreate.Reserve(ConfgSources.Num())
4753 Перебор — for (const FString& ConfigSource : ConfgSources)
4755   Объявляет — FInstallBundleSourceType SourceType(ConfigSource);
4756   Если (SourceType.IsValid())
4758     Вызывает SourcesToCreate.Add(SourceType)
4760   Иначе
4762     Вызывает ensureAlwaysMsgf(false, TEXT("Malformed entry in InstallBundleManager.BundleSources"))
4763     Возвращает EInstallBundleManagerInitResult::ConfigurationError
4767 Вызывает BundleSources.Empty(SourcesToCreate.Num())
4768 Объявляет — EInstallBundleManagerInitResult Result = Init_TryCreateBundleSources(SourcesToCreate);
4769 Если (Result != EInstallBundleManagerInitResult::OK)
4771   Возвращает Result
4774 Если (BundleSources.Num() == 0)
4776   Вызывает ensureAlwaysMsgf(false, TEXT("No Bundle Sources specified"))
4777   Возвращает EInstallBundleManagerInitResult::ConfigurationError
4780 Возвращает EInstallBundleManagerInitResult::OK
```

<a id="sym-231666"></a>

## FDefaultInstallBundleManager::Init_TryCreateBundleSources

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 4783 · function

```
EInstallBundleManagerInitResult FDefaultInstallBundleManager::Init_TryCreateBundleSources(TArray<FInstallBundleSourceType> SourcesToCreate,TArray<TSharedPtr<IInstallBundleSource>> * OutNewSources)
```

AST · строки 4783–4916

```
4786 Цикл — for (int i = 0; i < SourcesToCreate.Num(); ++i)
4788   Объявляет — FInstallBundleSourceType SourceType = SourcesToCreate[i];
4789   Вызывает check(SourceType.IsValid())
4791   Объявляет — TSharedPtr<IInstallBundleSource> Source = BundleSources.FindRef(SourceType);
4792   Если (!Source)
4794     Записывает в Source значение InstallBundleSourceFactory(SourceType)
4795     Если (Source == nullptr)
4797       Вызывает ensureAlwaysMsgf(false, TEXT("Failed to create bundle source %s"), LexToString(SourceType))
4798       Возвращает EInstallBundleManagerInitResult::ConfigurationError
4801     Объявляет — FInstallBundleSourceInitInfo InitInfo = Source->Init(StatsMap, AnalyticsProvider, PersistentStats);
4802     Если (InitInfo.Result == EInstallBundleManagerInitResult::OK)
4804       Вызывает check(SourceType == Source->GetSourceType())
4805       Вызывает Source->SetErrorSimulationCommands(FCommandLine::Get())
4806       Если (Source->SupportsReportingDelegate())
4808         Вызывает Source->SetReportingDelegate(FInstallBundleReportingDelegate::CreateLambda([this, WeakSource = Source.ToWeakPtr()](FInstallBundleReport BundleReport) { checkf(IsInGameThread(), TEXT("ReportingDelegate may only be called on game thread")); TSharedPtr<IInstallBundleSource> PinnedSource = WeakSource.Pin(); if (PinnedSource.IsValid()) { FInstallBundleSourceReport& PersistentSourceReport = PersistentState.FindOrAddBundleSourceReport(PinnedSource->GetSourceType()); FInstallBundleReport& PersistentReport = PersistentSourceReport.FindOrAddBundleReport(BundleReport.BundleName); const int32 PersistentIndex = PersistentReport.State.IsSet() ? PersistentReport.State->GetIndex() : -1; const int32 NewIndex = BundleReport.State.IsSet() ? BundleReport.State->GetIndex() : -1; if (PersistentIndex != NewIndex) { LOG_INSTALL_BUNDLE_MAN(Verbose, TEXT("InstallBundleManager: bundle %s changed type index from %d to %d"), *BundleReport.BundleName.ToString(), PersistentIndex, NewIndex); } // We blindly copy what comes in if there is no state set yet in the persistent data if (!PersistentReport.State.IsSet()) { PersistentReport = BundleReport; bPersistentStateDirty = true; } // Otherwise, if the persistent state is not set to FStateUpdated, we take whatever came in, but we add the difference // in total to compensate for a source potentially reporting less than what was truly needed else if (!PersistentReport.State->IsType<FInstallBundleReport::FStateUpdated>()) { const uint64 TotalPersistent = PersistentReport.TotalDownloadSize(); const uint64 TotalNew = BundleReport.TotalDownloadSize(); if (TotalNew <= TotalPersistent) { if (const uint64 Discrepancy = TotalPersistent - TotalNew) { BundleReport.AddDiscrepancy(Discrepancy); } } PersistentReport = BundleReport; bPersistentStateDirty = true; } } }))
4851       Если (Source->SupportsBundleRequestEventDelegates())
4853         Вызывает Source->SetBundleRequestStartedDelegate(FInstallBundleRequestStartedDelegate::CreateLambda([this, WeakSource = Source.ToWeakPtr()] (const FName& BundleName, const FString& ManifestName, const FString& ManifestPath, const FString& ManifestVersion) { for (EContentRequestBatch b : TEnumRange<EContentRequestBatch>()) { for (const FContentRequestRef& Request : ContentRequests[b]) { if (Request->bShouldSendAnalytics && Request->BundleName.IsEqual(BundleName)) { InstallBundleManagerAnalytics::FireEvent_BundleRequestStartedDetailed(AnalyticsProvider.Get(), Request->BundleName.ToString(), ManifestName, ManifestPath, ManifestVersion); return; } } } }))
4875         Вызывает Source->SetBundleRequestCompletedDelegate(FInstallBundleRequestCompletedDelegate::CreateLambda([this, WeakSource = Source.ToWeakPtr()] (const FName& BundleName, const FBundleRequestCompleteInfo& AnalyticInfo) { // Save for later complete event firing BundleRequestCompleteInfoMap.Emplace(BundleName, AnalyticInfo); }))
4883       Вызывает BundleSources.Add(SourceType, Source)
4884       Если (OutNewSources)
4886         Вызывает OutNewSources->Add(Source)
4889     Иначе
4889       Если (!InitInfo.bShouldUseFallbackSource)
4891         Вызывает ensureAlwaysMsgf(false, TEXT("Failed to init bundle source %s"), LexToString(SourceType))
4892         Возвращает InitInfo.Result
4894       Иначе
4896         Объявляет — FInstallBundleSourceType FallbackSourceType = FindFallbackSource(SourceType);
4897         Если (FallbackSourceType == Source->GetSourceType())
4899           Вызывает ensureAlwaysMsgf(false, TEXT("Failed to init bundle source %s"), LexToString(SourceType))
4900           Возвращает InitInfo.Result
4903         Вызывает LOG_INSTALL_BUNDLE_MAN(Display, TEXT("Failed to init bundle source %s, falling back to %s"), LexToString(Source->GetSourceType()), LexToString(FallbackSourceType))
4905         Если (!SourcesToCreate.Contains(FallbackSourceType))
4907           Вызывает SourcesToCreate.Add(FallbackSourceType)
4910         Вызывает BundleSourcesToDelete.Add(MoveTemp(Source))
4915 Возвращает EInstallBundleManagerInitResult::OK
```

<a id="sym-231667"></a>

## FDefaultInstallBundleManager::Init_TryCreateBundleSources::__anon3325979f2202

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 4809 · function

```
FDefaultInstallBundleManager::Init_TryCreateBundleSources::__anon3325979f2202(FInstallBundleReport BundleReport)
```

Лямбда AST · строки 4809–4849

```
4808 Захват лямбды — [this, WeakSource = Source.ToWeakPtr()]
4810 Вызывает checkf(IsInGameThread(), TEXT("ReportingDelegate may only be called on game thread"))
4811 Объявляет — TSharedPtr<IInstallBundleSource> PinnedSource = WeakSource.Pin();
4812 Если (PinnedSource.IsValid())
4814   Объявляет — FInstallBundleSourceReport& PersistentSourceReport = PersistentState.FindOrAddBundleSourceReport(PinnedSource->GetSourceType());
4815   Объявляет — FInstallBundleReport& PersistentReport = PersistentSourceReport.FindOrAddBundleReport(BundleReport.BundleName);
4817   Объявляет — const int32 PersistentIndex = PersistentReport.State.IsSet() ? PersistentReport.State->GetIndex() : -1;
4818   Объявляет — const int32 NewIndex = BundleReport.State.IsSet() ? BundleReport.State->GetIndex() : -1;
4820   Если (PersistentIndex != NewIndex)
4822     Вызывает LOG_INSTALL_BUNDLE_MAN(Verbose, TEXT("InstallBundleManager: bundle %s changed type index from %d to %d"), *BundleReport.BundleName.ToString(), PersistentIndex, NewIndex)
4826   Если (!PersistentReport.State.IsSet())
4828     Записывает в PersistentReport значение BundleReport
4829     Записывает в bPersistentStateDirty значение true
4833   Иначе
4833     Если (!PersistentReport.State->IsType<FInstallBundleReport::FStateUpdated>())
4835       Объявляет — const uint64 TotalPersistent = PersistentReport.TotalDownloadSize();
4836       Объявляет — const uint64 TotalNew = BundleReport.TotalDownloadSize();
4837       Если (TotalNew <= TotalPersistent)
4839         Если (const uint64 Discrepancy = TotalPersistent - TotalNew)
4841           Вызывает BundleReport.AddDiscrepancy(Discrepancy)
4844       Записывает в PersistentReport значение BundleReport
4845       Записывает в bPersistentStateDirty значение true
```

<a id="sym-231668"></a>

## FDefaultInstallBundleManager::Init_TryCreateBundleSources::__anon3325979f2302

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 4858 · function

```
FDefaultInstallBundleManager::Init_TryCreateBundleSources::__anon3325979f2302(const FName& BundleName, const FString& ManifestName, const FString& ManifestPath, const FString& ManifestVersion)
```

Лямбда AST · строки 4858–4874

```
4853 Захват лямбды — [this, WeakSource = Source.ToWeakPtr()]
4859 Перебор — for (EContentRequestBatch b : TEnumRange<EContentRequestBatch>())
4861   Перебор — for (const FContentRequestRef& Request : ContentRequests[b])
4863     Если (Request->bShouldSendAnalytics && Request->BundleName.IsEqual(BundleName))
4865       Вызывает InstallBundleManagerAnalytics::FireEvent_BundleRequestStartedDetailed(AnalyticsProvider.Get(), Request->BundleName.ToString(), ManifestName, ManifestPath, ManifestVersion)
4870       Завершает вызов без значения
```

<a id="sym-231669"></a>

## FDefaultInstallBundleManager::Init_TryCreateBundleSources::__anon3325979f2402

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 4878 · function

```
FDefaultInstallBundleManager::Init_TryCreateBundleSources::__anon3325979f2402(const FName& BundleName, const FBundleRequestCompleteInfo& AnalyticInfo)
```

Лямбда AST · строки 4878–4881

```
4875 Захват лямбды — [this, WeakSource = Source.ToWeakPtr()]
4880 Вызывает BundleRequestCompleteInfoMap.Emplace(BundleName, AnalyticInfo)
```

<a id="sym-231670"></a>

## FDefaultInstallBundleManager::OnChunkDownloadMetrics

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 4918 · function

```
void FDefaultInstallBundleManager::OnChunkDownloadMetrics(FInstallBundleChunkDownloadInfo ChunkDownloadInfo)
```

AST · строки 4918–4928

```
4920 Если (auto ChunkDownloadInfos = ChunkDownloadInfoMap.Find(ChunkDownloadInfo.BundleName))
4922   Вызывает ChunkDownloadInfos->Add(ChunkDownloadInfo)
4924 Иначе
4926   Вызывает ChunkDownloadInfoMap.Add(ChunkDownloadInfo.BundleName, TArray<FInstallBundleChunkDownloadInfo>{ChunkDownloadInfo})
```

<a id="sym-231671"></a>

## FDefaultInstallBundleManager::FindFallbackSource

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 4930 · function

```
FInstallBundleSourceType FDefaultInstallBundleManager::FindFallbackSource(FInstallBundleSourceType SourceType)
```

AST · строки 4930–4955

```
4933 Объявляет — FInstallBundleSourceType FallbackSourceType = SourceType;
4934 Цикл — for (;;)
4936   Объявляет — FInstallBundleSourceType FallbackSourceTypeNext = GetBundleSourceFallback(FallbackSourceType);
4939   Если (FallbackSourceTypeNext == FallbackSourceType)
4940     Выходит из ближайшего цикла или switch — break;
4942   Записывает в FallbackSourceType значение FallbackSourceTypeNext
4945   Объявляет — bool bFallbackSourceWasReplaced = BundleSourcesToDelete.ContainsByPredicate([FallbackSourceType](const TSharedPtr<IInstallBundleSource>& ReplacedSource) { return ReplacedSource->GetSourceType() == FallbackSourceType; });
4950   Если (!bFallbackSourceWasReplaced)
4951     Выходит из ближайшего цикла или switch — break;
4954 Возвращает FallbackSourceType
```

<a id="sym-231672"></a>

## FDefaultInstallBundleManager::FindFallbackSource::__anon3325979f2502

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 4946 · function

```
FDefaultInstallBundleManager::FindFallbackSource::__anon3325979f2502(const TSharedPtr<IInstallBundleSource>& ReplacedSource)
```

Лямбда AST · строки 4946–4948

```
4945 Захват лямбды — [FallbackSourceType]
4947 Возвращает ReplacedSource->GetSourceType() == FallbackSourceType
```

<a id="sym-231673"></a>

## FDefaultInstallBundleManager::AsyncInit_InitBundleSources

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 4957 · function

```
void FDefaultInstallBundleManager::AsyncInit_InitBundleSources()
```

AST · строки 4957–4985

```
4959 Вызывает LOG_INSTALL_BUNDLE_MAN(Display, TEXT("Initializing all bundle sources..."))
4961 Вызывает check(BundleSources.Num())
4964 Объявляет — TArray<TSharedPtr<IInstallBundleSource>> BundleSourcesToInit;
4965 Вызывает BundleSources.GenerateValueArray(BundleSourcesToInit)
4967 Записывает в InitStepResult значение EAsyncInitStepResult::Waiting
4969 Вызывает BundleSourceInitResults.Empty(BundleSourcesToInit.Num())
4970 Перебор — for (TSharedPtr<IInstallBundleSource>& Source : BundleSourcesToInit)
4972   Если (Source->GetInitState() == EInstallBundleManagerInitState::Succeeded)
4973     Переходит к следующей итерации — continue;
4975   Вызывает BundleSourceInitResults.Add(Source->GetSourceType())
4978 Перебор — for (TSharedPtr<IInstallBundleSource>& Source : BundleSourcesToInit)
4980   Если (Source->GetInitState() == EInstallBundleManagerInitState::Succeeded)
4981     Переходит к следующей итерации — continue;
4983   Вызывает Source->AsyncInit(FInstallBundleSourceInitDelegate::CreateRaw(this, &FDefaultInstallBundleManager::AsyncInit_OnBundleSourceInitComplete))
```

<a id="sym-231674"></a>

## FDefaultInstallBundleManager::AsyncInit_OnBundleSourceInitComplete

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 4987 · function

```
void FDefaultInstallBundleManager::AsyncInit_OnBundleSourceInitComplete(TSharedRef<IInstallBundleSource> Source,FInstallBundleSourceAsyncInitInfo InInitInfo)
```

AST · строки 4987–5081

```
4989 Объявляет — const FInstallBundleSourceAsyncInitInfo& InitInfo = BundleSourceInitResults.FindChecked(Source->GetSourceType()).Emplace(MoveTemp(InInitInfo));
4991 Если (InitInfo.Result != EInstallBundleManagerInitResult::OK && InitInfo.bShouldUseFallbackSource)
4994   Объявляет — FInstallBundleSourceType FallbackSourceType = FindFallbackSource(Source->GetSourceType());
4995   Если (FallbackSourceType != Source->GetSourceType())
4997     Вызывает LOG_INSTALL_BUNDLE_MAN(Display, TEXT("Failed to init bundle source %s, falling back to %s"), LexToString(Source->GetSourceType()), LexToString(FallbackSourceType))
5000     Вызывает BundleSourcesToDelete.Emplace(MoveTemp(BundleSources.FindChecked(Source->GetSourceType())))
5001     Вызывает BundleSources.Remove(Source->GetSourceType())
5002     Вызывает BundleSourceInitResults.Remove(Source->GetSourceType())
5004     Объявляет — TArray<TSharedPtr<IInstallBundleSource>> NewFallbackSources;
5005     Объявляет — EInstallBundleManagerInitResult CreateResult = Init_TryCreateBundleSources({ FallbackSourceType }, &NewFallbackSources);
5006     Если (CreateResult == EInstallBundleManagerInitResult::OK)
5008       Перебор — for (const TSharedPtr<IInstallBundleSource>& NewFallbackSource : NewFallbackSources)
5010         Вызывает BundleSourceInitResults.Add(NewFallbackSource->GetSourceType())
5011         Вызывает NewFallbackSource->AsyncInit(FInstallBundleSourceInitDelegate::CreateRaw(this, &FDefaultInstallBundleManager::AsyncInit_OnBundleSourceInitComplete))
5014     Иначе
5016       Записывает в bUnrecoverableInitError значение true
5017       Записывает в InitResult значение CreateResult
5022 Объявляет — bool bHasInitializedAllSources = true;
5023 Перебор — for (const TPair<FInstallBundleSourceType, TOptional<FInstallBundleSourceAsyncInitInfo>>& Pair : BundleSourceInitResults)
5025   Если (!Pair.Value)
5027     Записывает в bHasInitializedAllSources значение false
5028     Выходит из ближайшего цикла или switch — break;
5032 Если (bHasInitializedAllSources)
5034   Ветка препроцессора — #if DO_CHECK
5035     Перебор — for (const TPair<FInstallBundleSourceType, TSharedPtr<IInstallBundleSource>>& Pair : BundleSources)
5037       Вызывает check(Pair.Value->GetInitState() != EInstallBundleManagerInitState::NotInitialized)
5041   Вызывает LOG_INSTALL_BUNDLE_MAN(Display, TEXT("All bundle sources done initializing"))
5043   Если (bUnrecoverableInitError)
5045     Если (InitResult == EInstallBundleManagerInitResult::OK)
5048       Записывает в InitResult значение EInstallBundleManagerInitResult::ConfigurationError
5051   Иначе
5053     Перебор — for (const TPair<FInstallBundleSourceType, TOptional<FInstallBundleSourceAsyncInitInfo>>& Pair : BundleSourceInitResults)
5055       Если (Pair.Value->Result != EInstallBundleManagerInitResult::OK)
5057         Записывает в InitResult значение Pair.Value->Result
5058         Выходит из ближайшего цикла или switch — break;
5064   Вызывает BundleSourceInitResults.Empty()
5066   Если (bUnrecoverableInitError || (InitResult != EInstallBundleManagerInitResult::BuildMetaDataDownloadError && InitResult != EInstallBundleManagerInitResult::RemoteBuildMetaDataNotFound))
5070     Записывает в InitStepResult значение EAsyncInitStepResult::Done
5072   Иначе
5076     Записывает в AsyncInit_PatchCheckHandle значение FPatchCheck::Get().GetOnComplete().AddRaw( this, &FDefaultInstallBundleManager::AsyncInit_OnQueryBundleInfoComplete_HandleClientPatchCheck)
5078     Вызывает FPatchCheck::Get().StartPatchCheck()
```

<a id="sym-231675"></a>

## FDefaultInstallBundleManager::AsyncInit_OnQueryBundleInfoComplete_HandleClientPatchCheck

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 5083 · function

```
void FDefaultInstallBundleManager::AsyncInit_OnQueryBundleInfoComplete_HandleClientPatchCheck(EPatchCheckResult Result)
```

AST · строки 5083–5101

```
5085 Вызывает FPatchCheck::Get().GetOnComplete().Remove(AsyncInit_PatchCheckHandle)
5086 Вызывает AsyncInit_PatchCheckHandle.Reset()
5088 Ветка препроцессора — #if INSTALL_BUNDLE_ALLOW_ERROR_SIMULATION
5089   Если (bSimulateClientNotLatest)
5091     Записывает в Result значение EPatchCheckResult::PatchRequired
5095 Если (Result == EPatchCheckResult::PatchRequired)
5097   Записывает в InitResult значение EInstallBundleManagerInitResult::ClientPatchRequiredError
5100 Записывает в InitStepResult значение EAsyncInitStepResult::Done
```

<a id="sym-231676"></a>

## FDefaultInstallBundleManager::AsyncInit_InitBundleCaches

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 5103 · function

```
void FDefaultInstallBundleManager::AsyncInit_InitBundleCaches()
```

AST · строки 5103–5239

```
5105 Объявляет — TArray<FString> ConfigBundleCaches;
5106 Если (0 == GConfig->GetArray(TEXT("InstallBundleManager.BundleCaches"), TEXT("BundleCaches"), ConfigBundleCaches, GInstallBundleIni))
5108   Записывает в InitStepResult значение EAsyncInitStepResult::Done
5109   Завершает вызов без значения
5112 Объявляет — TArray<FString> ConfigBundleSourceCaches;
5113 Если (0 == GConfig->GetArray(TEXT("InstallBundleManager.BundleCaches"), TEXT("BundleSourceCaches"), ConfigBundleSourceCaches, GInstallBundleIni))
5115   Записывает в InitStepResult значение EAsyncInitStepResult::Done
5116   Завершает вызов без значения
5119 Объявляет — const TCHAR* PropertyName = TEXT("Name=");
5120 Объявляет — const TCHAR* PropertySize = TEXT("Size=");
5122 Объявляет — TMap<FName, FInstallBundleCacheInitInfo> BundleCacheInitInfo;
5123 Перебор — for (FString& Mapping : ConfigBundleCaches)
5126   Вызывает Mapping.TrimStartAndEndInline()
5127   Вызывает Mapping.ReplaceInline(TEXT("("), TEXT(""))
5128   Вызывает Mapping.ReplaceInline(TEXT(")"), TEXT(""))
5130   Объявляет — FName CacheName;
5131   Объявляет — uint64 CacheSize = 0;
5132   Если (!FParse::Value(*Mapping, PropertyName, CacheName) || !FParse::Value(*Mapping, PropertySize, CacheSize))
5135     Вызывает ensureAlwaysMsgf(false, TEXT("Malformed entry in InstallBundleManager.BundleCaches"))
5136     Записывает в InitResult значение EInstallBundleManagerInitResult::ConfigurationError
5137     Завершает вызов без значения
5140   Если (BundleCacheInitInfo.Contains(CacheName))
5142     Вызывает ensureAlwaysMsgf(false, TEXT("Malformed entry in InstallBundleManager.BundleCaches"))
5143     Записывает в InitResult значение EInstallBundleManagerInitResult::ConfigurationError
5144     Завершает вызов без значения
5147   Объявляет — FInstallBundleCacheInitInfo& InitInfo = BundleCacheInitInfo.Emplace(CacheName);
5148   Записывает в InitInfo.CacheName значение CacheName
5149   Записывает в InitInfo.Size значение CacheSize
5153 Перебор — for (const TPair<FName, uint64>& BundleCacheSizeOverride : BundleCacheSizeOverrides)
5155   Объявляет — FInstallBundleCacheInitInfo* InitInfo = BundleCacheInitInfo.Find(BundleCacheSizeOverride.Key);
5156   Если (ensureMsgf(InitInfo, TEXT("Size override cannot be applied on cache '%s' because it doesn't exist"), *BundleCacheSizeOverride.Key.ToString()))
5158     Записывает в InitInfo->Size значение BundleCacheSizeOverride.Value
5164 Объявляет — FString Mapping;
5165 Если (FParse::Value(FCommandLine::Get(), TEXT("InstallBundleCacheSize"), Mapping, false))
5167   Вызывает Mapping.ReplaceInline(TEXT("("), TEXT(""))
5168   Вызывает Mapping.ReplaceInline(TEXT(")"), TEXT(""))
5170   Объявляет — FName CacheName;
5171   Объявляет — uint64 CacheSize = 0;
5172   Если (!FParse::Value(*Mapping, PropertyName, CacheName) || !FParse::Value(*Mapping, PropertySize, CacheSize))
5175     Вызывает ensureAlwaysMsgf(false, TEXT("Malformed entry from command line %s"), *Mapping)
5176     Записывает в InitResult значение EInstallBundleManagerInitResult::ConfigurationError
5177     Завершает вызов без значения
5180   Объявляет — FInstallBundleCacheInitInfo* InitInfo = BundleCacheInitInfo.Find(CacheName);
5181   Если (InitInfo == nullptr)
5183     Вызывает ensureAlwaysMsgf(false, TEXT("No cache entry found for command line %s"), *Mapping)
5184     Записывает в InitResult значение EInstallBundleManagerInitResult::ConfigurationError
5185     Завершает вызов без значения
5188   Записывает в InitInfo->Size значение CacheSize
5192 Объявляет — TSet<FInstallBundleSourceType> UniqueSources;
5193 Перебор — for (FString& Mapping : ConfigBundleSourceCaches)
5196   Вызывает Mapping.TrimStartAndEndInline()
5197   Вызывает Mapping.ReplaceInline(TEXT("("), TEXT(""))
5198   Вызывает Mapping.ReplaceInline(TEXT(")"), TEXT(""))
5200   Объявляет — TArray<FString> Tokens;
5201   Если (2 != Mapping.ParseIntoArrayWS(Tokens, TEXT(",")))
5203     Вызывает ensureAlwaysMsgf(false, TEXT("Malformed entry in InstallBundleManager.BundleCaches"))
5204     Записывает в InitResult значение EInstallBundleManagerInitResult::ConfigurationError
5207   Объявляет — FInstallBundleSourceType Source(Tokens[0]);
5208   Объявляет — FName CacheName = *Tokens[1];
5210   Объявляет — FInstallBundleCacheInitInfo* InitInfo = BundleCacheInitInfo.Find(CacheName);
5211   Если (!Source.IsValid() || InitInfo == nullptr)
5213     Вызывает ensureAlwaysMsgf(false, TEXT("Malformed entry in InstallBundleManager.BundleCaches"))
5214     Записывает в InitResult значение EInstallBundleManagerInitResult::ConfigurationError
5215     Завершает вызов без значения
5218   Если (UniqueSources.Contains(Source))
5220     Вызывает ensureAlwaysMsgf(false, TEXT("An install bundle source may only map to one bundle cache!"))
5221     Записывает в InitResult значение EInstallBundleManagerInitResult::ConfigurationError
5222     Завершает вызов без значения
5225   Вызывает UniqueSources.Add(Source)
5228   Если (!BundleCaches.Contains(CacheName))
5230     Вызывает BundleCaches.Emplace(CacheName, MakeShared<FInstallBundleCache>())->Init(MoveTemp(*InitInfo))
5233   Вызывает BundleSourceCaches.Add(Source, CacheName)
5235   Вызывает LOG_INSTALL_BUNDLE_MAN(Display, TEXT("Using Bundle Cache %s for Bundle Source %s"), *CacheName.ToString(), LexToString(Source))
5238 Записывает в InitStepResult значение EAsyncInitStepResult::Done
```

<a id="sym-231677"></a>

## FDefaultInstallBundleManager::AsyncInit_InitPersistentReportCache

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 5241 · function

```
void FDefaultInstallBundleManager::AsyncInit_InitPersistentReportCache()
```

AST · строки 5241–5250

```
5243 Вызывает LOG_INSTALL_BUNDLE_MAN(Display, TEXT("Initializing persistent report cache..."))
5244 Записывает в InitStepResult значение EAsyncInitStepResult::Waiting
5245 Вызывает PersistentStateCache.Load(FInstallManagerBundleReportCacheDoneLoadingDelegate::CreateLambda([this]() { LOG_INSTALL_BUNDLE_MAN(Display, TEXT("Persistent report cache context set to [%s]"), *PersistentState.ContextName.ToString()); PersistentState = PersistentStateCache.GetReport(); InitStepResult = EAsyncInitStepResult::Done; }))
```

<a id="sym-231678"></a>

## FDefaultInstallBundleManager::AsyncInit_InitPersistentReportCache::__anon3325979f2602

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 5245 · function

```
FDefaultInstallBundleManager::AsyncInit_InitPersistentReportCache::__anon3325979f2602()
```

Лямбда AST · строки 5245–5249

```
5245 Захват лямбды — [this]
5246 Вызывает LOG_INSTALL_BUNDLE_MAN(Display, TEXT("Persistent report cache context set to [%s]"), *PersistentState.ContextName.ToString())
5247 Записывает в PersistentState значение PersistentStateCache.GetReport()
5248 Записывает в InitStepResult значение EAsyncInitStepResult::Done
```

<a id="sym-231679"></a>

## FDefaultInstallBundleManager::AsyncInit_QueryBundleInfo

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 5252 · function

```
void FDefaultInstallBundleManager::AsyncInit_QueryBundleInfo()
```

AST · строки 5252–5265

```
5254 Вызывает LOG_INSTALL_BUNDLE_MAN(Display, TEXT("Querying bundle sources for bundle info..."))
5256 Вызывает check(BundleSources.Num())
5258 Записывает в InitStepResult значение EAsyncInitStepResult::Waiting
5260 Вызывает BundleSourceBundleInfoQueryResults.Empty(BundleSources.Num())
5261 Перебор — for (const TPair<FInstallBundleSourceType, TSharedPtr<IInstallBundleSource>>& Pair : BundleSources)
5263   Вызывает Pair.Value->AsyncInit_QueryBundleInfo(FInstallBundleSourceQueryBundleInfoDelegate::CreateRaw(this, &FDefaultInstallBundleManager::AsyncInit_OnQueryBundleInfoComplete))
```

<a id="sym-231680"></a>

## FDefaultInstallBundleManager::AsyncInit_OnQueryBundleInfoComplete

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 5267 · function

```
void FDefaultInstallBundleManager::AsyncInit_OnQueryBundleInfoComplete(TSharedRef<IInstallBundleSource> InSource,FInstallBundleSourceBundleInfoQueryResult InResult)
```

AST с фрагментами · строки 5267–5412

```
5269 Вызывает BundleSourceBundleInfoQueryResults.Add(InSource->GetSourceType(), MoveTemp(InResult))
5271 Если (BundleSourceBundleInfoQueryResults.Num() != BundleSources.Num())
5272   Завершает вызов без значения
5274 Вызывает LOG_INSTALL_BUNDLE_MAN(Display, TEXT("All bundle source bundle info querys complete"))
5278 Записывает в bIsCurrentlyInAsyncInit значение true
5279 Операция — ON_SCOPE_EXIT { bIsCurrentlyInAsyncInit = false; }
5285 Перебор — for (const TPair<FInstallBundleSourceType, FInstallBundleSourceBundleInfoQueryResult>& SourcePair : BundleSourceBundleInfoQueryResults)
5287   Перебор — for (const TPair<FName, FInstallBundleSourcePersistentBundleInfo>& BundleInfoPair : SourcePair.Value.SourceBundleInfoMap)
5289     Объявляет — const FName& BundleName = BundleInfoPair.Key;
5290     Объявляет — const FInstallBundleSourcePersistentBundleInfo& SourceBundleInfo = BundleInfoPair.Value;
5292     Объявляет — FBundleInfo& BundleInfo = BundleInfoMap.FindOrAdd(BundleName);
5293     Если (BundleInfo.BundleNameString.IsEmpty())
5295       Записывает в BundleInfo.BundleNameString значение SourceBundleInfo.BundleNameString
5298     Если (!SourceBundleInfo.bIsCached)
5299       Переходит к следующей итерации — continue;
5302     Если (FName* CacheName = BundleSourceCaches.Find(SourcePair.Key))
5304       Объявляет — const TSharedRef<FInstallBundleCache>& BundleCache = BundleCaches.FindChecked(*CacheName);
5305       Объявляет — const TSharedPtr<IInstallBundleSource>& BundleSource = BundleSources.FindChecked(SourcePair.Key);
5307       Объявляет — FInstallBundleCacheBundleInfo CacheBundleInfo;
5308       Записывает в CacheBundleInfo.BundleName значение BundleName
5309       Записывает в CacheBundleInfo.FullInstallSize значение SourceBundleInfo.FullInstallSize
5310       Записывает в CacheBundleInfo.InstallOverheadSize значение SourceBundleInfo.InstallOverheadSize
5311       Записывает в CacheBundleInfo.CurrentInstallSize значение SourceBundleInfo.CurrentInstallSize
5312       Записывает в CacheBundleInfo.TimeStamp значение SourceBundleInfo.LastAccessTime
5313       Записывает в CacheBundleInfo.AgeScalar значение BundleSource->GetSourceCacheAgeScalar()
5315       Вызывает BundleCache->AddOrUpdateBundle(SourcePair.Key, CacheBundleInfo)
5320 Объявляет — bool bFoundInstallBundleDefinitions = false;
5321 Объявляет — bool bFoundStartup = false;
5324 Перебор — for (TPair<FName, FBundleInfo>& BundleInfoPair : BundleInfoMap)
5326   Записывает в bFoundInstallBundleDefinitions значение true
5328   Объявляет — const FName& BundleName = BundleInfoPair.Key;
5329   Объявляет — FBundleInfo& BundleInfo = BundleInfoPair.Value;
5331   Объявляет — EInstallBundlePriority Priority = EInstallBundlePriority::Low;
5332   Объявляет — bool bIsStartup = false;
5333   Объявляет — bool bDoPatchCheck = false;
5334   Объявляет — EBundleState BundleStatus = EBundleState::NeedsMount;
5336   Объявляет — TArray<FBundleSourceRelevance> ContributingBundleSources;
5338   Перебор — for (const TPair<FInstallBundleSourceType, FInstallBundleSourceBundleInfoQueryResult>& SourcePair : BundleSourceBundleInfoQueryResults)
5340     Объявляет — const FInstallBundleSourcePersistentBundleInfo* SourceBundleInfo = SourcePair.Value.SourceBundleInfoMap.Find(BundleName);
5341     Если (SourceBundleInfo == nullptr)
5342       Переходит к следующей итерации — continue;
5344     Если (SourceBundleInfo->Priority < Priority)
5346       Записывает в Priority значение SourceBundleInfo->Priority
5349     Если (SourceBundleInfo->bContainsIoStoreOnDemandToc)
5351       Записывает в BundleInfo.bContainsIoStoreOnDemandTocs значение true
5354     Если (SourceBundleInfo->bIsStartup)
5356       Записывает в bIsStartup значение true
5359     Если (SourceBundleInfo->bDoPatchCheck)
5361       Записывает в bDoPatchCheck значение true
5364     Вызывает ContributingBundleSources.Add(FBundleSourceRelevance{ SourcePair.Key, true })
5366     Если (SourceBundleInfo->BundleContentState == EInstallBundleInstallState::NotInstalled)
5368       Если (BundleStatus != EBundleState::NotInstalled)
5370         Записывает в BundleStatus значение EBundleState::NotInstalled
5373     Иначе
5373       Если (SourceBundleInfo->BundleContentState == EInstallBundleInstallState::NeedsUpdate)
5375         Если (BundleStatus == EBundleState::NeedsMount)
5377           Записывает в BundleStatus значение EBundleState::NeedsUpdate
5382   Записывает в BundleInfo.Priority значение Priority
5384   Если (bIsStartup)
5386     Вызывает ensureMsgf(bFoundStartup == false, TEXT("There can only be one startup bundle!"))
5387     Записывает в bFoundStartup значение true
5388     Записывает в BundleInfo.bIsStartup значение bIsStartup
5391   Если (bDoPatchCheck)
5393     Вызывает BundleInfo.Prereqs.AddUnique(EBundlePrereqs::RequiresLatestClient)
5396   Записывает в BundleInfo.ContributingSources значение MoveTemp(ContributingBundleSources)
5398   Вызывает SetBundleStatus(BundleInfo, BundleStatus)
5401 Если (!bFoundInstallBundleDefinitions)
5403   Записывает в InitResult значение EInstallBundleManagerInitResult::BuildMetaDataParsingError
5406 Вызывает ensureMsgf(bFoundStartup, TEXT("Failed to find a bundle with startup content."))
5409 Вызывает BundleSourceBundleInfoQueryResults.Empty()
5411 Записывает в InitStepResult значение EAsyncInitStepResult::Done
```

<a id="sym-231681"></a>

## FDefaultInstallBundleManager::AsyncInit_SetUpdateBundleInfoCallback

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 5414 · function

```
void FDefaultInstallBundleManager::AsyncInit_SetUpdateBundleInfoCallback()
```

AST · строки 5414–5427

```
5416 Вызывает LOG_INSTALL_BUNDLE_MAN(Display, TEXT("Setting bundle source callback to update bundle info..."))
5418 Перебор — for (const TPair<FInstallBundleSourceType, TSharedPtr<IInstallBundleSource>>& Pair : BundleSources)
5420   Вызывает Pair.Value->AsyncInit_SetUpdateBundleInfoCallback( FInstallBundleSourceUpdateBundleInfoDelegate::CreateRaw(this, &FDefaultInstallBundleManager::OnUpdateBundleInfoFromSource), FInstallBundleLostRelevanceForSourceDelegate::CreateRaw(this, &FDefaultInstallBundleManager::OnBundleLostRelevanceForSource) )
5426 Записывает в InitStepResult значение EAsyncInitStepResult::Done
```

<a id="sym-231682"></a>

## FDefaultInstallBundleManager::AsyncInit_CreateAnalyticsSession

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 5429 · function

```
void FDefaultInstallBundleManager::AsyncInit_CreateAnalyticsSession()
```

Выполняет присваивание InitStepResult из EAsyncInitStepResult::Done. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 5429–5435

```
5434 Записывает в InitStepResult значение EAsyncInitStepResult::Done
```

<a id="sym-231683"></a>

## FDefaultInstallBundleManager::AsyncInit_FireInitAnlaytic

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 5437 · function

```
void FDefaultInstallBundleManager::AsyncInit_FireInitAnlaytic(bool bCanRetry)
```

AST · строки 5437–5455

```
5439 Вызывает LOG_INSTALL_BUNDLE_MAN(Display, TEXT("Fire Init Analytic: %s"), LexToString(InitResult))
5441 Если (InitResult == EInstallBundleManagerInitResult::OK)
5443   Перебор — for (const TPair<FName, TSharedRef<FInstallBundleCache>>& Pair : BundleCaches)
5445     Вызывает InstallBundleManagerAnalytics::FireEvent_BundleManagerCacheStats( AnalyticsProvider.Get(), Pair.Value->GetStats(EInstallBundleCacheStatsFlags::DumpToLog))
5451 Вызывает InstallBundleManagerAnalytics::FireEvent_InitBundleManagerComplete(AnalyticsProvider.Get(), bCanRetry, LexToString(InitResult))
5454 Записывает в InitStepResult значение EAsyncInitStepResult::Done
```

<a id="sym-231684"></a>

## FDefaultInstallBundleManager::StatsBegin

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 5457 · function

```
void FDefaultInstallBundleManager::StatsBegin(const InstallBundleUtil::FContentRequestStatsKey & Key)
```

Передаёт управление StatsMap->StatsBegin с аргументами Key. Сам вызов записан как отдельная инструкция.

AST · строки 5457–5460

```
5459 Вызывает StatsMap->StatsBegin(Key)
```

<a id="sym-231685"></a>

## FDefaultInstallBundleManager::StatsEnd

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 5462 · function

```
void FDefaultInstallBundleManager::StatsEnd(const InstallBundleUtil::FContentRequestStatsKey & Key)
```

Передаёт управление StatsMap->StatsEnd с аргументами Key. Сам вызов записан как отдельная инструкция.

AST · строки 5462–5465

```
5464 Вызывает StatsMap->StatsEnd(Key)
```

<a id="sym-231686"></a>

## FDefaultInstallBundleManager::StatsBegin

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 5467 · function

```
void FDefaultInstallBundleManager::StatsBegin(const InstallBundleUtil::FContentRequestStatsKey & Key,EContentRequestState State)
```

AST · строки 5467–5470

```
5469 Вызывает StatsMap->StatsBegin(Key, LexToString(State))
```

<a id="sym-231687"></a>

## FDefaultInstallBundleManager::StatsEnd

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 5472 · function

```
void FDefaultInstallBundleManager::StatsEnd(const InstallBundleUtil::FContentRequestStatsKey & Key,EContentRequestState State,uint64 DataSize)
```

AST · строки 5472–5475

```
5474 Вызывает StatsMap->StatsEnd(Key, LexToString(State), DataSize)
```

<a id="sym-231688"></a>

## FDefaultInstallBundleManager::LogStats

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 5477 · function

```
void FDefaultInstallBundleManager::LogStats(const InstallBundleUtil::FContentRequestStatsKey & Key,ELogVerbosity::Type LogVerbosityOverride)
```

AST · строки 5477–5483

```
5479 Объявляет — const InstallBundleUtil::FContentRequestStats& RequestStats = StatsMap->FindStatsChecked(Key);
5480 Вызывает check(!RequestStats.bOpen)
5482 Вызывает InstallBundleManagerUtil::LogBundleRequestStats(Key, RequestStats, LogVerbosityOverride)
```

<a id="sym-231689"></a>

## FDefaultInstallBundleManager::SetContext

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 5485 · function

```
void FDefaultInstallBundleManager::SetContext(FName NewContextName)
```

AST · строки 5485–5533

```
5486 Вызывает LOG_INSTALL_BUNDLE_MAN(Display, TEXT("Changing context to [%s]"), *NewContextName.ToString())
5489 Вызывает checkf(InitState == EInstallBundleManagerInitState::Succeeded, TEXT("Init state must be set to Succeeded when setting a new context"))
5490 Вызывает checkf(ContextName == FName() || NewContextName == FName(), TEXT("Cannot have active context when setting a new context"))
5491 Записывает в ContextName значение NewContextName
5494 Если (PersistentState.ContextName == ContextName)
5496   Объявляет — bool bFoundTargetVersionMismatch = false;
5497   Перебор — for (const TPair<FInstallBundleSourceType, TSharedPtr<IInstallBundleSource>>& Pair : BundleSources)
5499     Если (Pair.Value->SupportsReportingDelegate())
5501       Объявляет — FInstallBundleSourceReport* BundleSourceReport = PersistentState.TryFindBundleSourceReport(Pair.Key);
5502       Если (!BundleSourceReport || !BundleSourceReport->TargetVersion.IsSet() || BundleSourceReport->TargetVersion.GetValue() != Pair.Value->GetContentVersion())
5504         Записывает в bFoundTargetVersionMismatch значение true
5505         Выходит из ближайшего цикла или switch — break;
5512   Если (!bFoundTargetVersionMismatch)
5514     Вызывает LOG_INSTALL_BUNDLE_MAN(Display, TEXT("Keep persistent state for context [%s]"), *ContextName.ToString())
5515     Завершает вызов без значения
5520 Вызывает LOG_INSTALL_BUNDLE_MAN(Display, TEXT("Resetting persistent state to context [%s]"), *ContextName.ToString())
5521 Записывает в PersistentState значение {}
5522 Записывает в PersistentState.ContextName значение ContextName
5523 Записывает в PersistentState.SessionId значение FGuid::NewGuid().ToString()
5524 Перебор — for (const TPair<FInstallBundleSourceType, TSharedPtr<IInstallBundleSource>>& Pair : BundleSources)
5526   Если (Pair.Value->SupportsReportingDelegate())
5528     Записывает в PersistentState.FindOrAddBundleSourceReport(Pair.Key).TargetVersion значение Pair.Value->GetContentVersion()
```

<a id="sym-231690"></a>

## FDefaultInstallBundleManager::CopyReportTo

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 5535 · function

```
bool FDefaultInstallBundleManager::CopyReportTo(FInstallManagerBundleReport & Report)
```

AST · строки 5535–5539

```
5537 Записывает в Report значение PersistentState
5538 Возвращает true
```

<a id="sym-231691"></a>

## FDefaultInstallBundleManager::SetAnalyticsProvider

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 5541 · function

```
void FDefaultInstallBundleManager::SetAnalyticsProvider(TSharedPtr<IAnalyticsProviderET> NewAnalyticsProvider)
```

AST · строки 5541–5558

```
5543 Вызывает check(IsInGameThread())
5544 Если (AnalyticsProvider == NewAnalyticsProvider)
5546   Завершает вызов без значения
5549 Записывает в AnalyticsProvider значение NewAnalyticsProvider
5551 Перебор — for (const TPair<FInstallBundleSourceType, TSharedPtr<IInstallBundleSource>>& Pair : BundleSources)
5553   Если (Pair.Value.IsValid())
5555     Вызывает Pair.Value->SetAnalyticsProvider(AnalyticsProvider)
```

<a id="sym-231692"></a>

## LexToString

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 5560 · function

```
const TCHAR * LexToString(FDefaultInstallBundleManager::EContentRequestBatch Val)
```

AST · строки 5560–5570

```
5562 Объявляет — static const TCHAR* Strings[] = { TEXT("Requested"), TEXT("Cache"), TEXT("Install"), };
5569 Возвращает InstallBundleUtil::TLexToString(Val, Strings)
```

<a id="sym-231693"></a>

## LexToString

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 5572 · function

```
const TCHAR * LexToString(FDefaultInstallBundleManager::EContentReleaseRequestBatch Val)
```

AST · строки 5572–5581

```
5574 Объявляет — static const TCHAR* Strings[] = { TEXT("Requested"), TEXT("Release"), };
5580 Возвращает InstallBundleUtil::TLexToString(Val, Strings)
```

<a id="sym-231694"></a>

## FDefaultInstallBundleManagerModule::IsGameModule

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/DefaultInstallBundleManager.cpp, строка 5586 · function

```
bool FDefaultInstallBundleManagerModule::IsGameModule() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5586–5589

```
5588 Возвращает true
```

<a id="sym-231695"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 23 · prototype

```
DEFINE_LOG_CATEGORY(LogDefaultInstallBundleManager)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-231696"></a>

## FInstallBundleManagerUtilJsonWriter::FInstallBundleManagerUtilJsonWriter

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 30 · function

```
FInstallBundleManagerUtilJsonWriter::FInstallBundleManagerUtilJsonWriter(FString * Out)
```

AST · строки 30–32

```
30 Инициализирует — : TJsonStringWriter<FPrintPolicy>(Out, 0)
31 Пустое тело функции.
```

<a id="sym-231697"></a>

## InstallBundleManagerUtil::MakeBundleSource

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 37 · function

```
TSharedPtr<IInstallBundleSource> InstallBundleManagerUtil::MakeBundleSource(FInstallBundleSourceType Type)
```

AST · строки 37–68

```
39 Если (Type.GetName() == TEXTVIEW("Bulk"))
41   Возвращает MakeShared<FInstallBundleSourceBulk>()
44 Ветка препроцессора — #if WITH_PLATFORM_INSTALL_BUNDLE_SOURCE
45   Если (Type.GetName() == TEXTVIEW("Platform"))
47     Объявляет — IPlatformChunkInstall* PlatformChunkInstall = InstallBundleManagerUtil::GetPlatformChunkInstall();
48     Если (PlatformChunkInstall)
50       Возвращает MakeShared<FInstallBundleSourcePlatformChunkInstall>(PlatformChunkInstall)
55 Ветка препроцессора — #if WITH_PLATFORM_DLC_INSTALL_BUNDLE_SOURCE
56   Если (Type.GetName() == TEXTVIEW("PlatformDLC"))
58     Объявляет — TSharedPtr<IPlatformDLC> PlatformDLC = InstallBundleManagerUtil::GetPlatformDLC();
59     Если (PlatformDLC.IsValid())
61       Возвращает MakeShared<FInstallBundleSourcePlatformDLC>(PlatformDLC)
66 Вызывает LOG_INSTALL_BUNDLE_MAN(Fatal, TEXT("Can't make InstallBundleSourceType %.*s"), Type.GetName().Len(), Type.GetName().GetData())
67 Возвращает nullptr
```

<a id="sym-231698"></a>

## InstallBundleManagerUtil::GetJournalThreadPool

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 70 · function

```
TSharedPtr<FQueuedThreadPool,ESPMode::ThreadSafe> InstallBundleManagerUtil::GetJournalThreadPool()
```

AST · строки 70–90

```
72 Объявляет — static TWeakPtr<FQueuedThreadPool, ESPMode::ThreadSafe> WeakJournalThreadPool;
74 Объявляет — TSharedPtr<FQueuedThreadPool, ESPMode::ThreadSafe> PinnedJournalThreadPool = WeakJournalThreadPool.Pin();
75 Если (FPlatformProcess::SupportsMultithreading() && PinnedJournalThreadPool == nullptr)
77   Объявляет — FQueuedThreadPool* JournalThreadPool = FQueuedThreadPool::Allocate();
78   Объявляет — const int32 NumThreadsInThreadPool = 1;
79   Вызывает verify(JournalThreadPool->Create(NumThreadsInThreadPool, 96 * 1024, TPri_AboveNormal))
81   Записывает в PinnedJournalThreadPool значение MakeShareable(JournalThreadPool, [](FQueuedThreadPool* JournalThreadPool) { JournalThreadPool->Destroy(); })
86   Записывает в WeakJournalThreadPool значение PinnedJournalThreadPool
89 Возвращает PinnedJournalThreadPool
```

<a id="sym-231699"></a>

## InstallBundleManagerUtil::GetJournalThreadPool::__anon8f5b47580102

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 83 · function

```
InstallBundleManagerUtil::GetJournalThreadPool::__anon8f5b47580102(FQueuedThreadPool* JournalThreadPool)
```

Лямбда AST · строки 83–85

```
82 Захват лямбды — []
84 Вызывает JournalThreadPool->Destroy()
```

<a id="sym-231700"></a>

## InstallBundleManagerUtil::LoadBundleSourceBundleInfoFromConfig

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 92 · function

```
bool InstallBundleManagerUtil::LoadBundleSourceBundleInfoFromConfig(FInstallBundleSourceType SourceType,const FConfigFile & InstallBundleConfig,const FString & Section,FInstallBundleSourcePersistentBundleInfo & OutInfo)
```

AST · строки 92–149

```
94 Если (!Section.StartsWith(InstallBundleUtil::GetInstallBundleSectionPrefix()))
95   Возвращает false
97 Объявляет — const FString BundleName = Section.RightChop(InstallBundleUtil::GetInstallBundleSectionPrefix().Len());
98 Записывает в OutInfo.BundleName значение FName(*BundleName)
99 Записывает в OutInfo.BundleNameString значение BundleName
101 Объявляет — TArray<FString> ExcludedBundleSources;
102 Вызывает InstallBundleConfig.GetArray(*Section, TEXT("ExcludedBundleSources"), ExcludedBundleSources)
103 Если (ExcludedBundleSources.Contains(SourceType.GetName()))
104   Возвращает false
106 Если (!InstallBundleConfig.GetBool(*Section, TEXT("IsStartup"), OutInfo.bIsStartup))
108   Записывает в OutInfo.bIsStartup значение false
111 Объявляет — TArray<FString> BundlePrereqs;
112 Вызывает InstallBundleConfig.GetArray(*Section, TEXT("Prereqs"), BundlePrereqs)
113 Перебор — for (const FString& Prereq : BundlePrereqs)
115   Если (Prereq == TEXT("RequiresLatestClient"))
117     Записывает в OutInfo.bDoPatchCheck значение true
119   Иначе
121     Вызывает LOG_INSTALL_BUNDLE_MAN(Warning, TEXT("Unknown Bundle Prereq %s, ignoring"), *Prereq)
125 Объявляет — FString PriorityString;
126 Если (InstallBundleConfig.GetString(*Section, TEXT("Priority"), PriorityString))
128   Объявляет — EInstallBundlePriority Priority = EInstallBundlePriority::Normal;
129   Если (LexTryParseString(Priority, *PriorityString))
131     Записывает в OutInfo.Priority значение Priority
133   Иначе
135     Вызывает LOG_INSTALL_BUNDLE_MAN(Warning, TEXT("Unknown Bundle Priority %s, ignoring"), *PriorityString)
139 Объявляет — TArray<FString> CachedBySources;
140 Если (InstallBundleConfig.GetArray(*Section, TEXT("CachedBySource"), CachedBySources))
142   Если (CachedBySources.Contains(SourceType.GetName()))
144     Записывает в OutInfo.bIsCached значение true
148 Возвращает true
```

<a id="sym-231701"></a>

## InstallBundleManagerUtil::GetBundleDependenciesFromConfig

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 151 · function

```
TSet<FName> InstallBundleManagerUtil::GetBundleDependenciesFromConfig(FName InBundleName,TSet<FName> * SkippedUnknownBundles)
```

AST · строки 151–186

```
153 Объявляет — TSet<FName> BundlesToLoad;
154 Объявляет — TArray<FString> BundleDependencies;
155 Вызывает BundleDependencies.Add(InBundleName.ToString())
157 Если (SkippedUnknownBundles)
159   Вызывает SkippedUnknownBundles->Empty()
162 Цикл с условием — while (BundleDependencies.Num() > 0)
164   Объявляет — TArray<FString> BundleDependenciesNext;
165   Перебор — for (const FString& Dep : BundleDependencies)
167     Объявляет — const FString DepSection = InstallBundleUtil::GetInstallBundleSectionPrefix() + Dep;
169     Объявляет — FName DepName(*Dep);
170     Если (GConfig->DoesSectionExist(*DepSection, GInstallBundleIni))
172       Вызывает BundlesToLoad.Add(DepName)
173       Объявляет — TArray<FString> DepsFromConfig;
174       Вызывает GConfig->GetArray(*DepSection, TEXT("Dependencies"), DepsFromConfig, GInstallBundleIni)
175       Вызывает BundleDependenciesNext.Append(DepsFromConfig)
177     Иначе
177       Если (SkippedUnknownBundles)
179         Вызывает SkippedUnknownBundles->Add(DepName)
182   Записывает в BundleDependencies значение MoveTemp(BundleDependenciesNext)
185 Возвращает BundlesToLoad
```

<a id="sym-231702"></a>

## InstallBundleManagerUtil::GetAllUpToDateBundlesFromConfg

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 188 · function

```
void InstallBundleManagerUtil::GetAllUpToDateBundlesFromConfg(const FConfigFile & InstallBundleConfig,TArray<FName> & OutBundles)
```

AST · строки 188–208

```
190 Объявляет — TSharedPtr<IInstallBundleManager> BundleManager = IInstallBundleManager::GetPlatformInstallBundleManager();
191 Если (BundleManager.IsValid())
193   Объявляет — TArray<TPair<FString, TArray<FRegexPattern>>> BundleRegexList = InstallBundleUtil::LoadBundleRegexFromConfig(InstallBundleConfig);
194   Перебор — for (const TPair<FString, TArray<FRegexPattern>>& Pair : BundleRegexList)
196     Объявляет — const FName BundleName(Pair.Key);
197     Объявляет — TValueOrError<FInstallBundleCombinedInstallState, EInstallBundleResult> MaybeInstallState = BundleManager->GetInstallStateSynchronous(BundleName, false);
198     Если (MaybeInstallState.HasValue())
200       Объявляет — const FInstallBundleCombinedInstallState& Value = MaybeInstallState.GetValue();
201       Если (Value.GetAllBundlesHaveState(EInstallBundleInstallState::UpToDate))
203         Вызывает OutBundles.Add(BundleName)
```

<a id="sym-231703"></a>

## InstallBundleManagerUtil::LogBundleRequestStats

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 210 · function

```
void InstallBundleManagerUtil::LogBundleRequestStats(const InstallBundleUtil::FContentRequestStatsKey & Key,const InstallBundleUtil::FContentRequestStats & RequestStats,ELogVerbosity::Type LogVerbosityOverride)
```

AST с фрагментами · строки 210–241

```
212 Объявляет — FNameBuilder BundleNameBuilder(Key.GetBundleName());
213 Объявляет — const TCHAR* BundleName = *BundleNameBuilder;
215 Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(LogVerbosityOverride, Display, TEXT("------------------------------------------------------"))
216 Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(LogVerbosityOverride, Display, TEXT("Bundle Request Stats - %s (%p)"), BundleName, Key.GetCookie())
217 Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(LogVerbosityOverride, Display, TEXT("Total Time %f"), RequestStats.GetElapsedTime())
219 Если (ensureAlways(!RequestStats.bOpen))
221   Перебор — for (const TPair<FString, InstallBundleUtil::FContentRequestStateStats>& StatePair : RequestStats.StateStats)
223     Если (StatePair.Value.bOpen)
225       Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(LogVerbosityOverride, Display, TEXT("\tState %s did not finish, possibly canceled"), *StatePair.Key)
227     Иначе
229       Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(LogVerbosityOverride, Display, TEXT("\tState %s: Time - %f"), *StatePair.Key, StatePair.Value.GetElapsedTime())
230       Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(LogVerbosityOverride, Display, TEXT("\tState %s: Size - %" UINT64_FMT), *StatePair.Key, StatePair.Value.DataSize)
234 Иначе
236   Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(LogVerbosityOverride, Display, TEXT("Bundle Request %s did not finish"), BundleName)
239 Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(LogVerbosityOverride, Display, TEXT("End Bundle Request Stats - %s (%p)"), BundleName, Key.GetCookie())
240 Вызывает LOG_INSTALL_BUNDLE_MAN_OVERRIDE(LogVerbosityOverride, Display, TEXT("------------------------------------------------------"))
```

<a id="sym-231704"></a>

## InstallBundleManagerUtil::FPersistentStatContainer::FPersistentStatContainer

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 243 · function

```
InstallBundleManagerUtil::FPersistentStatContainer::FPersistentStatContainer()
```

AST · строки 243–246

```
244 Инициализирует — : SessionAnalyticsDataMap()
245 Пустое тело функции.
```

<a id="sym-231705"></a>

## InstallBundleManagerUtil::FPersistentStatContainer::~FPersistentStatContainer

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 248 · function

```
InstallBundleManagerUtil::FPersistentStatContainer::~FPersistentStatContainer()
```

AST · строки 248–250

```
249 Пустое тело функции.
```

<a id="sym-231706"></a>

## InstallBundleManagerUtil::FPersistentStatContainer::StartSessionPersistentStatTracking

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 252 · function

```
void InstallBundleManagerUtil::FPersistentStatContainer::StartSessionPersistentStatTracking(const FString & SessionName,const TArray<FName> & RequiredBundles,const FString & ExpectedAnalyticsID,bool bForceResetStatData)
```

AST · строки 252–268

```
255 Вызывает InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::StartSessionPersistentStatTracking(SessionName, RequiredBundles, ExpectedAnalyticsID, bForceResetStatData)
258 Объявляет — TSharedPtr<IInstallBundleManager> InstallBundleManager = IInstallBundleManager::GetPlatformInstallBundleManager();
259 Объявляет — TSharedPtr<IAnalyticsProviderET> BundleAnalyticsPtr = (nullptr != InstallBundleManager) ? InstallBundleManager->GetAnalyticsProvider() : nullptr;
260 Если (BundleAnalyticsPtr.IsValid())
262   Вызывает InstallBundleManagerAnalytics::FireEvent_PersistentPatchStats_StartPatching(BundleAnalyticsPtr.Get(), CalculatePersistentStatsInformationForSession(SessionName))
266 Объявляет — FSessionAnalyticsData& FoundData = SessionAnalyticsDataMap.FindOrAdd(SessionName);
267 Вызывает FoundData.ResetShouldSendBGAnalytics()
```

<a id="sym-231707"></a>

## InstallBundleManagerUtil::FPersistentStatContainer::StopSessionPersistentStatTracking

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 270 · function

```
void InstallBundleManagerUtil::FPersistentStatContainer::StopSessionPersistentStatTracking(const FString & SessionName,bool bStopAllActiveTimers)
```

AST · строки 270–308

```
273 Вызывает InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::StopSessionPersistentStatTracking(SessionName, bStopAllActiveTimers)
276 Объявляет — TSharedPtr<IInstallBundleManager> InstallBundleManager = IInstallBundleManager::GetPlatformInstallBundleManager();
277 Объявляет — TSharedPtr<IAnalyticsProviderET> BundleAnalyticsPtr = (nullptr != InstallBundleManager) ? InstallBundleManager->GetAnalyticsProvider() : nullptr;
278 Если (BundleAnalyticsPtr.IsValid())
280   Вызывает InstallBundleManagerAnalytics::FireEvent_PersistentPatchStats_EndPatching(BundleAnalyticsPtr.Get(), CalculatePersistentStatsInformationForSession(SessionName))
284 Объявляет — FSessionAnalyticsData& FoundData = SessionAnalyticsDataMap.FindOrAdd(SessionName);
285 Записывает в FoundData.bShouldSendBGAnalyticsSessionMap значение false
290 Объявляет — InstallBundleUtil::PersistentStats::FSessionPersistentStats* FoundSessionStats = SessionPersistentStatMap.Find(SessionName);
291 Если (nullptr != FoundSessionStats)
294   Вызывает SaveAllDirtyStatsToDisk()
297   Объявляет — TArray<FString> RequiredBundlesForSession;
298   Вызывает FoundSessionStats->GetRequiredBundles(RequiredBundlesForSession)
299   Перебор — for (const FString& BundleName : RequiredBundlesForSession)
301     Вызывает RemoveBundleStats(*BundleName)
305   Вызывает RemoveSessionStats(SessionName)
```

<a id="sym-231708"></a>

## InstallBundleManagerUtil::FPersistentStatContainer::RemoveSessionStats

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 310 · function

```
void InstallBundleManagerUtil::FPersistentStatContainer::RemoveSessionStats(const FString & SessionName)
```

AST · строки 310–314

```
312 Вызывает LOG_INSTALL_BUNDLE_MAN(Display, TEXT("Cleaning Up PersistentStatTracking -- Session %s"), *SessionName)
313 Вызывает InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::RemoveSessionStats(SessionName)
```

<a id="sym-231709"></a>

## InstallBundleManagerUtil::FPersistentStatContainer::RemoveBundleStats

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 316 · function

```
void InstallBundleManagerUtil::FPersistentStatContainer::RemoveBundleStats(FName BundleName)
```

AST · строки 316–320

```
318 Вызывает LOG_INSTALL_BUNDLE_MAN(Display, TEXT("Cleaning Up PersistentStatTracking -- Bundle %s"), *BundleName.ToString())
319 Вызывает InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::RemoveBundleStats(BundleName)
```

<a id="sym-231710"></a>

## InstallBundleManagerUtil::FPersistentStatContainer::AddRequiredBundlesForSession

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 322 · function

```
void InstallBundleManagerUtil::FPersistentStatContainer::AddRequiredBundlesForSession(const FString & SessionName,const TArray<FName> & BundleNames)
```

AST · строки 322–332

```
324 Объявляет — InstallBundleUtil::PersistentStats::FSessionPersistentStats* FoundSessionStats = SessionPersistentStatMap.Find(SessionName);
325 Если (ensureAlwaysMsgf((nullptr != FoundSessionStats), TEXT("Call to AddRequiredBundlesForSession without having created a session for %s!"), *SessionName))
327   Вызывает FoundSessionStats->AddRequiredBundles(BundleNames)
330   Вызывает LoadRequiredBundleDataFromDiskForSession(SessionName)
```

<a id="sym-231711"></a>

## InstallBundleManagerUtil::FPersistentStatContainer::UpdateForContentState

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 334 · function

```
void InstallBundleManagerUtil::FPersistentStatContainer::UpdateForContentState(const FInstallBundleCombinedContentState & ContentState,const FString & SessionName)
```

AST · строки 334–342

```
336 Объявляет — FSessionAnalyticsData& FoundData = SessionAnalyticsDataMap.FindOrAdd(SessionName);
337 Записывает в FoundData.bRequiresDownload значение ContentState.ContentSize.DownloadSize > 0
338 Записывает в FoundData.bRequiresInstall значение ContentState.ContentSize.SpaceRequiredForInstall + ContentState.ContentSize.SpaceRequiredForInstallOtherDirs> 0
341 Вызывает FoundData.ResetShouldSendBGAnalytics()
```

<a id="sym-231712"></a>

## InstallBundleManagerUtil::FPersistentStatContainer::UpdateForBundleSource

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 344 · function

```
void InstallBundleManagerUtil::FPersistentStatContainer::UpdateForBundleSource(const FInstallBundleSourceUpdateContentResultInfo & BundleSourceResult,FInstallBundleSourceType SourceType,const FString & BundleName)
```

AST · строки 344–352

```
346 Объявляет — FBundleAnalyticsData& BundleAnalyticsData = BundleAnalyticsDataMap.FindOrAdd(BundleName);
348 Если (BundleSourceResult.DidBundleSourceDoWork())
350   Вызывает BundleAnalyticsData.BundleSourcesThatDidWorkMap.Add(SourceType)
```

<a id="sym-231713"></a>

## InstallBundleManagerUtil::FPersistentStatContainer::OnApp_EnteringBackground

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 354 · function

```
void InstallBundleManagerUtil::FPersistentStatContainer::OnApp_EnteringBackground()
```

AST · строки 354–360

```
357 Вызывает InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::OnApp_EnteringBackground()
359 Вызывает SendEnteringBackgroundAnalytic()
```

<a id="sym-231714"></a>

## InstallBundleManagerUtil::FPersistentStatContainer::OnApp_EnteringForeground

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 362 · function

```
void InstallBundleManagerUtil::FPersistentStatContainer::OnApp_EnteringForeground()
```

AST · строки 362–368

```
365 Вызывает InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::OnApp_EnteringForeground()
367 Вызывает SendEnteringForegroundAnalytic()
```

<a id="sym-231715"></a>

## InstallBundleManagerUtil::FPersistentStatContainer::SendEnteringBackgroundAnalytic

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 370 · function

```
void InstallBundleManagerUtil::FPersistentStatContainer::SendEnteringBackgroundAnalytic()
```

AST · строки 370–388

```
372 Объявляет — TSharedPtr<IInstallBundleManager> InstallBundleManager = IInstallBundleManager::GetPlatformInstallBundleManager();
373 Объявляет — TSharedPtr<IAnalyticsProviderET> BundleAnalyticsPtr = (nullptr != InstallBundleManager) ? InstallBundleManager->GetAnalyticsProvider() : nullptr;
374 Если (BundleAnalyticsPtr.IsValid())
377   Объявляет — TArray<FString> SessionNames;
378   Вызывает SessionPersistentStatMap.GetKeys(SessionNames)
379   Перебор — for (const FString& Session : SessionNames)
381     Объявляет — FSessionAnalyticsData& FoundData = SessionAnalyticsDataMap.FindOrAdd(Session);
382     Если (FoundData.bShouldSendBGAnalyticsSessionMap)
384       Вызывает InstallBundleManagerAnalytics::FireEvent_PersistentPatchStats_Background(BundleAnalyticsPtr.Get(), CalculatePersistentStatsInformationForSession(Session))
```

<a id="sym-231716"></a>

## InstallBundleManagerUtil::FPersistentStatContainer::SendEnteringForegroundAnalytic

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 390 · function

```
void InstallBundleManagerUtil::FPersistentStatContainer::SendEnteringForegroundAnalytic()
```

AST · строки 390–408

```
392 Объявляет — TSharedPtr<IInstallBundleManager> InstallBundleManager = IInstallBundleManager::GetPlatformInstallBundleManager();
393 Объявляет — TSharedPtr<IAnalyticsProviderET> BundleAnalyticsPtr = (nullptr != InstallBundleManager) ? InstallBundleManager->GetAnalyticsProvider() : nullptr;
394 Если (BundleAnalyticsPtr.IsValid())
397   Объявляет — TArray<FString> SessionNames;
398   Вызывает SessionPersistentStatMap.GetKeys(SessionNames)
399   Перебор — for (const FString& Session : SessionNames)
401     Объявляет — FSessionAnalyticsData& FoundData = SessionAnalyticsDataMap.FindOrAdd(Session);
402     Если (FoundData.bShouldSendBGAnalyticsSessionMap)
404       Вызывает InstallBundleManagerAnalytics::FireEvent_PersistentPatchStats_Foreground(BundleAnalyticsPtr.Get(), CalculatePersistentStatsInformationForSession(Session))
```

<a id="sym-231717"></a>

## InstallBundleManagerUtil::FPersistentStatContainer::CalculatePersistentStatsInformationForSession

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 410 · function

```
FPersistentStatContainer::FPersistentStatsInformation InstallBundleManagerUtil::FPersistentStatContainer::CalculatePersistentStatsInformationForSession(const FString & SessionName)
```

AST · строки 410–610

```
412 Объявляет — FPersistentStatsInformation NewStatsInfo;
413 Записывает в NewStatsInfo.SessionName значение SessionName
415 Объявляет — TSet<FInstallBundleSourceType> SourcesThatDidWork;
417 Объявляет — InstallBundleUtil::PersistentStats::FSessionPersistentStats* SessionStats = SessionPersistentStatMap.Find(SessionName);
418 Если (nullptr != SessionStats)
422   Объявляет — const InstallBundleUtil::PersistentStats::FPersistentTimerData* RealTotalTimeData = SessionStats->GetTimingStatData(InstallBundleUtil::PersistentStats::ETimingStatNames::TotalTime_Real);
423   Если (nullptr != RealTotalTimeData)
425     Записывает в NewStatsInfo.RealTotalTime значение RealTotalTimeData->CurrentValue
431   Объявляет — const InstallBundleUtil::PersistentStats::FPersistentTimerData* ActiveTotalTimeData = SessionStats->GetTimingStatData(InstallBundleUtil::PersistentStats::ETimingStatNames::TotalTime_FG);
432   Если (nullptr != ActiveTotalTimeData)
434     Записывает в NewStatsInfo.ActiveTotalTime значение ActiveTotalTimeData->CurrentValue
440   Объявляет — const InstallBundleUtil::PersistentStats::FPersistentTimerData* EstimatedBGData = SessionStats->GetTimingStatData(InstallBundleUtil::PersistentStats::ETimingStatNames::TotalTime_BG);
441   Если (nullptr != EstimatedBGData)
443     Записывает в NewStatsInfo.EstimatedTotalBGTime значение EstimatedBGData->CurrentValue
449   Объявляет — const int* NumResumedFromBackground = SessionStats->GetCountStatData(InstallBundleUtil::PersistentStats::ECountStatNames::NumResumedFromBackground);
450   Если (nullptr != NumResumedFromBackground)
452     Записывает в NewStatsInfo.NumResumedFromBackground значение *NumResumedFromBackground
458   Объявляет — const int* NumResumedFromLaunch = SessionStats->GetCountStatData(InstallBundleUtil::PersistentStats::ECountStatNames::NumResumedFromLaunch);
459   Если (nullptr != NumResumedFromLaunch)
461     Записывает в NewStatsInfo.NumResumedFromLaunch значение *NumResumedFromLaunch
467   Объявляет — const int* NumBackgrounded = SessionStats->GetCountStatData(InstallBundleUtil::PersistentStats::ECountStatNames::NumBackgrounded);
468   Если (nullptr != NumBackgrounded)
470     Записывает в NewStatsInfo.NumBackgrounded значение *NumBackgrounded
475   Объявляет — TArray<FString> BundleNames;
476   Вызывает SessionStats->GetRequiredBundles(BundleNames)
478   Объявляет — TSharedRef< TJsonWriter<TCHAR, TCondensedJsonPrintPolicy<TCHAR>> > BundleStatsJsonWriter = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>::Create(&NewStatsInfo.BundleStats);
481   Вызывает BundleStatsJsonWriter->WriteArrayStart()
483   Перебор — for (const FString& BundleName : BundleNames)
485     Если (NewStatsInfo.RequiredBundleNames.IsEmpty())
487       Записывает в NewStatsInfo.RequiredBundleNames значение BundleName
489     Иначе
491       Вызывает NewStatsInfo.RequiredBundleNames.Append(TEXT(", ") + BundleName)
494     Объявляет — FName BundleNameAsFName = FName(*BundleName);
495     Объявляет — InstallBundleUtil::PersistentStats::FBundlePersistentStats* BundleStats = PerBundlePersistentStatMap.Find(BundleNameAsFName);
496     Если (nullptr != BundleStats)
499       Вызывает BundleStatsJsonWriter->WriteObjectStart()
501       Вызывает BundleStats->ToJson(BundleStatsJsonWriter, true)
503       Вызывает BundleStatsJsonWriter->WriteObjectEnd()
507       Объявляет — const InstallBundleUtil::PersistentStats::FPersistentTimerData* RealChunkDBDownloadTimeStat = BundleStats->GetTimingStatData(InstallBundleUtil::PersistentStats::ETimingStatNames::ChunkDBDownloadTime_Real);
508       Если (nullptr != RealChunkDBDownloadTimeStat)
510         Если (RealChunkDBDownloadTimeStat->CurrentValue > NewStatsInfo.RealChunkDBDownloadTime)
512           Записывает в NewStatsInfo.RealChunkDBDownloadTime значение RealChunkDBDownloadTimeStat->CurrentValue
519       Объявляет — const InstallBundleUtil::PersistentStats::FPersistentTimerData* ActivePSOTimeStat = BundleStats->GetTimingStatData(InstallBundleUtil::PersistentStats::ETimingStatNames::PSOTime_FG);
520       Если (nullptr != ActivePSOTimeStat)
522         Если (ActivePSOTimeStat->CurrentValue > NewStatsInfo.ActivePSOTime)
524           Записывает в NewStatsInfo.ActivePSOTime значение ActivePSOTimeStat->CurrentValue
531       Объявляет — const InstallBundleUtil::PersistentStats::FPersistentTimerData* ActiveChunkDBDownloadTimeStat = BundleStats->GetTimingStatData(InstallBundleUtil::PersistentStats::ETimingStatNames::ChunkDBDownloadTime_FG);
532       Если (nullptr != ActiveChunkDBDownloadTimeStat)
534         Обновляет NewStatsInfo.ActiveChunkDBDownloadTime операцией += с ActiveChunkDBDownloadTimeStat->CurrentValue
540       Объявляет — const InstallBundleUtil::PersistentStats::FPersistentTimerData* EstimatedBackgroundChunkDBDownloadTimeStat = BundleStats->GetTimingStatData(InstallBundleUtil::PersistentStats::ETimingStatNames::ChunkDBDownloadTime_BG);
541       Если (nullptr != EstimatedBackgroundChunkDBDownloadTimeStat)
543         Обновляет NewStatsInfo.EstimatedBackgroundChunkDBDownloadTime операцией += с EstimatedBackgroundChunkDBDownloadTimeStat->CurrentValue
549       Объявляет — const InstallBundleUtil::PersistentStats::FPersistentTimerData* ActiveInstallTimeStat = BundleStats->GetTimingStatData(InstallBundleUtil::PersistentStats::ETimingStatNames::InstallTime_FG);
550       Если (nullptr != ActiveInstallTimeStat)
552         Обновляет NewStatsInfo.ActiveInstallTime операцией += с ActiveInstallTimeStat->CurrentValue
558       Объявляет — const InstallBundleUtil::PersistentStats::FPersistentTimerData* EstimatedBGInstallTimeStat = BundleStats->GetTimingStatData(InstallBundleUtil::PersistentStats::ETimingStatNames::InstallTime_BG);
559       Если (nullptr != EstimatedBGInstallTimeStat)
561         Обновляет NewStatsInfo.EstimatedBGInstallTime операцией += с EstimatedBGInstallTimeStat->CurrentValue
567       Объявляет — const InstallBundleUtil::PersistentStats::FPersistentTimerData* EstimatedBGPSOTimeStat = BundleStats->GetTimingStatData(InstallBundleUtil::PersistentStats::ETimingStatNames::PSOTime_BG);
568       Если (nullptr != EstimatedBGPSOTimeStat)
570         Обновляет NewStatsInfo.EstimatedBGPSOTime операцией += с EstimatedBGPSOTimeStat->CurrentValue
576       Объявляет — FBundleAnalyticsData& BundleData = BundleAnalyticsDataMap.FindOrAdd(BundleName);
579       Вызывает SourcesThatDidWork.Append(BundleData.BundleSourcesThatDidWorkMap)
586   Вызывает BundleStatsJsonWriter->WriteArrayEnd()
587   Вызывает BundleStatsJsonWriter->Close()
591 Перебор — for (FInstallBundleSourceType BundleSourceType : SourcesThatDidWork)
593   Если (NewStatsInfo.BundleSourcesThatDidWork.IsEmpty())
595     Записывает в NewStatsInfo.BundleSourcesThatDidWork значение BundleSourceType.GetName()
597   Иначе
599     Вызывает NewStatsInfo.BundleSourcesThatDidWork.Append(TEXT(", "))
600     Вызывает NewStatsInfo.BundleSourcesThatDidWork.Append(BundleSourceType.GetName())
605 Объявляет — FSessionAnalyticsData& FoundData = SessionAnalyticsDataMap.FindOrAdd(SessionName);
606 Записывает в NewStatsInfo.bRequiresDownload значение FoundData.bRequiresDownload
607 Записывает в NewStatsInfo.bRequiresInstall значение FoundData.bRequiresInstall
609 Возвращает MoveTemp(NewStatsInfo)
```

<a id="sym-231718"></a>

## InstallBundleManagerUtil::FPersistentStatContainer::FPersistentStatsInformation::FillOutAnalyticsArrayWithData

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 612 · function

```
void InstallBundleManagerUtil::FPersistentStatContainer::FPersistentStatsInformation::FillOutAnalyticsArrayWithData(TArray<FAnalyticsEventAttribute> & OutAnalyticsArray) const
```

Границы Ctags · строки 612–641

```
614 Объявляет — const bool bRequiresUpdate = (bRequiresDownload || bRequiresInstall);
616 Вызывает AppendAnalyticsEventAttributeArray(OutAnalyticsArray, TEXT("SessionName"), SessionName, TEXT("RequiredBundleNames"), RequiredBundleNames, TEXT("BundleStats"), BundleStats, TEXT("NumBackgrounded"), NumBackgrounded, TEXT("NumResumedFromBackground"), NumResumedFromBackground, TEXT("NumResumedFromLaunch"), NumResumedFromLaunch, TEXT("RealTotalTime"), RealTotalTime, TEXT("ActiveTotalTime"), ActiveTotalTime, TEXT("EstimatedTotalBGTime"), EstimatedTotalBGTime, TEXT("RealChunkDBDownloadTime"), RealChunkDBDownloadTime, TEXT("ActiveChunkDBDownloadTime"), ActiveChunkDBDownloadTime, TEXT("EstimatedBackgroundChunkDBDownloadTime"), EstimatedBackgroundChunkDBDownloadTime, TEXT("ActiveInstallTime"), ActiveInstallTime, TEXT("EstimatedBGInstallTime"), EstimatedBGInstallTime, TEXT("ActivePSOTime"), ActivePSOTime, TEXT("EstimatedBGPSOTime"), EstimatedBGPSOTime, TEXT("bRequiresDownload"), bRequiresDownload, TEXT("bRequiresInstall"), bRequiresInstall, TEXT("bRequiresUpdate"), bRequiresUpdate, TEXT("BundleSourcesThatDidWork"), BundleSourcesThatDidWork)
```

<a id="sym-231719"></a>

## InstallBundleManagerAnalytics::FireEvent_InitBundleManagerComplete

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 646 · function

```
void InstallBundleManagerAnalytics::FireEvent_InitBundleManagerComplete(IAnalyticsProviderET * AnalyticsProvider,const bool bCanRetry,const FString InitResultString)
```

AST · строки 646–658

```
650 Если (AnalyticsProvider == nullptr || InstallBundleUtil::FInstallBundleSuppressAnalytics::IsEnabled())
652   Завершает вызов без значения
655 Вызывает AnalyticsProvider->RecordEvent(TEXT("InstallBundleManager.InitComplete"), MakeAnalyticsEventAttributeArray( TEXT("CanRetry"), bCanRetry, TEXT("InitResultString"), InitResultString))
```

<a id="sym-231720"></a>

## InstallBundleManagerAnalytics::FireEvent_BundleManagerCacheStats

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 660 · function

```
void InstallBundleManagerAnalytics::FireEvent_BundleManagerCacheStats(IAnalyticsProviderET * AnalyticsProvider,const FInstallBundleCacheStats & Stats)
```

AST · строки 660–673

```
662 Если (AnalyticsProvider == nullptr || InstallBundleUtil::FInstallBundleSuppressAnalytics::IsEnabled())
664   Завершает вызов без значения
667 Вызывает AnalyticsProvider->RecordEvent(TEXT("InstallBundleManager.CacheStats"), MakeAnalyticsEventAttributeArray( TEXT("CacheName"), Stats.CacheName, TEXT("MaxSize"), Stats.MaxSize, TEXT("UsedSize"), Stats.UsedSize, TEXT("ReservedSize"), Stats.ReservedSize, TEXT("FreeSize"), Stats.FreeSize))
```

<a id="sym-231721"></a>

## InstallBundleManagerAnalytics::FireEvent_InitBundleSourceBulkComplete

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 675 · function

```
void InstallBundleManagerAnalytics::FireEvent_InitBundleSourceBulkComplete(IAnalyticsProviderET * AnalyticsProvider,const FString InitResultString)
```

AST · строки 675–684

```
677 Если (AnalyticsProvider == nullptr || InstallBundleUtil::FInstallBundleSuppressAnalytics::IsEnabled())
679   Завершает вызов без значения
682 Вызывает AnalyticsProvider->RecordEvent(TEXT("InstallBundleManager.InitBundleSourceBulkComplete"), MakeAnalyticsEventAttributeArray( TEXT("InitResultString"), InitResultString))
```

<a id="sym-231722"></a>

## InstallBundleManagerAnalytics::FireEvent_InitBundleSourcePlayGoComplete

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 686 · function

```
void InstallBundleManagerAnalytics::FireEvent_InitBundleSourcePlayGoComplete(IAnalyticsProviderET * AnalyticsProvider,const FString InitResultString)
```

AST · строки 686–695

```
688 Если (AnalyticsProvider == nullptr || InstallBundleUtil::FInstallBundleSuppressAnalytics::IsEnabled())
690   Завершает вызов без значения
693 Вызывает AnalyticsProvider->RecordEvent(TEXT("InstallBundleManager.InitBundleSourcePlayGoComplete"), MakeAnalyticsEventAttributeArray( TEXT("InitResultString"), InitResultString))
```

<a id="sym-231723"></a>

## InstallBundleManagerAnalytics::FireEvent_InitBundleSourceIntelligentDeliveryComplete

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 697 · function

```
void InstallBundleManagerAnalytics::FireEvent_InitBundleSourceIntelligentDeliveryComplete(IAnalyticsProviderET * AnalyticsProvider,const FString InitResultString)
```

AST · строки 697–706

```
699 Если (AnalyticsProvider == nullptr || InstallBundleUtil::FInstallBundleSuppressAnalytics::IsEnabled())
701   Завершает вызов без значения
704 Вызывает AnalyticsProvider->RecordEvent(TEXT("InstallBundleManager.InitBundleSourceIntelligentDeliveryComplete"), MakeAnalyticsEventAttributeArray( TEXT("InitResultString"), InitResultString))
```

<a id="sym-231724"></a>

## InstallBundleManagerAnalytics::FireEvent_InitBundleSourcePlatformChunkInstallComplete

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 708 · function

```
void InstallBundleManagerAnalytics::FireEvent_InitBundleSourcePlatformChunkInstallComplete(IAnalyticsProviderET * AnalyticsProvider,const FString InitResultString)
```

AST · строки 708–717

```
710 Если (AnalyticsProvider == nullptr || InstallBundleUtil::FInstallBundleSuppressAnalytics::IsEnabled())
712   Завершает вызов без значения
715 Вызывает AnalyticsProvider->RecordEvent(TEXT("InstallBundleManager.InitBundleSourcePlatformChunkInstallComplete"), MakeAnalyticsEventAttributeArray( TEXT("InitResultString"), InitResultString))
```

<a id="sym-231725"></a>

## InstallBundleManagerAnalytics::FireEvent_InitBundleSourcePlatformDLCComplete

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 719 · function

```
void InstallBundleManagerAnalytics::FireEvent_InitBundleSourcePlatformDLCComplete(IAnalyticsProviderET * AnalyticsProvider,const FString InitResultString)
```

AST · строки 719–728

```
721 Если (AnalyticsProvider == nullptr || InstallBundleUtil::FInstallBundleSuppressAnalytics::IsEnabled())
723   Завершает вызов без значения
726 Вызывает AnalyticsProvider->RecordEvent(TEXT("InstallBundleManager.InitBundleSourcePlatformDLCComplete"), MakeAnalyticsEventAttributeArray( TEXT("InitResultString"), InitResultString))
```

<a id="sym-231726"></a>

## InstallBundleManagerAnalytics::FireEvent_BundleLatestClientCheckComplete

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 730 · function

```
void InstallBundleManagerAnalytics::FireEvent_BundleLatestClientCheckComplete(IAnalyticsProviderET * AnalyticsProvider,const FString & BundleName,bool bSkippedCheck,FString SkipReason,bool bShouldPatch,bool bRequestFailed)
```

AST · строки 730–759

```
742 Ветка препроцессора — #if 0
743   Если (AnalyticsProvider == nullptr || InstallBundleUtil::FInstallBundleSuppressAnalytics::IsEnabled())
745     Завершает вызов без значения
748   Объявляет — const FString PlatformName = ANSI_TO_TCHAR(FPlatformProperties::IniPlatformName());
749   Объявляет — const FString BuildVersionWithPlatform = FString::Printf(TEXT("%s-%s"), FApp::GetBuildVersion(), *PlatformName);
751   Вызывает AnalyticsProvider->RecordEvent(TEXT("InstallBundleManager.BundleLatestClientCheckComplete"), MakeAnalyticsEventAttributeArray( TEXT("BundleName"), BundleName, TEXT("AppVersion"), BuildVersionWithPlatform, TEXT("SkippedCheck"), bSkippedCheck, TEXT("SkipReason"), SkipReason, TEXT("ShouldPatch"), bShouldPatch, TEXT("RequestFailed"), bRequestFailed))
```

<a id="sym-231727"></a>

## InstallBundleManagerAnalytics::FireEvent_BundleRequestStarted

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 761 · function

```
void InstallBundleManagerAnalytics::FireEvent_BundleRequestStarted(IAnalyticsProviderET * AnalyticsProvider,const FString & BundleName)
```

AST · строки 761–770

```
763 Если (AnalyticsProvider == nullptr || InstallBundleUtil::FInstallBundleSuppressAnalytics::IsEnabled())
765   Завершает вызов без значения
768 Вызывает AnalyticsProvider->RecordEvent(TEXT("InstallBundleManager.BundleRequestStarted"), MakeAnalyticsEventAttributeArray( TEXT("BundleName"), BundleName))
```

<a id="sym-231728"></a>

## InstallBundleManagerAnalytics::FireEvent_BundleRequestStartedDetailed

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 772 · function

```
void InstallBundleManagerAnalytics::FireEvent_BundleRequestStartedDetailed(IAnalyticsProviderET * AnalyticsProvider,const FString & BundleName,const FString & PreviousManifest,const FString & CurrentManifest,const FString & CurrentVersion)
```

AST · строки 772–787

```
777 Если (AnalyticsProvider == nullptr || InstallBundleUtil::FInstallBundleSuppressAnalytics::IsEnabled())
779   Завершает вызов без значения
782 Вызывает AnalyticsProvider->RecordEvent(TEXT("InstallBundleManager.BundleRequestStartedDetailed"), MakeAnalyticsEventAttributeArray( TEXT("BundleName"), BundleName, TEXT("PreviousManifest"), PreviousManifest, TEXT("CurrentManifest"), CurrentManifest, TEXT("CurrentVersion"), CurrentVersion))
```

<a id="sym-231729"></a>

## InstallBundleManagerAnalytics::FireEvent_BundleRequestComplete

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 789 · function

```
void InstallBundleManagerAnalytics::FireEvent_BundleRequestComplete(IAnalyticsProviderET * AnalyticsProvider,const FString & BundleName,bool bDidInstall,const FString & Result,const InstallBundleUtil::FContentRequestStats & TimingStats)
```

AST · строки 789–814

```
795 Если (AnalyticsProvider == nullptr || InstallBundleUtil::FInstallBundleSuppressAnalytics::IsEnabled())
797   Завершает вызов без значения
800 Объявляет — TArray<FAnalyticsEventAttribute> Attributes = MakeAnalyticsEventAttributeArray( TEXT("BundleName"), BundleName, TEXT("DidInstall"), bDidInstall, TEXT("Result"), Result, TEXT("Total_Time"), TimingStats.GetElapsedTime());
806 Вызывает Attributes.Reserve(Attributes.Num() + TimingStats.StateStats.Num())
808 Перебор — for (const TPair<FString, InstallBundleUtil::FContentRequestStateStats>& Pair : TimingStats.StateStats)
810   Вызывает Attributes.Add(FAnalyticsEventAttribute(Pair.Key + TEXT("_Time"), Pair.Value.GetElapsedTime()))
813 Вызывает AnalyticsProvider->RecordEvent(TEXT("InstallBundleManager.BundleRequestComplete"), MoveTemp(Attributes))
```

<a id="sym-231730"></a>

## InstallBundleManagerAnalytics::FireEvent_BundleRequestCompleteDetailed

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 816 · function

```
void InstallBundleManagerAnalytics::FireEvent_BundleRequestCompleteDetailed(IAnalyticsProviderET * AnalyticsProvider,const FString & BundleName,bool bDidInstall,const FString & Result,const InstallBundleUtil::FContentRequestStats & TimingStats,const FBundleRequestCompleteInfo & RequestCompleteInfo,const TArray<FInstallBundleChunkDownloadInfo> * ChunkDownloadInfos)
```

AST · строки 816–891

```
824 Если (AnalyticsProvider == nullptr || InstallBundleUtil::FInstallBundleSuppressAnalytics::IsEnabled())
826   Завершает вызов без значения
829 Объявляет — TArray<FAnalyticsEventAttribute> Attributes = MakeAnalyticsEventAttributeArray( TEXT("BundleName"), BundleName, TEXT("DidInstall"), bDidInstall, TEXT("Result"), Result, TEXT("Total_Time"), TimingStats.GetElapsedTime());
835 Вызывает Attributes.Reserve(Attributes.Num() + TimingStats.StateStats.Num())
837 Перебор — for (const TPair<FString, InstallBundleUtil::FContentRequestStateStats>& Pair : TimingStats.StateStats)
839   Вызывает Attributes.Add(FAnalyticsEventAttribute(Pair.Key + TEXT("_Time"), Pair.Value.GetElapsedTime()))
842 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("PreviousManfest"), RequestCompleteInfo.PreviousManifest))
843 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("CurrentManifest"), RequestCompleteInfo.CurrentManifest))
844 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("PreviousVersion"), RequestCompleteInfo.OldManifestVersion))
845 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("CurrentVersion"), RequestCompleteInfo.InstallManifestVersion))
846 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("PreviousVersionTimeStamp"), RequestCompleteInfo.OldVersionTimeStamp))
847 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("TotalDownloadedBytes"), RequestCompleteInfo.TotalDownloadedBytes))
848 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("EstimatedFullDownloadBytes"), RequestCompleteInfo.EstimatedFullDownloadBytes))
849 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("BPTErrorCode"), RequestCompleteInfo.BPTErrorCode))
850 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("DownloadType"), RequestCompleteInfo.DownloadType))
853 Если (RequestCompleteInfo.BundleDecompressionInfo.TotalCompressedBytes > 0)
855   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("TotalCompressedBytes"), RequestCompleteInfo.BundleDecompressionInfo.TotalCompressedBytes))
856   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("TotalDecompressedBytes"), RequestCompleteInfo.BundleDecompressionInfo.TotalDecompressedBytes))
857   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("TotalActuallyReadBytes"), RequestCompleteInfo.BundleDecompressionInfo.TotalActuallyReadBytes))
858   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("TotalActuallyWrittenBytes"), RequestCompleteInfo.BundleDecompressionInfo.TotalActuallyWrittenBytes))
859   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("TotalDecompressionReadTime"), RequestCompleteInfo.BundleDecompressionInfo.TotalDecompressionReadTime))
860   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("TotalDecompressionDecompressTime"), RequestCompleteInfo.BundleDecompressionInfo.TotalDecompressionDecompressTime))
861   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("TotalDecompressionWriteTime"), RequestCompleteInfo.BundleDecompressionInfo.TotalDecompressionWriteTime))
864 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("AsyncStartupDelay"), RequestCompleteInfo.AsyncStartupDelay))
865 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("AsyncExitDelay"), RequestCompleteInfo.AsyncExitDelay))
866 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("AsyncPlacedInBackground"), RequestCompleteInfo.AsyncPlacedInBackground))
868 Объявляет — FString ChunckDonwloadInfoString;
869 Объявляет — FInstallBundleManagerUtilJsonWriter JsonWriter(&ChunckDonwloadInfoString);
870 Вызывает JsonWriter.WriteArrayStart()
871 Если (ChunkDownloadInfos)
873   Перебор — for (const auto& ChunkInfo : *ChunkDownloadInfos)
875     Вызывает JsonWriter.WriteObjectStart()
877     Вызывает JsonWriter.WriteValue(TEXT("ChunkName"), ChunkInfo.ChunkName)
878     Вызывает JsonWriter.WriteValue(TEXT("ChunkFileSize"), ChunkInfo.ChunkFileSize)
879     Вызывает JsonWriter.WriteValue(TEXT("ChunkDownloadDuration"), ChunkInfo.ChunkDownloadDuration)
880     Вызывает JsonWriter.WriteValue(TEXT("FetchStartTimeUTC"), ChunkInfo.FetchStartTimeUTC.ToUnixTimestampDecimal())
881     Вызывает JsonWriter.WriteValue(TEXT("FetchEndTimeUTC"), ChunkInfo.FetchEndTimeUTC.ToUnixTimestampDecimal())
883     Вызывает JsonWriter.WriteObjectEnd()
886 Вызывает JsonWriter.WriteArrayEnd()
887 Вызывает JsonWriter.Close()
888 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("ChunkDownloadCompleteInfos"), FJsonFragment(MoveTemp(ChunckDonwloadInfoString))))
890 Вызывает AnalyticsProvider->RecordEvent(TEXT("InstallBundleManager.BundleRequestCompleteDetailed"), MoveTemp(Attributes))
```

<a id="sym-231731"></a>

## InstallBundleManagerAnalytics::FireEvent_BundleReleaseRequestStarted

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 893 · function

```
void InstallBundleManagerAnalytics::FireEvent_BundleReleaseRequestStarted(IAnalyticsProviderET * AnalyticsProvider,const FString & BundleName,bool bRemoveFilesIfPossible,bool bUnmountOnly)
```

AST · строки 893–907

```
898 Если (AnalyticsProvider == nullptr || InstallBundleUtil::FInstallBundleSuppressAnalytics::IsEnabled())
900   Завершает вызов без значения
903 Вызывает AnalyticsProvider->RecordEvent(TEXT("InstallBundleManager.BundleReleaseRequestStarted"), MakeAnalyticsEventAttributeArray( TEXT("BundleName"), BundleName, TEXT("RemoveFilesIfPossible"), bRemoveFilesIfPossible, TEXT("UnmountOnly"), bUnmountOnly))
```

<a id="sym-231732"></a>

## InstallBundleManagerAnalytics::FireEvent_BundleReleaseRequestComplete

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 909 · function

```
void InstallBundleManagerAnalytics::FireEvent_BundleReleaseRequestComplete(IAnalyticsProviderET * AnalyticsProvider,const FString & BundleName,bool bRemoveFilesIfPossible,bool bUnmountOnly,const FString & Result)
```

AST · строки 909–925

```
915 Если (AnalyticsProvider == nullptr || InstallBundleUtil::FInstallBundleSuppressAnalytics::IsEnabled())
917   Завершает вызов без значения
920 Вызывает AnalyticsProvider->RecordEvent(TEXT("InstallBundleManager.BundleReleaseRequestComplete"), MakeAnalyticsEventAttributeArray( TEXT("BundleName"), BundleName, TEXT("RemoveFilesIfPossible"), bRemoveFilesIfPossible, TEXT("UnmountOnly"), bUnmountOnly, TEXT("Result"), Result))
```

<a id="sym-231733"></a>

## InstallBundleManagerAnalytics::FireEvent_BundleEvictedFromCache

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 927 · function

```
void InstallBundleManagerAnalytics::FireEvent_BundleEvictedFromCache(IAnalyticsProviderET * AnalyticsProvider,const FString & BundleName,const FString & BundleSource,FDateTime LastAccessTime,const FString & Result)
```

AST · строки 927–942

```
929 Если (AnalyticsProvider == nullptr || InstallBundleUtil::FInstallBundleSuppressAnalytics::IsEnabled())
931   Завершает вызов без значения
934 Объявляет — FTimespan BundleAge = FDateTime::UtcNow() - LastAccessTime;
936 Вызывает AnalyticsProvider->RecordEvent(TEXT("InstallBundleManager.BundleEvictedFromCache"), MakeAnalyticsEventAttributeArray( TEXT("BundleName"), BundleName, TEXT("BundleSource"), BundleSource, TEXT("LastAccessTime"), LastAccessTime.ToString(), TEXT("BundleAgeHours"), BundleAge.GetTotalHours(), TEXT("Result"), Result))
```

<a id="sym-231734"></a>

## InstallBundleManagerAnalytics::FireEvent_BundleCacheHit

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 944 · function

```
void InstallBundleManagerAnalytics::FireEvent_BundleCacheHit(IAnalyticsProviderET * AnalyticsProvider,const FString & BundleName,const FString & BundleSource)
```

AST · строки 944–954

```
946 Если (AnalyticsProvider == nullptr || InstallBundleUtil::FInstallBundleSuppressAnalytics::IsEnabled())
948   Завершает вызов без значения
951 Вызывает AnalyticsProvider->RecordEvent(TEXT("InstallBundleManager.BundleCacheHit"), MakeAnalyticsEventAttributeArray( TEXT("BundleName"), BundleName, TEXT("BundleSource"), BundleSource))
```

<a id="sym-231735"></a>

## InstallBundleManagerAnalytics::FireEvent_BundleCacheMiss

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 956 · function

```
void InstallBundleManagerAnalytics::FireEvent_BundleCacheMiss(IAnalyticsProviderET * AnalyticsProvider,const FString & BundleName,const FString & BundleSource,bool bPatchRequired)
```

AST · строки 956–967

```
958 Если (AnalyticsProvider == nullptr || InstallBundleUtil::FInstallBundleSuppressAnalytics::IsEnabled())
960   Завершает вызов без значения
963 Вызывает AnalyticsProvider->RecordEvent(TEXT("InstallBundleManager.BundleCacheMiss"), MakeAnalyticsEventAttributeArray( TEXT("BundleName"), BundleName, TEXT("BundleSource"), BundleSource, TEXT("PatchRequired"), bPatchRequired))
```

<a id="sym-231736"></a>

## InstallBundleManagerAnalytics::FireEvent_PersistentPatchStats_StartPatching

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 969 · function

```
void InstallBundleManagerAnalytics::FireEvent_PersistentPatchStats_StartPatching(IAnalyticsProviderET * AnalyticsProvider,const InstallBundleManagerUtil::FPersistentStatContainer::FPersistentStatsInformation & PersistentStatInformation)
```

AST · строки 969–980

```
971 Если (AnalyticsProvider == nullptr || InstallBundleUtil::FInstallBundleSuppressAnalytics::IsEnabled())
973   Завершает вызов без значения
976 Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
977 Вызывает PersistentStatInformation.FillOutAnalyticsArrayWithData(Attributes)
979 Вызывает AnalyticsProvider->RecordEvent(TEXT("PersistentPatchStats.StartPatching"), MoveTemp(Attributes))
```

<a id="sym-231737"></a>

## InstallBundleManagerAnalytics::FireEvent_PersistentPatchStats_EndPatching

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 982 · function

```
void InstallBundleManagerAnalytics::FireEvent_PersistentPatchStats_EndPatching(IAnalyticsProviderET * AnalyticsProvider,const InstallBundleManagerUtil::FPersistentStatContainer::FPersistentStatsInformation & PersistentStatInformation)
```

AST · строки 982–993

```
984 Если (AnalyticsProvider == nullptr || InstallBundleUtil::FInstallBundleSuppressAnalytics::IsEnabled())
986   Завершает вызов без значения
989 Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
990 Вызывает PersistentStatInformation.FillOutAnalyticsArrayWithData(Attributes)
992 Вызывает AnalyticsProvider->RecordEvent(TEXT("PersistentPatchStats.EndPatching"), MoveTemp(Attributes))
```

<a id="sym-231738"></a>

## InstallBundleManagerAnalytics::FireEvent_PersistentPatchStats_Background

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 995 · function

```
void InstallBundleManagerAnalytics::FireEvent_PersistentPatchStats_Background(IAnalyticsProviderET * AnalyticsProvider,const InstallBundleManagerUtil::FPersistentStatContainer::FPersistentStatsInformation & PersistentStatInformation)
```

AST · строки 995–1006

```
997 Если (AnalyticsProvider == nullptr || InstallBundleUtil::FInstallBundleSuppressAnalytics::IsEnabled())
999   Завершает вызов без значения
1002 Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
1003 Вызывает PersistentStatInformation.FillOutAnalyticsArrayWithData(Attributes)
1005 Вызывает AnalyticsProvider->RecordEvent(TEXT("PersistentPatchStats.Background"), MoveTemp(Attributes))
```

<a id="sym-231739"></a>

## InstallBundleManagerAnalytics::FireEvent_PersistentPatchStats_Foreground

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleManagerUtil.cpp, строка 1008 · function

```
void InstallBundleManagerAnalytics::FireEvent_PersistentPatchStats_Foreground(IAnalyticsProviderET * AnalyticsProvider,const InstallBundleManagerUtil::FPersistentStatContainer::FPersistentStatsInformation & PersistentStatInformation)
```

AST · строки 1008–1019

```
1010 Если (AnalyticsProvider == nullptr || InstallBundleUtil::FInstallBundleSuppressAnalytics::IsEnabled())
1012   Завершает вызов без значения
1015 Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
1016 Вызывает PersistentStatInformation.FillOutAnalyticsArrayWithData(Attributes)
1018 Вызывает AnalyticsProvider->RecordEvent(TEXT("PersistentPatchStats.Foreground"), MoveTemp(Attributes))
```

<a id="sym-231740"></a>

## FBulkBuildBundleMapJsonInfo::FJsonBundleNameWrapper::FJsonBundleNameWrapper

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourceBulk.cpp, строка 41 · function

```
FBulkBuildBundleMapJsonInfo::FJsonBundleNameWrapper::FJsonBundleNameWrapper()
```

AST · строки 41–43

```
42 Инициализирует — : BundleName()
43 Пустое тело функции.
```

<a id="sym-231741"></a>

## FBulkBuildBundleMapJsonInfo::LoadFromFile

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourceBulk.cpp, строка 50 · function

```
END_JSON_SERIALIZER bool FBulkBuildBundleMapJsonInfo::LoadFromFile(FStringView FilePath)
```

AST · строки 50–68

```
52 Объявляет — FString JSONStringOnDisk;
53 Если (FPaths::FileExists(FilePath.GetData()))
55   Вызывает FFileHelper::LoadFileToString(JSONStringOnDisk, FilePath.GetData())
58 Если (!JSONStringOnDisk.IsEmpty())
60   Возвращает ensureAlwaysMsgf( FromJson(JSONStringOnDisk), TEXT("Invalid JSON found while parsing BulkBuildBundleMapInfo from JSON: %s loaded from file:%.*s"), *JSONStringOnDisk, FilePath.Len(), FilePath.GetData())
67 Возвращает false
```

<a id="sym-231742"></a>

## FBulkBuildBundleMapJsonInfo::SaveToFile

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourceBulk.cpp, строка 70 · function

```
bool FBulkBuildBundleMapJsonInfo::SaveToFile(FStringView FilePath)
```

AST · строки 70–76

```
72 Возвращает ensureAlwaysMsgf( FFileHelper::SaveStringToFile(ToJson(), FilePath.GetData()), TEXT("Error saving Json output of FBulkBuildBundleMapInfo to %.*s"), FilePath.Len(),FilePath.GetData())
```

<a id="sym-231743"></a>

## FBulkBuildBundleMapJsonInfo::AppendEntriesToBulkBuildBundleMap

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourceBulk.cpp, строка 80 · function

```
bool FBulkBuildBundleMapJsonInfo::AppendEntriesToBulkBuildBundleMap(TArray<FString> & InOutBundleFileList,TMap<FName,TArray<FString>> & InOutBulkBuildBundles)
```

AST · строки 80–110

```
82 Объявляет — int32 OriginalBulkBuildBundleNum = InOutBulkBuildBundles.Num();
84 Если (InOutBundleFileList.Num() == 0)
86   Возвращает false
89 Цикл — for (int FileIndex = 0; FileIndex < InOutBundleFileList.Num();)
91   Объявляет — FString& FileInList = InOutBundleFileList[FileIndex];
92   Объявляет — FJsonBundleNameWrapper* FoundBundleNameString = BulkBuildBundleByFileMap.Find(FileInList);
93   Если (FoundBundleNameString)
95     Объявляет — FName BundleName(*(FoundBundleNameString->BundleName));
96     Объявляет — TArray<FString>& FoundFileList = InOutBulkBuildBundles.FindOrAdd(BundleName);
97     Вызывает FoundFileList.AddUnique(FileInList)
100     Вызывает InOutBundleFileList.RemoveAtSwap(FileIndex)
102   Иначе
104     Операция — ++FileIndex
109 Возвращает (InOutBulkBuildBundles.Num() > OriginalBulkBuildBundleNum)
```

<a id="sym-231744"></a>

## FBulkBuildBundleMapJsonInfo::IsEmpty

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourceBulk.cpp, строка 112 · function

```
bool FBulkBuildBundleMapJsonInfo::IsEmpty()
```

AST · строки 112–115

```
114 Возвращает (BulkBuildBundleByFileMap.Num() == 0)
```

<a id="sym-231745"></a>

## FBulkBuildBundleMapJsonInfo::GetBulkBuildBundleInfoCookedPath

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourceBulk.cpp, строка 118 · function

```
FStringView FBulkBuildBundleMapJsonInfo::GetBulkBuildBundleInfoCookedPath()
```

AST · строки 118–122

```
120 Объявляет — static FString CookedPath = FPaths::Combine(FPaths::ProjectContentDir(), TEXT("BulkBuildMeta"), TEXT("CachedBuilkBuildBuildInfo.json"));
121 Возвращает CookedPath
```

<a id="sym-231746"></a>

## FBulkBuildBundleMapJsonInfo::GetBulkBuildBundleInfoLocalCachedPath

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourceBulk.cpp, строка 125 · function

```
FStringView FBulkBuildBundleMapJsonInfo::GetBulkBuildBundleInfoLocalCachedPath()
```

AST · строки 125–129

```
127 Объявляет — static FString LocalCachedPath = FPaths::Combine(FPaths::ProjectUserDir(), TEXT("Saved"), TEXT("BulkBuildMeta"), TEXT("CachedBuilkBuildBuildInfo.json"));
128 Возвращает LocalCachedPath
```

<a id="sym-231747"></a>

## FBulkBuildBundleMapJsonInfo::FBulkBuildBundleMapJsonInfo

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourceBulk.cpp, строка 133 · function

```
FBulkBuildBundleMapJsonInfo::FBulkBuildBundleMapJsonInfo(const TMap<FName,TArray<FString>> & BulkBuildBundlesIn)
```

AST · строки 133–144

```
134 Инициализирует — : FBulkBuildBundleMapJsonInfo()
136 Перебор — for(const TPair<FName, TArray<FString>>& BundlePair : BulkBuildBundlesIn)
138   Перебор — for (const FString& FileName : BundlePair.Value)
140     Объявляет — FJsonBundleNameWrapper& FoundBundleName = BulkBuildBundleByFileMap.FindOrAdd(FileName);
141     Записывает в FoundBundleName.BundleName значение BundlePair.Key.ToString()
```

<a id="sym-231748"></a>

## FBulkBuildBundleMapJsonInfo::FBulkBuildBundleMapJsonInfo

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourceBulk.cpp, строка 146 · function

```
FBulkBuildBundleMapJsonInfo::FBulkBuildBundleMapJsonInfo()
```

AST · строки 146–148

```
147 Инициализирует — : BulkBuildBundleByFileMap()
148 Пустое тело функции.
```

<a id="sym-231749"></a>

## FInstallBundleSourceBulk::FInstallBundleSourceBulk

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourceBulk.cpp, строка 155 · function

```
FInstallBundleSourceBulk::FInstallBundleSourceBulk()
```

AST · строки 155–158

```
157 Записывает в TickHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FInstallBundleSourceBulk::Tick))
```

<a id="sym-231750"></a>

## FInstallBundleSourceBulk::~FInstallBundleSourceBulk

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourceBulk.cpp, строка 160 · function

```
FInstallBundleSourceBulk::~FInstallBundleSourceBulk()
```

AST · строки 160–166

```
162 Вызывает FTSTicker::RemoveTicker(TickHandle)
163 Вызывает TickHandle.Reset()
165 Вызывает InstallBundleUtil::CleanupInstallBundleAsyncIOTasks(InitAsyncTasks)
```

<a id="sym-231751"></a>

## FInstallBundleSourceBulk::Tick

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourceBulk.cpp, строка 168 · function

```
bool FInstallBundleSourceBulk::Tick(float dt)
```

AST · строки 168–178

```
170 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FInstallBundleSourceBulk_Tick)
172 Вызывает TickInit()
175 Вызывает InstallBundleUtil::FinishInstallBundleAsyncIOTasks(InitAsyncTasks)
177 Возвращает true
```

<a id="sym-231752"></a>

## FInstallBundleSourceBulk::TickInit

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourceBulk.cpp, строка 180 · function

```
void FInstallBundleSourceBulk::TickInit()
```

AST · строки 180–242

```
182 Если (!OnInitCompleteCallback.IsBound())
183   Завершает вызов без значения
185 Цикл с условием — while (InitState == EInstallBundleManagerInitState::NotInitialized && InitStepResult == EAsyncInitStepResult::Done)
187   Если (InitResult != EInstallBundleManagerInitResult::OK)
189     Если (LastInitStep != InitStep)
192       Вызывает AsyncInit_FireInitAnlaytic()
193       Записывает в LastInitStep значение InitStep
196     Если (bRetryInit)
198       Вызывает LOG_SOURCE_BULK(Warning, TEXT("Retrying initialization after %s"), LexToString(InitResult))
199       Записывает в InitResult значение EInstallBundleManagerInitResult::OK
200       Записывает в bRetryInit значение false
202     Иначе
204       Вызывает LOG_SOURCE_BULK(Warning, TEXT("Initialization Failed - %s"), LexToString(InitResult))
205       Записывает в InitState значение EInstallBundleManagerInitState::Failed
206       Выходит из ближайшего цикла или switch — break;
209   Иначе
211     Записывает в LastInitStep значение InitStep
212     Операция — ++InstallBundleUtil::CastAsUnderlying(InitStep)
215   Выбор ветви — switch (InitStep)
217     Ветка EAsyncInitStep::None
218       Вызывает LOG_SOURCE_BULK(Fatal, TEXT("Trying to use init state None"))
219       Выходит из ближайшего цикла или switch — break;
220     Ветка EAsyncInitStep::MakeBundlesForBulkBuild
221       Вызывает AsyncInit_MakeBundlesForBulkBuild()
222       Выходит из ближайшего цикла или switch — break;
223     Ветка EAsyncInitStep::Finishing
224       Вызывает AsyncInit_FireInitAnlaytic()
225       Записывает в InitState значение EInstallBundleManagerInitState::Succeeded
226       Выходит из ближайшего цикла или switch — break;
227     Ветка default
228       Вызывает LOG_SOURCE_BULK(Fatal, TEXT("Unknown Init Step %s"), LexToString(InitStep))
229       Выходит из ближайшего цикла или switch — break;
233 Если (InitState == EInstallBundleManagerInitState::Succeeded || InitState == EInstallBundleManagerInitState::Failed)
235   Объявляет — FInstallBundleSourceAsyncInitInfo InitInfo;
236   Записывает в InitInfo.Result значение InitResult
237   Записывает в InitInfo.bShouldUseFallbackSource значение false
239   Вызывает OnInitCompleteCallback.Execute(AsShared(), MoveTemp(InitInfo))
240   Записывает в OnInitCompleteCallback значение nullptr
```

<a id="sym-231753"></a>

## FInstallBundleSourceBulk::AsyncInit_FireInitAnlaytic

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourceBulk.cpp, строка 244 · function

```
void FInstallBundleSourceBulk::AsyncInit_FireInitAnlaytic()
```

AST · строки 244–251

```
246 Вызывает LOG_SOURCE_BULK(Display, TEXT("Fire Init Analytic: %s"), LexToString(InitResult))
248 Вызывает InstallBundleManagerAnalytics::FireEvent_InitBundleSourceBulkComplete(AnalyticsProvider.Get(), LexToString(InitResult))
250 Записывает в InitStepResult значение EAsyncInitStepResult::Done
```

<a id="sym-231754"></a>

## FInstallBundleSourceBulk::AsyncInit_MakeBundlesForBulkBuild

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourceBulk.cpp, строка 253 · function

```
void FInstallBundleSourceBulk::AsyncInit_MakeBundlesForBulkBuild()
```

AST · строки 253–585

```
255 Вызывает LOG_SOURCE_BULK(Display, TEXT("Making Bundles for Bulk Build"))
257 Записывает в InitStepResult значение EAsyncInitStepResult::Waiting
259 Объявляет — TArray<FString> PakSearchDirs;
260 Вызывает FPakPlatformFile::GetPakFolders(FCommandLine::Get(), PakSearchDirs)
263 Объявляет — bool bOnlyGatherPaksInBulkData = false;
264 Если (!GConfig->GetBool(TEXT("InstallBundleSource.Bulk.MiscSettings"), TEXT("bOnlyGatherPaksInBulkData"), bOnlyGatherPaksInBulkData, GInstallBundleIni))
266   Записывает в bOnlyGatherPaksInBulkData значение false
269 Объявляет — TSharedPtr<TArray<FString>, ESPMode::ThreadSafe> FoundFiles = MakeShared<TArray<FString>, ESPMode::ThreadSafe>();
270 Вызывает InstallBundleUtil::StartInstallBundleAsyncIOTask(InitAsyncTasks, [FoundFiles, PakSearchDirs=MoveTemp(PakSearchDirs), ContentDir=FPaths::ProjectContentDir(), bOnlyGatherPaksInBulkData]() { // Custom visitor because we need to deal with multiple extensions class FFindBulkFilesVisitor : public IPlatformFile::FDirectoryVisitor { public: FRWLock FoundFilesLock; TArray<FString>& FoundFiles; bool bOnlyGatherPaksInBulkData; FFindBulkFilesVisitor(TArray<FString>& InFoundFiles, bool bInOnlyGatherPaksInBulkData) : IPlatformFile::FDirectoryVisitor(EDirectoryVisitorFlags::ThreadSafe) , FoundFiles(InFoundFiles) , bOnlyGatherPaksInBulkData(bInOnlyGatherPaksInBulkData) {} virtual bool Visit(const TCHAR* FilenameOrDirectory, bool bIsDirectory) override { const FStringView FileExtensions[] = { TEXTVIEW(".pak"), TEXTVIEW(".uondemandtoc") }; if (!bIsDirectory) { bool bFound = !bOnlyGatherPaksInBulkData; if (!bFound) { FStringView PathExtension = FPathViews::GetExtension(FilenameOrDirectory, true); for (FStringView Extension : FileExtensions) { if (PathExtension == Extension) { bFound = true; break; } } } if (bFound) { FString FileName(FilenameOrDirectory); FRWScopeLock ScopeLock(FoundFilesLock, SLT_Write); FoundFiles.Emplace(MoveTemp(FileName)); } } return true; } }; FFindBulkFilesVisitor Visitor(*FoundFiles, bOnlyGatherPaksInBulkData); for (const FString& SearchDir : PakSearchDirs) { FPlatformFileManager::Get().GetPlatformPhysical().IterateDirectoryRecursively(*SearchDir, Visitor); } }, [this, FoundFiles]() { //First load any existing BulkBuildBundleIni entries and use those to sort FoundFiles into bundles const bool bHasAnyFilesToParse = FoundFiles.IsValid() && (FoundFiles->Num() > 0); // TODO: this cache is incompatible with bundle subsets. Its also unclear if its still needed, so I'm disabling it for now
		// bool bDidLoadAllFilesFromMetadata = bHasAnyFilesToParse ? TryLoadBulkBuildBundleMetadata(*FoundFiles, BulkBuildBundles) : false;
		bool bDidLoadAllFilesFromMetadata = false;

		// Prune out any remaining paks that were mounted at startup
		for (int i = 0; i < FoundFiles->Num();)
		{
			const FString& File = (*FoundFiles)[i];
			if (File.MatchesWildcard(FPakPlatformFile::GetMountStartupPaksWildCard()))
			{
				FoundFiles->RemoveAtSwap(i);
			}
			else
			{
				++i;
			}
		}

		//Still files left that weren't in the Metadata or StartupPaksWildcard, so we have files that will be manually parsed if (FoundFiles->Num() > 0) { bDidLoadAllFilesFromMetadata = false; } LOG_SOURCE_BULK(Display, TEXT("Loaded %d Bundle Information from BulkBuildBundles Cache. %d Files Remaining."), BulkBuildBundles.Num(), FoundFiles->Num()); TArray<FString> SectionNames; const FConfigFile* InstallBundleConfig = GConfig->FindConfigFile(GInstallBundleIni); if (InstallBundleConfig) { for (const TPair<FString, FConfigSection>& Pair : *InstallBundleConfig) { if (Pair.Key.StartsWith(InstallBundleUtil::GetInstallBundleSectionPrefix())) { SectionNames.Add(Pair.Key); } } //Skip sorting SectionNames if we have already loaded everything as we will not be applying any regex anyway if (!bDidLoadAllFilesFromMetadata) { // Bundle regex need to be applied in order SectionNames.StableSort([InstallBundleConfig](const FString& SectionA, const FString& SectionB) -> bool { int32 BundleAOrder = INT_MAX; int32 BundleBOrder = INT_MAX; if (!InstallBundleConfig->GetInt(*SectionA, TEXT("Order"), BundleAOrder)) { LOG_SOURCE_BULK(Warning, TEXT("Bundle Section %s doesn't have an order"), *SectionA); } if (!InstallBundleConfig->GetInt(*SectionB, TEXT("Order"), BundleBOrder)) { LOG_SOURCE_BULK(Warning, TEXT("Bundle Section %s doesn't have an order"), *SectionB); } return BundleAOrder < BundleBOrder; }); } //Ensure all known sections are appended to the BulkBuildBundles Map even if they have no files for (const FString& Section : SectionNames) { const FString BundleName = Section.RightChop(InstallBundleUtil::GetInstallBundleSectionPrefix().Len()); BulkBuildBundles.FindOrAdd(FName(*BundleName)); } TSharedPtr<IInstallBundleManager> BundleManger = IInstallBundleManager::GetPlatformInstallBundleManager(); //If we had files remaining to manually parse, now sort the remaining files into bundles if (!bDidLoadAllFilesFromMetadata) { TRACE_CPUPROFILER_EVENT_SCOPE(FInstallBundleSourceBulk_MatchFiles); struct FSectionParallelData { FString BundleName; TBitArray<> MatchedFiles; bool bAnyMatches; }; TArray<FSectionParallelData> ParallelData; ParallelData.AddDefaulted(SectionNames.Num()); // If the file was matched by a bundle with higher priority we can skip it // Used as an optimization - don't trust the value in here!
				TArray<std::atomic<int32>> MatchedBy;
				MatchedBy.AddDefaulted(FoundFiles->Num());
				for (int32 I = 0; I < MatchedBy.Num(); ++I)
				{
					MatchedBy[I] = INT32_MAX;
				}
				
				EParallelForFlags ParallelFlags = EParallelForFlags::Unbalanced;
				
				bool bParallelRegexMatching = true;
				
				// Search configs if we should MT
				{
					GConfig->GetBool(TEXT("InstallBundleSource.Bulk.MiscSettings"), TEXT("bParallelRegexMatching"), bParallelRegexMatching, GInstallBundleIni);
	
					if (const FString* ParallelMatchingVar = FPlatformMisc::GetConfigRulesVariable(TEXT("bParallelRegexMatching")))
					{
						bParallelRegexMatching = FCString::ToBool(**ParallelMatchingVar);
					}
					
#if !UE_BUILD_SHIPPING
					if (FParse::Param(FCommandLine::Get(), TEXT("NoParallelBundleRegexMatching")))
					{
						bParallelRegexMatching = false;
					}
#endif // !UE_BUILD_SHIPPING
				}
				
				if (!bParallelRegexMatching)
				{
					ParallelFlags |= EParallelForFlags::ForceSingleThread;
				}
				
				// Match found files for each section in parallel
				ParallelFor(SectionNames.Num(), [&](int32 SectionIndex)
				{
					const FString& Section = SectionNames[SectionIndex];
					FString BundleName = Section.RightChop(InstallBundleUtil::GetInstallBundleSectionPrefix().Len());
					FSectionParallelData& Data = ParallelData[SectionIndex];
					Data.BundleName = BundleName;
					Data.MatchedFiles.Init(false, FoundFiles->Num());
					Data.bAnyMatches = false;

					TArray<FString> StrSearchRegexPatterns;
					InstallBundleConfig->GetArray(*Section, TEXT("FileRegex"), StrSearchRegexPatterns);

					if (StrSearchRegexPatterns.IsEmpty())
					{
						return;
					}

					TArray<FString> BundleSubsets;
					InstallBundleConfig->GetArray(*Section, TEXT("Subsets"), BundleSubsets);
					const int32 iSubset = BundleSubsets.IsEmpty() ? INDEX_NONE : BundleManger->SelectBundleSubset(BundleName, BundleSubsets);

					TArray<FString> StrSubsetSearchRegexPatterns;
					if (BundleSubsets.IsValidIndex(iSubset))
					{
						const FString SubsetSection = InstallBundleUtil::GetInstallBundleSubsetSectionPrefix() + BundleSubsets[iSubset];
						InstallBundleConfig->GetArray(*SubsetSection, TEXT("FileRegex"), StrSubsetSearchRegexPatterns);
					}
					
					TArray<FRegexPattern> SearchRegexPatterns;
					SearchRegexPatterns.Reserve(StrSearchRegexPatterns.Num());
					for (const FString& Str : StrSearchRegexPatterns)
					{
						SearchRegexPatterns.Emplace(Str, ERegexPatternFlags::CaseInsensitive);
					}

					TArray<FRegexPattern> SubsetSearchRegexPatterns;
					SubsetSearchRegexPatterns.Reserve(StrSubsetSearchRegexPatterns.Num());
					for (const FString& Str : StrSubsetSearchRegexPatterns)
					{
						SubsetSearchRegexPatterns.Emplace(Str, ERegexPatternFlags::CaseInsensitive);
					}
					
					for (int32 I = 0; I < FoundFiles->Num(); ++I)
					{
						// Skip if file was already matched by a bundle with higher order
						if (MatchedBy[I].load(std::memory_order_relaxed) <= SectionIndex)
						{
							continue;
						}
						
						FString& File = (*FoundFiles)[I];

						bool bMatches = false;
						for (const FRegexPattern& Pattern : SearchRegexPatterns)
						{
							if (FRegexMatcher(Pattern, File).FindNext())
							{
								bMatches = true;
								break;
							}
						}

						if (!bMatches)
						{
							continue;
						}

						LOG_SOURCE_BULK(Verbose, TEXT("Adding %s to Bundle %s"), *File, *BundleName);

						bMatches = SubsetSearchRegexPatterns.IsEmpty();
						for (const FRegexPattern& Pattern : SubsetSearchRegexPatterns)
						{
							if (FRegexMatcher(Pattern, File).FindNext())
							{
								bMatches = true;
								break;
							}
						}
						
						// This should really be a locked min - which we don't have. // Would have to be a CAS loop but from my testing that was slower than doing this. // This will give us some false positives but it's "good enough" and saves quite a bit of time. if (MatchedBy[I].load(std::memory_order_relaxed) > SectionIndex) { MatchedBy[I].store(SectionIndex, std::memory_order_relaxed); } Data.MatchedFiles[I] = bMatches; Data.bAnyMatches |= bMatches; if (!bMatches) { LOG_SOURCE_BULK(Verbose, TEXT("Excluded %s from Bundle %s with subset %s"), *File, *BundleName, *BundleSubsets[iSubset]); } } }, ParallelFlags); // We want files to be added to the BulkBuildBundles in the order that they are defined in SectionNames TBitArray<> FoundFilesBits; FoundFilesBits.Init(false, FoundFiles->Num()); for (int32 SectionIndex = 0; SectionIndex < SectionNames.Num(); ++SectionIndex) { FSectionParallelData& Data = ParallelData[SectionIndex]; if (Data.bAnyMatches) { TArray<FString>& BundleFileList = BulkBuildBundles.FindChecked(FName(*Data.BundleName)); for (int32 I = 0; I < FoundFiles->Num(); ++I) { FString& File = (*FoundFiles)[I]; if (Data.MatchedFiles[I] && !FoundFilesBits[I]) { FoundFilesBits[I] = true; BundleFileList.AddUnique(MoveTemp(File)); } } } } } } //See if we should serialize out the manually parsed results /*if (!bDidLoadAllFilesFromMetadata) { bool bShouldSerializeMissingBulkBuildDataIni = false; if (!GConfig->GetBool(TEXT("InstallBundleSource.Bulk.MiscSettings"), TEXT("bShouldSerializeMissingBulkBuildDataIni"), bShouldSerializeMissingBulkBuildDataIni, GInstallBundleIni)) { bShouldSerializeMissingBulkBuildDataIni = false; } if (bShouldSerializeMissingBulkBuildDataIni) { SerializeBulkBuildBundleMetadata(BulkBuildBundles); } }*/ LOG_SOURCE_BULK(Display, TEXT("Finished Making Bundles for Bulk Build")); InitStepResult = EAsyncInitStepResult::Done; })
```

<a id="sym-231755"></a>

## FInstallBundleSourceBulk::AsyncInit_MakeBundlesForBulkBuild::__anon28bcb8be0102

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourceBulk.cpp, строка 272 · function

```
FInstallBundleSourceBulk::AsyncInit_MakeBundlesForBulkBuild::__anon28bcb8be0102()
```

Лямбда AST · строки 272–323

```
271 Захват лямбды — [FoundFiles, PakSearchDirs=MoveTemp(PakSearchDirs), ContentDir=FPaths::ProjectContentDir(), bOnlyGatherPaksInBulkData]
274 Операция — class FFindBulkFilesVisitor : public IPlatformFile::FDirectoryVisitor { public: FRWLock FoundFilesLock; TArray<FString>& FoundFiles; bool bOnlyGatherPaksInBulkData; FFindBulkFilesVisitor(TArray<FString>& InFoundFiles, bool bInOnlyGatherPaksInBulkData) : IPlatformFile::FDirectoryVisitor(EDirectoryVisitorFlags::ThreadSafe) , FoundFiles(InFoundFiles) , bOnlyGatherPaksInBulkData(bInOnlyGatherPaksInBulkData) {} virtual bool Visit(const TCHAR* FilenameOrDirectory, bool bIsDirectory) override { const FStringView FileExtensions[] = { TEXTVIEW(".pak"), TEXTVIEW(".uondemandtoc") }; if (!bIsDirectory) { bool bFound = !bOnlyGatherPaksInBulkData; if (!bFound) { FStringView PathExtension = FPathViews::GetExtension(FilenameOrDirectory, true); for (FStringView Extension : FileExtensions) { if (PathExtension == Extension) { bFound = true; break; } } } if (bFound) { FString FileName(FilenameOrDirectory); FRWScopeLock ScopeLock(FoundFilesLock, SLT_Write); FoundFiles.Emplace(MoveTemp(FileName)); } } return true; } }
318 Объявляет — FFindBulkFilesVisitor Visitor(*FoundFiles, bOnlyGatherPaksInBulkData);
319 Перебор — for (const FString& SearchDir : PakSearchDirs)
321   Вызывает FPlatformFileManager::Get().GetPlatformPhysical().IterateDirectoryRecursively(*SearchDir, Visitor)
```

<a id="sym-231756"></a>

## FInstallBundleSourceBulk::AsyncInit_MakeBundlesForBulkBuild::__anon28bcb8be0102::FFindBulkFilesVisitor::FFindBulkFilesVisitor

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourceBulk.cpp, строка 280 · function

```
FInstallBundleSourceBulk::AsyncInit_MakeBundlesForBulkBuild::__anon28bcb8be0102::FFindBulkFilesVisitor::FFindBulkFilesVisitor(TArray<FString> & InFoundFiles,bool bInOnlyGatherPaksInBulkData)
```

AST · строки 280–284

```
281 Инициализирует — : IPlatformFile::FDirectoryVisitor(EDirectoryVisitorFlags::ThreadSafe) , FoundFiles(InFoundFiles) , bOnlyGatherPaksInBulkData(bInOnlyGatherPaksInBulkData)
284 Пустое тело функции.
```

<a id="sym-231757"></a>

## FInstallBundleSourceBulk::AsyncInit_MakeBundlesForBulkBuild::__anon28bcb8be0102::FFindBulkFilesVisitor::Visit

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourceBulk.cpp, строка 286 · function

```
bool FInstallBundleSourceBulk::AsyncInit_MakeBundlesForBulkBuild::__anon28bcb8be0102::FFindBulkFilesVisitor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 286–315

```
288 Объявляет — const FStringView FileExtensions[] = { TEXTVIEW(".pak"), TEXTVIEW(".uondemandtoc") };
290 Если (!bIsDirectory)
292   Объявляет — bool bFound = !bOnlyGatherPaksInBulkData;
293   Если (!bFound)
295     Объявляет — FStringView PathExtension = FPathViews::GetExtension(FilenameOrDirectory, true);
296     Перебор — for (FStringView Extension : FileExtensions)
298       Если (PathExtension == Extension)
300         Записывает в bFound значение true
301         Выходит из ближайшего цикла или switch — break;
306   Если (bFound)
308     Объявляет — FString FileName(FilenameOrDirectory);
309     Объявляет — FRWScopeLock ScopeLock(FoundFilesLock, SLT_Write);
310     Вызывает FoundFiles.Emplace(MoveTemp(FileName))
314 Возвращает true
```

<a id="sym-231758"></a>

## FInstallBundleSourceBulk::AsyncInit_MakeBundlesForBulkBuild::__anon28bcb8be0202

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourceBulk.cpp, строка 325 · function

```
FInstallBundleSourceBulk::AsyncInit_MakeBundlesForBulkBuild::__anon28bcb8be0202()
```

Лямбда AST · строки 325–584

```
324 Захват лямбды — [this, FoundFiles]
327 Объявляет — const bool bHasAnyFilesToParse = FoundFiles.IsValid() && (FoundFiles->Num() > 0);
330 Объявляет — bool bDidLoadAllFilesFromMetadata = false;
333 Цикл — for (int i = 0; i < FoundFiles->Num();)
335   Объявляет — const FString& File = (*FoundFiles)[i];
336   Если (File.MatchesWildcard(FPakPlatformFile::GetMountStartupPaksWildCard()))
338     Вызывает FoundFiles->RemoveAtSwap(i)
340   Иначе
342     Операция — ++i
347 Если (FoundFiles->Num() > 0)
349   Записывает в bDidLoadAllFilesFromMetadata значение false
352 Вызывает LOG_SOURCE_BULK(Display, TEXT("Loaded %d Bundle Information from BulkBuildBundles Cache. %d Files Remaining."), BulkBuildBundles.Num(), FoundFiles->Num())
354 Объявляет — TArray<FString> SectionNames;
355 Объявляет — const FConfigFile* InstallBundleConfig = GConfig->FindConfigFile(GInstallBundleIni);
356 Если (InstallBundleConfig)
358   Перебор — for (const TPair<FString, FConfigSection>& Pair : *InstallBundleConfig)
360     Если (Pair.Key.StartsWith(InstallBundleUtil::GetInstallBundleSectionPrefix()))
362       Вызывает SectionNames.Add(Pair.Key)
367   Если (!bDidLoadAllFilesFromMetadata)
370     Вызывает SectionNames.StableSort([InstallBundleConfig](const FString& SectionA, const FString& SectionB) -> bool { int32 BundleAOrder = INT_MAX; int32 BundleBOrder = INT_MAX; if (!InstallBundleConfig->GetInt(*SectionA, TEXT("Order"), BundleAOrder)) { LOG_SOURCE_BULK(Warning, TEXT("Bundle Section %s doesn't have an order"), *SectionA); } if (!InstallBundleConfig->GetInt(*SectionB, TEXT("Order"), BundleBOrder)) { LOG_SOURCE_BULK(Warning, TEXT("Bundle Section %s doesn't have an order"), *SectionB); } return BundleAOrder < BundleBOrder; })
390   Перебор — for (const FString& Section : SectionNames)
392     Объявляет — const FString BundleName = Section.RightChop(InstallBundleUtil::GetInstallBundleSectionPrefix().Len());
393     Вызывает BulkBuildBundles.FindOrAdd(FName(*BundleName))
396   Объявляет — TSharedPtr<IInstallBundleManager> BundleManger = IInstallBundleManager::GetPlatformInstallBundleManager();
399   Если (!bDidLoadAllFilesFromMetadata)
401     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FInstallBundleSourceBulk_MatchFiles)
403     Операция — struct FSectionParallelData { FString BundleName; TBitArray<> MatchedFiles; bool bAnyMatches; }
409     Объявляет — TArray<FSectionParallelData> ParallelData;
410     Вызывает ParallelData.AddDefaulted(SectionNames.Num())
414     Объявляет — TArray<std::atomic<int32>> MatchedBy;
415     Вызывает MatchedBy.AddDefaulted(FoundFiles->Num())
416     Цикл — for (int32 I = 0; I < MatchedBy.Num(); ++I)
418       Записывает в MatchedBy[I] значение INT32_MAX
421     Объявляет — EParallelForFlags ParallelFlags = EParallelForFlags::Unbalanced;
423     Объявляет — bool bParallelRegexMatching = true;
427     Вызывает GConfig->GetBool(TEXT("InstallBundleSource.Bulk.MiscSettings"), TEXT("bParallelRegexMatching"), bParallelRegexMatching, GInstallBundleIni)
429     Если (const FString* ParallelMatchingVar = FPlatformMisc::GetConfigRulesVariable(TEXT("bParallelRegexMatching")))
431       Записывает в bParallelRegexMatching значение FCString::ToBool(**ParallelMatchingVar)
434     Ветка препроцессора — #if !UE_BUILD_SHIPPING
435       Если (FParse::Param(FCommandLine::Get(), TEXT("NoParallelBundleRegexMatching")))
437         Записывает в bParallelRegexMatching значение false
442     Если (!bParallelRegexMatching)
444       Обновляет ParallelFlags операцией |= с EParallelForFlags::ForceSingleThread
448     Вызывает ParallelFor(SectionNames.Num(), [&](int32 SectionIndex) { const FString& Section = SectionNames[SectionIndex]; FString BundleName = Section.RightChop(InstallBundleUtil::GetInstallBundleSectionPrefix().Len()); FSectionParallelData& Data = ParallelData[SectionIndex]; Data.BundleName = BundleName; Data.MatchedFiles.Init(false, FoundFiles->Num()); Data.bAnyMatches = false; TArray<FString> StrSearchRegexPatterns; InstallBundleConfig->GetArray(*Section, TEXT("FileRegex"), StrSearchRegexPatterns); if (StrSearchRegexPatterns.IsEmpty()) { return; } TArray<FString> BundleSubsets; InstallBundleConfig->GetArray(*Section, TEXT("Subsets"), BundleSubsets); const int32 iSubset = BundleSubsets.IsEmpty() ? INDEX_NONE : BundleManger->SelectBundleSubset(BundleName, BundleSubsets); TArray<FString> StrSubsetSearchRegexPatterns; if (BundleSubsets.IsValidIndex(iSubset)) { const FString SubsetSection = InstallBundleUtil::GetInstallBundleSubsetSectionPrefix() + BundleSubsets[iSubset]; InstallBundleConfig->GetArray(*SubsetSection, TEXT("FileRegex"), StrSubsetSearchRegexPatterns); } TArray<FRegexPattern> SearchRegexPatterns; SearchRegexPatterns.Reserve(StrSearchRegexPatterns.Num()); for (const FString& Str : StrSearchRegexPatterns) { SearchRegexPatterns.Emplace(Str, ERegexPatternFlags::CaseInsensitive); } TArray<FRegexPattern> SubsetSearchRegexPatterns; SubsetSearchRegexPatterns.Reserve(StrSubsetSearchRegexPatterns.Num()); for (const FString& Str : StrSubsetSearchRegexPatterns) { SubsetSearchRegexPatterns.Emplace(Str, ERegexPatternFlags::CaseInsensitive); } for (int32 I = 0; I < FoundFiles->Num(); ++I) { // Skip if file was already matched by a bundle with higher order if (MatchedBy[I].load(std::memory_order_relaxed) <= SectionIndex) { continue; } FString& File = (*FoundFiles)[I]; bool bMatches = false; for (const FRegexPattern& Pattern : SearchRegexPatterns) { if (FRegexMatcher(Pattern, File).FindNext()) { bMatches = true; break; } } if (!bMatches) { continue; } LOG_SOURCE_BULK(Verbose, TEXT("Adding %s to Bundle %s"), *File, *BundleName); bMatches = SubsetSearchRegexPatterns.IsEmpty(); for (const FRegexPattern& Pattern : SubsetSearchRegexPatterns) { if (FRegexMatcher(Pattern, File).FindNext()) { bMatches = true; break; } } // This should really be a locked min - which we don't have.
						// Would have to be a CAS loop but from my testing that was slower than doing this.
						// This will give us some false positives but it's "good enough" and saves quite a bit of time. if (MatchedBy[I].load(std::memory_order_relaxed) > SectionIndex) { MatchedBy[I].store(SectionIndex, std::memory_order_relaxed); } Data.MatchedFiles[I] = bMatches; Data.bAnyMatches |= bMatches; if (!bMatches) { LOG_SOURCE_BULK(Verbose, TEXT("Excluded %s from Bundle %s with subset %s"), *File, *BundleName, *BundleSubsets[iSubset]); } } }, ParallelFlags)
545     Объявляет — TBitArray<> FoundFilesBits;
546     Вызывает FoundFilesBits.Init(false, FoundFiles->Num())
547     Цикл — for (int32 SectionIndex = 0; SectionIndex < SectionNames.Num(); ++SectionIndex)
549       Объявляет — FSectionParallelData& Data = ParallelData[SectionIndex];
550       Если (Data.bAnyMatches)
552         Объявляет — TArray<FString>& BundleFileList = BulkBuildBundles.FindChecked(FName(*Data.BundleName));
553         Цикл — for (int32 I = 0; I < FoundFiles->Num(); ++I)
555           Объявляет — FString& File = (*FoundFiles)[I];
556           Если (Data.MatchedFiles[I] && !FoundFilesBits[I])
558             Записывает в FoundFilesBits[I] значение true
559             Вызывает BundleFileList.AddUnique(MoveTemp(File))
582 Вызывает LOG_SOURCE_BULK(Display, TEXT("Finished Making Bundles for Bulk Build"))
583 Записывает в InitStepResult значение EAsyncInitStepResult::Done
```

<a id="sym-231759"></a>

## FInstallBundleSourceBulk::AsyncInit_MakeBundlesForBulkBuild::__anon28bcb8be0202::__anon28bcb8be0302

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourceBulk.cpp, строка 371 · function

```
bool FInstallBundleSourceBulk::AsyncInit_MakeBundlesForBulkBuild::__anon28bcb8be0202::__anon28bcb8be0302(const FString& SectionA, const FString& SectionB)
```

Лямбда AST · строки 371–386

```
370 Захват лямбды — [InstallBundleConfig]
372 Объявляет — int32 BundleAOrder = INT_MAX;
373 Объявляет — int32 BundleBOrder = INT_MAX;
375 Если (!InstallBundleConfig->GetInt(*SectionA, TEXT("Order"), BundleAOrder))
377   Вызывает LOG_SOURCE_BULK(Warning, TEXT("Bundle Section %s doesn't have an order"), *SectionA)
380 Если (!InstallBundleConfig->GetInt(*SectionB, TEXT("Order"), BundleBOrder))
382   Вызывает LOG_SOURCE_BULK(Warning, TEXT("Bundle Section %s doesn't have an order"), *SectionB)
385 Возвращает BundleAOrder < BundleBOrder
```

<a id="sym-231760"></a>

## FInstallBundleSourceBulk::AsyncInit_MakeBundlesForBulkBuild::__anon28bcb8be0202::__anon28bcb8be0402

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourceBulk.cpp, строка 449 · function

```
FInstallBundleSourceBulk::AsyncInit_MakeBundlesForBulkBuild::__anon28bcb8be0202::__anon28bcb8be0402(int32 SectionIndex)
```

Лямбда AST · строки 449–542

```
448 Захват лямбды — [&]
450 Объявляет — const FString& Section = SectionNames[SectionIndex];
451 Объявляет — FString BundleName = Section.RightChop(InstallBundleUtil::GetInstallBundleSectionPrefix().Len());
452 Объявляет — FSectionParallelData& Data = ParallelData[SectionIndex];
453 Записывает в Data.BundleName значение BundleName
454 Вызывает Data.MatchedFiles.Init(false, FoundFiles->Num())
455 Записывает в Data.bAnyMatches значение false
457 Объявляет — TArray<FString> StrSearchRegexPatterns;
458 Вызывает InstallBundleConfig->GetArray(*Section, TEXT("FileRegex"), StrSearchRegexPatterns)
460 Если (StrSearchRegexPatterns.IsEmpty())
462   Завершает вызов без значения
465 Объявляет — TArray<FString> BundleSubsets;
466 Вызывает InstallBundleConfig->GetArray(*Section, TEXT("Subsets"), BundleSubsets)
467 Объявляет — const int32 iSubset = BundleSubsets.IsEmpty() ? INDEX_NONE : BundleManger->SelectBundleSubset(BundleName, BundleSubsets);
469 Объявляет — TArray<FString> StrSubsetSearchRegexPatterns;
470 Если (BundleSubsets.IsValidIndex(iSubset))
472   Объявляет — const FString SubsetSection = InstallBundleUtil::GetInstallBundleSubsetSectionPrefix() + BundleSubsets[iSubset];
473   Вызывает InstallBundleConfig->GetArray(*SubsetSection, TEXT("FileRegex"), StrSubsetSearchRegexPatterns)
476 Объявляет — TArray<FRegexPattern> SearchRegexPatterns;
477 Вызывает SearchRegexPatterns.Reserve(StrSearchRegexPatterns.Num())
478 Перебор — for (const FString& Str : StrSearchRegexPatterns)
480   Вызывает SearchRegexPatterns.Emplace(Str, ERegexPatternFlags::CaseInsensitive)
483 Объявляет — TArray<FRegexPattern> SubsetSearchRegexPatterns;
484 Вызывает SubsetSearchRegexPatterns.Reserve(StrSubsetSearchRegexPatterns.Num())
485 Перебор — for (const FString& Str : StrSubsetSearchRegexPatterns)
487   Вызывает SubsetSearchRegexPatterns.Emplace(Str, ERegexPatternFlags::CaseInsensitive)
490 Цикл — for (int32 I = 0; I < FoundFiles->Num(); ++I)
493   Если (MatchedBy[I].load(std::memory_order_relaxed) <= SectionIndex)
495     Переходит к следующей итерации — continue;
498   Объявляет — FString& File = (*FoundFiles)[I];
500   Объявляет — bool bMatches = false;
501   Перебор — for (const FRegexPattern& Pattern : SearchRegexPatterns)
503     Если (FRegexMatcher(Pattern, File).FindNext())
505       Записывает в bMatches значение true
506       Выходит из ближайшего цикла или switch — break;
510   Если (!bMatches)
512     Переходит к следующей итерации — continue;
515   Вызывает LOG_SOURCE_BULK(Verbose, TEXT("Adding %s to Bundle %s"), *File, *BundleName)
517   Записывает в bMatches значение SubsetSearchRegexPatterns.IsEmpty()
518   Перебор — for (const FRegexPattern& Pattern : SubsetSearchRegexPatterns)
520     Если (FRegexMatcher(Pattern, File).FindNext())
522       Записывает в bMatches значение true
523       Выходит из ближайшего цикла или switch — break;
530   Если (MatchedBy[I].load(std::memory_order_relaxed) > SectionIndex)
532     Вызывает MatchedBy[I].store(SectionIndex, std::memory_order_relaxed)
535   Записывает в Data.MatchedFiles[I] значение bMatches
536   Обновляет Data.bAnyMatches операцией |= с bMatches
537   Если (!bMatches)
539     Вызывает LOG_SOURCE_BULK(Verbose, TEXT("Excluded %s from Bundle %s with subset %s"), *File, *BundleName, *BundleSubsets[iSubset])
```

<a id="sym-231761"></a>

## FInstallBundleSourceBulk::TryLoadBulkBuildBundleMetadata

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourceBulk.cpp, строка 587 · function

```
bool FInstallBundleSourceBulk::TryLoadBulkBuildBundleMetadata(TArray<FString> & InOutFileList,TMap<FName,TArray<FString>> & InOutBulkBuildBundles)
```

AST · строки 587–604

```
589 Объявляет — FBulkBuildBundleMapJsonInfo LoadedBuildInfo;
592 Если (!LoadedBuildInfo.LoadFromFile(FBulkBuildBundleMapJsonInfo::GetBulkBuildBundleInfoLocalCachedPath()))
595   Вызывает LoadedBuildInfo.LoadFromFile(FBulkBuildBundleMapJsonInfo::GetBulkBuildBundleInfoCookedPath())
598 Если (!LoadedBuildInfo.IsEmpty())
600   Возвращает LoadedBuildInfo.AppendEntriesToBulkBuildBundleMap(InOutFileList, InOutBulkBuildBundles)
603 Возвращает false
```

<a id="sym-231762"></a>

## FInstallBundleSourceBulk::SerializeBulkBuildBundleMetadata

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourceBulk.cpp, строка 606 · function

```
void FInstallBundleSourceBulk::SerializeBulkBuildBundleMetadata(const TMap<FName,TArray<FString>> & BulkBuildBundles)
```

AST · строки 606–615

```
608 Объявляет — FBulkBuildBundleMapJsonInfo JsonBulkBuildInfo(BulkBuildBundles);
609 Если (!JsonBulkBuildInfo.IsEmpty())
611   Объявляет — FStringView FilePath = FBulkBuildBundleMapJsonInfo::GetBulkBuildBundleInfoLocalCachedPath();
612   Объявляет — const bool bSuccess = JsonBulkBuildInfo.SaveToFile(FilePath);
613   Вызывает LOG_SOURCE_BULK(Display, TEXT("Saving BulkBuildBundle Cache to %.*s . bSuccess:%s"), FilePath.Len(), FilePath.GetData(), *LexToString(bSuccess))
```

<a id="sym-231763"></a>

## FInstallBundleSourceBulk::GetBundleInstallState

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourceBulk.cpp, строка 617 · function

```
EInstallBundleInstallState FInstallBundleSourceBulk::GetBundleInstallState(FName BundleName)
```

AST · строки 617–620

```
619 Возвращает EInstallBundleInstallState::UpToDate
```

<a id="sym-231764"></a>

## FInstallBundleSourceBulk::GetSourceType

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourceBulk.cpp, строка 622 · function

```
FInstallBundleSourceType FInstallBundleSourceBulk::GetSourceType() const
```

AST · строки 622–625

```
624 Возвращает FInstallBundleSourceType(TEXT("Bulk"))
```

<a id="sym-231765"></a>

## FInstallBundleSourceBulk::Init

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourceBulk.cpp, строка 627 · function

```
FInstallBundleSourceInitInfo FInstallBundleSourceBulk::Init(TSharedRef<InstallBundleUtil::FContentRequestStatsMap> InRequestStats,TSharedPtr<IAnalyticsProviderET> InAnalyticsProvider,TSharedPtr<InstallBundleUtil::PersistentStats::FPersistentStatContainerBase> PersistentStatsContainer)
```

AST · строки 627–638

```
632 Записывает в AnalyticsProvider значение MoveTemp(InAnalyticsProvider)
636 Объявляет — FInstallBundleSourceInitInfo InitInfo;
637 Возвращает InitInfo
```

<a id="sym-231766"></a>

## FInstallBundleSourceBulk::AsyncInit

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourceBulk.cpp, строка 640 · function

```
void FInstallBundleSourceBulk::AsyncInit(FInstallBundleSourceInitDelegate Callback)
```

AST · строки 640–650

```
642 Вызывает check(OnInitCompleteCallback.IsBound() == false)
643 Записывает в OnInitCompleteCallback значение MoveTemp(Callback)
645 Если (InitState == EInstallBundleManagerInitState::Failed)
647   Записывает в InitState значение EInstallBundleManagerInitState::NotInitialized
648   Записывает в bRetryInit значение true
```

<a id="sym-231767"></a>

## FInstallBundleSourceBulk::AsyncInit_QueryBundleInfo

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourceBulk.cpp, строка 652 · function

```
void FInstallBundleSourceBulk::AsyncInit_QueryBundleInfo(FInstallBundleSourceQueryBundleInfoDelegate Callback)
```

AST · строки 652–684

```
654 Вызывает check(InitState == EInstallBundleManagerInitState::Succeeded)
656 Объявляет — FInstallBundleSourceBundleInfoQueryResult ResultInfo;
658 Объявляет — const FConfigFile* InstallBundleConfig = GConfig->FindConfigFile(GInstallBundleIni);
659 Если (InstallBundleConfig)
661   Перебор — for (const TPair<FString, FConfigSection>& Pair : *InstallBundleConfig)
663     Объявляет — const FString& Section = Pair.Key;
664     Объявляет — FInstallBundleSourcePersistentBundleInfo BundleInfo;
665     Если (!InstallBundleManagerUtil::LoadBundleSourceBundleInfoFromConfig(GetSourceType(), *InstallBundleConfig, Section, BundleInfo))
667       Переходит к следующей итерации — continue;
670     Записывает в BundleInfo.BundleContentState значение GetBundleInstallState(BundleInfo.BundleName)
672     Если (TArray<FString>* FileList = BulkBuildBundles.Find(BundleInfo.BundleName))
674       Записывает в BundleInfo.bContainsIoStoreOnDemandToc значение Algo::AnyOf( *FileList, [](FStringView File) { return File.EndsWith(TEXTVIEW(".uondemandtoc")); })
678     Объявляет — FName BundleName = BundleInfo.BundleName;
679     Вызывает ResultInfo.SourceBundleInfoMap.Add(BundleName, MoveTemp(BundleInfo))
683 Вызывает Callback.ExecuteIfBound(AsShared(), MoveTemp(ResultInfo))
```

<a id="sym-231768"></a>

## FInstallBundleSourceBulk::AsyncInit_QueryBundleInfo::__anon28bcb8be0502

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourceBulk.cpp, строка 675 · function

```
FInstallBundleSourceBulk::AsyncInit_QueryBundleInfo::__anon28bcb8be0502(FStringView File)
```

Лямбда AST · строки 675–675

```
675 Захват лямбды — []
675 Возвращает File.EndsWith(TEXTVIEW(".uondemandtoc"))
```

<a id="sym-231769"></a>

## FInstallBundleSourceBulk::GetInitState

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourceBulk.cpp, строка 686 · function

```
EInstallBundleManagerInitState FInstallBundleSourceBulk::GetInitState() const
```

AST · строки 686–689

```
688 Возвращает InitState
```

<a id="sym-231770"></a>

## FInstallBundleSourceBulk::GetContentVersion

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourceBulk.cpp, строка 691 · function

```
FString FInstallBundleSourceBulk::GetContentVersion() const
```

Возвращает результат InstallBundleUtil::GetAppVersion без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 691–694

```
693 Возвращает InstallBundleUtil::GetAppVersion()
```

<a id="sym-231771"></a>

## FInstallBundleSourceBulk::GetBundleDependencies

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourceBulk.cpp, строка 696 · function

```
TSet<FName> FInstallBundleSourceBulk::GetBundleDependencies(FName InBundleName,TSet<FName> * SkippedUnknownBundles) const
```

Возвращает результат InstallBundleManagerUtil::GetBundleDependenciesFromConfig с аргументами InBundleName, SkippedUnknownBundles. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 696–699

```
698 Возвращает InstallBundleManagerUtil::GetBundleDependenciesFromConfig(InBundleName, SkippedUnknownBundles)
```

<a id="sym-231772"></a>

## FInstallBundleSourceBulk::GetContentState

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourceBulk.cpp, строка 701 · function

```
void FInstallBundleSourceBulk::GetContentState(TArrayView<const FName> BundleNames,EInstallBundleGetContentStateFlags Flags,FInstallBundleGetContentStateDelegate Callback)
```

AST · строки 701–723

```
703 Объявляет — FInstallBundleCombinedContentState State;
704 Вызывает State.CurrentVersion.Add(GetSourceType(), InstallBundleUtil::GetAppVersion())
705 Перебор — for (const FName& BundleName : BundleNames)
707   Если (!BulkBuildBundles.Contains(BundleName))
708     Переходит к следующей итерации — continue;
710   Вызывает LOG_SOURCE_BULK(Verbose, TEXT("Requesting Content State for %s"), *BundleName.ToString())
712   Объявляет — FInstallBundleContentState& IndividualBundleState = State.IndividualBundleStates.Add(BundleName);
713   Записывает в IndividualBundleState.State значение GetBundleInstallState(BundleName)
714   Вызывает IndividualBundleState.Version.Add(GetSourceType(), InstallBundleUtil::GetAppVersion())
717 Перебор — for (TPair<FName, FInstallBundleContentState>& Pair : State.IndividualBundleStates)
719   Записывает в Pair.Value.Weight значение 1.0f / State.IndividualBundleStates.Num()
722 Вызывает Callback.ExecuteIfBound(MoveTemp(State))
```

<a id="sym-231773"></a>

## FInstallBundleSourceBulk::RequestUpdateContent

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourceBulk.cpp, строка 725 · function

```
void FInstallBundleSourceBulk::RequestUpdateContent(FRequestUpdateContentBundleContext Context)
```

AST · строки 725–752

```
727 Объявляет — FNameBuilder BundleNameBuilder(Context.BundleName);
729 Вызывает LOG_SOURCE_BULK_OVERRIDE(Context.LogVerbosityOverride, Display, TEXT("Requesting Bundle %s"), BundleNameBuilder.ToString())
731 Объявляет — InstallBundleUtil::FConfigMountOptions OnDemandMountOptions;
732 Вызывает InstallBundleUtil::GetMountOptionsFromConfig(BundleNameBuilder, OnDemandMountOptions)
734 Объявляет — FInstallBundleSourceUpdateContentResultInfo ResultInfo;
735 Записывает в ResultInfo.BundleName значение Context.BundleName
736 Записывает в ResultInfo.Result значение EInstallBundleResult::OK
737 Объявляет — TArray<FString>* BundleFileList = BulkBuildBundles.Find(Context.BundleName);
738 Если (BundleFileList)
740   Записывает в ResultInfo.ContentPaths значение *BundleFileList
743 Вызывает FilterContentBundlePaths(Context, ResultInfo.ContentPaths)
745 Если (OnDemandMountOptions.bWithSoftReferences)
747   Обновляет ResultInfo.MountOptions.MountFlags операцией |= с FPakMountOptions::EMountFlags::WithSoftReferences
750 Записывает в ResultInfo.ProjectName значение FApp::GetProjectName()
751 Вызывает Context.CompleteCallback.ExecuteIfBound(AsShared(), MoveTemp(ResultInfo))
```

<a id="sym-231774"></a>

## FInstallBundleSourceBulk::SetErrorSimulationCommands

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourceBulk.cpp, строка 754 · function

```
void FInstallBundleSourceBulk::SetErrorSimulationCommands(const FString & CommandLine)
```

AST · строки 754–758

```
756 Ветка препроцессора — #if INSTALL_BUNDLE_ALLOW_ERROR_SIMULATION
```

<a id="sym-231775"></a>

## LexToString

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourceBulk.cpp, строка 760 · function

```
const TCHAR * LexToString(FInstallBundleSourceBulk::EAsyncInitStep Val)
```

AST · строки 760–771

```
762 Объявляет — static const TCHAR* Strings[] = { TEXT("InstallBundleSourceBulk:None"), TEXT("InstallBundleSourceBulk:MakeBundlesForBulkBuild"), TEXT("InstallBundleSourceBulk:Finishing"), };
768 Операция — static_assert(InstallBundleUtil::CastToUnderlying(FInstallBundleSourceBulk::EAsyncInitStep::Count) == UE_ARRAY_COUNT(Strings), "");
770 Возвращает Strings[InstallBundleUtil::CastToUnderlying(Val)]
```

<a id="sym-231776"></a>

## FInstallBundleSourcePlatformBase::FInstallBundleSourcePlatformBase

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformBase.cpp, строка 18 · function

```
FInstallBundleSourcePlatformBase::FInstallBundleSourcePlatformBase()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-231777"></a>

## FInstallBundleSourcePlatformBase::~FInstallBundleSourcePlatformBase

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformBase.cpp, строка 22 · function

```
FInstallBundleSourcePlatformBase::~FInstallBundleSourcePlatformBase()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-231778"></a>

## FInstallBundleSourcePlatformBase::GetSourceType

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformBase.cpp, строка 27 · function

```
FInstallBundleSourceType FInstallBundleSourcePlatformBase::GetSourceType() const
```

AST · строки 27–30

```
29 Возвращает FInstallBundleSourceType(TEXT("Platform"))
```

<a id="sym-231779"></a>

## FInstallBundleSourcePlatformBase::Init

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformBase.cpp, строка 32 · function

```
FInstallBundleSourceInitInfo FInstallBundleSourcePlatformBase::Init(TSharedRef<InstallBundleUtil::FContentRequestStatsMap> InRequestStats,TSharedPtr<IAnalyticsProviderET> InAnalyticsProvider,TSharedPtr<InstallBundleUtil::PersistentStats::FPersistentStatContainerBase> InPersistentStatsContainer)
```

AST · строки 32–59

```
37 Вызывает CSV_SCOPED_TIMING_STAT(InstallBundleManager, FInstallBundleSourcePlatformBase_Init)
39 Записывает в RequestStats значение MoveTemp(InRequestStats)
40 Записывает в AnalyticsProvider значение MoveTemp(InAnalyticsProvider)
41 Записывает в PersistentStatsContainer значение MoveTemp(InPersistentStatsContainer)
43 Объявляет — FInstallBundleSourceInitInfo InitInfo;
45 Объявляет — const FConfigFile* InstallBundleConfig = GConfig->FindConfigFile(GInstallBundleIni);
46 Если (!InstallBundleConfig)
48   Записывает в InitState значение EInstallBundleManagerInitState::Failed
49   Записывает в InitInfo.Result значение EInstallBundleManagerInitResult::ConfigurationError
51   Вызывает LOG_SOURCE_PLATFORMBASE(Error, TEXT("Initialization Failed - %s"), LexToString(InitInfo.Result))
52   Возвращает InitInfo
55 Записывает в BundleRegexList значение InstallBundleUtil::LoadBundleRegexFromConfig(*InstallBundleConfig, InstallBundleUtil::IsPlatformInstallBundlePredicate)
56 Записывает в BundleSubsetRegexList значение InstallBundleUtil::LoadBundleSubsetRegexFromConfig(*InstallBundleConfig)
58 Возвращает InitInfo
```

<a id="sym-231780"></a>

## FInstallBundleSourcePlatformBase::AsyncInit_QueryBundleInfo

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformBase.cpp, строка 61 · function

```
void FInstallBundleSourcePlatformBase::AsyncInit_QueryBundleInfo(FInstallBundleSourceQueryBundleInfoDelegate Callback)
```

AST · строки 61–88

```
63 Вызывает CSV_SCOPED_TIMING_STAT(InstallBundleManager, FInstallBundleSourcePlatformBase_AsyncInit_QueryBundleInfo)
65 Вызывает check(InitState == EInstallBundleManagerInitState::Succeeded)
67 Объявляет — FInstallBundleSourceBundleInfoQueryResult ResultInfo;
69 Объявляет — const FConfigFile* InstallBundleConfig = GConfig->FindConfigFile(GInstallBundleIni);
70 Если (InstallBundleConfig)
72   Перебор — for (const TPair<FString, FConfigSection>& Pair : *InstallBundleConfig)
74     Объявляет — const FString& Section = Pair.Key;
75     Объявляет — FInstallBundleSourcePersistentBundleInfo SourceBundleInfo;
76     Если (!InstallBundleManagerUtil::LoadBundleSourceBundleInfoFromConfig(GetSourceType(), *InstallBundleConfig, Section, SourceBundleInfo))
77       Переходит к следующей итерации — continue;
79     Если (!QueryPersistentBundleInfo(SourceBundleInfo))
80       Переходит к следующей итерации — continue;
82     Объявляет — FName BundleName = SourceBundleInfo.BundleName;
83     Вызывает ResultInfo.SourceBundleInfoMap.Add(BundleName, MoveTemp(SourceBundleInfo))
87 Вызывает Callback.ExecuteIfBound(AsShared(), MoveTemp(ResultInfo))
```

<a id="sym-231781"></a>

## FInstallBundleSourcePlatformBase::GetInitState

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformBase.cpp, строка 90 · function

```
EInstallBundleManagerInitState FInstallBundleSourcePlatformBase::GetInitState() const
```

AST · строки 90–93

```
92 Возвращает InitState
```

<a id="sym-231782"></a>

## FInstallBundleSourcePlatformBase::GetContentVersion

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformBase.cpp, строка 95 · function

```
FString FInstallBundleSourcePlatformBase::GetContentVersion() const
```

Возвращает результат InstallBundleUtil::GetAppVersion без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает InstallBundleUtil::GetAppVersion()
```

<a id="sym-231783"></a>

## FInstallBundleSourcePlatformBase::GetBundleDependencies

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformBase.cpp, строка 100 · function

```
TSet<FName> FInstallBundleSourcePlatformBase::GetBundleDependencies(FName InBundleName,TSet<FName> * SkippedUnknownBundles) const
```

Возвращает результат InstallBundleManagerUtil::GetBundleDependenciesFromConfig с аргументами InBundleName, SkippedUnknownBundles. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает InstallBundleManagerUtil::GetBundleDependenciesFromConfig(InBundleName, SkippedUnknownBundles)
```

<a id="sym-231784"></a>

## FInstallBundleSourcePlatformChunkInstall::FInstallBundleSourcePlatformChunkInstall

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformChunkInstall.cpp, строка 24 · function

```
FInstallBundleSourcePlatformChunkInstall::FInstallBundleSourcePlatformChunkInstall(IPlatformChunkInstall * InPlatformChunkInstall)
```

AST · строки 24–32

```
25 Инициализирует — : PlatformChunkInstall(InPlatformChunkInstall)
27 Записывает в TickHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FInstallBundleSourcePlatformChunkInstall::Tick))
29 Записывает в NamedChunkInstallDelegateHandle значение PlatformChunkInstall->AddNamedChunkCompleteDelegate( FPlatformNamedChunkCompleteDelegate::CreateRaw(this, &FInstallBundleSourcePlatformChunkInstall::OnNamedChunkInstall))
31 Вызывает InPlatformChunkInstall->SetAutoPakMountingEnabled(false)
```

<a id="sym-231785"></a>

## FInstallBundleSourcePlatformChunkInstall::~FInstallBundleSourcePlatformChunkInstall

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformChunkInstall.cpp, строка 35 · function

```
FInstallBundleSourcePlatformChunkInstall::~FInstallBundleSourcePlatformChunkInstall()
```

AST · строки 35–45

```
37 Вызывает PlatformChunkInstall->RemoveNamedChunkCompleteDelegate(NamedChunkInstallDelegateHandle)
38 Вызывает NamedChunkInstallDelegateHandle.Reset()
40 Вызывает FTSTicker::RemoveTicker(TickHandle)
41 Вызывает TickHandle.Reset()
44 Вызывает InstallBundleUtil::CleanupInstallBundleAsyncIOTasks(GeneralAsyncTasks)
```

<a id="sym-231786"></a>

## FInstallBundleSourcePlatformChunkInstall::Tick

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformChunkInstall.cpp, строка 48 · function

```
bool FInstallBundleSourcePlatformChunkInstall::Tick(float dt)
```

AST · строки 48–65

```
50 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FInstallBundleSourcePlatformChunkInstall_Tick)
52 Вызывает CSV_SCOPED_TIMING_STAT(InstallBundleManager, FInstallBundleSourcePlatformChunkInstall_Tick)
54 Вызывает InstallBundleUtil::FinishInstallBundleAsyncIOTasks(GeneralAsyncTasks)
57 Вызывает ContentReleaseRequests.RemoveAll([](const FContentReleaseRequestRef& Request) { return !Request->bInProgress; })
58 Объявляет — bool bHasRemovedRequests = ContentRequests.RemoveAll([](const FContentRequestRef& Request) { return !Request->bInProgress; }) > 0;
59 Обновляет bChunkOrderDirty операцией |= с bHasRemovedRequests
62 Вызывает TickUpdateChunkOrder()
64 Возвращает true
```

<a id="sym-231787"></a>

## FInstallBundleSourcePlatformChunkInstall::Tick::__anon82462e450102

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformChunkInstall.cpp, строка 57 · function

```
FInstallBundleSourcePlatformChunkInstall::Tick::__anon82462e450102(const FContentReleaseRequestRef& Request)
```

Лямбда AST · строки 57–57

```
57 Захват лямбды — []
57 Возвращает !Request->bInProgress
```

<a id="sym-231788"></a>

## FInstallBundleSourcePlatformChunkInstall::Tick::__anon82462e450202

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformChunkInstall.cpp, строка 58 · function

```
FInstallBundleSourcePlatformChunkInstall::Tick::__anon82462e450202(const FContentRequestRef& Request)
```

Лямбда AST · строки 58–58

```
58 Захват лямбды — []
58 Возвращает !Request->bInProgress
```

<a id="sym-231789"></a>

## FInstallBundleSourcePlatformChunkInstall::TickUpdateChunkOrder

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformChunkInstall.cpp, строка 68 · function

```
void FInstallBundleSourcePlatformChunkInstall::TickUpdateChunkOrder()
```

AST · строки 68–121

```
70 Вызывает CSV_SCOPED_TIMING_STAT(InstallBundleManager, FInstallBundleSourcePlatformChunkInstall_TickUpdateChunkOrder)
72 Если (bChunkOrderDirty && !bIsUpdatingChunkOrder)
74   Записывает в bChunkOrderDirty значение false
75   Записывает в bIsUpdatingChunkOrder значение true
78   Объявляет — EInstallBundlePriority HighestPriority = EInstallBundlePriority::Count;
79   Объявляет — TArray<FName> HighestPriorityNamedChunks;
81   Перебор — for (const FContentRequestRef& ContentRequest : ContentRequests)
83     Объявляет — const FBundleInfo* BundleInfo = BundleInfoMap.Find(ContentRequest->BundleName);
84     Если (BundleInfo != nullptr)
86       Если (BundleInfo->Priority < HighestPriority)
88         Вызывает HighestPriorityNamedChunks.Reset()
89         Записывает в HighestPriority значение BundleInfo->Priority
91       Если (BundleInfo->Priority == HighestPriority)
93         Вызывает HighestPriorityNamedChunks.Add(BundleInfo->NamedChunk)
99   Если (HighestPriorityNamedChunks.Num() > 0)
101     Вызывает InstallBundleUtil::StartInstallBundleAsyncIOTask(GeneralAsyncTasks, [this,PriorityNamedChunks = MoveTemp(HighestPriorityNamedChunks)]() { for (FName NamedChunk : PriorityNamedChunks) { PlatformChunkInstall->PrioritizeNamedChunk( NamedChunk, EChunkPriority::High ); } }, [this]() { bIsUpdatingChunkOrder = false; } )
115   Иначе
118     Записывает в bIsUpdatingChunkOrder значение false
```

<a id="sym-231790"></a>

## FInstallBundleSourcePlatformChunkInstall::TickUpdateChunkOrder::__anon82462e450302

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformChunkInstall.cpp, строка 103 · function

```
FInstallBundleSourcePlatformChunkInstall::TickUpdateChunkOrder::__anon82462e450302()
```

Лямбда AST · строки 103–108

```
102 Захват лямбды — [this,PriorityNamedChunks = MoveTemp(HighestPriorityNamedChunks)]
104 Перебор — for (FName NamedChunk : PriorityNamedChunks)
106   Вызывает PlatformChunkInstall->PrioritizeNamedChunk( NamedChunk, EChunkPriority::High )
```

<a id="sym-231791"></a>

## FInstallBundleSourcePlatformChunkInstall::TickUpdateChunkOrder::__anon82462e450402

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformChunkInstall.cpp, строка 110 · function

```
FInstallBundleSourcePlatformChunkInstall::TickUpdateChunkOrder::__anon82462e450402()
```

Лямбда AST · строки 110–112

```
109 Захват лямбды — [this]
111 Записывает в bIsUpdatingChunkOrder значение false
```

<a id="sym-231792"></a>

## FInstallBundleSourcePlatformChunkInstall::Init

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformChunkInstall.cpp, строка 124 · function

```
FInstallBundleSourceInitInfo FInstallBundleSourcePlatformChunkInstall::Init(TSharedRef<InstallBundleUtil::FContentRequestStatsMap> InRequestStats,TSharedPtr<IAnalyticsProviderET> InAnalyticsProvider,TSharedPtr<InstallBundleUtil::PersistentStats::FPersistentStatContainerBase> InPersistentStatsContainer)
```

AST · строки 124–142

```
126 Вызывает CSV_SCOPED_TIMING_STAT(InstallBundleManager, FInstallBundleSourcePlatformChunkInstall_Init)
127 Объявляет — FInstallBundleSourceInitInfo InitInfo;
129 Если (!PlatformChunkInstall->SupportsBundleSource() || !PlatformChunkInstall->IsAvailable())
131   Вызывает LOG_SOURCE_CHUNKINSTALL(Display, TEXT("Platform chunk installer doesn't support bundles or this is not a packaged build, attempting to fallback to next bundle source."))
133   Записывает в InitState значение EInstallBundleManagerInitState::Failed
135   Записывает в InitInfo.Result значение EInstallBundleManagerInitResult::BuildMetaDataNotFound
136   Записывает в InitInfo.bShouldUseFallbackSource значение true
137   Возвращает InitInfo
140 Записывает в InitInfo значение FInstallBundleSourcePlatformBase::Init(InRequestStats, InAnalyticsProvider, InPersistentStatsContainer)
141 Возвращает InitInfo
```

<a id="sym-231793"></a>

## FInstallBundleSourcePlatformChunkInstall::AsyncInit

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformChunkInstall.cpp, строка 145 · function

```
void FInstallBundleSourcePlatformChunkInstall::AsyncInit(FInstallBundleSourceInitDelegate Callback)
```

AST · строки 145–380

```
147 Вызывает CSV_SCOPED_TIMING_STAT(InstallBundleManager, FInstallBundleSourcePlatformChunkInstall_AsyncInit)
150 Если (InitState == EInstallBundleManagerInitState::Failed)
152   Вызывает LOG_SOURCE_CHUNKINSTALL(Warning, TEXT("Retrying initialization"))
153   Записывает в InitState значение EInstallBundleManagerInitState::NotInitialized
156 Операция — struct AsyncInitContext { EInstallBundleManagerInitResult InitResult = EInstallBundleManagerInitResult::OK; TSet<FName> NamedChunks; TMap<FName, FBundleInfo> BundleInfoMap; TMap<FName, TArray<FString>> BundleToSubsetMap; TArray<TPair<FString, TArray<FRegexPattern>>> BundleRegexList; TArray<TPair<FString, TArray<FRegexPattern>>> BundleSubsetRegexList; IPlatformChunkInstall* PlatformChunkInstall; TSharedPtr<IInstallBundleManager> BundleManager; }
171 Объявляет — TSharedPtr<AsyncInitContext, ESPMode::ThreadSafe> Context = MakeShared<AsyncInitContext, ESPMode::ThreadSafe>();
172 Записывает в Context->BundleRegexList значение MoveTemp(BundleRegexList)
173 Записывает в Context->BundleSubsetRegexList значение MoveTemp(BundleSubsetRegexList)
174 Записывает в Context->PlatformChunkInstall значение PlatformChunkInstall
175 Записывает в Context->BundleManager значение IInstallBundleManager::GetPlatformInstallBundleManager()
178 Объявляет — auto AsyncInit = [Context]() mutable { // make sure there's a config
		const FConfigFile* InstallBundleConfig = GConfig->FindConfigFile(GInstallBundleIni);
		if (!InstallBundleConfig)
		{
			Context->InitResult = EInstallBundleManagerInitResult::ConfigurationError;
			return;
		}

		// read the default chunk name. this is used for bundles that have no platform data configured
		FString DefaultPlatformChunkName;
		GConfig->GetString(TEXT("InstallBundleSource.Platform.MiscSettings"), TEXT("DefaultPlatformChunkName"), DefaultPlatformChunkName, GInstallBundleIni);

		// cache all named chunks
		Context->NamedChunks.Append( Context->PlatformChunkInstall->GetNamedChunksByType(ENamedChunkType::OnDemand) );
		Context->NamedChunks.Append( Context->PlatformChunkInstall->GetNamedChunksByType(ENamedChunkType::Language) );
		LOG_SOURCE_CHUNKINSTALL(Display, TEXT("Platform chunk install has %d named chunks"), Context->NamedChunks.Num() );

		// create bundles & chunk data
		TSet<FName> KnownNamedChunks;
		TMap<FName, TArray<FString>> NamedChunkFilePaths;
		FString RootDir = FPaths::RootDir();
		bool bHasAbsoluteRootDir = !FPaths::IsRelative(RootDir);

		for (const TPair<FString, FConfigSection>& Pair : *InstallBundleConfig)
		{
			// make sure this is a suitable platform bundle
			const FString& Section = Pair.Key;
			if (!Section.StartsWith(InstallBundleUtil::GetInstallBundleSectionPrefix()))
			{
				continue;
			}
			
			// read the PlatformChunkID. Note this is only used for checking disabled or defaulted bundles (such as Game Feature Plugins)
			// it isn't actually used by this bundle source. At some point a PlatformChunkName-based equivalent will be added instead int32 PlatformChunkID = 0; InstallBundleConfig->GetInt(*Section, TEXT("PlatformChunkID"), PlatformChunkID); if (PlatformChunkID < 0) { continue; } FString PlatformChunkName; InstallBundleConfig->GetString(*Section, TEXT("PlatformChunkName"), PlatformChunkName); if (PlatformChunkID == 0 && PlatformChunkName.IsEmpty()) { // This bundle has no specific PlatformChunkName and the PlatformChunkID is either 0 ("default") or unspecified, so use the name of the default chunk name. // The code below will assume the chunk name is the same as the bundle name if it's not been specified.
				PlatformChunkName = DefaultPlatformChunkName;
			}

			// create bundle info
			FName BundleName( *Section.RightChop(InstallBundleUtil::GetInstallBundleSectionPrefix().Len()));
			FBundleInfo& BundleInfo = Context->BundleInfoMap.Add(BundleName);
			BundleInfo.NamedChunk = PlatformChunkName.IsEmpty() ? BundleName : FName(*PlatformChunkName);
			BundleInfo.Priority = EInstallBundlePriority::Normal;

			FString PriorityString;
			InstallBundleConfig->GetString(*Section, TEXT("Priority"), PriorityString);
			LexTryParseString(BundleInfo.Priority, *PriorityString);

			TArray<FString> BundleSubsets;
			InstallBundleConfig->GetArray(*Section, TEXT("Subsets"), BundleSubsets);
			if (!BundleSubsets.IsEmpty())
			{
				Context->BundleToSubsetMap.Add(BundleName, MoveTemp(BundleSubsets));
			}

			if (KnownNamedChunks.Contains(BundleInfo.NamedChunk))
			{
				continue;
			}
			KnownNamedChunks.Add(BundleInfo.NamedChunk);

			if (Context->NamedChunks.Contains(BundleInfo.NamedChunk))
			{
				// collect the paths for this bundle
				TArray<FString> FilesInChunk;
				if (Context->PlatformChunkInstall->GetPakFilesInNamedChunk(BundleInfo.NamedChunk, FilesInChunk))
				{
					for (const FString& FilePath : FilesInChunk)
					{
						FString ChunkFilePath = FilePath;
						if (bHasAbsoluteRootDir)
						{
							ChunkFilePath = TEXT("../../../") + ChunkFilePath;
						}
						FPaths::NormalizeFilename(ChunkFilePath);
						NamedChunkFilePaths.FindOrAdd(BundleInfo.NamedChunk).Add(ChunkFilePath);
					}
				}
			}

			LOG_SOURCE_CHUNKINSTALL(Display, TEXT("Initialized chunk %s (%d) for bundle %s %s"), *PlatformChunkName, PlatformChunkID, *BundleName.ToString(), (Context->NamedChunks.Contains(BundleInfo.NamedChunk)) ? TEXT("") : TEXT("...not named chunk!") );
		}

		// collect pak search directories
		TArray<FString> PakFolders;
		FPakPlatformFile::GetPakFolders(FCommandLine::Get(), PakFolders);
		
		TArray<FString> PakSearchDirs;
		PakSearchDirs.Empty(PakFolders.Num());
		for (FString& PakFolder : PakFolders)
		{
			if (bHasAbsoluteRootDir && FPaths::IsRelative(PakFolder))
			{
				PakSearchDirs.Add(MoveTemp(PakFolder));
			}
			else if (PakFolder.StartsWith(RootDir))
			{
				verify(FPaths::MakePathRelativeTo(PakSearchDirs.Add_GetRef(MoveTemp(PakFolder)), *RootDir));
			}
		}

		// More than one bundle can map to the same chunk, so map chunk files to the correct bundles
		for (TPair<FName, TArray<FString>>& FilePathPair : NamedChunkFilePaths)
		{
			for (FString& Path : FilePathPair.Value)
			{
				if (!Algo::AnyOf(PakSearchDirs, [&Path](const FString& Dir) { return Path.StartsWith(Dir); }))
				{
					// Only want to mount content in PakSearchDirs and don't mount // any other content that may be in the package. continue; } FString BundleName; if (InstallBundleUtil::MatchBundleRegex(Context->BundleRegexList, Path, BundleName)) { FName BundleFName(*BundleName); FBundleInfo& BundleInfo = Context->BundleInfoMap.FindChecked(BundleFName); TArray<FString>* BundleSubsets = Context->BundleToSubsetMap.Find(BundleFName); const int32 iSubset = (!BundleSubsets) ? INDEX_NONE : Context->BundleManager->SelectBundleSubset(BundleName, *BundleSubsets); if (!BundleSubsets || !BundleSubsets->IsValidIndex(iSubset) || InstallBundleUtil::MatchBundleSubsetRegex((*BundleSubsets)[iSubset], Context->BundleSubsetRegexList, Path)) { BundleInfo.FilePaths.AddUnique(MoveTemp(Path)); } } else { checkf(false, TEXT("Failed to map chunk file %s to an install bundle"), *Path); } } } };
328 Объявляет — auto OnAsyncInitComplete = [this, Context, OnInitCompleteCallback = MoveTemp(Callback)]() mutable { check(IsInGameThread()); FInstallBundleSourceAsyncInitInfo InitInfo; InitInfo.Result = Context->InitResult; if (InitInfo.Result == EInstallBundleManagerInitResult::OK) { // initialization succeeded - store the initialized data BundleInfoMap = MoveTemp(Context->BundleInfoMap); NamedChunks = MoveTemp(Context->NamedChunks); for (const auto& BundleInfo : BundleInfoMap) { LOG_SOURCE_CHUNKINSTALL(Display, TEXT("%32s -> %-32s (%d file paths)"), *BundleInfo.Key.ToString(), *BundleInfo.Value.NamedChunk.ToString(), BundleInfo.Value.FilePaths.Num()); } LOG_SOURCE_CHUNKINSTALL(Display, TEXT("Initialization completed - %d bundles, %d named chunks"), BundleInfoMap.Num(), NamedChunks.Num() ); InitState = EInstallBundleManagerInitState::Succeeded; } else { LOG_SOURCE_CHUNKINSTALL(Error, TEXT("Initialization Failed - %s"), LexToString(InitInfo.Result)); InitState = EInstallBundleManagerInitState::Failed; } LOG_SOURCE_CHUNKINSTALL(Display, TEXT("Fire Init Analytic: %s"), LexToString(InitInfo.Result)); InstallBundleManagerAnalytics::FireEvent_InitBundleSourcePlatformChunkInstallComplete(AnalyticsProvider.Get(), LexToString(InitInfo.Result)); OnInitCompleteCallback.Execute(AsShared(), MoveTemp(InitInfo)); };
360 Объявляет — auto OnPlatformChunkInstallComplete = [this, Context, AsyncInit = MoveTemp(AsyncInit), OnAsyncInitComplete = MoveTemp(OnAsyncInitComplete)](bool bSuccess) mutable { check(IsInGameThread()); if (bSuccess) { // next start the async bundle initialize LOG_SOURCE_CHUNKINSTALL(Display, TEXT("Platform chunk installer init succeeded") ); InstallBundleUtil::StartInstallBundleAsyncIOTask(GeneralAsyncTasks, MoveTemp(AsyncInit), MoveTemp(OnAsyncInitComplete)); } else { LOG_SOURCE_CHUNKINSTALL(Error, TEXT("Initialization Failed - platform chunk installer async init failed")); Context->InitResult = EInstallBundleManagerInitResult::ConfigurationError; OnAsyncInitComplete(); } };
379 Вызывает PlatformChunkInstall->AsyncInit(OnPlatformChunkInstallComplete)
```

<a id="sym-231794"></a>

## FInstallBundleSourcePlatformChunkInstall::AsyncInit::__anon82462e450502

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformChunkInstall.cpp, строка 179 · function

```
FInstallBundleSourcePlatformChunkInstall::AsyncInit::__anon82462e450502()
```

Лямбда AST · строки 179–326

```
178 Захват лямбды — [Context]
181 Объявляет — const FConfigFile* InstallBundleConfig = GConfig->FindConfigFile(GInstallBundleIni);
182 Если (!InstallBundleConfig)
184   Записывает в Context->InitResult значение EInstallBundleManagerInitResult::ConfigurationError
185   Завершает вызов без значения
189 Объявляет — FString DefaultPlatformChunkName;
190 Вызывает GConfig->GetString(TEXT("InstallBundleSource.Platform.MiscSettings"), TEXT("DefaultPlatformChunkName"), DefaultPlatformChunkName, GInstallBundleIni)
193 Вызывает Context->NamedChunks.Append( Context->PlatformChunkInstall->GetNamedChunksByType(ENamedChunkType::OnDemand) )
194 Вызывает Context->NamedChunks.Append( Context->PlatformChunkInstall->GetNamedChunksByType(ENamedChunkType::Language) )
195 Вызывает LOG_SOURCE_CHUNKINSTALL(Display, TEXT("Platform chunk install has %d named chunks"), Context->NamedChunks.Num() )
198 Объявляет — TSet<FName> KnownNamedChunks;
199 Объявляет — TMap<FName, TArray<FString>> NamedChunkFilePaths;
200 Объявляет — FString RootDir = FPaths::RootDir();
201 Объявляет — bool bHasAbsoluteRootDir = !FPaths::IsRelative(RootDir);
203 Перебор — for (const TPair<FString, FConfigSection>& Pair : *InstallBundleConfig)
206   Объявляет — const FString& Section = Pair.Key;
207   Если (!Section.StartsWith(InstallBundleUtil::GetInstallBundleSectionPrefix()))
209     Переходит к следующей итерации — continue;
214   Объявляет — int32 PlatformChunkID = 0;
215   Вызывает InstallBundleConfig->GetInt(*Section, TEXT("PlatformChunkID"), PlatformChunkID)
216   Если (PlatformChunkID < 0)
218     Переходит к следующей итерации — continue;
221   Объявляет — FString PlatformChunkName;
222   Вызывает InstallBundleConfig->GetString(*Section, TEXT("PlatformChunkName"), PlatformChunkName)
223   Если (PlatformChunkID == 0 && PlatformChunkName.IsEmpty())
227     Записывает в PlatformChunkName значение DefaultPlatformChunkName
231   Объявляет — FName BundleName( *Section.RightChop(InstallBundleUtil::GetInstallBundleSectionPrefix().Len()));
232   Объявляет — FBundleInfo& BundleInfo = Context->BundleInfoMap.Add(BundleName);
233   Записывает в BundleInfo.NamedChunk значение PlatformChunkName.IsEmpty() ? BundleName : FName(*PlatformChunkName)
234   Записывает в BundleInfo.Priority значение EInstallBundlePriority::Normal
236   Объявляет — FString PriorityString;
237   Вызывает InstallBundleConfig->GetString(*Section, TEXT("Priority"), PriorityString)
238   Вызывает LexTryParseString(BundleInfo.Priority, *PriorityString)
240   Объявляет — TArray<FString> BundleSubsets;
241   Вызывает InstallBundleConfig->GetArray(*Section, TEXT("Subsets"), BundleSubsets)
242   Если (!BundleSubsets.IsEmpty())
244     Вызывает Context->BundleToSubsetMap.Add(BundleName, MoveTemp(BundleSubsets))
247   Если (KnownNamedChunks.Contains(BundleInfo.NamedChunk))
249     Переходит к следующей итерации — continue;
251   Вызывает KnownNamedChunks.Add(BundleInfo.NamedChunk)
253   Если (Context->NamedChunks.Contains(BundleInfo.NamedChunk))
256     Объявляет — TArray<FString> FilesInChunk;
257     Если (Context->PlatformChunkInstall->GetPakFilesInNamedChunk(BundleInfo.NamedChunk, FilesInChunk))
259       Перебор — for (const FString& FilePath : FilesInChunk)
261         Объявляет — FString ChunkFilePath = FilePath;
262         Если (bHasAbsoluteRootDir)
264           Записывает в ChunkFilePath значение TEXT("../../../") + ChunkFilePath
266         Вызывает FPaths::NormalizeFilename(ChunkFilePath)
267         Вызывает NamedChunkFilePaths.FindOrAdd(BundleInfo.NamedChunk).Add(ChunkFilePath)
272   Вызывает LOG_SOURCE_CHUNKINSTALL(Display, TEXT("Initialized chunk %s (%d) for bundle %s %s"), *PlatformChunkName, PlatformChunkID, *BundleName.ToString(), (Context->NamedChunks.Contains(BundleInfo.NamedChunk)) ? TEXT("") : TEXT("...not named chunk!") )
276 Объявляет — TArray<FString> PakFolders;
277 Вызывает FPakPlatformFile::GetPakFolders(FCommandLine::Get(), PakFolders)
279 Объявляет — TArray<FString> PakSearchDirs;
280 Вызывает PakSearchDirs.Empty(PakFolders.Num())
281 Перебор — for (FString& PakFolder : PakFolders)
283   Если (bHasAbsoluteRootDir && FPaths::IsRelative(PakFolder))
285     Вызывает PakSearchDirs.Add(MoveTemp(PakFolder))
287   Иначе
287     Если (PakFolder.StartsWith(RootDir))
289       Вызывает verify(FPaths::MakePathRelativeTo(PakSearchDirs.Add_GetRef(MoveTemp(PakFolder)), *RootDir))
294 Перебор — for (TPair<FName, TArray<FString>>& FilePathPair : NamedChunkFilePaths)
296   Перебор — for (FString& Path : FilePathPair.Value)
298     Если (!Algo::AnyOf(PakSearchDirs, [&Path](const FString& Dir) { return Path.StartsWith(Dir); }))
302       Переходит к следующей итерации — continue;
305     Объявляет — FString BundleName;
306     Если (InstallBundleUtil::MatchBundleRegex(Context->BundleRegexList, Path, BundleName))
308       Объявляет — FName BundleFName(*BundleName);
309       Объявляет — FBundleInfo& BundleInfo = Context->BundleInfoMap.FindChecked(BundleFName);
310       Объявляет — TArray<FString>* BundleSubsets = Context->BundleToSubsetMap.Find(BundleFName);
312       Объявляет — const int32 iSubset = (!BundleSubsets) ? INDEX_NONE : Context->BundleManager->SelectBundleSubset(BundleName, *BundleSubsets);
314       Если (!BundleSubsets || !BundleSubsets->IsValidIndex(iSubset) || InstallBundleUtil::MatchBundleSubsetRegex((*BundleSubsets)[iSubset], Context->BundleSubsetRegexList, Path))
317         Вызывает BundleInfo.FilePaths.AddUnique(MoveTemp(Path))
320     Иначе
322       Вызывает checkf(false, TEXT("Failed to map chunk file %s to an install bundle"), *Path)
```

<a id="sym-231795"></a>

## FInstallBundleSourcePlatformChunkInstall::AsyncInit::__anon82462e450502::__anon82462e450602

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformChunkInstall.cpp, строка 298 · function

```
FInstallBundleSourcePlatformChunkInstall::AsyncInit::__anon82462e450502::__anon82462e450602(const FString& Dir)
```

Лямбда AST · строки 298–298

```
298 Захват лямбды — [&Path]
298 Возвращает Path.StartsWith(Dir)
```

<a id="sym-231796"></a>

## FInstallBundleSourcePlatformChunkInstall::AsyncInit::__anon82462e450702

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformChunkInstall.cpp, строка 329 · function

```
FInstallBundleSourcePlatformChunkInstall::AsyncInit::__anon82462e450702()
```

Лямбда AST · строки 329–358

```
328 Захват лямбды — [this, Context, OnInitCompleteCallback = MoveTemp(Callback)]
330 Вызывает check(IsInGameThread())
332 Объявляет — FInstallBundleSourceAsyncInitInfo InitInfo;
333 Записывает в InitInfo.Result значение Context->InitResult
335 Если (InitInfo.Result == EInstallBundleManagerInitResult::OK)
338   Записывает в BundleInfoMap значение MoveTemp(Context->BundleInfoMap)
339   Записывает в NamedChunks значение MoveTemp(Context->NamedChunks)
341   Перебор — for (const auto& BundleInfo : BundleInfoMap)
343     Вызывает LOG_SOURCE_CHUNKINSTALL(Display, TEXT("%32s -> %-32s (%d file paths)"), *BundleInfo.Key.ToString(), *BundleInfo.Value.NamedChunk.ToString(), BundleInfo.Value.FilePaths.Num())
345   Вызывает LOG_SOURCE_CHUNKINSTALL(Display, TEXT("Initialization completed - %d bundles, %d named chunks"), BundleInfoMap.Num(), NamedChunks.Num() )
346   Записывает в InitState значение EInstallBundleManagerInitState::Succeeded
348 Иначе
350   Вызывает LOG_SOURCE_CHUNKINSTALL(Error, TEXT("Initialization Failed - %s"), LexToString(InitInfo.Result))
351   Записывает в InitState значение EInstallBundleManagerInitState::Failed
354 Вызывает LOG_SOURCE_CHUNKINSTALL(Display, TEXT("Fire Init Analytic: %s"), LexToString(InitInfo.Result))
355 Вызывает InstallBundleManagerAnalytics::FireEvent_InitBundleSourcePlatformChunkInstallComplete(AnalyticsProvider.Get(), LexToString(InitInfo.Result))
357 Вызывает OnInitCompleteCallback.Execute(AsShared(), MoveTemp(InitInfo))
```

<a id="sym-231797"></a>

## FInstallBundleSourcePlatformChunkInstall::AsyncInit::__anon82462e450802

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformChunkInstall.cpp, строка 361 · function

```
FInstallBundleSourcePlatformChunkInstall::AsyncInit::__anon82462e450802(bool bSuccess)
```

Лямбда AST · строки 361–376

```
360 Захват лямбды — [this, Context, AsyncInit = MoveTemp(AsyncInit), OnAsyncInitComplete = MoveTemp(OnAsyncInitComplete)]
362 Вызывает check(IsInGameThread())
364 Если (bSuccess)
367   Вызывает LOG_SOURCE_CHUNKINSTALL(Display, TEXT("Platform chunk installer init succeeded") )
368   Вызывает InstallBundleUtil::StartInstallBundleAsyncIOTask(GeneralAsyncTasks, MoveTemp(AsyncInit), MoveTemp(OnAsyncInitComplete))
370 Иначе
372   Вызывает LOG_SOURCE_CHUNKINSTALL(Error, TEXT("Initialization Failed - platform chunk installer async init failed"))
373   Записывает в Context->InitResult значение EInstallBundleManagerInitResult::ConfigurationError
374   Вызывает OnAsyncInitComplete()
```

<a id="sym-231798"></a>

## FInstallBundleSourcePlatformChunkInstall::QueryPersistentBundleInfo

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformChunkInstall.cpp, строка 383 · function

```
bool FInstallBundleSourcePlatformChunkInstall::QueryPersistentBundleInfo(FInstallBundleSourcePersistentBundleInfo & SourceBundleInfo) const
```

AST · строки 383–413

```
386 Объявляет — const FBundleInfo* BundleInfo = BundleInfoMap.Find(SourceBundleInfo.BundleName);
387 Если (BundleInfo == nullptr)
389   Возвращает false
392 Записывает в SourceBundleInfo.bContainsIoStoreOnDemandToc значение Algo::AnyOf( BundleInfo->FilePaths, [](FStringView File) { return File.EndsWith(TEXTVIEW(".uondemandtoc")); })
396 Если (SourceBundleInfo.bIsStartup)
398   Записывает в SourceBundleInfo.BundleContentState значение EInstallBundleInstallState::UpToDate
399   Возвращает true
403 Объявляет — FChunkInstallationStatusDetail ChunkStatusDetail;
404 Если (PlatformChunkInstall->GetNamedChunkInstallationStatus(BundleInfo->NamedChunk, ChunkStatusDetail))
406   Записывает в SourceBundleInfo.CurrentInstallSize значение ChunkStatusDetail.CurrentInstallSize
407   Записывает в SourceBundleInfo.FullInstallSize значение ChunkStatusDetail.FullInstallSize
408   Записывает в SourceBundleInfo.BundleContentState значение ChunkStatusDetail.bIsInstalled ? EInstallBundleInstallState::UpToDate : EInstallBundleInstallState::NotInstalled
409   Возвращает true
412 Возвращает true
```

<a id="sym-231799"></a>

## FInstallBundleSourcePlatformChunkInstall::QueryPersistentBundleInfo::__anon82462e450902

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformChunkInstall.cpp, строка 393 · function

```
FInstallBundleSourcePlatformChunkInstall::QueryPersistentBundleInfo::__anon82462e450902(FStringView File)
```

Лямбда AST · строки 393–393

```
393 Захват лямбды — []
393 Возвращает File.EndsWith(TEXTVIEW(".uondemandtoc"))
```

<a id="sym-231800"></a>

## FInstallBundleSourcePlatformChunkInstall::GetContentState

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformChunkInstall.cpp, строка 416 · function

```
void FInstallBundleSourcePlatformChunkInstall::GetContentState(TArrayView<const FName> BundleNames,EInstallBundleGetContentStateFlags Flags,FInstallBundleGetContentStateDelegate Callback)
```

AST · строки 416–475

```
418 Вызывает CSV_SCOPED_TIMING_STAT(InstallBundleManager, FInstallBundleSourcePlatformChunkInstall_GetContentState)
420 Объявляет — FInstallBundleCombinedContentState State;
421 Вызывает State.CurrentVersion.Add(GetSourceType(), InstallBundleUtil::GetAppVersion())
424 Объявляет — TMap<FName,uint64> BundleToRemaingDownloadSize;
425 Перебор — for (const FName& BundleName : BundleNames)
427   Объявляет — const FBundleInfo* BundleInfo = BundleInfoMap.Find(BundleName);
428   Если (BundleInfo != nullptr)
430     Объявляет — FChunkInstallationStatusDetail ChunkStatusDetail;
431     Объявляет — bool bHasChunkStatus = PlatformChunkInstall->GetNamedChunkInstallationStatus( BundleInfo->NamedChunk, ChunkStatusDetail );
433     Объявляет — FInstallBundleContentState& IndividualBundleState = State.IndividualBundleStates.Add(BundleName);
434     Если (bHasChunkStatus && ChunkStatusDetail.bIsInstalled)
436       Записывает в IndividualBundleState.State значение EInstallBundleInstallState::UpToDate
437       Вызывает IndividualBundleState.Version.Add(GetSourceType(), InstallBundleUtil::GetAppVersion())
439     Иначе
443       Записывает в IndividualBundleState.State значение EInstallBundleInstallState::NotInstalled
444       Вызывает IndividualBundleState.Version.Add(GetSourceType(), TEXT(""))
447     Объявляет — uint64 RemainingDownloadSize = 0;
448     Если (bHasChunkStatus)
450       Вызывает check( ChunkStatusDetail.CurrentInstallSize <= ChunkStatusDetail.FullInstallSize)
451       Записывает в RemainingDownloadSize значение (ChunkStatusDetail.FullInstallSize - ChunkStatusDetail.CurrentInstallSize)
453       Обновляет State.ContentSize.DownloadSize операцией += с RemainingDownloadSize
454       Обновляет State.ContentSize.CurrentSizeOnDiskOtherDirs операцией += с ChunkStatusDetail.CurrentInstallSize
455       Обновляет State.ContentSize.SpaceRequiredForInstallOtherDirs операцией += с RemainingDownloadSize
457     Вызывает BundleToRemaingDownloadSize.Add(BundleName, RemainingDownloadSize)
462 Перебор — for (TTuple<FName,FInstallBundleContentState>& BundleStatePair : State.IndividualBundleStates)
464   Если (State.ContentSize.DownloadSize == 0)
466     Записывает в BundleStatePair.Value.Weight значение 1.0f / BundleNames.Num()
467     Переходит к следующей итерации — continue;
470   Объявляет — double Weight = (double)BundleToRemaingDownloadSize[BundleStatePair.Key] / (double)State.ContentSize.DownloadSize;
471   Записывает в BundleStatePair.Value.Weight значение FMath::Max(Weight, InstallBundleUtil::MinimumBundleWeight)
474 Вызывает Callback.ExecuteIfBound(MoveTemp(State))
```

<a id="sym-231801"></a>

## FInstallBundleSourcePlatformChunkInstall::GetBundleSkipReason

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformChunkInstall.cpp, строка 478 · function

```
EInstallBundleSourceBundleSkipReason FInstallBundleSourcePlatformChunkInstall::GetBundleSkipReason(FName BundleName) const
```

AST · строки 478–501

```
480 Объявляет — EInstallBundleSourceBundleSkipReason SkipReason = EInstallBundleSourceBundleSkipReason::None;
482 Объявляет — const FBundleInfo* BundleInfo = BundleInfoMap.Find(BundleName);
483 Если (BundleInfo == nullptr)
485   Вызывает LOG_SOURCE_CHUNKINSTALL(Verbose, TEXT("Skipping Bundle %s - no equivalent platform named chunk - allowing anyway"), *BundleName.ToString())
486   Возвращает SkipReason
489 Объявляет — bool SkipLanguageBundlesIfNotForCurrentLocale = true;
490 Если (!GConfig->GetBool(TEXT("InstallBundleSource.Platform.MiscSettings"), TEXT("SkipLanguageBundlesIfNotForCurrentLocale"), SkipLanguageBundlesIfNotForCurrentLocale, GInstallBundleIni))
492   Записывает в SkipLanguageBundlesIfNotForCurrentLocale значение true
494 Если (SkipLanguageBundlesIfNotForCurrentLocale && !PlatformChunkInstall->IsNamedChunkForCurrentLocale(BundleInfo->NamedChunk))
496   Вызывает LOG_SOURCE_CHUNKINSTALL(Verbose, TEXT("Skipping Bundle %s - Locale not current"), *BundleName.ToString())
497   Обновляет SkipReason операцией |= с EInstallBundleSourceBundleSkipReason::LanguageNotCurrent
500 Возвращает SkipReason
```

<a id="sym-231802"></a>

## FInstallBundleSourcePlatformChunkInstall::RequestUpdateContent

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformChunkInstall.cpp, строка 504 · function

```
void FInstallBundleSourcePlatformChunkInstall::RequestUpdateContent(FRequestUpdateContentBundleContext Context)
```

AST · строки 504–575

```
506 Вызывает LOG_SOURCE_CHUNKINSTALL_OVERRIDE(Context.LogVerbosityOverride, Display, TEXT("Requesting Bundle %s"), *Context.BundleName.ToString())
509 Объявляет — bool bFailed = false;
510 Объявляет — const FBundleInfo* BundleInfo = BundleInfoMap.Find(Context.BundleName);
511 Если (BundleInfo == nullptr)
513   Вызывает LOG_SOURCE_CHUNKINSTALL_OVERRIDE(Context.LogVerbosityOverride, Display, TEXT("Bundle %s is unknown"), *Context.BundleName.ToString())
514   Записывает в bFailed значение true
516 Иначе
516   Если (!NamedChunks.Contains(BundleInfo->NamedChunk))
518     Вызывает LOG_SOURCE_CHUNKINSTALL_OVERRIDE(Context.LogVerbosityOverride, Display, TEXT("Bundle %s is not named chunk"), *Context.BundleName.ToString())
519     Записывает в bFailed значение true
521   Иначе
521     Если (ContentRequests.ContainsByPredicate([BundleName = Context.BundleName](const FContentRequestRef& ContentRequest) { return ContentRequest->BundleName == BundleName; }))
523       Вызывает LOG_SOURCE_CHUNKINSTALL_OVERRIDE(Context.LogVerbosityOverride, Error, TEXT("Bundle %s install already in progress (named chunk: %s)"), *Context.BundleName.ToString(), *BundleInfo->NamedChunk.ToString())
524       Записывает в bFailed значение true
526     Иначе
526       Если (PlatformChunkInstall->GetNamedChunkLocation(BundleInfo->NamedChunk) == EChunkLocation::LocalFast)
528         Вызывает LOG_SOURCE_CHUNKINSTALL_OVERRIDE(Context.LogVerbosityOverride, Display, TEXT("Bundle request %s finished. (named chunk %s already installed)"), *Context.BundleName.ToString(), *BundleInfo->NamedChunk.ToString() )
531         Объявляет — FInstallBundleSourceUpdateContentResultInfo ResultInfo;
532         Записывает в ResultInfo.BundleName значение Context.BundleName
533         Записывает в ResultInfo.Result значение EInstallBundleResult::OK
534         Записывает в ResultInfo.ContentPaths значение BundleInfo->FilePaths
535         Записывает в ResultInfo.bContentWasInstalled значение false
537         Объявляет — InstallBundleUtil::FConfigMountOptions ConfigMountOptions;
538         Вызывает InstallBundleUtil::GetMountOptionsFromConfig(FNameBuilder(Context.BundleName), ConfigMountOptions)
540         Если (ConfigMountOptions.bWithSoftReferences)
542           Обновляет ResultInfo.MountOptions.MountFlags операцией |= с FPakMountOptions::EMountFlags::WithSoftReferences
545         Вызывает Context.CompleteCallback.ExecuteIfBound(AsShared(), MoveTemp(ResultInfo))
547       Иначе
549         Объявляет — bool bIsInstalling = PlatformChunkInstall->InstallNamedChunk(BundleInfo->NamedChunk);
550         Если (bIsInstalling)
552           Объявляет — FContentRequestRef& NewRequest = ContentRequests.Emplace_GetRef(MakeShared<FContentRequest, ESPMode::ThreadSafe>());
553           Записывает в NewRequest->BundleName значение Context.BundleName
554           Записывает в NewRequest->ContentPaths значение BundleInfo->FilePaths
555           Записывает в NewRequest->LogVerbosityOverride значение Context.LogVerbosityOverride
556           Записывает в NewRequest->CompleteCallback значение MoveTemp(Context.CompleteCallback)
558           Записывает в bChunkOrderDirty значение true
560         Иначе
562           Вызывает LOG_SOURCE_CHUNKINSTALL_OVERRIDE(Context.LogVerbosityOverride, Display, TEXT("Bundle %s failed to start"), *Context.BundleName.ToString())
563           Записывает в bFailed значение true
567 Если (bFailed)
570   Объявляет — FInstallBundleSourceUpdateContentResultInfo ResultInfo;
571   Записывает в ResultInfo.BundleName значение Context.BundleName
572   Записывает в ResultInfo.Result значение EInstallBundleResult::OK
573   Вызывает Context.CompleteCallback.ExecuteIfBound(AsShared(), MoveTemp(ResultInfo))
```

<a id="sym-231803"></a>

## FInstallBundleSourcePlatformChunkInstall::RequestUpdateContent::__anon82462e450a02

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformChunkInstall.cpp, строка 521 · function

```
FInstallBundleSourcePlatformChunkInstall::RequestUpdateContent::__anon82462e450a02(const FContentRequestRef& ContentRequest)
```

Лямбда AST · строки 521–521

```
521 Захват лямбды — [BundleName = Context.BundleName]
521 Возвращает ContentRequest->BundleName == BundleName
```

<a id="sym-231804"></a>

## FInstallBundleSourcePlatformChunkInstall::RequestReleaseContent

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformChunkInstall.cpp, строка 578 · function

```
void FInstallBundleSourcePlatformChunkInstall::RequestReleaseContent(FRequestReleaseContentBundleContext Context)
```

AST · строки 578–640

```
580 Вызывает LOG_SOURCE_CHUNKINSTALL_OVERRIDE(Context.LogVerbosityOverride, Display, TEXT("Requesting Release Bundle %s"), *Context.BundleName.ToString())
583 Объявляет — bool bFailed = false;
584 Объявляет — const FBundleInfo* BundleInfo = BundleInfoMap.Find(Context.BundleName);
585 Если (BundleInfo == nullptr)
587   Вызывает LOG_SOURCE_CHUNKINSTALL_OVERRIDE(Context.LogVerbosityOverride, Display, TEXT("Bundle %s is unknown"), *Context.BundleName.ToString())
588   Записывает в bFailed значение true
590 Иначе
590   Если (!NamedChunks.Contains(BundleInfo->NamedChunk))
592     Вызывает LOG_SOURCE_CHUNKINSTALL_OVERRIDE(Context.LogVerbosityOverride, Display, TEXT("Bundle %s is not named chunk"), *Context.BundleName.ToString())
593     Записывает в bFailed значение true
595   Иначе
595     Если ( ContentReleaseRequests.ContainsByPredicate( [BundleName = Context.BundleName](const FContentReleaseRequestRef& ContentReleaseRequest) { return ContentReleaseRequest->BundleName == BundleName; } ))
597       Вызывает LOG_SOURCE_CHUNKINSTALL_OVERRIDE(Context.LogVerbosityOverride, Error, TEXT("Bundle %s removal already in progress (named chunk: %s)"), *Context.BundleName.ToString(), *BundleInfo->NamedChunk.ToString())
598       Записывает в bFailed значение true
600     Иначе
600       Если (PlatformChunkInstall->GetNamedChunkLocation(BundleInfo->NamedChunk) == EChunkLocation::NotAvailable)
602         Вызывает LOG_SOURCE_CHUNKINSTALL_OVERRIDE(Context.LogVerbosityOverride, Error, TEXT("Bundle %s is already uninstalled (named chunk: %s)"), *Context.BundleName.ToString(), *BundleInfo->NamedChunk.ToString())
604         Объявляет — FInstallBundleSourceReleaseContentResultInfo ResultInfo;
605         Записывает в ResultInfo.BundleName значение Context.BundleName
606         Записывает в ResultInfo.Result значение EInstallBundleReleaseResult::OK
607         Записывает в ResultInfo.bContentWasRemoved значение true
608         Вызывает Context.CompleteCallback.ExecuteIfBound(AsShared(), MoveTemp(ResultInfo))
610       Иначе
610         Если (!EnumHasAnyFlags(Context.Flags, EInstallBundleReleaseRequestFlags::RemoveFilesIfPossible))
613           Записывает в bFailed значение true
615         Иначе
617           Объявляет — bool bIsUninstalling = PlatformChunkInstall->UninstallNamedChunk(BundleInfo->NamedChunk);
618           Если (bIsUninstalling)
620             Объявляет — FContentReleaseRequestRef& NewRequest = ContentReleaseRequests.Emplace_GetRef(MakeShared<FContentReleaseRequest, ESPMode::ThreadSafe>());
621             Записывает в NewRequest->BundleName значение Context.BundleName
622             Записывает в NewRequest->LogVerbosityOverride значение Context.LogVerbosityOverride
623             Записывает в NewRequest->CompleteCallback значение MoveTemp(Context.CompleteCallback)
625           Иначе
627             Вызывает LOG_SOURCE_CHUNKINSTALL_OVERRIDE(Context.LogVerbosityOverride, Display, TEXT("Bundle remove %s failed"), *Context.BundleName.ToString())
628             Записывает в bFailed значение true
632 Если (bFailed)
635   Объявляет — FInstallBundleSourceReleaseContentResultInfo ResultInfo;
636   Записывает в ResultInfo.BundleName значение Context.BundleName
637   Записывает в ResultInfo.Result значение EInstallBundleReleaseResult::OK
638   Вызывает Context.CompleteCallback.ExecuteIfBound(AsShared(), MoveTemp(ResultInfo))
```

<a id="sym-231805"></a>

## FInstallBundleSourcePlatformChunkInstall::RequestReleaseContent::__anon82462e450b02

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformChunkInstall.cpp, строка 595 · function

```
FInstallBundleSourcePlatformChunkInstall::RequestReleaseContent::__anon82462e450b02(const FContentReleaseRequestRef& ContentReleaseRequest)
```

Лямбда AST · строки 595–595

```
595 Захват лямбды — [BundleName = Context.BundleName]
595 Возвращает ContentReleaseRequest->BundleName == BundleName
```

<a id="sym-231806"></a>

## FInstallBundleSourcePlatformChunkInstall::CancelBundles

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformChunkInstall.cpp, строка 643 · function

```
void FInstallBundleSourcePlatformChunkInstall::CancelBundles(TArrayView<const FName> BundleNames)
```

AST · строки 643–663

```
645 Вызывает CSV_SCOPED_TIMING_STAT(InstallBundleManager, FInstallBundleSourcePlatformChunkInstall_CancelBundles)
647 Перебор — for ( FName BundleName : BundleNames)
649   Объявляет — FContentRequestRef* ContentRequestPtr = ContentRequests.FindByPredicate( [BundleName](const FContentRequestRef& ContentRequest) { return ContentRequest->BundleName == BundleName; } );
650   Если (ContentRequestPtr != nullptr)
652     Объявляет — FContentRequestRef ContentRequest = (*ContentRequestPtr);
653     Записывает в ContentRequest->bCancelled значение true
655     Объявляет — const FBundleInfo* BundleInfo = BundleInfoMap.Find(BundleName);
656     Если (BundleInfo != nullptr)
658       Объявляет — bool bCancelled = PlatformChunkInstall->CancelNamedChunkInstall(BundleInfo->NamedChunk);
659       Вызывает LOG_SOURCE_CHUNKINSTALL(Display, TEXT("Named chunk %s cancellation for bundle %s returned %s"), *BundleInfo->NamedChunk.ToString(), *BundleName.ToString(), *LexToString(bCancelled) )
```

<a id="sym-231807"></a>

## FInstallBundleSourcePlatformChunkInstall::CancelBundles::__anon82462e450c02

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformChunkInstall.cpp, строка 649 · function

```
FInstallBundleSourcePlatformChunkInstall::CancelBundles::__anon82462e450c02(const FContentRequestRef& ContentRequest)
```

Лямбда AST · строки 649–649

```
649 Захват лямбды — [BundleName]
649 Возвращает ContentRequest->BundleName == BundleName
```

<a id="sym-231808"></a>

## FInstallBundleSourcePlatformChunkInstall::GetBundleProgress

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformChunkInstall.cpp, строка 666 · function

```
TOptional<FInstallBundleSourceProgress> FInstallBundleSourcePlatformChunkInstall::GetBundleProgress(FName BundleName) const
```

AST · строки 666–681

```
668 Объявляет — TOptional<FInstallBundleSourceProgress> Status;
670 Объявляет — const FBundleInfo* BundleInfo = BundleInfoMap.Find(BundleName);
671 Если (BundleInfo != nullptr)
673   Объявляет — float ProgressPercent = PlatformChunkInstall->GetNamedChunkProgress(BundleInfo->NamedChunk, EChunkProgressReportingType::PercentageComplete);
675   Вызывает Status.Emplace()
676   Записывает в Status->BundleName значение BundleName
677   Записывает в Status->Install_Percent значение (ProgressPercent / 100.0f)
680 Возвращает Status
```

<a id="sym-231809"></a>

## FInstallBundleSourcePlatformChunkInstall::OnNamedChunkInstall

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformChunkInstall.cpp, строка 683 · function

```
void FInstallBundleSourcePlatformChunkInstall::OnNamedChunkInstall(const FNamedChunkCompleteCallbackParam & Param)
```

AST · строки 683–752

```
686 Перебор — for ( FContentRequestRef Request : ContentRequests)
688   Если (GetNamedChunkForBundle(Request->BundleName) != Param.NamedChunk)
690     Переходит к следующей итерации — continue;
693   Если (Request->bCancelled)
695     Вызывает LOG_SOURCE_CHUNKINSTALL_OVERRIDE(Request->LogVerbosityOverride, Display, TEXT("Bundle %s cancelled"), *Request->BundleName.ToString())
697     Объявляет — FInstallBundleSourceUpdateContentResultInfo ResultInfo;
698     Записывает в ResultInfo.BundleName значение Request->BundleName
699     Записывает в ResultInfo.Result значение EInstallBundleResult::UserCancelledError
701     Вызывает Request->CompleteCallback.ExecuteIfBound(AsShared(), MoveTemp(ResultInfo))
703   Иначе
705     Вызывает LOG_SOURCE_CHUNKINSTALL_OVERRIDE(Request->LogVerbosityOverride, Display, TEXT("Bundle request %s finished. IsInstalled: %s, Succeeded: %s"), *Request->BundleName.ToString(), *LexToString(Param.bIsInstalled), *LexToString(Param.bHasSucceeded) )
708     Объявляет — FInstallBundleSourceUpdateContentResultInfo ResultInfo;
709     Записывает в ResultInfo.BundleName значение Request->BundleName
710     Записывает в ResultInfo.Result значение EInstallBundleResult::OK
711     Если (Param.bIsInstalled && Param.bHasSucceeded && Request->ContentPaths.Num() > 0)
713       Записывает в ResultInfo.ContentPaths значение Request->ContentPaths
714       Записывает в ResultInfo.bContentWasInstalled значение true
717     Объявляет — InstallBundleUtil::FConfigMountOptions ConfigMountOptions;
718     Вызывает InstallBundleUtil::GetMountOptionsFromConfig(FNameBuilder(Request->BundleName), ConfigMountOptions)
720     Если (ConfigMountOptions.bWithSoftReferences)
722       Обновляет ResultInfo.MountOptions.MountFlags операцией |= с FPakMountOptions::EMountFlags::WithSoftReferences
725     Вызывает Request->CompleteCallback.ExecuteIfBound(AsShared(), MoveTemp(ResultInfo))
729   Записывает в Request->bInProgress значение false
733 Перебор — for (FContentReleaseRequestRef Request : ContentReleaseRequests)
735   Если (GetNamedChunkForBundle(Request->BundleName) != Param.NamedChunk)
737     Переходит к следующей итерации — continue;
740   Вызывает LOG_SOURCE_CHUNKINSTALL_OVERRIDE(Request->LogVerbosityOverride, Display, TEXT("Bundle remove request %s finished. IsInstalled: %s, Succeeded: %s"), *Request->BundleName.ToString(), *LexToString(Param.bIsInstalled), *LexToString(Param.bHasSucceeded) )
743   Объявляет — FInstallBundleSourceReleaseContentResultInfo ResultInfo;
744   Записывает в ResultInfo.BundleName значение Request->BundleName
745   Записывает в ResultInfo.Result значение EInstallBundleReleaseResult::OK
746   Записывает в ResultInfo.bContentWasRemoved значение !Param.bIsInstalled && Param.bHasSucceeded
747   Вызывает Request->CompleteCallback.ExecuteIfBound(AsShared(), MoveTemp(ResultInfo))
750   Записывает в Request->bInProgress значение false
```

<a id="sym-231810"></a>

## FInstallBundleSourcePlatformChunkInstall::GetNamedChunkForBundle

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformChunkInstall.cpp, строка 755 · function

```
FName FInstallBundleSourcePlatformChunkInstall::GetNamedChunkForBundle(FName BundleName) const
```

AST · строки 755–764

```
757 Объявляет — const FBundleInfo* BundleInfo = BundleInfoMap.Find(BundleName);
758 Если (BundleInfo != nullptr)
760   Возвращает BundleInfo->NamedChunk
763 Возвращает NAME_None
```

<a id="sym-231811"></a>

## FInstallBundleSourcePlatformDLC::FInstallBundleSourcePlatformDLC

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformDLC.cpp, строка 22 · function

```
FInstallBundleSourcePlatformDLC::FInstallBundleSourcePlatformDLC(TSharedPtr<IPlatformDLC> InPlatformDLC)
```

AST · строки 22–28

```
23 Инициализирует — : PlatformDLC(InPlatformDLC)
25 Записывает в TickHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FInstallBundleSourcePlatformDLC::Tick))
27 Записывает в DLCNotificationDelegateHandle значение PlatformDLC->OnNotification().AddRaw(this, &FInstallBundleSourcePlatformDLC::OnDLCNotification)
```

<a id="sym-231812"></a>

## FInstallBundleSourcePlatformDLC::~FInstallBundleSourcePlatformDLC

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformDLC.cpp, строка 31 · function

```
FInstallBundleSourcePlatformDLC::~FInstallBundleSourcePlatformDLC()
```

AST · строки 31–41

```
33 Вызывает PlatformDLC->OnNotification().Remove(DLCNotificationDelegateHandle)
34 Вызывает DLCNotificationDelegateHandle.Reset()
36 Вызывает FTSTicker::RemoveTicker(TickHandle)
37 Вызывает TickHandle.Reset()
40 Вызывает InstallBundleUtil::CleanupInstallBundleAsyncIOTasks(GeneralAsyncTasks)
```

<a id="sym-231813"></a>

## FInstallBundleSourcePlatformDLC::GetSourceType

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformDLC.cpp, строка 43 · function

```
FInstallBundleSourceType FInstallBundleSourcePlatformDLC::GetSourceType() const
```

AST · строки 43–46

```
45 Возвращает FInstallBundleSourceType(TEXT("PlatformDLC"))
```

<a id="sym-231814"></a>

## FInstallBundleSourcePlatformDLC::Tick

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformDLC.cpp, строка 48 · function

```
bool FInstallBundleSourcePlatformDLC::Tick(float dt)
```

AST · строки 48–61

```
50 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FInstallBundleSourcePlatformDLC_Tick)
52 Вызывает CSV_SCOPED_TIMING_STAT(InstallBundleManager, FInstallBundleSourcePlatformDLC_Tick)
54 Вызывает InstallBundleUtil::FinishInstallBundleAsyncIOTasks(GeneralAsyncTasks)
57 Вызывает ContentReleaseRequests.RemoveAll([](const FDLCContentReleaseRequestRef& Request) { return !Request->bInProgress; })
58 Вызывает ContentRequests.RemoveAll([](const FDLCContentRequestRef& Request) { return !Request->bInProgress; })
60 Возвращает true
```

<a id="sym-231815"></a>

## FInstallBundleSourcePlatformDLC::Tick::__anonf8c9f2280102

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformDLC.cpp, строка 57 · function

```
FInstallBundleSourcePlatformDLC::Tick::__anonf8c9f2280102(const FDLCContentReleaseRequestRef& Request)
```

Лямбда AST · строки 57–57

```
57 Захват лямбды — []
57 Возвращает !Request->bInProgress
```

<a id="sym-231816"></a>

## FInstallBundleSourcePlatformDLC::Tick::__anonf8c9f2280202

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformDLC.cpp, строка 58 · function

```
FInstallBundleSourcePlatformDLC::Tick::__anonf8c9f2280202(const FDLCContentRequestRef& Request)
```

Лямбда AST · строки 58–58

```
58 Захват лямбды — []
58 Возвращает !Request->bInProgress
```

<a id="sym-231817"></a>

## FInstallBundleSourcePlatformDLC::Init

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformDLC.cpp, строка 63 · function

```
FInstallBundleSourceInitInfo FInstallBundleSourcePlatformDLC::Init(TSharedRef<InstallBundleUtil::FContentRequestStatsMap> InRequestStats,TSharedPtr<IAnalyticsProviderET> InAnalyticsProvider,TSharedPtr<InstallBundleUtil::PersistentStats::FPersistentStatContainerBase> InPersistentStatsContainer)
```

AST · строки 63–85

```
65 Вызывает CSV_SCOPED_TIMING_STAT(InstallBundleManager, FInstallBundleSourcePlatformDLC_Init)
66 Объявляет — FInstallBundleSourceInitInfo InitInfo;
70 Если (!PlatformDLC->IsAvailable())
72   Вызывает LOG_SOURCE_DLC(Display, TEXT("PlatformDLC is unavailable. Attempting to fallback to next bundle source."))
74   Записывает в InitInfo.Result значение EInstallBundleManagerInitResult::ConfigurationError
75   Записывает в InitInfo.bShouldUseFallbackSource значение true
77   Возвращает InitInfo
79 Иначе
81   Записывает в InitInfo значение FInstallBundleSourcePlatformBase::Init(InRequestStats, InAnalyticsProvider, InPersistentStatsContainer)
84 Возвращает InitInfo
```

<a id="sym-231818"></a>

## FInstallBundleSourcePlatformDLC::AsyncInit

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformDLC.cpp, строка 88 · function

```
void FInstallBundleSourcePlatformDLC::AsyncInit(FInstallBundleSourceInitDelegate Callback)
```

AST · строки 88–252

```
90 Вызывает CSV_SCOPED_TIMING_STAT(InstallBundleManager, FInstallBundleSourcePlatformDLC_AsyncInit)
93 Если (InitState == EInstallBundleManagerInitState::Failed)
95   Вызывает LOG_SOURCE_DLC(Warning, TEXT("Retrying initialization"))
96   Записывает в InitState значение EInstallBundleManagerInitState::NotInitialized
99 Операция — struct AsyncInitContext { EInstallBundleManagerInitResult InitResult = EInstallBundleManagerInitResult::OK; TSet<FName> DLCNames; TMap<FName, FBundleInfo> BundleInfoMap; TMap<FName, TArray<FString>> BundleToSubsetMap; TArray<FString> PakSearchDirs; TSharedPtr<IPlatformDLC> PlatformDLC; }
112 Объявляет — TSharedPtr<AsyncInitContext, ESPMode::ThreadSafe> Context = MakeShared<AsyncInitContext, ESPMode::ThreadSafe>();
113 Записывает в Context->PlatformDLC значение PlatformDLC
116 Объявляет — auto AsyncInit = [Context]() mutable { // make sure there's a config const FConfigFile* InstallBundleConfig = GConfig->FindConfigFile(GInstallBundleIni); if (!InstallBundleConfig) { Context->InitResult = EInstallBundleManagerInitResult::ConfigurationError; return; } // cache all DLCs Context->DLCNames.Append( Context->PlatformDLC->GetAllDLCNames() ); LOG_SOURCE_DLC(Display, TEXT("Platform DLC has %d DLCs"), Context->DLCNames.Num() ); // create bundles & chunk data TSet<FName> KnownDLCNames; TMap<FName, TArray<FString>> DLCNameFilePaths; FString RootDir = FPaths::RootDir(); bool bHasAbsoluteRootDir = !FPaths::IsRelative(RootDir); for (const TPair<FString, FConfigSection>& Pair : *InstallBundleConfig) { // make sure this is a suitable platform bundle const FString& Section = Pair.Key; if (!Section.StartsWith(InstallBundleUtil::GetInstallBundleSectionPrefix())) { continue; } // see if this bundle has platform DLC information FString PlatformDLCName; InstallBundleConfig->GetString(*Section, TEXT("PlatformDLCName"), PlatformDLCName); if (PlatformDLCName.IsEmpty()) { continue; } // minor hack: DLC files are not known until they are mounted but QueryPersistentBundleInfo needs this pre-mount... have to bake it in for now bool bContainsIoStoreOnDemandToc = false; InstallBundleConfig->GetBool(*Section, TEXT("ContainsIoStoreOnDemandToc"), bContainsIoStoreOnDemandToc); // create bundle info FName BundleName( *Section.RightChop(InstallBundleUtil::GetInstallBundleSectionPrefix().Len())); FBundleInfo& BundleInfo = Context->BundleInfoMap.Add(BundleName); BundleInfo.DLCName = FName(PlatformDLCName); BundleInfo.Priority = EInstallBundlePriority::Normal; BundleInfo.bContainsIoStoreOnDemandToc = bContainsIoStoreOnDemandToc; FString PriorityString; InstallBundleConfig->GetString(*Section, TEXT("Priority"), PriorityString); LexTryParseString(BundleInfo.Priority, *PriorityString); TArray<FString> BundleSubsets; InstallBundleConfig->GetArray(*Section, TEXT("Subsets"), BundleSubsets); if (!BundleSubsets.IsEmpty()) { Context->BundleToSubsetMap.Add(BundleName, MoveTemp(BundleSubsets)); } if (KnownDLCNames.Contains(BundleInfo.DLCName)) { continue; } KnownDLCNames.Add(BundleInfo.DLCName); LOG_SOURCE_DLC(Display, TEXT("Initialized DLC %s for bundle %s %s"), *PlatformDLCName, *BundleName.ToString(), (Context->DLCNames.Contains(BundleInfo.DLCName)) ? TEXT("") : TEXT("...not DLC!") ); } // collect pak search directories TArray<FString> PakFolders; FPakPlatformFile::GetPakFolders(FCommandLine::Get(), PakFolders); Context->PakSearchDirs.Empty(PakFolders.Num()); for (FString& PakFolder : PakFolders) { if (bHasAbsoluteRootDir && FPaths::IsRelative(PakFolder)) { Context->PakSearchDirs.Add(MoveTemp(PakFolder)); } else if (PakFolder.StartsWith(RootDir)) { verify(FPaths::MakePathRelativeTo(Context->PakSearchDirs.Add_GetRef(MoveTemp(PakFolder)), *RootDir)); } } };
203 Объявляет — auto OnAsyncInitComplete = [this, Context, OnInitCompleteCallback = MoveTemp(Callback)]() mutable { check(IsInGameThread()); FInstallBundleSourceAsyncInitInfo InitInfo; InitInfo.Result = Context->InitResult; if (InitInfo.Result == EInstallBundleManagerInitResult::OK) { // initialization succeeded - store the initialized data BundleInfoMap = MoveTemp(Context->BundleInfoMap); BundleToSubsetMap = MoveTemp(Context->BundleToSubsetMap); PakSearchDirs = MoveTemp(Context->PakSearchDirs); DLCNames = MoveTemp(Context->DLCNames); // remove regex entries for bundles not associated with a known platform DLC auto IsNotKnownDLCBundle = [this](const TPair<FString, TArray<FRegexPattern>>& Entry) { return !BundleInfoMap.Contains(FName(*Entry.Key)); }; BundleRegexList.RemoveAll(IsNotKnownDLCBundle); BundleRegexList.Shrink(); BundleSubsetRegexList.RemoveAll(IsNotKnownDLCBundle); BundleSubsetRegexList.Shrink(); for (const auto& BundleInfo : BundleInfoMap) { LOG_SOURCE_DLC(Display, TEXT("%32s -> %-32s"), *BundleInfo.Key.ToString(), *BundleInfo.Value.DLCName.ToString()); } LOG_SOURCE_DLC(Display, TEXT("Initialization completed - %d bundles, %d DLCs"), BundleInfoMap.Num(), DLCNames.Num() ); InitState = EInstallBundleManagerInitState::Succeeded; } else { LOG_SOURCE_DLC(Error, TEXT("Initialization Failed - %s"), LexToString(InitInfo.Result)); InitState = EInstallBundleManagerInitState::Failed; } LOG_SOURCE_DLC(Display, TEXT("Fire Init Analytic: %s"), LexToString(InitInfo.Result)); InstallBundleManagerAnalytics::FireEvent_InitBundleSourcePlatformDLCComplete(AnalyticsProvider.Get(), LexToString(InitInfo.Result)); OnInitCompleteCallback.Execute(AsShared(), MoveTemp(InitInfo)); };
247 Вызывает PlatformDLC->RegisterInitializationCallback([this, AsyncInit = MoveTemp(AsyncInit), OnAsyncInitComplete = MoveTemp(OnAsyncInitComplete)]() mutable { LOG_SOURCE_DLC(Display, TEXT("Platform DLC init succeeded")); InstallBundleUtil::StartInstallBundleAsyncIOTask(GeneralAsyncTasks, MoveTemp(AsyncInit), MoveTemp(OnAsyncInitComplete)); })
```

<a id="sym-231819"></a>

## FInstallBundleSourcePlatformDLC::AsyncInit::__anonf8c9f2280302

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformDLC.cpp, строка 117 · function

```
FInstallBundleSourcePlatformDLC::AsyncInit::__anonf8c9f2280302()
```

Лямбда AST · строки 117–201

```
116 Захват лямбды — [Context]
119 Объявляет — const FConfigFile* InstallBundleConfig = GConfig->FindConfigFile(GInstallBundleIni);
120 Если (!InstallBundleConfig)
122   Записывает в Context->InitResult значение EInstallBundleManagerInitResult::ConfigurationError
123   Завершает вызов без значения
127 Вызывает Context->DLCNames.Append( Context->PlatformDLC->GetAllDLCNames() )
128 Вызывает LOG_SOURCE_DLC(Display, TEXT("Platform DLC has %d DLCs"), Context->DLCNames.Num() )
131 Объявляет — TSet<FName> KnownDLCNames;
132 Объявляет — TMap<FName, TArray<FString>> DLCNameFilePaths;
133 Объявляет — FString RootDir = FPaths::RootDir();
134 Объявляет — bool bHasAbsoluteRootDir = !FPaths::IsRelative(RootDir);
136 Перебор — for (const TPair<FString, FConfigSection>& Pair : *InstallBundleConfig)
139   Объявляет — const FString& Section = Pair.Key;
140   Если (!Section.StartsWith(InstallBundleUtil::GetInstallBundleSectionPrefix()))
142     Переходит к следующей итерации — continue;
146   Объявляет — FString PlatformDLCName;
147   Вызывает InstallBundleConfig->GetString(*Section, TEXT("PlatformDLCName"), PlatformDLCName)
148   Если (PlatformDLCName.IsEmpty())
150     Переходит к следующей итерации — continue;
154   Объявляет — bool bContainsIoStoreOnDemandToc = false;
155   Вызывает InstallBundleConfig->GetBool(*Section, TEXT("ContainsIoStoreOnDemandToc"), bContainsIoStoreOnDemandToc)
158   Объявляет — FName BundleName( *Section.RightChop(InstallBundleUtil::GetInstallBundleSectionPrefix().Len()));
159   Объявляет — FBundleInfo& BundleInfo = Context->BundleInfoMap.Add(BundleName);
160   Записывает в BundleInfo.DLCName значение FName(PlatformDLCName)
161   Записывает в BundleInfo.Priority значение EInstallBundlePriority::Normal
162   Записывает в BundleInfo.bContainsIoStoreOnDemandToc значение bContainsIoStoreOnDemandToc
164   Объявляет — FString PriorityString;
165   Вызывает InstallBundleConfig->GetString(*Section, TEXT("Priority"), PriorityString)
166   Вызывает LexTryParseString(BundleInfo.Priority, *PriorityString)
168   Объявляет — TArray<FString> BundleSubsets;
169   Вызывает InstallBundleConfig->GetArray(*Section, TEXT("Subsets"), BundleSubsets)
170   Если (!BundleSubsets.IsEmpty())
172     Вызывает Context->BundleToSubsetMap.Add(BundleName, MoveTemp(BundleSubsets))
175   Если (KnownDLCNames.Contains(BundleInfo.DLCName))
177     Переходит к следующей итерации — continue;
179   Вызывает KnownDLCNames.Add(BundleInfo.DLCName)
181   Вызывает LOG_SOURCE_DLC(Display, TEXT("Initialized DLC %s for bundle %s %s"), *PlatformDLCName, *BundleName.ToString(), (Context->DLCNames.Contains(BundleInfo.DLCName)) ? TEXT("") : TEXT("...not DLC!") )
185 Объявляет — TArray<FString> PakFolders;
186 Вызывает FPakPlatformFile::GetPakFolders(FCommandLine::Get(), PakFolders)
188 Вызывает Context->PakSearchDirs.Empty(PakFolders.Num())
189 Перебор — for (FString& PakFolder : PakFolders)
191   Если (bHasAbsoluteRootDir && FPaths::IsRelative(PakFolder))
193     Вызывает Context->PakSearchDirs.Add(MoveTemp(PakFolder))
195   Иначе
195     Если (PakFolder.StartsWith(RootDir))
197       Вызывает verify(FPaths::MakePathRelativeTo(Context->PakSearchDirs.Add_GetRef(MoveTemp(PakFolder)), *RootDir))
```

<a id="sym-231820"></a>

## FInstallBundleSourcePlatformDLC::AsyncInit::__anonf8c9f2280402

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformDLC.cpp, строка 204 · function

```
FInstallBundleSourcePlatformDLC::AsyncInit::__anonf8c9f2280402()
```

Лямбда AST · строки 204–245

```
203 Захват лямбды — [this, Context, OnInitCompleteCallback = MoveTemp(Callback)]
205 Вызывает check(IsInGameThread())
207 Объявляет — FInstallBundleSourceAsyncInitInfo InitInfo;
208 Записывает в InitInfo.Result значение Context->InitResult
210 Если (InitInfo.Result == EInstallBundleManagerInitResult::OK)
213   Записывает в BundleInfoMap значение MoveTemp(Context->BundleInfoMap)
214   Записывает в BundleToSubsetMap значение MoveTemp(Context->BundleToSubsetMap)
215   Записывает в PakSearchDirs значение MoveTemp(Context->PakSearchDirs)
216   Записывает в DLCNames значение MoveTemp(Context->DLCNames)
219   Объявляет — auto IsNotKnownDLCBundle = [this](const TPair<FString, TArray<FRegexPattern>>& Entry) { return !BundleInfoMap.Contains(FName(*Entry.Key)); };
223   Вызывает BundleRegexList.RemoveAll(IsNotKnownDLCBundle)
224   Вызывает BundleRegexList.Shrink()
225   Вызывает BundleSubsetRegexList.RemoveAll(IsNotKnownDLCBundle)
226   Вызывает BundleSubsetRegexList.Shrink()
228   Перебор — for (const auto& BundleInfo : BundleInfoMap)
230     Вызывает LOG_SOURCE_DLC(Display, TEXT("%32s -> %-32s"), *BundleInfo.Key.ToString(), *BundleInfo.Value.DLCName.ToString())
232   Вызывает LOG_SOURCE_DLC(Display, TEXT("Initialization completed - %d bundles, %d DLCs"), BundleInfoMap.Num(), DLCNames.Num() )
233   Записывает в InitState значение EInstallBundleManagerInitState::Succeeded
235 Иначе
237   Вызывает LOG_SOURCE_DLC(Error, TEXT("Initialization Failed - %s"), LexToString(InitInfo.Result))
238   Записывает в InitState значение EInstallBundleManagerInitState::Failed
241 Вызывает LOG_SOURCE_DLC(Display, TEXT("Fire Init Analytic: %s"), LexToString(InitInfo.Result))
242 Вызывает InstallBundleManagerAnalytics::FireEvent_InitBundleSourcePlatformDLCComplete(AnalyticsProvider.Get(), LexToString(InitInfo.Result))
244 Вызывает OnInitCompleteCallback.Execute(AsShared(), MoveTemp(InitInfo))
```

<a id="sym-231821"></a>

## FInstallBundleSourcePlatformDLC::AsyncInit::__anonf8c9f2280402::__anonf8c9f2280502

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformDLC.cpp, строка 220 · function

```
FInstallBundleSourcePlatformDLC::AsyncInit::__anonf8c9f2280402::__anonf8c9f2280502(const TPair<FString, TArray<FRegexPattern>>& Entry)
```

Лямбда AST · строки 220–222

```
219 Захват лямбды — [this]
221 Возвращает !BundleInfoMap.Contains(FName(*Entry.Key))
```

<a id="sym-231822"></a>

## FInstallBundleSourcePlatformDLC::AsyncInit::__anonf8c9f2280602

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformDLC.cpp, строка 248 · function

```
FInstallBundleSourcePlatformDLC::AsyncInit::__anonf8c9f2280602()
```

Лямбда AST · строки 248–251

```
247 Захват лямбды — [this, AsyncInit = MoveTemp(AsyncInit), OnAsyncInitComplete = MoveTemp(OnAsyncInitComplete)]
249 Вызывает LOG_SOURCE_DLC(Display, TEXT("Platform DLC init succeeded"))
250 Вызывает InstallBundleUtil::StartInstallBundleAsyncIOTask(GeneralAsyncTasks, MoveTemp(AsyncInit), MoveTemp(OnAsyncInitComplete))
```

<a id="sym-231823"></a>

## FInstallBundleSourcePlatformDLC::QueryPersistentBundleInfo

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformDLC.cpp, строка 255 · function

```
bool FInstallBundleSourcePlatformDLC::QueryPersistentBundleInfo(FInstallBundleSourcePersistentBundleInfo & SourceBundleInfo) const
```

AST · строки 255–286

```
258 Объявляет — const FBundleInfo* BundleInfo = BundleInfoMap.Find(SourceBundleInfo.BundleName);
259 Если (BundleInfo == nullptr)
261   Возвращает false
264 Записывает в SourceBundleInfo.bContainsIoStoreOnDemandToc значение BundleInfo->bContainsIoStoreOnDemandToc
267 Если (SourceBundleInfo.bIsStartup)
269   Записывает в SourceBundleInfo.BundleContentState значение EInstallBundleInstallState::UpToDate
270   Возвращает true
274 Объявляет — uint64 CurrentDownloadSize = 0;
275 Объявляет — uint64 TotalDownloadSize = 0;
276 Если (PlatformDLC->GetDownloadSize(BundleInfo->DLCName, CurrentDownloadSize, TotalDownloadSize))
278   Записывает в SourceBundleInfo.CurrentInstallSize значение CurrentDownloadSize
279   Записывает в SourceBundleInfo.FullInstallSize значение TotalDownloadSize
282 Объявляет — const bool bIsMounted = PlatformDLC->GetState(BundleInfo->DLCName) == IPlatformDLC::EState::Mounted;
283 Записывает в SourceBundleInfo.BundleContentState значение bIsMounted ? EInstallBundleInstallState::UpToDate : EInstallBundleInstallState::NotInstalled
285 Возвращает true
```

<a id="sym-231824"></a>

## FInstallBundleSourcePlatformDLC::GetContentState

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformDLC.cpp, строка 289 · function

```
void FInstallBundleSourcePlatformDLC::GetContentState(TArrayView<const FName> BundleNames,EInstallBundleGetContentStateFlags Flags,FInstallBundleGetContentStateDelegate Callback)
```

AST · строки 289–348

```
291 Вызывает CSV_SCOPED_TIMING_STAT(InstallBundleManager, FInstallBundleSourcePlatformDLC_GetContentState)
293 Объявляет — FInstallBundleCombinedContentState State;
294 Вызывает State.CurrentVersion.Add(GetSourceType(), InstallBundleUtil::GetAppVersion())
297 Объявляет — TMap<FName,uint64> BundleToRemaingDownloadSize;
298 Перебор — for (const FName& BundleName : BundleNames)
300   Объявляет — const FBundleInfo* BundleInfo = BundleInfoMap.Find(BundleName);
301   Если (BundleInfo != nullptr)
303     Объявляет — FInstallBundleContentState& IndividualBundleState = State.IndividualBundleStates.Add(BundleName);
304     Объявляет — const bool bIsMounted = PlatformDLC->GetState(BundleInfo->DLCName) == IPlatformDLC::EState::Mounted;
305     Если (bIsMounted)
307       Записывает в IndividualBundleState.State значение EInstallBundleInstallState::UpToDate
308       Вызывает IndividualBundleState.Version.Add(GetSourceType(), InstallBundleUtil::GetAppVersion())
310     Иначе
314       Записывает в IndividualBundleState.State значение EInstallBundleInstallState::NotInstalled
315       Вызывает IndividualBundleState.Version.Add(GetSourceType(), TEXT(""))
318     Объявляет — uint64 RemainingDownloadSize = 0;
319     Объявляет — uint64 CurrentDownloadSize = 0;
320     Объявляет — uint64 TotalDownloadSize = 0;
321     Если (PlatformDLC->GetDownloadSize(BundleInfo->DLCName, CurrentDownloadSize, TotalDownloadSize))
323       Вызывает check( CurrentDownloadSize <= TotalDownloadSize)
324       Записывает в RemainingDownloadSize значение (TotalDownloadSize - CurrentDownloadSize)
326       Обновляет State.ContentSize.DownloadSize операцией += с RemainingDownloadSize
327       Обновляет State.ContentSize.CurrentSizeOnDiskOtherDirs операцией += с CurrentDownloadSize
328       Обновляет State.ContentSize.SpaceRequiredForInstallOtherDirs операцией += с RemainingDownloadSize
330     Вызывает BundleToRemaingDownloadSize.Add(BundleName, RemainingDownloadSize)
335 Перебор — for (TTuple<FName,FInstallBundleContentState>& BundleStatePair : State.IndividualBundleStates)
337   Если (State.ContentSize.DownloadSize == 0)
339     Записывает в BundleStatePair.Value.Weight значение 1.0f / BundleNames.Num()
340     Переходит к следующей итерации — continue;
343   Объявляет — double Weight = (double)BundleToRemaingDownloadSize[BundleStatePair.Key] / (double)State.ContentSize.DownloadSize;
344   Записывает в BundleStatePair.Value.Weight значение FMath::Max(Weight, InstallBundleUtil::MinimumBundleWeight)
347 Вызывает Callback.ExecuteIfBound(MoveTemp(State))
```

<a id="sym-231825"></a>

## FInstallBundleSourcePlatformDLC::GetBundleSkipReason

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformDLC.cpp, строка 351 · function

```
EInstallBundleSourceBundleSkipReason FInstallBundleSourcePlatformDLC::GetBundleSkipReason(FName BundleName) const
```

AST · строки 351–354

```
353 Возвращает EInstallBundleSourceBundleSkipReason::None
```

<a id="sym-231826"></a>

## FInstallBundleSourcePlatformDLC::RequestUpdateContent

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformDLC.cpp, строка 357 · function

```
void FInstallBundleSourcePlatformDLC::RequestUpdateContent(FRequestUpdateContentBundleContext Context)
```

AST · строки 357–437

```
359 Вызывает LOG_SOURCE_DLC_OVERRIDE(Context.LogVerbosityOverride, Display, TEXT("Requesting Bundle %s"), *Context.BundleName.ToString())
362 Объявляет — bool bFailed = false;
363 Объявляет — const FBundleInfo* BundleInfo = BundleInfoMap.Find(Context.BundleName);
364 Если (BundleInfo == nullptr)
366   Вызывает LOG_SOURCE_DLC_OVERRIDE(Context.LogVerbosityOverride, Display, TEXT("Bundle %s is unknown"), *Context.BundleName.ToString())
367   Записывает в bFailed значение true
369 Иначе
369   Если (!DLCNames.Contains(BundleInfo->DLCName))
371     Вызывает LOG_SOURCE_DLC_OVERRIDE(Context.LogVerbosityOverride, Display, TEXT("Bundle %s is not a known DLC"), *Context.BundleName.ToString())
372     Записывает в bFailed значение true
374   Иначе
374     Если (ContentRequests.ContainsByPredicate([BundleName = Context.BundleName](const FDLCContentRequestRef& ContentRequest) { return ContentRequest->BundleName == BundleName; }))
376       Вызывает LOG_SOURCE_DLC_OVERRIDE(Context.LogVerbosityOverride, Error, TEXT("Bundle %s install already in progress (DLC: %s)"), *Context.BundleName.ToString(), *BundleInfo->DLCName.ToString())
377       Записывает в bFailed значение true
379     Иначе
379       Если (IPlatformDLC::EState State = PlatformDLC->GetState(BundleInfo->DLCName); State == IPlatformDLC::EState::Mounted)
381         Вызывает LOG_SOURCE_DLC_OVERRIDE(Context.LogVerbosityOverride, Display, TEXT("Bundle request %s finished. (DLC %s already installed)"), *Context.BundleName.ToString(), *BundleInfo->DLCName.ToString() )
384         Объявляет — FInstallBundleSourceUpdateContentResultInfo ResultInfo;
385         Записывает в ResultInfo.BundleName значение Context.BundleName
386         Записывает в ResultInfo.Result значение EInstallBundleResult::OK
387         Записывает в ResultInfo.ContentPaths значение GetContentPathsForDLC(BundleInfo->DLCName, Context.BundleName)
388         Записывает в ResultInfo.bContentWasInstalled значение (ResultInfo.ContentPaths.Num() > 0)
390         Объявляет — InstallBundleUtil::FConfigMountOptions ConfigMountOptions;
391         Вызывает InstallBundleUtil::GetMountOptionsFromConfig(FNameBuilder(Context.BundleName), ConfigMountOptions)
393         Если (ConfigMountOptions.bWithSoftReferences)
395           Обновляет ResultInfo.MountOptions.MountFlags операцией |= с FPakMountOptions::EMountFlags::WithSoftReferences
398         Вызывает Context.CompleteCallback.ExecuteIfBound(AsShared(), MoveTemp(ResultInfo))
400       Иначе
400         Если (State == IPlatformDLC::EState::Downloading || State == IPlatformDLC::EState::Mounting)
402           Объявляет — FDLCContentRequestRef& NewRequest = ContentRequests.Emplace_GetRef(MakeShared<FDLCContentRequest, ESPMode::ThreadSafe>());
403           Записывает в NewRequest->BundleName значение Context.BundleName
404           Записывает в NewRequest->LogVerbosityOverride значение Context.LogVerbosityOverride
405           Записывает в NewRequest->CompleteCallback значение MoveTemp(Context.CompleteCallback)
407         Иначе
409           Объявляет — FPlatformUserId StoreUserId = GetDLCStoreUserId();
410           Если (StoreUserId != PLATFORMUSERID_NONE)
412             Вызывает PlatformDLC->SetStoreUser(StoreUserId)
414           Объявляет — bool bIsInstalling = PlatformDLC->Download(BundleInfo->DLCName);
415           Если (bIsInstalling)
417             Объявляет — FDLCContentRequestRef& NewRequest = ContentRequests.Emplace_GetRef(MakeShared<FDLCContentRequest, ESPMode::ThreadSafe>());
418             Записывает в NewRequest->BundleName значение Context.BundleName
419             Записывает в NewRequest->LogVerbosityOverride значение Context.LogVerbosityOverride
420             Записывает в NewRequest->CompleteCallback значение MoveTemp(Context.CompleteCallback)
422           Иначе
424             Вызывает LOG_SOURCE_DLC_OVERRIDE(Context.LogVerbosityOverride, Display, TEXT("Bundle %s failed to start"), *Context.BundleName.ToString())
425             Записывает в bFailed значение true
429 Если (bFailed)
432   Объявляет — FInstallBundleSourceUpdateContentResultInfo ResultInfo;
433   Записывает в ResultInfo.BundleName значение Context.BundleName
434   Записывает в ResultInfo.Result значение EInstallBundleResult::OK
435   Вызывает Context.CompleteCallback.ExecuteIfBound(AsShared(), MoveTemp(ResultInfo))
```

<a id="sym-231827"></a>

## FInstallBundleSourcePlatformDLC::RequestUpdateContent::__anonf8c9f2280702

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformDLC.cpp, строка 374 · function

```
FInstallBundleSourcePlatformDLC::RequestUpdateContent::__anonf8c9f2280702(const FDLCContentRequestRef& ContentRequest)
```

Лямбда AST · строки 374–374

```
374 Захват лямбды — [BundleName = Context.BundleName]
374 Возвращает ContentRequest->BundleName == BundleName
```

<a id="sym-231828"></a>

## FInstallBundleSourcePlatformDLC::RequestReleaseContent

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformDLC.cpp, строка 440 · function

```
void FInstallBundleSourcePlatformDLC::RequestReleaseContent(FRequestReleaseContentBundleContext Context)
```

AST · строки 440–529

```
442 Вызывает LOG_SOURCE_DLC_OVERRIDE(Context.LogVerbosityOverride, Display, TEXT("Requesting Release Bundle %s"), *Context.BundleName.ToString())
444 Объявляет — bool bUninstallRequested = EnumHasAnyFlags(Context.Flags, EInstallBundleReleaseRequestFlags::RemoveFilesIfPossible);
447 Объявляет — bool bFailed = false;
448 Объявляет — const FBundleInfo* BundleInfo = BundleInfoMap.Find(Context.BundleName);
449 Если (BundleInfo == nullptr)
451   Вызывает LOG_SOURCE_DLC_OVERRIDE(Context.LogVerbosityOverride, Display, TEXT("Bundle %s is unknown"), *Context.BundleName.ToString())
452   Записывает в bFailed значение true
454 Иначе
454   Если (!DLCNames.Contains(BundleInfo->DLCName))
456     Вызывает LOG_SOURCE_DLC_OVERRIDE(Context.LogVerbosityOverride, Display, TEXT("Bundle %s is not DLC"), *Context.BundleName.ToString())
457     Записывает в bFailed значение true
459   Иначе
459     Если ( ContentReleaseRequests.ContainsByPredicate( [BundleName = Context.BundleName](const FDLCContentReleaseRequestRef& ContentReleaseRequest) { return ContentReleaseRequest->BundleName == BundleName; } ))
461       Вызывает LOG_SOURCE_DLC_OVERRIDE(Context.LogVerbosityOverride, Error, TEXT("Bundle %s removal already in progress (DLC: %s)"), *Context.BundleName.ToString(), *BundleInfo->DLCName.ToString())
462       Записывает в bFailed значение true
464     Иначе
464       Если ( !bUninstallRequested && PlatformDLC->GetState(BundleInfo->DLCName) != IPlatformDLC::EState::Mounted)
466         Вызывает LOG_SOURCE_DLC_OVERRIDE(Context.LogVerbosityOverride, Error, TEXT("Bundle %s is already released (DLC: %s is not mounted)"), *Context.BundleName.ToString(), *BundleInfo->DLCName.ToString())
467         Записывает в bFailed значение true
469       Иначе
469         Если (bUninstallRequested && PlatformDLC->GetState(BundleInfo->DLCName) == IPlatformDLC::EState::NotInstalled)
471           Вызывает LOG_SOURCE_DLC_OVERRIDE(Context.LogVerbosityOverride, Error, TEXT("Bundle %s is already released (DLC: %s is not installed)"), *Context.BundleName.ToString(), *BundleInfo->DLCName.ToString())
473           Объявляет — FInstallBundleSourceReleaseContentResultInfo ResultInfo;
474           Записывает в ResultInfo.BundleName значение Context.BundleName
475           Записывает в ResultInfo.Result значение EInstallBundleReleaseResult::OK
476           Записывает в ResultInfo.bContentWasRemoved значение true
477           Вызывает Context.CompleteCallback.ExecuteIfBound(AsShared(), MoveTemp(ResultInfo))
479         Иначе
479           Если (IPlatformDLC::EState State = PlatformDLC->GetState(BundleInfo->DLCName); State == IPlatformDLC::EState::Mounted)
481             Объявляет — bool bIsUnmounting = PlatformDLC->Unmount(BundleInfo->DLCName);
482             Если (bIsUnmounting)
484               Объявляет — FDLCContentReleaseRequestRef& NewRequest = ContentReleaseRequests.Emplace_GetRef(MakeShared<FDLCContentReleaseRequest, ESPMode::ThreadSafe>());
485               Записывает в NewRequest->BundleName значение Context.BundleName
486               Записывает в NewRequest->LogVerbosityOverride значение Context.LogVerbosityOverride
487               Записывает в NewRequest->CompleteCallback значение MoveTemp(Context.CompleteCallback)
488               Записывает в NewRequest->bUninstallRequested значение bUninstallRequested
490             Иначе
492               Записывает в bFailed значение true
493               Вызывает LOG_SOURCE_DLC_OVERRIDE(Context.LogVerbosityOverride, Display, TEXT("Bundle remove %s failed (cannot unmount DLC %s)"), *Context.BundleName.ToString(), *BundleInfo->DLCName.ToString())
496           Иначе
496             Если (State == IPlatformDLC::EState::Unmounting)
498               Объявляет — FDLCContentReleaseRequestRef& NewRequest = ContentReleaseRequests.Emplace_GetRef(MakeShared<FDLCContentReleaseRequest, ESPMode::ThreadSafe>());
499               Записывает в NewRequest->BundleName значение Context.BundleName
500               Записывает в NewRequest->LogVerbosityOverride значение Context.LogVerbosityOverride
501               Записывает в NewRequest->CompleteCallback значение MoveTemp(Context.CompleteCallback)
502               Записывает в NewRequest->bUninstallRequested значение bUninstallRequested
504             Иначе
504               Если (bUninstallRequested)
506                 Объявляет — bool bIsUninstalling = State == IPlatformDLC::EState::Uninstalling || PlatformDLC->Uninstall(BundleInfo->DLCName);
507                 Если (bIsUninstalling)
509                   Объявляет — FDLCContentReleaseRequestRef& NewRequest = ContentReleaseRequests.Emplace_GetRef(MakeShared<FDLCContentReleaseRequest, ESPMode::ThreadSafe>());
510                   Записывает в NewRequest->BundleName значение Context.BundleName
511                   Записывает в NewRequest->LogVerbosityOverride значение Context.LogVerbosityOverride
512                   Записывает в NewRequest->CompleteCallback значение MoveTemp(Context.CompleteCallback)
514                 Иначе
516                   Записывает в bFailed значение true
517                   Вызывает LOG_SOURCE_DLC_OVERRIDE(Context.LogVerbosityOverride, Display, TEXT("Bundle remove %s failed (cannot uninstall DLC %s)"), *Context.BundleName.ToString(), *BundleInfo->DLCName.ToString())
521 Если (bFailed)
524   Объявляет — FInstallBundleSourceReleaseContentResultInfo ResultInfo;
525   Записывает в ResultInfo.BundleName значение Context.BundleName
526   Записывает в ResultInfo.Result значение EInstallBundleReleaseResult::OK
527   Вызывает Context.CompleteCallback.ExecuteIfBound(AsShared(), MoveTemp(ResultInfo))
```

<a id="sym-231829"></a>

## FInstallBundleSourcePlatformDLC::RequestReleaseContent::__anonf8c9f2280802

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformDLC.cpp, строка 459 · function

```
FInstallBundleSourcePlatformDLC::RequestReleaseContent::__anonf8c9f2280802(const FDLCContentReleaseRequestRef& ContentReleaseRequest)
```

Лямбда AST · строки 459–459

```
459 Захват лямбды — [BundleName = Context.BundleName]
459 Возвращает ContentReleaseRequest->BundleName == BundleName
```

<a id="sym-231830"></a>

## FInstallBundleSourcePlatformDLC::CancelBundles

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformDLC.cpp, строка 532 · function

```
void FInstallBundleSourcePlatformDLC::CancelBundles(TArrayView<const FName> BundleNames)
```

AST · строки 532–545

```
534 Вызывает CSV_SCOPED_TIMING_STAT(InstallBundleManager, FInstallBundleSourcePlatformDLC_CancelBundles)
536 Перебор — for ( FName BundleName : BundleNames)
538   Объявляет — FDLCContentRequestRef* ContentRequestPtr = ContentRequests.FindByPredicate( [BundleName](const FDLCContentRequestRef& ContentRequest) { return ContentRequest->BundleName == BundleName; } );
539   Если (ContentRequestPtr != nullptr)
541     Объявляет — FDLCContentRequestRef ContentRequest = (*ContentRequestPtr);
542     Записывает в ContentRequest->bCancelled значение true
```

<a id="sym-231831"></a>

## FInstallBundleSourcePlatformDLC::CancelBundles::__anonf8c9f2280902

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformDLC.cpp, строка 538 · function

```
FInstallBundleSourcePlatformDLC::CancelBundles::__anonf8c9f2280902(const FDLCContentRequestRef& ContentRequest)
```

Лямбда AST · строки 538–538

```
538 Захват лямбды — [BundleName]
538 Возвращает ContentRequest->BundleName == BundleName
```

<a id="sym-231832"></a>

## FInstallBundleSourcePlatformDLC::GetBundleProgress

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformDLC.cpp, строка 548 · function

```
TOptional<FInstallBundleSourceProgress> FInstallBundleSourcePlatformDLC::GetBundleProgress(FName BundleName) const
```

AST · строки 548–566

```
550 Объявляет — TOptional<FInstallBundleSourceProgress> Status;
552 Объявляет — const FBundleInfo* BundleInfo = BundleInfoMap.Find(BundleName);
553 Если (BundleInfo != nullptr)
555   Объявляет — uint64 CurrentDownloadSize = 0;
556   Объявляет — uint64 TotalDownloadSize = 0;
557   Если (PlatformDLC->GetDownloadSize(BundleInfo->DLCName, CurrentDownloadSize, TotalDownloadSize) && TotalDownloadSize > 0)
559     Вызывает Status.Emplace()
560     Записывает в Status->BundleName значение BundleName
561     Записывает в Status->Install_Percent значение (float)FMath::GetRangePct(0.0, (double)TotalDownloadSize, (double)CurrentDownloadSize)
565 Возвращает Status
```

<a id="sym-231833"></a>

## FInstallBundleSourcePlatformDLC::OnDLCNotification

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformDLC.cpp, строка 568 · function

```
void FInstallBundleSourcePlatformDLC::OnDLCNotification(FName DLCName,IPlatformDLC::ENotification Notification,bool bSuccess)
```

AST · строки 568–702

```
571 Если (Notification == IPlatformDLC::ENotification::Downloaded || Notification == IPlatformDLC::ENotification::Mounted)
573   Перебор — for ( FDLCContentRequestRef Request : ContentRequests)
575     Если (!Request->bInProgress)
577       Переходит к следующей итерации — continue;
580     Если (GetDLCNameForBundle(Request->BundleName) != DLCName)
582       Переходит к следующей итерации — continue;
585     Если (Request->bCancelled)
587       Вызывает LOG_SOURCE_DLC_OVERRIDE(Request->LogVerbosityOverride, Display, TEXT("Bundle %s cancelled"), *Request->BundleName.ToString())
589       Объявляет — FInstallBundleSourceUpdateContentResultInfo ResultInfo;
590       Записывает в ResultInfo.BundleName значение Request->BundleName
591       Записывает в ResultInfo.Result значение EInstallBundleResult::UserCancelledError
593       Вызывает Request->CompleteCallback.ExecuteIfBound(AsShared(), MoveTemp(ResultInfo))
594       Записывает в Request->bInProgress значение false
596     Иначе
598       Если (bSuccess && Notification == IPlatformDLC::ENotification::Downloaded)
600         Обновляет bSuccess операцией &= с PlatformDLC->Mount(DLCName)
602       Иначе
602         Если (bSuccess && Notification == IPlatformDLC::ENotification::Mounted)
604           Вызывает LOG_SOURCE_DLC_OVERRIDE(Request->LogVerbosityOverride, Display, TEXT("Bundle request %s succeeded"), *Request->BundleName.ToString() )
607           Объявляет — FInstallBundleSourceUpdateContentResultInfo ResultInfo;
608           Записывает в ResultInfo.BundleName значение Request->BundleName
609           Записывает в ResultInfo.Result значение EInstallBundleResult::OK
610           Записывает в ResultInfo.ContentPaths значение GetContentPathsForDLC(DLCName, Request->BundleName)
611           Записывает в ResultInfo.bContentWasInstalled значение (ResultInfo.ContentPaths.Num() > 0)
613           Объявляет — InstallBundleUtil::FConfigMountOptions ConfigMountOptions;
614           Вызывает InstallBundleUtil::GetMountOptionsFromConfig(FNameBuilder(Request->BundleName), ConfigMountOptions)
616           Если (ConfigMountOptions.bWithSoftReferences)
618             Обновляет ResultInfo.MountOptions.MountFlags операцией |= с FPakMountOptions::EMountFlags::WithSoftReferences
621           Вызывает Request->CompleteCallback.ExecuteIfBound(AsShared(), MoveTemp(ResultInfo))
622           Записывает в Request->bInProgress значение false
625       Если (!bSuccess)
627         Вызывает LOG_SOURCE_DLC_OVERRIDE(Request->LogVerbosityOverride, Display, TEXT("Bundle request %s failed"), *Request->BundleName.ToString() )
630         Объявляет — FInstallBundleSourceUpdateContentResultInfo ResultInfo;
631         Записывает в ResultInfo.BundleName значение Request->BundleName
632         Записывает в ResultInfo.Result значение EInstallBundleResult::InstallError
634         Вызывает Request->CompleteCallback.ExecuteIfBound(AsShared(), MoveTemp(ResultInfo))
635         Записывает в Request->bInProgress значение false
642 Если (Notification == IPlatformDLC::ENotification::Uninstalled || Notification == IPlatformDLC::ENotification::Unmounted)
644   Перебор — for (FDLCContentReleaseRequestRef Request : ContentReleaseRequests)
646     Если (!Request->bInProgress)
648       Переходит к следующей итерации — continue;
651     Если (GetDLCNameForBundle(Request->BundleName) != DLCName)
653       Переходит к следующей итерации — continue;
656     Если (bSuccess && Notification == IPlatformDLC::ENotification::Unmounted && Request->bUninstallRequested)
658       Обновляет bSuccess операцией &= с PlatformDLC->Uninstall(DLCName)
660     Иначе
660       Если (bSuccess && Notification == IPlatformDLC::ENotification::Unmounted)
662         Вызывает LOG_SOURCE_DLC_OVERRIDE(Request->LogVerbosityOverride, Display, TEXT("Bundle unmount request %s finished"), *Request->BundleName.ToString() )
665         Объявляет — FInstallBundleSourceReleaseContentResultInfo ResultInfo;
666         Записывает в ResultInfo.BundleName значение Request->BundleName
667         Записывает в ResultInfo.Result значение EInstallBundleReleaseResult::OK
668         Записывает в ResultInfo.bContentWasRemoved значение false
670         Вызывает Request->CompleteCallback.ExecuteIfBound(AsShared(), MoveTemp(ResultInfo))
671         Записывает в Request->bInProgress значение false
673       Иначе
673         Если (bSuccess && Notification == IPlatformDLC::ENotification::Uninstalled)
675           Вызывает LOG_SOURCE_DLC_OVERRIDE(Request->LogVerbosityOverride, Display, TEXT("Bundle uninstall request %s finished"), *Request->BundleName.ToString())
678           Объявляет — FInstallBundleSourceReleaseContentResultInfo ResultInfo;
679           Записывает в ResultInfo.BundleName значение Request->BundleName
680           Записывает в ResultInfo.Result значение EInstallBundleReleaseResult::OK
681           Записывает в ResultInfo.bContentWasRemoved значение true
683           Вызывает Request->CompleteCallback.ExecuteIfBound(AsShared(), MoveTemp(ResultInfo))
684           Записывает в Request->bInProgress значение false
687     Если (!bSuccess)
689       Вызывает LOG_SOURCE_DLC_OVERRIDE(Request->LogVerbosityOverride, Display, TEXT("Bundle remove request %s failed"), *Request->BundleName.ToString())
692       Объявляет — FInstallBundleSourceReleaseContentResultInfo ResultInfo;
693       Записывает в ResultInfo.BundleName значение Request->BundleName
694       Записывает в ResultInfo.Result значение EInstallBundleReleaseResult::OK
695       Записывает в ResultInfo.bContentWasRemoved значение (PlatformDLC->GetState(DLCName) != IPlatformDLC::EState::NotInstalled)
697       Вызывает Request->CompleteCallback.ExecuteIfBound(AsShared(), MoveTemp(ResultInfo))
698       Записывает в Request->bInProgress значение false
```

<a id="sym-231834"></a>

## FInstallBundleSourcePlatformDLC::GetContentPathsForDLC

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformDLC.cpp, строка 705 · function

```
TArray<FString> FInstallBundleSourcePlatformDLC::GetContentPathsForDLC(FName DLCName,FName BundleName)
```

AST · строки 705–785

```
707 Объявляет — FBundleInfo* BundleInfo = BundleInfoMap.Find(BundleName);
708 Если (BundleInfo != nullptr)
711   Если (BundleInfo->bHasSetFilePaths)
713     Возвращает BundleInfo->FilePaths
717   Если (PlatformDLC->GetState(DLCName) == IPlatformDLC::EState::Mounted)
719     Объявляет — FString DLCRoot = PlatformDLC->GetRootDirectory(DLCName);
720     Если (!DLCRoot.IsEmpty())
722       Объявляет — TSharedPtr<IInstallBundleManager> BundleManager = IInstallBundleManager::GetPlatformInstallBundleManager();
723       Объявляет — TArray<FString>* BundleSubsets = BundleToSubsetMap.Find(BundleName);
724       Объявляет — const int32 iSubset = (!BundleSubsets) ? INDEX_NONE : BundleManager->SelectBundleSubset(BundleName.ToString(), *BundleSubsets);
727       Объявляет — FString NormalizedDLCRoot = DLCRoot;
728       Вызывает FPaths::NormalizeDirectoryName(NormalizedDLCRoot)
731       Если (!NormalizedDLCRoot.EndsWith(TEXT("/")))
733         Обновляет NormalizedDLCRoot операцией += с TEXT('/')
737       Объявляет — TArray<FString> DLCFiles;
738       Перебор — for (const FString& PakSearchDir : PakSearchDirs)
740         Объявляет — FString AbsSearchDir = FPaths::Combine(DLCRoot, PakSearchDir);
741         Вызывает IPlatformFile::GetPlatformPhysical().FindFilesRecursively(DLCFiles, *AbsSearchDir, TEXT(".pak"))
742         Вызывает IPlatformFile::GetPlatformPhysical().FindFilesRecursively(DLCFiles, *AbsSearchDir, TEXT(".uondemandtoc"))
746       Перебор — for (FString& DLCFile : DLCFiles)
748         Объявляет — FString RelativeDLCPath = DLCFile;
749         Вызывает FPaths::MakePathRelativeTo(RelativeDLCPath, *NormalizedDLCRoot)
751         Объявляет — FString MatchedBundleName;
752         Если (InstallBundleUtil::MatchBundleRegex(BundleRegexList, RelativeDLCPath, MatchedBundleName))
754           Если (FName(MatchedBundleName) != BundleName)
756             Переходит к следующей итерации — continue;
759           Если (!BundleSubsets || !BundleSubsets->IsValidIndex(iSubset) || InstallBundleUtil::MatchBundleSubsetRegex((*BundleSubsets)[iSubset], BundleSubsetRegexList, DLCFile))
762             Вызывает BundleInfo->FilePaths.AddUnique(MoveTemp(DLCFile))
765         Иначе
767           Вызывает checkf(false, TEXT("Failed to map chunk file %s to an install bundle"), *DLCFile)
772       Объявляет — bool bContainsIoStoreOnDemandToc = Algo::AnyOf( BundleInfo->FilePaths, [](FStringView File) { return File.EndsWith(TEXTVIEW(".uondemandtoc")); });
774       Вызывает checkf(bContainsIoStoreOnDemandToc == BundleInfo->bContainsIoStoreOnDemandToc, TEXT("configuration mismatch - please update [InstallBundleDefinition %s]:ContainsIoStoreOnDemandToc=%s for this platform"), *BundleName.ToString(), *LexToString(bContainsIoStoreOnDemandToc))
777       Записывает в BundleInfo->bHasSetFilePaths значение true
778       Возвращает BundleInfo->FilePaths
784 Возвращает TArray<FString>()
```

<a id="sym-231835"></a>

## FInstallBundleSourcePlatformDLC::GetContentPathsForDLC::__anonf8c9f2280a02

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformDLC.cpp, строка 773 · function

```
FInstallBundleSourcePlatformDLC::GetContentPathsForDLC::__anonf8c9f2280a02(FStringView File)
```

Лямбда AST · строки 773–773

```
773 Захват лямбды — []
773 Возвращает File.EndsWith(TEXTVIEW(".uondemandtoc"))
```

<a id="sym-231836"></a>

## FInstallBundleSourcePlatformDLC::GetDLCNameForBundle

Plugins/Experimental/DefaultInstallBundleManager/Source/Private/InstallBundleSourcePlatformDLC.cpp, строка 788 · function

```
FName FInstallBundleSourcePlatformDLC::GetDLCNameForBundle(FName BundleName) const
```

AST · строки 788–797

```
790 Объявляет — const FBundleInfo* BundleInfo = BundleInfoMap.Find(BundleName);
791 Если (BundleInfo != nullptr)
793   Возвращает BundleInfo->DLCName
796 Возвращает NAME_None
```

<a id="sym-231837"></a>

## LexToString

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 67 · function

```
const TCHAR * LexToString(FDefaultInstallBundleManager::EBundleState Val)
```

AST · строки 67–78

```
69 Объявляет — static const TCHAR* Strings[] = { TEXT("NotInstalled"), TEXT("NeedsUpdate"), TEXT("NeedsMount"), TEXT("Mounted"), };
77 Возвращает InstallBundleUtil::TLexToString(Val, Strings)
```

<a id="sym-231838"></a>

## FDefaultInstallBundleManager::StateSignifiesNeedsInstall

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 79 · function

```
bool FDefaultInstallBundleManager::StateSignifiesNeedsInstall(EBundleState StateIn)
```

AST · строки 79–82

```
81 Возвращает (StateIn == EBundleState::NotInstalled || StateIn == EBundleState::NeedsUpdate)
```

<a id="sym-231839"></a>

## LexToString

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 97 · function

```
const TCHAR * LexToString(FDefaultInstallBundleManager::EAsyncInitStep Val)
```

AST · строки 97–112

```
99 Объявляет — static const TCHAR* Strings[] = { TEXT("None"), TEXT("InitBundleSources"), TEXT("InitBundleCaches"), TEXT("InitPersisentReportCache"), TEXT("QueryBundleInfo"), TEXT("SetUpdateBundleInfoCallback"), TEXT("CreateAnalyticsSession"), TEXT("Finishing"), };
111 Возвращает InstallBundleUtil::TLexToString(Val, Strings)
```

<a id="sym-231840"></a>

## LexToString

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 131 · function

```
const TCHAR * LexToString(EBundlePrereqs Val)
```

AST · строки 131–144

```
133 Объявляет — static const TCHAR* Strings[] = { TEXT("CacheHintRequested"), TEXT("RequiresLatestClient"), TEXT("HasNoPendingCancels"), TEXT("HasNoPendingReleaseRequests"), TEXT("HasNoPendingUpdateRequests"), TEXT("DetermineSteps"), };
143 Возвращает InstallBundleUtil::TLexToString(Val, Strings)
```

<a id="sym-231841"></a>

## FDefaultInstallBundleManager::FBundleSourceRelevance::operator ==

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 151 · function

```
bool FDefaultInstallBundleManager::FBundleSourceRelevance::operator ==(const FBundleSourceRelevance & Other) const
```

Результат определяет оператор == для левого операнда SourceType и правого операнда Other.SourceType.

AST · строки 151–151

```
151 Возвращает SourceType == Other.SourceType
```

<a id="sym-231842"></a>

## FDefaultInstallBundleManager::FBundleInfo::GetBundleStatus

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 167 · function

```
EBundleState FDefaultInstallBundleManager::FBundleInfo::GetBundleStatus(const FDefaultInstallBundleManager & BundleMan) const
```

AST · строки 167–172

```
169 Вызывает check(FPlatformTLS::GetCurrentThreadId() == GGameThreadId)
170 Вызывает check(BundleMan.InitState == EInstallBundleManagerInitState::Succeeded || BundleMan.bIsCurrentlyInAsyncInit)
171 Возвращает BundleStatus
```

<a id="sym-231843"></a>

## FDefaultInstallBundleManager::FBundleInfo::SetBundleStatus

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 173 · function

```
void FDefaultInstallBundleManager::FBundleInfo::SetBundleStatus(const FDefaultInstallBundleManager & BundleMan,EBundleState InBundleState)
```

AST · строки 173–178

```
175 Вызывает check(FPlatformTLS::GetCurrentThreadId() == GGameThreadId)
176 Вызывает check(BundleMan.InitState == EInstallBundleManagerInitState::Succeeded || BundleMan.bIsCurrentlyInAsyncInit)
177 Записывает в BundleStatus значение InBundleState
```

<a id="sym-231844"></a>

## FDefaultInstallBundleManager::FBundleInfo::GetMustWaitForPSOCache

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 179 · function

```
bool FDefaultInstallBundleManager::FBundleInfo::GetMustWaitForPSOCache(const FDefaultInstallBundleManager & BundleMan) const
```

AST · строки 179–184

```
181 Вызывает check(FPlatformTLS::GetCurrentThreadId() == GGameThreadId)
182 Вызывает check(BundleMan.InitState == EInstallBundleManagerInitState::Succeeded)
183 Возвращает bWaitForPSOCache
```

<a id="sym-231845"></a>

## FDefaultInstallBundleManager::FBundleInfo::GetInitialShaderPrecompiles

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 185 · function

```
uint32 FDefaultInstallBundleManager::FBundleInfo::GetInitialShaderPrecompiles(const FDefaultInstallBundleManager & BundleMan) const
```

AST · строки 185–190

```
187 Вызывает check(FPlatformTLS::GetCurrentThreadId() == GGameThreadId)
188 Вызывает check(BundleMan.InitState == EInstallBundleManagerInitState::Succeeded)
189 Возвращает InitialShaderPrecompiles
```

<a id="sym-231846"></a>

## FDefaultInstallBundleManager::FBundleInfo::SetMustWaitForPSOCache

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 191 · function

```
void FDefaultInstallBundleManager::FBundleInfo::SetMustWaitForPSOCache(const FDefaultInstallBundleManager & BundleMan,uint32 InNumPSOPrecompilesRemaining)
```

AST · строки 191–200

```
193 Вызывает check(FPlatformTLS::GetCurrentThreadId() == GGameThreadId)
194 Вызывает check(BundleMan.InitState == EInstallBundleManagerInitState::Succeeded)
195 Записывает в bWaitForPSOCache значение InNumPSOPrecompilesRemaining > 0
196 Если (InNumPSOPrecompilesRemaining > InitialShaderPrecompiles)
198   Записывает в InitialShaderPrecompiles значение InNumPSOPrecompilesRemaining
```

<a id="sym-231847"></a>

## FDefaultInstallBundleManager::GetBundleStatus

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 220 · prototype

```
UE_API EBundleState FDefaultInstallBundleManager::GetBundleStatus(const FBundleInfo & BundleInfo) const
```

[Разбор связанной реализации](symbols-0232.md#sym-231512)

Комментарий исходника

```
GetBundleStatus protects erroneous accesses of the bundle status before initialization is complete by throwing an assert
```

<a id="sym-231848"></a>

## FDefaultInstallBundleManager::SetBundleStatus

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 221 · prototype

```
UE_API void FDefaultInstallBundleManager::SetBundleStatus(FBundleInfo & BundleInfo,EBundleState InBundleState)
```

[Разбор связанной реализации](symbols-0232.md#sym-231513)

<a id="sym-231849"></a>

## FDefaultInstallBundleManager::GetMustWaitForPSOCache

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 222 · prototype

```
UE_API bool FDefaultInstallBundleManager::GetMustWaitForPSOCache(const FBundleInfo & BundleInfo) const
```

[Разбор связанной реализации](symbols-0232.md#sym-231514)

<a id="sym-231850"></a>

## FDefaultInstallBundleManager::GetInitialShaderPrecompiles

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 223 · prototype

```
UE_API uint32 FDefaultInstallBundleManager::GetInitialShaderPrecompiles(const FBundleInfo & BundleInfo) const
```

[Разбор связанной реализации](symbols-0232.md#sym-231515)

<a id="sym-231851"></a>

## FDefaultInstallBundleManager::SetMustWaitForPSOCache

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 224 · prototype

```
UE_API void FDefaultInstallBundleManager::SetMustWaitForPSOCache(FBundleInfo & BundleInfo,uint32 InNumPSOPrecompilesRemaining)
```

[Разбор связанной реализации](symbols-0232.md#sym-231516)

<a id="sym-231852"></a>

## FDefaultInstallBundleManager::FGetContentStateRequest::SetCallback

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 240 · function

```
void FDefaultInstallBundleManager::FGetContentStateRequest::SetCallback(FInstallBundleGetContentStateDelegate NewCallback)
```

AST · строки 240–243

```
242 Записывает в Callback значение MoveTemp(NewCallback)
```

<a id="sym-231853"></a>

## FDefaultInstallBundleManager::FGetContentStateRequest::ExecCallbackIfValid

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 245 · function

```
void FDefaultInstallBundleManager::FGetContentStateRequest::ExecCallbackIfValid(FInstallBundleCombinedContentState BundleState)
```

AST · строки 245–251

```
247 Если (!bCancelled)
249   Вызывает Callback.ExecuteIfBound(MoveTemp(BundleState))
```

<a id="sym-231854"></a>

## FDefaultInstallBundleManager::FGetContentStateRequest::GetCallbackDelegateHandle

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 253 · function

```
const FDelegateHandle FDefaultInstallBundleManager::FGetContentStateRequest::GetCallbackDelegateHandle()
```

Возвращает результат Callback.GetHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–256

```
255 Возвращает Callback.GetHandle()
```

<a id="sym-231855"></a>

## FDefaultInstallBundleManager::FGetInstallStateRequest::SetCallback

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 273 · function

```
void FDefaultInstallBundleManager::FGetInstallStateRequest::SetCallback(FInstallBundleGetInstallStateDelegate NewCallback)
```

AST · строки 273–276

```
275 Записывает в Callback значение MoveTemp(NewCallback)
```

<a id="sym-231856"></a>

## FDefaultInstallBundleManager::FGetInstallStateRequest::ExecCallbackIfValid

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 278 · function

```
void FDefaultInstallBundleManager::FGetInstallStateRequest::ExecCallbackIfValid(FInstallBundleCombinedInstallState BundleState)
```

AST · строки 278–284

```
280 Если (!bCancelled)
282   Вызывает Callback.ExecuteIfBound(MoveTemp(BundleState))
```

<a id="sym-231857"></a>

## FDefaultInstallBundleManager::FGetInstallStateRequest::GetCallbackDelegateHandle

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 286 · function

```
const FDelegateHandle FDefaultInstallBundleManager::FGetInstallStateRequest::GetCallbackDelegateHandle()
```

Возвращает результат Callback.GetHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–289

```
288 Возвращает Callback.GetHandle()
```

<a id="sym-231858"></a>

## LexToString

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 315 · function

```
const TCHAR * LexToString(EContentRequestState Val)
```

AST · строки 315–329

```
317 Объявляет — static const TCHAR* Strings[] = { TEXT("ReservingCache"), TEXT("FinishingCache"), TEXT("UpdatingBundleSources"), TEXT("Mounting"), TEXT("WaitingForShaderCache"), TEXT("Finishing"), TEXT("CleaningUp"), };
328 Возвращает InstallBundleUtil::TLexToString(Val, Strings)
```

<a id="sym-231859"></a>

## FDefaultInstallBundleManager::FCacheEvictionRequestor::~FCacheEvictionRequestor

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 341 · prototype

```
FDefaultInstallBundleManager::FCacheEvictionRequestor::~FCacheEvictionRequestor()
```

Явное объявление · строки 341–341

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-231860"></a>

## FDefaultInstallBundleManager::FCacheEvictionRequestor::GetEvictionRequestorName

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 343 · prototype

```
FString FDefaultInstallBundleManager::FCacheEvictionRequestor::GetEvictionRequestorName() const
```

Явное объявление · строки 343–343

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-231861"></a>

## FDefaultInstallBundleManager::FCacheEvictionRequestor::GetEvictionRequestorType

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 344 · prototype

```
ECacheEvictionRequestorType FDefaultInstallBundleManager::FCacheEvictionRequestor::GetEvictionRequestorType() const
```

Явное объявление · строки 344–344

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-231862"></a>

## FDefaultInstallBundleManager::FCacheEvictionRequestor::GetLogVerbosityOverride

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 345 · prototype

```
ELogVerbosity::Type FDefaultInstallBundleManager::FCacheEvictionRequestor::GetLogVerbosityOverride() const
```

Явное объявление · строки 345–345

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-231863"></a>

## FDefaultInstallBundleManager::FCacheFlushRequest::GetEvictionRequestorName

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 358 · function

```
FString FDefaultInstallBundleManager::FCacheFlushRequest::GetEvictionRequestorName() const
```

AST · строки 358–372

```
360 Если (SourceOrCache.HasSubtype<FName>())
362   Возвращает FString::Printf(TEXT("CacheFlush(%s)"), *SourceOrCache.GetSubtype<FName>().ToString())
364 Иначе
364   Если (SourceOrCache.HasSubtype<FInstallBundleSourceType>())
366     Возвращает FString::Printf(TEXT("CacheFlush(%s)"), LexToString(SourceOrCache.GetSubtype<FInstallBundleSourceType>()))
368   Иначе
370     Возвращает TEXT("CacheFlush(All)")
```

<a id="sym-231864"></a>

## FDefaultInstallBundleManager::FCacheFlushRequest::GetEvictionRequestorType

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 373 · function

```
ECacheEvictionRequestorType FDefaultInstallBundleManager::FCacheFlushRequest::GetEvictionRequestorType() const
```

AST · строки 373–373

```
373 Возвращает ECacheEvictionRequestorType::CacheFlush
```

<a id="sym-231865"></a>

## FDefaultInstallBundleManager::FCacheFlushRequest::GetLogVerbosityOverride

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 374 · function

```
ELogVerbosity::Type FDefaultInstallBundleManager::FCacheFlushRequest::GetLogVerbosityOverride() const
```

AST · строки 374–374

```
374 Возвращает LogVerbosityOverride
```

<a id="sym-231866"></a>

## FDefaultInstallBundleManager::FContentRequest::~FContentRequest

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 382 · prototype

```
FDefaultInstallBundleManager::FContentRequest::~FContentRequest()
```

[Разбор связанной реализации](symbols-0232.md#sym-231518)

<a id="sym-231867"></a>

## FDefaultInstallBundleManager::FContentRequest::GetEvictionRequestorName

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 432 · function

```
FString FDefaultInstallBundleManager::FContentRequest::GetEvictionRequestorName() const
```

Возвращает результат BundleName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 432–432

```
432 Возвращает BundleName.ToString()
```

<a id="sym-231868"></a>

## FDefaultInstallBundleManager::FContentRequest::GetEvictionRequestorType

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 433 · function

```
ECacheEvictionRequestorType FDefaultInstallBundleManager::FContentRequest::GetEvictionRequestorType() const
```

AST · строки 433–433

```
433 Возвращает ECacheEvictionRequestorType::ContentRequest
```

<a id="sym-231869"></a>

## FDefaultInstallBundleManager::FContentRequest::GetLogVerbosityOverride

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 434 · function

```
ELogVerbosity::Type FDefaultInstallBundleManager::FContentRequest::GetLogVerbosityOverride() const
```

AST · строки 434–434

```
434 Возвращает LogVerbosityOverride
```

<a id="sym-231870"></a>

## FDefaultInstallBundleManager::FContentRequest::GetStatsCookie

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 436 · function

```
void * FDefaultInstallBundleManager::FContentRequest::GetStatsCookie() const
```

AST · строки 436–436

```
436 Возвращает const_cast<FContentRequest*>(this)
```

<a id="sym-231871"></a>

## FDefaultInstallBundleManager::FContentRequest::GetStatsKey

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 437 · function

```
InstallBundleUtil::FContentRequestStatsKey FDefaultInstallBundleManager::FContentRequest::GetStatsKey() const
```

AST · строки 437–437

```
437 Возвращает InstallBundleUtil::FContentRequestStatsKey(BundleName, GetStatsCookie())
```

<a id="sym-231872"></a>

## LexToString

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 452 · function

```
const TCHAR * LexToString(EContentReleaseRequestState Val)
```

AST · строки 452–463

```
454 Объявляет — static const TCHAR* Strings[] = { TEXT("Unmounting"), TEXT("UpdatingBundleSources"), TEXT("Finishing"), TEXT("CleaningUp"), };
462 Возвращает InstallBundleUtil::TLexToString(Val, Strings)
```

<a id="sym-231873"></a>

## FDefaultInstallBundleManager::FDefaultInstallBundleManager

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 503 · function

```
FDefaultInstallBundleManager::FDefaultInstallBundleManager(const TCHAR * InConfigBaseName,FInstallBundleSourceFactoryFunction InBundleSourceFactory=nullptr)
```

AST · строки 503–505

```
504 Инициализирует — : FDefaultInstallBundleManager(MoveTemp(InBundleSourceFactory))
505 Пустое тело функции.
```

<a id="sym-231874"></a>

## FDefaultInstallBundleManager::FDefaultInstallBundleManager

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 507 · prototype

```
UE_API FDefaultInstallBundleManager::FDefaultInstallBundleManager(FInstallBundleSourceFactoryFunction InBundleSourceFactory=nullptr)
```

[Разбор связанной реализации](symbols-0232.md#sym-231519)

<a id="sym-231875"></a>

## FDefaultInstallBundleManager::FDefaultInstallBundleManager

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 508 · prototype

```
FDefaultInstallBundleManager::FDefaultInstallBundleManager(const FDefaultInstallBundleManager & Other)
```

Явное объявление · строки 508–508

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-231876"></a>

## FDefaultInstallBundleManager::operator =

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 509 · prototype

```
FDefaultInstallBundleManager & FDefaultInstallBundleManager::operator =(const FDefaultInstallBundleManager & Other)
```

Явное объявление · строки 509–509

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-231877"></a>

## FDefaultInstallBundleManager::~FDefaultInstallBundleManager

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 511 · prototype

```
UE_API FDefaultInstallBundleManager::~FDefaultInstallBundleManager()
```

[Разбор связанной реализации](symbols-0232.md#sym-231520)

<a id="sym-231878"></a>

## FDefaultInstallBundleManager::Initialize

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 513 · prototype

```
UE_API void FDefaultInstallBundleManager::Initialize()
```

[Разбор связанной реализации](symbols-0232.md#sym-231521)

<a id="sym-231879"></a>

## FDefaultInstallBundleManager::Tick

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 517 · prototype

```
UE_API bool FDefaultInstallBundleManager::Tick(float dt)
```

[Разбор связанной реализации](symbols-0232.md#sym-231523)

<a id="sym-231880"></a>

## FDefaultInstallBundleManager::HandleAsyncInitError

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 519 · prototype

```
UE_API EInstallBundleManagerInitErrorHandlerResult FDefaultInstallBundleManager::HandleAsyncInitError(EInstallBundleManagerInitResult InitResultError)
```

[Разбор связанной реализации](symbols-0232.md#sym-231524)

<a id="sym-231881"></a>

## FDefaultInstallBundleManager::TickInit

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 521 · prototype

```
UE_API void FDefaultInstallBundleManager::TickInit()
```

[Разбор связанной реализации](symbols-0232.md#sym-231525)

<a id="sym-231882"></a>

## FDefaultInstallBundleManager::TickGetContentState

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 523 · prototype

```
UE_API void FDefaultInstallBundleManager::TickGetContentState()
```

[Разбор связанной реализации](symbols-0232.md#sym-231529)

<a id="sym-231883"></a>

## FDefaultInstallBundleManager::TickGetInstallState

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 525 · prototype

```
UE_API void FDefaultInstallBundleManager::TickGetInstallState()
```

[Разбор связанной реализации](symbols-0232.md#sym-231531)

<a id="sym-231884"></a>

## FDefaultInstallBundleManager::GetInstallStateInternal

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 527 · prototype

```
UE_API FInstallBundleCombinedInstallState FDefaultInstallBundleManager::GetInstallStateInternal(TArrayView<const FName> BundleNames) const
```

[Разбор связанной реализации](symbols-0232.md#sym-231532)

<a id="sym-231885"></a>

## FDefaultInstallBundleManager::CacheHintRequested

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 529 · prototype

```
UE_API void FDefaultInstallBundleManager::CacheHintRequested(FContentRequestRef Request,bool bRequested)
```

[Разбор связанной реализации](symbols-0232.md#sym-231533)

<a id="sym-231886"></a>

## FDefaultInstallBundleManager::CheckPrereqHasNoPendingCancels

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 531 · prototype

```
UE_API void FDefaultInstallBundleManager::CheckPrereqHasNoPendingCancels(FContentRequestRef Request)
```

[Разбор связанной реализации](symbols-0232.md#sym-231534)

<a id="sym-231887"></a>

## FDefaultInstallBundleManager::CheckPrereqHasNoPendingCancels

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 533 · prototype

```
UE_API void FDefaultInstallBundleManager::CheckPrereqHasNoPendingCancels(FContentReleaseRequestRef Request)
```

[Разбор связанной реализации](symbols-0232.md#sym-231536)

<a id="sym-231888"></a>

## FDefaultInstallBundleManager::CheckPrereqHasNoPendingReleaseRequests

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 535 · prototype

```
UE_API void FDefaultInstallBundleManager::CheckPrereqHasNoPendingReleaseRequests(FContentRequestRef Request)
```

[Разбор связанной реализации](symbols-0232.md#sym-231538)

<a id="sym-231889"></a>

## FDefaultInstallBundleManager::CheckPrereqHasNoPendingUpdateRequests

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 537 · prototype

```
UE_API void FDefaultInstallBundleManager::CheckPrereqHasNoPendingUpdateRequests(FContentReleaseRequestRef Request)
```

[Разбор связанной реализации](symbols-0232.md#sym-231540)

<a id="sym-231890"></a>

## FDefaultInstallBundleManager::CheckPrereqLatestClient

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 539 · prototype

```
UE_API void FDefaultInstallBundleManager::CheckPrereqLatestClient(FContentRequestRef Request)
```

[Разбор связанной реализации](symbols-0232.md#sym-231542)

<a id="sym-231891"></a>

## FDefaultInstallBundleManager::HandlePatchInformationReceived

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 541 · prototype

```
UE_API void FDefaultInstallBundleManager::HandlePatchInformationReceived(EInstallBundleManagerPatchCheckResult Result,FContentRequestRef Request)
```

[Разбор связанной реализации](symbols-0232.md#sym-231543)

<a id="sym-231892"></a>

## FDefaultInstallBundleManager::DetermineSteps

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 543 · prototype

```
UE_API void FDefaultInstallBundleManager::DetermineSteps(FContentRequestRef Request)
```

[Разбор связанной реализации](symbols-0232.md#sym-231544)

<a id="sym-231893"></a>

## FDefaultInstallBundleManager::DetermineSteps

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 545 · prototype

```
UE_API void FDefaultInstallBundleManager::DetermineSteps(FContentReleaseRequestRef Request)
```

[Разбор связанной реализации](symbols-0232.md#sym-231582)

<a id="sym-231894"></a>

## FDefaultInstallBundleManager::AddRequestToInitialBatch

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 547 · prototype

```
UE_API void FDefaultInstallBundleManager::AddRequestToInitialBatch(FContentRequestRef Request)
```

[Разбор связанной реализации](symbols-0232.md#sym-231545)

<a id="sym-231895"></a>

## FDefaultInstallBundleManager::AddRequestToInitialBatch

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 549 · prototype

```
UE_API void FDefaultInstallBundleManager::AddRequestToInitialBatch(FContentReleaseRequestRef Request)
```

[Разбор связанной реализации](symbols-0232.md#sym-231583)

<a id="sym-231896"></a>

## FDefaultInstallBundleManager::ReserveCache

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 551 · prototype

```
UE_API void FDefaultInstallBundleManager::ReserveCache(FContentRequestRef Request)
```

[Разбор связанной реализации](symbols-0232.md#sym-231546)

<a id="sym-231897"></a>

## FDefaultInstallBundleManager::TryReserveCache

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 553 · prototype

```
UE_API void FDefaultInstallBundleManager::TryReserveCache(FContentRequestRef Request)
```

[Разбор связанной реализации](symbols-0232.md#sym-231547)

<a id="sym-231898"></a>

## FDefaultInstallBundleManager::RequestEviction

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 555 · prototype

```
UE_API void FDefaultInstallBundleManager::RequestEviction(FCacheEvictionRequestorRef Requestor)
```

[Разбор связанной реализации](symbols-0232.md#sym-231548)

<a id="sym-231899"></a>

## FDefaultInstallBundleManager::CacheEvictionComplete

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 557 · prototype

```
UE_API void FDefaultInstallBundleManager::CacheEvictionComplete(TSharedRef<IInstallBundleSource> Source,FInstallBundleSourceReleaseContentResultInfo InResultInfo)
```

[Разбор связанной реализации](symbols-0232.md#sym-231549)

<a id="sym-231900"></a>

## FDefaultInstallBundleManager::CacheEvictionComplete

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 558 · prototype

```
UE_API void FDefaultInstallBundleManager::CacheEvictionComplete(TSharedRef<IInstallBundleSource> Source,const FInstallBundleSourceReleaseContentResultInfo & InResultInfo,FCacheEvictionRequestorRef Requestor)
```

[Разбор связанной реализации](symbols-0232.md#sym-231551)

<a id="sym-231901"></a>

## FDefaultInstallBundleManager::UpdateBundleSources

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 560 · prototype

```
UE_API void FDefaultInstallBundleManager::UpdateBundleSources(FContentRequestRef Request)
```

[Разбор связанной реализации](symbols-0232.md#sym-231554)

<a id="sym-231902"></a>

## FDefaultInstallBundleManager::UpdateBundleSourceComplete

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 562 · prototype

```
UE_API void FDefaultInstallBundleManager::UpdateBundleSourceComplete(TSharedRef<IInstallBundleSource> Source,FInstallBundleSourceUpdateContentResultInfo InResultInfo,FContentRequestRef Request)
```

[Разбор связанной реализации](symbols-0232.md#sym-231555)

<a id="sym-231903"></a>

## FDefaultInstallBundleManager::UpdateBundleSourcePause

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 564 · prototype

```
UE_API void FDefaultInstallBundleManager::UpdateBundleSourcePause(TSharedRef<IInstallBundleSource> Source,FInstallBundleSourcePauseInfo InPauseInfo,FContentRequestRef Request)
```

[Разбор связанной реализации](symbols-0232.md#sym-231557)

<a id="sym-231904"></a>

## FDefaultInstallBundleManager::UpdateBundleSources

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 566 · prototype

```
UE_API void FDefaultInstallBundleManager::UpdateBundleSources(FContentReleaseRequestRef Request)
```

[Разбор связанной реализации](symbols-0232.md#sym-231558)

<a id="sym-231905"></a>

## FDefaultInstallBundleManager::UpdateBundleSourceReleaseComplete

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 568 · prototype

```
UE_API void FDefaultInstallBundleManager::UpdateBundleSourceReleaseComplete(TSharedRef<IInstallBundleSource> Source,FInstallBundleSourceReleaseContentResultInfo InResultInfo,FContentReleaseRequestRef Request)
```

[Разбор связанной реализации](symbols-0232.md#sym-231559)

<a id="sym-231906"></a>

## FDefaultInstallBundleManager::MountPaks

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 570 · prototype

```
UE_API void FDefaultInstallBundleManager::MountPaks(FContentRequestRef Request)
```

[Разбор связанной реализации](symbols-0232.md#sym-231561)

<a id="sym-231907"></a>

## FDefaultInstallBundleManager::MountPaksInList

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 572 · prototype

```
UE_API bool FDefaultInstallBundleManager::MountPaksInList(TArrayView<TPair<FString,FPakMountOptions>> Paths,TValueOrError<void,UE::UnifiedError::FError> & OutResult,ELogVerbosity::Type LogVerbosityOverride,const int32 PakOrder=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0232.md#sym-231571)

<a id="sym-231908"></a>

## FDefaultInstallBundleManager::UnmountPaks

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 574 · prototype

```
UE_API void FDefaultInstallBundleManager::UnmountPaks(FContentReleaseRequestRef Request)
```

[Разбор связанной реализации](symbols-0232.md#sym-231572)

<a id="sym-231909"></a>

## FDefaultInstallBundleManager::AllowIoStoreOnDemandMount

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 576 · prototype

```
UE_API bool FDefaultInstallBundleManager::AllowIoStoreOnDemandMount(FContentRequestRef Request,const FBundleInfo & BundleInfo)
```

[Разбор связанной реализации](symbols-0232.md#sym-231573)

<a id="sym-231910"></a>

## FDefaultInstallBundleManager::GetPakMountList

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 578 · prototype

```
UE_API TArray<TPair<FString,FPakMountOptions>> FDefaultInstallBundleManager::GetPakMountList(FContentRequestRef Request,const FBundleInfo & BundleInfo)
```

[Разбор связанной реализации](symbols-0232.md#sym-231574)

<a id="sym-231911"></a>

## FDefaultInstallBundleManager::OnPaksMountingInternal

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 580 · function

```
void FDefaultInstallBundleManager::OnPaksMountingInternal(FContentRequestRef Request,FBundleInfo & BundleInfo)
```

AST · строки 580–580

```
580 Пустое тело функции.
```

<a id="sym-231912"></a>

## FDefaultInstallBundleManager::OnPaksMountedInternal

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 581 · function

```
void FDefaultInstallBundleManager::OnPaksMountedInternal(FContentRequestRef Request,FBundleInfo & BundleInfo)
```

AST · строки 581–581

```
581 Пустое тело функции.
```

<a id="sym-231913"></a>

## FDefaultInstallBundleManager::OnPaksUnmountedInternal

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 582 · function

```
void FDefaultInstallBundleManager::OnPaksUnmountedInternal(FContentReleaseRequestRef Request,FBundleInfo & BundleInfo)
```

Границы Ctags · строки 582–582

```
582 Пустое тело функции.
```

<a id="sym-231914"></a>

## FDefaultInstallBundleManager::WaitForShaderCache

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 584 · prototype

```
UE_API void FDefaultInstallBundleManager::WaitForShaderCache(FContentRequestRef Request)
```

[Разбор связанной реализации](symbols-0232.md#sym-231575)

<a id="sym-231915"></a>

## FDefaultInstallBundleManager::FinishRequest

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 586 · prototype

```
UE_API void FDefaultInstallBundleManager::FinishRequest(FContentRequestRef Request)
```

[Разбор связанной реализации](symbols-0232.md#sym-231576)

<a id="sym-231916"></a>

## FDefaultInstallBundleManager::FinishRequest

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 588 · prototype

```
UE_API void FDefaultInstallBundleManager::FinishRequest(FContentReleaseRequestRef Request)
```

[Разбор связанной реализации](symbols-0232.md#sym-231577)

<a id="sym-231917"></a>

## FDefaultInstallBundleManager::TickUpdatePrereqs

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 590 · prototype

```
UE_API void FDefaultInstallBundleManager::TickUpdatePrereqs()
```

[Разбор связанной реализации](symbols-0232.md#sym-231578)

<a id="sym-231918"></a>

## FDefaultInstallBundleManager::TickReleasePrereqs

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 592 · prototype

```
UE_API void FDefaultInstallBundleManager::TickReleasePrereqs()
```

[Разбор связанной реализации](symbols-0232.md#sym-231579)

<a id="sym-231919"></a>

## FDefaultInstallBundleManager::TickContentRequests

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 594 · prototype

```
UE_API void FDefaultInstallBundleManager::TickContentRequests()
```

[Разбор связанной реализации](symbols-0232.md#sym-231580)

<a id="sym-231920"></a>

## FDefaultInstallBundleManager::TickReserveCache

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 596 · prototype

```
UE_API void FDefaultInstallBundleManager::TickReserveCache()
```

[Разбор связанной реализации](symbols-0232.md#sym-231591)

<a id="sym-231921"></a>

## FDefaultInstallBundleManager::TickCacheFlush

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 598 · prototype

```
UE_API void FDefaultInstallBundleManager::TickCacheFlush()
```

[Разбор связанной реализации](symbols-0232.md#sym-231592)

<a id="sym-231922"></a>

## FDefaultInstallBundleManager::TickWaitForShaderCache

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 600 · prototype

```
UE_API void FDefaultInstallBundleManager::TickWaitForShaderCache()
```

[Разбор связанной реализации](symbols-0232.md#sym-231595)

<a id="sym-231923"></a>

## FDefaultInstallBundleManager::TickPauseStatus

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 602 · prototype

```
UE_API void FDefaultInstallBundleManager::TickPauseStatus(bool bForceCallback)
```

[Разбор связанной реализации](symbols-0232.md#sym-231596)

<a id="sym-231924"></a>

## FDefaultInstallBundleManager::TickAsyncIOTasks

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 604 · prototype

```
UE_API void FDefaultInstallBundleManager::TickAsyncIOTasks()
```

[Разбор связанной реализации](symbols-0232.md#sym-231560)

<a id="sym-231925"></a>

## FDefaultInstallBundleManager::TickReleaseRequests

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 606 · prototype

```
UE_API void FDefaultInstallBundleManager::TickReleaseRequests()
```

[Разбор связанной реализации](symbols-0232.md#sym-231584)

<a id="sym-231926"></a>

## FDefaultInstallBundleManager::TickPruneBundleInfo

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 608 · prototype

```
UE_API void FDefaultInstallBundleManager::TickPruneBundleInfo()
```

[Разбор связанной реализации](symbols-0232.md#sym-231585)

<a id="sym-231927"></a>

## FDefaultInstallBundleManager::TickReporting

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 610 · prototype

```
UE_API bool FDefaultInstallBundleManager::TickReporting(float dt)
```

[Разбор связанной реализации](symbols-0232.md#sym-231586)

<a id="sym-231928"></a>

## FDefaultInstallBundleManager::IterateContentRequests

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 612 · prototype

```
UE_API void FDefaultInstallBundleManager::IterateContentRequests(TFunctionRef<bool (const FContentRequestRef & QueuedRequest)> OnFound)
```

[Разбор связанной реализации](symbols-0232.md#sym-231587)

<a id="sym-231929"></a>

## FDefaultInstallBundleManager::IterateReleaseRequests

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 613 · prototype

```
UE_API void FDefaultInstallBundleManager::IterateReleaseRequests(TFunctionRef<bool (const FContentReleaseRequestRef & QueuedRequest)> OnFound)
```

[Разбор связанной реализации](symbols-0232.md#sym-231588)

<a id="sym-231930"></a>

## FDefaultInstallBundleManager::IterateContentRequestsForBundle

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 615 · prototype

```
UE_API void FDefaultInstallBundleManager::IterateContentRequestsForBundle(FName BundleName,TFunctionRef<bool (const FContentRequestRef & QueuedRequest)> OnFound)
```

[Разбор связанной реализации](symbols-0232.md#sym-231589)

<a id="sym-231931"></a>

## FDefaultInstallBundleManager::IterateReleaseRequestsForBundle

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 616 · prototype

```
UE_API void FDefaultInstallBundleManager::IterateReleaseRequestsForBundle(FName BundleName,TFunctionRef<bool (const FContentReleaseRequestRef & QueuedRequest)> OnFound)
```

[Разбор связанной реализации](symbols-0232.md#sym-231590)

<a id="sym-231932"></a>

## FDefaultInstallBundleManager::GetBundleDependencies

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 618 · prototype

```
UE_API TSet<FName> FDefaultInstallBundleManager::GetBundleDependencies(FName InBundleName,bool * bSkippedUnknownBundles=nullptr) const
```

[Разбор связанной реализации](symbols-0232.md#sym-231597)

<a id="sym-231933"></a>

## FDefaultInstallBundleManager::GetBundleDependencies

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 620 · prototype

```
UE_API TSet<FName> FDefaultInstallBundleManager::GetBundleDependencies(TArrayView<const FName> InBundleNames,bool * bSkippedUnknownBundles=nullptr) const
```

[Разбор связанной реализации](symbols-0232.md#sym-231598)

<a id="sym-231934"></a>

## FDefaultInstallBundleManager::GatherBundlesForRequest

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 622 · prototype

```
UE_API TSet<FName> FDefaultInstallBundleManager::GatherBundlesForRequest(TArrayView<const FName> InBundleNames,EInstallBundleRequestInfoFlags & OutFlags)
```

[Разбор связанной реализации](symbols-0232.md#sym-231599)

<a id="sym-231935"></a>

## FDefaultInstallBundleManager::GatherBundlesForRequest

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 624 · prototype

```
UE_API TSet<FName> FDefaultInstallBundleManager::GatherBundlesForRequest(TArrayView<const FName> InBundleNames)
```

[Разбор связанной реализации](symbols-0232.md#sym-231600)

<a id="sym-231936"></a>

## FDefaultInstallBundleManager::GetBundleSourceFallback

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 626 · prototype

```
UE_API FInstallBundleSourceType FDefaultInstallBundleManager::GetBundleSourceFallback(FInstallBundleSourceType Type) const
```

[Разбор связанной реализации](symbols-0232.md#sym-231601)

<a id="sym-231937"></a>

## FDefaultInstallBundleManager::OnUpdateBundleInfoFromSource

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 628 · prototype

```
UE_API EInstallBundleSourceUpdateBundleInfoResult FDefaultInstallBundleManager::OnUpdateBundleInfoFromSource(TSharedRef<IInstallBundleSource> Source,FInstallBundleSourceUpdateBundleInfoResult Result)
```

[Разбор связанной реализации](symbols-0232.md#sym-231602)

<a id="sym-231938"></a>

## FDefaultInstallBundleManager::OnBundleLostRelevanceForSource

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 629 · prototype

```
UE_API void FDefaultInstallBundleManager::OnBundleLostRelevanceForSource(TSharedRef<IInstallBundleSource> Source,TSet<FName> BundleNames)
```

[Разбор связанной реализации](symbols-0232.md#sym-231605)

<a id="sym-231939"></a>

## FDefaultInstallBundleManager::StartClientPatchCheck

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 631 · prototype

```
UE_API void FDefaultInstallBundleManager::StartClientPatchCheck()
```

[Разбор связанной реализации](symbols-0232.md#sym-231606)

<a id="sym-231940"></a>

## FDefaultInstallBundleManager::StartContentPatchCheck

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 632 · prototype

```
UE_API void FDefaultInstallBundleManager::StartContentPatchCheck()
```

[Разбор связанной реализации](symbols-0232.md#sym-231607)

<a id="sym-231941"></a>

## FDefaultInstallBundleManager::HandleClientPatchCheck

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 633 · prototype

```
UE_API void FDefaultInstallBundleManager::HandleClientPatchCheck(EPatchCheckResult Result)
```

[Разбор связанной реализации](symbols-0232.md#sym-231608)

<a id="sym-231942"></a>

## FDefaultInstallBundleManager::HandleBundleSourceContentPatchCheck

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 634 · prototype

```
UE_API void FDefaultInstallBundleManager::HandleBundleSourceContentPatchCheck(TSharedRef<IInstallBundleSource> Source,bool bContentPatchRequired,FContentPatchCheckSharedContextRef Context)
```

[Разбор связанной реализации](symbols-0232.md#sym-231609)

<a id="sym-231943"></a>

## FDefaultInstallBundleManager::HandleContentPatchCheck

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 635 · prototype

```
UE_API void FDefaultInstallBundleManager::HandleContentPatchCheck(FContentPatchCheckSharedContextRef Context)
```

[Разбор связанной реализации](symbols-0232.md#sym-231610)

<a id="sym-231944"></a>

## FDefaultInstallBundleManager::CancelUpdateContentInternal

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 637 · prototype

```
UE_API bool FDefaultInstallBundleManager::CancelUpdateContentInternal(TArrayView<const FName> BundleNames)
```

[Разбор связанной реализации](symbols-0232.md#sym-231639)

<a id="sym-231945"></a>

## FDefaultInstallBundleManager::CancelReleaseContentInternal

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 638 · prototype

```
UE_API bool FDefaultInstallBundleManager::CancelReleaseContentInternal(TArrayView<const FName> BundleNames)
```

[Разбор связанной реализации](symbols-0232.md#sym-231640)

<a id="sym-231946"></a>

## FDefaultInstallBundleManager::OnChunkDownloadMetrics

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 640 · prototype

```
void FDefaultInstallBundleManager::OnChunkDownloadMetrics(FInstallBundleChunkDownloadInfo ChunkDownloadInfo)
```

[Разбор связанной реализации](symbols-0232.md#sym-231670)

<a id="sym-231947"></a>

## FDefaultInstallBundleManager::HasBundleSource

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 644 · prototype

```
UE_API bool FDefaultInstallBundleManager::HasBundleSource(FInstallBundleSourceType SourceType) const
```

[Разбор связанной реализации](symbols-0232.md#sym-231611)

<a id="sym-231948"></a>

## FDefaultInstallBundleManager::GetBundleSource

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 646 · prototype

```
UE_API const TSharedPtr<IInstallBundleSource> FDefaultInstallBundleManager::GetBundleSource(FInstallBundleSourceType SourceType) const
```

[Разбор связанной реализации](symbols-0232.md#sym-231612)

<a id="sym-231949"></a>

## FDefaultInstallBundleManager::SetContext

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 648 · prototype

```
UE_API void FDefaultInstallBundleManager::SetContext(FName ContextName)
```

[Разбор связанной реализации](symbols-0232.md#sym-231689)

<a id="sym-231950"></a>

## FDefaultInstallBundleManager::CopyReportTo

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 649 · prototype

```
UE_API bool FDefaultInstallBundleManager::CopyReportTo(FInstallManagerBundleReport & Report)
```

[Разбор связанной реализации](symbols-0232.md#sym-231690)

<a id="sym-231951"></a>

## FDefaultInstallBundleManager::PushInitErrorCallback

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 651 · prototype

```
UE_API FDelegateHandle FDefaultInstallBundleManager::PushInitErrorCallback(FInstallBundleManagerInitErrorHandler Callback)
```

[Разбор связанной реализации](symbols-0232.md#sym-231613)

<a id="sym-231952"></a>

## FDefaultInstallBundleManager::PopInitErrorCallback

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 652 · prototype

```
UE_API void FDefaultInstallBundleManager::PopInitErrorCallback()
```

[Разбор связанной реализации](symbols-0232.md#sym-231616)

<a id="sym-231953"></a>

## FDefaultInstallBundleManager::PopInitErrorCallback

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 653 · prototype

```
UE_API void FDefaultInstallBundleManager::PopInitErrorCallback(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-0232.md#sym-231615)

<a id="sym-231954"></a>

## FDefaultInstallBundleManager::PopInitErrorCallback

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 654 · prototype

```
UE_API void FDefaultInstallBundleManager::PopInitErrorCallback(FDelegateUserObjectConst InUserObject)
```

[Разбор связанной реализации](symbols-0232.md#sym-231614)

<a id="sym-231955"></a>

## FDefaultInstallBundleManager::GetInitState

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 656 · prototype

```
UE_API EInstallBundleManagerInitState FDefaultInstallBundleManager::GetInitState() const
```

[Разбор связанной реализации](symbols-0232.md#sym-231617)

<a id="sym-231956"></a>

## FDefaultInstallBundleManager::RequestUpdateContent

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 658 · prototype

```
UE_API TValueOrError<FInstallBundleRequestInfo,EInstallBundleResult> FDefaultInstallBundleManager::RequestUpdateContent(TArrayView<const FName> InBundleNames,EInstallBundleRequestFlags Flags,ELogVerbosity::Type LogVerbosityOverride=ELogVerbosity::NoLogging,InstallBundleUtil::FContentRequestSharedContextPtr RequestSharedContext=nullptr)
```

[Разбор связанной реализации](symbols-0232.md#sym-231618)

<a id="sym-231957"></a>

## FDefaultInstallBundleManager::GetContentState

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 660 · prototype

```
UE_API FDelegateHandle FDefaultInstallBundleManager::GetContentState(TArrayView<const FName> InBundleNames,EInstallBundleGetContentStateFlags Flags,bool bAddDependencies,FInstallBundleGetContentStateDelegate Callback,FName RequestTag=TEXT ("None"))
```

[Разбор связанной реализации](symbols-0232.md#sym-231620)

<a id="sym-231958"></a>

## FDefaultInstallBundleManager::CancelAllGetContentStateRequestsForTag

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 662 · prototype

```
UE_API void FDefaultInstallBundleManager::CancelAllGetContentStateRequestsForTag(FName RequestTag)
```

[Разбор связанной реализации](symbols-0232.md#sym-231621)

<a id="sym-231959"></a>

## FDefaultInstallBundleManager::CancelAllGetContentStateRequests

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 663 · prototype

```
UE_API void FDefaultInstallBundleManager::CancelAllGetContentStateRequests(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-0232.md#sym-231622)

<a id="sym-231960"></a>

## FDefaultInstallBundleManager::GetInstallState

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 665 · prototype

```
UE_API FDelegateHandle FDefaultInstallBundleManager::GetInstallState(TArrayView<const FName> BundleNames,bool bAddDependencies,FInstallBundleGetInstallStateDelegate Callback,FName RequestTag=NAME_None)
```

[Разбор связанной реализации](symbols-0232.md#sym-231623)

<a id="sym-231961"></a>

## FDefaultInstallBundleManager::GetInstallStateSynchronous

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 667 · prototype

```
UE_API TValueOrError<FInstallBundleCombinedInstallState,EInstallBundleResult> FDefaultInstallBundleManager::GetInstallStateSynchronous(TArrayView<const FName> BundleNames,bool bAddDependencies) const
```

[Разбор связанной реализации](symbols-0232.md#sym-231624)

<a id="sym-231962"></a>

## FDefaultInstallBundleManager::GetAllMountedBundles

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 668 · prototype

```
UE_API EInstallBundleResult FDefaultInstallBundleManager::GetAllMountedBundles(TArray<FName> & OutBundleNames) const
```

[Разбор связанной реализации](symbols-0232.md#sym-231625)

<a id="sym-231963"></a>

## FDefaultInstallBundleManager::GetAllBundlesWithState

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 669 · prototype

```
UE_API EInstallBundleResult FDefaultInstallBundleManager::GetAllBundlesWithState(EInstallBundleInstallState InstallState,TArray<FName> & OutBundleNames) const
```

[Разбор связанной реализации](symbols-0232.md#sym-231626)

<a id="sym-231964"></a>

## FDefaultInstallBundleManager::CancelAllGetInstallStateRequestsForTag

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 671 · prototype

```
UE_API void FDefaultInstallBundleManager::CancelAllGetInstallStateRequestsForTag(FName RequestTag)
```

[Разбор связанной реализации](symbols-0232.md#sym-231627)

<a id="sym-231965"></a>

## FDefaultInstallBundleManager::CancelAllGetInstallStateRequests

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 672 · prototype

```
UE_API void FDefaultInstallBundleManager::CancelAllGetInstallStateRequests(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-0232.md#sym-231628)

<a id="sym-231966"></a>

## FDefaultInstallBundleManager::RequestReleaseContent

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 674 · prototype

```
UE_API TValueOrError<FInstallBundleReleaseRequestInfo,EInstallBundleResult> FDefaultInstallBundleManager::RequestReleaseContent(TArrayView<const FName> ReleaseNames,EInstallBundleReleaseRequestFlags Flags,TArrayView<const FName> KeepNames=TArrayView<const FName> (),ELogVerbosity::Type LogVerbosityOverride=ELogVerbosity::NoLogging)
```

[Разбор связанной реализации](symbols-0232.md#sym-231629)

<a id="sym-231967"></a>

## FDefaultInstallBundleManager::FlushCache

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 676 · prototype

```
UE_API EInstallBundleResult FDefaultInstallBundleManager::FlushCache(FInstallBundleSourceOrCache SourceOrCache,FInstallBundleManagerFlushCacheCompleteDelegate Callback,ELogVerbosity::Type LogVerbosityOverride=ELogVerbosity::NoLogging)
```

[Разбор связанной реализации](symbols-0232.md#sym-231631)

<a id="sym-231968"></a>

## FDefaultInstallBundleManager::GetCacheStats

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 678 · prototype

```
UE_API TArray<FInstallBundleCacheStats> FDefaultInstallBundleManager::GetCacheStats(EInstallBundleCacheStatsFlags Flags=EInstallBundleCacheStatsFlags::None,ELogVerbosity::Type LogVerbosityOverride=ELogVerbosity::NoLogging)
```

[Разбор связанной реализации](symbols-0232.md#sym-231632)

<a id="sym-231969"></a>

## FDefaultInstallBundleManager::GetCacheStats

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 679 · prototype

```
UE_API TOptional<FInstallBundleCacheStats> FDefaultInstallBundleManager::GetCacheStats(FInstallBundleSourceOrCache SourceOrCache,EInstallBundleCacheStatsFlags Flags=EInstallBundleCacheStatsFlags::None,ELogVerbosity::Type LogVerbosityOverride=ELogVerbosity::NoLogging)
```

[Разбор связанной реализации](symbols-0232.md#sym-231633)

<a id="sym-231970"></a>

## FDefaultInstallBundleManager::RequestRemoveContentOnNextInit

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 681 · prototype

```
UE_API void FDefaultInstallBundleManager::RequestRemoveContentOnNextInit(TArrayView<const FName> RemoveNames,TArrayView<const FName> KeepNames=TArrayView<const FName> ())
```

[Разбор связанной реализации](symbols-0232.md#sym-231634)

<a id="sym-231971"></a>

## FDefaultInstallBundleManager::CancelRequestRemoveContentOnNextInit

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 683 · prototype

```
UE_API void FDefaultInstallBundleManager::CancelRequestRemoveContentOnNextInit(TArrayView<const FName> BundleName)
```

[Разбор связанной реализации](symbols-0232.md#sym-231635)

<a id="sym-231972"></a>

## FDefaultInstallBundleManager::GetRequestedRemoveContentOnNextInit

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 685 · prototype

```
UE_API TArray<FName> FDefaultInstallBundleManager::GetRequestedRemoveContentOnNextInit() const
```

[Разбор связанной реализации](symbols-0232.md#sym-231636)

<a id="sym-231973"></a>

## FDefaultInstallBundleManager::CancelUpdateContent

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 687 · prototype

```
UE_API void FDefaultInstallBundleManager::CancelUpdateContent(TArrayView<const FName> BundleNames)
```

[Разбор связанной реализации](symbols-0232.md#sym-231638)

<a id="sym-231974"></a>

## FDefaultInstallBundleManager::PauseUpdateContent

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 689 · prototype

```
UE_API void FDefaultInstallBundleManager::PauseUpdateContent(TArrayView<const FName> BundleNames)
```

[Разбор связанной реализации](symbols-0232.md#sym-231641)

<a id="sym-231975"></a>

## FDefaultInstallBundleManager::ResumeUpdateContent

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 691 · prototype

```
UE_API void FDefaultInstallBundleManager::ResumeUpdateContent(TArrayView<const FName> BundleNames)
```

[Разбор связанной реализации](symbols-0232.md#sym-231642)

<a id="sym-231976"></a>

## FDefaultInstallBundleManager::RequestPausedBundleCallback

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 693 · prototype

```
UE_API void FDefaultInstallBundleManager::RequestPausedBundleCallback()
```

[Разбор связанной реализации](symbols-0232.md#sym-231643)

<a id="sym-231977"></a>

## FDefaultInstallBundleManager::GetBundleProgress

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 695 · prototype

```
UE_API TOptional<FInstallBundleProgress> FDefaultInstallBundleManager::GetBundleProgress(FName BundleName) const
```

[Разбор связанной реализации](symbols-0232.md#sym-231644)

<a id="sym-231978"></a>

## FDefaultInstallBundleManager::GetModifyableContentRequestFlags

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 697 · prototype

```
UE_API EInstallBundleRequestFlags FDefaultInstallBundleManager::GetModifyableContentRequestFlags() const
```

[Разбор связанной реализации](symbols-0232.md#sym-231652)

<a id="sym-231979"></a>

## FDefaultInstallBundleManager::UpdateContentRequestFlags

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 698 · prototype

```
UE_API void FDefaultInstallBundleManager::UpdateContentRequestFlags(TArrayView<const FName> BundleNames,EInstallBundleRequestFlags AddFlags,EInstallBundleRequestFlags RemoveFlags)
```

[Разбор связанной реализации](symbols-0232.md#sym-231653)

<a id="sym-231980"></a>

## FDefaultInstallBundleManager::SetCellularPreference

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 699 · prototype

```
UE_API void FDefaultInstallBundleManager::SetCellularPreference(int32 Value)
```

[Разбор связанной реализации](symbols-0232.md#sym-231654)

<a id="sym-231981"></a>

## FDefaultInstallBundleManager::SetLimitedDataPreference

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 700 · prototype

```
UE_API void FDefaultInstallBundleManager::SetLimitedDataPreference(int32 Value)
```

[Разбор связанной реализации](symbols-0232.md#sym-231655)

<a id="sym-231982"></a>

## FDefaultInstallBundleManager::SetCacheSize

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 702 · prototype

```
UE_API void FDefaultInstallBundleManager::SetCacheSize(FName CacheName,uint64 CacheSize)
```

[Разбор связанной реализации](symbols-0232.md#sym-231656)

<a id="sym-231983"></a>

## FDefaultInstallBundleManager::StartPatchCheck

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 704 · prototype

```
UE_API void FDefaultInstallBundleManager::StartPatchCheck()
```

[Разбор связанной реализации](symbols-0232.md#sym-231657)

<a id="sym-231984"></a>

## FDefaultInstallBundleManager::AddEnvironmentWantsPatchCheckBackCompatDelegate

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 705 · prototype

```
UE_API void FDefaultInstallBundleManager::AddEnvironmentWantsPatchCheckBackCompatDelegate(FName Tag,FInstallBundleManagerEnvironmentWantsPatchCheck Delegate)
```

[Разбор связанной реализации](symbols-0232.md#sym-231658)

<a id="sym-231985"></a>

## FDefaultInstallBundleManager::RemoveEnvironmentWantsPatchCheckBackCompatDelegate

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 706 · prototype

```
UE_API void FDefaultInstallBundleManager::RemoveEnvironmentWantsPatchCheckBackCompatDelegate(FName Tag)
```

[Разбор связанной реализации](symbols-0232.md#sym-231659)

<a id="sym-231986"></a>

## FDefaultInstallBundleManager::SupportsEarlyStartupPatching

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 707 · prototype

```
UE_API bool FDefaultInstallBundleManager::SupportsEarlyStartupPatching() const
```

[Разбор связанной реализации](symbols-0232.md#sym-231660)

<a id="sym-231987"></a>

## FDefaultInstallBundleManager::IsNullInterface

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 709 · prototype

```
UE_API bool FDefaultInstallBundleManager::IsNullInterface() const
```

[Разбор связанной реализации](symbols-0232.md#sym-231661)

<a id="sym-231988"></a>

## FDefaultInstallBundleManager::SetErrorSimulationCommands

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 711 · prototype

```
UE_API void FDefaultInstallBundleManager::SetErrorSimulationCommands(const FString & CommandLine)
```

[Разбор связанной реализации](symbols-0232.md#sym-231662)

<a id="sym-231989"></a>

## FDefaultInstallBundleManager::SetCommandLineOverrides

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 714 · prototype

```
UE_API void FDefaultInstallBundleManager::SetCommandLineOverrides(const FString & CommandLine)
```

[Разбор связанной реализации](symbols-0232.md#sym-231663)

Комментарий исходника

```
For overrides that we need to handle even when in a shipping build
```

<a id="sym-231990"></a>

## FDefaultInstallBundleManager::GetAnalyticsProvider

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 716 · prototype

```
UE_API TSharedPtr<IAnalyticsProviderET> FDefaultInstallBundleManager::GetAnalyticsProvider() const
```

[Разбор связанной реализации](symbols-0232.md#sym-231664)

<a id="sym-231991"></a>

## FDefaultInstallBundleManager::StartSessionPersistentStatTracking

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 718 · prototype

```
UE_API void FDefaultInstallBundleManager::StartSessionPersistentStatTracking(const FString & SessionName,const TArray<FName> & RequiredBundles=TArray<FName> (),const FString & ExpectedAnalyticsID=FString (),bool bForceResetStatData=false,const FInstallBundleCombinedContentState * State=nullptr)
```

[Разбор связанной реализации](symbols-0232.md#sym-231645)

<a id="sym-231992"></a>

## FDefaultInstallBundleManager::StopSessionPersistentStatTracking

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 719 · prototype

```
UE_API void FDefaultInstallBundleManager::StopSessionPersistentStatTracking(const FString & SessionName)
```

[Разбор связанной реализации](symbols-0232.md#sym-231646)

<a id="sym-231993"></a>

## FDefaultInstallBundleManager::GetDebugText

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 722 · prototype

```
UE_API void FDefaultInstallBundleManager::GetDebugText(TArray<FString> & Output)
```

[Разбор связанной реализации](symbols-0232.md#sym-231648)

<a id="sym-231994"></a>

## FDefaultInstallBundleManager::HasEverUpdatedContent

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 725 · function

```
bool FDefaultInstallBundleManager::HasEverUpdatedContent() const
```

AST · строки 725–725

```
725 Возвращает bHasEverUpdatedContent
```

<a id="sym-231995"></a>

## FDefaultInstallBundleManager::StartBundlePersistentStatTracking

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 729 · prototype

```
UE_API void FDefaultInstallBundleManager::StartBundlePersistentStatTracking(TSharedRef<FContentRequest> ContentRequest,const FString & ExpectedAnalyticsID=FString (),bool bForceResetStatData=false)
```

[Разбор связанной реализации](symbols-0232.md#sym-231647)

Комментарий исходника

```
Special version of these to wrap our calls to PersistentStats
```

<a id="sym-231996"></a>

## FDefaultInstallBundleManager::StopBundlePersistentStatTracking

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 730 · prototype

```
UE_API void FDefaultInstallBundleManager::StopBundlePersistentStatTracking(TSharedRef<FContentRequest> ContentRequest)
```

[Разбор связанной реализации](symbols-0232.md#sym-231649)

<a id="sym-231997"></a>

## FDefaultInstallBundleManager::PersistentTimingStatsBegin

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 731 · prototype

```
UE_API void FDefaultInstallBundleManager::PersistentTimingStatsBegin(TSharedRef<FContentRequest> ContentRequest,InstallBundleUtil::PersistentStats::ETimingStatNames TimerStatName)
```

[Разбор связанной реализации](symbols-0232.md#sym-231650)

<a id="sym-231998"></a>

## FDefaultInstallBundleManager::PersistentTimingStatsEnd

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 732 · prototype

```
UE_API void FDefaultInstallBundleManager::PersistentTimingStatsEnd(TSharedRef<FContentRequest> ContentRequest,InstallBundleUtil::PersistentStats::ETimingStatNames TimerStatName)
```

[Разбор связанной реализации](symbols-0232.md#sym-231651)

<a id="sym-231999"></a>

## FDefaultInstallBundleManager::GetEnabledBundleSourcesForRequest

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 734 · prototype

```
UE_API TArray<TSharedPtr<IInstallBundleSource>> FDefaultInstallBundleManager::GetEnabledBundleSourcesForRequest(FContentRequestRef Request) const
```

[Разбор связанной реализации](symbols-0232.md#sym-231552)

<a id="sym-232000"></a>

## FDefaultInstallBundleManager::GetEnabledBundleSourcesForRequest

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 735 · prototype

```
UE_API TArray<TSharedPtr<IInstallBundleSource>> FDefaultInstallBundleManager::GetEnabledBundleSourcesForRequest(const FBundleInfo & BundleInfo) const
```

[Разбор связанной реализации](symbols-0232.md#sym-231553)

