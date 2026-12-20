# Записи 47001–48000

[По модулям](README.md) · [Предыдущий том](symbols-0047.md) · [Следующий том](symbols-0049.md)

<a id="sym-47001"></a>

## SControlRigSnapper::GetEndFrameToSnapText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.cpp, строка 378 · function

```
FText SControlRigSnapper::GetEndFrameToSnapText()
```

AST · строки 378–387

```
380 Объявляет — FText Value;
381 Объявляет — TWeakPtr<ISequencer> Sequencer = Snapper.GetSequencer();
382 Если (Sequencer.IsValid() && Sequencer.Pin()->GetFocusedMovieSceneSequence())
384   Записывает в Value значение FText::FromString(Sequencer.Pin()->GetNumericTypeInterface()->ToString(EndFrame.Value))
386 Возвращает Value
```

<a id="sym-47002"></a>

## SControlRigSnapper::ClearActors

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.cpp, строка 389 · function

```
void SControlRigSnapper::ClearActors()
```

AST · строки 389–393

```
391 Вызывает ActorToSnap.Clear()
392 Вызывает ParentToSnap.Clear()
```

<a id="sym-47003"></a>

## SControlRigSnapper::SetStartEndFrames

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.cpp, строка 395 · function

```
void SControlRigSnapper::SetStartEndFrames()
```

AST · строки 395–406

```
397 Объявляет — TWeakPtr<ISequencer> Sequencer = Snapper.GetSequencer();
398 Если (Sequencer.IsValid() && Sequencer.Pin()->GetFocusedMovieSceneSequence())
400   Объявляет — UMovieScene* MovieScene = Sequencer.Pin()->GetFocusedMovieSceneSequence()->GetMovieScene();
401   Объявляет — TOptional<TRange<FFrameNumber>> OptionalRange = Sequencer.Pin()->GetSubSequenceRange();
402   Записывает в StartFrame значение OptionalRange.IsSet() ? OptionalRange.GetValue().GetLowerBoundValue() : MovieScene->GetPlaybackRange().GetLowerBoundValue()
403   Записывает в EndFrame значение OptionalRange.IsSet() ? OptionalRange.GetValue().GetUpperBoundValue() : MovieScene->GetPlaybackRange().GetUpperBoundValue()
```

<a id="sym-47004"></a>

## SControlRigSnapper::GetSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.cpp, строка 408 · function

```
FControlRigSnapperSelection SControlRigSnapper::GetSelection(bool bGetAll)
```

AST · строки 408–477

```
410 Объявляет — FControlRigSnapperSelection Selection;
411 Объявляет — TArray<UControlRig*> ControlRigs;
412 Вызывает GetControlRigs(ControlRigs)
413 Перебор — for (UControlRig* ControlRig : ControlRigs)
415   Если (ControlRig)
417     Если (const URigHierarchy* Hierarchy = ControlRig->GetHierarchy())
419       Объявляет — TArray<FName> SelectedControls = ControlRig->CurrentControlSelection();
420       Если (SelectedControls.Num() > 0)
422         Объявляет — FControlRigForWorldTransforms ControlRigAndSelection;
423         Записывает в ControlRigAndSelection.ControlRig значение ControlRig
424         Если (bGetAll == false)
427           Перебор — for (const FName& ControlName : SelectedControls)
429             Если (const FRigControlElement* ControlElement = Hierarchy->Find<FRigControlElement>(FRigElementKey(ControlName, ERigElementType::Control)))
431               Если (ControlElement->Settings.SupportsShape())
433                 Вызывает ControlRigAndSelection.ControlNames.Add(ControlName)
434                 Выходит из ближайшего цикла или switch — break;
438           Вызывает Selection.ControlRigs.Add(ControlRigAndSelection)
439           Возвращает Selection
441         Иначе
443           Перебор — for (const FName& ControlName : SelectedControls)
445             Если (const FRigControlElement* ControlElement = Hierarchy->Find<FRigControlElement>(FRigElementKey(ControlName, ERigElementType::Control)))
447               Если (ControlElement->Settings.SupportsShape())
449                 Вызывает ControlRigAndSelection.ControlNames.Add(ControlName)
453           Вызывает Selection.ControlRigs.Add(ControlRigAndSelection)
460 Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
461 Цикл — for (FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
463   Объявляет — AActor* Actor = Cast<AActor>(*Iter);
464   Если (Actor)
466     Объявляет — FActorForWorldTransforms ActorSelection;
467     Записывает в ActorSelection.Actor значение Actor
468     Вызывает Selection.Actors.Add(ActorSelection)
469     Если (bGetAll == false)
471       Вызывает ActorParentPicked(ActorSelection)
472       Возвращает Selection
476 Возвращает Selection
```

<a id="sym-47005"></a>

## SControlRigSnapper::GetControlRigs

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.cpp, строка 479 · function

```
void SControlRigSnapper::GetControlRigs(TArray<UControlRig * > & OutControlRigs) const
```

AST · строки 479–493

```
481 Вызывает OutControlRigs.SetNum(0)
482 Если (FControlRigEditMode* EditMode = static_cast<FControlRigEditMode*>(GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName)))
484   Объявляет — TArrayView<TWeakObjectPtr<UControlRig>> ControlRigPtrs = EditMode->GetControlRigs();
485   Перебор — for (TWeakObjectPtr<UControlRig>& ControlRigPtr : ControlRigPtrs)
487     Если (UControlRig* ControlRig = ControlRigPtr.Get())
489       Вызывает OutControlRigs.Add(ControlRig)
```

<a id="sym-47006"></a>

## SControlRigSnapper::ActorParentSocketPicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.cpp, строка 496 · function

```
void SControlRigSnapper::ActorParentSocketPicked(const FName SocketPicked,FActorForWorldTransforms Selection)
```

AST · строки 496–502

```
498 Вызывает ParentToSnap.Actors.SetNum(0)
499 Записывает в Selection.SocketName значение SocketPicked
500 Вызывает ParentToSnap.Actors.Add(Selection)
```

<a id="sym-47007"></a>

## SControlRigSnapper::ActorParentPicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.cpp, строка 504 · function

```
void SControlRigSnapper::ActorParentPicked(FActorForWorldTransforms Selection)
```

AST · строки 504–551

```
506 Объявляет — TArray<USceneComponent*> ComponentsWithSockets;
507 Если (Selection.Actor.IsValid())
509   Объявляет — TInlineComponentArray<USceneComponent*> Components(Selection.Actor.Get());
511   Перебор — for (USceneComponent* Component : Components)
513     Если (Component->HasAnySockets())
515       Вызывает ComponentsWithSockets.Add(Component)
520 Если (ComponentsWithSockets.Num() == 0)
522   Вызывает FSlateApplication::Get().DismissAllMenus()
523   Вызывает ActorParentSocketPicked(NAME_None, Selection)
524   Завершает вызов без значения
527 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
528 Объявляет — TSharedPtr< ILevelEditor > LevelEditor = LevelEditorModule.GetFirstLevelEditor();
530 Объявляет — TSharedPtr<SWidget> MenuWidget;
531 Если (ComponentsWithSockets.Num() > 1)
533   Записывает в MenuWidget значение SNew(SComponentPickerPopup) .Actor(Selection.Actor.Get()) .OnComponentChosen(this, &SControlRigSnapper::ActorParentComponentPicked,Selection)
539   Вызывает FSlateApplication::Get().PushMenu( LevelEditor.ToSharedRef(), FWidgetPath(), MenuWidget.ToSharedRef(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
547 Иначе
549   Вызывает ActorParentComponentPicked(ComponentsWithSockets[0]->GetFName(),Selection)
```

<a id="sym-47008"></a>

## SControlRigSnapper::ActorParentComponentPicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.cpp, строка 554 · function

```
void SControlRigSnapper::ActorParentComponentPicked(FName ComponentName,FActorForWorldTransforms Selection)
```

AST · строки 554–595

```
556 Объявляет — USceneComponent* ComponentWithSockets = nullptr;
557 Если (Selection.Actor.IsValid())
559   Объявляет — AActor* Actor = Selection.Actor.Get();
560   Объявляет — TInlineComponentArray<USceneComponent*> Components(Actor);
562   Перебор — for (USceneComponent* Component : Components)
564     Если (Component->GetFName() == ComponentName)
566       Записывает в ComponentWithSockets значение Component
567       Выходит из ближайшего цикла или switch — break;
572 Если (ComponentWithSockets == nullptr)
574   Завершает вызов без значения
576 Записывает в Selection.Component значение ComponentWithSockets
577 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
578 Объявляет — TSharedPtr< ILevelEditor > LevelEditor = LevelEditorModule.GetFirstLevelEditor();
580 Объявляет — TSharedPtr<SWidget> MenuWidget;
582 Записывает в MenuWidget значение SNew(SSocketChooserPopup) .SceneComponent(ComponentWithSockets) .OnSocketChosen(this, &SControlRigSnapper::ActorParentSocketPicked, Selection)
588 Вызывает FSlateApplication::Get().PushMenu( LevelEditor.ToSharedRef(), FWidgetPath(), MenuWidget.ToSharedRef(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
```

<a id="sym-47009"></a>

## SControlRigSnapper::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.h, строка 24 · function

```
SControlRigSnapper::SLATE_BEGIN_ARGS(SControlRigSnapper)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-47010"></a>

## SControlRigSnapper::~SControlRigSnapper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.h, строка 27 · prototype

```
SLATE_END_ARGS () SControlRigSnapper::~SControlRigSnapper()
```

Реализация для этой записи пока не установлена.

<a id="sym-47011"></a>

## SControlRigSnapper::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.h, строка 29 · prototype

```
void SControlRigSnapper::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0047.md#sym-46984)

<a id="sym-47012"></a>

## SControlRigSnapper::GetControlRigs

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.h, строка 34 · prototype

```
void SControlRigSnapper::GetControlRigs(TArray<UControlRig * > & OutControlRigs) const
```

[Разбор связанной реализации](symbols-0048.md#sym-47005)

<a id="sym-47013"></a>

## SControlRigSnapper::ActorParentPicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.h, строка 39 · prototype

```
void SControlRigSnapper::ActorParentPicked(FActorForWorldTransforms Selection)
```

[Разбор связанной реализации](symbols-0048.md#sym-47007)

Комментарий исходника

```
Delegates and Helpers
```

<a id="sym-47014"></a>

## SControlRigSnapper::ActorParentSocketPicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.h, строка 40 · prototype

```
void SControlRigSnapper::ActorParentSocketPicked(const FName SocketName,FActorForWorldTransforms Selection)
```

[Разбор связанной реализации](symbols-0048.md#sym-47006)

<a id="sym-47015"></a>

## SControlRigSnapper::ActorParentComponentPicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.h, строка 41 · prototype

```
void SControlRigSnapper::ActorParentComponentPicked(FName ComponentName,FActorForWorldTransforms Selection)
```

[Разбор связанной реализации](symbols-0048.md#sym-47008)

<a id="sym-47016"></a>

## SControlRigSnapper::OnActivateSequenceChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.h, строка 42 · prototype

```
void SControlRigSnapper::OnActivateSequenceChanged(FMovieSceneSequenceIDRef ID)
```

[Разбор связанной реализации](symbols-0047.md#sym-46992)

<a id="sym-47017"></a>

## SControlRigSnapper::OnActorToSnapClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.h, строка 44 · prototype

```
FReply SControlRigSnapper::OnActorToSnapClicked()
```

[Разбор связанной реализации](symbols-0047.md#sym-46993)

<a id="sym-47018"></a>

## SControlRigSnapper::OnParentToSnapToClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.h, строка 45 · prototype

```
FReply SControlRigSnapper::OnParentToSnapToClicked()
```

[Разбор связанной реализации](symbols-0047.md#sym-46994)

<a id="sym-47019"></a>

## SControlRigSnapper::GetActorToSnapText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.h, строка 46 · prototype

```
FText SControlRigSnapper::GetActorToSnapText()
```

[Разбор связанной реализации](symbols-0047.md#sym-46995)

<a id="sym-47020"></a>

## SControlRigSnapper::GetParentToSnapText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.h, строка 47 · prototype

```
FText SControlRigSnapper::GetParentToSnapText()
```

[Разбор связанной реализации](symbols-0047.md#sym-46996)

<a id="sym-47021"></a>

## SControlRigSnapper::OnStartFrameClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.h, строка 49 · prototype

```
FReply SControlRigSnapper::OnStartFrameClicked()
```

[Разбор связанной реализации](symbols-0047.md#sym-46997)

<a id="sym-47022"></a>

## SControlRigSnapper::OnEndFrameClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.h, строка 50 · prototype

```
FReply SControlRigSnapper::OnEndFrameClicked()
```

[Разбор связанной реализации](symbols-0047.md#sym-46998)

<a id="sym-47023"></a>

## SControlRigSnapper::GetStartFrameToSnapText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.h, строка 51 · prototype

```
FText SControlRigSnapper::GetStartFrameToSnapText()
```

[Разбор связанной реализации](symbols-0047.md#sym-47000)

<a id="sym-47024"></a>

## SControlRigSnapper::GetEndFrameToSnapText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.h, строка 52 · prototype

```
FText SControlRigSnapper::GetEndFrameToSnapText()
```

[Разбор связанной реализации](symbols-0048.md#sym-47001)

<a id="sym-47025"></a>

## SControlRigSnapper::ClearActors

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.h, строка 54 · prototype

```
void SControlRigSnapper::ClearActors()
```

[Разбор связанной реализации](symbols-0048.md#sym-47002)

<a id="sym-47026"></a>

## SControlRigSnapper::SetStartEndFrames

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.h, строка 55 · prototype

```
void SControlRigSnapper::SetStartEndFrames()
```

[Разбор связанной реализации](symbols-0048.md#sym-47003)

<a id="sym-47027"></a>

## SControlRigSnapper::OnSnapAnimationClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.h, строка 56 · prototype

```
FReply SControlRigSnapper::OnSnapAnimationClicked()
```

[Разбор связанной реализации](symbols-0047.md#sym-46999)

<a id="sym-47028"></a>

## SControlRigSnapper::GetSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigSnapper.h, строка 58 · prototype

```
FControlRigSnapperSelection SControlRigSnapper::GetSelection(bool bGetAll)
```

[Разбор связанной реализации](symbols-0048.md#sym-47004)

<a id="sym-47029"></a>

## SControlRigUpdatePoseDialog::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigUpdatePose.cpp, строка 20 · function

```
SControlRigUpdatePoseDialog::SLATE_BEGIN_ARGS(SControlRigUpdatePoseDialog)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-47030"></a>

## SControlRigUpdatePoseDialog::~SControlRigUpdatePoseDialog

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigUpdatePose.cpp, строка 22 · function

```
SLATE_END_ARGS () SControlRigUpdatePoseDialog::~SControlRigUpdatePoseDialog()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-47031"></a>

## SControlRigUpdatePoseDialog::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigUpdatePose.cpp, строка 26 · function

```
void SControlRigUpdatePoseDialog::Construct(const FArguments & InArgs)
```

AST · строки 26–70

```
29 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .Padding(5.f) [ SNew(STextBlock) .Text(NSLOCTEXT("ControlRig", "UpdatePoseWithSelectedControls", "Update Pose With Selected Controls?")) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .Padding(5.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .Padding(10) [ SNew(SButton) .ContentPadding(FMargin(10, 5)) .Text(NSLOCTEXT("ControlRig", "Yes", "Yes")) .OnClicked(this, &SControlRigUpdatePoseDialog::UpdatePose) .IsEnabled(this, &SControlRigUpdatePoseDialog::CanUpdatePose) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .Padding(10) [ SNew(SButton) .ContentPadding(FMargin(10, 5)) .Text(NSLOCTEXT("ControlRig", "No", "No")) .OnClicked(this, &SControlRigUpdatePoseDialog::CancelUpdatePose) ] ] ]
```

<a id="sym-47032"></a>

## SControlRigUpdatePoseDialog::SetPose

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigUpdatePose.cpp, строка 72 · function

```
void SControlRigUpdatePoseDialog::SetPose(UControlRigPoseAsset * InPoseAsset)
```

Выполняет присваивание PoseAsset из InPoseAsset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 72–75

```
74 Записывает в PoseAsset значение InPoseAsset
```

<a id="sym-47033"></a>

## SControlRigUpdatePoseDialog::CanUpdatePose

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigUpdatePose.cpp, строка 79 · function

```
bool SControlRigUpdatePoseDialog::CanUpdatePose() const
```

AST · строки 79–90

```
81 Объявляет — FControlRigEditMode* ControlRigEditMode = static_cast<FControlRigEditMode*>(GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName));
82 Если (PoseAsset.IsValid() && ControlRigEditMode)
84   Объявляет — TMap<UControlRig*, TArray<FRigElementKey>> AllSelectedControls;
85   Вызывает ControlRigEditMode->GetAllSelectedControls(AllSelectedControls)
86   Возвращает (AllSelectedControls.Num() > 0)
88 Возвращает false
```

<a id="sym-47034"></a>

## SControlRigUpdatePoseDialog::UpdatePose

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigUpdatePose.cpp, строка 91 · function

```
FReply SControlRigUpdatePoseDialog::UpdatePose()
```

AST · строки 91–118

```
93 Объявляет — TSharedPtr<SWindow> Window = FSlateApplication::Get().FindWidgetWindow(AsShared());
95 Объявляет — FControlRigEditMode* ControlRigEditMode = static_cast<FControlRigEditMode*>(GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName));
96 Если (PoseAsset.IsValid() && ControlRigEditMode)
98   Объявляет — TMap<UControlRig*, TArray<FRigElementKey>> AllSelectedControls;
99   Вызывает ControlRigEditMode->GetAllSelectedControls(AllSelectedControls)
100   Если (AllSelectedControls.Num() == 1)
102     Объявляет — TArray<UControlRig*> ControlRigs;
103     Вызывает AllSelectedControls.GenerateKeyArray(ControlRigs)
104     Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("ControlRig", "UpdatePose", "Update Pose"));
105     Вызывает PoseAsset->Modify()
106     Вызывает PoseAsset->SavePose(ControlRigs[0], false)
108   Иначе
113 Если (Window.IsValid())
115   Вызывает Window->RequestDestroyWindow()
117 Возвращает FReply::Handled()
```

<a id="sym-47035"></a>

## SControlRigUpdatePoseDialog::CancelUpdatePose

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigUpdatePose.cpp, строка 120 · function

```
FReply SControlRigUpdatePoseDialog::CancelUpdatePose()
```

AST · строки 120–128

```
122 Объявляет — TSharedPtr<SWindow> Window = FSlateApplication::Get().FindWidgetWindow(AsShared());
123 Если (Window.IsValid())
125   Вызывает Window->RequestDestroyWindow()
127 Возвращает FReply::Handled()
```

<a id="sym-47036"></a>

## FControlRigUpdatePoseDialog::UpdatePose

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigUpdatePose.cpp, строка 135 · function

```
void FControlRigUpdatePoseDialog::UpdatePose(UControlRigPoseAsset * PoseAsset)
```

AST · строки 135–153

```
137 Объявляет — const FText TitleText = NSLOCTEXT("ControlRig", "UpdateControlRigPose", "Update Control Rig Pose");
140 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(TitleText) .HasCloseButton(true) .SizingRule(ESizingRule::UserSized) .ClientSize(FVector2D(400.0f, 100.0f)) .AutoCenter(EAutoCenter::PreferredWorkArea) .SupportsMinimize(false);
148 Объявляет — TSharedRef<SControlRigUpdatePoseDialog> DialogWidget = SNew(SControlRigUpdatePoseDialog);
149 Вызывает DialogWidget->SetPose(PoseAsset)
150 Вызывает Window->SetContent(DialogWidget)
152 Вызывает FSlateApplication::Get().AddWindow(Window)
```

<a id="sym-47037"></a>

## FControlRigUpdatePoseDialog::UpdatePose

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SControlRigUpdatePose.h, строка 10 · prototype

```
void FControlRigUpdatePoseDialog::UpdatePose(UControlRigPoseAsset * PoseAsset)
```

[Разбор связанной реализации](symbols-0048.md#sym-47036)

<a id="sym-47038"></a>

## SCurveControlListRow::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.cpp, строка 27 · function

```
void SCurveControlListRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 27–37

```
29 Записывает в Item значение InArgs._Item
30 Записывает в OnSetCurveControlValue значение InArgs._OnSetCurveControlValue
31 Записывает в OnGetCurveControlValue значение InArgs._OnGetCurveControlValue
32 Записывает в OnGetFilterText значение InArgs._OnGetFilterText
34 Вызывает check( Item.IsValid() )
36 Вызывает SMultiColumnTableRow< FDisplayedCurveControlInfoPtr >::Construct( FSuperRowType::FArguments(), InOwnerTableView )
```

<a id="sym-47039"></a>

## SCurveControlListRow::GenerateWidgetForColumn

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.cpp, строка 39 · function

```
TSharedRef<SWidget> SCurveControlListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 39–78

```
41 Если ( ColumnName == ColumnId_CurveControlNameLabel )
43   Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(4) .VAlign(VAlign_Center) [ SAssignNew(Item->EditableText, SInlineEditableTextBlock) .ColorAndOpacity(this, &SCurveControlListRow::GetItemTextColor) .IsSelected(this, &SCurveControlListRow::IsSelected) .Text(this, &SCurveControlListRow::GetItemName) .HighlightText(this, &SCurveControlListRow::GetFilterText) ]
58 Иначе
58   Если ( ColumnName == ColumnID_CurveControlValueLabel )
61     Возвращает SNew( SVerticalBox ) + SVerticalBox::Slot() .AutoHeight() .Padding( 0.0f, 1.0f ) .VAlign( VAlign_Center ) [ SNew( SSpinBox<float> ) .Value( this, &SCurveControlListRow::GetValue ) .OnValueChanged( this, &SCurveControlListRow::OnCurveControlValueChanged ) .OnValueCommitted( this, &SCurveControlListRow::OnCurveControlValueValueCommitted ) .IsEnabled(true) ]
77 Возвращает SNullWidget::NullWidget
```

<a id="sym-47040"></a>

## SCurveControlListRow::OnCurveControlValueChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.cpp, строка 80 · function

```
void SCurveControlListRow::OnCurveControlValueChanged(float NewValue)
```

AST · строки 80–85

```
82 Записывает в Item->Value значение NewValue
84 Вызывает OnSetCurveControlValue.ExecuteIfBound(Item->CurveName, NewValue)
```

<a id="sym-47041"></a>

## SCurveControlListRow::OnCurveControlValueValueCommitted

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.cpp, строка 87 · function

```
void SCurveControlListRow::OnCurveControlValueValueCommitted(float NewValue,ETextCommit::Type CommitType)
```

AST · строки 87–93

```
89 Если (CommitType == ETextCommit::OnEnter || CommitType == ETextCommit::OnUserMovedFocus)
91   Вызывает OnCurveControlValueChanged(NewValue)
```

<a id="sym-47042"></a>

## SCurveControlListRow::GetItemName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.cpp, строка 96 · function

```
FText SCurveControlListRow::GetItemName() const
```

Возвращает результат FText::FromName с аргументами Item->CurveName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает FText::FromName(Item->CurveName)
```

<a id="sym-47043"></a>

## SCurveControlListRow::GetFilterText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.cpp, строка 101 · function

```
FText SCurveControlListRow::GetFilterText() const
```

AST · строки 101–111

```
103 Если (OnGetFilterText.IsBound())
105   Возвращает OnGetFilterText.Execute()
107 Иначе
109   Возвращает FText::GetEmpty()
```

<a id="sym-47044"></a>

## SCurveControlListRow::GetItemTextColor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.cpp, строка 113 · function

```
FSlateColor SCurveControlListRow::GetItemTextColor() const
```

AST · строки 113–122

```
116 Если (IsSelected())
118   Возвращает FLinearColor(0, 0, 0)
121 Возвращает FLinearColor(1, 1, 1)
```

<a id="sym-47045"></a>

## SCurveControlListRow::GetValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.cpp, строка 124 · function

```
float SCurveControlListRow::GetValue() const
```

AST · строки 124–132

```
126 Если (OnGetCurveControlValue.IsBound())
128   Возвращает OnGetCurveControlValue.Execute(Item->CurveName)
131 Возвращает 0.f
```

<a id="sym-47046"></a>

## SCurveControlContainer::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.cpp, строка 137 · function

```
void SCurveControlContainer::Construct(const FArguments & InArgs,UControlRig * InControlRig)
```

AST · строки 137–182

```
139 Операция — ChildSlot [ SNew( SVerticalBox ) + SVerticalBox::Slot() .AutoHeight() .Padding(0,2) [ SNew(SHorizontalBox) // Filter entry +SHorizontalBox::Slot() .FillWidth( 1 ) [ SAssignNew( NameFilterBox, SSearchBox ) .SelectAllTextWhenFocused( true ) .OnTextChanged( this, &SCurveControlContainer::OnFilterTextChanged ) .OnTextCommitted( this, &SCurveControlContainer::OnFilterTextCommitted ) ] ] + SVerticalBox::Slot() .FillHeight( 1.0f ) // This is required to make the scrollbar work, as content overflows Slate containers by default [ SAssignNew( CurveControlListView, SCurveControlListType ) .ListItemsSource( &CurveControlList ) .OnGenerateRow( this, &SCurveControlContainer::GenerateCurveControlRow ) .SelectionMode(ESelectionMode::Multi) .OnSelectionChanged( this, &SCurveControlContainer::OnSelectionChanged ) .HeaderRow ( SNew( SHeaderRow ) + SHeaderRow::Column( ColumnId_CurveControlNameLabel ) .FillWidth(1.f) .DefaultLabel( LOCTEXT( "CurveControlNameLabel", "Curve" ) ) + SHeaderRow::Column( ColumnID_CurveControlValueLabel ) .FillWidth(1.f) .DefaultLabel( LOCTEXT( "CurveControlValueLabel", "Value" ) ) ) ] ]
181 Вызывает SetControlRig(InControlRig)
```

<a id="sym-47047"></a>

## SCurveControlContainer::SetControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.cpp, строка 185 · function

```
void SCurveControlContainer::SetControlRig(UControlRig * InControlRig)
```

AST · строки 185–198

```
188 Если (ControlRig.IsValid())
190   Вызывает ControlRig->ControlSelected().RemoveAll(this)
192 Записывает в ControlRig значение InControlRig
193 Если (ControlRig.IsValid())
195   Вызывает ControlRig->ControlSelected().AddRaw(this, &SCurveControlContainer::OnRigElementSelected)
197 Вызывает RefreshCurveList()
```

<a id="sym-47048"></a>

## SCurveControlContainer::~SCurveControlContainer

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.cpp, строка 201 · function

```
SCurveControlContainer::~SCurveControlContainer()
```

AST · строки 201–207

```
203 Если (ControlRig.IsValid())
205   Вызывает ControlRig->ControlSelected().RemoveAll(this)
```

<a id="sym-47049"></a>

## SCurveControlContainer::OnFilterTextChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.cpp, строка 209 · function

```
void SCurveControlContainer::OnFilterTextChanged(const FText & SearchText)
```

AST · строки 209–214

```
211 Записывает в FilterText значение SearchText
213 Вызывает RefreshCurveList()
```

<a id="sym-47050"></a>

## SCurveControlContainer::OnFilterTextCommitted

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.cpp, строка 216 · function

```
void SCurveControlContainer::OnFilterTextCommitted(const FText & SearchText,ETextCommit::Type CommitInfo)
```

Передаёт управление OnFilterTextChanged с аргументами  SearchText . Сам вызов записан как отдельная инструкция.

AST · строки 216–220

```
219 Вызывает OnFilterTextChanged( SearchText )
```

<a id="sym-47051"></a>

## SCurveControlContainer::GenerateCurveControlRow

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.cpp, строка 222 · function

```
TSharedRef<ITableRow> SCurveControlContainer::GenerateCurveControlRow(FDisplayedCurveControlInfoPtr InInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 222–232

```
224 Вызывает check(InInfo.IsValid())
226 Возвращает SNew(SCurveControlListRow, OwnerTable) .Item(InInfo) .OnSetCurveControlValue(this, &SCurveControlContainer::SetCurveValue) .OnGetCurveControlValue(this, &SCurveControlContainer::GetCurveValue) .OnGetFilterText(this, &SCurveControlContainer::GetFilterText)
```

<a id="sym-47052"></a>

## SCurveControlContainer::CreateCurveControlList

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.cpp, строка 235 · function

```
void SCurveControlContainer::CreateCurveControlList(const FString & SearchText)
```

AST · строки 235–291

```
237 Объявляет — URigHierarchy* Hierarchy = GetHierarchy();
238 Если (Hierarchy)
240   Вызывает CurveControlList.Reset()
242   Объявляет — const FString CTRLName(TEXT("CTRL_"));
245   Вызывает Hierarchy->ForEach<FRigCurveElement>([CTRLName, this](FRigCurveElement* CurveElement) -> bool { const FString Name = CurveElement->GetName(); if (Name.Contains(CTRLName)) { const FString CurveString = CurveElement->GetName(); // See if we pass the search filter if (!FilterText.IsEmpty() && !CurveString.Contains(*FilterText.ToString())) { return true; } const TSharedRef<FDisplayedCurveControlInfo> NewItem = FDisplayedCurveControlInfo::Make(CurveElement->GetFName()); CurveControlList.Add(NewItem); } return true; })
266   Операция — struct FSortNamesAlphabetically { bool operator()(const FDisplayedCurveControlInfoPtr& A, const FDisplayedCurveControlInfoPtr& B) const { return (A.Get()->CurveName.Compare(B.Get()->CurveName) < 0); } }
274   Вызывает CurveControlList.Sort(FSortNamesAlphabetically())
276 Вызывает CurveControlListView->RequestListRefresh()
278 Если (Hierarchy)
280   Объявляет — TArray<FRigElementKey> Selection = Hierarchy->GetSelectedKeys(ERigElementType::Control);
282   Перебор — for (const FRigElementKey& SelectedKey : Selection)
284     Если (FRigControlElement* ControlElement = Hierarchy->Find<FRigControlElement>(SelectedKey))
286       Вызывает OnRigElementSelected(ControlRig.Get(), ControlElement, true)
287       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-47053"></a>

## SCurveControlContainer::CreateCurveControlList::__anonc9764f010102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.cpp, строка 246 · function

```
bool SCurveControlContainer::CreateCurveControlList::__anonc9764f010102(FRigCurveElement* CurveElement)
```

Лямбда AST · строки 246–263

```
245 Захват лямбды — [CTRLName, this]
247 Объявляет — const FString Name = CurveElement->GetName();
248 Если (Name.Contains(CTRLName))
250   Объявляет — const FString CurveString = CurveElement->GetName();
253   Если (!FilterText.IsEmpty() && !CurveString.Contains(*FilterText.ToString()))
255     Возвращает true
258   Объявляет — const TSharedRef<FDisplayedCurveControlInfo> NewItem = FDisplayedCurveControlInfo::Make(CurveElement->GetFName());
259   Вызывает CurveControlList.Add(NewItem)
262 Возвращает true
```

<a id="sym-47054"></a>

## SCurveControlContainer::CreateCurveControlList::FSortNamesAlphabetically::operator ()

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.cpp, строка 268 · function

```
bool SCurveControlContainer::CreateCurveControlList::FSortNamesAlphabetically::operator ()(const FDisplayedCurveControlInfoPtr & A,const FDisplayedCurveControlInfoPtr & B) const
```

AST · строки 268–271

```
270 Возвращает (A.Get()->CurveName.Compare(B.Get()->CurveName) < 0)
```

<a id="sym-47055"></a>

## SCurveControlContainer::RefreshCurveList

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.cpp, строка 293 · function

```
void SCurveControlContainer::RefreshCurveList()
```

AST · строки 293–296

```
295 Вызывает CreateCurveControlList(FilterText.ToString())
```

<a id="sym-47056"></a>

## SCurveControlContainer::SetCurveValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.cpp, строка 298 · function

```
void SCurveControlContainer::SetCurveValue(const FName & CurveName,float CurveValue)
```

AST · строки 298–309

```
300 Если (ControlRig.IsValid())
302   Объявляет — FRigControlElement* ControlElement = ControlRig->FindControl(CurveName);
303   Если (ControlElement && ControlElement->Settings.ControlType == ERigControlType::Float)
305     Вызывает ControlRig->SetControlValue<float>(CurveName, CurveValue,true, EControlRigSetKey::Always)
```

<a id="sym-47057"></a>

## SCurveControlContainer::GetCurveValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.cpp, строка 311 · function

```
float SCurveControlContainer::GetCurveValue(const FName & CurveName)
```

AST · строки 311–319

```
313 Объявляет — URigHierarchy* Hierarchy = GetHierarchy();
314 Если (Hierarchy)
316   Возвращает Hierarchy->GetCurveValue(FRigElementKey(CurveName, ERigElementType::Curve))
318 Возвращает 0.f
```

<a id="sym-47058"></a>

## SCurveControlContainer::OnSelectionChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.cpp, строка 321 · function

```
void SCurveControlContainer::OnSelectionChanged(FDisplayedCurveControlInfoPtr Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 321–351

```
323 Если (ControlRig.IsValid())
325   Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("SelectControlTransaction", "Select Control"), !GIsTransacting);
327   Объявляет — URigHierarchy* Hierarchy = GetHierarchy();
328   Объявляет — TArray<FRigElementKey> OldSelection = Hierarchy->GetSelectedKeys();
329   Объявляет — TArray<FRigElementKey> NewSelection;
331   Объявляет — TArray<FDisplayedCurveControlInfoPtr> SelectedItems = CurveControlListView->GetSelectedItems();
332   Перебор — for (const FDisplayedCurveControlInfoPtr& SelectedItem : SelectedItems)
334     Вызывает NewSelection.Add(FRigElementKey(SelectedItem->CurveName, ERigElementType::Curve))
337   Перебор — for (const FRigElementKey& PreviouslySelected : OldSelection)
339     Если (NewSelection.Contains(PreviouslySelected))
341       Переходит к следующей итерации — continue;
343     Вызывает ControlRig->SelectControl(PreviouslySelected.Name, false)
346   Перебор — for (const FRigElementKey& NewlySelected : NewSelection)
348     Вызывает ControlRig->SelectControl(NewlySelected.Name, true)
```

<a id="sym-47059"></a>

## SCurveControlContainer::OnRigElementSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.cpp, строка 352 · function

```
void SCurveControlContainer::OnRigElementSelected(UControlRig * Subject,FRigControlElement * ControlElement,bool bSelected)
```

AST · строки 352–362

```
354 Перебор — for(const FDisplayedCurveControlInfoPtr& Item : CurveControlList)
356   Если (Item->CurveName == ControlElement->GetFName())
358     Вызывает CurveControlListView->SetItemSelection(Item, bSelected)
359     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-47060"></a>

## SCurveControlContainer::GetHierarchy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.cpp, строка 364 · function

```
URigHierarchy * SCurveControlContainer::GetHierarchy() const
```

AST · строки 364–372

```
366 Если (ControlRig.IsValid())
368   Возвращает ControlRig->GetHierarchy()
371 Возвращает nullptr
```

<a id="sym-47061"></a>

## FDisplayedCurveControlInfo::Make

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.h, строка 26 · function

```
TSharedRef<FDisplayedCurveControlInfo> FDisplayedCurveControlInfo::Make(const FName & InCurveName)
```

AST · строки 26–29

```
28 Возвращает MakeShareable(new FDisplayedCurveControlInfo(InCurveName))
```

<a id="sym-47062"></a>

## FDisplayedCurveControlInfo::FDisplayedCurveControlInfo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.h, строка 36 · function

```
FDisplayedCurveControlInfo::FDisplayedCurveControlInfo(const FName & InCurveName)
```

AST · строки 36–39

```
37 Инициализирует — : CurveName(InCurveName) , Value( 0 )
39 Пустое тело функции.
```

<a id="sym-47063"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.h, строка 48 · prototype

```
DECLARE_DELEGATE_TwoParams(FSetCurveControlValue,const FName &,float)
```

Явное объявление · строки 48–48

```
Объявляет одноадресный делегат. Аргументы объявления — (FSetCurveControlValue,const FName &,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-47064"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.h, строка 49 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(float,FGetCurveControlValue,const FName &)
```

Явное объявление · строки 49–49

```
Объявляет одноадресный делегат. Аргументы объявления — (float,FGetCurveControlValue,const FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-47065"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.h, строка 50 · prototype

```
DECLARE_DELEGATE_RetVal(FText &,FGetFilterText)
```

Явное объявление · строки 50–50

```
Объявляет одноадресный делегат. Аргументы объявления — (FText &,FGetFilterText). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-47066"></a>

## SCurveControlListRow::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.h, строка 56 · function

```
SCurveControlListRow::SLATE_BEGIN_ARGS(SCurveControlListRow)
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-47067"></a>

## SCurveControlListRow::SLATE_ARGUMENT

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.h, строка 59 · prototype

```
SCurveControlListRow::SLATE_ARGUMENT(FDisplayedCurveControlInfoPtr,Item)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The item for this row *
```

<a id="sym-47068"></a>

## SCurveControlListRow::GenerateWidgetForColumn

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.h, строка 76 · prototype

```
TSharedRef<SWidget> SCurveControlListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0048.md#sym-47039)

Комментарий исходника

```
Overridden from SMultiColumnTableRow.  Generates a widget for this column of the tree row.
```

<a id="sym-47069"></a>

## SCurveControlListRow::OnCurveControlValueChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.h, строка 88 · prototype

```
void SCurveControlListRow::OnCurveControlValueChanged(float NewValue)
```

[Разбор связанной реализации](symbols-0048.md#sym-47040)

Комментарий исходника

```
Called when the user changes the value of the SSpinBox

@param NewValue - The new number the SSpinBox is set to
this may not work right if the rig is being evaluated
this just overwrite the data when it's written
```

<a id="sym-47070"></a>

## SCurveControlListRow::OnCurveControlValueValueCommitted

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.h, строка 96 · prototype

```
void SCurveControlListRow::OnCurveControlValueValueCommitted(float NewValue,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0048.md#sym-47041)

Комментарий исходника

```
Called when the user types the value and enters

@param NewValue - The new number the SSpinBox is set to
```

<a id="sym-47071"></a>

## SCurveControlListRow::GetValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.h, строка 99 · prototype

```
float SCurveControlListRow::GetValue() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47045)

Комментарий исходника

```
Returns the Value of this curve
```

<a id="sym-47072"></a>

## SCurveControlListRow::GetItemName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.h, строка 101 · prototype

```
FText SCurveControlListRow::GetItemName() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47042)

Комментарий исходника

```
Returns name of this curve
```

<a id="sym-47073"></a>

## SCurveControlListRow::GetFilterText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.h, строка 103 · prototype

```
FText SCurveControlListRow::GetFilterText() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47043)

Комментарий исходника

```
Get text we are filtering for
```

<a id="sym-47074"></a>

## SCurveControlListRow::GetItemTextColor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.h, строка 105 · prototype

```
FSlateColor SCurveControlListRow::GetItemTextColor() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47044)

Комментарий исходника

```
Return color for text of item
```

<a id="sym-47075"></a>

## SCurveControlContainer::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.h, строка 121 · function

```
SCurveControlContainer::SLATE_BEGIN_ARGS(SCurveControlContainer)
```

AST · строки 121–122

```
122 Пустое тело функции.
```

<a id="sym-47076"></a>

## SCurveControlContainer::SLATE_END_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.h, строка 124 · prototype

```
SCurveControlContainer::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-47077"></a>

## SCurveControlContainer::~SCurveControlContainer

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.h, строка 138 · prototype

```
SCurveControlContainer::~SCurveControlContainer()
```

[Разбор связанной реализации](symbols-0048.md#sym-47048)

Комментарий исходника

```
Destructor - resets the animation curve
```

<a id="sym-47078"></a>

## SCurveControlContainer::OnFilterTextChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.h, строка 146 · prototype

```
void SCurveControlContainer::OnFilterTextChanged(const FText & SearchText)
```

[Разбор связанной реализации](symbols-0048.md#sym-47049)

Комментарий исходника

```
Filters the SListView when the user changes the search text box (NameFilterBox)

@param SearchText - The text the user has typed
```

<a id="sym-47079"></a>

## SCurveControlContainer::OnFilterTextCommitted

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.h, строка 157 · prototype

```
void SCurveControlContainer::OnFilterTextCommitted(const FText & SearchText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0048.md#sym-47050)

Комментарий исходника

```
Filters the SListView when the user hits enter or clears the search box
Simply calls OnFilterTextChanged

@param SearchText - The text the user has typed
@param CommitInfo - Not used
```

<a id="sym-47080"></a>

## SCurveControlContainer::GenerateCurveControlRow

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.h, строка 167 · prototype

```
TSharedRef<ITableRow> SCurveControlContainer::GenerateCurveControlRow(FDisplayedCurveControlInfoPtr InInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0048.md#sym-47051)

Комментарий исходника

```
Create a widget for an entry in the tree from an info

@param InInfo - Shared pointer to the morph target we're generating a row for
@param OwnerTable - The table that owns this row

@return A new Slate widget, containing the UI for this row
```

<a id="sym-47081"></a>

## SCurveControlContainer::GetFilterText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.h, строка 173 · function

```
FText & SCurveControlContainer::GetFilterText()
```

Границы Ctags · строки 173–173

```
173 Возвращает FilterText
```

<a id="sym-47082"></a>

## SCurveControlContainer::RefreshCurveList

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.h, строка 175 · prototype

```
void SCurveControlContainer::RefreshCurveList()
```

[Разбор связанной реализации](symbols-0048.md#sym-47055)

<a id="sym-47083"></a>

## SCurveControlContainer::SetControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.h, строка 176 · prototype

```
void SCurveControlContainer::SetControlRig(UControlRig * InControlRig)
```

[Разбор связанной реализации](symbols-0048.md#sym-47047)

<a id="sym-47084"></a>

## SCurveControlContainer::CreateCurveControlList

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.h, строка 185 · prototype

```
void SCurveControlContainer::CreateCurveControlList(const FString & SearchText=FString ())
```

[Разбор связанной реализации](symbols-0048.md#sym-47052)

Комментарий исходника

```
Clears and rebuilds the table, according to an optional search string

@param SearchText - Optional search string
```

<a id="sym-47085"></a>

## SCurveControlContainer::SetCurveValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.h, строка 188 · prototype

```
void SCurveControlContainer::SetCurveValue(const FName & CurveName,float CurveValue)
```

[Разбор связанной реализации](symbols-0048.md#sym-47056)

Комментарий исходника

```
delegate for changing info
```

<a id="sym-47086"></a>

## SCurveControlContainer::GetCurveValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.h, строка 189 · prototype

```
float SCurveControlContainer::GetCurveValue(const FName & CurveName)
```

[Разбор связанной реализации](symbols-0048.md#sym-47057)

<a id="sym-47087"></a>

## SCurveControlContainer::OnSelectionChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.h, строка 191 · prototype

```
void SCurveControlContainer::OnSelectionChanged(FDisplayedCurveControlInfoPtr Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0048.md#sym-47058)

<a id="sym-47088"></a>

## SCurveControlContainer::OnRigElementSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.h, строка 193 · prototype

```
void SCurveControlContainer::OnRigElementSelected(UControlRig * Subject,FRigControlElement * ControlElement,bool bSelected)
```

[Разбор связанной реализации](symbols-0048.md#sym-47059)

<a id="sym-47089"></a>

## SCurveControlContainer::GetHierarchy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SCurveControlContainer.h, строка 213 · prototype

```
URigHierarchy * SCurveControlContainer::GetHierarchy() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47060)

<a id="sym-47090"></a>

## SEditorUserWidgetHost::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SEditorUserWidgetHost.cpp, строка 6 · function

```
void SEditorUserWidgetHost::Construct(const FArguments & InArgs,UWorld * InWorld)
```

AST · строки 6–15

```
8 Вызывает check(InWorld)
9 Записывает в World значение InWorld
11 Операция — ChildSlot [ SNullWidget::NullWidget ]
```

<a id="sym-47091"></a>

## SEditorUserWidgetHost::AddReferencedObjects

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SEditorUserWidgetHost.cpp, строка 17 · function

```
void SEditorUserWidgetHost::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-47092"></a>

## SEditorUserWidgetHost::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SEditorUserWidgetHost.h, строка 12 · function

```
SEditorUserWidgetHost::SLATE_BEGIN_ARGS(SEditorUserWidgetHost)
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-47093"></a>

## SEditorUserWidgetHost::SLATE_END_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SEditorUserWidgetHost.h, строка 14 · prototype

```
SEditorUserWidgetHost::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-47094"></a>

## SEditorUserWidgetHost::AddReferencedObjects

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SEditorUserWidgetHost.h, строка 19 · prototype

```
void SEditorUserWidgetHost::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0048.md#sym-47091)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-47095"></a>

## SEditorUserWidgetHost::GetReferencerName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/SEditorUserWidgetHost.h, строка 20 · function

```
FString SEditorUserWidgetHost::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SEditorUserWidgetHost". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает TEXT("SEditorUserWidgetHost")
```

<a id="sym-47096"></a>

## FControlRigUIRestoreStates::FControlRigUIRestoreStates

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Settings/ControlRigUIRestoreStates.h, строка 42 · function

```
FControlRigUIRestoreStates::FControlRigUIRestoreStates()
```

AST · строки 42–45

```
43 Инициализирует — : SelectionSetOverlayState(FToolWidget_DragBoxPosition(FVector2f(20.f, 30.f), HAlign_Right, VAlign_Top), false) , TweenOverlayState(FToolWidget_DragBoxPosition(FVector2f(20.f, 30.f), HAlign_Right, VAlign_Bottom), false)
45 Пустое тело функции.
```

<a id="sym-47097"></a>

## UE::ControlRigEditor::FControlRigObjectSelection::Setup

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/ControlRigObjectSelection.cpp, строка 18 · function

```
bool UE::ControlRigEditor::FControlRigObjectSelection::Setup(const TWeakPtr<ISequencer> & InSequencer,const TWeakPtr<FControlRigEditMode> & InEditMode)
```

AST · строки 18–23

```
20 Вызывает ChannelsArray.Reset()
21 Объявляет — const TArray<UControlRig*> ControlRigs = GetControlRigs(InEditMode);
22 Возвращает Setup(ControlRigs, InSequencer)
```

<a id="sym-47098"></a>

## UE::ControlRigEditor::FControlRigObjectSelection::Setup

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/ControlRigObjectSelection.cpp, строка 25 · function

```
bool UE::ControlRigEditor::FControlRigObjectSelection::Setup(const TArray<UControlRig * > & SelectedControlRigs,const TWeakPtr<ISequencer> & InSequencer)
```

AST · строки 25–221

```
27 Объявляет — using namespace UE::AIE;
28 Вызывает ChannelsArray.Reset()
29 Если (InSequencer.IsValid() == false)
31   Возвращает false
33 Объявляет — ISequencer* Sequencer = InSequencer.Pin().Get();
35 Объявляет — const FQualifiedFrameTime CurrentTime = Sequencer->GetLocalTime();
36 Объявляет — const UMovieScene* MovieScene = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene();
39 Объявляет — TArray<FGuid> SelectedGuids;
40 Записывает в SelectedGuids значение FSequencerSelected::GetSelectedOutlinerGuids(Sequencer)
43 Объявляет — TArray<UMovieSceneControlRigParameterSection*> HandledSections;
44 Объявляет — auto SetupControlRigTrackChannels = [this, &CurrentTime, &HandledSections](const UMovieSceneControlRigParameterTrack* Track) { check(Track); for (UMovieSceneSection* MovieSection : Track->GetAllSections()) { UMovieSceneControlRigParameterSection* Section = Cast<UMovieSceneControlRigParameterSection>(MovieSection); if (Section && Section->IsActive() && Section->GetRange().Contains(CurrentTime.Time.GetFrame()) && !HandledSections.Contains(Section)) { HandledSections.Add(Section); UControlRig* ControlRig = Track->GetControlRig(); TArray<FRigControlElement*> CurrentControls; ControlRig->GetControlsInOrder(CurrentControls); FMovieSceneChannelProxy& ChannelProxy = Section->GetChannelProxy(); TArrayView<FMovieSceneFloatChannel*> Channels = ChannelProxy.GetChannels<FMovieSceneFloatChannel>(); //reuse these arrays TArray<FFrameNumber> KeyTimes; TArray<FKeyHandle> Handles; for (const FRigControlElement* ControlElement : CurrentControls) { if (ControlRig->GetHierarchy()->IsAnimatable(ControlElement) && ControlRig->IsControlSelected(ControlElement->GetFName())) { FControlRigObjectSelection::FObjectChannels ObjectChannels; ObjectChannels.Section = Section; KeyTimes.SetNum(0); Handles.SetNum(0); const FChannelMapInfo* pChannelIndex = Section->ControlChannelMap.Find(ControlElement->GetFName()); if (pChannelIndex == nullptr) { continue; } const int32 NumChannels = [&ControlElement]() { switch (ControlElement->Settings.ControlType) { case ERigControlType::Float: case ERigControlType::ScaleFloat: { return 1; } case ERigControlType::Vector2D: { return 2; } case ERigControlType::Position: case ERigControlType::Scale: case ERigControlType::Rotator: { return 3; } case ERigControlType::TransformNoScale: { return 6; } case ERigControlType::Transform: case ERigControlType::EulerTransform: { return 9; } default: return 0; } }(); int32 BoundIndex = 0; int32 NumValidChannels = 0; ObjectChannels.KeyBounds.SetNum(NumChannels); for (int32 ChannelIdx = pChannelIndex->ChannelIndex; ChannelIdx < (pChannelIndex->ChannelIndex + NumChannels); ++ChannelIdx) { FMovieSceneFloatChannel* Channel = Channels[ChannelIdx]; SetupChannel(CurrentTime.Time.GetFrame(), KeyTimes, Handles, Channel, nullptr, ObjectChannels.KeyBounds[BoundIndex]); if (ObjectChannels.KeyBounds[BoundIndex].bValid) { ++NumValidChannels; } ++BoundIndex; } if (NumValidChannels > 0) { ChannelsArray.Add(ObjectChannels); } } } } } };
134 Объявляет — const TArray<FMovieSceneBinding>& Bindings = MovieScene->GetBindings();
135 Перебор — for (const FMovieSceneBinding& Binding : Bindings)
137   Если (SelectedGuids.Num() > 0 && SelectedGuids.Contains(Binding.GetObjectGuid()))
139     Объявляет — const TArray<UMovieSceneTrack*>& Tracks = Binding.GetTracks();
140     Перебор — for (const UMovieSceneTrack* Track : Tracks)
142       Если (Track && Track->IsA<UMovieSceneControlRigParameterTrack>() == false)
144         Объявляет — const TArray<UMovieSceneSection*>& Sections = Track->GetAllSections();
145         Перебор — for (UMovieSceneSection* Section : Sections)
147           Если (Section && Section->IsActive())
149             Объявляет — FMovieSceneChannelProxy& ChannelProxy = Section->GetChannelProxy();
150             Объявляет — TArrayView<FMovieSceneFloatChannel*> FloatChannels = ChannelProxy.GetChannels<FMovieSceneFloatChannel>();
151             Объявляет — TArrayView<FMovieSceneDoubleChannel*> DoubleChannels = ChannelProxy.GetChannels<FMovieSceneDoubleChannel>();
154             Объявляет — TArray<FFrameNumber> KeyTimes;
155             Объявляет — TArray<FKeyHandle> Handles;
156             Объявляет — FControlRigObjectSelection::FObjectChannels ObjectChannels;
157             Записывает в ObjectChannels.Section значение Section
158             Вызывает KeyTimes.SetNum(0)
159             Вызывает Handles.SetNum(0)
160             Объявляет — const int32 NumFloatChannels = FloatChannels.Num();
161             Объявляет — const int32 NumDoubleChannels = DoubleChannels.Num();
163             Вызывает ObjectChannels.KeyBounds.SetNum(NumFloatChannels + NumDoubleChannels)
164             Объявляет — int32 NumValidChannels = 0;
165             Цикл — for (int32 ChannelIdx = 0;ChannelIdx < NumFloatChannels; ++ChannelIdx)
167               Объявляет — FMovieSceneFloatChannel* FloatChannel = FloatChannels[ChannelIdx];
168               Вызывает SetupChannel(CurrentTime.Time.GetFrame(), KeyTimes, Handles, FloatChannel, nullptr, ObjectChannels.KeyBounds[ChannelIdx])
170               Если (ObjectChannels.KeyBounds[ChannelIdx].bValid)
172                 Операция — ++NumValidChannels
175             Цикл — for (int32 ChannelIdx = 0; ChannelIdx < NumDoubleChannels; ++ChannelIdx)
177               Объявляет — FMovieSceneDoubleChannel* DoubleChannel = DoubleChannels[ChannelIdx];
178               Вызывает SetupChannel(CurrentTime.Time.GetFrame(), KeyTimes, Handles, nullptr, DoubleChannel, ObjectChannels.KeyBounds[ChannelIdx])
180               Если (ObjectChannels.KeyBounds[ChannelIdx].bValid)
182                 Операция — ++NumValidChannels
185             Если (NumValidChannels > 0)
187               Вызывает ChannelsArray.Add(ObjectChannels)
195   Объявляет — const TArray<UMovieSceneTrack*> Tracks = MovieScene->FindTracks( UMovieSceneControlRigParameterTrack::StaticClass(), Binding.GetObjectGuid(), NAME_None );
198   Перебор — for (const UMovieSceneTrack* Track : Tracks)
200     Объявляет — const UMovieSceneControlRigParameterTrack* ControlRigTrack = Cast<UMovieSceneControlRigParameterTrack>(Track);
201     Если (ControlRigTrack && ControlRigTrack->GetControlRig() && SelectedControlRigs.Contains(ControlRigTrack->GetControlRig()))
203       Вызывает SetupControlRigTrackChannels(ControlRigTrack)
209 Перебор — for (const UMovieSceneTrack* MovieTrack : MovieScene->GetTracks())
211   Если (const UMovieSceneControlRigParameterTrack* Track = Cast<UMovieSceneControlRigParameterTrack>(MovieTrack))
213     Если (Track && Track->GetControlRig() && SelectedControlRigs.Contains(Track->GetControlRig()))
215       Вызывает SetupControlRigTrackChannels(Track)
220 Возвращает ChannelsArray.Num() > 0
```

<a id="sym-47099"></a>

## UE::ControlRigEditor::FControlRigObjectSelection::Setup::__anonf79012170102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/ControlRigObjectSelection.cpp, строка 45 · function

```
UE::ControlRigEditor::FControlRigObjectSelection::Setup::__anonf79012170102(const UMovieSceneControlRigParameterTrack* Track)
```

Лямбда AST · строки 45–131

```
44 Захват лямбды — [this, &CurrentTime, &HandledSections]
46 Вызывает check(Track)
47 Перебор — for (UMovieSceneSection* MovieSection : Track->GetAllSections())
49   Объявляет — UMovieSceneControlRigParameterSection* Section = Cast<UMovieSceneControlRigParameterSection>(MovieSection);
50   Если (Section && Section->IsActive() && Section->GetRange().Contains(CurrentTime.Time.GetFrame()) && !HandledSections.Contains(Section))
52     Вызывает HandledSections.Add(Section)
53     Объявляет — UControlRig* ControlRig = Track->GetControlRig();
54     Объявляет — TArray<FRigControlElement*> CurrentControls;
55     Вызывает ControlRig->GetControlsInOrder(CurrentControls)
57     Объявляет — FMovieSceneChannelProxy& ChannelProxy = Section->GetChannelProxy();
58     Объявляет — TArrayView<FMovieSceneFloatChannel*> Channels = ChannelProxy.GetChannels<FMovieSceneFloatChannel>();
60     Объявляет — TArray<FFrameNumber> KeyTimes;
61     Объявляет — TArray<FKeyHandle> Handles;
62     Перебор — for (const FRigControlElement* ControlElement : CurrentControls)
64       Если (ControlRig->GetHierarchy()->IsAnimatable(ControlElement) && ControlRig->IsControlSelected(ControlElement->GetFName()))
66         Объявляет — FControlRigObjectSelection::FObjectChannels ObjectChannels;
67         Записывает в ObjectChannels.Section значение Section
68         Вызывает KeyTimes.SetNum(0)
69         Вызывает Handles.SetNum(0)
70         Объявляет — const FChannelMapInfo* pChannelIndex = Section->ControlChannelMap.Find(ControlElement->GetFName());
71         Если (pChannelIndex == nullptr)
73           Переходит к следующей итерации — continue;
76         Объявляет — const int32 NumChannels = [&ControlElement]() { switch (ControlElement->Settings.ControlType) { case ERigControlType::Float: case ERigControlType::ScaleFloat: { return 1; } case ERigControlType::Vector2D: { return 2; } case ERigControlType::Position: case ERigControlType::Scale: case ERigControlType::Rotator: { return 3; } case ERigControlType::TransformNoScale: { return 6; } case ERigControlType::Transform: case ERigControlType::EulerTransform: { return 9; } default: return 0; } }();
109         Объявляет — int32 BoundIndex = 0;
110         Объявляет — int32 NumValidChannels = 0;
111         Вызывает ObjectChannels.KeyBounds.SetNum(NumChannels)
112         Цикл — for (int32 ChannelIdx = pChannelIndex->ChannelIndex; ChannelIdx < (pChannelIndex->ChannelIndex + NumChannels); ++ChannelIdx)
114           Объявляет — FMovieSceneFloatChannel* Channel = Channels[ChannelIdx];
115           Вызывает SetupChannel(CurrentTime.Time.GetFrame(), KeyTimes, Handles, Channel, nullptr, ObjectChannels.KeyBounds[BoundIndex])
117           Если (ObjectChannels.KeyBounds[BoundIndex].bValid)
119             Операция — ++NumValidChannels
121           Операция — ++BoundIndex
123         Если (NumValidChannels > 0)
125           Вызывает ChannelsArray.Add(ObjectChannels)
```

<a id="sym-47100"></a>

## UE::ControlRigEditor::FControlRigObjectSelection::Setup::__anonf79012170102::__anonf79012170202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/ControlRigObjectSelection.cpp, строка 77 · function

```
UE::ControlRigEditor::FControlRigObjectSelection::Setup::__anonf79012170102::__anonf79012170202()
```

Лямбда AST · строки 77–107

```
76 Захват лямбды — [&ControlElement]
78 Выбор ветви — switch (ControlElement->Settings.ControlType)
80   Ветка ERigControlType::Float
81   Ветка ERigControlType::ScaleFloat
83     Возвращает 1
85   Ветка ERigControlType::Vector2D
87     Возвращает 2
89   Ветка ERigControlType::Position
90   Ветка ERigControlType::Scale
91   Ветка ERigControlType::Rotator
93     Возвращает 3
95   Ветка ERigControlType::TransformNoScale
97     Возвращает 6
99   Ветка ERigControlType::Transform
100   Ветка ERigControlType::EulerTransform
102     Возвращает 9
104   Ветка default
105     Возвращает 0
```

<a id="sym-47101"></a>

## UE::ControlRigEditor::FControlRigObjectSelection::SetupChannel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/ControlRigObjectSelection.cpp, строка 223 · function

```
void UE::ControlRigEditor::FControlRigObjectSelection::SetupChannel(FFrameNumber CurrentFrame,TArray<FFrameNumber> & KeyTimes,TArray<FKeyHandle> & Handles,FMovieSceneFloatChannel * FloatChannel,FMovieSceneDoubleChannel * DoubleChannel,FChannelKeyBounds & KeyBounds)
```

AST · строки 223–296

```
227 Записывает в KeyBounds.FloatChannel значение FloatChannel
228 Записывает в KeyBounds.DoubleChannel значение DoubleChannel
229 Записывает в KeyBounds.CurrentFrame значение CurrentFrame
230 Записывает в KeyBounds.PreviousIndex значение INDEX_NONE
231 Записывает в KeyBounds.NextIndex значение INDEX_NONE
232 Вызывает KeyTimes.SetNum(0)
233 Вызывает Handles.SetNum(0)
234 Если (FloatChannel)
236   Вызывает FloatChannel->GetKeys(TRange<FFrameNumber>(), &KeyTimes, &Handles)
237   Объявляет — float OutValue;
238   Вызывает FloatChannel->Evaluate(FFrameTime(CurrentFrame), OutValue)
239   Записывает в KeyBounds.CurrentValue значение OutValue
241 Иначе
241   Если (DoubleChannel)
243     Вызывает DoubleChannel->GetKeys(TRange<FFrameNumber>(), &KeyTimes, &Handles)
244     Объявляет — double OutValue;
245     Вызывает DoubleChannel->Evaluate(FFrameTime(CurrentFrame), OutValue)
246     Записывает в KeyBounds.CurrentValue значение OutValue
249 Если (KeyTimes.Num() > 0)
251   Объявляет — TArrayView<const FMovieSceneFloatValue> FloatValues;
252   Объявляет — TArrayView<const FMovieSceneDoubleValue> DoubleValues;
253   Если (FloatChannel)
255     Записывает в FloatValues значение FloatChannel->GetValues()
257   Иначе
257     Если (DoubleChannel)
259       Записывает в DoubleValues значение DoubleChannel->GetValues()
262   Цикл — for (int32 Index = 0; Index < KeyTimes.Num(); Index++)
264     Объявляет — const FFrameNumber FrameNumber = KeyTimes[Index];
265     Если (FrameNumber < CurrentFrame || (FrameNumber == CurrentFrame && KeyBounds.PreviousIndex == INDEX_NONE))
267       Записывает в KeyBounds.PreviousIndex значение Index
268       Записывает в KeyBounds.PreviousFrame значение FrameNumber
269       Если (FloatChannel)
271         Записывает в KeyBounds.PreviousValue значение FloatValues[Index].Value
273       Иначе
273         Если (DoubleChannel)
275           Записывает в KeyBounds.PreviousValue значение DoubleValues[Index].Value
278     Иначе
278       Если (FrameNumber > CurrentFrame || (FrameNumber == CurrentFrame && Index == KeyTimes.Num() -1))
280         Записывает в KeyBounds.NextIndex значение Index
281         Записывает в KeyBounds.NextFrame значение FrameNumber
282         Если (FloatChannel)
284           Записывает в KeyBounds.NextValue значение FloatValues[Index].Value
286         Иначе
286           Если (DoubleChannel)
288             Записывает в KeyBounds.NextValue значение DoubleValues[Index].Value
290         Выходит из ближайшего цикла или switch — break;
294 Записывает в KeyBounds.bValid значение (KeyBounds.PreviousIndex != INDEX_NONE && KeyBounds.NextIndex != INDEX_NONE && KeyBounds.PreviousIndex != KeyBounds.NextIndex) ? true : false
```

<a id="sym-47102"></a>

## UE::ControlRigEditor::FControlRigObjectSelection::GetControlRigs

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/ControlRigObjectSelection.cpp, строка 298 · function

```
TArray<UControlRig * > UE::ControlRigEditor::FControlRigObjectSelection::GetControlRigs(const TWeakPtr<FControlRigEditMode> & InEditMode)
```

AST · строки 298–311

```
300 Объявляет — TArray<UControlRig*> ControlRigs;
301 Если (const FControlRigEditMode* EditMode = InEditMode.Pin().Get())
303   Объявляет — TMap<UControlRig*, TArray<FRigElementKey>> SelectedControls;
304   Вызывает EditMode->GetAllSelectedControls(SelectedControls)
305   Перебор — for (TPair<UControlRig*, TArray<FRigElementKey>>& Selected : SelectedControls)
307     Вызывает ControlRigs.Add(Selected.Key)
310 Возвращает ControlRigs
```

<a id="sym-47103"></a>

## UE::ControlRigEditor::FChannelKeyBounds::FChannelKeyBounds

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/ControlRigObjectSelection.h, строка 23 · function

```
UE::ControlRigEditor::FChannelKeyBounds::FChannelKeyBounds()
```

AST · строки 23–27

```
24 Инициализирует — : bValid(false), FloatChannel(nullptr), DoubleChannel(nullptr) , PreviousIndex(INDEX_NONE), NextIndex(INDEX_NONE) , PreviousFrame(0), NextFrame(0), CurrentFrame(0), PreviousValue(0.0), NextValue(0.0), CurrentValue(0.0)
27 Пустое тело функции.
```

<a id="sym-47104"></a>

## UE::ControlRigEditor::FControlRigObjectSelection::FObjectChannels::FObjectChannels

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/ControlRigObjectSelection.h, строка 48 · function

```
UE::ControlRigEditor::FControlRigObjectSelection::FObjectChannels::FObjectChannels()
```

AST · строки 48–48

```
48 Инициализирует — : Section(nullptr)
48 Пустое тело функции.
```

<a id="sym-47105"></a>

## UE::ControlRigEditor::FControlRigObjectSelection::Setup

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/ControlRigObjectSelection.h, строка 53 · prototype

```
bool UE::ControlRigEditor::FControlRigObjectSelection::Setup(const TWeakPtr<ISequencer> & InSequencer,const TWeakPtr<FControlRigEditMode> & InEditMode)
```

[Разбор связанной реализации](symbols-0048.md#sym-47097)

<a id="sym-47106"></a>

## UE::ControlRigEditor::FControlRigObjectSelection::Setup

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/ControlRigObjectSelection.h, строка 54 · prototype

```
bool UE::ControlRigEditor::FControlRigObjectSelection::Setup(const TArray<UControlRig * > & SelectedControlRigs,const TWeakPtr<ISequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-0048.md#sym-47098)

<a id="sym-47107"></a>

## UE::ControlRigEditor::FControlRigObjectSelection::SetupChannel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/ControlRigObjectSelection.h, строка 61 · prototype

```
void UE::ControlRigEditor::FControlRigObjectSelection::SetupChannel(FFrameNumber CurrentFrame,TArray<FFrameNumber> & KeyTimes,TArray<FKeyHandle> & Handles,FMovieSceneFloatChannel * FloatChannel,FMovieSceneDoubleChannel * DoubleChannel,FChannelKeyBounds & KeyBounds)
```

[Разбор связанной реализации](symbols-0048.md#sym-47101)

Комментарий исходника

```
Either float or double will be non-null
```

<a id="sym-47108"></a>

## UE::ControlRigEditor::FControlRigObjectSelection::GetControlRigs

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/ControlRigObjectSelection.h, строка 66 · prototype

```
TArray<UControlRig * > UE::ControlRigEditor::FControlRigObjectSelection::GetControlRigs(const TWeakPtr<FControlRigEditMode> & InEditMode)
```

[Разбор связанной реализации](symbols-0048.md#sym-47102)

<a id="sym-47109"></a>

## UE::ControlRigEditor::TControlRigTweenModel::TControlRigTweenModel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/ControlRigTweenModel.h, строка 33 · function

```
UE::ControlRigEditor::TControlRigTweenModel::TControlRigTweenModel(TAttribute<TWeakPtr<ISequencer>> InSequencerAttr,TWeakPtr<FControlRigEditMode> InControlRigMode)
```

AST · строки 33–36

```
34 Инициализирует — : SequencerAttr(MoveTemp(InSequencerAttr)) , ControlRigMode(MoveTemp(InControlRigMode))
36 Пустое тело функции.
```

<a id="sym-47110"></a>

## UE::ControlRigEditor::TControlRigTweenModel::TControlRigTweenModel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/ControlRigTweenModel.h, строка 37 · function

```
UE::ControlRigEditor::TControlRigTweenModel::TControlRigTweenModel(TAttribute<TWeakPtr<ISequencer>> InSequencerAttr)
```

AST · строки 37–39

```
38 Инициализирует — : TControlRigTweenModel(MoveTemp(InSequencerAttr), nullptr)
39 Пустое тело функции.
```

<a id="sym-47111"></a>

## UE::ControlRigEditor::TControlRigTweenModel::BlendSingle

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/ControlRigTweenModel.h, строка 42 · prototype

```
bool UE::ControlRigEditor::TControlRigTweenModel::BlendSingle(float InNormalizedValue)
```

[Разбор связанной реализации](symbols-0048.md#sym-47118)

Комментарий исходника

```
Does a blend and returns whether any values were actually blended.
```

<a id="sym-47112"></a>

## UE::ControlRigEditor::TControlRigTweenModel::BlendSingleWithControlRigs

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/ControlRigTweenModel.h, строка 44 · prototype

```
bool UE::ControlRigEditor::TControlRigTweenModel::BlendSingleWithControlRigs(float InNormalizedValue,const TArray<UControlRig * > & InControlRigs)
```

[Разбор связанной реализации](symbols-0048.md#sym-47119)

Комментарий исходника

```
Does a blend on specified control rigs and returns whether any values were actually blended.
```

<a id="sym-47113"></a>

## UE::ControlRigEditor::TControlRigTweenModel::StartBlendOperationWithControlRigs

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/ControlRigTweenModel.h, строка 47 · prototype

```
void UE::ControlRigEditor::TControlRigTweenModel::StartBlendOperationWithControlRigs(const TArray<UControlRig * > & InControlRigs)
```

[Разбор связанной реализации](symbols-0048.md#sym-47120)

Комментарий исходника

```
Inits this model with control rigs.
```

<a id="sym-47114"></a>

## UE::ControlRigEditor::TControlRigTweenModel::StartBlendOperation

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/ControlRigTweenModel.h, строка 50 · prototype

```
void UE::ControlRigEditor::TControlRigTweenModel::StartBlendOperation()
```

[Разбор связанной реализации](symbols-0048.md#sym-47121)

Комментарий исходника

```
~ Begin FTweenModel Interface
```

<a id="sym-47115"></a>

## UE::ControlRigEditor::TControlRigTweenModel::BlendValues

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/ControlRigTweenModel.h, строка 51 · function

```
void UE::ControlRigEditor::TControlRigTweenModel::BlendValues(float InNormalizedValue)
```

Передаёт управление DoBlend с аргументами InNormalizedValue. Сам вызов записан как отдельная инструкция.

AST · строки 51–51

```
51 Вызывает DoBlend(InNormalizedValue)
```

<a id="sym-47116"></a>

## UE::ControlRigEditor::TControlRigTweenModel::DoBlend

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/ControlRigTweenModel.h, строка 70 · prototype

```
bool UE::ControlRigEditor::TControlRigTweenModel::DoBlend(float InNormalizedValue)
```

[Разбор связанной реализации](symbols-0048.md#sym-47122)

Комментарий исходника

```
@return Whether any blended occured.
```

<a id="sym-47117"></a>

## UE::ControlRigEditor::TControlRigTweenModel::BlendObjectSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/ControlRigTweenModel.h, строка 71 · prototype

```
bool UE::ControlRigEditor::TControlRigTweenModel::BlendObjectSelection(const TSharedPtr<ISequencer> & SequencerPin,float InScaledBlendValue)
```

[Разбор связанной реализации](symbols-0048.md#sym-47124)

<a id="sym-47118"></a>

## UE::ControlRigEditor::TControlRigTweenModel::BlendSingle

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/ControlRigTweenModel.h, строка 78 · function

```
bool UE::ControlRigEditor::TControlRigTweenModel::BlendSingle(float InNormalizedValue)
```

AST · строки 78–84

```
80 Вызывает StartBlendOperation()
81 Объявляет — const bool bBlended = DoBlend(InNormalizedValue);
82 Вызывает StopBlendOperation()
83 Возвращает bBlended
```

<a id="sym-47119"></a>

## UE::ControlRigEditor::TControlRigTweenModel::BlendSingleWithControlRigs

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/ControlRigTweenModel.h, строка 87 · function

```
bool UE::ControlRigEditor::TControlRigTweenModel::BlendSingleWithControlRigs(float InNormalizedValue,const TArray<UControlRig * > & InControlRigs)
```

AST · строки 87–93

```
89 Вызывает StartBlendOperationWithControlRigs(InControlRigs)
90 Объявляет — const bool bBlended = DoBlend(InNormalizedValue);
91 Вызывает StopBlendOperation()
92 Возвращает bBlended
```

<a id="sym-47120"></a>

## UE::ControlRigEditor::TControlRigTweenModel::StartBlendOperationWithControlRigs

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/ControlRigTweenModel.h, строка 96 · function

```
void UE::ControlRigEditor::TControlRigTweenModel::StartBlendOperationWithControlRigs(const TArray<UControlRig * > & InControlRigs)
```

AST · строки 96–103

```
98 Объявляет — const TWeakPtr<ISequencer> Sequencer = SequencerAttr.Get();
99 Если (const TSharedPtr<ISequencer> SequencerPin = Sequencer.Pin())
101   Вызывает ObjectSelection.Setup(InControlRigs, Sequencer)
```

<a id="sym-47121"></a>

## UE::ControlRigEditor::TControlRigTweenModel::StartBlendOperation

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/ControlRigTweenModel.h, строка 106 · function

```
void UE::ControlRigEditor::TControlRigTweenModel::StartBlendOperation()
```

AST · строки 106–124

```
108 Вызывает KeySelection.KeyMap.Empty(KeySelection.KeyMap.Num())
109 Вызывает ObjectSelection.ChannelsArray.Empty(ObjectSelection.ChannelsArray.Num())
111 Объявляет — const TWeakPtr<ISequencer> Sequencer = SequencerAttr.Get();
112 Объявляет — const TSharedPtr<ISequencer> SequencerPin = Sequencer.Pin();
113 Объявляет — const TSharedPtr<FCurveEditor> CurveEditor = GetCurveEditorFromSequencer(SequencerPin);
114 Если (!CurveEditor)
116   Завершает вызов без значения
119 Записывает в KeySelection значение TweeningUtilsEditor::FContiguousKeyMapping(*CurveEditor)
120 Если (KeySelection.KeyMap.IsEmpty())
122   Вызывает ObjectSelection.Setup(Sequencer, ControlRigMode)
```

<a id="sym-47122"></a>

## UE::ControlRigEditor::TControlRigTweenModel::DoBlend

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/ControlRigTweenModel.h, строка 127 · function

```
bool UE::ControlRigEditor::TControlRigTweenModel::DoBlend(float InNormalizedValue)
```

AST · строки 127–159

```
130 Объявляет — const TWeakPtr<ISequencer> Sequencer = SequencerAttr.Get();
131 Объявляет — const TSharedPtr<ISequencer> SequencerPin = Sequencer.Pin();
132 Объявляет — const TSharedPtr<FCurveEditor> CurveEditor = GetCurveEditorFromSequencer(SequencerPin);
133 Если (!CurveEditor)
135   Возвращает false
138 Объявляет — const float ScaledBlendValue = ScaleBlendValue(InNormalizedValue);
139 Если (!KeySelection.KeyMap.IsEmpty())
141   Объявляет — using namespace UE::TweeningUtilsEditor;
142   Вызывает BlendCurves_BySingleKey(*CurveEditor, KeySelection, [this, ScaledBlendValue]( const FCurveModelID&, const FContiguousKeyMapping::FContiguousKeysArray& AllBlendedKeys, const FContiguousKeys& CurrentBlendRange, int32 InCurrentKeyIndex ) { return TweeningUtilsEditor::TweenRange<BlendFunction>(ScaledBlendValue, AllBlendedKeys, CurrentBlendRange, InCurrentKeyIndex); })
153 Если (!ObjectSelection.ChannelsArray.IsEmpty())
155   Вызывает BlendObjectSelection(SequencerPin, ScaledBlendValue)
158 Возвращает false
```

<a id="sym-47123"></a>

## UE::ControlRigEditor::TControlRigTweenModel::DoBlend::__anon0c5fb5730102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/ControlRigTweenModel.h, строка 148 · function

```
UE::ControlRigEditor::TControlRigTweenModel::DoBlend::__anon0c5fb5730102( const FCurveModelID&, const FContiguousKeyMapping::FContiguousKeysArray& AllBlendedKeys, const FContiguousKeys& CurrentBlendRange, int32 InCurrentKeyIndex )
```

Лямбда AST · строки 148–150

```
143 Захват лямбды — [this, ScaledBlendValue]
149 Возвращает TweeningUtilsEditor::TweenRange<BlendFunction>(ScaledBlendValue, AllBlendedKeys, CurrentBlendRange, InCurrentKeyIndex)
```

<a id="sym-47124"></a>

## UE::ControlRigEditor::TControlRigTweenModel::BlendObjectSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/ControlRigTweenModel.h, строка 162 · function

```
bool UE::ControlRigEditor::TControlRigTweenModel::BlendObjectSelection(const TSharedPtr<ISequencer> & SequencerPin,float InScaledBlendValue)
```

AST · строки 162–211

```
164 Объявляет — using namespace UE::TweeningUtilsEditor;
166 Объявляет — const FFrameTime FrameTime = SequencerPin->GetLocalTime().Time;
167 Объявляет — const FFrameRate TickResolution = SequencerPin->GetFocusedTickResolution();
169 Объявляет — bool bDidBlend = false;
170 Перебор — for (const FControlRigObjectSelection::FObjectChannels& ObjectChannels : ObjectSelection.ChannelsArray)
172   Если (ObjectChannels.Section)
174     Вызывает ObjectChannels.Section->Modify()
176   Цикл — for (int32 Index = 0; Index < ObjectChannels.KeyBounds.Num(); ++Index)
178     Если (ObjectChannels.KeyBounds[Index].bValid)
180       Объявляет — const double PreviousValue = ObjectChannels.KeyBounds[Index].PreviousValue;
181       Объявляет — const double PreviousTime = TickResolution.AsSeconds(FFrameTime(ObjectChannels.KeyBounds[Index].PreviousFrame));
182       Объявляет — const double NextValue = ObjectChannels.KeyBounds[Index].NextValue;
183       Объявляет — const double NextTime = TickResolution.AsSeconds(FFrameTime(ObjectChannels.KeyBounds[Index].NextFrame));
184       Объявляет — const double CurrentValue = ObjectChannels.KeyBounds[Index].CurrentValue;
185       Объявляет — const double CurrentTime = TickResolution.AsSeconds(FFrameTime(ObjectChannels.KeyBounds[Index].CurrentFrame));
187       Объявляет — const FVector2d BeforeBlendRange { PreviousTime, PreviousValue };
188       Объявляет — const FVector2d AfterBlendRange { NextTime, NextValue };
189       Объявляет — const FVector2d Current { CurrentTime, CurrentValue };
191       Объявляет — FBlendRangesData AllKeys({ BeforeBlendRange, Current, AfterBlendRange});
192       Вызывает AllKeys.AddBlendRange({ 1 })
193       Объявляет — const double NewValue = TweenRange<BlendFunction>(InScaledBlendValue, AllKeys, AllKeys.KeysArray[0], 0);
195       Объявляет — using namespace UE::MovieScene;
196       Если (ObjectChannels.KeyBounds[Index].FloatChannel)
198         Объявляет — const EMovieSceneKeyInterpolation KeyInterpolation = GetInterpolationMode(ObjectChannels.KeyBounds[Index].FloatChannel, FrameTime.GetFrame(), SequencerPin->GetKeyInterpolation());
199         Вызывает AddKeyToChannel(ObjectChannels.KeyBounds[Index].FloatChannel, FrameTime.GetFrame(), (float)NewValue, KeyInterpolation)
201       Иначе
201         Если (ObjectChannels.KeyBounds[Index].DoubleChannel)
203           Объявляет — const EMovieSceneKeyInterpolation KeyInterpolation = GetInterpolationMode(ObjectChannels.KeyBounds[Index].DoubleChannel, FrameTime.GetFrame(), SequencerPin->GetKeyInterpolation());
204           Вызывает AddKeyToChannel(ObjectChannels.KeyBounds[Index].DoubleChannel, FrameTime.GetFrame(), NewValue, KeyInterpolation)
206       Записывает в bDidBlend значение true
210 Возвращает bDidBlend
```

<a id="sym-47125"></a>

## UE::ControlRigEditor::TweenDetail::MakeCurveEditorAttribute

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/ControlRigTweenModels.cpp, строка 15 · function

```
TAttribute<TWeakPtr<FCurveEditor>> UE::ControlRigEditor::TweenDetail::MakeCurveEditorAttribute(TAttribute<TWeakPtr<ISequencer>> InSequencerAttr)
```

AST · строки 15–22

```
17 Возвращает TAttribute<TWeakPtr<FCurveEditor>>::CreateLambda([SequencerAttr = InSequencerAttr] { const TSharedPtr<ISequencer> SequencerPin = SequencerAttr.Get().Pin(); return GetCurveEditorFromSequencer(SequencerPin); })
```

<a id="sym-47126"></a>

## UE::ControlRigEditor::TweenDetail::MakeCurveEditorAttribute::__anon0c4125610102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/ControlRigTweenModels.cpp, строка 18 · function

```
UE::ControlRigEditor::TweenDetail::MakeCurveEditorAttribute::__anon0c4125610102
```

Лямбда AST · строки 18–21

```
17 Захват лямбды — [SequencerAttr = InSequencerAttr]
19 Объявляет — const TSharedPtr<ISequencer> SequencerPin = SequencerAttr.Get().Pin();
20 Возвращает GetCurveEditorFromSequencer(SequencerPin)
```

<a id="sym-47127"></a>

## UE::ControlRigEditor::TweenDetail::MakeTweenModels

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/ControlRigTweenModels.cpp, строка 24 · function

```
TArray<TweeningUtilsEditor::FTweenModelUIEntry> UE::ControlRigEditor::TweenDetail::MakeTweenModels(const TAttribute<TWeakPtr<ISequencer>> & InSequencerAttr,const TSharedRef<FControlRigEditMode> & InOwningEditMode)
```

AST · строки 24–61

```
28 Объявляет — using namespace TweeningUtilsEditor;
30 Объявляет — TArray<FTweenModelUIEntry> Result;
31 Объявляет — const TAttribute<TWeakPtr<FCurveEditor>> CurveEditorAttr = MakeCurveEditorAttribute(InSequencerAttr);
32 Объявляет — const auto AddCurveTweenable = [&InSequencerAttr, &InOwningEditMode, &CurveEditorAttr, &Result]<EBlendFunction TBlendFunction> { using FModel = TEditorTweenModel<TControlRigTweenModel<TBlendFunction>>; TUniquePtr<FModel> TweenModel = MakeUnique<FModel>( CurveEditorAttr, // TTransactionalTweenModelProxy CurveEditorAttr, // TTangentFlatteningTweenProxy InSequencerAttr, InOwningEditMode // FControlRigTweenModel ); Result.Emplace(MoveTemp(TweenModel), FTweenModelDisplayInfo(TBlendFunction)); };
42 Операция — static_assert(static_cast<int32>(EBlendFunction::Num) == 7, "You probably want to add the new tween function here.");
45 Вызывает AddCurveTweenable.template operator()<EBlendFunction::BlendNeighbor>()
46 Вызывает AddCurveTweenable.template operator()<EBlendFunction::PushPull>()
47 Вызывает AddCurveTweenable.template operator()<EBlendFunction::BlendEase>()
48 Вызывает AddCurveTweenable.template operator()<EBlendFunction::BlendRelative>()
49 Вызывает Result.Emplace( MakeUnique<TEditorTweenModel<FCurveTimeOffsetTweenModel>>( CurveEditorAttr, // TTransactionalTweenModelProxy CurveEditorAttr, // TTangentFlatteningTweenProxy CurveEditorAttr // FCurveTimeOffsetTweenModel ), FTweenModelDisplayInfo(EBlendFunction::TimeOffset) )
57 Вызывает AddCurveTweenable.template operator()<EBlendFunction::SmoothRough>()
58 Вызывает AddCurveTweenable.template operator()<EBlendFunction::ControlsToTween>()
60 Возвращает Result
```

<a id="sym-47128"></a>

## UE::ControlRigEditor::FControlRigTweenModels::FControlRigTweenModels

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/ControlRigTweenModels.cpp, строка 64 · function

```
UE::ControlRigEditor::FControlRigTweenModels::FControlRigTweenModels(const TAttribute<TWeakPtr<ISequencer>> & InSequencerAttr,const TSharedRef<FControlRigEditMode> & InOwningEditMode)
```

AST · строки 64–68

```
67 Инициализирует — : FTweenModelArray(TweenDetail::MakeTweenModels(InSequencerAttr, InOwningEditMode))
68 Пустое тело функции.
```

<a id="sym-47129"></a>

## UE::ControlRigEditor::FControlRigTweenModels::FControlRigTweenModels

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/ControlRigTweenModels.h, строка 20 · prototype

```
UE::ControlRigEditor::FControlRigTweenModels::FControlRigTweenModels(const TAttribute<TWeakPtr<ISequencer>> & InSequencerAttr,const TSharedRef<FControlRigEditMode> & InOwningEditMode)
```

[Разбор связанной реализации](symbols-0048.md#sym-47128)

<a id="sym-47130"></a>

## UE::ControlRigEditor::FTweenLogic::FTweenLogic

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/TweenLogic.cpp, строка 13 · function

```
UE::ControlRigEditor::FTweenLogic::FTweenLogic(const TAttribute<TWeakPtr<ISequencer>> & InSequencerAttr,const TSharedRef<FControlRigEditMode> & InOwningEditMode)
```

AST · строки 13–17

```
14 Инициализирует — : CommandList(InOwningEditMode->GetCommandBindings().ToSharedRef()) , TweenModels(MakeShared<FControlRigTweenModels>(InSequencerAttr, InOwningEditMode)) , Controllers(CommandList, TweenModels, TEXT("ControlRigTween"))
17 Пустое тело функции.
```

<a id="sym-47131"></a>

## UE::ControlRigEditor::FTweenLogic::MakeWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/TweenLogic.cpp, строка 19 · function

```
FTweenLogicWidgets UE::ControlRigEditor::FTweenLogic::MakeWidget() const
```

AST · строки 19–34

```
22 Объявляет — TAttribute<TOptional<float>> OverrideSliderPosition = TAttribute<TOptional<float>>::CreateLambda([this]() { return Controllers.GetCurrentSliderPosition(); });
28 Объявляет — FSlimHorizontalToolBarBuilder ToolBarBuilder(CommandList, FMultiBoxCustomization::None);
29 Вызывает ToolBarBuilder.SetStyle(&FAppStyle::Get(), TEXT("ControlRigTweenToolbar"))
30 Объявляет — const TweeningUtilsEditor::FTweenToolbarController::FAddToToolbarResult ToolbarWidgets = Controllers.ToolbarController.AddToToolbar( ToolBarBuilder, { MoveTemp(OverrideSliderPosition) } );
33 Возвращает FTweenLogicWidgets(ToolBarBuilder.MakeWidget(), ToolbarWidgets.TweenSlider)
```

<a id="sym-47132"></a>

## UE::ControlRigEditor::FTweenLogic::MakeWidget::__anon18a763c80102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/TweenLogic.cpp, строка 24 · function

```
UE::ControlRigEditor::FTweenLogic::MakeWidget::__anon18a763c80102()
```

Лямбда AST · строки 24–26

```
23 Захват лямбды — [this]
25 Возвращает Controllers.GetCurrentSliderPosition()
```

<a id="sym-47133"></a>

## UE::ControlRigEditor::FTweenLogicWidgets::FTweenLogicWidgets

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/TweenLogic.h, строка 22 · function

```
UE::ControlRigEditor::FTweenLogicWidgets::FTweenLogicWidgets(TSharedPtr<SWidget> InRootWidget,TSharedPtr<TweeningUtilsEditor::STweenSlider> InTweenSlider)
```

AST · строки 22–24

```
23 Инициализирует — : RootWidget(MoveTemp(InRootWidget)), TweenSlider(MoveTemp(InTweenSlider))
24 Пустое тело функции.
```

<a id="sym-47134"></a>

## UE::ControlRigEditor::FTweenLogic::FTweenLogic

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/TweenLogic.h, строка 32 · prototype

```
UE::ControlRigEditor::FTweenLogic::FTweenLogic(const TAttribute<TWeakPtr<ISequencer>> & InSequencerAttr,const TSharedRef<FControlRigEditMode> & InOwningEditMode)
```

[Разбор связанной реализации](symbols-0048.md#sym-47130)

<a id="sym-47135"></a>

## UE::ControlRigEditor::FTweenLogic::MakeWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/TweenLogic.h, строка 35 · prototype

```
FTweenLogicWidgets UE::ControlRigEditor::FTweenLogic::MakeWidget() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47131)

Комментарий исходника

```
Constructs the content for the viewport tweening widget.
```

<a id="sym-47136"></a>

## UE::ControlRigEditor::FTweenLogic::GetControllers

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/TweenLogic.h, строка 37 · function

```
TweeningUtilsEditor::FTweenControllers & UE::ControlRigEditor::FTweenLogic::GetControllers()
```

Границы Ctags · строки 37–37

```
37 Возвращает Controllers
```

<a id="sym-47137"></a>

## UE::ControlRigEditor::Private::SaveWidgetState

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/TweenOverlayManager.cpp, строка 23 · function

```
void UE::ControlRigEditor::Private::SaveWidgetState(FToolWidget_FlyoutSavedState State)
```

AST · строки 23–28

```
25 Объявляет — UControlRigEditModeSettings* ControlRigEditModeSettings = GetMutableDefault<UControlRigEditModeSettings>();
26 Записывает в ControlRigEditModeSettings->LastUIStates.TweenOverlayState значение State
27 Вызывает ControlRigEditModeSettings->SaveConfig()
```

<a id="sym-47138"></a>

## UE::ControlRigEditor::__anon96e379d70102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/TweenOverlayManager.cpp, строка 38 · function

```
UE::ControlRigEditor::__anon96e379d70102
```

Лямбда AST · строки 38–43

```
37 Захват лямбды — []
39 Объявляет — ULevelSequence* LevelSequence = ULevelSequenceEditorBlueprintLibrary::GetCurrentLevelSequence();
40 Объявляет — IAssetEditorInstance* AssetEditor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(LevelSequence, false);
41 Объявляет — ILevelSequenceEditorToolkit* LevelSequenceEditor = static_cast<ILevelSequenceEditorToolkit*>(AssetEditor);
42 Возвращает LevelSequenceEditor ? LevelSequenceEditor->GetSequencer() : nullptr
```

<a id="sym-47139"></a>

## UE::ControlRigEditor::__anon96e379d70202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/TweenOverlayManager.cpp, строка 54 · function

```
UE::ControlRigEditor::__anon96e379d70202
```

Лямбда AST · строки 54–54

```
54 Захват лямбды — [this]
54 Возвращает !TweenControllers.GetControllers().MouseSlidingController.IsSliding()
```

<a id="sym-47140"></a>

## UE::ControlRigEditor::__anon96e379d70302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/TweenOverlayManager.cpp, строка 55 · function

```
UE::ControlRigEditor::__anon96e379d70302
```

Лямбда AST · строки 55–55

```
55 Захват лямбды — []
55 Возвращает GetMutableDefault<UControlRigEditModeSettings>()->TweenOutOfFocusTint
```

<a id="sym-47141"></a>

## UE::ControlRigEditor::FTweenOverlayManager::FTweenOverlayManager

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/TweenOverlayManager.cpp, строка 31 · function

```
UE::ControlRigEditor::FTweenOverlayManager::FTweenOverlayManager(const TSharedRef<IToolkitHost> & InToolkitHost,const TSharedRef<FUICommandList> & InToolkitCommandList,const TSharedRef<FControlRigEditMode> & InOwningEditMode)
```

AST · строки 31–74

```
36 Инициализирует — : TweenControllers( TAttribute<TWeakPtr<ISequencer>>::CreateLambda([] { ULevelSequence* LevelSequence = ULevelSequenceEditorBlueprintLibrary::GetCurrentLevelSequence(); IAssetEditorInstance* AssetEditor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(LevelSequence, false); ILevelSequenceEditorToolkit* LevelSequenceEditor = static_cast<ILevelSequenceEditorToolkit*>(AssetEditor); return LevelSequenceEditor ? LevelSequenceEditor->GetSequencer() : nullptr; }), InOwningEditMode ) , WidgetHierarchy(TweenControllers.MakeWidget()) , FlyoutWidgetManager( FFlyoutWidgetArgs( WidgetHierarchy.RootWidget.ToSharedRef(), MakeShared<FToolkitBasedWidgetHost>(InToolkitHost) ) .SetStateToRestoreFrom(GetMutableDefault<UControlRigEditModeSettings>()->LastUIStates.TweenOverlayState) .SetSaveStateDelegate(FSaveFlyoutState::CreateStatic(&Private::SaveWidgetState)) .SetCanSubdue(TAttribute<bool>::CreateLambda([this]{ return !TweenControllers.GetControllers().MouseSlidingController.IsSliding(); })) .SetSubduedOpacity(TAttribute<FLinearColor>::CreateLambda([]{ return GetMutableDefault<UControlRigEditModeSettings>()->TweenOutOfFocusTint; })) .SetAbsOffsetFromCursor(TAttribute<FVector2f>::CreateRaw(this, &FTweenOverlayManager::ComputeOffsetFromWidgetCenterToSliderPosition)) ) , FlyoutCommands(FlyoutWidgetManager, FFlyoutCommandArgs(InToolkitCommandList) .SetToggleVisibility(FControlRigEditModeCommands::Get().ToggleTweenWidget) .SetSummonToCursor(FControlRigEditModeCommands::Get().SummonTweenWidget) )
64 Объявляет — TweeningUtilsEditor::FTweenControllers& Controllers = TweenControllers.GetControllers();
65 Вызывает Controllers.ToolbarController.OnOvershootModeCommandInvoked().AddRaw(this, &FTweenOverlayManager::OnTweenCommandInvoked)
66 Вызывает Controllers.CycleFunctionController.OnFunctionCycleCommandInvoked().AddRaw(this, &FTweenOverlayManager::OnTweenCommandInvoked)
68 Объявляет — TweeningUtilsEditor::FTweenMouseSlidingController& MouseSlider = Controllers.MouseSlidingController;
69 Вызывает MouseSlider.OnStartSliding().AddRaw(this, &FTweenOverlayManager::OnStartIndirectSliding)
70 Вызывает MouseSlider.OnStopSliding().AddRaw(this, &FTweenOverlayManager::OnStopIndirectSliding)
72 Вызывает FlyoutWidgetManager.OnVisibilityChanged().AddRaw(this, &FTweenOverlayManager::OnVisibilityChanged)
73 Вызывает OnVisibilityChanged(IsShowingWidget())
```

<a id="sym-47142"></a>

## UE::ControlRigEditor::FTweenOverlayManager::ComputeOffsetFromWidgetCenterToSliderPosition

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/TweenOverlayManager.cpp, строка 76 · function

```
FVector2f UE::ControlRigEditor::FTweenOverlayManager::ComputeOffsetFromWidgetCenterToSliderPosition() const
```

AST · строки 76–92

```
78 Объявляет — const FGeometry& RootGeometry = WidgetHierarchy.RootWidget->GetTickSpaceGeometry();
79 Объявляет — const FGeometry& TweenSliderGeometry = WidgetHierarchy.TweenSlider->GetTickSpaceGeometry();
80 Объявляет — const bool bHasEverBeenPainted = !RootGeometry.GetLocalSize().IsNearlyZero() && !TweenSliderGeometry.GetLocalSize().IsNearlyZero();
81 Если (!ensure(bHasEverBeenPainted))
83   Возвращает FVector2f::ZeroVector
86 Объявляет — const float AbsCenterOfRoot = RootGeometry.GetAbsolutePosition().X + RootGeometry.GetAbsoluteSize().X / 2.f;
87 Объявляет — const float AbsCenterOfSlider = TweenSliderGeometry.GetAbsolutePosition().X + TweenSliderGeometry.GetAbsoluteSize().X / 2.f;
88 Объявляет — const float CenterOfRootToCenterOfSlider = AbsCenterOfSlider - AbsCenterOfRoot;
91 Возвращает FVector2f(-CenterOfRootToCenterOfSlider, 0.f)
```

<a id="sym-47143"></a>

## UE::ControlRigEditor::FTweenOverlayManager::OnStartIndirectSliding

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/TweenOverlayManager.cpp, строка 94 · function

```
void UE::ControlRigEditor::FTweenOverlayManager::OnStartIndirectSliding()
```

AST · строки 94–106

```
97 Вызывает FlyoutWidgetManager.UnsubdueContent()
99 Если (GetMutableDefault<UControlRigEditModeSettings>()->bIndirectSliderMovementShouldSnapSliderToMouse)
103   Объявляет — constexpr ETemporaryFlyoutPositionFlags Flags = ETemporaryFlyoutPositionFlags::AllowCursorOutsideOfParent;
104   Записывает в IndirectSlidePositionOverride значение FlyoutWidgetManager.TryTemporarilyPositionWidgetAtCursor(Flags)
```

<a id="sym-47144"></a>

## UE::ControlRigEditor::FTweenOverlayManager::OnStopIndirectSliding

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/TweenOverlayManager.cpp, строка 108 · function

```
void UE::ControlRigEditor::FTweenOverlayManager::OnStopIndirectSliding()
```

AST · строки 108–114

```
110 Вызывает IndirectSlidePositionOverride.Reset()
113 Вызывает FlyoutWidgetManager.TrySubdueContent()
```

<a id="sym-47145"></a>

## UE::ControlRigEditor::FTweenOverlayManager::OnVisibilityChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/TweenOverlayManager.cpp, строка 116 · function

```
void UE::ControlRigEditor::FTweenOverlayManager::OnVisibilityChanged(bool bIsVisible)
```

AST · строки 116–133

```
123 Если (bIsVisible && !FlyoutWidgetManager.IsTemporarilyRepositioned())
125   Вызывает TweenControllers.GetControllers().MouseSlidingController.BindCommand()
126   Вызывает FlyoutCommands.UnbindSummonCommand()
128 Иначе
130   Вызывает TweenControllers.GetControllers().MouseSlidingController.UnbindCommand()
131   Вызывает FlyoutCommands.BindSummonCommand()
```

<a id="sym-47146"></a>

## UE::ControlRigEditor::FTweenOverlayManager::OnTweenCommandInvoked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/TweenOverlayManager.cpp, строка 135 · function

```
void UE::ControlRigEditor::FTweenOverlayManager::OnTweenCommandInvoked()
```

AST · строки 135–143

```
139 Если (!IsShowingWidget())
141   Вызывает FlyoutWidgetManager.TryTemporarilyPositionWidgetAtCursor(ETemporaryFlyoutPositionFlags::HideAtEnd)
```

<a id="sym-47147"></a>

## UE::ControlRigEditor::FTweenOverlayManager::FTweenOverlayManager

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/TweenOverlayManager.h, строка 38 · prototype

```
UE::ControlRigEditor::FTweenOverlayManager::FTweenOverlayManager(const TSharedRef<IToolkitHost> & InToolkitHost,const TSharedRef<FUICommandList> & InToolkitCommandList,const TSharedRef<FControlRigEditMode> & InOwningEditMode)
```

[Разбор связанной реализации](symbols-0048.md#sym-47141)

<a id="sym-47148"></a>

## UE::ControlRigEditor::FTweenOverlayManager::ToggleVisibility

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/TweenOverlayManager.h, строка 44 · function

```
void UE::ControlRigEditor::FTweenOverlayManager::ToggleVisibility()
```

Передаёт управление FlyoutWidgetManager.ToggleVisibility без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–44

```
44 Вызывает FlyoutWidgetManager.ToggleVisibility()
```

<a id="sym-47149"></a>

## UE::ControlRigEditor::FTweenOverlayManager::ShowWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/TweenOverlayManager.h, строка 45 · function

```
void UE::ControlRigEditor::FTweenOverlayManager::ShowWidget()
```

Передаёт управление FlyoutWidgetManager.ShowWidget без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–45

```
45 Вызывает FlyoutWidgetManager.ShowWidget()
```

<a id="sym-47150"></a>

## UE::ControlRigEditor::FTweenOverlayManager::HideWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/TweenOverlayManager.h, строка 46 · function

```
void UE::ControlRigEditor::FTweenOverlayManager::HideWidget()
```

Передаёт управление FlyoutWidgetManager.HideWidget без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 46–46

```
46 Вызывает FlyoutWidgetManager.HideWidget()
```

<a id="sym-47151"></a>

## UE::ControlRigEditor::FTweenOverlayManager::IsShowingWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/TweenOverlayManager.h, строка 47 · function

```
bool UE::ControlRigEditor::FTweenOverlayManager::IsShowingWidget() const
```

Возвращает результат FlyoutWidgetManager.IsShowingWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает FlyoutWidgetManager.IsShowingWidget()
```

<a id="sym-47152"></a>

## UE::ControlRigEditor::FTweenOverlayManager::ComputeOffsetFromWidgetCenterToSliderPosition

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/TweenOverlayManager.h, строка 65 · prototype

```
FVector2f UE::ControlRigEditor::FTweenOverlayManager::ComputeOffsetFromWidgetCenterToSliderPosition() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47142)

Комментарий исходника

```
@return Computes the offset the widget should have from the mouse cursor so the center of the slider is under it.
```

<a id="sym-47153"></a>

## UE::ControlRigEditor::FTweenOverlayManager::OnStartIndirectSliding

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/TweenOverlayManager.h, строка 68 · prototype

```
void UE::ControlRigEditor::FTweenOverlayManager::OnStartIndirectSliding()
```

[Разбор связанной реализации](symbols-0048.md#sym-47143)

Комментарий исходника

```
When using U+LMB, show move the tween overlay to the mouse.
```

<a id="sym-47154"></a>

## UE::ControlRigEditor::FTweenOverlayManager::OnStopIndirectSliding

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/TweenOverlayManager.h, строка 69 · prototype

```
void UE::ControlRigEditor::FTweenOverlayManager::OnStopIndirectSliding()
```

[Разбор связанной реализации](symbols-0048.md#sym-47144)

<a id="sym-47155"></a>

## UE::ControlRigEditor::FTweenOverlayManager::OnVisibilityChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/TweenOverlayManager.h, строка 75 · prototype

```
void UE::ControlRigEditor::FTweenOverlayManager::OnVisibilityChanged(bool bIsVisible)
```

[Разбор связанной реализации](symbols-0048.md#sym-47145)

Комментарий исходника

```
While invisible, gives precedence to SummonTweenWidget by deactivating indirect sliding (DragAnimSliderTool, U+LMB)
because by default both commands are bound to the same hotkey.
```

<a id="sym-47156"></a>

## UE::ControlRigEditor::FTweenOverlayManager::OnTweenCommandInvoked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/EditMode/Tween/TweenOverlayManager.h, строка 78 · prototype

```
void UE::ControlRigEditor::FTweenOverlayManager::OnTweenCommandInvoked()
```

[Разбор связанной реализации](symbols-0048.md#sym-47146)

Комментарий исходника

```
If the widget is hidden, temporarily shows the widget and snaps it to the cursor until the user moves the mouse away.
```

<a id="sym-47157"></a>

## FConstraintInfo::GetBrushes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 42 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION const TArray<const FSlateBrush * > & FConstraintInfo::GetBrushes()
```

Границы Ctags · строки 42–52

```
44 Объявляет — static const TArray< const FSlateBrush* > Brushes({ FAppStyle::Get().GetBrush("EditorViewport.TranslateMode"), FAppStyle::Get().GetBrush("EditorViewport.RotateMode"), FAppStyle::Get().GetBrush("EditorViewport.ScaleMode"), FAppStyle::Get().GetBrush("Icons.ConstraintManager.ParentHierarchy"), FAppStyle::Get().GetBrush("Icons.ConstraintManager.LookAt") });
51 Возвращает Brushes
```

<a id="sym-47158"></a>

## FConstraintInfo::GetConstraintToType

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 54 · function

```
const TMap<UClass *,ETransformConstraintType> & FConstraintInfo::GetConstraintToType()
```

Границы Ctags · строки 54–64

```
56 Объявляет — static const TMap< UClass*, ETransformConstraintType > ConstraintToType({ {UTickableTranslationConstraint::StaticClass(), ETransformConstraintType::Translation}, {UTickableRotationConstraint::StaticClass(), ETransformConstraintType::Rotation}, {UTickableScaleConstraint::StaticClass(), ETransformConstraintType::Scale}, {UTickableParentConstraint::StaticClass(), ETransformConstraintType::Parent}, {UTickableLookAtConstraint::StaticClass(), ETransformConstraintType::LookAt} });
63 Возвращает ConstraintToType
```

<a id="sym-47159"></a>

## FConstraintInfo::GetConfigurableConstraints

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 66 · function

```
const TArray<UTickableTransformConstraint * > & FConstraintInfo::GetConfigurableConstraints()
```

Границы Ctags · строки 66–77

```
68 Объявляет — using namespace UE::TransformConstraintUtil;
69 Объявляет — static TArray< UTickableTransformConstraint* > ConfigurableConstraints({ GetConfig(UTickableTranslationConstraint::StaticClass()), GetConfig(UTickableRotationConstraint::StaticClass()), GetConfig(UTickableScaleConstraint::StaticClass()), GetConfig(UTickableParentConstraint::StaticClass()), GetConfig(UTickableLookAtConstraint::StaticClass()), });
76 Возвращает ConfigurableConstraints
```

<a id="sym-47160"></a>

## FConstraintInfo::GetBrush

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 79 · function

```
const FSlateBrush * FConstraintInfo::GetBrush(uint8 InType)
```

AST · строки 79–88

```
81 Объявляет — static const UEnum* ETransformConstraintTypeEnum = StaticEnum<ETransformConstraintType>();
82 Если (ETransformConstraintTypeEnum->IsValidEnumValue(InType))
84   Возвращает GetBrushes()[InType]
87 Возвращает FAppStyle::Get().GetDefaultBrush()
```

<a id="sym-47161"></a>

## FConstraintInfo::GetType

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 90 · function

```
int8 FConstraintInfo::GetType(UClass * InClass)
```

AST · строки 90–97

```
92 Если (const ETransformConstraintType* TransformConstraint = GetConstraintToType().Find(InClass))
94   Возвращает static_cast<int8>(*TransformConstraint)
96 Возвращает -1
```

<a id="sym-47162"></a>

## FConstraintInfo::GetConfigurable

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 99 · function

```
UTickableTransformConstraint * FConstraintInfo::GetConfigurable(ETransformConstraintType InType)
```

AST · строки 99–108

```
101 Объявляет — static const UEnum* ETransformConstraintTypeEnum = StaticEnum<ETransformConstraintType>();
102 Объявляет — const uint8 ConstraintType = static_cast<uint8>(InType);
103 Если (ETransformConstraintTypeEnum->IsValidEnumValue(ConstraintType))
105   Возвращает GetConfigurableConstraints()[ConstraintType]
107 Возвращает nullptr
```

<a id="sym-47163"></a>

## UE::Private::GetCurrentWorld

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 112 · function

```
UWorld * UE::Private::GetCurrentWorld()
```

AST · строки 112–115

```
114 Возвращает GCurrentLevelEditingViewportClient ? GCurrentLevelEditingViewportClient->GetWorld() : nullptr
```

<a id="sym-47164"></a>

## UE::Private::GetCurrentSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 119 · function

```
TArray<AActor * > UE::Private::GetCurrentSelection()
```

AST · строки 119–133

```
121 Объявляет — const UWorld* World = GetCurrentWorld();
122 Объявляет — const ULevel* CurrentLevel = IsValid(World) ? World->GetCurrentLevel() : nullptr;
123 Если (!CurrentLevel)
125   Объявляет — static const TArray<AActor*> DummyArray;
126   Возвращает DummyArray
129 Возвращает ObjectPtrDecay(CurrentLevel->Actors).FilterByPredicate( [](const AActor* Actor) { return IsValid(Actor) && Actor->IsSelected(); })
```

<a id="sym-47165"></a>

## UE::Private::GetCurrentSelection::__anon1e2387370102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 130 · function

```
UE::Private::GetCurrentSelection::__anon1e2387370102(const AActor* Actor)
```

Лямбда AST · строки 130–132

```
129 Захват лямбды — []
131 Возвращает IsValid(Actor) && Actor->IsSelected()
```

<a id="sym-47166"></a>

## UE::Private::GetSequencerChecked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 135 · function

```
TWeakPtr<ISequencer> UE::Private::GetSequencerChecked()
```

AST · строки 135–150

```
137 Объявляет — const TWeakPtr<ISequencer> WeakSequencer = AnimationEditMode::GetSequencer();
138 Если (!WeakSequencer.IsValid() || !WeakSequencer.Pin()->GetFocusedMovieSceneSequence())
140   Возвращает nullptr
143 Объявляет — const UMovieScene* MovieScene = WeakSequencer.Pin()->GetFocusedMovieSceneSequence()->GetMovieScene();
144 Если (!MovieScene)
146   Возвращает nullptr
149 Возвращает WeakSequencer
```

<a id="sym-47167"></a>

## UE::Private::GetConstrainable

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 152 · function

```
void UE::Private::GetConstrainable(AActor * InActor,FConstrainable & InOutConstrainable)
```

AST · строки 152–233

```
154 Записывает в InOutConstrainable значение FConstrainable()
156 Если (!InActor)
158   Завершает вызов без значения
161 Записывает в InOutConstrainable.Actor значение InActor
162 Записывает в InOutConstrainable.Object значение InActor
165 Объявляет — const TInlineComponentArray<USceneComponent*> Components = InActor->IsA<AControlRigShapeActor>() ? TInlineComponentArray<USceneComponent*>() : TInlineComponentArray<USceneComponent*>(InActor);
167 Объявляет — const TArray<USceneComponent*> ComponentsWithSockets = Components.FilterByPredicate([](const USceneComponent* Component) { return Component->HasAnySockets(); });
173 Объявляет — const int32 NumComponentsWithSockets = ComponentsWithSockets.Num();
174 Если (NumComponentsWithSockets == 0)
176   Завершает вызов без значения
180 Объявляет — auto CreateMenu = [](const TSharedRef<SWidget>& InContent, const FVector2D& InLocation) { const FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor"); const TSharedPtr< ILevelEditor > LevelEditor = LevelEditorModule.GetFirstLevelEditor(); FSlateApplication::Get().PushMenu( LevelEditor.ToSharedRef(), FWidgetPath(), InContent, InLocation, FPopupTransitionEffect( FPopupTransitionEffect::ContextMenu ) ); };
193 Объявляет — auto GetSocketChooserWidget = [&InOutConstrainable](USceneComponent* Component) { return SNew(SSocketChooserPopup) .SceneComponent( Component ) .OnSocketChosen_Lambda([&InOutConstrainable, Component](FName InSocketName) { InOutConstrainable.Object = Component; InOutConstrainable.Socket = InSocketName; }); };
205 Объявляет — const FVector2D SummonLocation = FSlateApplication::Get().GetCursorPos();
208 Если (NumComponentsWithSockets == 1)
210   Возвращает CreateMenu( GetSocketChooserWidget(ComponentsWithSockets[0]), FSlateApplication::Get().GetCursorPos())
214 Объявляет — static constexpr bool CloseAfterSelection = true;
215 Объявляет — FMenuBuilder MenuBuilder(CloseAfterSelection, nullptr);
216 Вызывает MenuBuilder.BeginSection("ChooseComp", LOCTEXT("ChooseComponentSection", "Choose Component"))
218 Перебор — for (USceneComponent* Component: ComponentsWithSockets)
220   Вызывает MenuBuilder.AddMenuEntry(FText::FromName(Component->GetFName()), FText(), FSlateIconFinder::FindIconForClass(Component->GetClass(), TEXT("SCS.Component")), FUIAction(FExecuteAction::CreateLambda([CreateMenu, GetSocketChooserWidget, Component]() { CreateMenu(GetSocketChooserWidget(Component), FSlateApplication::Get().GetCursorPos()); })), NAME_None, EUserInterfaceActionType::Button)
231 Вызывает MenuBuilder.EndSection()
232 Вызывает CreateMenu(MenuBuilder.MakeWidget(), SummonLocation)
```

<a id="sym-47168"></a>

## UE::Private::GetConstrainable::__anon1e2387370202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 168 · function

```
UE::Private::GetConstrainable::__anon1e2387370202(const USceneComponent* Component)
```

Лямбда AST · строки 168–170

```
167 Захват лямбды — []
169 Возвращает Component->HasAnySockets()
```

<a id="sym-47169"></a>

## UE::Private::GetConstrainable::__anon1e2387370302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 181 · function

```
UE::Private::GetConstrainable::__anon1e2387370302(const TSharedRef<SWidget>& InContent, const FVector2D& InLocation)
```

Лямбда AST · строки 181–190

```
180 Захват лямбды — []
182 Объявляет — const FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
183 Объявляет — const TSharedPtr< ILevelEditor > LevelEditor = LevelEditorModule.GetFirstLevelEditor();
184 Вызывает FSlateApplication::Get().PushMenu( LevelEditor.ToSharedRef(), FWidgetPath(), InContent, InLocation, FPopupTransitionEffect( FPopupTransitionEffect::ContextMenu ) )
```

<a id="sym-47170"></a>

## UE::Private::GetConstrainable::__anon1e2387370402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 194 · function

```
UE::Private::GetConstrainable::__anon1e2387370402(USceneComponent* Component)
```

Лямбда AST · строки 194–202

```
193 Захват лямбды — [&InOutConstrainable]
195 Возвращает SNew(SSocketChooserPopup) .SceneComponent( Component ) .OnSocketChosen_Lambda([&InOutConstrainable, Component](FName InSocketName) { InOutConstrainable.Object = Component; InOutConstrainable.Socket = InSocketName; })
```

<a id="sym-47171"></a>

## UE::Private::GetConstrainable::__anon1e2387370402::__anon1e2387370502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 198 · function

```
UE::Private::GetConstrainable::__anon1e2387370402::__anon1e2387370502(FName InSocketName)
```

Лямбда AST · строки 198–201

```
197 Захват лямбды — [&InOutConstrainable, Component]
199 Записывает в InOutConstrainable.Object значение Component
200 Записывает в InOutConstrainable.Socket значение InSocketName
```

<a id="sym-47172"></a>

## UE::Private::GetConstrainable::__anon1e2387370602

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 224 · function

```
UE::Private::GetConstrainable::__anon1e2387370602()
```

Лямбда AST · строки 224–226

```
223 Захват лямбды — [CreateMenu, GetSocketChooserWidget, Component]
225 Вызывает CreateMenu(GetSocketChooserWidget(Component), FSlateApplication::Get().GetCursorPos())
```

<a id="sym-47173"></a>

## UE::Private::CreateConstraint

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 235 · function

```
bool UE::Private::CreateConstraint(const TArray<AActor * > & InChildren,const FConstrainable & InParent,const ETransformConstraintType InConstraintType,const bool bUseDefault)
```

AST · строки 235–295

```
237 Объявляет — UObject* Parent = InParent.Object.Get();
238 Объявляет — UWorld* World = GetCurrentWorld();
240 Если (!Parent || !IsValid(World))
242   Возвращает false
245 Если (InChildren.IsEmpty())
247   Возвращает false
250 Объявляет — const TWeakPtr<ISequencer> WeakSequencer = GetSequencerChecked();
252 Объявляет — bool bCreated = false;
253 Перебор — for (AActor* Child: InChildren)
255   Если (Child != InParent.Object)
258     Объявляет — FScopedTransaction Transaction(LOCTEXT("CreateConstraintKey", "Create Constraint Key"));
260     Объявляет — TUniquePtr<FControlRigDismissDependencyDialogGuard> DependencyDialogGuard;
261     Объявляет — TFunction<void()> ValidDependency;
262     Объявляет — const AControlRigShapeActor* ChildActor = Cast<AControlRigShapeActor>(Child);
263     Если (const UControlRig* ControlRig = ChildActor ? ChildActor->ControlRig.Get() : nullptr)
266       Записывает в DependencyDialogGuard значение MakeUnique<FControlRigDismissDependencyDialogGuard>(ControlRig->GetHierarchy())
267       Записывает в ValidDependency значение [&DependencyDialogGuard]() { DependencyDialogGuard.Reset(); }
273     Объявляет — UTickableTransformConstraint* Constraint = TransformConstraintUtil::CreateAndAddFromObjects( World, Parent, InParent.Socket, Child, NAME_None, InConstraintType, true, bUseDefault, ValidDependency);
276     Если (Constraint)
278       Записывает в bCreated значение true
280       Если (WeakSequencer.IsValid())
282         Объявляет — const UConstraintCreationOptions* Options = bUseDefault ? GetDefault<UConstraintCreationOptions>() : nullptr;
283         Вызывает FControlRigParameterTrackEditor::AddConstraintToSequencer(WeakSequencer.Pin(), Constraint, Options)
285       Иначе
287         Объявляет — FConstraintsManagerController& Controller = FConstraintsManagerController::Get(World);
288         Вызывает Controller.StaticConstraintCreated(Constraint)
294 Возвращает bCreated
```

<a id="sym-47174"></a>

## UE::Private::CreateConstraint::__anon1e2387370702

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 268 · function

```
UE::Private::CreateConstraint::__anon1e2387370702()
```

Лямбда AST · строки 268–270

```
267 Захват лямбды — [&DependencyDialogGuard]
269 Вызывает DependencyDialogGuard.Reset()
```

<a id="sym-47175"></a>

## UE::Private::IsActorConstrainable

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 297 · function

```
bool UE::Private::IsActorConstrainable(const AActor * InActor)
```

AST · строки 297–310

```
299 Если (!InActor)
301   Возвращает false
304 Если (!InActor->GetRootComponent())
306   Возвращает false
309 Возвращает true
```

<a id="sym-47176"></a>

## SConstraintMenuEntry::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 319 · function

```
void SConstraintMenuEntry::Construct(const FArguments & InArgs,const ETransformConstraintType & InType)
```

AST · строки 319–402

```
323 Записывает в ConstraintType значение InType
324 Записывает в OnConstraintCreated значение InArgs._OnConstraintCreated
325 Записывает в OnGetParent значение InArgs._OnGetParent
327 Объявляет — const FButtonStyle& ButtonStyle = FAppStyle::Get().GetWidgetStyle<FButtonStyle>( "Menu.Button" );
330 Объявляет — const UEnum* ETransformConstraintTypeEnum = StaticEnum<ETransformConstraintType>();
331 Объявляет — const FString TypeStr = ETransformConstraintTypeEnum->GetNameStringByValue((uint8)ConstraintType);
334 Объявляет — const FString ToolTipStr = FString::Printf(TEXT("Create new %s constraint."), *TypeStr);
335 Объявляет — const TSharedPtr<IToolTip> ToolTip = FSlateApplicationBase::Get().MakeToolTip(FText::FromString(ToolTipStr));
337 Объявляет — const float MenuIconSize = FAppStyle::Get().GetFloat("Menu.MenuIconSize");
339 Операция — ChildSlot .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() [ SNew(SBorder) .BorderImage_Lambda( [this, &ButtonStyle] { if (bIsPressed) { return &ButtonStyle.Pressed; } if (IsHovered()) { return &ButtonStyle.Hovered; } return &ButtonStyle.Normal; }) .ForegroundColor(FLinearColor::White) .ToolTip( ToolTip ) [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() .Padding(14.0f, 0.f, 10.f, 0.0f) .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(MenuIconSize) .HeightOverride(MenuIconSize) [ SNew(SImage) .Image(FConstraintInfo::GetBrush((uint8)ConstraintType)) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] ] + SHorizontalBox::Slot() .FillWidth(1.f) .Padding(1.f, 0.f, 25.f, 0.f) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew( STextBlock ) .ColorAndOpacity(FSlateColor::UseForeground()) .Text_Lambda( [TypeStr] { return FText::FromString(TypeStr); } ) ] ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(FMargin(0.f, 1.f, 0.f, 1.f)) .AutoWidth() [ SNew(SComboButton) .ComboButtonStyle(FControlRigEditorStyle::Get(), "ConstraintManager.ComboButton") .MenuContent() [ GenerateConstraintDefaultWidget() ] ] ]
```

<a id="sym-47177"></a>

## SConstraintMenuEntry::Construct::__anon1e2387370802

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 349 · function

```
SConstraintMenuEntry::Construct::__anon1e2387370802
```

Лямбда AST · строки 349–353

```
348 Захват лямбды — [this, &ButtonStyle]
350 Если (bIsPressed)
350   Возвращает &ButtonStyle.Pressed
351 Если (IsHovered())
351   Возвращает &ButtonStyle.Hovered
352 Возвращает &ButtonStyle.Normal
```

<a id="sym-47178"></a>

## SConstraintMenuEntry::Construct::__anon1e2387370902

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 383 · function

```
SConstraintMenuEntry::Construct::__anon1e2387370902
```

Лямбда AST · строки 383–383

```
383 Захват лямбды — [TypeStr]
383 Возвращает FText::FromString(TypeStr)
```

<a id="sym-47179"></a>

## SConstraintMenuEntry::OnMouseButtonDown

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 404 · function

```
FReply SConstraintMenuEntry::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 404–414

```
406 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
408   Записывает в bIsPressed значение true
409   Объявляет — static constexpr bool bUseMutableDefault = false;
410   Возвращает CreateFromSelectionOrPicker(bUseMutableDefault)
413 Возвращает FReply::Unhandled()
```

<a id="sym-47180"></a>

## SConstraintMenuEntry::GenerateConstraintDefaultWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 416 · function

```
TSharedRef<SWidget> SConstraintMenuEntry::GenerateConstraintDefaultWidget()
```

AST · строки 416–535

```
421 Объявляет — static FDetailsViewArgs DetailsViewArgs;
423 Записывает в DetailsViewArgs.bAllowSearch значение false
424 Записывает в DetailsViewArgs.bCustomFilterAreaLocation значение true
425 Записывает в DetailsViewArgs.bCustomNameAreaLocation значение true
426 Записывает в DetailsViewArgs.bHideSelectionTip значение true
427 Записывает в DetailsViewArgs.bLockable значение false
428 Записывает в DetailsViewArgs.bSearchInitialKeyFocus значение true
429 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
430 Записывает в DetailsViewArgs.bShowOptions значение false
431 Записывает в DetailsViewArgs.bShowModifiedPropertiesOption значение false
432 Записывает в DetailsViewArgs.ColumnWidth значение 0.45f
433 Записывает в DetailsViewArgs.bAllowMultipleTopLevelObjects значение true
436 Объявляет — TSharedRef<IDetailsView> DetailsView = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor").CreateDetailView(DetailsViewArgs);
438 Записывает в ConfigurableConstraint значение FConstraintInfo::GetConfigurable(ConstraintType)
440 Если (!ensure(ConfigurableConstraint))
442   Возвращает SNullWidget::NullWidget
446 Объявляет — const bool bIsLookAtConstraint = ConfigurableConstraint->GetClass() == UTickableLookAtConstraint::StaticClass();
447 Объявляет — const auto PropertyVisibility = FIsPropertyVisible::CreateLambda( [bIsLookAtConstraint](const FPropertyAndParent& InPropertyAndParent) { const FName PropertyName = InPropertyAndParent.Property.GetFName(); // hide active property static const FName ActivePropName = GET_MEMBER_NAME_CHECKED(UTickableTransformConstraint, Active); if (PropertyName == ActivePropName) { return false; } // hide offset properties for look at constraints if (bIsLookAtConstraint) { static const FName MaintainOffsetPropName = GET_MEMBER_NAME_CHECKED(UTickableTransformConstraint, bMaintainOffset); static const FName DynamicOffsetPropName = GET_MEMBER_NAME_CHECKED(UTickableTransformConstraint, bDynamicOffset); if (PropertyName == MaintainOffsetPropName || PropertyName == DynamicOffsetPropName) { return false; } } static const FName SequencerOptionsPropName = GET_MEMBER_NAME_CHECKED(UConstraintCreationOptions, SequencerOptions); if (PropertyName == SequencerOptionsPropName) { TWeakPtr<ISequencer> WeakSequencer = UE::Private::GetSequencerChecked(); return UE::Private::GetSequencerChecked().IsValid(); } return true; });
479 Вызывает DetailsView->SetIsPropertyVisibleDelegate(PropertyVisibility)
481 Объявляет — TArray<UObject*> Objects( { ConfigurableConstraint, GetMutableDefault<UConstraintCreationOptions>() });
486 Вызывает DetailsView->SetObjects(Objects)
488 Возвращает SNew(SBorder) .Visibility(EVisibility::Visible) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SNew( SVerticalBox ) + SVerticalBox::Slot() .AutoHeight() .VAlign( VAlign_Center ) [ SNew(SBox) .WidthOverride(350.f) // Make all the menus have a consistent size & prevent details from being too narrow to read the property texts. [ DetailsView ] ] + SVerticalBox::Slot() .AutoHeight() .Padding( 0.0f, 1.0f ) .VAlign( VAlign_Center ) [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() .FillWidth(1.f) .HAlign(HAlign_Fill) [ SNew(SSpacer) ] +SHorizontalBox::Slot() .Padding(16.f, 1.f) .AutoWidth() [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(LOCTEXT("CreateButtonLabel", "Create")) .OnClicked_Lambda([this]() { static constexpr bool bUseMutableDefault = true; return CreateFromSelectionOrPicker(bUseMutableDefault); }) ] ] ]
```

<a id="sym-47181"></a>

## SConstraintMenuEntry::GenerateConstraintDefaultWidget::__anon1e2387370a02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 449 · function

```
SConstraintMenuEntry::GenerateConstraintDefaultWidget::__anon1e2387370a02(const FPropertyAndParent& InPropertyAndParent)
```

Лямбда AST · строки 449–478

```
448 Захват лямбды — [bIsLookAtConstraint]
450 Объявляет — const FName PropertyName = InPropertyAndParent.Property.GetFName();
453 Объявляет — static const FName ActivePropName = GET_MEMBER_NAME_CHECKED(UTickableTransformConstraint, Active);
454 Если (PropertyName == ActivePropName)
456   Возвращает false
460 Если (bIsLookAtConstraint)
462   Объявляет — static const FName MaintainOffsetPropName = GET_MEMBER_NAME_CHECKED(UTickableTransformConstraint, bMaintainOffset);
463   Объявляет — static const FName DynamicOffsetPropName = GET_MEMBER_NAME_CHECKED(UTickableTransformConstraint, bDynamicOffset);
464   Если (PropertyName == MaintainOffsetPropName || PropertyName == DynamicOffsetPropName)
466     Возвращает false
470 Объявляет — static const FName SequencerOptionsPropName = GET_MEMBER_NAME_CHECKED(UConstraintCreationOptions, SequencerOptions);
471 Если (PropertyName == SequencerOptionsPropName)
473   Объявляет — TWeakPtr<ISequencer> WeakSequencer = UE::Private::GetSequencerChecked();
474   Возвращает UE::Private::GetSequencerChecked().IsValid()
477 Возвращает true
```

<a id="sym-47182"></a>

## SConstraintMenuEntry::GenerateConstraintDefaultWidget::__anon1e2387370b02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 528 · function

```
SConstraintMenuEntry::GenerateConstraintDefaultWidget::__anon1e2387370b02()
```

Лямбда AST · строки 528–531

```
527 Захват лямбды — [this]
529 Объявляет — static constexpr bool bUseMutableDefault = true;
530 Возвращает CreateFromSelectionOrPicker(bUseMutableDefault)
```

<a id="sym-47183"></a>

## SConstraintMenuEntry::OnMouseButtonUp

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 537 · function

```
FReply SConstraintMenuEntry::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 537–545

```
539 Если ( MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton )
541   Записывает в bIsPressed значение false
544 Возвращает FReply::Unhandled()
```

<a id="sym-47184"></a>

## SConstraintMenuEntry::OnDragDetected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 547 · function

```
FReply SConstraintMenuEntry::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 547–551

```
549 Записывает в bIsPressed значение false
550 Возвращает FReply::Handled()
```

<a id="sym-47185"></a>

## SConstraintMenuEntry::CreateFromSelectionOrPicker

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 553 · function

```
FReply SConstraintMenuEntry::CreateFromSelectionOrPicker(const bool bUseDefault) const
```

AST с фрагментами · строки 553–581

```
557 Операция — ON_SCOPE_EXIT { FSlateApplication::Get().DismissAllMenus(); }
560 Объявляет — const FConstrainable Parent = OnGetParent.IsBound() ? OnGetParent.Execute() : FConstrainable();
561 Если (Parent.Object.IsValid())
563   Объявляет — const TArray<AActor*> Children = UE::Private::GetCurrentSelection();
564   Объявляет — const bool bCreated = UE::Private::CreateConstraint(Children, Parent, ConstraintType, bUseDefault);
565   Если (!bCreated)
567     Возвращает FReply::Unhandled()
571   Если (OnConstraintCreated.IsBound())
573     Вызывает OnConstraintCreated.Execute()
576   Возвращает FReply::Handled()
580 Возвращает CreateSelectionPicker(bUseDefault)
```

<a id="sym-47186"></a>

## SConstraintMenuEntry::CreateSelectionPicker

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 583 · function

```
FReply SConstraintMenuEntry::CreateSelectionPicker(const bool bUseDefault) const
```

AST · строки 583–608

```
585 Операция — struct FCreationArgs { FOnConstraintCreated CreationDelegate; ETransformConstraintType ConstraintType = ETransformConstraintType::Parent; bool bUseDefault = false; }
592 Объявляет — FCreationArgs Args;
593 Записывает в Args.CreationDelegate значение OnConstraintCreated
594 Записывает в Args.ConstraintType значение ConstraintType
595 Записывает в Args.bUseDefault значение bUseDefault
597 Объявляет — static const FActorPickerModeModule& ActorPickerMode = FModuleManager::Get().GetModuleChecked<FActorPickerModeModule>("ActorPickerMode");
599 Вызывает ActorPickerMode.BeginActorPickingMode( FOnGetAllowedClasses(), FOnShouldFilterActor(), FOnActorSelected::CreateLambda([Args](AActor* InActor) { OnParentPicked(InActor, Args.CreationDelegate, Args.ConstraintType, Args.bUseDefault); }) )
607 Возвращает FReply::Handled()
```

<a id="sym-47187"></a>

## SConstraintMenuEntry::CreateSelectionPicker::__anon1e2387370c02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 603 · function

```
SConstraintMenuEntry::CreateSelectionPicker::__anon1e2387370c02(AActor* InActor)
```

Лямбда AST · строки 603–605

```
602 Захват лямбды — [Args]
604 Вызывает OnParentPicked(InActor, Args.CreationDelegate, Args.ConstraintType, Args.bUseDefault)
```

<a id="sym-47188"></a>

## SConstraintMenuEntry::OnParentPicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 610 · function

```
void SConstraintMenuEntry::OnParentPicked(AActor * InParent,const FOnConstraintCreated & InCreationDelegate,const ETransformConstraintType InConstraintType,const bool bUseDefault)
```

AST · строки 610–722

```
616 Объявляет — using namespace UE::Private;
618 Если (!InParent)
620   Завершает вызов без значения
623 Объявляет — const UEnum* ETransformConstraintTypeEnum = StaticEnum<ETransformConstraintType>();
624 Если (!ETransformConstraintTypeEnum->IsValidEnumValue(static_cast<int64>(InConstraintType)))
626   Завершает вызов без значения
630 Объявляет — const TArray<AActor*> Selection = GetCurrentSelection();
631 Если (Selection.IsEmpty())
633   Завершает вызов без значения
637 Объявляет — auto CreateConstraint = [InCreationDelegate, InConstraintType, bUseDefault]( const TArray<AActor*>& Selection, UObject* InParent, const FName& InSocketName) { FConstrainable Parent; Parent.Object = InParent; Parent.Socket = InSocketName; const bool bCreated = UE::Private::CreateConstraint(Selection, Parent, InConstraintType, bUseDefault); // update list if (bCreated && InCreationDelegate.IsBound()) { InCreationDelegate.Execute(); } };
654 Объявляет — const TInlineComponentArray<USceneComponent*> Components = InParent->IsA<AControlRigShapeActor>() ? TInlineComponentArray<USceneComponent*>() : TInlineComponentArray<USceneComponent*>(InParent);
656 Объявляет — const TArray<USceneComponent*> ComponentsWithSockets = Components.FilterByPredicate([](const USceneComponent* Component) { return Component->HasAnySockets(); });
660 Объявляет — const int32 NumComponentsWithSockets = ComponentsWithSockets.Num();
663 Если (NumComponentsWithSockets == 0)
665   Возвращает CreateConstraint(Selection, InParent, NAME_None)
669 Объявляет — auto CreateMenu = [](const TSharedRef<SWidget>& InContent, const FVector2D& InLocation) { const FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor"); const TSharedPtr< ILevelEditor > LevelEditor = LevelEditorModule.GetFirstLevelEditor(); FSlateApplication::Get().PushMenu( LevelEditor.ToSharedRef(), FWidgetPath(), InContent, InLocation, FPopupTransitionEffect( FPopupTransitionEffect::ContextMenu ) ); };
682 Объявляет — auto GetSocketChooserWidget = [CreateConstraint, Selection](USceneComponent* Component) { return SNew(SSocketChooserPopup) .SceneComponent( Component ) .OnSocketChosen_Lambda([CreateConstraint, Selection, Component](FName InSocketName) { CreateConstraint(Selection, Component, InSocketName); }); };
693 Объявляет — FVector2D SummonLocation = FSlateApplication::Get().GetCursorPos();
694 Обновляет SummonLocation.Y операцией += с 4 * FSlateApplication::Get().GetCursorSize().Y
697 Если (NumComponentsWithSockets == 1)
699   Возвращает CreateMenu( GetSocketChooserWidget(ComponentsWithSockets[0]), SummonLocation)
703 Объявляет — static constexpr bool CloseAfterSelection = true;
704 Объявляет — FMenuBuilder MenuBuilder(CloseAfterSelection, nullptr);
705 Вызывает MenuBuilder.BeginSection("ChooseComp", LOCTEXT("ChooseComponentSection", "Choose Component"))
707 Перебор — for (USceneComponent* Component: ComponentsWithSockets)
709   Вызывает MenuBuilder.AddMenuEntry(FText::FromName(Component->GetFName()), FText(), FSlateIconFinder::FindIconForClass(Component->GetClass(), TEXT("SCS.Component")), FUIAction(FExecuteAction::CreateLambda([CreateMenu, GetSocketChooserWidget, Component]() { CreateMenu(GetSocketChooserWidget(Component), FSlateApplication::Get().GetCursorPos()); })), NAME_None, EUserInterfaceActionType::Button)
720 Вызывает MenuBuilder.EndSection()
721 Вызывает CreateMenu(MenuBuilder.MakeWidget(), SummonLocation)
```

<a id="sym-47189"></a>

## SConstraintMenuEntry::OnParentPicked::__anon1e2387370d02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 639 · function

```
SConstraintMenuEntry::OnParentPicked::__anon1e2387370d02( const TArray<AActor*>& Selection, UObject* InParent, const FName& InSocketName)
```

Лямбда AST · строки 639–651

```
637 Захват лямбды — [InCreationDelegate, InConstraintType, bUseDefault]
640 Объявляет — FConstrainable Parent;
641 Записывает в Parent.Object значение InParent
642 Записывает в Parent.Socket значение InSocketName
644 Объявляет — const bool bCreated = UE::Private::CreateConstraint(Selection, Parent, InConstraintType, bUseDefault);
647 Если (bCreated && InCreationDelegate.IsBound())
649   Вызывает InCreationDelegate.Execute()
```

<a id="sym-47190"></a>

## SConstraintMenuEntry::OnParentPicked::__anon1e2387370e02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 657 · function

```
SConstraintMenuEntry::OnParentPicked::__anon1e2387370e02(const USceneComponent* Component)
```

Лямбда AST · строки 657–659

```
656 Захват лямбды — []
658 Возвращает Component->HasAnySockets()
```

<a id="sym-47191"></a>

## SConstraintMenuEntry::OnParentPicked::__anon1e2387370f02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 670 · function

```
SConstraintMenuEntry::OnParentPicked::__anon1e2387370f02(const TSharedRef<SWidget>& InContent, const FVector2D& InLocation)
```

Лямбда AST · строки 670–679

```
669 Захват лямбды — []
671 Объявляет — const FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
672 Объявляет — const TSharedPtr< ILevelEditor > LevelEditor = LevelEditorModule.GetFirstLevelEditor();
673 Вызывает FSlateApplication::Get().PushMenu( LevelEditor.ToSharedRef(), FWidgetPath(), InContent, InLocation, FPopupTransitionEffect( FPopupTransitionEffect::ContextMenu ) )
```

<a id="sym-47192"></a>

## SConstraintMenuEntry::OnParentPicked::__anon1e2387371002

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 683 · function

```
SConstraintMenuEntry::OnParentPicked::__anon1e2387371002(USceneComponent* Component)
```

Лямбда AST · строки 683–690

```
682 Захват лямбды — [CreateConstraint, Selection]
684 Возвращает SNew(SSocketChooserPopup) .SceneComponent( Component ) .OnSocketChosen_Lambda([CreateConstraint, Selection, Component](FName InSocketName) { CreateConstraint(Selection, Component, InSocketName); })
```

<a id="sym-47193"></a>

## SConstraintMenuEntry::OnParentPicked::__anon1e2387371002::__anon1e2387371102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 687 · function

```
SConstraintMenuEntry::OnParentPicked::__anon1e2387371002::__anon1e2387371102(FName InSocketName)
```

Лямбда AST · строки 687–689

```
686 Захват лямбды — [CreateConstraint, Selection, Component]
688 Вызывает CreateConstraint(Selection, Component, InSocketName)
```

<a id="sym-47194"></a>

## SConstraintMenuEntry::OnParentPicked::__anon1e2387371202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 713 · function

```
SConstraintMenuEntry::OnParentPicked::__anon1e2387371202()
```

Лямбда AST · строки 713–715

```
712 Захват лямбды — [CreateMenu, GetSocketChooserWidget, Component]
714 Вызывает CreateMenu(GetSocketChooserWidget(Component), FSlateApplication::Get().GetCursorPos())
```

<a id="sym-47195"></a>

## SEditableConstraintItem::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 728 · function

```
void SEditableConstraintItem::Construct(const FArguments & InArgs,const TSharedPtr<FEditableConstraintItem> & InItem,TSharedPtr<SConstraintsEditionWidget> InConstraintsWidget)
```

AST · строки 728–996

```
733 Объявляет — using namespace UE::Private;
735 Записывает в ConstraintItem значение InItem
736 Записывает в ConstraintsWidget значение InConstraintsWidget
738 Объявляет — static const FSlateBrush* RoundedBoxBrush = FControlRigEditorStyle::Get().GetBrush(TEXT("ControlRig.SpacePicker.RoundedRect"));
741 Объявляет — const uint8 ConstraintType = static_cast<uint8>(InItem->Type);
743 Объявляет — const FSimpleDelegate OnConstraintRemoved = FSimpleDelegate::CreateLambda([this]() { if(ConstraintsWidget.IsValid()) { ConstraintsWidget.Pin()->RemoveItem(ConstraintItem); } });
752 Объявляет — auto GetConstraint = [this]() -> UTickableConstraint* { UWorld* World = GetCurrentWorld(); if (!IsValid(World)) { return nullptr; } const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(World); UTickableConstraint* Constraint = ConstraintItem->Constraint.Get(); int32 Index = Controller.GetConstraintsArray().Find(Constraint); if (Index == INDEX_NONE) { return nullptr; } return Constraint; };
769 Объявляет — TWeakObjectPtr<UTickableConstraint> Constraint = GetConstraint();
771 Объявляет — UWorld* World = GetCurrentWorld();
774 Объявляет — TWeakPtr<ISequencer> WeakSequencer = GetSequencerChecked();
777 Объявляет — UConstraintsManager* Manager = UConstraintsManager::Find(World);
780 Объявляет — FString ParentLabel(TEXT("undefined")), ChildLabel(TEXT("undefined"));
781 Объявляет — FString ParentFullLabel = ParentLabel, ChildFullLabel = ChildLabel;
782 Если (IsValid(Constraint.Get()))
784   Вызывает Constraint->GetFullLabel().Split(HandleLabelDelimiter, &ParentFullLabel, &ChildFullLabel)
788 Операция — ChildSlot .Padding(FMargin(8.f, 2.f, 12.f, 2.f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .Padding(0) [ SNew(SBorder) .Padding(FMargin(5.0, 2.0, 5.0, 2.0)) .BorderImage(RoundedBoxBrush) .BorderBackgroundColor_Lambda([Manager, World,Constraint]() { if (!Constraint.IsValid() || !IsValid(Constraint.Get())) { return FStyleColors::Transparent; } if (Manager && Manager->IsStaticConstraint(Constraint.Get())) { return FSlateColor(FLinearColor::Green * 0.5); } return Constraint->IsFullyActive() ? FStyleColors::Select : FStyleColors::Transparent; }) .Content() [ SNew(SHorizontalBox) // constraint icon + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(FMargin(0.f, 0.f, 3.f, 0.f)) [ SNew(SImage) .Image(FConstraintInfo::GetBrush(ConstraintType)) .ColorAndOpacity(FSlateColor::UseForeground()) ] // constraint name + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(0) [ SNew( STextBlock ) .Text_Lambda( [Constraint, ParentLabel, ChildLabel]() { FString CurrentParentLabel = ParentLabel, CurrentChildLabel = ChildLabel; if (Constraint.IsValid() && IsValid(Constraint.Get()) && Constraint->IsValid()) { FString Label = Constraint->GetLabel(); Label.Split(HandleLabelDelimiter, &CurrentParentLabel, &CurrentChildLabel); } static constexpr TCHAR LabelFormat[] = TEXT("%s <-- %s"); const FString Label = FString::Printf(LabelFormat, *CurrentParentLabel, *CurrentChildLabel); return FText::FromString(Label); }) .Font_Lambda([Constraint]() { if (!Constraint.IsValid() || !IsValid(Constraint.Get())) { return IDetailLayoutBuilder::GetDetailFont(); } return Constraint->Active ? IDetailLayoutBuilder::GetDetailFont() : IDetailLayoutBuilder::GetDetailFontItalic(); }) .ToolTipText_Lambda( [Constraint, ParentFullLabel, ChildFullLabel]() { if (!Constraint.IsValid() || !IsValid(Constraint.Get())) { return FText(); } static constexpr TCHAR ToolTipFormat[] = TEXT("%s constraint between parent '%s' and child '%s'."); const FString TypeLabel = Constraint->GetTypeLabel(); const FString FullLabel = FString::Printf(ToolTipFormat, *TypeLabel, *ParentFullLabel, *ChildFullLabel); return FText::FromString(FullLabel); }) ] ] ] + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SSpacer) ] // add key + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(0) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), TEXT("SimpleButton")) .ContentPadding(0) .OnClicked_Lambda( [Constraint, WeakSequencer]() { if (!Constraint.IsValid() || !IsValid(Constraint.Get())) { return FReply::Handled(); } if (!WeakSequencer.IsValid()) { return FReply::Handled(); } if (UTickableTransformConstraint* TransformConstraint = Cast<UTickableTransformConstraint>(Constraint)) { FScopedTransaction Transaction(LOCTEXT("CreateConstraintKey", "Create Constraint Key")); FMovieSceneConstraintChannelHelper::SmartConstraintKey(WeakSequencer.Pin(), TransformConstraint,TOptional<bool>(), TOptional<FFrameNumber>()); } return FReply::Handled(); }) .IsEnabled_Lambda([WeakSequencer]() { return WeakSequencer.IsValid(); }) .Visibility_Lambda([WeakSequencer]() { const bool bIsKeyframingAvailable = WeakSequencer.IsValid(); return bIsKeyframingAvailable ? EVisibility::Visible : EVisibility::Hidden; }) .ToolTipText(LOCTEXT("KeyConstraintToolTip", "Add an active keyframe for that constraint.")) [ SNew(SImage) .Image(FAppStyle::GetBrush("Sequencer.AddKey.Details")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] // move up + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(0) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), TEXT("SimpleButton")) .ContentPadding(0) .OnClicked_Lambda( [this, InItem]() { if (ConstraintsWidget.IsValid()) { ConstraintsWidget.Pin()->MoveItemUp(InItem); } return FReply::Handled(); }) .IsEnabled_Lambda([this]() { return ConstraintsWidget.IsValid() ? ConstraintsWidget.Pin()->CanMoveUp(ConstraintItem) : false; }) .ToolTipText(LOCTEXT("MoveConstraintUp", "Move this constraint up in the list.")) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.ChevronUp")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] // move down + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(0) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), TEXT("SimpleButton")) .ContentPadding(0) .OnClicked_Lambda([this, InItem]() { if (ConstraintsWidget.IsValid()) { ConstraintsWidget.Pin()->MoveItemDown(InItem); } return FReply::Handled(); }) .IsEnabled_Lambda([this]() { return ConstraintsWidget.IsValid() ? ConstraintsWidget.Pin()->CanMoveDown(ConstraintItem) : false; }) .ToolTipText(LOCTEXT("MoveConstraintDown", "Move this constraint down in the list.")) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.ChevronDown")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] // deletion + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(0) [ PropertyCustomizationHelpers::MakeClearButton(OnConstraintRemoved, LOCTEXT("DeleteConstraint", "Remove this constraint."), true) ] ]
```

<a id="sym-47196"></a>

## SEditableConstraintItem::Construct::__anon1e2387371302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 744 · function

```
SEditableConstraintItem::Construct::__anon1e2387371302()
```

Лямбда AST · строки 744–749

```
743 Захват лямбды — [this]
745 Если (ConstraintsWidget.IsValid())
747   Вызывает ConstraintsWidget.Pin()->RemoveItem(ConstraintItem)
```

<a id="sym-47197"></a>

## SEditableConstraintItem::Construct::__anon1e2387371402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 753 · function

```
UTickableConstraint * SEditableConstraintItem::Construct::__anon1e2387371402()
```

Лямбда AST · строки 753–768

```
752 Захват лямбды — [this]
754 Объявляет — UWorld* World = GetCurrentWorld();
755 Если (!IsValid(World))
757   Возвращает nullptr
760 Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(World);
761 Объявляет — UTickableConstraint* Constraint = ConstraintItem->Constraint.Get();
762 Объявляет — int32 Index = Controller.GetConstraintsArray().Find(Constraint);
763 Если (Index == INDEX_NONE)
765   Возвращает nullptr
767 Возвращает Constraint
```

<a id="sym-47198"></a>

## SEditableConstraintItem::Construct::__anon1e2387371502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 803 · function

```
SEditableConstraintItem::Construct::__anon1e2387371502()
```

Лямбда AST · строки 803–813

```
802 Захват лямбды — [Manager, World,Constraint]
804 Если (!Constraint.IsValid() || !IsValid(Constraint.Get()))
806   Возвращает FStyleColors::Transparent
808 Если (Manager && Manager->IsStaticConstraint(Constraint.Get()))
810   Возвращает FSlateColor(FLinearColor::Green * 0.5)
812 Возвращает Constraint->IsFullyActive() ? FStyleColors::Select : FStyleColors::Transparent
```

<a id="sym-47199"></a>

## SEditableConstraintItem::Construct::__anon1e2387371602

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 839 · function

```
SEditableConstraintItem::Construct::__anon1e2387371602()
```

Лямбда AST · строки 839–849

```
838 Захват лямбды — [Constraint, ParentLabel, ChildLabel]
840 Объявляет — FString CurrentParentLabel = ParentLabel, CurrentChildLabel = ChildLabel;
841 Если (Constraint.IsValid() && IsValid(Constraint.Get()) && Constraint->IsValid())
843   Объявляет — FString Label = Constraint->GetLabel();
844   Вызывает Label.Split(HandleLabelDelimiter, &CurrentParentLabel, &CurrentChildLabel)
846 Объявляет — static constexpr TCHAR LabelFormat[] = TEXT("%s <-- %s");
847 Объявляет — const FString Label = FString::Printf(LabelFormat, *CurrentParentLabel, *CurrentChildLabel);
848 Возвращает FText::FromString(Label)
```

<a id="sym-47200"></a>

## SEditableConstraintItem::Construct::__anon1e2387371702

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 851 · function

```
SEditableConstraintItem::Construct::__anon1e2387371702()
```

Лямбда AST · строки 851–857

```
850 Захват лямбды — [Constraint]
852 Если (!Constraint.IsValid() || !IsValid(Constraint.Get()))
854   Возвращает IDetailLayoutBuilder::GetDetailFont()
856 Возвращает Constraint->Active ? IDetailLayoutBuilder::GetDetailFont() : IDetailLayoutBuilder::GetDetailFontItalic()
```

<a id="sym-47201"></a>

## SEditableConstraintItem::Construct::__anon1e2387371802

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 859 · function

```
SEditableConstraintItem::Construct::__anon1e2387371802()
```

Лямбда AST · строки 859–869

```
858 Захват лямбды — [Constraint, ParentFullLabel, ChildFullLabel]
860 Если (!Constraint.IsValid() || !IsValid(Constraint.Get()))
862   Возвращает FText()
865 Объявляет — static constexpr TCHAR ToolTipFormat[] = TEXT("%s constraint between parent '%s' and child '%s'.");
866 Объявляет — const FString TypeLabel = Constraint->GetTypeLabel();
867 Объявляет — const FString FullLabel = FString::Printf(ToolTipFormat, *TypeLabel, *ParentFullLabel, *ChildFullLabel);
868 Возвращает FText::FromString(FullLabel)
```

<a id="sym-47202"></a>

## SEditableConstraintItem::Construct::__anon1e2387371902

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 891 · function

```
SEditableConstraintItem::Construct::__anon1e2387371902()
```

Лямбда AST · строки 891–908

```
890 Захват лямбды — [Constraint, WeakSequencer]
892 Если (!Constraint.IsValid() || !IsValid(Constraint.Get()))
894   Возвращает FReply::Handled()
897 Если (!WeakSequencer.IsValid())
899   Возвращает FReply::Handled()
902 Если (UTickableTransformConstraint* TransformConstraint = Cast<UTickableTransformConstraint>(Constraint))
904   Объявляет — FScopedTransaction Transaction(LOCTEXT("CreateConstraintKey", "Create Constraint Key"));
905   Вызывает FMovieSceneConstraintChannelHelper::SmartConstraintKey(WeakSequencer.Pin(), TransformConstraint,TOptional<bool>(), TOptional<FFrameNumber>())
907 Возвращает FReply::Handled()
```

<a id="sym-47203"></a>

## SEditableConstraintItem::Construct::__anon1e2387371a02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 910 · function

```
SEditableConstraintItem::Construct::__anon1e2387371a02()
```

Лямбда AST · строки 910–912

```
909 Захват лямбды — [WeakSequencer]
911 Возвращает WeakSequencer.IsValid()
```

<a id="sym-47204"></a>

## SEditableConstraintItem::Construct::__anon1e2387371b02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 914 · function

```
SEditableConstraintItem::Construct::__anon1e2387371b02()
```

Лямбда AST · строки 914–917

```
913 Захват лямбды — [WeakSequencer]
915 Объявляет — const bool bIsKeyframingAvailable = WeakSequencer.IsValid();
916 Возвращает bIsKeyframingAvailable ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-47205"></a>

## SEditableConstraintItem::Construct::__anon1e2387371c02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 937 · function

```
SEditableConstraintItem::Construct::__anon1e2387371c02()
```

Лямбда AST · строки 937–943

```
936 Захват лямбды — [this, InItem]
938 Если (ConstraintsWidget.IsValid())
940   Вызывает ConstraintsWidget.Pin()->MoveItemUp(InItem)
942 Возвращает FReply::Handled()
```

<a id="sym-47206"></a>

## SEditableConstraintItem::Construct::__anon1e2387371d02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 945 · function

```
SEditableConstraintItem::Construct::__anon1e2387371d02()
```

Лямбда AST · строки 945–947

```
944 Захват лямбды — [this]
946 Возвращает ConstraintsWidget.IsValid() ? ConstraintsWidget.Pin()->CanMoveUp(ConstraintItem) : false
```

<a id="sym-47207"></a>

## SEditableConstraintItem::Construct::__anon1e2387371e02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 967 · function

```
SEditableConstraintItem::Construct::__anon1e2387371e02()
```

Лямбда AST · строки 967–973

```
966 Захват лямбды — [this, InItem]
968 Если (ConstraintsWidget.IsValid())
970   Вызывает ConstraintsWidget.Pin()->MoveItemDown(InItem)
972 Возвращает FReply::Handled()
```

<a id="sym-47208"></a>

## SEditableConstraintItem::Construct::__anon1e2387371f02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 975 · function

```
SEditableConstraintItem::Construct::__anon1e2387371f02()
```

Лямбда AST · строки 975–977

```
974 Захват лямбды — [this]
976 Возвращает ConstraintsWidget.IsValid() ? ConstraintsWidget.Pin()->CanMoveDown(ConstraintItem) : false
```

<a id="sym-47209"></a>

## FBaseConstraintListWidget::~FBaseConstraintListWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1003 · function

```
FBaseConstraintListWidget::~FBaseConstraintListWidget()
```

Передаёт управление UnregisterNotifications без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1003–1006

```
1005 Вызывает UnregisterNotifications()
```

<a id="sym-47210"></a>

## FBaseConstraintListWidget::RegisterNotifications

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1008 · function

```
void FBaseConstraintListWidget::RegisterNotifications()
```

AST · строки 1008–1045

```
1012 Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
1013 Объявляет — FLevelEditorModule::FActorSelectionChangedEvent& ActorSelectionChangedEvent = LevelEditor.OnActorSelectionChanged();
1016 Если (OnSelectionChangedHandle.IsValid())
1018   Вызывает ActorSelectionChangedEvent.Remove(OnSelectionChangedHandle)
1019   Вызывает OnSelectionChangedHandle.Reset()
1024 Записывает в OnSelectionChangedHandle значение ActorSelectionChangedEvent.AddRaw(this, &FBaseConstraintListWidget::OnActorSelectionChanged)
1030 Если (ConstraintsNotificationHandle.IsValid())
1032   Вызывает FConstraintsManagerController::GetNotifyDelegate().Remove(ConstraintsNotificationHandle)
1033   Вызывает ConstraintsNotificationHandle.Reset()
1036 Записывает в ConstraintsNotificationHandle значение FConstraintsManagerController::GetNotifyDelegate().AddLambda([this](EConstraintsManagerNotifyType InNotifyType, UObject* InObject) { if (InNotifyType == EConstraintsManagerNotifyType::GraphUpdated) { InvalidateConstraintList(); } })
```

<a id="sym-47211"></a>

## FBaseConstraintListWidget::RegisterNotifications::__anon1e2387372002

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1038 · function

```
FBaseConstraintListWidget::RegisterNotifications::__anon1e2387372002(EConstraintsManagerNotifyType InNotifyType, UObject* InObject)
```

Лямбда AST · строки 1038–1043

```
1037 Захват лямбды — [this]
1039 Если (InNotifyType == EConstraintsManagerNotifyType::GraphUpdated)
1041   Вызывает InvalidateConstraintList()
```

<a id="sym-47212"></a>

## FBaseConstraintListWidget::UnregisterNotifications

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1047 · function

```
void FBaseConstraintListWidget::UnregisterNotifications()
```

AST · строки 1047–1063

```
1049 Если (OnSelectionChangedHandle.IsValid())
1051   Если (FLevelEditorModule* LevelEditor = FModuleManager::GetModulePtr<FLevelEditorModule>("LevelEditor"))
1053     Вызывает LevelEditor->OnActorSelectionChanged().Remove(OnSelectionChangedHandle)
1055   Вызывает OnSelectionChangedHandle.Reset()
1058 Если (ConstraintsNotificationHandle.IsValid())
1060   Вызывает FConstraintsManagerController::GetNotifyDelegate().Remove(ConstraintsNotificationHandle)
1061   Вызывает ConstraintsNotificationHandle.Reset()
```

<a id="sym-47213"></a>

## FBaseConstraintListWidget::PostUndo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1065 · function

```
void FBaseConstraintListWidget::PostUndo(bool bSuccess)
```

Передаёт управление InvalidateConstraintList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1065–1068

```
1067 Вызывает InvalidateConstraintList()
```

<a id="sym-47214"></a>

## FBaseConstraintListWidget::PostRedo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1070 · function

```
void FBaseConstraintListWidget::PostRedo(bool bSuccess)
```

Передаёт управление InvalidateConstraintList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1070–1073

```
1072 Вызывает InvalidateConstraintList()
```

<a id="sym-47215"></a>

## FBaseConstraintListWidget::InvalidateConstraintList

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1075 · function

```
void FBaseConstraintListWidget::InvalidateConstraintList()
```

AST · строки 1075–1086

```
1077 Записывает в bNeedsRefresh значение true
1081 Объявляет — static const FActorPickerModeModule& ActorPickerMode = FModuleManager::Get().GetModuleChecked<FActorPickerModeModule>("ActorPickerMode");
1082 Если (ActorPickerMode.IsInActorPickingMode())
1084   Вызывает ActorPickerMode.EndActorPickingMode()
```

<a id="sym-47216"></a>

## FBaseConstraintListWidget::GetShowConstraintsText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1090 · function

```
FText FBaseConstraintListWidget::GetShowConstraintsText(EShowConstraints Index) const
```

AST · строки 1090–1117

```
1092 Объявляет — FText Text = FText::GetEmpty();
1093 Выбор ветви — switch (Index)
1095   Ветка EShowConstraints::ShowSelected
1097     Записывает в Text значение FText(LOCTEXT("Selected", "Selected"))
1099     Выходит из ближайшего цикла или switch — break;
1100   Ветка EShowConstraints::ShowLevelSequence
1102     Записывает в Text значение FText(LOCTEXT("LevelSequence", "Level Sequence"))
1104     Выходит из ближайшего цикла или switch — break;
1105   Ветка EShowConstraints::ShowValid
1107     Записывает в Text значение FText(LOCTEXT("Current", "Current"))
1109     Выходит из ближайшего цикла или switch — break;
1110   Ветка EShowConstraints::ShowAll
1112     Записывает в Text значение FText(LOCTEXT("All", "All"))
1114     Выходит из ближайшего цикла или switch — break;
1116 Возвращает Text
```

<a id="sym-47217"></a>

## FBaseConstraintListWidget::GetShowConstraintsTooltip

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1119 · function

```
FText FBaseConstraintListWidget::GetShowConstraintsTooltip(EShowConstraints Index) const
```

AST · строки 1119–1146

```
1121 Объявляет — FText Text = FText::GetEmpty();
1122 Выбор ветви — switch (Index)
1124   Ветка EShowConstraints::ShowSelected
1126     Записывает в Text значение FText(LOCTEXT("SelectedTooltip", "Show constraints on selected"))
1128     Выходит из ближайшего цикла или switch — break;
1129   Ветка EShowConstraints::ShowLevelSequence
1131     Записывает в Text значение FText(LOCTEXT("LevelSequenceTooltip", "Show constraints on active level sequence"))
1133     Выходит из ближайшего цикла или switch — break;
1134   Ветка EShowConstraints::ShowValid
1136     Записывает в Text значение FText(LOCTEXT("CurrentTooltip", "Show constraints that are current in level sequences or static"))
1138     Выходит из ближайшего цикла или switch — break;
1139   Ветка EShowConstraints::ShowAll
1141     Записывает в Text значение FText(LOCTEXT("AllTooltip", "Show all constraints"))
1143     Выходит из ближайшего цикла или switch — break;
1145 Возвращает Text
```

<a id="sym-47218"></a>

## FBaseConstraintListWidget::RefreshConstraintList

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1148 · function

```
int32 FBaseConstraintListWidget::RefreshConstraintList()
```

AST · строки 1148–1247

```
1150 Объявляет — using namespace UE::Private;
1153 Объявляет — UWorld* World = GetCurrentWorld();
1154 Если (!IsValid(World))
1156   Возвращает 0
1159 Объявляет — static constexpr bool bSorted = true;
1161 Объявляет — const TArray<AActor*> Selection = GetCurrentSelection();
1163 Объявляет — const bool bIsConstraintsActor = Selection.Num() == 1 && Selection[0]->IsA<AConstraintsActor>();
1165 Объявляет — TArray< TWeakObjectPtr<UTickableConstraint> > Constraints;
1166 Если (ShowConstraints == EShowConstraints::ShowSelected)
1168   Если (bIsConstraintsActor)
1170     Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(World);
1171     Записывает в Constraints значение Controller.GetStaticConstraints(bSorted)
1173   Иначе
1175     Перебор — for (const AActor* Actor : Selection)
1177       Вызывает UE::TransformConstraintUtil::GetParentConstraints(World, Actor, Constraints)
1181     Цикл — for (int32 Index = Constraints.Num() - 1; Index >= 0; --Index)
1183       Если (Constraints[Index].Get() == nullptr || Constraints[Index].Get()->IsValid() == false)
1185         Вызывает Constraints.RemoveAt(Index)
1190 Иначе
1192   Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(World);
1193   Записывает в Constraints значение Controller.GetAllConstraints(bSorted)
1194   Если (ShowConstraints == EShowConstraints::ShowLevelSequence)
1196     Объявляет — TWeakPtr<ISequencer> WeakSequencer = GetSequencerChecked();
1197     Если (WeakSequencer.IsValid())
1199       Объявляет — UMovieScene* MovieScene = WeakSequencer.Pin()->GetFocusedMovieSceneSequence()->GetMovieScene();
1200       Цикл — for (int32 Index = Constraints.Num() - 1; Index >= 0; --Index)
1202         Объявляет — UMovieScene* OuterMovieScene = Constraints[Index].Get() ? Constraints[Index]->GetTypedOuter<UMovieScene>() : nullptr;
1203         Если (OuterMovieScene != MovieScene)
1205           Вызывает Constraints.RemoveAt(Index)
1209     Иначе
1211       Вызывает Constraints.Empty()
1214   Иначе
1214     Если (ShowConstraints == EShowConstraints::ShowValid)
1216       Цикл — for (int32 Index = Constraints.Num() - 1; Index >= 0; --Index)
1218         Если (Constraints[Index].Get() == nullptr || Constraints[Index].Get()->IsValid() == false)
1220           Вызывает Constraints.RemoveAt(Index)
1227 Вызывает ListItems.Empty()
1229 Объявляет — const UEnum* ETransformConstraintTypeEnum = StaticEnum<ETransformConstraintType>();
1230 Перебор — for (const TWeakObjectPtr<UTickableConstraint>& Constraint : Constraints)
1232   Если (Constraint.IsValid())
1234     Объявляет — const int8 Type = FConstraintInfo::GetType(Constraint->GetClass());
1235     Если (ETransformConstraintTypeEnum->IsValidEnumValue(Type))
1237       Объявляет — const ETransformConstraintType ConstraintType = static_cast<ETransformConstraintType>(Type);
1238       Вызывает ListItems.Emplace(FEditableConstraintItem::Make(Constraint.Get(), ConstraintType))
1244 Вызывает ListView->RequestListRefresh()
1246 Возвращает ListItems.Num()
```

<a id="sym-47219"></a>

## FBaseConstraintListWidget::OnActorSelectionChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1249 · function

```
void FBaseConstraintListWidget::OnActorSelectionChanged(const TArray<UObject * > & NewSelection,bool bForceRefresh)
```

Передаёт управление InvalidateConstraintList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1249–1254

```
1253 Вызывает InvalidateConstraintList()
```

<a id="sym-47220"></a>

## SConstraintsEditionWidget::ResetParent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1261 · function

```
void SConstraintsEditionWidget::ResetParent()
```

AST · строки 1261–1264

```
1263 Записывает в ConstrainableParent значение FConstrainable()
```

<a id="sym-47221"></a>

## SConstraintsEditionWidget::GetParent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1266 · function

```
const FConstrainable & SConstraintsEditionWidget::GetParent() const
```

Границы Ctags · строки 1266–1269

```
1268 Возвращает ConstrainableParent
```

<a id="sym-47222"></a>

## SConstraintsEditionWidget::IsParentValid

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1271 · function

```
bool SConstraintsEditionWidget::IsParentValid() const
```

Возвращает результат ConstrainableParent.Actor.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1271–1274

```
1273 Возвращает ConstrainableParent.Actor.IsValid()
```

<a id="sym-47223"></a>

## SConstraintsEditionWidget::UpdateParent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1276 · function

```
void SConstraintsEditionWidget::UpdateParent(AActor * InActor)
```

Передаёт управление UE::Private::GetConstrainable с аргументами InActor, ConstrainableParent. Сам вызов записан как отдельная инструкция.

AST · строки 1276–1279

```
1278 Вызывает UE::Private::GetConstrainable(InActor, ConstrainableParent)
```

<a id="sym-47224"></a>

## SConstraintsEditionWidget::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1281 · function

```
void SConstraintsEditionWidget::Construct(const FArguments & InArgs)
```

AST · строки 1281–1551

```
1283 Объявляет — using namespace UE::Private;
1285 Записывает в WeakSequencer значение GetSequencerChecked()
1287 Объявляет — auto GetParentWidget = [this, &InArgs]() { TSharedRef<SSplitter> Splitter = SNew(SSplitter) .Style(FAppStyle::Get(), "DetailsView.Splitter") .PhysicalSplitterHandleSize(1.0f) .HitDetectionSplitterHandleSize(5.0f) // Parent label + SSplitter::Slot() .Value(0.4f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(4.0f, 2.0f) .AutoHeight() [ InArgs._LeftSplitterContent.Widget ] +SVerticalBox::Slot() .Padding(4.0f, 2.0f) .AutoHeight() [ SNew(SHorizontalBox) .Clipping(EWidgetClipping::OnDemand) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(20.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .Text(LOCTEXT("PreSelectedParent_Label", "Pre Selected Parent")) ] ] ] // Parent chooser + SSplitter::Slot() .Value(0.6f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(4.0f, 2.0f) .AutoHeight() [ InArgs._MiddleSplitterContent.Widget ] +SVerticalBox::Slot() .Padding(4.0f, 2.0f) .AutoHeight() [ SNew(SAssetDropTarget) .bSupportsMultiDrop(true) .OnAreAssetsAcceptableForDrop_Lambda([](TArrayView<FAssetData> InAssets) { const bool bHasAnyNotConstrainable = InAssets.ContainsByPredicate([](const FAssetData& Data) { return !IsActorConstrainable(Cast<AActor>(Data.GetAsset())); }); return !bHasAnyNotConstrainable; }) .OnAssetsDropped_Lambda( [this](const FDragDropEvent&, TArrayView<FAssetData> InAssets) { UpdateParent(InAssets.IsEmpty() ? nullptr : Cast<AActor>(InAssets[0].GetAsset())); }) [ SNew(SHorizontalBox) // actor chooser widget + SHorizontalBox::Slot() .HAlign(HAlign_Left) [ GetActorChooserWidget().ToSharedRef() ] // use selected widget + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .Padding(FMargin(4.0f,0.0f)) [ GetUseSelectedActorWidget() ] ] ] ] ] // Reset button + SSplitter::Slot() .SizeRule(SSplitter::SizeToContent) .Value(26.f) .MinSize(26.f) .Resizable(false) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(4.0f, 2.0f) .AutoHeight() [ InArgs._RightSplitterContent.Widget ] +SVerticalBox::Slot() .Padding(4.0f, 2.0f) .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.CategoryMiddle")) .BorderBackgroundColor(FAppStyle::Get().GetSlateColor("Colors.Panel")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .WidthOverride(22.0f) .HeightOverride(22.0f) .ToolTipText(LOCTEXT("ResetParent_Tooltip", "Reset parent.")) [ SNew(SButton) .ButtonStyle( FAppStyle::Get(), "SimpleButton" ) .OnClicked_Lambda([this]() { ResetParent(); return FReply::Handled(); }) .Visibility_Lambda([this]() { return IsParentValid() ? EVisibility::Visible : EVisibility::Hidden; }) .ContentPadding(0.0f) .IsFocusable(false) [ SNew( SImage ) .Image(FAppStyle::GetBrush("PropertyWindow.DiffersFromDefault")) .ColorAndOpacity( FSlateColor::UseForeground() ) ] ] ] ] ]; return SNew( SBorder ) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.GridLine")) .BorderBackgroundColor(FAppStyle::Get().GetSlateColor("Colors.Panel")) .Padding(FMargin(0.0f,0.0f,0.0f,1.0f)) .Clipping(EWidgetClipping::ClipToBounds) [ SNew(SBox) .MinDesiredHeight(26.f) [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew( SBorder ) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.CategoryMiddle")) .BorderBackgroundColor(FAppStyle::Get().GetSlateColor("Colors.Panel")) .Padding(0.0f) [ Splitter ] ] ] ]; };
1462 Объявляет — auto GetConstraintListWidget = [this]() { return SNew(SOverlay) + SOverlay::Slot() [ SAssignNew(ListView, ConstraintItemListView) .SelectionMode(ESelectionMode::Single) .ListItemsSource( &ListItems ) .OnGenerateRow(this, &SConstraintsEditionWidget::OnGenerateWidgetForItem) .OnContextMenuOpening(this, &SConstraintsEditionWidget::CreateContextMenu) .OnMouseButtonDoubleClick(this, &SConstraintsEditionWidget::OnItemDoubleClicked) ]; };
1477 Объявляет — auto GetBakingWidget = [this, &InArgs]() { return SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ InArgs._LeftButtonArea.Widget ] + SHorizontalBox::Slot() .FillWidth(1.f) .HAlign(HAlign_Fill) [ SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(1.f) [ SNew(SActionButton) .Text(LOCTEXT("BakeButton", "Bake...")) .OnClicked(this, &SConstraintsEditionWidget::OnBakeClicked) .IsEnabled_Lambda([this]() { return ListItems.Num() > 0; }) .ToolTipText(LOCTEXT("BakeConstraintButtonToolTip", "Bake selected constraints")) ]; };
1508 Операция — ChildSlot [ SNew( SVerticalBox ) // parent chooser widget + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 0.f)) [ GetParentWidget() ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(8.f)) [ SNew(SBorder) .Visibility(EVisibility::Visible) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SNew( SVerticalBox ) // constraints list widget + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 0.f)) [ GetConstraintListWidget() ] // baking widget + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 0.f)) [ GetBakingWidget() ] ] ] ]
1549 Вызывает RefreshConstraintList()
1550 Вызывает RegisterNotifications()
```

<a id="sym-47225"></a>

## SConstraintsEditionWidget::Construct::__anon1e2387372102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1288 · function

```
SConstraintsEditionWidget::Construct::__anon1e2387372102()
```

Лямбда AST · строки 1288–1460

```
1287 Захват лямбды — [this, &InArgs]
1289 Объявляет — TSharedRef<SSplitter> Splitter = SNew(SSplitter) .Style(FAppStyle::Get(), "DetailsView.Splitter") .PhysicalSplitterHandleSize(1.0f) .HitDetectionSplitterHandleSize(5.0f) // Parent label + SSplitter::Slot() .Value(0.4f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(4.0f, 2.0f) .AutoHeight() [ InArgs._LeftSplitterContent.Widget ] +SVerticalBox::Slot() .Padding(4.0f, 2.0f) .AutoHeight() [ SNew(SHorizontalBox) .Clipping(EWidgetClipping::OnDemand) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(20.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .Text(LOCTEXT("PreSelectedParent_Label", "Pre Selected Parent")) ] ] ] // Parent chooser + SSplitter::Slot() .Value(0.6f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(4.0f, 2.0f) .AutoHeight() [ InArgs._MiddleSplitterContent.Widget ] +SVerticalBox::Slot() .Padding(4.0f, 2.0f) .AutoHeight() [ SNew(SAssetDropTarget) .bSupportsMultiDrop(true) .OnAreAssetsAcceptableForDrop_Lambda([](TArrayView<FAssetData> InAssets) { const bool bHasAnyNotConstrainable = InAssets.ContainsByPredicate([](const FAssetData& Data) { return !IsActorConstrainable(Cast<AActor>(Data.GetAsset())); }); return !bHasAnyNotConstrainable; }) .OnAssetsDropped_Lambda( [this](const FDragDropEvent&, TArrayView<FAssetData> InAssets) { UpdateParent(InAssets.IsEmpty() ? nullptr : Cast<AActor>(InAssets[0].GetAsset())); }) [ SNew(SHorizontalBox) // actor chooser widget + SHorizontalBox::Slot() .HAlign(HAlign_Left) [ GetActorChooserWidget().ToSharedRef() ] // use selected widget + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .Padding(FMargin(4.0f,0.0f)) [ GetUseSelectedActorWidget() ] ] ] ] ] // Reset button + SSplitter::Slot() .SizeRule(SSplitter::SizeToContent) .Value(26.f) .MinSize(26.f) .Resizable(false) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(4.0f, 2.0f) .AutoHeight() [ InArgs._RightSplitterContent.Widget ] +SVerticalBox::Slot() .Padding(4.0f, 2.0f) .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.CategoryMiddle")) .BorderBackgroundColor(FAppStyle::Get().GetSlateColor("Colors.Panel")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .WidthOverride(22.0f) .HeightOverride(22.0f) .ToolTipText(LOCTEXT("ResetParent_Tooltip", "Reset parent.")) [ SNew(SButton) .ButtonStyle( FAppStyle::Get(), "SimpleButton" ) .OnClicked_Lambda([this]() { ResetParent(); return FReply::Handled(); }) .Visibility_Lambda([this]() { return IsParentValid() ? EVisibility::Visible : EVisibility::Hidden; }) .ContentPadding(0.0f) .IsFocusable(false) [ SNew( SImage ) .Image(FAppStyle::GetBrush("PropertyWindow.DiffersFromDefault")) .ColorAndOpacity( FSlateColor::UseForeground() ) ] ] ] ] ];
1436 Возвращает SNew( SBorder ) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.GridLine")) .BorderBackgroundColor(FAppStyle::Get().GetSlateColor("Colors.Panel")) .Padding(FMargin(0.0f,0.0f,0.0f,1.0f)) .Clipping(EWidgetClipping::ClipToBounds) [ SNew(SBox) .MinDesiredHeight(26.f) [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew( SBorder ) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.CategoryMiddle")) .BorderBackgroundColor(FAppStyle::Get().GetSlateColor("Colors.Panel")) .Padding(0.0f) [ Splitter ] ] ] ]
```

<a id="sym-47226"></a>

## SConstraintsEditionWidget::Construct::__anon1e2387372102::__anon1e2387372202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1345 · function

```
SConstraintsEditionWidget::Construct::__anon1e2387372102::__anon1e2387372202(TArrayView<FAssetData> InAssets)
```

Лямбда AST · строки 1345–1351

```
1344 Захват лямбды — []
1346 Объявляет — const bool bHasAnyNotConstrainable = InAssets.ContainsByPredicate([](const FAssetData& Data) { return !IsActorConstrainable(Cast<AActor>(Data.GetAsset())); });
1350 Возвращает !bHasAnyNotConstrainable
```

<a id="sym-47227"></a>

## SConstraintsEditionWidget::Construct::__anon1e2387372102::__anon1e2387372202::__anon1e2387372302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1347 · function

```
SConstraintsEditionWidget::Construct::__anon1e2387372102::__anon1e2387372202::__anon1e2387372302(const FAssetData& Data)
```

Лямбда AST · строки 1347–1349

```
1346 Захват лямбды — []
1348 Возвращает !IsActorConstrainable(Cast<AActor>(Data.GetAsset()))
```

<a id="sym-47228"></a>

## SConstraintsEditionWidget::Construct::__anon1e2387372102::__anon1e2387372402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1353 · function

```
SConstraintsEditionWidget::Construct::__anon1e2387372102::__anon1e2387372402(const FDragDropEvent&, TArrayView<FAssetData> InAssets)
```

Лямбда AST · строки 1353–1355

```
1352 Захват лямбды — [this]
1354 Вызывает UpdateParent(InAssets.IsEmpty() ? nullptr : Cast<AActor>(InAssets[0].GetAsset()))
```

<a id="sym-47229"></a>

## SConstraintsEditionWidget::Construct::__anon1e2387372102::__anon1e2387372502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1416 · function

```
SConstraintsEditionWidget::Construct::__anon1e2387372102::__anon1e2387372502()
```

Лямбда AST · строки 1416–1419

```
1415 Захват лямбды — [this]
1417 Вызывает ResetParent()
1418 Возвращает FReply::Handled()
```

<a id="sym-47230"></a>

## SConstraintsEditionWidget::Construct::__anon1e2387372102::__anon1e2387372602

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1421 · function

```
SConstraintsEditionWidget::Construct::__anon1e2387372102::__anon1e2387372602()
```

Лямбда AST · строки 1421–1423

```
1420 Захват лямбды — [this]
1422 Возвращает IsParentValid() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-47231"></a>

## SConstraintsEditionWidget::Construct::__anon1e2387372702

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1463 · function

```
SConstraintsEditionWidget::Construct::__anon1e2387372702()
```

Лямбда AST · строки 1463–1475

```
1462 Захват лямбды — [this]
1464 Возвращает SNew(SOverlay) + SOverlay::Slot() [ SAssignNew(ListView, ConstraintItemListView) .SelectionMode(ESelectionMode::Single) .ListItemsSource( &ListItems ) .OnGenerateRow(this, &SConstraintsEditionWidget::OnGenerateWidgetForItem) .OnContextMenuOpening(this, &SConstraintsEditionWidget::CreateContextMenu) .OnMouseButtonDoubleClick(this, &SConstraintsEditionWidget::OnItemDoubleClicked) ]
```

<a id="sym-47232"></a>

## SConstraintsEditionWidget::Construct::__anon1e2387372802

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1478 · function

```
SConstraintsEditionWidget::Construct::__anon1e2387372802()
```

Лямбда AST · строки 1478–1506

```
1477 Захват лямбды — [this, &InArgs]
1479 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ InArgs._LeftButtonArea.Widget ] + SHorizontalBox::Slot() .FillWidth(1.f) .HAlign(HAlign_Fill) [ SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(1.f) [ SNew(SActionButton) .Text(LOCTEXT("BakeButton", "Bake...")) .OnClicked(this, &SConstraintsEditionWidget::OnBakeClicked) .IsEnabled_Lambda([this]() { return ListItems.Num() > 0; }) .ToolTipText(LOCTEXT("BakeConstraintButtonToolTip", "Bake selected constraints")) ]
```

<a id="sym-47233"></a>

## SConstraintsEditionWidget::Construct::__anon1e2387372802::__anon1e2387372902

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1503 · function

```
SConstraintsEditionWidget::Construct::__anon1e2387372802::__anon1e2387372902()
```

Лямбда AST · строки 1503–1503

```
1503 Захват лямбды — [this]
1503 Возвращает ListItems.Num() > 0
```

<a id="sym-47234"></a>

## SConstraintsEditionWidget::SequencerTimeChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1553 · function

```
bool SConstraintsEditionWidget::SequencerTimeChanged()
```

AST · строки 1553–1564

```
1555 Если (WeakSequencer.IsValid())
1557   Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
1558   Объявляет — const bool bTimeChanged = (SequencerLastTime.Rate != Sequencer->GetLocalTime().Rate || SequencerLastTime.Time != Sequencer->GetLocalTime().Time);
1560   Записывает в SequencerLastTime значение Sequencer->GetLocalTime()
1561   Возвращает bTimeChanged
1563 Возвращает false
```

<a id="sym-47235"></a>

## SConstraintsEditionWidget::Tick

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1566 · function

```
void SConstraintsEditionWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 1566–1575

```
1568 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
1570 Если (bNeedsRefresh || SequencerTimeChanged())
1572   Вызывает RefreshConstraintList()
1573   Записывает в bNeedsRefresh значение false
```

<a id="sym-47236"></a>

## SConstraintsEditionWidget::OnGetParentMenuContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1577 · function

```
TSharedRef<SWidget> SConstraintsEditionWidget::OnGetParentMenuContent()
```

AST · строки 1577–1612

```
1579 Объявляет — static constexpr bool bAllowClear = true, bAllowPicking = false, bUseSelected = true, bShowTransient = true;
1581 Объявляет — FOnShouldFilterActor FilterActorDelegate = FOnShouldFilterActor::CreateLambda([](const AActor* InActor) { return UE::Private::IsActorConstrainable(InActor); });
1586 Объявляет — FOnActorSelected SelectedActorDelegate = FOnActorSelected::CreateLambda([this](AActor* InActor) { UpdateParent(InActor); });
1591 Объявляет — FSimpleDelegate OnCloseDelegate = FSimpleDelegate::CreateLambda([this] { GetActorChooserWidget()->SetIsOpen(false); });
1596 Объявляет — FSimpleDelegate UseSelectedDelegate = FSimpleDelegate::CreateLambda([this] { const TArray<AActor*> Actors = UE::Private::GetCurrentSelection(); UpdateParent(Actors.IsEmpty() ? nullptr : Actors[0]); });
1602 Возвращает PropertyCustomizationHelpers::MakeActorPickerWithMenu( ConstrainableParent.Actor.Get(), bAllowClear, bAllowPicking, FilterActorDelegate, SelectedActorDelegate, OnCloseDelegate, UseSelectedDelegate, bUseSelected, bShowTransient)
```

<a id="sym-47237"></a>

## SConstraintsEditionWidget::OnGetParentMenuContent::__anon1e2387372a02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1582 · function

```
SConstraintsEditionWidget::OnGetParentMenuContent::__anon1e2387372a02(const AActor* InActor)
```

Лямбда AST · строки 1582–1584

```
1581 Захват лямбды — []
1583 Возвращает UE::Private::IsActorConstrainable(InActor)
```

<a id="sym-47238"></a>

## SConstraintsEditionWidget::OnGetParentMenuContent::__anon1e2387372b02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1587 · function

```
SConstraintsEditionWidget::OnGetParentMenuContent::__anon1e2387372b02(AActor* InActor)
```

Лямбда AST · строки 1587–1589

```
1586 Захват лямбды — [this]
1588 Вызывает UpdateParent(InActor)
```

<a id="sym-47239"></a>

## SConstraintsEditionWidget::OnGetParentMenuContent::__anon1e2387372c02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1592 · function

```
SConstraintsEditionWidget::OnGetParentMenuContent::__anon1e2387372c02
```

Лямбда AST · строки 1592–1594

```
1591 Захват лямбды — [this]
1593 Вызывает GetActorChooserWidget()->SetIsOpen(false)
```

<a id="sym-47240"></a>

## SConstraintsEditionWidget::OnGetParentMenuContent::__anon1e2387372d02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1597 · function

```
SConstraintsEditionWidget::OnGetParentMenuContent::__anon1e2387372d02
```

Лямбда AST · строки 1597–1600

```
1596 Захват лямбды — [this]
1598 Объявляет — const TArray<AActor*> Actors = UE::Private::GetCurrentSelection();
1599 Вызывает UpdateParent(Actors.IsEmpty() ? nullptr : Actors[0])
```

<a id="sym-47241"></a>

## SConstraintsEditionWidget::OnParentMenuOpenChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1614 · function

```
void SConstraintsEditionWidget::OnParentMenuOpenChanged(bool bOpened)
```

AST · строки 1614–1620

```
1616 Если (!bOpened)
1618   Вызывает GetActorChooserWidget()->SetMenuContent(SNullWidget::NullWidget)
```

<a id="sym-47242"></a>

## SConstraintsEditionWidget::GetActorChooserWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1622 · function

```
TSharedPtr<SComboButton> SConstraintsEditionWidget::GetActorChooserWidget()
```

AST · строки 1622–1677

```
1624 Если (!ActorSelectionButtons.IsValid())
1626   Объявляет — auto GetParentLabel = [this]() { FString Label; if (ConstrainableParent.Actor.IsValid()) { Label = ConstrainableParent.Actor->GetActorLabel(); if (ConstrainableParent.Socket != NAME_None) { Label = Label + ":" + ConstrainableParent.Socket.ToString(); } } return Label; };
1640   Операция — SAssignNew(ActorSelectionButtons, SComboButton) .ToolTipText_Lambda([this, GetParentLabel]() { if (ConstrainableParent.Actor.IsValid()) { const FString Tooltip = FString::Printf(TEXT("'%s' will be used as the constraint's parent."), *GetParentLabel()); return FText::FromString(Tooltip); } return LOCTEXT("SelectParent_Tooltip", "Select a parent actor."); }) .OnGetMenuContent(this, &SConstraintsEditionWidget::OnGetParentMenuContent) .OnMenuOpenChanged(this, &SConstraintsEditionWidget::OnParentMenuOpenChanged) .ButtonContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Center) [ // Show the name of the asset or actor SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .Text_Lambda([this, GetParentLabel]() { if (ConstrainableParent.Actor.IsValid()) { return FText::FromString(GetParentLabel()); } return LOCTEXT("SelectConstraintParent", "Select Parent"); }) ] ]
1676 Возвращает ActorSelectionButtons
```

<a id="sym-47243"></a>

## SConstraintsEditionWidget::GetActorChooserWidget::__anon1e2387372e02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1627 · function

```
SConstraintsEditionWidget::GetActorChooserWidget::__anon1e2387372e02()
```

Лямбда AST · строки 1627–1638

```
1626 Захват лямбды — [this]
1628 Объявляет — FString Label;
1629 Если (ConstrainableParent.Actor.IsValid())
1631   Записывает в Label значение ConstrainableParent.Actor->GetActorLabel()
1632   Если (ConstrainableParent.Socket != NAME_None)
1634     Записывает в Label значение Label + ":" + ConstrainableParent.Socket.ToString()
1637 Возвращает Label
```

<a id="sym-47244"></a>

## SConstraintsEditionWidget::GetActorChooserWidget::__anon1e2387372f02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1642 · function

```
SConstraintsEditionWidget::GetActorChooserWidget::__anon1e2387372f02()
```

Лямбда AST · строки 1642–1650

```
1641 Захват лямбды — [this, GetParentLabel]
1643 Если (ConstrainableParent.Actor.IsValid())
1645   Объявляет — const FString Tooltip = FString::Printf(TEXT("'%s' will be used as the constraint's parent."), *GetParentLabel());
1646   Возвращает FText::FromString(Tooltip)
1649 Возвращает LOCTEXT("SelectParent_Tooltip", "Select a parent actor.")
```

<a id="sym-47245"></a>

## SConstraintsEditionWidget::GetActorChooserWidget::__anon1e2387373002

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1665 · function

```
SConstraintsEditionWidget::GetActorChooserWidget::__anon1e2387373002()
```

Лямбда AST · строки 1665–1671

```
1664 Захват лямбды — [this, GetParentLabel]
1666 Если (ConstrainableParent.Actor.IsValid())
1668   Возвращает FText::FromString(GetParentLabel())
1670 Возвращает LOCTEXT("SelectConstraintParent", "Select Parent")
```

<a id="sym-47246"></a>

## SConstraintsEditionWidget::GetUseSelectedActorWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1679 · function

```
TSharedRef<SWidget> SConstraintsEditionWidget::GetUseSelectedActorWidget()
```

AST · строки 1679–1699

```
1681 Объявляет — static constexpr bool bIsActor = true, bEnabled = true;
1683 Возвращает SNew( SHorizontalBox ) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding( 2.0f, 0.0f ) [ PropertyCustomizationHelpers::MakeUseSelectedButton( FSimpleDelegate::CreateLambda([this]() { const TArray<AActor*> Actors = UE::Private::GetCurrentSelection(); UpdateParent(Actors.IsEmpty() ? nullptr : Actors[0]); }), LOCTEXT("SetFromSelection", "Set from current selection."), bEnabled, bIsActor) ]
```

<a id="sym-47247"></a>

## SConstraintsEditionWidget::GetUseSelectedActorWidget::__anon1e2387373102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1692 · function

```
SConstraintsEditionWidget::GetUseSelectedActorWidget::__anon1e2387373102()
```

Лямбда AST · строки 1692–1695

```
1691 Захват лямбды — [this]
1693 Объявляет — const TArray<AActor*> Actors = UE::Private::GetCurrentSelection();
1694 Вызывает UpdateParent(Actors.IsEmpty() ? nullptr : Actors[0])
```

<a id="sym-47248"></a>

## SConstraintsEditionWidget::OnGenerateWidgetForItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1701 · function

```
TSharedRef<ITableRow> SConstraintsEditionWidget::OnGenerateWidgetForItem(ItemSharedPtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1701–1710

```
1705 Возвращает SNew(STableRow<ItemSharedPtr>, OwnerTable) .Style(&FAppStyle::Get(), "PlacementBrowser.PlaceableItemRow") [ SNew(SEditableConstraintItem, InItem.ToSharedRef(), SharedThis(this)) ]
```

<a id="sym-47249"></a>

## SConstraintsEditionWidget::CanMoveUp

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1712 · function

```
bool SConstraintsEditionWidget::CanMoveUp(const TSharedPtr<FEditableConstraintItem> & Item) const
```

AST · строки 1712–1721

```
1714 Объявляет — const int32 NumItems = ListItems.Num();
1715 Если (NumItems < 2)
1717   Возвращает false
1720 Возвращает ListItems[0] != Item
```

<a id="sym-47250"></a>

## SConstraintsEditionWidget::CanMoveDown

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1723 · function

```
bool SConstraintsEditionWidget::CanMoveDown(const TSharedPtr<FEditableConstraintItem> & Item) const
```

AST · строки 1723–1732

```
1725 Объявляет — const int32 NumItems = ListItems.Num();
1726 Если (NumItems < 2)
1728   Возвращает false
1731 Возвращает ListItems.Last() != Item
```

<a id="sym-47251"></a>

## SConstraintsEditionWidget::MoveItemUp

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1734 · function

```
void SConstraintsEditionWidget::MoveItemUp(const TSharedPtr<FEditableConstraintItem> & Item)
```

AST · строки 1734–1759

```
1736 Если (!CanMoveUp(Item))
1738   Завершает вызов без значения
1741 Объявляет — const int32 Index = ListItems.IndexOfByKey(Item);
1742 Если (Index > 0 && ListItems.IsValidIndex(Index))
1744   Объявляет — UWorld* World = UE::Private::GetCurrentWorld();
1745   Если (!IsValid(World))
1747     Завершает вызов без значения
1750   Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(World);
1753   Объявляет — const FName BeforeName(ListItems[Index]->GetName().ToString());
1754   Объявляет — const FName AfterName(ListItems[Index-1]->GetName().ToString());
1755   Вызывает Controller.SetConstraintsDependencies(BeforeName, AfterName)
1757   Вызывает RefreshConstraintList()
```

<a id="sym-47252"></a>

## SConstraintsEditionWidget::MoveItemDown

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1761 · function

```
void SConstraintsEditionWidget::MoveItemDown(const TSharedPtr<FEditableConstraintItem> & Item)
```

AST · строки 1761–1786

```
1763 Если (!CanMoveDown(Item))
1765   Завершает вызов без значения
1768 Объявляет — const int32 Index = ListItems.IndexOfByKey(Item);
1769 Если (ListItems.IsValidIndex(Index))
1771   Объявляет — UWorld* World = UE::Private::GetCurrentWorld();
1772   Если (!IsValid(World))
1774     Завершает вызов без значения
1777   Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(World);
1780   Объявляет — const FName BeforeName(ListItems[Index+1]->GetName().ToString());
1781   Объявляет — const FName AfterName(ListItems[Index]->GetName().ToString());
1782   Вызывает Controller.SetConstraintsDependencies(BeforeName, AfterName)
1784   Вызывает RefreshConstraintList()
```

<a id="sym-47253"></a>

## SConstraintsEditionWidget::RemoveItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1788 · function

```
void SConstraintsEditionWidget::RemoveItem(const TSharedPtr<FEditableConstraintItem> & Item)
```

AST · строки 1788–1803

```
1790 Объявляет — UWorld* World = UE::Private::GetCurrentWorld();
1791 Если (!IsValid(World))
1793   Завершает вызов без значения
1796 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveConstraint", "Remove Constraint"));
1798 Объявляет — FConstraintsManagerController& Controller = FConstraintsManagerController::Get(World);
1800 Вызывает Controller.RemoveConstraint(Item->Constraint.Get())
1802 Вызывает RefreshConstraintList()
```

<a id="sym-47254"></a>

## SConstraintsEditionWidget::InvalidateConstraintList

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1805 · function

```
void SConstraintsEditionWidget::InvalidateConstraintList()
```

AST · строки 1805–1809

```
1807 Вызывает FBaseConstraintListWidget::InvalidateConstraintList()
1808 Вызывает UpdateSequencer()
```

<a id="sym-47255"></a>

## SConstraintsEditionWidget::SequencerChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1811 · function

```
void SConstraintsEditionWidget::SequencerChanged(const TWeakPtr<ISequencer> & InNewSequencer)
```

AST · строки 1811–1818

```
1813 Если (WeakSequencer != InNewSequencer)
1815   Записывает в WeakSequencer значение InNewSequencer
1816   Вызывает InvalidateConstraintList()
```

<a id="sym-47256"></a>

## SConstraintsEditionWidget::UpdateSequencer

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1820 · function

```
void SConstraintsEditionWidget::UpdateSequencer()
```

AST · строки 1820–1826

```
1822 Если (!WeakSequencer.IsValid())
1824   Записывает в WeakSequencer значение UE::Private::GetSequencerChecked()
```

<a id="sym-47257"></a>

## SConstraintsEditionWidget::OnBakeClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1828 · function

```
FReply SConstraintsEditionWidget::OnBakeClicked()
```

AST · строки 1828–1841

```
1830 Вызывает UpdateSequencer()
1831 Если (!WeakSequencer.IsValid() || ListItems.Num() < 1)
1833   Возвращает FReply::Unhandled()
1835 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
1836 Объявляет — TSharedRef<SConstraintBakeWidget> BakeWidget = SNew(SConstraintBakeWidget) .Sequencer(Sequencer);
1840 Возвращает BakeWidget->OpenDialog(true)
```

<a id="sym-47258"></a>

## SConstraintsEditionWidget::CreateContextMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1843 · function

```
TSharedPtr<SWidget> SConstraintsEditionWidget::CreateContextMenu()
```

AST · строки 1843–2035

```
1845 Объявляет — const TArray<TSharedPtr<FEditableConstraintItem>> Selection = ListView->GetSelectedItems();
1846 Если (Selection.IsEmpty())
1848   Возвращает SNullWidget::NullWidget
1851 Объявляет — const int32 Index = ListItems.IndexOfByKey(Selection[0]);
1852 Если (!ListItems.IsValidIndex(Index))
1854   Возвращает SNullWidget::NullWidget
1857 Объявляет — UWorld* World = UE::Private::GetCurrentWorld();
1858 Если (!IsValid(World))
1860   Возвращает SNullWidget::NullWidget
1863 Вызывает UpdateSequencer()
1865 Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(World);
1866 Объявляет — UTickableConstraint* Constraint = ListItems[Index]->Constraint.Get();
1867 Объявляет — int32 ContIndex = Controller.GetConstraintsArray().Find(Constraint);
1868 Если (ContIndex == INDEX_NONE)
1870   Возвращает SNullWidget::NullWidget
1873 Объявляет — static constexpr bool CloseAfterSelection = true;
1874 Объявляет — FMenuBuilder MenuBuilder(CloseAfterSelection, nullptr);
1876 Объявляет — FDetailsViewArgs DetailsViewArgs;
1878 Записывает в DetailsViewArgs.bAllowSearch значение false
1879 Записывает в DetailsViewArgs.bCustomFilterAreaLocation значение true
1880 Записывает в DetailsViewArgs.bCustomNameAreaLocation значение true
1881 Записывает в DetailsViewArgs.bHideSelectionTip значение true
1882 Записывает в DetailsViewArgs.bLockable значение false
1883 Записывает в DetailsViewArgs.bSearchInitialKeyFocus значение true
1884 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
1885 Записывает в DetailsViewArgs.bShowOptions значение false
1886 Записывает в DetailsViewArgs.bShowModifiedPropertiesOption значение false
1887 Записывает в DetailsViewArgs.ColumnWidth значение 0.35f
1890 Объявляет — TSharedRef<IDetailsView> DetailsView = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor").CreateDetailView(DetailsViewArgs);
1893 Объявляет — const bool bIsLookAtConstraint = Constraint->GetClass() == UTickableLookAtConstraint::StaticClass();
1894 Объявляет — FIsPropertyVisible PropertyVisibility = FIsPropertyVisible::CreateLambda( [bIsLookAtConstraint](const FPropertyAndParent& InPropertyAndParent) { const FName PropertyName = InPropertyAndParent.Property.GetFName(); if (!bIsLookAtConstraint) { if (PropertyName == GET_MEMBER_NAME_CHECKED(UTickableTransformConstraint, bUseCurrentOffset)) { return false; } return true; } // hide offset properties for look at constraints static const FName MaintainOffsetPropName = GET_MEMBER_NAME_CHECKED(UTickableTransformConstraint, bMaintainOffset); static const FName DynamicOffsetPropName = GET_MEMBER_NAME_CHECKED(UTickableTransformConstraint, bDynamicOffset); if (PropertyName == MaintainOffsetPropName || PropertyName == DynamicOffsetPropName) { return false; } return true; });
1919 Вызывает DetailsView->SetIsPropertyVisibleDelegate(PropertyVisibility)
1921 Объявляет — const UConstraintsManager* Manager = UConstraintsManager::Find(World);
1922 Объявляет — const bool bIsStatic = Manager ? Manager->IsStaticConstraint(Constraint) : false;
1923 Объявляет — auto IsPropertyReadOnly = [bIsStatic](const FProperty* InProperty) { if (InProperty && InProperty->HasAnyPropertyFlags(CPF_DisableEditOnInstance)) { return !bIsStatic; } return false; };
1932 Объявляет — FIsPropertyReadOnly PropertyReadonly = FIsPropertyReadOnly::CreateLambda([IsPropertyReadOnly](const FPropertyAndParent& InPropertyAndParent) { if (IsPropertyReadOnly(&InPropertyAndParent.Property)) { return true; } const bool bIsParentReadOnly = InPropertyAndParent.ParentProperties.ContainsByPredicate([IsPropertyReadOnly](const FProperty* Parent) { return IsPropertyReadOnly(Parent); }); return bIsParentReadOnly; });
1946 Вызывает DetailsView->SetIsPropertyReadOnlyDelegate(PropertyReadonly)
1948 Объявляет — TArray<TWeakObjectPtr<UObject>> ConstrainsToEdit;
1949 Вызывает ConstrainsToEdit.Add(Constraint)
1951 Вызывает DetailsView->SetObjects(ConstrainsToEdit)
1954 Вызывает MenuBuilder.BeginSection("EditConstraint", LOCTEXT("EditConstraintHeader", "Edit Constraint"))
1956 Вызывает MenuBuilder.AddWidget( // Summary: This makes sure the menu anchor position is realigned when you open the menu near the edge of your screen, so the menu does // not spill over to the next screen. // Slate calls Prepass and then uses the widget's desired size. However, the details view always defers until next tick to compute it. // The width override forces a desired size. SNew(SBox).WidthOverride(480.f) [ DetailsView ], FText::GetEmpty(), true )
1965 Вызывает MenuBuilder.EndSection()
1968 Если (UTickableTransformConstraint* TransformConstraint = Cast<UTickableTransformConstraint>(Constraint))
1970   Объявляет — const FText ConstraintLabel = FText::FromName(ListItems[Index]->GetName());
1973   Вызывает MenuBuilder.BeginSection("BakeConstraint", LOCTEXT("BakeConstraintHeader", "Bake Constraint"))
1975   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("BakeConstraintLabel", "Bake"), FText::Format(LOCTEXT("BakeConstraintDoItTooltip", "Bake {0} transforms."), ConstraintLabel), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this, Constraint, World]() { const TSharedPtr<ISequencer>& Sequencer = WeakSequencer.IsValid() ? WeakSequencer.Pin() : nullptr; UTickableTransformConstraint* TransformConstraint = Cast<UTickableTransformConstraint>(Constraint); if (TransformConstraint && Sequencer) { FScopedTransaction Transaction(LOCTEXT("BakeConstraint", "Bake Constraint")); FConstraintBaker::Bake(World, TransformConstraint, WeakSequencer.Pin(), TOptional< FBakingAnimationKeySettings>(), TOptional<TArray<FFrameNumber>>()); } })), NAME_None, EUserInterfaceActionType::Button)
1992   Вызывает MenuBuilder.EndSection()
1995   Объявляет — FCanExecuteAction IsCompensationEnabled = FCanExecuteAction::CreateLambda([TransformConstraint]() { return TransformConstraint->bDynamicOffset; });
2000   Если (!bIsLookAtConstraint && WeakSequencer.IsValid())
2002     Вызывает MenuBuilder.BeginSection("KeyConstraint", LOCTEXT("KeyConstraintHeader", "Keys"))
2004     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CompensateKeyLabel", "Compensate Key"), FText::Format(LOCTEXT("CompensateKeyTooltip", "Compensate transform key for {0}."), ConstraintLabel), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([TransformConstraint, this]() { const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin(); const FFrameRate TickResolution = Sequencer->GetFocusedTickResolution(); const FFrameTime FrameTime = Sequencer->GetLocalTime().ConvertTo(TickResolution); const FFrameNumber Time = FrameTime.GetFrame(); FMovieSceneConstraintChannelHelper::Compensate(WeakSequencer.Pin(), TransformConstraint, TOptional<FFrameNumber>(Time), true /*bCompPreviousTick*/); }), IsCompensationEnabled), NAME_None, EUserInterfaceActionType::Button)
2019     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CompensateAllKeysLabel", "Compensate All Keys"), FText::Format(LOCTEXT("CompensateAllKeysTooltip", "Compensate all transform keys for {0}."), ConstraintLabel), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([TransformConstraint, this]() { FMovieSceneConstraintChannelHelper::Compensate(WeakSequencer.Pin(), TransformConstraint, TOptional<FFrameNumber>(), true /*bCompPreviousTick*/); }), IsCompensationEnabled), NAME_None, EUserInterfaceActionType::Button)
2030     Вызывает MenuBuilder.EndSection()
2034 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-47259"></a>

## SConstraintsEditionWidget::CreateContextMenu::__anon1e2387373202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1896 · function

```
SConstraintsEditionWidget::CreateContextMenu::__anon1e2387373202(const FPropertyAndParent& InPropertyAndParent)
```

Лямбда AST · строки 1896–1918

```
1895 Захват лямбды — [bIsLookAtConstraint]
1897 Объявляет — const FName PropertyName = InPropertyAndParent.Property.GetFName();
1899 Если (!bIsLookAtConstraint)
1901   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTickableTransformConstraint, bUseCurrentOffset))
1903     Возвращает false
1905   Возвращает true
1909 Объявляет — static const FName MaintainOffsetPropName = GET_MEMBER_NAME_CHECKED(UTickableTransformConstraint, bMaintainOffset);
1910 Объявляет — static const FName DynamicOffsetPropName = GET_MEMBER_NAME_CHECKED(UTickableTransformConstraint, bDynamicOffset);
1912 Если (PropertyName == MaintainOffsetPropName || PropertyName == DynamicOffsetPropName)
1914   Возвращает false
1917 Возвращает true
```

<a id="sym-47260"></a>

## SConstraintsEditionWidget::CreateContextMenu::__anon1e2387373302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1924 · function

```
SConstraintsEditionWidget::CreateContextMenu::__anon1e2387373302(const FProperty* InProperty)
```

Лямбда AST · строки 1924–1930

```
1923 Захват лямбды — [bIsStatic]
1925 Если (InProperty && InProperty->HasAnyPropertyFlags(CPF_DisableEditOnInstance))
1927   Возвращает !bIsStatic
1929 Возвращает false
```

<a id="sym-47261"></a>

## SConstraintsEditionWidget::CreateContextMenu::__anon1e2387373402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1933 · function

```
SConstraintsEditionWidget::CreateContextMenu::__anon1e2387373402(const FPropertyAndParent& InPropertyAndParent)
```

Лямбда AST · строки 1933–1945

```
1932 Захват лямбды — [IsPropertyReadOnly]
1934 Если (IsPropertyReadOnly(&InPropertyAndParent.Property))
1936   Возвращает true
1939 Объявляет — const bool bIsParentReadOnly = InPropertyAndParent.ParentProperties.ContainsByPredicate([IsPropertyReadOnly](const FProperty* Parent) { return IsPropertyReadOnly(Parent); });
1944 Возвращает bIsParentReadOnly
```

<a id="sym-47262"></a>

## SConstraintsEditionWidget::CreateContextMenu::__anon1e2387373402::__anon1e2387373502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1940 · function

```
SConstraintsEditionWidget::CreateContextMenu::__anon1e2387373402::__anon1e2387373502(const FProperty* Parent)
```

Лямбда AST · строки 1940–1942

```
1939 Захват лямбды — [IsPropertyReadOnly]
1941 Возвращает IsPropertyReadOnly(Parent)
```

<a id="sym-47263"></a>

## SConstraintsEditionWidget::CreateContextMenu::__anon1e2387373602

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1980 · function

```
SConstraintsEditionWidget::CreateContextMenu::__anon1e2387373602()
```

Лямбда AST · строки 1980–1988

```
1979 Захват лямбды — [this, Constraint, World]
1981 Объявляет — const TSharedPtr<ISequencer>& Sequencer = WeakSequencer.IsValid() ? WeakSequencer.Pin() : nullptr;
1982 Объявляет — UTickableTransformConstraint* TransformConstraint = Cast<UTickableTransformConstraint>(Constraint);
1983 Если (TransformConstraint && Sequencer)
1985   Объявляет — FScopedTransaction Transaction(LOCTEXT("BakeConstraint", "Bake Constraint"));
1986   Вызывает FConstraintBaker::Bake(World, TransformConstraint, WeakSequencer.Pin(), TOptional< FBakingAnimationKeySettings>(), TOptional<TArray<FFrameNumber>>())
```

<a id="sym-47264"></a>

## SConstraintsEditionWidget::CreateContextMenu::__anon1e2387373702

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 1996 · function

```
SConstraintsEditionWidget::CreateContextMenu::__anon1e2387373702()
```

Лямбда AST · строки 1996–1998

```
1995 Захват лямбды — [TransformConstraint]
1997 Возвращает TransformConstraint->bDynamicOffset
```

<a id="sym-47265"></a>

## SConstraintsEditionWidget::CreateContextMenu::__anon1e2387373802

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 2009 · function

```
SConstraintsEditionWidget::CreateContextMenu::__anon1e2387373802()
```

Лямбда AST · строки 2009–2015

```
2008 Захват лямбды — [TransformConstraint, this]
2010 Объявляет — const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
2011 Объявляет — const FFrameRate TickResolution = Sequencer->GetFocusedTickResolution();
2012 Объявляет — const FFrameTime FrameTime = Sequencer->GetLocalTime().ConvertTo(TickResolution);
2013 Объявляет — const FFrameNumber Time = FrameTime.GetFrame();
2014 Вызывает FMovieSceneConstraintChannelHelper::Compensate(WeakSequencer.Pin(), TransformConstraint, TOptional<FFrameNumber>(Time), true /*bCompPreviousTick*/)
```

<a id="sym-47266"></a>

## SConstraintsEditionWidget::CreateContextMenu::__anon1e2387373902

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 2024 · function

```
SConstraintsEditionWidget::CreateContextMenu::__anon1e2387373902()
```

Лямбда AST · строки 2024–2026

```
2023 Захват лямбды — [TransformConstraint, this]
2025 Вызывает FMovieSceneConstraintChannelHelper::Compensate(WeakSequencer.Pin(), TransformConstraint, TOptional<FFrameNumber>(), true /*bCompPreviousTick*/)
```

<a id="sym-47267"></a>

## SConstraintsEditionWidget::OnItemDoubleClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 2037 · function

```
void SConstraintsEditionWidget::OnItemDoubleClicked(ItemSharedPtr InItem)
```

AST · строки 2037–2058

```
2039 Объявляет — const int32 Index = ListItems.IndexOfByKey(InItem);
2040 Если (!ListItems.IsValidIndex(Index))
2042   Завершает вызов без значения
2045 Объявляет — UWorld* World = UE::Private::GetCurrentWorld();
2046 Если (!IsValid(World))
2048   Завершает вызов без значения
2051 Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(World);
2052 Объявляет — UTickableConstraint* Constraint = InItem->Constraint.Get();
2053 Объявляет — int32 ContIndex = Controller.GetConstraintsArray().Find(Constraint);
2054 Если (ContIndex != INDEX_NONE)
2056   Вызывает Constraint->SetActive(!Constraint->Active)
```

<a id="sym-47268"></a>

## SConstraintBakeWidget::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 2066 · function

```
void SConstraintBakeWidget::Construct(const FArguments & InArgs)
```

AST · строки 2066–2188

```
2068 Вызывает check(InArgs._Sequencer)
2069 Записывает в Sequencer значение InArgs._Sequencer
2071 Если (BakeConstraintSettings.IsSet() == false)
2073   Записывает в BakeConstraintSettings значение FBakingAnimationKeySettings()
2074   Объявляет — const FFrameRate TickResolution = Sequencer->GetFocusedTickResolution();
2075   Объявляет — const FFrameTime FrameTime = Sequencer->GetLocalTime().ConvertTo(TickResolution);
2076   Объявляет — FFrameNumber CurrentTime = FrameTime.GetFrame();
2078   Объявляет — TRange<FFrameNumber> Range = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene()->GetPlaybackRange();
2079   Объявляет — TArray<FFrameNumber> Keys;
2080   Объявляет — TArray < FKeyHandle> KeyHandles;
2082   Записывает в BakeConstraintSettings.GetValue().StartFrame значение Range.GetLowerBoundValue()
2083   Записывает в BakeConstraintSettings.GetValue().EndFrame значение Range.GetUpperBoundValue()
2087 Записывает в Settings значение MakeShared<TStructOnScope<FBakingAnimationKeySettings>>()
2088 Вызывает Settings->InitializeAs<FBakingAnimationKeySettings>(BakeConstraintSettings.GetValue())
2090 Объявляет — FStructureDetailsViewArgs StructureViewArgs;
2091 Записывает в StructureViewArgs.bShowObjects значение true
2092 Записывает в StructureViewArgs.bShowAssets значение true
2093 Записывает в StructureViewArgs.bShowClasses значение true
2094 Записывает в StructureViewArgs.bShowInterfaces значение true
2096 Объявляет — FDetailsViewArgs ViewArgs;
2097 Записывает в ViewArgs.bAllowSearch значение false
2098 Записывает в ViewArgs.bHideSelectionTip значение false
2099 Записывает в ViewArgs.bShowObjectLabel значение false
2101 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
2103 Записывает в DetailsView значение PropertyEditor.CreateStructureDetailView(ViewArgs, StructureViewArgs, TSharedPtr<FStructOnScope>())
2104 Вызывает DetailsView->GetDetailsView()->RegisterInstancedCustomPropertyTypeLayout("FrameNumber", FOnGetPropertyTypeCustomizationInstance::CreateSP(Sequencer.ToSharedRef(), &ISequencer::MakeFrameNumberDetailsCustomization))
2106 Вызывает DetailsView->SetStructureData(Settings)
2109 Операция — ChildSlot [ SNew(SBorder) .Visibility(EVisibility::Visible) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.f)) [ SAssignNew(ListView, ConstraintItemListView) .SelectionMode(ESelectionMode::Multi) .ListItemsSource(&ListItems) .OnGenerateRow(this, &SConstraintBakeWidget::OnGenerateWidgetForItem) ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 8.f, 0.f, 0.f) [ DetailsView->GetWidget().ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 16.f, 0.f, 8.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(8.f, 0.f, 0.f, 0.f) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("OK", "OK")) .OnClicked_Lambda([this, InArgs]() { BakeSelected(); CloseDialog(); return FReply::Handled(); }) .IsEnabled_Lambda([this]() { return (ListItems.Num() > 0 && Settings.IsValid()); }) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(8.f, 0.f, 16.f, 0.f) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked_Lambda([this]() { CloseDialog(); return FReply::Handled(); }) ] ] ] ]
2186 Вызывает RefreshConstraintList()
2187 Вызывает RegisterNotifications()
```

<a id="sym-47269"></a>

## SConstraintBakeWidget::Construct::__anon1e2387373a02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 2155 · function

```
SConstraintBakeWidget::Construct::__anon1e2387373a02()
```

Лямбда AST · строки 2155–2160

```
2154 Захват лямбды — [this, InArgs]
2156 Вызывает BakeSelected()
2157 Вызывает CloseDialog()
2158 Возвращает FReply::Handled()
```

<a id="sym-47270"></a>

## SConstraintBakeWidget::Construct::__anon1e2387373b02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 2162 · function

```
SConstraintBakeWidget::Construct::__anon1e2387373b02()
```

Лямбда AST · строки 2162–2164

```
2161 Захват лямбды — [this]
2163 Возвращает (ListItems.Num() > 0 && Settings.IsValid())
```

<a id="sym-47271"></a>

## SConstraintBakeWidget::Construct::__anon1e2387373c02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 2178 · function

```
SConstraintBakeWidget::Construct::__anon1e2387373c02()
```

Лямбда AST · строки 2178–2181

```
2177 Захват лямбды — [this]
2179 Вызывает CloseDialog()
2180 Возвращает FReply::Handled()
```

<a id="sym-47272"></a>

## SConstraintBakeWidget::OnGenerateWidgetForItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 2190 · function

```
TSharedRef<ITableRow> SConstraintBakeWidget::OnGenerateWidgetForItem(ItemSharedPtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 2190–2199

```
2194 Возвращает SNew(STableRow<ItemSharedPtr>, OwnerTable) [ SNew(SBakeConstraintItem, InItem.ToSharedRef(), SharedThis(this)) ]
```

<a id="sym-47273"></a>

## SConstraintBakeWidget::Tick

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 2201 · function

```
void SConstraintBakeWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 2201–2210

```
2203 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
2205 Если (bNeedsRefresh)
2207   Вызывает RefreshConstraintList()
2208   Записывает в bNeedsRefresh значение false
```

<a id="sym-47274"></a>

## SConstraintBakeWidget::RefreshConstraintList

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 2213 · function

```
int32 SConstraintBakeWidget::RefreshConstraintList()
```

AST · строки 2213–2218

```
2215 Объявляет — int32 Num = FBaseConstraintListWidget::RefreshConstraintList();
2216 Вызывает ListView->SetItemSelection(ListItems, true, ESelectInfo::Direct)
2217 Возвращает Num
```

<a id="sym-47275"></a>

## SConstraintBakeWidget::BakeSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 2220 · function

```
void SConstraintBakeWidget::BakeSelected()
```

AST · строки 2220–2239

```
2222 Объявляет — TArray<TSharedPtr<FEditableConstraintItem>> Selection = ListView->GetSelectedItems();
2223 Объявляет — TArray<UTickableTransformConstraint*> Constraints;
2224 Перебор — for (TSharedPtr<FEditableConstraintItem>& Item : Selection)
2226   Если (UTickableTransformConstraint* TransformConstraint = Cast<UTickableTransformConstraint>(Item->Constraint.Get()))
2228     Вызывает Constraints.Add(TransformConstraint)
2231 Объявляет — UWorld* World = UE::Private::GetCurrentWorld();
2233 Объявляет — FBakingAnimationKeySettings* BakeSettings = Settings->Get();
2235 Объявляет — FScopedTransaction Transaction(LOCTEXT("BakeConstraints", "Bake Constraints"));
2236 Вызывает FConstraintBaker::BakeMultiple(World,Constraints, Sequencer,*BakeSettings )
2237 Записывает в BakeConstraintSettings значение *BakeSettings
2238 Вызывает InvalidateConstraintList()
```

<a id="sym-47276"></a>

## SConstraintBakeWidget::OpenDialog

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 2247 · function

```
FReply SConstraintBakeWidget::OpenDialog(bool bModal)
```

AST · строки 2247–2281

```
2249 Вызывает check(!DialogWindow.IsValid())
2251 Объявляет — const FVector2D CursorPos = FSlateApplication::Get().GetCursorPos();
2253 Объявляет — TSharedRef<SConstraintBakedWidgetWindow> Window = SNew(SConstraintBakedWidgetWindow) .Title(LOCTEXT("SConstraintsBakeWidgetTitle", "Bake Constraints")) .CreateTitleBar(true) .Type(EWindowType::Normal) .SizingRule(ESizingRule::Autosized) .ScreenPosition(CursorPos) .FocusWhenFirstShown(true) .ActivationPolicy(EWindowActivationPolicy::FirstShown) [ AsShared() ];
2265 Вызывает Window->SetWidgetToFocusOnActivate(AsShared())
2267 Записывает в DialogWindow значение Window
2269 Вызывает Window->MoveWindowTo(CursorPos)
2271 Если (bModal)
2273   Вызывает GEditor->EditorAddModalWindow(Window)
2275 Иначе
2277   Вызывает FSlateApplication::Get().AddWindow(Window)
2280 Возвращает FReply::Handled()
```

<a id="sym-47277"></a>

## SConstraintBakeWidget::CloseDialog

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 2283 · function

```
void SConstraintBakeWidget::CloseDialog()
```

AST · строки 2283–2290

```
2285 Если (DialogWindow.IsValid())
2287   Вызывает DialogWindow.Pin()->RequestDestroyWindow()
2288   Вызывает DialogWindow.Reset()
```

<a id="sym-47278"></a>

## SBakeConstraintItem::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 2297 · function

```
void SBakeConstraintItem::Construct(const FArguments & InArgs,const TSharedPtr<FEditableConstraintItem> & InItem,TSharedPtr<SConstraintBakeWidget> InConstraintsWidget)
```

AST · строки 2297–2427

```
2302 Объявляет — using namespace UE::Private;
2304 Записывает в ConstraintItem значение InItem
2305 Записывает в ConstraintsWidget значение InConstraintsWidget
2307 Объявляет — static const FSlateBrush* RoundedBoxBrush = FControlRigEditorStyle::Get().GetBrush(TEXT("ControlRig.SpacePicker.RoundedRect"));
2310 Объявляет — const uint8 ConstraintType = static_cast<uint8>(InItem->Type);
2314 Объявляет — auto GetConstraint = [this]() -> UTickableConstraint* { UWorld* World = GetCurrentWorld(); if (!IsValid(World)) { return nullptr; } const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(World); UTickableConstraint* Constraint = ConstraintItem->Constraint.Get(); int32 Index = Controller.GetConstraintsArray().Find(Constraint); if (Index == INDEX_NONE) { return nullptr; } return Constraint; };
2331 Объявляет — TWeakObjectPtr<UTickableConstraint> Constraint = GetConstraint();
2334 Объявляет — TWeakPtr<ISequencer> WeakSequencer = GetSequencerChecked();
2337 Объявляет — FString ParentLabel(TEXT("undefined")), ChildLabel(TEXT("undefined"));
2340 Объявляет — FString ParentFullLabel = ParentLabel, ChildFullLabel = ChildLabel;
2341 Если (IsValid(Constraint.Get()))
2343   Вызывает Constraint->GetFullLabel().Split(HandleLabelDelimiter, &ParentFullLabel, &ChildFullLabel)
2347 Операция — ChildSlot .Padding(FMargin(8.f, 2.f, 12.f, 2.f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .Padding(0) [ SNew(SBorder) .Padding(FMargin(5.0, 2.0, 5.0, 2.0)) .BorderImage(RoundedBoxBrush) .BorderBackgroundColor_Lambda([Constraint]() { return FStyleColors::Transparent; }) .Content() [ SNew(SHorizontalBox) // constraint icon + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(FMargin(0.f, 0.f, 3.f, 0.f)) [ SNew(SImage) .Image(FConstraintInfo::GetBrush(ConstraintType)) .ColorAndOpacity(FSlateColor::UseForeground()) ] // constraint name + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(0) [ SNew(STextBlock) .Text_Lambda([Constraint, ParentLabel, ChildLabel]() { FString CurrentParentLabel = ParentLabel, CurrentChildLabel = ChildLabel; if (Constraint.IsValid() && IsValid(Constraint.Get()) && Constraint->IsValid()) { FString Label = Constraint->GetLabel(); Label.Split(HandleLabelDelimiter, &CurrentParentLabel, &CurrentChildLabel); } static constexpr TCHAR LabelFormat[] = TEXT("%s <-- %s"); const FString Label = FString::Printf(LabelFormat, *CurrentParentLabel, *CurrentChildLabel); return FText::FromString(Label); }) .Font_Lambda([Constraint]() { if (!Constraint.IsValid() || !IsValid(Constraint.Get())) { return IDetailLayoutBuilder::GetDetailFont(); } return Constraint->Active ? IDetailLayoutBuilder::GetDetailFont() : IDetailLayoutBuilder::GetDetailFontItalic(); }) .ToolTipText_Lambda([Constraint, ParentFullLabel, ChildFullLabel]() { if (!Constraint.IsValid() || !IsValid(Constraint.Get())) { return FText(); } static constexpr TCHAR ToolTipFormat[] = TEXT("%s constraint between parent '%s' and child '%s'."); const FString TypeLabel = Constraint->GetTypeLabel(); const FString FullLabel = FString::Printf(ToolTipFormat, *TypeLabel, *ParentFullLabel, *ChildFullLabel); return FText::FromString(FullLabel); }) ] ] ] ]
```

<a id="sym-47279"></a>

## SBakeConstraintItem::Construct::__anon1e2387373d02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 2315 · function

```
UTickableConstraint * SBakeConstraintItem::Construct::__anon1e2387373d02()
```

Лямбда AST · строки 2315–2330

```
2314 Захват лямбды — [this]
2316 Объявляет — UWorld* World = GetCurrentWorld();
2317 Если (!IsValid(World))
2319   Возвращает nullptr
2322 Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(World);
2323 Объявляет — UTickableConstraint* Constraint = ConstraintItem->Constraint.Get();
2324 Объявляет — int32 Index = Controller.GetConstraintsArray().Find(Constraint);
2325 Если (Index == INDEX_NONE)
2327   Возвращает nullptr
2329 Возвращает Constraint
```

<a id="sym-47280"></a>

## SBakeConstraintItem::Construct::__anon1e2387373e02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 2362 · function

```
SBakeConstraintItem::Construct::__anon1e2387373e02()
```

Лямбда AST · строки 2362–2364

```
2361 Захват лямбды — [Constraint]
2363 Возвращает FStyleColors::Transparent
```

<a id="sym-47281"></a>

## SBakeConstraintItem::Construct::__anon1e2387373f02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 2390 · function

```
SBakeConstraintItem::Construct::__anon1e2387373f02()
```

Лямбда AST · строки 2390–2400

```
2389 Захват лямбды — [Constraint, ParentLabel, ChildLabel]
2391 Объявляет — FString CurrentParentLabel = ParentLabel, CurrentChildLabel = ChildLabel;
2392 Если (Constraint.IsValid() && IsValid(Constraint.Get()) && Constraint->IsValid())
2394   Объявляет — FString Label = Constraint->GetLabel();
2395   Вызывает Label.Split(HandleLabelDelimiter, &CurrentParentLabel, &CurrentChildLabel)
2397 Объявляет — static constexpr TCHAR LabelFormat[] = TEXT("%s <-- %s");
2398 Объявляет — const FString Label = FString::Printf(LabelFormat, *CurrentParentLabel, *CurrentChildLabel);
2399 Возвращает FText::FromString(Label)
```

<a id="sym-47282"></a>

## SBakeConstraintItem::Construct::__anon1e2387374002

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 2402 · function

```
SBakeConstraintItem::Construct::__anon1e2387374002()
```

Лямбда AST · строки 2402–2408

```
2401 Захват лямбды — [Constraint]
2403 Если (!Constraint.IsValid() || !IsValid(Constraint.Get()))
2405   Возвращает IDetailLayoutBuilder::GetDetailFont()
2407 Возвращает Constraint->Active ? IDetailLayoutBuilder::GetDetailFont() : IDetailLayoutBuilder::GetDetailFontItalic()
```

<a id="sym-47283"></a>

## SBakeConstraintItem::Construct::__anon1e2387374102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.cpp, строка 2410 · function

```
SBakeConstraintItem::Construct::__anon1e2387374102()
```

Лямбда AST · строки 2410–2420

```
2409 Захват лямбды — [Constraint, ParentFullLabel, ChildFullLabel]
2411 Если (!Constraint.IsValid() || !IsValid(Constraint.Get()))
2413   Возвращает FText()
2416 Объявляет — static constexpr TCHAR ToolTipFormat[] = TEXT("%s constraint between parent '%s' and child '%s'.");
2417 Объявляет — const FString TypeLabel = Constraint->GetTypeLabel();
2418 Объявляет — const FString FullLabel = FString::Printf(ToolTipFormat, *TypeLabel, *ParentFullLabel, *ChildFullLabel);
2419 Возвращает FText::FromString(FullLabel)
```

<a id="sym-47284"></a>

## DECLARE_DELEGATE

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 23 · prototype

```
DECLARE_DELEGATE(FOnConstraintCreated)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnConstraintCreated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-47285"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 34 · prototype

```
DECLARE_DELEGATE_RetVal(FConstrainable,FOnGetConstrainable)
```

Явное объявление · строки 34–34

```
Объявляет одноадресный делегат. Аргументы объявления — (FConstrainable,FOnGetConstrainable). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-47286"></a>

## FConstraintInfo::GetBrush

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 43 · prototype

```
const FSlateBrush * FConstraintInfo::GetBrush(uint8 InType)
```

[Разбор связанной реализации](symbols-0048.md#sym-47160)

<a id="sym-47287"></a>

## FConstraintInfo::GetType

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 44 · prototype

```
int8 FConstraintInfo::GetType(UClass * InClass)
```

[Разбор связанной реализации](symbols-0048.md#sym-47161)

<a id="sym-47288"></a>

## FConstraintInfo::GetConfigurable

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 45 · prototype

```
UTickableTransformConstraint * FConstraintInfo::GetConfigurable(ETransformConstraintType InType)
```

[Разбор связанной реализации](symbols-0048.md#sym-47162)

<a id="sym-47289"></a>

## FConstraintInfo::GetBrushes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 48 · prototype

```
const TArray<const FSlateBrush * > & FConstraintInfo::GetBrushes()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 84](symbols-0048.md#sym-47160)

<a id="sym-47290"></a>

## FConstraintInfo::GetConstraintToType

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 49 · prototype

```
const TMap<UClass *,ETransformConstraintType> & FConstraintInfo::GetConstraintToType()
```

[Разбор связанной реализации](symbols-0048.md#sym-47158)

<a id="sym-47291"></a>

## FConstraintInfo::GetConfigurableConstraints

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 50 · prototype

```
const TArray<UTickableTransformConstraint * > & FConstraintInfo::GetConfigurableConstraints()
```

[Разбор связанной реализации](symbols-0048.md#sym-47159)

<a id="sym-47292"></a>

## FDroppableConstraintItem::Make

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 68 · function

```
TSharedRef<FDroppableConstraintItem> FDroppableConstraintItem::Make(ETransformConstraintType InType)
```

AST · строки 68–71

```
70 Возвращает MakeShareable(new FDroppableConstraintItem(InType))
```

<a id="sym-47293"></a>

## FDroppableConstraintItem::FDroppableConstraintItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 76 · function

```
FDroppableConstraintItem::FDroppableConstraintItem(ETransformConstraintType InType)
```

AST · строки 76–78

```
77 Инициализирует — : Type(InType)
78 Пустое тело функции.
```

<a id="sym-47294"></a>

## FDroppableConstraintItem::FDroppableConstraintItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 79 · prototype

```
FDroppableConstraintItem::FDroppableConstraintItem()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-47295"></a>

## SConstraintMenuEntry::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 89 · function

```
SConstraintMenuEntry::SLATE_BEGIN_ARGS(SConstraintMenuEntry)
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-47296"></a>

## SConstraintMenuEntry::SLATE_EVENT

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 91 · prototype

```
SConstraintMenuEntry::SLATE_EVENT(FOnConstraintCreated,OnConstraintCreated)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-47297"></a>

## SConstraintMenuEntry::OnMouseButtonDown

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 103 · prototype

```
FReply SConstraintMenuEntry::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0048.md#sym-47179)

Комментарий исходника

```
SWidget interface
```

<a id="sym-47298"></a>

## SConstraintMenuEntry::OnMouseButtonUp

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 104 · prototype

```
FReply SConstraintMenuEntry::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0048.md#sym-47183)

<a id="sym-47299"></a>

## SConstraintMenuEntry::OnDragDetected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 105 · prototype

```
FReply SConstraintMenuEntry::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0048.md#sym-47184)

<a id="sym-47300"></a>

## SConstraintMenuEntry::CreateFromSelectionOrPicker

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 111 · prototype

```
FReply SConstraintMenuEntry::CreateFromSelectionOrPicker(const bool bUseDefault) const
```

[Разбор связанной реализации](symbols-0048.md#sym-47185)

Комментарий исходника

```
Uses the current selected parent or pick a new one if none has been set.
```

<a id="sym-47301"></a>

## SConstraintMenuEntry::CreateSelectionPicker

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 114 · prototype

```
FReply SConstraintMenuEntry::CreateSelectionPicker(const bool bUseDefault) const
```

[Разбор связанной реализации](symbols-0048.md#sym-47186)

Комментарий исходника

```
Activates the ActorPickerMode to pick a parent in the viewport.
```

<a id="sym-47302"></a>

## SConstraintMenuEntry::GenerateConstraintDefaultWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 123 · prototype

```
TSharedRef<SWidget> SConstraintMenuEntry::GenerateConstraintDefaultWidget()
```

[Разбор связанной реализации](symbols-0048.md#sym-47180)

Комментарий исходника

```
Creates a widget to edit the constraint default properties.
```

<a id="sym-47303"></a>

## SConstraintMenuEntry::OnParentPicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 126 · prototype

```
void SConstraintMenuEntry::OnParentPicked(AActor * InParent,const FOnConstraintCreated & InDelegate,const ETransformConstraintType InConstraintType,const bool bUseDefault)
```

[Разбор связанной реализации](symbols-0048.md#sym-47188)

Комментарий исходника

```
Creates the constraint between the current selection and the picked actor.
```

<a id="sym-47304"></a>

## FEditableConstraintItem::Make

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 155 · function

```
TSharedRef<FEditableConstraintItem> FEditableConstraintItem::Make(UTickableConstraint * InConstraint,ETransformConstraintType InType)
```

AST · строки 155–160

```
159 Возвращает MakeShareable(new FEditableConstraintItem(InConstraint, InType))
```

<a id="sym-47305"></a>

## FEditableConstraintItem::GetName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 165 · function

```
FName FEditableConstraintItem::GetName() const
```

AST · строки 165–172

```
167 Если (Constraint.IsValid())
169   Возвращает Constraint->GetFName()
171 Возвращает NAME_None
```

<a id="sym-47306"></a>

## FEditableConstraintItem::GetLabel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 173 · function

```
FString FEditableConstraintItem::GetLabel() const
```

AST · строки 173–180

```
175 Если (Constraint.IsValid())
177   Возвращает Constraint->GetLabel()
179 Возвращает FString()
```

<a id="sym-47307"></a>

## FEditableConstraintItem::FEditableConstraintItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 183 · function

```
FEditableConstraintItem::FEditableConstraintItem(UTickableConstraint * InConstraint,ETransformConstraintType InType)
```

AST · строки 183–186

```
184 Инициализирует — : Constraint(InConstraint) , Type(InType)
186 Пустое тело функции.
```

<a id="sym-47308"></a>

## FEditableConstraintItem::FEditableConstraintItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 187 · function

```
FEditableConstraintItem::FEditableConstraintItem()
```

AST · строки 187–187

```
187 Пустое тело функции.
```

<a id="sym-47309"></a>

## SEditableConstraintItem::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 197 · function

```
SEditableConstraintItem::SLATE_BEGIN_ARGS(SEditableConstraintItem)
```

AST · строки 197–197

```
197 Пустое тело функции.
```

<a id="sym-47310"></a>

## SEditableConstraintItem::SLATE_END_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 198 · prototype

```
SEditableConstraintItem::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-47311"></a>

## FBaseConstraintListWidget::~FBaseConstraintListWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 232 · prototype

```
UE_API FBaseConstraintListWidget::~FBaseConstraintListWidget()
```

[Разбор связанной реализации](symbols-0048.md#sym-47209)

<a id="sym-47312"></a>

## FBaseConstraintListWidget::PostUndo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 234 · prototype

```
UE_API void FBaseConstraintListWidget::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0048.md#sym-47213)

Комментарий исходника

```
FEditorUndoClient interface
```

<a id="sym-47313"></a>

## FBaseConstraintListWidget::PostRedo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 235 · prototype

```
UE_API void FBaseConstraintListWidget::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0048.md#sym-47214)

<a id="sym-47314"></a>

## FBaseConstraintListWidget::InvalidateConstraintList

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 239 · prototype

```
UE_API void FBaseConstraintListWidget::InvalidateConstraintList()
```

[Разбор связанной реализации](symbols-0048.md#sym-47215)

Комментарий исходника

```
Invalidates the constraint list for further rebuild.
```

<a id="sym-47315"></a>

## FBaseConstraintListWidget::RefreshConstraintList

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 242 · prototype

```
UE_API int32 FBaseConstraintListWidget::RefreshConstraintList()
```

[Разбор связанной реализации](symbols-0048.md#sym-47218)

Комментарий исходника

```
Rebuild the constraint list based on the current selection.
```

<a id="sym-47316"></a>

## FBaseConstraintListWidget::OnActorSelectionChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 245 · prototype

```
UE_API void FBaseConstraintListWidget::OnActorSelectionChanged(const TArray<UObject * > & NewSelection,bool bForceRefresh)
```

[Разбор связанной реализации](symbols-0048.md#sym-47219)

Комментарий исходника

```
Triggers a constraint list invalidation when selection in the level viewport.
```

<a id="sym-47317"></a>

## FBaseConstraintListWidget::GetShowConstraints

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 248 · function

```
EShowConstraints FBaseConstraintListWidget::GetShowConstraints() const
```

AST · строки 248–248

```
248 Возвращает ShowConstraints
```

<a id="sym-47318"></a>

## FBaseConstraintListWidget::SetShowConstraints

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 249 · function

```
void FBaseConstraintListWidget::SetShowConstraints(EShowConstraints InShowConstraints)
```

AST · строки 249–256

```
251 Если (InShowConstraints != ShowConstraints)
253   Записывает в ShowConstraints значение InShowConstraints
254   Вызывает InvalidateConstraintList()
```

<a id="sym-47319"></a>

## FBaseConstraintListWidget::GetShowConstraintsText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 257 · prototype

```
UE_API FText FBaseConstraintListWidget::GetShowConstraintsText(EShowConstraints Index) const
```

[Разбор связанной реализации](symbols-0048.md#sym-47216)

<a id="sym-47320"></a>

## FBaseConstraintListWidget::GetShowConstraintsTooltip

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 258 · prototype

```
UE_API FText FBaseConstraintListWidget::GetShowConstraintsTooltip(EShowConstraints Index) const
```

[Разбор связанной реализации](symbols-0048.md#sym-47217)

<a id="sym-47321"></a>

## FBaseConstraintListWidget::RegisterNotifications

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 265 · prototype

```
void FBaseConstraintListWidget::RegisterNotifications()
```

[Разбор связанной реализации](symbols-0048.md#sym-47210)

<a id="sym-47322"></a>

## FBaseConstraintListWidget::UnregisterNotifications

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 266 · prototype

```
void FBaseConstraintListWidget::UnregisterNotifications()
```

[Разбор связанной реализации](symbols-0048.md#sym-47212)

<a id="sym-47323"></a>

## SConstraintsEditionWidget::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 293 · function

```
SConstraintsEditionWidget::SLATE_BEGIN_ARGS(SConstraintsEditionWidget)
```

AST · строки 293–293

```
293 Пустое тело функции.
```

<a id="sym-47324"></a>

## SConstraintsEditionWidget::SLATE_NAMED_SLOT

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 296 · prototype

```
SConstraintsEditionWidget::SLATE_NAMED_SLOT(FArguments,LeftSplitterContent)
```

[Одноимённые определения макроса](macros.md#macro-1812)

Комментарий исходника

```
This is a temporary way to allow you to add "rows" above the details for this panel. This will be revisited in 5.8.
```

<a id="sym-47325"></a>

## SConstraintsEditionWidget::Tick

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 308 · prototype

```
UE_API void SConstraintsEditionWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0048.md#sym-47235)

Комментарий исходника

```
Override for SWidget::Tick
```

<a id="sym-47326"></a>

## SConstraintsEditionWidget::CanMoveUp

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 311 · prototype

```
UE_API bool SConstraintsEditionWidget::CanMoveUp(const TSharedPtr<FEditableConstraintItem> & Item) const
```

[Разбор связанной реализации](symbols-0048.md#sym-47249)

<a id="sym-47327"></a>

## SConstraintsEditionWidget::CanMoveDown

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 312 · prototype

```
UE_API bool SConstraintsEditionWidget::CanMoveDown(const TSharedPtr<FEditableConstraintItem> & Item) const
```

[Разбор связанной реализации](symbols-0048.md#sym-47250)

<a id="sym-47328"></a>

## SConstraintsEditionWidget::MoveItemUp

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 315 · prototype

```
UE_API void SConstraintsEditionWidget::MoveItemUp(const TSharedPtr<FEditableConstraintItem> & Item)
```

[Разбор связанной реализации](symbols-0048.md#sym-47251)

<a id="sym-47329"></a>

## SConstraintsEditionWidget::MoveItemDown

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 316 · prototype

```
UE_API void SConstraintsEditionWidget::MoveItemDown(const TSharedPtr<FEditableConstraintItem> & Item)
```

[Разбор связанной реализации](symbols-0048.md#sym-47252)

<a id="sym-47330"></a>

## SConstraintsEditionWidget::RemoveItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 319 · prototype

```
UE_API void SConstraintsEditionWidget::RemoveItem(const TSharedPtr<FEditableConstraintItem> & Item)
```

[Разбор связанной реализации](symbols-0048.md#sym-47253)

<a id="sym-47331"></a>

## SConstraintsEditionWidget::InvalidateConstraintList

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 322 · prototype

```
UE_API void SConstraintsEditionWidget::InvalidateConstraintList()
```

[Разбор связанной реализации](symbols-0048.md#sym-47254)

Комментарий исходника

```
FBaseConstraintListWidget overrides
```

<a id="sym-47332"></a>

## SConstraintsEditionWidget::SequencerChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 325 · prototype

```
UE_API void SConstraintsEditionWidget::SequencerChanged(const TWeakPtr<ISequencer> & InNewSequencer)
```

[Разбор связанной реализации](symbols-0048.md#sym-47255)

Комментарий исходника

```
Notify from sequencer changed.
```

<a id="sym-47333"></a>

## SConstraintsEditionWidget::ResetParent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 328 · prototype

```
UE_API void SConstraintsEditionWidget::ResetParent()
```

[Разбор связанной реализации](symbols-0048.md#sym-47220)

Комментарий исходника

```
Resets the selected parent data.
```

<a id="sym-47334"></a>

## SConstraintsEditionWidget::GetParent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 331 · prototype

```
UE_API const FConstrainable & SConstraintsEditionWidget::GetParent() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47221)

Комментарий исходника

```
Returns the parent that has been set using the chooser widget.
```

<a id="sym-47335"></a>

## SConstraintsEditionWidget::IsParentValid

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 332 · prototype

```
UE_API bool SConstraintsEditionWidget::IsParentValid() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47222)

<a id="sym-47336"></a>

## SConstraintsEditionWidget::UpdateParent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 337 · prototype

```
UE_API void SConstraintsEditionWidget::UpdateParent(AActor * InActor)
```

[Разбор связанной реализации](symbols-0048.md#sym-47223)

Комментарий исходника

```
Updates the current constrainable parent data.
```

<a id="sym-47337"></a>

## SConstraintsEditionWidget::OnGetParentMenuContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 343 · prototype

```
UE_API TSharedRef<SWidget> SConstraintsEditionWidget::OnGetParentMenuContent()
```

[Разбор связанной реализации](symbols-0048.md#sym-47236)

Комментарий исходника

```
Widgets to set the constrainable parent without using the picker.
```

<a id="sym-47338"></a>

## SConstraintsEditionWidget::GetActorChooserWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 344 · prototype

```
UE_API TSharedPtr<SComboButton> SConstraintsEditionWidget::GetActorChooserWidget()
```

[Разбор связанной реализации](symbols-0048.md#sym-47242)

<a id="sym-47339"></a>

## SConstraintsEditionWidget::GetUseSelectedActorWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 345 · prototype

```
UE_API TSharedRef<SWidget> SConstraintsEditionWidget::GetUseSelectedActorWidget()
```

[Разбор связанной реализации](symbols-0048.md#sym-47246)

<a id="sym-47340"></a>

## SConstraintsEditionWidget::OnParentMenuOpenChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 346 · prototype

```
UE_API void SConstraintsEditionWidget::OnParentMenuOpenChanged(bool bOpened)
```

[Разбор связанной реализации](symbols-0048.md#sym-47241)

<a id="sym-47341"></a>

## SConstraintsEditionWidget::OnGenerateWidgetForItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 349 · prototype

```
UE_API TSharedRef<ITableRow> SConstraintsEditionWidget::OnGenerateWidgetForItem(ItemSharedPtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0048.md#sym-47248)

Комментарий исходника

```
Generates a widget for the specified item
```

<a id="sym-47342"></a>

## SConstraintsEditionWidget::CreateContextMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 356 · prototype

```
UE_API TSharedPtr<SWidget> SConstraintsEditionWidget::CreateContextMenu()
```

[Разбор связанной реализации](symbols-0048.md#sym-47258)

Комментарий исходника

```
@todo documentation.
```

<a id="sym-47343"></a>

## SConstraintsEditionWidget::OnItemDoubleClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 357 · prototype

```
UE_API void SConstraintsEditionWidget::OnItemDoubleClicked(ItemSharedPtr InItem)
```

[Разбор связанной реализации](symbols-0048.md#sym-47267)

<a id="sym-47344"></a>

## SConstraintsEditionWidget::OnBakeClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 359 · prototype

```
UE_API FReply SConstraintsEditionWidget::OnBakeClicked()
```

[Разбор связанной реализации](symbols-0048.md#sym-47257)

<a id="sym-47345"></a>

## SConstraintsEditionWidget::UpdateSequencer

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 361 · prototype

```
UE_API void SConstraintsEditionWidget::UpdateSequencer()
```

[Разбор связанной реализации](symbols-0048.md#sym-47256)

<a id="sym-47346"></a>

## SConstraintsEditionWidget::SequencerTimeChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 365 · prototype

```
UE_API bool SConstraintsEditionWidget::SequencerTimeChanged()
```

[Разбор связанной реализации](symbols-0048.md#sym-47234)

<a id="sym-47347"></a>

## SConstraintBakeWidget::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 376 · function

```
SConstraintBakeWidget::SLATE_BEGIN_ARGS(SConstraintBakeWidget)
```

AST · строки 376–378

```
377 Инициализирует — : _Sequencer(nullptr)
378 Пустое тело функции.
```

<a id="sym-47348"></a>

## SConstraintBakeWidget::SLATE_ARGUMENT

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 380 · prototype

```
SConstraintBakeWidget::SLATE_ARGUMENT(TSharedPtr<ISequencer>,Sequencer)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-47349"></a>

## SConstraintBakeWidget::~SConstraintBakeWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 384 · prototype

```
SConstraintBakeWidget::~SConstraintBakeWidget()
```

Явное объявление · строки 384–384

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-47350"></a>

## SConstraintBakeWidget::OpenDialog

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 386 · prototype

```
UE_API FReply SConstraintBakeWidget::OpenDialog(bool bModal=true)
```

[Разбор связанной реализации](symbols-0048.md#sym-47276)

<a id="sym-47351"></a>

## SConstraintBakeWidget::CloseDialog

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 387 · prototype

```
UE_API void SConstraintBakeWidget::CloseDialog()
```

[Разбор связанной реализации](symbols-0048.md#sym-47277)

<a id="sym-47352"></a>

## SConstraintBakeWidget::Tick

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 390 · prototype

```
UE_API void SConstraintBakeWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0048.md#sym-47273)

Комментарий исходника

```
SWidget overrides
```

<a id="sym-47353"></a>

## SConstraintBakeWidget::RefreshConstraintList

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 393 · prototype

```
UE_API int32 SConstraintBakeWidget::RefreshConstraintList()
```

[Разбор связанной реализации](symbols-0048.md#sym-47274)

Комментарий исходника

```
FBaseConstraintListWidget overrides
```

<a id="sym-47354"></a>

## SConstraintBakeWidget::BakeSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 396 · prototype

```
UE_API void SConstraintBakeWidget::BakeSelected()
```

[Разбор связанной реализации](symbols-0048.md#sym-47275)

<a id="sym-47355"></a>

## SConstraintBakeWidget::OnGenerateWidgetForItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 399 · prototype

```
UE_API TSharedRef<ITableRow> SConstraintBakeWidget::OnGenerateWidgetForItem(ItemSharedPtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0048.md#sym-47272)

Комментарий исходника

```
Generates a widget for the specified item
```

<a id="sym-47356"></a>

## SBakeConstraintItem::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 418 · function

```
SBakeConstraintItem::SLATE_BEGIN_ARGS(SBakeConstraintItem)
```

AST · строки 418–418

```
418 Пустое тело функции.
```

<a id="sym-47357"></a>

## SBakeConstraintItem::SLATE_END_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Constraints/SConstraintsWidget.h, строка 419 · prototype

```
SBakeConstraintItem::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-47358"></a>

## FControlRigRigHierarchyToGraphDragAndDropContext::GetSectionTitle

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigContextMenuContext.cpp, строка 10 · function

```
FString FControlRigRigHierarchyToGraphDragAndDropContext::GetSectionTitle() const
```

AST · строки 10–23

```
12 Объявляет — TArray<FString> NameStrings;
13 Перебор — for (const FRigHierarchyKey& HierarchyKey: DraggedHierarchyKeys)
15   Вызывает NameStrings.Add(HierarchyKey.GetName())
17 Объявляет — FString SectionTitle = FString::Join(NameStrings, TEXT(","));
18 Если (SectionTitle.Len() > 64)
20   Записывает в SectionTitle значение SectionTitle.Left(61) + TEXT("...")
22 Возвращает SectionTitle
```

<a id="sym-47359"></a>

## UControlRigContextMenuContext::Init

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigContextMenuContext.cpp, строка 25 · function

```
void UControlRigContextMenuContext::Init(TWeakPtr<IControlRigBaseEditor> InControlRigEditor,const FControlRigMenuSpecificContext & InMenuSpecificContext)
```

AST · строки 25–29

```
27 Записывает в WeakControlRigEditor значение InControlRigEditor
28 Записывает в MenuSpecificContext значение InMenuSpecificContext
```

<a id="sym-47360"></a>

## UControlRigContextMenuContext::GetControlRigAssetInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigContextMenuContext.cpp, строка 31 · function

```
FControlRigAssetInterfacePtr UControlRigContextMenuContext::GetControlRigAssetInterface() const
```

AST · строки 31–39

```
33 Если (const TSharedPtr<IControlRigBaseEditor> Editor = WeakControlRigEditor.Pin())
35   Возвращает Editor->GetControlRigAssetInterface()
38 Возвращает nullptr
```

<a id="sym-47361"></a>

## UControlRigContextMenuContext::GetControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigContextMenuContext.cpp, строка 41 · function

```
UControlRig * UControlRigContextMenuContext::GetControlRig() const
```

AST · строки 41–51

```
43 Если (FControlRigAssetInterfacePtr RigBlueprint = GetControlRigAssetInterface())
45   Если (UControlRig* ControlRig = Cast<UControlRig>(RigBlueprint->GetObjectBeingDebugged()))
47     Возвращает ControlRig
50 Возвращает nullptr
```

<a id="sym-47362"></a>

## UControlRigContextMenuContext::IsAltDown

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigContextMenuContext.cpp, строка 53 · function

```
bool UControlRigContextMenuContext::IsAltDown() const
```

AST · строки 53–56

```
55 Возвращает FSlateApplication::Get().GetModifierKeys().IsAltDown()
```

<a id="sym-47363"></a>

## UControlRigContextMenuContext::GetRigHierarchyDragAndDropContext

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigContextMenuContext.cpp, строка 58 · function

```
FControlRigRigHierarchyDragAndDropContext UControlRigContextMenuContext::GetRigHierarchyDragAndDropContext()
```

AST · строки 58–61

```
60 Возвращает MenuSpecificContext.RigHierarchyDragAndDropContext
```

<a id="sym-47364"></a>

## UControlRigContextMenuContext::GetGraphNodeContextMenuContext

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigContextMenuContext.cpp, строка 63 · function

```
FControlRigGraphNodeContextMenuContext UControlRigContextMenuContext::GetGraphNodeContextMenuContext()
```

AST · строки 63–66

```
65 Возвращает MenuSpecificContext.GraphNodeContextMenuContext
```

<a id="sym-47365"></a>

## UControlRigContextMenuContext::GetRigHierarchyToGraphDragAndDropContext

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigContextMenuContext.cpp, строка 68 · function

```
FControlRigRigHierarchyToGraphDragAndDropContext UControlRigContextMenuContext::GetRigHierarchyToGraphDragAndDropContext()
```

AST · строки 68–71

```
70 Возвращает MenuSpecificContext.RigHierarchyToGraphDragAndDropContext
```

<a id="sym-47366"></a>

## UControlRigContextMenuContext::GetRigHierarchyPanel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigContextMenuContext.cpp, строка 73 · function

```
SRigHierarchy * UControlRigContextMenuContext::GetRigHierarchyPanel() const
```

AST · строки 73–80

```
75 Если (const TSharedPtr<SRigHierarchy> RigHierarchyPanel = MenuSpecificContext.RigHierarchyPanel.Pin())
77   Возвращает RigHierarchyPanel.Get()
79 Возвращает nullptr
```

<a id="sym-47367"></a>

## UControlRigContextMenuContext::GetModularRigModelPanel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigContextMenuContext.cpp, строка 82 · function

```
SModularRigHierarchy * UControlRigContextMenuContext::GetModularRigModelPanel() const
```

AST · строки 82–89

```
84 Если (const TSharedPtr<SModularRigHierarchy> ModularRigModelPanel = MenuSpecificContext.ModularRigModelPanel.Pin())
86   Возвращает ModularRigModelPanel.Get()
88 Возвращает nullptr
```

<a id="sym-47368"></a>

## UControlRigContextMenuContext::GetControlRigEditor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigContextMenuContext.cpp, строка 91 · function

```
IControlRigBaseEditor * UControlRigContextMenuContext::GetControlRigEditor() const
```

AST · строки 91–98

```
93 Если (const TSharedPtr<IControlRigBaseEditor> Editor = WeakControlRigEditor.Pin())
95   Возвращает Editor.Get()
97 Возвращает nullptr
```

<a id="sym-47369"></a>

## FControlRigRigHierarchyDragAndDropContext::FControlRigRigHierarchyDragAndDropContext

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigContextMenuContext.h, строка 27 · prototype

```
FControlRigRigHierarchyDragAndDropContext::FControlRigRigHierarchyDragAndDropContext()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-47370"></a>

## FControlRigRigHierarchyDragAndDropContext::FControlRigRigHierarchyDragAndDropContext

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigContextMenuContext.h, строка 29 · function

```
FControlRigRigHierarchyDragAndDropContext::FControlRigRigHierarchyDragAndDropContext(const TArray<FRigHierarchyKey> InDraggedHierarchyKeys,FRigHierarchyKey InTargetHierarchyKey)
```

AST · строки 29–33

```
30 Инициализирует — : DraggedHierarchyKeys(InDraggedHierarchyKeys) , TargetHierarchyKey(InTargetHierarchyKey)
32 Пустое тело функции.
```

<a id="sym-47371"></a>

## FControlRigGraphNodeContextMenuContext::FControlRigGraphNodeContextMenuContext

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigContextMenuContext.h, строка 47 · function

```
FControlRigGraphNodeContextMenuContext::FControlRigGraphNodeContextMenuContext()
```

AST · строки 47–52

```
48 Инициализирует — : Graph(nullptr) , Node(nullptr) , Pin(nullptr)
51 Пустое тело функции.
```

<a id="sym-47372"></a>

## FControlRigGraphNodeContextMenuContext::FControlRigGraphNodeContextMenuContext

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigContextMenuContext.h, строка 54 · function

```
FControlRigGraphNodeContextMenuContext::FControlRigGraphNodeContextMenuContext(TObjectPtr<const URigVMGraph> InGraph,TObjectPtr<const URigVMNode> InNode,TObjectPtr<const URigVMPin> InPin)
```

AST · строки 54–59

```
55 Инициализирует — : Graph(InGraph) , Node(InNode) , Pin(InPin)
58 Пустое тело функции.
```

<a id="sym-47373"></a>

## FControlRigRigHierarchyToGraphDragAndDropContext::FControlRigRigHierarchyToGraphDragAndDropContext

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigContextMenuContext.h, строка 79 · prototype

```
FControlRigRigHierarchyToGraphDragAndDropContext::FControlRigRigHierarchyToGraphDragAndDropContext()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-47374"></a>

## FControlRigRigHierarchyToGraphDragAndDropContext::FControlRigRigHierarchyToGraphDragAndDropContext

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigContextMenuContext.h, строка 81 · function

```
FControlRigRigHierarchyToGraphDragAndDropContext::FControlRigRigHierarchyToGraphDragAndDropContext(const TArray<FRigHierarchyKey> & InDraggedHierarchyKeys,UEdGraph * InGraph,const FVector2D & InNodePosition)
```

AST · строки 81–85

```
82 Инициализирует — :DraggedHierarchyKeys(InDraggedHierarchyKeys) ,Graph(InGraph) ,NodePosition(InNodePosition)
85 Пустое тело функции.
```

<a id="sym-47375"></a>

## FControlRigRigHierarchyToGraphDragAndDropContext::GetSectionTitle

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigContextMenuContext.h, строка 94 · prototype

```
FString FControlRigRigHierarchyToGraphDragAndDropContext::GetSectionTitle() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47358)

<a id="sym-47376"></a>

## UControlRigContextMenuContext::Init

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigContextMenuContext.h, строка 121 · prototype

```
void UControlRigContextMenuContext::Init(TWeakPtr<IControlRigBaseEditor> InControlRigEditor,const FControlRigMenuSpecificContext & InMenuSpecificContext=FControlRigMenuSpecificContext ())
```

[Разбор связанной реализации](symbols-0048.md#sym-47359)

Комментарий исходника

```
Initialize the Context
@param InControlRigEditor 	    The Control Rig Editor hosting the menus
@param InMenuSpecificContext 	Additional context for specific menus
```

<a id="sym-47377"></a>

## UControlRigContextMenuContext::GetControlRigBlueprint

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigContextMenuContext.h, строка 125 · function

```
UControlRigBlueprint * UControlRigContextMenuContext::GetControlRigBlueprint() const
```

AST · строки 125–125

```
125 Возвращает Cast<UControlRigBlueprint>(GetControlRigAssetInterface().GetObject())
```

<a id="sym-47378"></a>

## UControlRigContextMenuContext::GetControlRigAssetInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigContextMenuContext.h, строка 128 · prototype

```
TScriptInterface<IControlRigEditorAssetInterface> UControlRigContextMenuContext::GetControlRigAssetInterface() const
```

Реализация для этой записи пока не установлена.

<a id="sym-47379"></a>

## UControlRigContextMenuContext::GetControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigContextMenuContext.h, строка 132 · prototype

```
UControlRig * UControlRigContextMenuContext::GetControlRig() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47361)

Комментарий исходника

```
Get the active control rig instance in the viewport
```

<a id="sym-47380"></a>

## UControlRigContextMenuContext::IsAltDown

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigContextMenuContext.h, строка 136 · prototype

```
bool UControlRigContextMenuContext::IsAltDown() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47362)

Комментарий исходника

```
Returns true if either alt key is down
```

<a id="sym-47381"></a>

## UControlRigContextMenuContext::GetRigHierarchyDragAndDropContext

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigContextMenuContext.h, строка 140 · prototype

```
FControlRigRigHierarchyDragAndDropContext UControlRigContextMenuContext::GetRigHierarchyDragAndDropContext()
```

[Разбор связанной реализации](symbols-0048.md#sym-47363)

Комментарий исходника

```
Returns context for a drag & drop action that contains source and target element keys
```

<a id="sym-47382"></a>

## UControlRigContextMenuContext::GetGraphNodeContextMenuContext

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigContextMenuContext.h, строка 144 · prototype

```
FControlRigGraphNodeContextMenuContext UControlRigContextMenuContext::GetGraphNodeContextMenuContext()
```

[Разбор связанной реализации](symbols-0048.md#sym-47364)

Комментарий исходника

```
Returns context for graph node context menu
```

<a id="sym-47383"></a>

## UControlRigContextMenuContext::GetRigHierarchyToGraphDragAndDropContext

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigContextMenuContext.h, строка 148 · prototype

```
FControlRigRigHierarchyToGraphDragAndDropContext UControlRigContextMenuContext::GetRigHierarchyToGraphDragAndDropContext()
```

[Разбор связанной реализации](symbols-0048.md#sym-47365)

Комментарий исходника

```
Returns context for the menu that shows up when drag and drop from Rig Hierarchy to the Rig Graph
```

<a id="sym-47384"></a>

## UControlRigContextMenuContext::GetRigHierarchyPanel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigContextMenuContext.h, строка 150 · prototype

```
SRigHierarchy * UControlRigContextMenuContext::GetRigHierarchyPanel() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47366)

<a id="sym-47385"></a>

## UControlRigContextMenuContext::GetModularRigModelPanel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigContextMenuContext.h, строка 152 · prototype

```
SModularRigHierarchy * UControlRigContextMenuContext::GetModularRigModelPanel() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47367)

<a id="sym-47386"></a>

## UControlRigContextMenuContext::GetControlRigEditor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigContextMenuContext.h, строка 154 · prototype

```
IControlRigBaseEditor * UControlRigContextMenuContext::GetControlRigEditor() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47368)

<a id="sym-47387"></a>

## FControlRigBaseEditor::FControlRigBaseEditor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 150 · function

```
FControlRigBaseEditor::FControlRigBaseEditor()
```

AST · строки 150–161

```
151 Инициализирует — : PreviewInstance(nullptr) , ActiveController(nullptr) , bExecutionControlRig(true) , RigHierarchyTabCount(0) , ModularRigHierarchyTabCount(0) , bIsConstructionEventRunning(false) , LastHierarchyHash(INDEX_NONE) , bRefreshDirectionManipulationTargetsRequired(false)
160 Записывает в SchematicModel значение MakeShared<FControlRigSchematicModel>()
```

<a id="sym-47388"></a>

## FControlRigBaseEditor::GetFromAssetEditorInstance

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 163 · function

```
FControlRigBaseEditor * FControlRigBaseEditor::GetFromAssetEditorInstance(IAssetEditorInstance * Instance)
```

AST · строки 163–185

```
165 Объявляет — FControlRigBaseEditor* Editor = nullptr;
166 Объявляет — FWorkflowCentricApplication* App = static_cast<FWorkflowCentricApplication*>(Instance);
168 Объявляет — TSharedRef<FAssetEditorToolkit> SharedApp = App->AsShared();
169 Ветка препроцессора — #if WITH_RIGVMLEGACYEDITOR
170   Если (SharedApp->IsBlueprintEditor())
172     Объявляет — TSharedPtr<FControlRigLegacyEditor> LegacyEditor = StaticCastSharedPtr<FControlRigLegacyEditor>(App->AsShared().ToSharedPtr());
173     Записывает в Editor значение LegacyEditor.Get()
175   Иначе
177     Объявляет — TSharedPtr<FControlRigEditor> NewEditor = StaticCastSharedPtr<FControlRigEditor>(App->AsShared().ToSharedPtr());
178     Записывает в Editor значение NewEditor.Get()
180   Ветка препроцессора — #else
181     Объявляет — TSharedPtr<FControlRigEditor> NewEditor = StaticCastSharedPtr<FControlRigEditor>(App->AsShared().ToSharedPtr());
182     Записывает в Editor значение NewEditor.Get()
184 Возвращает Editor
```

<a id="sym-47389"></a>

## FControlRigBaseEditor::GetOuterForHostImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 187 · function

```
UObject * FControlRigBaseEditor::GetOuterForHostImpl() const
```

AST · строки 187–195

```
189 Объявляет — UControlRigSkeletalMeshComponent* EditorSkelComp = Cast<UControlRigSkeletalMeshComponent>(GetPersonaToolkit()->GetPreviewScene()->GetPreviewMeshComponent());
190 Если (EditorSkelComp)
192   Возвращает EditorSkelComp
194 Возвращает GetOuterForHostSuper()
```

<a id="sym-47390"></a>

## FControlRigBaseEditor::GetDetailWrapperClassImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 197 · function

```
UClass * FControlRigBaseEditor::GetDetailWrapperClassImpl() const
```

Возвращает результат UControlRigWrapperObject::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–200

```
199 Возвращает UControlRigWrapperObject::StaticClass()
```

<a id="sym-47391"></a>

## FControlRigBaseEditor::OnViewportDropImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 204 · function

```
FReply FControlRigBaseEditor::OnViewportDropImpl(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 204–261

```
206 Объявляет — const FReply SuperReply = OnViewportDropSuper(MyGeometry, DragDropEvent);
207 Если (SuperReply.IsEventHandled())
209   Возвращает SuperReply
212 Если (IsModularRig())
214   Объявляет — const TSharedPtr<FAssetDragDropOp> AssetDragDropOperation = DragDropEvent.GetOperationAs<FAssetDragDropOp>();
215   Если (AssetDragDropOperation)
217     Перебор — for (const FAssetData& AssetData : AssetDragDropOperation->GetAssets())
219       Объявляет — FControlRigAssetStrongReference AssetObject;
220       Если (const FControlRigAssetInterfacePtr AssetBlueprint = AssetData.GetAsset())
222         Если (AssetBlueprint->IsControlRigModule())
224           Записывает в AssetObject значение AssetBlueprint->GetControlRigAssetReference()
227       Иначе
227         Если (UControlRigBlueprintGeneratedClass* GeneratedClass = Cast<UControlRigBlueprintGeneratedClass>(AssetData.GetAsset()))
229           Если (GeneratedClass->IsControlRigModule())
231             Вызывает AssetObject.Set(TSubclassOf<UControlRig>(GeneratedClass))
234         Иначе
234           Если (UControlRigRuntimeAsset* RuntimeAsset = Cast<UControlRigRuntimeAsset>(AssetData.GetAsset()))
236             Если (RuntimeAsset->IsRigModule())
238               Вызывает AssetObject.Set(RuntimeAsset)
241       Объявляет — FControlRigAssetStrongReference ControlRigClass(AssetObject);
242       Если (ControlRigClass.IsValid())
244         Вызывает FSlateApplication::Get().DismissAllMenus()
246         Объявляет — UModularRigController* Controller = GetControlRigAssetInterface()->GetModularRigController();
247         Объявляет — FString ClassName = ControlRigClass.Get()->GetName();
248         Вызывает ClassName.RemoveFromEnd(TEXT("_C"))
249         Объявляет — const FRigName DesiredModuleName = Controller->GetSafeNewName(FRigName(ClassName));
250         Объявляет — const FName ModuleName = Controller->AddModuleFromAssetReference(DesiredModuleName, ControlRigClass, NAME_None);
251         Если (!ModuleName.IsNone())
253           Возвращает FReply::Handled()
260 Возвращает FReply::Unhandled()
```

<a id="sym-47392"></a>

## FControlRigBaseEditor::CreateEmptyGraphContentImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 263 · function

```
void FControlRigBaseEditor::CreateEmptyGraphContentImpl(URigVMController * InController)
```

AST · строки 263–293

```
266 Если (FControlRigAssetInterfacePtr ControlRigEditorAsset = GetControlRigAssetInterface())
268   Если (FRigVMEditorAssetInterfacePtr EditorAsset = ControlRigEditorAsset->GetRigVMAssetInterface())
270     Если (URigVMGraph* Graph = InController->GetGraph())
272       Объявляет — UEdGraph* EdGraph = EditorAsset->GetEdGraph(Graph);
273       Если (!EdGraph)
275         Вызывает EditorAsset->CreateEdGraph(Graph)
282 Если (!InController->GetAllEventNames().Contains(FRigUnit_BeginExecution::EventName))
284   Объявляет — URigVMNode* Node = InController->AddUnitNode(FRigUnit_BeginExecution::StaticStruct(), FRigUnit::GetMethodName(), FVector2D::ZeroVector, FString(), false);
285   Если (Node)
287     Объявляет — TArray<FName> NodeNames;
288     Вызывает NodeNames.Add(Node->GetFName())
289     Вызывает InController->SetNodeSelection(NodeNames, false)
```

<a id="sym-47393"></a>

## FControlRigBaseEditor::GetControlRigBlueprint

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 295 · function

```
UControlRigBlueprint * FControlRigBaseEditor::GetControlRigBlueprint() const
```

AST · строки 295–298

```
297 Возвращает Cast<UControlRigBlueprint>(GetRigVMAssetInterface().GetObject())
```

<a id="sym-47394"></a>

## FControlRigBaseEditor::GetControlRigAssetInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 300 · function

```
FControlRigAssetInterfacePtr FControlRigBaseEditor::GetControlRigAssetInterface() const
```

AST · строки 300–303

```
302 Возвращает GetRigVMAssetInterface().GetObject()
```

<a id="sym-47395"></a>

## FControlRigBaseEditor::GetControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 305 · function

```
UControlRig * FControlRigBaseEditor::GetControlRig() const
```

AST · строки 305–308

```
307 Возвращает Cast<UControlRig>(GetRigVMHost())
```

<a id="sym-47396"></a>

## FControlRigBaseEditor::GetHierarchyBeingDebugged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 310 · function

```
URigHierarchy * FControlRigBaseEditor::GetHierarchyBeingDebugged() const
```

AST · строки 310–321

```
312 Если (FControlRigAssetInterfacePtr RigBlueprint = GetControlRigAssetInterface())
314   Если (UControlRig* RigBeingDebugged = Cast<UControlRig>(RigBlueprint->GetObjectBeingDebugged()))
316     Возвращает RigBeingDebugged->GetHierarchy()
318   Возвращает RigBlueprint->GetHierarchy()
320 Возвращает nullptr
```

<a id="sym-47397"></a>

## FControlRigBaseEditor::InitRigVMEditorImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 323 · function

```
void FControlRigBaseEditor::InitRigVMEditorImpl(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,FRigVMEditorAssetInterfacePtr InRigVMBlueprint)
```

AST с фрагментами · строки 323–394

```
325 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
327 Вызывает InitRigVMEditorSuper(Mode, InitToolkitHost, InRigVMBlueprint)
329 Объявляет — FControlRigAssetInterfacePtr ControlRigBlueprint(InRigVMBlueprint->GetObject());
331 Вызывает CreatePersonaToolKitIfRequired()
332 Вызывает IControlRigEditorAssetInterface::sCurrentlyOpenedRigBlueprints.AddUnique(ControlRigBlueprint)
339 Записывает в bPendingInitialViewportFocus значение (ControlRigBlueprint->GetPreviewMesh() == nullptr)
340 Записывает в PendingInitialViewportFocusTickCount значение 0
342 Если (FControlRigEditMode* EditMode = GetEditMode())
344   Записывает в EditMode->OnGetRigElementTransform() значение FOnGetRigElementTransform::CreateSP(SharedRef(), &FControlRigBaseEditor::GetRigElementTransform)
345   Записывает в EditMode->OnSetRigElementTransform() значение FOnSetRigElementTransform::CreateSP(SharedRef(), &FControlRigBaseEditor::SetRigElementTransform)
346   Записывает в EditMode->OnGetContextMenu() значение FOnGetContextMenu::CreateSP(SharedRef(), &FControlRigBaseEditor::HandleOnGetViewportContextMenuDelegate)
347   Записывает в EditMode->OnContextMenuCommands() значение FNewMenuCommandsDelegate::CreateSP(SharedRef(), &FControlRigBaseEditor::HandleOnViewportContextMenuCommandsDelegate)
348   Вызывает EditMode->OnAnimSystemInitialized().Add(FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FControlRigBaseEditor::OnAnimInitialized))
350   Вызывает PersonaToolkit->GetPreviewScene()->SetRemoveAttachedComponentFilter(FOnRemoveAttachedComponentFilter::CreateSP(EditMode, &FControlRigEditMode::CanRemoveFromPreviewScene))
366 Вызывает ControlRigBlueprint->OnHierarchyModified().AddSP(SharedRef(), &FControlRigBaseEditor::OnHierarchyModified)
368 Если (FControlRigEditMode* EditMode = GetEditMode())
370   Вызывает ControlRigBlueprint->OnHierarchyModified().AddSP(EditMode, &FControlRigEditMode::OnHierarchyModified_AnyThread)
373 Если (ControlRigBlueprint->IsModularRig())
375   Вызывает SchematicModel->SetEditor(SharedRef())
376   Вызывает ControlRigBlueprint->GetRigVMAssetInterface()->OnSetObjectBeingDebugged().AddSP(SchematicModel.Get(), &FControlRigSchematicModel::OnSetObjectBeingDebugged)
377   Вызывает ControlRigBlueprint->GetModularRigController()->OnModified().AddSP(SchematicModel.Get(), &FControlRigSchematicModel::HandleModularRigModified)
380 Вызывает ControlRigBlueprint->OnRigTypeChanged().AddSP(SharedRef(), &FControlRigBaseEditor::HandleRigTypeChanged)
381 Если (ControlRigBlueprint->IsModularRig())
383   Вызывает ControlRigBlueprint->GetModularRigController()->OnModified().AddSP(SharedRef(), &FControlRigBaseEditor::HandleModularRigModified)
384   Вызывает ControlRigBlueprint->OnModularRigCompiled().AddSP(SharedRef(), &FControlRigBaseEditor::HandlePostCompileModularRigs)
388 Вызывает CreateRigHierarchyToGraphDragAndDropMenu()
390 Если (SchematicViewport.IsValid())
392   Вызывает SchematicModel->UpdateControlRigContent()
```

<a id="sym-47398"></a>

## FControlRigBaseEditor::CreatePersonaToolKitIfRequired

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 396 · function

```
void FControlRigBaseEditor::CreatePersonaToolKitIfRequired()
```

AST · строки 396–424

```
398 Если (PersonaToolkit.IsValid())
400   Завершает вызов без значения
403 Объявляет — FControlRigAssetInterfacePtr ControlRigBlueprint = GetControlRigAssetInterface();
405 Объявляет — FPersonaModule& PersonaModule = FModuleManager::GetModuleChecked<FPersonaModule>("Persona");
407 Объявляет — FPersonaToolkitArgs PersonaToolkitArgs;
408 Записывает в PersonaToolkitArgs.OnPreviewSceneCreated значение FOnPreviewSceneCreated::FDelegate::CreateSP(SharedRef(), &FControlRigBaseEditor::HandlePreviewSceneCreated)
409 Записывает в PersonaToolkitArgs.bPreviewMeshCanUseDifferentSkeleton значение true
410 Объявляет — USkeleton* Skeleton = nullptr;
411 Если (USkeletalMesh* PreviewMesh = ControlRigBlueprint->GetPreviewMesh())
413   Записывает в Skeleton значение PreviewMesh->GetSkeleton()
415 Записывает в PersonaToolkit значение PersonaModule.CreatePersonaToolkit(ControlRigBlueprint.GetObject(), PersonaToolkitArgs, Skeleton)
419 Вызывает PersonaToolkit->GetPreviewScene()->RegisterOnPreviewMeshChanged(FOnPreviewMeshChanged::CreateSP(SharedRef(), &FControlRigBaseEditor::HandlePreviewMeshChanged))
422 Объявляет — TGuardValue<bool> AutoResolveGuard(ControlRigBlueprint->GetModularRigSettings().bAutoResolve, false);
423 Вызывает PersonaToolkit->SetPreviewMesh(ControlRigBlueprint->GetPreviewMesh(), false)
```

<a id="sym-47399"></a>

## FControlRigBaseEditor::GetEditorAppNameImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 426 · function

```
const FName FControlRigBaseEditor::GetEditorAppNameImpl() const
```

AST · строки 426–430

```
428 Объявляет — static const FName ControlRigEditorAppName(TEXT("ControlRigEditorApp"));
429 Возвращает ControlRigEditorAppName
```

<a id="sym-47400"></a>

## FControlRigBaseEditor::GetEditorModeNameImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 432 · function

```
const FName FControlRigBaseEditor::GetEditorModeNameImpl() const
```

AST · строки 432–439

```
434 Если (IsModularRig())
436   Возвращает FModularRigEditorEditMode::ModeName
438 Возвращает FControlRigEditorEditMode::ModeName
```

<a id="sym-47401"></a>

## FControlRigBaseEditor::GetDefaultTabIconImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 441 · function

```
const FSlateBrush * FControlRigBaseEditor::GetDefaultTabIconImpl() const
```

AST · строки 441–445

```
443 Объявляет — static const FSlateIcon TabIcon = FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(), "ControlRig.Editor.TabIcon");
444 Возвращает TabIcon.GetIcon()
```

<a id="sym-47402"></a>

## FControlRigBaseEditor::GetReplayAssetName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 447 · function

```
FText FControlRigBaseEditor::GetReplayAssetName() const
```

AST · строки 447–456

```
449 Если (ReplayStrongPtr.IsValid())
451   Возвращает FText::FromString(ReplayStrongPtr->GetName())
454 Объявляет — static const FText NoReplayAsset = LOCTEXT("NoReplayAsset", "No Replay Asset");
455 Возвращает NoReplayAsset
```

<a id="sym-47403"></a>

## FControlRigBaseEditor::GetReplayAssetTooltip

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 458 · function

```
FText FControlRigBaseEditor::GetReplayAssetTooltip() const
```

AST · строки 458–466

```
460 Если (ReplayStrongPtr.IsValid())
462   Возвращает FText::FromString(ReplayStrongPtr->GetPathName())
464 Объявляет — static const FText NoReplayTooltip = LOCTEXT("NoReplayAssetTooltip", "Click the record button to the left to record a new replay");
465 Возвращает NoReplayTooltip
```

<a id="sym-47404"></a>

## FControlRigBaseEditor::SetReplayAssetPath

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 468 · function

```
bool FControlRigBaseEditor::SetReplayAssetPath(const FString & InAssetPath)
```

AST · строки 468–492

```
470 Если (ReplayStrongPtr.IsValid())
472   Если (ReplayStrongPtr->GetPathName().Equals(InAssetPath, ESearchCase::CaseSensitive))
474     Возвращает false
478 Если (ReplayStrongPtr.IsValid())
480   Вызывает ReplayStrongPtr->StopReplay()
481   Вызывает ReplayStrongPtr.Reset()
484 Если (!InAssetPath.IsEmpty())
486   Если (UControlRigReplay* Replay = LoadObject<UControlRigReplay>(GetControlRigAssetInterface().GetObject(), *InAssetPath))
488     Записывает в ReplayStrongPtr значение TStrongObjectPtr<UControlRigReplay>(Replay)
491 Возвращает true
```

<a id="sym-47405"></a>

## FControlRigBaseEditor::GenerateReplayAssetModeMenuContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 494 · function

```
TSharedRef<SWidget> FControlRigBaseEditor::GenerateReplayAssetModeMenuContent()
```

AST · строки 494–547

```
496 Объявляет — FMenuBuilder MenuBuilder(true, GetToolkitCommands());
498 Вызывает MenuBuilder.BeginSection(TEXT("Default"))
499 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ClearReplay", "Clear"), LOCTEXT("ClearReplay_ToolTip", "Clears the test asset"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { SetReplayAssetPath(FString()); } ) ))
510 Вызывает MenuBuilder.EndSection()
512 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
513 Объявляет — TArray<FAssetData> ReplayAssets;
514 Объявляет — FARFilter AssetFilter;
515 Вызывает AssetFilter.ClassPaths.Add(UControlRigReplay::StaticClass()->GetClassPathName())
516 Вызывает AssetRegistryModule.Get().GetAssets(AssetFilter, ReplayAssets)
518 Объявляет — const FString CurrentObjectPath = GetControlRigAssetInterface().GetObject()->GetPathName();
519 Вызывает ReplayAssets.RemoveAll([CurrentObjectPath](const FAssetData& InAssetData) { const FString ControlRigObjectPath = InAssetData.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UControlRigReplay, ControlRigObjectPath)); return ControlRigObjectPath != CurrentObjectPath; })
525 Если (!ReplayAssets.IsEmpty())
527   Вызывает MenuBuilder.BeginSection(TEXT("Assets"))
528   Перебор — for(const FAssetData& ReplayAsset : ReplayAssets)
530     Объявляет — const FString ReplayObjectPath = ReplayAsset.GetObjectPathString();
531     Объявляет — FString Right;
532     Если (ReplayObjectPath.Split(TEXT("."), nullptr, &Right))
534       Вызывает MenuBuilder.AddMenuEntry(FText::FromString(Right), FText::FromString(ReplayObjectPath), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, ReplayObjectPath]() { SetReplayAssetPath(ReplayObjectPath); } ) ))
544   Вызывает MenuBuilder.EndSection()
546 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-47406"></a>

## FControlRigBaseEditor::GenerateReplayAssetModeMenuContent::__anon01d72d0b0102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 505 · function

```
FControlRigBaseEditor::GenerateReplayAssetModeMenuContent::__anon01d72d0b0102()
```

Лямбда AST · строки 505–507

```
504 Захват лямбды — [this]
506 Вызывает SetReplayAssetPath(FString())
```

<a id="sym-47407"></a>

## FControlRigBaseEditor::GenerateReplayAssetModeMenuContent::__anon01d72d0b0202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 520 · function

```
FControlRigBaseEditor::GenerateReplayAssetModeMenuContent::__anon01d72d0b0202(const FAssetData& InAssetData)
```

Лямбда AST · строки 520–523

```
519 Захват лямбды — [CurrentObjectPath]
521 Объявляет — const FString ControlRigObjectPath = InAssetData.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UControlRigReplay, ControlRigObjectPath));
522 Возвращает ControlRigObjectPath != CurrentObjectPath
```

<a id="sym-47408"></a>

## FControlRigBaseEditor::GenerateReplayAssetModeMenuContent::__anon01d72d0b0302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 537 · function

```
FControlRigBaseEditor::GenerateReplayAssetModeMenuContent::__anon01d72d0b0302()
```

Лямбда AST · строки 537–539

```
536 Захват лямбды — [this, ReplayObjectPath]
538 Вызывает SetReplayAssetPath(ReplayObjectPath)
```

<a id="sym-47409"></a>

## FControlRigBaseEditor::GenerateReplayAssetRecordMenuContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 549 · function

```
TSharedRef<SWidget> FControlRigBaseEditor::GenerateReplayAssetRecordMenuContent()
```

AST · строки 549–601

```
551 Объявляет — FMenuBuilder MenuBuilder(true, GetToolkitCommands());
553 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ReplayReplayRecordSingleFrame", "Single Frame"), LOCTEXT("ReplayReplayRecordSingleFrame_ToolTip", "Records a single frame into the replay asset"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { RecordReplay(0); } ) ))
564 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ReplayReplayRecordOneSecond", "1 Second"), LOCTEXT("ReplayRecordOneSecond_ToolTip", "Records 1 second of animation into the replay asset"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { RecordReplay(1); } ) ))
576 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ReplayRecordFiveSeconds", "5 Seconds"), LOCTEXT("ReplayRecordFiveSeconds_ToolTip", "Records 5 seconds of animation into the replay asset"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { RecordReplay(5); } ) ))
588 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ReplayRecordTenSeconds", "10 Seconds"), LOCTEXT("ReplayRecordTenSeconds_ToolTip", "Records 10 seconds of animation into the replay asset"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { RecordReplay(10); } ) ))
600 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-47410"></a>

## FControlRigBaseEditor::GenerateReplayAssetRecordMenuContent::__anon01d72d0b0402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 559 · function

```
FControlRigBaseEditor::GenerateReplayAssetRecordMenuContent::__anon01d72d0b0402()
```

Лямбда AST · строки 559–561

```
558 Захват лямбды — [this]
560 Вызывает RecordReplay(0)
```

<a id="sym-47411"></a>

## FControlRigBaseEditor::GenerateReplayAssetRecordMenuContent::__anon01d72d0b0502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 570 · function

```
FControlRigBaseEditor::GenerateReplayAssetRecordMenuContent::__anon01d72d0b0502()
```

Лямбда AST · строки 570–572

```
569 Захват лямбды — [this]
571 Вызывает RecordReplay(1)
```

<a id="sym-47412"></a>

## FControlRigBaseEditor::GenerateReplayAssetRecordMenuContent::__anon01d72d0b0602

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 582 · function

```
FControlRigBaseEditor::GenerateReplayAssetRecordMenuContent::__anon01d72d0b0602()
```

Лямбда AST · строки 582–584

```
581 Захват лямбды — [this]
583 Вызывает RecordReplay(5)
```

<a id="sym-47413"></a>

## FControlRigBaseEditor::GenerateReplayAssetRecordMenuContent::__anon01d72d0b0702

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 594 · function

```
FControlRigBaseEditor::GenerateReplayAssetRecordMenuContent::__anon01d72d0b0702()
```

Лямбда AST · строки 594–596

```
593 Захват лямбды — [this]
595 Вызывает RecordReplay(10)
```

<a id="sym-47414"></a>

## FControlRigBaseEditor::GenerateReplayAssetPlaybackMenuContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 603 · function

```
TSharedRef<SWidget> FControlRigBaseEditor::GenerateReplayAssetPlaybackMenuContent()
```

AST · строки 603–653

```
605 Объявляет — FMenuBuilder MenuBuilder(true, GetToolkitCommands());
607 Вызывает MenuBuilder.AddMenuEntry( UControlRigReplay::LiveStatus, UControlRigReplay::LiveStatusTooltip, FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(),"ClassIcon.ControlRigBlueprint"), FUIAction( FExecuteAction::CreateLambda([this]() { if(ReplayStrongPtr.IsValid()) { ReplayStrongPtr->StopReplay(); } } ) ))
622 Вызывает MenuBuilder.AddMenuEntry( UControlRigReplay::ReplayInputsStatus, UControlRigReplay::ReplayInputsStatusTooltip, FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(),"ClassIcon.ControlRigSequence"), FUIAction( FExecuteAction::CreateLambda([this]() { if(ReplayStrongPtr.IsValid()) { ReplayStrongPtr->StartReplay(GetControlRig(), EControlRigReplayPlaybackMode::ReplayInputs); } } ) ))
637 Вызывает MenuBuilder.AddMenuEntry( UControlRigReplay::GroundTruthStatus, UControlRigReplay::GroundTruthStatusTooltip, FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(),"ClassIcon.ControlRigSequence"), FUIAction( FExecuteAction::CreateLambda([this]() { if(ReplayStrongPtr.IsValid()) { ReplayStrongPtr->StartReplay(GetControlRig(), EControlRigReplayPlaybackMode::GroundTruth); } } ) ))
652 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-47415"></a>

## FControlRigBaseEditor::GenerateReplayAssetPlaybackMenuContent::__anon01d72d0b0802

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 613 · function

```
FControlRigBaseEditor::GenerateReplayAssetPlaybackMenuContent::__anon01d72d0b0802()
```

Лямбда AST · строки 613–618

```
612 Захват лямбды — [this]
614 Если (ReplayStrongPtr.IsValid())
616   Вызывает ReplayStrongPtr->StopReplay()
```

<a id="sym-47416"></a>

## FControlRigBaseEditor::GenerateReplayAssetPlaybackMenuContent::__anon01d72d0b0902

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 628 · function

```
FControlRigBaseEditor::GenerateReplayAssetPlaybackMenuContent::__anon01d72d0b0902()
```

Лямбда AST · строки 628–633

```
627 Захват лямбды — [this]
629 Если (ReplayStrongPtr.IsValid())
631   Вызывает ReplayStrongPtr->StartReplay(GetControlRig(), EControlRigReplayPlaybackMode::ReplayInputs)
```

<a id="sym-47417"></a>

## FControlRigBaseEditor::GenerateReplayAssetPlaybackMenuContent::__anon01d72d0b0a02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 643 · function

```
FControlRigBaseEditor::GenerateReplayAssetPlaybackMenuContent::__anon01d72d0b0a02()
```

Лямбда AST · строки 643–648

```
642 Захват лямбды — [this]
644 Если (ReplayStrongPtr.IsValid())
646   Вызывает ReplayStrongPtr->StartReplay(GetControlRig(), EControlRigReplayPlaybackMode::GroundTruth)
```

<a id="sym-47418"></a>

## FControlRigBaseEditor::RecordReplay

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 655 · function

```
bool FControlRigBaseEditor::RecordReplay(double InRecordingDuration)
```

AST · строки 655–709

```
657 Если (GetControlRig() == nullptr)
659   Возвращает false
663 Объявляет — static const FString Folder = TEXT("/Game/Animation/ControlRig/NoCook/");
664 Объявляет — const FString DesiredPackagePath = FString::Printf(TEXT("%s/%s_Replay"), *Folder, *GetControlRigAssetInterface().GetObject()->GetName());
666 Если (UControlRigReplay* Replay = UControlRigReplay::CreateNewAsset(DesiredPackagePath, GetControlRigAssetInterface().GetObject()->GetPathName(), UControlRigReplay::StaticClass()))
668   Вызывает SetReplayAssetPath(Replay->GetPathName())
669   Если (const USkeletalMesh* PreviewSkeletalMesh = GetControlRigAssetInterface()->GetPreviewMesh())
671     Записывает в Replay->PreviewSkeletalMeshObjectPath значение FSoftObjectPath(PreviewSkeletalMesh)
675 Если (UControlRigReplay* Replay = ReplayStrongPtr.Get())
677   Вызывает Replay->Modify()
678   Записывает в Replay->DesiredRecordingDuration значение InRecordingDuration
680   Если (InRecordingDuration <= SMALL_NUMBER)
682     Вызывает Replay->StartRecording(GetControlRig())
684   Иначе
687     Объявляет — TSharedPtr<int32> TimeLeft = MakeShared<int32>(4);
688     Вызывает GEditor->GetTimerManager()->SetTimer(RecordReplayTimerHandle, FTimerDelegate::CreateLambda([this, Replay, TimeLeft]() { int32& SecondsLeft = *TimeLeft.Get(); SecondsLeft--; if(SecondsLeft == 0) { Replay->StartRecording(GetControlRig()); GEditor->GetTimerManager()->ClearTimer(RecordReplayTimerHandle); } else { #if WITH_RIGVMLEGACYEDITOR static constexpr TCHAR PrintStringFormat[] = TEXT("Recording starts in... %d"); UKismetSystemLibrary::PrintString(GetPreviewScene()->GetWorld(), FString::Printf(PrintStringFormat, SecondsLeft), true, false, FLinearColor::Red, 1.f); #endif } }), 1.f, true, 0.01f)
708 Возвращает true
```

<a id="sym-47419"></a>

## FControlRigBaseEditor::RecordReplay::__anon01d72d0b0b02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 689 · function

```
FControlRigBaseEditor::RecordReplay::__anon01d72d0b0b02()
```

Лямбда AST · строки 689–705

```
688 Захват лямбды — [this, Replay, TimeLeft]
690 Объявляет — int32& SecondsLeft = *TimeLeft.Get();
691 Операция — SecondsLeft--
693 Если (SecondsLeft == 0)
695   Вызывает Replay->StartRecording(GetControlRig())
696   Вызывает GEditor->GetTimerManager()->ClearTimer(RecordReplayTimerHandle)
698 Иначе
700   Ветка препроцессора — #if WITH_RIGVMLEGACYEDITOR
701     Объявляет — static constexpr TCHAR PrintStringFormat[] = TEXT("Recording starts in... %d");
702     Вызывает UKismetSystemLibrary::PrintString(GetPreviewScene()->GetWorld(), FString::Printf(PrintStringFormat, SecondsLeft), true, false, FLinearColor::Red, 1.f)
```

<a id="sym-47420"></a>

## FControlRigBaseEditor::ToggleReplay

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 711 · function

```
void FControlRigBaseEditor::ToggleReplay()
```

AST · строки 711–734

```
713 Если (ReplayStrongPtr.IsValid())
715   Выбор ветви — switch(ReplayStrongPtr->GetPlaybackMode())
717     Ветка EControlRigReplayPlaybackMode::ReplayInputs
719       Вызывает ReplayStrongPtr->StartReplay(GetControlRig(), EControlRigReplayPlaybackMode::GroundTruth)
720       Выходит из ближайшего цикла или switch — break;
722     Ветка EControlRigReplayPlaybackMode::GroundTruth
724       Вызывает ReplayStrongPtr->StopReplay()
725       Выходит из ближайшего цикла или switch — break;
727     Ветка default
729       Вызывает ReplayStrongPtr->StartReplay(GetControlRig(), EControlRigReplayPlaybackMode::ReplayInputs)
730       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-47421"></a>

## FControlRigBaseEditor::GetReplayPlaybackMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 736 · function

```
EControlRigReplayPlaybackMode FControlRigBaseEditor::GetReplayPlaybackMode() const
```

AST · строки 736–743

```
738 Если (ReplayStrongPtr.IsValid())
740   Возвращает ReplayStrongPtr->GetPlaybackMode()
742 Возвращает EControlRigReplayPlaybackMode::Live
```

<a id="sym-47422"></a>

## FControlRigBaseEditor::FillToolbarImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 745 · function

```
void FControlRigBaseEditor::FillToolbarImpl(FToolBarBuilder & ToolbarBuilder,bool bEndSection)
```

AST · строки 745–976

```
747 Вызывает FillToolbarSuper(ToolbarBuilder, false)
750 Если (CVarControlRigHierarchyEnableModules.GetValueOnAnyThread())
752   Объявляет — TWeakInterfacePtr<IControlRigEditorAssetInterface> WeakBlueprint = GetControlRigAssetInterface();
753   Вызывает ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateLambda([WeakBlueprint]() { if(WeakBlueprint.IsValid()) { if(WeakBlueprint->IsControlRigModule()) { WeakBlueprint->TurnIntoStandaloneRig(); } else { if(!WeakBlueprint->CanTurnIntoControlRigModule(false)) { static const FText Message(LOCTEXT("TurnIntoControlRigModuleMessage", "This rig requires some changes to the hierarchy to turn it into a module.\n\nWe'll try to recreate the hierarchy by relying on nodes in the construction event instead.\n\nDo you want to continue?")); EAppReturnType::Type Ret = FMessageDialog::Open(EAppMsgType::YesNo, Message); if(Ret != EAppReturnType::Yes) { return; } } WeakBlueprint->TurnIntoControlRigModule(true); } } }), FCanExecuteAction::CreateLambda([WeakBlueprint] { if(WeakBlueprint.IsValid()) { if(WeakBlueprint->IsControlRigModule()) { return WeakBlueprint->CanTurnIntoStandaloneRig(); } return WeakBlueprint->CanTurnIntoControlRigModule(true); } return false; }) ), NAME_None, TAttribute<FText>::CreateLambda([WeakBlueprint]() { static const FText StandaloneRig = LOCTEXT("SwitchToRigModule", "Switch to Rig Module"); static const FText RigModule = LOCTEXT("SwitchToStandaloneRig", "Switch to Standalone Rig"); if(WeakBlueprint.IsValid()) { if(WeakBlueprint->IsControlRigModule()) { return RigModule; } } return StandaloneRig; }), TAttribute<FText>::CreateLambda([WeakBlueprint]() { static const FText StandaloneRigTooltip = LOCTEXT("StandaloneRigTooltip", "A standalone control rig."); static const FText RigModuleTooltip = LOCTEXT("RigModuleTooltip", "A rig module used to build rigs."); if(WeakBlueprint.IsValid()) { if(!WeakBlueprint->IsControlRigModule()) { FString FailureReason; if(!WeakBlueprint->CanTurnIntoControlRigModule(true, &FailureReason)) { return FText::Format( LOCTEXT("StandaloneRigTooltipFormat", "{0}\n\nThis rig cannot be turned into a module:\n\n{1}"), StandaloneRigTooltip, FText::FromString(FailureReason) ); } return StandaloneRigTooltip; } } return RigModuleTooltip; }), TAttribute<FSlateIcon>::CreateLambda([WeakBlueprint]() { static const FSlateIcon ModuleIcon = FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(), "ControlRig.Tree.Connector"); static const FSlateIcon RigIcon = FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(),"ClassIcon.ControlRigBlueprint"); if(WeakBlueprint.IsValid()) { if(WeakBlueprint->IsControlRigModule()) { return ModuleIcon; } } return RigIcon; }), EUserInterfaceActionType::Button )
844 Если (CVarControlRigShowTestingToolbar.GetValueOnAnyThread())
846   Вызывает ToolbarBuilder.AddSeparator()
848   Объявляет — const FCanExecuteAction OnlyWhenNotRecordingAction = FCanExecuteAction::CreateLambda([this]() { if(ReplayStrongPtr.IsValid()) { return !ReplayStrongPtr->IsReplaying() && !ReplayStrongPtr->IsRecording() && !RecordReplayTimerHandle.IsValid(); } return true; });
857   Объявляет — const FCanExecuteAction OnlyWithValidReplayAction = FCanExecuteAction::CreateLambda([this]() { if(ReplayStrongPtr.IsValid()) { return !ReplayStrongPtr->IsRecording() && !RecordReplayTimerHandle.IsValid(); } return false; });
866   Объявляет — const FUIAction EmptyOnlyWhenNotRecordingAction(FExecuteAction(), OnlyWhenNotRecordingAction);
867   Объявляет — const FUIAction EmptyOnlyWithValidReplayAction(FExecuteAction(), OnlyWithValidReplayAction);
869   Вызывает ToolbarBuilder.AddComboButton( EmptyOnlyWhenNotRecordingAction, FOnGetContent::CreateSP(SharedRef(), &FControlRigBaseEditor::GenerateReplayAssetModeMenuContent), TAttribute<FText>::CreateRaw(this, &FControlRigBaseEditor::GetReplayAssetName), TAttribute<FText>::CreateRaw(this, &FControlRigBaseEditor::GetReplayAssetTooltip), FSlateIcon(FAppStyle::GetAppStyleSetName(), "AutomationTools.TestAutomation"), false)
877   Вызывает ToolbarBuilder.AddToolBarButton(FUIAction( FExecuteAction::CreateLambda([this]() { RecordReplay(0.0); }), OnlyWhenNotRecordingAction ), NAME_None, LOCTEXT("ReplayRecordButton", "Record"), LOCTEXT("ReplayRecordButton_Tooltip", "Records a replay\nA replay asset will be created if necessary."), FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(),"ControlRig.Replay.Record") )
889   Вызывает ToolbarBuilder.AddComboButton( EmptyOnlyWhenNotRecordingAction, FOnGetContent::CreateSP(SharedRef(), &FControlRigBaseEditor::GenerateReplayAssetRecordMenuContent), LOCTEXT("ReplayRecordMenu_Label", "Recording Modes"), LOCTEXT("ReplayRecordMenu_ToolTip", "Pick between different modes for recording"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Recompile"), true)
897   Вызывает ToolbarBuilder.AddToolBarButton(FUIAction( FExecuteAction::CreateLambda([this]() { ToggleReplay(); }), OnlyWithValidReplayAction ), NAME_None, TAttribute<FText>::CreateLambda([this]() { if(ReplayStrongPtr.IsValid()) { switch(ReplayStrongPtr->GetPlaybackMode()) { case EControlRigReplayPlaybackMode::ReplayInputs: { return UControlRigReplay::ReplayInputsStatus; } case EControlRigReplayPlaybackMode::GroundTruth: { return UControlRigReplay::GroundTruthStatus; } default: { break; } } } return UControlRigReplay::LiveStatus; }), TAttribute<FText>::CreateLambda([this]() { if(ReplayStrongPtr.IsValid()) { switch(ReplayStrongPtr->GetPlaybackMode()) { case EControlRigReplayPlaybackMode::ReplayInputs: { return UControlRigReplay::ReplayInputsStatusTooltip; } case EControlRigReplayPlaybackMode::GroundTruth: { return UControlRigReplay::GroundTruthStatusTooltip; } default: { break; } } } return UControlRigReplay::LiveStatusTooltip; }), TAttribute<FSlateIcon>::CreateLambda([this]() { static const FSlateIcon LiveIcon = FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(),"ClassIcon.ControlRigBlueprint"); static const FSlateIcon ReplayIcon = FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(),"ClassIcon.ControlRigSequence"); if(ReplayStrongPtr.IsValid() && ReplayStrongPtr->IsReplaying()) { return ReplayIcon; } return LiveIcon; }), EUserInterfaceActionType::Button )
962   Вызывает ToolbarBuilder.AddComboButton( EmptyOnlyWithValidReplayAction, FOnGetContent::CreateSP(SharedRef(), &FControlRigBaseEditor::GenerateReplayAssetPlaybackMenuContent), LOCTEXT("ReplayPlaybackModeMenu_Label", "Playback Modes"), LOCTEXT("ReplayPlaybackModeMenu_ToolTip", "Pick between different modes for playback"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Recompile"), true)
972 Если (bEndSection)
974   Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-47423"></a>

## FControlRigBaseEditor::FillToolbarImpl::__anon01d72d0b0c02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 756 · function

```
FControlRigBaseEditor::FillToolbarImpl::__anon01d72d0b0c02()
```

Лямбда AST · строки 756–777

```
755 Захват лямбды — [WeakBlueprint]
757 Если (WeakBlueprint.IsValid())
759   Если (WeakBlueprint->IsControlRigModule())
761     Вызывает WeakBlueprint->TurnIntoStandaloneRig()
763   Иначе
765     Если (!WeakBlueprint->CanTurnIntoControlRigModule(false))
767       Объявляет — static const FText Message(LOCTEXT("TurnIntoControlRigModuleMessage", "This rig requires some changes to the hierarchy to turn it into a module.\n\nWe'll try to recreate the hierarchy by relying on nodes in the construction event instead.\n\nDo you want to continue?"));
768       Объявляет — EAppReturnType::Type Ret = FMessageDialog::Open(EAppMsgType::YesNo, Message);
769       Если (Ret != EAppReturnType::Yes)
771         Завершает вызов без значения
774     Вызывает WeakBlueprint->TurnIntoControlRigModule(true)
```

<a id="sym-47424"></a>

## FControlRigBaseEditor::FillToolbarImpl::__anon01d72d0b0d02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 779 · function

```
FControlRigBaseEditor::FillToolbarImpl::__anon01d72d0b0d02
```

Лямбда AST · строки 779–789

```
778 Захват лямбды — [WeakBlueprint]
780 Если (WeakBlueprint.IsValid())
782   Если (WeakBlueprint->IsControlRigModule())
784     Возвращает WeakBlueprint->CanTurnIntoStandaloneRig()
786   Возвращает WeakBlueprint->CanTurnIntoControlRigModule(true)
788 Возвращает false
```

<a id="sym-47425"></a>

## FControlRigBaseEditor::FillToolbarImpl::__anon01d72d0b0e02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 793 · function

```
FControlRigBaseEditor::FillToolbarImpl::__anon01d72d0b0e02()
```

Лямбда AST · строки 793–804

```
792 Захват лямбды — [WeakBlueprint]
794 Объявляет — static const FText StandaloneRig = LOCTEXT("SwitchToRigModule", "Switch to Rig Module");
795 Объявляет — static const FText RigModule = LOCTEXT("SwitchToStandaloneRig", "Switch to Standalone Rig");
796 Если (WeakBlueprint.IsValid())
798   Если (WeakBlueprint->IsControlRigModule())
800     Возвращает RigModule
803 Возвращает StandaloneRig
```

<a id="sym-47426"></a>

## FControlRigBaseEditor::FillToolbarImpl::__anon01d72d0b0f02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 806 · function

```
FControlRigBaseEditor::FillToolbarImpl::__anon01d72d0b0f02()
```

Лямбда AST · строки 806–826

```
805 Захват лямбды — [WeakBlueprint]
807 Объявляет — static const FText StandaloneRigTooltip = LOCTEXT("StandaloneRigTooltip", "A standalone control rig.");
808 Объявляет — static const FText RigModuleTooltip = LOCTEXT("RigModuleTooltip", "A rig module used to build rigs.");
809 Если (WeakBlueprint.IsValid())
811   Если (!WeakBlueprint->IsControlRigModule())
813     Объявляет — FString FailureReason;
814     Если (!WeakBlueprint->CanTurnIntoControlRigModule(true, &FailureReason))
816       Возвращает FText::Format( LOCTEXT("StandaloneRigTooltipFormat", "{0}\n\nThis rig cannot be turned into a module:\n\n{1}"), StandaloneRigTooltip, FText::FromString(FailureReason) )
822     Возвращает StandaloneRigTooltip
825 Возвращает RigModuleTooltip
```

<a id="sym-47427"></a>

## FControlRigBaseEditor::FillToolbarImpl::__anon01d72d0b1002

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 828 · function

```
FControlRigBaseEditor::FillToolbarImpl::__anon01d72d0b1002()
```

Лямбда AST · строки 828–839

```
827 Захват лямбды — [WeakBlueprint]
829 Объявляет — static const FSlateIcon ModuleIcon = FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(), "ControlRig.Tree.Connector");
830 Объявляет — static const FSlateIcon RigIcon = FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(),"ClassIcon.ControlRigBlueprint");
831 Если (WeakBlueprint.IsValid())
833   Если (WeakBlueprint->IsControlRigModule())
835     Возвращает ModuleIcon
838 Возвращает RigIcon
```

<a id="sym-47428"></a>

## FControlRigBaseEditor::FillToolbarImpl::__anon01d72d0b1102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 849 · function

```
FControlRigBaseEditor::FillToolbarImpl::__anon01d72d0b1102()
```

Лямбда AST · строки 849–855

```
848 Захват лямбды — [this]
850 Если (ReplayStrongPtr.IsValid())
852   Возвращает !ReplayStrongPtr->IsReplaying() && !ReplayStrongPtr->IsRecording() && !RecordReplayTimerHandle.IsValid()
854 Возвращает true
```

<a id="sym-47429"></a>

## FControlRigBaseEditor::FillToolbarImpl::__anon01d72d0b1202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 858 · function

```
FControlRigBaseEditor::FillToolbarImpl::__anon01d72d0b1202()
```

Лямбда AST · строки 858–864

```
857 Захват лямбды — [this]
859 Если (ReplayStrongPtr.IsValid())
861   Возвращает !ReplayStrongPtr->IsRecording() && !RecordReplayTimerHandle.IsValid()
863 Возвращает false
```

<a id="sym-47430"></a>

## FControlRigBaseEditor::FillToolbarImpl::__anon01d72d0b1302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 879 · function

```
FControlRigBaseEditor::FillToolbarImpl::__anon01d72d0b1302()
```

Лямбда AST · строки 879–881

```
878 Захват лямбды — [this]
880 Вызывает RecordReplay(0.0)
```

<a id="sym-47431"></a>

## FControlRigBaseEditor::FillToolbarImpl::__anon01d72d0b1402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 899 · function

```
FControlRigBaseEditor::FillToolbarImpl::__anon01d72d0b1402()
```

Лямбда AST · строки 899–901

```
898 Захват лямбды — [this]
900 Вызывает ToggleReplay()
```

<a id="sym-47432"></a>

## FControlRigBaseEditor::FillToolbarImpl::__anon01d72d0b1502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 906 · function

```
FControlRigBaseEditor::FillToolbarImpl::__anon01d72d0b1502()
```

Лямбда AST · строки 906–926

```
905 Захват лямбды — [this]
907 Если (ReplayStrongPtr.IsValid())
909   Выбор ветви — switch(ReplayStrongPtr->GetPlaybackMode())
911     Ветка EControlRigReplayPlaybackMode::ReplayInputs
913       Возвращает UControlRigReplay::ReplayInputsStatus
915     Ветка EControlRigReplayPlaybackMode::GroundTruth
917       Возвращает UControlRigReplay::GroundTruthStatus
919     Ветка default
921       Выходит из ближайшего цикла или switch — break;
925 Возвращает UControlRigReplay::LiveStatus
```

<a id="sym-47433"></a>

## FControlRigBaseEditor::FillToolbarImpl::__anon01d72d0b1602

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 928 · function

```
FControlRigBaseEditor::FillToolbarImpl::__anon01d72d0b1602()
```

Лямбда AST · строки 928–948

```
927 Захват лямбды — [this]
929 Если (ReplayStrongPtr.IsValid())
931   Выбор ветви — switch(ReplayStrongPtr->GetPlaybackMode())
933     Ветка EControlRigReplayPlaybackMode::ReplayInputs
935       Возвращает UControlRigReplay::ReplayInputsStatusTooltip
937     Ветка EControlRigReplayPlaybackMode::GroundTruth
939       Возвращает UControlRigReplay::GroundTruthStatusTooltip
941     Ветка default
943       Выходит из ближайшего цикла или switch — break;
947 Возвращает UControlRigReplay::LiveStatusTooltip
```

<a id="sym-47434"></a>

## FControlRigBaseEditor::FillToolbarImpl::__anon01d72d0b1702

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 950 · function

```
FControlRigBaseEditor::FillToolbarImpl::__anon01d72d0b1702()
```

Лямбда AST · строки 950–958

```
949 Захват лямбды — [this]
951 Объявляет — static const FSlateIcon LiveIcon = FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(),"ClassIcon.ControlRigBlueprint");
952 Объявляет — static const FSlateIcon ReplayIcon = FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(),"ClassIcon.ControlRigSequence");
953 Если (ReplayStrongPtr.IsValid() && ReplayStrongPtr->IsReplaying())
955   Возвращает ReplayIcon
957 Возвращает LiveIcon
```

<a id="sym-47435"></a>

## FControlRigBaseEditor::GetDefaultEventQueueImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 978 · function

```
TArray<FName> FControlRigBaseEditor::GetDefaultEventQueueImpl() const
```

AST · строки 978–981

```
980 Возвращает ForwardsSolveEventQueue
```

<a id="sym-47436"></a>

## FControlRigBaseEditor::SetEventQueueImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 983 · function

```
void FControlRigBaseEditor::SetEventQueueImpl(TArray<FName> InEventQueue,bool bCompile)
```

AST · строки 983–1056

```
985 Если (GetEventQueue() == InEventQueue)
987   Завершает вызов без значения
990 Объявляет — TArray<FRigElementKey> PreviousSelection;
991 Если (FControlRigAssetInterfacePtr RigBlueprint = GetControlRigAssetInterface())
993   Если (bCompile)
995     Если (RigBlueprint->GetRigVMAssetInterface()->GetAutoVMRecompile())
997       Вызывает RigBlueprint->GetRigVMAssetInterface()->RequestAutoVMRecompilation()
999     Вызывает RigBlueprint->GetValidator()->SetControlRig(GetControlRig())
1004   Записывает в PreviousSelection значение GetHierarchyBeingDebugged()->GetSelectedKeys()
1005   Вызывает RigBlueprint->GetHierarchyController()->ClearSelection()
1008   Если (GetControlRig())
1010     Вызывает RigBlueprint->ClearTransientControls()
1014 Вызывает SetEventQueueSuper(InEventQueue, bCompile)
1016 Если (UControlRig* ControlRig = GetControlRig())
1018   Если (InEventQueue.Num() > 0)
1020     Если (FControlRigAssetInterfacePtr RigBlueprint = GetControlRigAssetInterface())
1022       Вызывает RigBlueprint->GetValidator()->SetControlRig(ControlRig)
1024       Если (GetLastEventQueue() == ConstructionEventQueue)
1027         Вызывает ResetAllBoneModification()
1033   Если (InEventQueue.Contains(FRigUnit_PrepareForExecution::EventName) || InEventQueue.Contains(FRigUnit_BeginExecution::EventName))
1036     Если (UControlRigEditorSettings::Get()->bResetPoseWhenTogglingEventQueue)
1038       Вызывает ControlRig->GetHierarchy()->ResetPoseToInitial(ERigElementType::All)
1043 Если (FControlRigEditMode* EditMode = GetEditMode())
1045   Вызывает EditMode->RecreateControlShapeActors()
1047   Объявляет — UControlRigEditorSettings* EditorSettings = GetMutableDefault<UControlRigEditorSettings>();
1048   Записывает в EditorSettings->bDisplayNulls значение IsConstructionModeEnabled()
1051 Если (PreviousSelection.Num() > 0)
1053   Вызывает GetHierarchyBeingDebugged()->GetController(true)->SetSelection(PreviousSelection)
1054   Вызывает SetDetailViewForRigElements()
```

<a id="sym-47437"></a>

## FControlRigBaseEditor::GetEventQueueComboValueImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 1058 · function

```
int32 FControlRigBaseEditor::GetEventQueueComboValueImpl() const
```

AST · строки 1058–1078

```
1060 Объявляет — const TArray<FName> EventQueue = GetEventQueue();
1061 Если (EventQueue == ForwardsSolveEventQueue)
1063   Возвращает 0
1065 Если (EventQueue == ConstructionEventQueue)
1067   Возвращает 1
1069 Если (EventQueue == BackwardsSolveEventQueue)
1071   Возвращает 2
1073 Если (EventQueue == BackwardsAndForwardsSolveEventQueue)
1075   Возвращает 3
1077 Возвращает GetEventQueueComboValueSuper()
```

<a id="sym-47438"></a>

## FControlRigBaseEditor::GetEventQueueLabelImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 1080 · function

```
FText FControlRigBaseEditor::GetEventQueueLabelImpl() const
```

AST · строки 1080–1114

```
1082 Объявляет — TArray<FName> EventQueue = GetEventQueue();
1084 Если (EventQueue == ConstructionEventQueue)
1086   Возвращает FRigUnit_PrepareForExecution::StaticStruct()->GetDisplayNameText()
1088 Если (EventQueue == ForwardsSolveEventQueue)
1090   Возвращает FRigUnit_BeginExecution::StaticStruct()->GetDisplayNameText()
1092 Если (EventQueue == BackwardsSolveEventQueue)
1094   Возвращает FRigUnit_InverseExecution::StaticStruct()->GetDisplayNameText()
1096 Если (EventQueue == BackwardsAndForwardsSolveEventQueue)
1098   Возвращает FText::FromString(FString::Printf(TEXT("%s and %s"), *FRigUnit_InverseExecution::StaticStruct()->GetDisplayNameText().ToString(), *FRigUnit_BeginExecution::StaticStruct()->GetDisplayNameText().ToString()))
1103 Если (EventQueue.Num() == 1)
1105   Объявляет — FString EventName = EventQueue[0].ToString();
1106   Если (!EventName.EndsWith(TEXT("Event")))
1108     Обновляет EventName операцией += с TEXT(" Event")
1110   Возвращает FText::FromString(EventName)
1113 Возвращает LOCTEXT("CustomEventQueue", "Custom Event Queue")
```

<a id="sym-47439"></a>

## FControlRigBaseEditor::GetEventQueueIconImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 1116 · function

```
FSlateIcon FControlRigBaseEditor::GetEventQueueIconImpl(const TArray<FName> & InEventQueue) const
```

AST · строки 1116–1136

```
1118 Если (InEventQueue == ConstructionEventQueue)
1120   Возвращает FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(), "ControlRig.ConstructionMode")
1122 Если (InEventQueue == ForwardsSolveEventQueue)
1124   Возвращает FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(), "ControlRig.ForwardsSolveEvent")
1126 Если (InEventQueue == BackwardsSolveEventQueue)
1128   Возвращает FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(), "ControlRig.BackwardsSolveEvent")
1130 Если (InEventQueue == BackwardsAndForwardsSolveEventQueue)
1132   Возвращает FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(), "ControlRig.BackwardsAndForwardsSolveEvent")
1135 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.Event_16x")
```

<a id="sym-47440"></a>

## FControlRigBaseEditor::HandleSetObjectBeingDebuggedImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 1138 · function

```
void FControlRigBaseEditor::HandleSetObjectBeingDebuggedImpl(UObject * InObject)
```

AST · строки 1138–1248

```
1140 Вызывает HandleSetObjectBeingDebuggedSuper(InObject)
1142 Объявляет — UControlRig* DebuggedControlRig = Cast<UControlRig>(InObject);
1143 Если (UControlRig* PreviouslyDebuggedControlRig = Cast<UControlRig>(GetRigVMAssetInterface()->GetObjectBeingDebugged()))
1145   Если (!URigVMHost::IsGarbageOrDestroyed(PreviouslyDebuggedControlRig))
1147     Вызывает PreviouslyDebuggedControlRig->GetHierarchy()->OnModified().RemoveAll(this)
1148     Вызывает PreviouslyDebuggedControlRig->OnPreForwardsSolve_AnyThread().RemoveAll(this)
1149     Вызывает PreviouslyDebuggedControlRig->OnPostForwardsSolve_AnyThread().RemoveAll(this)
1150     Вызывает PreviouslyDebuggedControlRig->OnPreConstructionForUI_AnyThread().RemoveAll(this)
1151     Вызывает PreviouslyDebuggedControlRig->OnPreConstruction_AnyThread().RemoveAll(this)
1152     Вызывает PreviouslyDebuggedControlRig->OnPostConstruction_AnyThread().RemoveAll(this)
1153     Вызывает PreviouslyDebuggedControlRig->OnEarlyExit_AnyThread().RemoveAll(this)
1154     Вызывает PreviouslyDebuggedControlRig->ControlModified().RemoveAll(this)
1158 Если (FControlRigAssetInterfacePtr RigBlueprint = GetControlRigAssetInterface())
1160   Вызывает RigBlueprint->GetValidator()->SetControlRig(DebuggedControlRig)
1163 Если (DebuggedControlRig)
1165   Объявляет — const bool bShouldExecute = ShouldExecuteControlRig(DebuggedControlRig);
1166   Объявляет — FControlRigAssetInterfacePtr Asset = GetControlRigAssetInterface();
1167   Записывает в Asset->GetHierarchy()->HierarchyForSelectionPtr значение DebuggedControlRig->DynamicHierarchy
1169   Объявляет — UControlRigSkeletalMeshComponent* EditorSkelComp = Cast<UControlRigSkeletalMeshComponent>(GetPersonaToolkit()->GetPreviewScene()->GetPreviewMeshComponent());
1170   Если (EditorSkelComp)
1172     Объявляет — UControlRigLayerInstance* AnimInstance = Cast<UControlRigLayerInstance>(EditorSkelComp->GetAnimInstance());
1173     Если (AnimInstance)
1175       Объявляет — FControlRigIOSettings IOSettings = FControlRigIOSettings::MakeEnabled();
1176       Записывает в IOSettings.bUpdatePose значение bShouldExecute
1177       Записывает в IOSettings.bUpdateCurves значение bShouldExecute
1180       Объявляет — FInputBlendPose Filter;
1181       Вызывает AnimInstance->ResetControlRigTracks()
1182       Вызывает AnimInstance->AddControlRigTrack(0, DebuggedControlRig)
1183       Вызывает AnimInstance->UpdateControlRigTrack(0, 1.0f, IOSettings, bShouldExecute)
1184       Вызывает AnimInstance->RecalcRequiredBones()
1187       Вызывает EditorSkelComp->SetControlRigBeingDebugged(DebuggedControlRig)
1189       Если (FControlRigEditMode* EditMode = GetEditMode())
1191         Вызывает EditMode->SetObjects(DebuggedControlRig, EditorSkelComp,nullptr)
1196     Если (bShouldExecute)
1198       Вызывает DebuggedControlRig->SetBoneInitialTransformsFromSkeletalMeshComponent(EditorSkelComp)
1199       Если (FControlRigAssetInterfacePtr RigBlueprint = GetControlRigAssetInterface())
1203         Вызывает RigBlueprint->GetHierarchy()->CopyPose(DebuggedControlRig->GetHierarchy(), false, true, false)
1208   Вызывает DebuggedControlRig->GetHierarchy()->OnModified().RemoveAll(this)
1209   Вызывает DebuggedControlRig->OnPreForwardsSolve_AnyThread().RemoveAll(this)
1210   Вызывает DebuggedControlRig->OnPostForwardsSolve_AnyThread().RemoveAll(this)
1211   Вызывает DebuggedControlRig->OnPreConstructionForUI_AnyThread().RemoveAll(this)
1212   Вызывает DebuggedControlRig->OnPreConstruction_AnyThread().RemoveAll(this)
1213   Вызывает DebuggedControlRig->OnPostConstruction_AnyThread().RemoveAll(this)
1214   Вызывает DebuggedControlRig->OnEarlyExit_AnyThread().RemoveAll(this)
1215   Вызывает DebuggedControlRig->ControlModified().RemoveAll(this)
1217   Вызывает DebuggedControlRig->GetHierarchy()->OnModified().AddSP(SharedRef(), &FControlRigBaseEditor::OnHierarchyModified_AnyThread)
1218   Вызывает DebuggedControlRig->OnPreForwardsSolve_AnyThread().AddSP(SharedRef(), &FControlRigBaseEditor::OnPreForwardsSolve_AnyThread)
1219   Вызывает DebuggedControlRig->OnPostForwardsSolve_AnyThread().AddSP(SharedRef(), &FControlRigBaseEditor::OnPostForwardsSolve_AnyThread)
1220   Вызывает DebuggedControlRig->OnPreConstructionForUI_AnyThread().AddSP(SharedRef(), &FControlRigBaseEditor::OnPreConstructionForUI_AnyThread)
1221   Вызывает DebuggedControlRig->OnPreConstruction_AnyThread().AddSP(SharedRef(), &FControlRigBaseEditor::OnPreConstruction_AnyThread)
1222   Вызывает DebuggedControlRig->OnPostConstruction_AnyThread().AddSP(SharedRef(), &FControlRigBaseEditor::OnPostConstruction_AnyThread)
1223   Вызывает DebuggedControlRig->OnEarlyExit_AnyThread().AddSP(SharedRef(), &FControlRigBaseEditor::OnEarlyExit_AnyThread)
1224   Вызывает DebuggedControlRig->ControlModified().AddSP(SharedRef(), &FControlRigBaseEditor::HandleOnControlModified)
1226   Записывает в LastHierarchyHash значение INDEX_NONE
1228   Если (EditorSkelComp)
1230     Вызывает EditorSkelComp->SetComponentToWorld(FTransform::Identity)
1233   Если (!bShouldExecute)
1235     Если (FControlRigEditMode* EditMode = GetEditMode())
1237       Вызывает EditMode->RequestToRecreateControlShapeActors()
1241 Иначе
1243   Если (FControlRigEditMode* EditMode = GetEditMode())
1245     Вызывает EditMode->SetObjects(nullptr, nullptr,nullptr)
```

<a id="sym-47441"></a>

## FControlRigBaseEditor::SetDetailViewForRigElements

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 1250 · function

```
void FControlRigBaseEditor::SetDetailViewForRigElements()
```

AST · строки 1250–1254

```
1252 Объявляет — URigHierarchy* HierarchyBeingDebugged = GetHierarchyBeingDebugged();
1253 Вызывает SetDetailViewForRigElements(HierarchyBeingDebugged->GetSelectedHierarchyKeys())
```

<a id="sym-47442"></a>

## FControlRigBaseEditor::SetDetailViewForRigElements

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 1256 · function

```
void FControlRigBaseEditor::SetDetailViewForRigElements(const TArray<FRigHierarchyKey> & InKeys)
```

AST · строки 1256–1328

```
1258 Если (IsDetailsPanelRefreshSuspended())
1260   Завершает вызов без значения
1263 Объявляет — TArray<FRigHierarchyKey> Keys = InKeys;
1264 Если (Keys.IsEmpty())
1266   Объявляет — TArray< TWeakObjectPtr<UObject> > SelectedObjects = GetSelectedObjects();
1267   Перебор — for (TWeakObjectPtr<UObject> SelectedObject : SelectedObjects)
1269     Если (SelectedObject.IsValid())
1271       Если (const URigVMDetailsViewWrapperObject* WrapperObject = Cast<URigVMDetailsViewWrapperObject>(SelectedObject.Get()))
1273         Если (const UScriptStruct* WrappedStruct = WrapperObject->GetWrappedStruct())
1275           Если (WrappedStruct->IsChildOf(FRigBaseElement::StaticStruct()))
1277             Вызывает Keys.Add(WrapperObject->GetContent<FRigBaseElement>().Key)
1279           Если (WrappedStruct->IsChildOf(FRigBaseComponent::StaticStruct()))
1281             Вызывает Keys.Add(WrapperObject->GetContent<FRigBaseComponent>().Key)
1289 Вызывает ClearDetailObject()
1291 Объявляет — FControlRigAssetInterfacePtr RigBlueprint = GetControlRigAssetInterface();
1292 Объявляет — URigHierarchy* HierarchyBeingDebugged = GetHierarchyBeingDebugged();
1293 Объявляет — TArray<UObject*> Objects;
1295 Перебор — for(const FRigHierarchyKey& Key : Keys)
1297   Если (Key.IsElement())
1299     Объявляет — FRigBaseElement* Element = HierarchyBeingDebugged->Find(Key.GetElement());
1300     Если (Element == nullptr)
1302       Переходит к следующей итерации — continue;
1305     Объявляет — URigVMDetailsViewWrapperObject* WrapperObject = URigVMDetailsViewWrapperObject::MakeInstance(GetDetailWrapperClass(), GetRigVMAssetInterface()->GetObject(), Element->GetScriptStruct(), (uint8*)Element, HierarchyBeingDebugged);
1306     Вызывает WrapperObject->GetWrappedPropertyChangedChainEvent().AddSP(SharedRef(), &FControlRigBaseEditor::OnWrappedPropertyChangedChainEvent)
1307     Вызывает WrapperObject->AddToRoot()
1309     Вызывает Objects.Add(WrapperObject)
1311   Если (Key.IsComponent())
1313     Объявляет — FRigBaseComponent* Component = HierarchyBeingDebugged->FindComponent(Key.GetComponent());
1314     Если (Component == nullptr)
1316       Переходит к следующей итерации — continue;
1319     Объявляет — URigVMDetailsViewWrapperObject* WrapperObject = URigVMDetailsViewWrapperObject::MakeInstance(GetDetailWrapperClass(), GetRigVMAssetInterface()->GetObject(), Component->GetScriptStruct(), (uint8*)Component, HierarchyBeingDebugged);
1320     Вызывает WrapperObject->GetWrappedPropertyChangedChainEvent().AddSP(SharedRef(), &FControlRigBaseEditor::OnWrappedPropertyChangedChainEvent)
1321     Вызывает WrapperObject->AddToRoot()
1323     Вызывает Objects.Add(WrapperObject)
1327 Вызывает SetDetailObjects(Objects)
```

<a id="sym-47443"></a>

## FControlRigBaseEditor::SetDetailObjectsImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 1330 · function

```
void FControlRigBaseEditor::SetDetailObjectsImpl(const TArray<UObject * > & InObjects)
```

AST · строки 1330–1342

```
1333 Если (!InObjects.ContainsByPredicate([](const UObject* InObject) -> bool { return IsValid(InObject) && InObject->IsA<UControlRig>(); }))
1338   Вызывает ModulesSelected.Reset()
1341 Вызывает SetDetailObjectsSuper(InObjects)
```

<a id="sym-47444"></a>

## FControlRigBaseEditor::SetDetailObjectsImpl::__anon01d72d0b1802

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 1334 · function

```
bool FControlRigBaseEditor::SetDetailObjectsImpl::__anon01d72d0b1802(const UObject* InObject)
```

Лямбда AST · строки 1334–1336

```
1333 Захват лямбды — []
1335 Возвращает IsValid(InObject) && InObject->IsA<UControlRig>()
```

<a id="sym-47445"></a>

## FControlRigBaseEditor::RefreshDetailViewImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 1344 · function

```
void FControlRigBaseEditor::RefreshDetailViewImpl()
```

AST · строки 1344–1358

```
1346 Если (DetailViewShowsAnyRigElement())
1348   Вызывает SetDetailViewForRigElements()
1349   Завершает вызов без значения
1351 Иначе
1351   Если (!ModulesSelected.IsEmpty())
1353     Вызывает SetDetailViewForRigModules()
1354     Завершает вызов без значения
1357 Вызывает RefreshDetailViewSuper()
```

<a id="sym-47446"></a>

## FControlRigBaseEditor::DetailViewShowsAnyRigElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 1360 · function

```
bool FControlRigBaseEditor::DetailViewShowsAnyRigElement() const
```

AST · строки 1360–1363

```
1362 Возвращает DetailViewShowsStruct(FRigBaseElement::StaticStruct()) || DetailViewShowsStruct(FRigBaseComponent::StaticStruct())
```

<a id="sym-47447"></a>

## FControlRigBaseEditor::DetailViewShowsRigElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 1365 · function

```
bool FControlRigBaseEditor::DetailViewShowsRigElement(FRigHierarchyKey InKey) const
```

AST · строки 1365–1395

```
1367 Объявляет — TArray< TWeakObjectPtr<UObject> > SelectedObjects = GetSelectedObjectsFromDetailView();
1368 Перебор — for (TWeakObjectPtr<UObject> SelectedObject : SelectedObjects)
1370   Если (SelectedObject.IsValid())
1372     Если (URigVMDetailsViewWrapperObject* WrapperObject = Cast<URigVMDetailsViewWrapperObject>(SelectedObject.Get()))
1374       Если (const UScriptStruct* WrappedStruct = WrapperObject->GetWrappedStruct())
1376         Если (WrappedStruct->IsChildOf(FRigBaseElement::StaticStruct()))
1378           Если (WrapperObject->GetContent<FRigBaseElement>().GetKey() == InKey)
1380             Возвращает true
1383         Если (WrappedStruct->IsChildOf(FRigBaseComponent::StaticStruct()))
1385           Если (WrapperObject->GetContent<FRigBaseComponent>().GetKey() == InKey)
1387             Возвращает true
1394 Возвращает false
```

<a id="sym-47448"></a>

## FControlRigBaseEditor::GetSelectedRigElementsFromDetailView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 1397 · function

```
TArray<FRigHierarchyKey> FControlRigBaseEditor::GetSelectedRigElementsFromDetailView() const
```

AST · строки 1397–1424

```
1399 Объявляет — TArray<FRigHierarchyKey> Keys;
1401 Объявляет — TArray< TWeakObjectPtr<UObject> > SelectedObjects = GetSelectedObjectsFromDetailView();
1402 Перебор — for (TWeakObjectPtr<UObject> SelectedObject : SelectedObjects)
1404   Если (SelectedObject.IsValid())
1406     Если (URigVMDetailsViewWrapperObject* WrapperObject = Cast<URigVMDetailsViewWrapperObject>(SelectedObject.Get()))
1408       Если (const UScriptStruct* WrappedStruct = WrapperObject->GetWrappedStruct())
1410         Если (WrappedStruct->IsChildOf(FRigBaseElement::StaticStruct()))
1412           Вызывает Keys.Add(WrapperObject->GetContent<FRigBaseElement>().GetKey())
1414         Если (WrappedStruct->IsChildOf(FRigBaseComponent::StaticStruct()))
1416           Вызывает Keys.Add(WrapperObject->GetContent<FRigBaseComponent>().GetKey())
1423 Возвращает Keys
```

<a id="sym-47449"></a>

## FControlRigBaseEditor::GetSelectedObjectsFromDetailView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 1426 · function

```
TArray<TWeakObjectPtr<UObject>> FControlRigBaseEditor::GetSelectedObjectsFromDetailView() const
```

AST · строки 1426–1443

```
1428 Объявляет — TSharedPtr<class SWidget> Inspector = GetInspector();
1429 Если (Inspector.IsValid())
1431   Ветка препроцессора — #if WITH_RIGVMLEGACYEDITOR
1432     Если (IsControlRigLegacyEditor())
1434       Объявляет — TSharedPtr<class SKismetInspector> KismetInspector = StaticCastSharedPtr<SKismetInspector>(Inspector);
1435       Возвращает KismetInspector->GetSelectedObjects()
1439   Объявляет — TSharedPtr<class SRigVMDetailsInspector> RigVMInspector = StaticCastSharedPtr<SRigVMDetailsInspector>(Inspector);
1440   Возвращает RigVMInspector->GetSelectedObjects()
1442 Возвращает TArray<TWeakObjectPtr<UObject>>()
```

<a id="sym-47450"></a>

## FControlRigBaseEditor::SetDetailViewForRigModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 1445 · function

```
void FControlRigBaseEditor::SetDetailViewForRigModules()
```

Передаёт управление SetDetailViewForRigModules с аргументами ModulesSelected. Сам вызов записан как отдельная инструкция.

AST · строки 1445–1448

```
1447 Вызывает SetDetailViewForRigModules(ModulesSelected)
```

<a id="sym-47451"></a>

## FControlRigBaseEditor::SetDetailViewForRigModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 1450 · function

```
void FControlRigBaseEditor::SetDetailViewForRigModules(const TArray<FName> InModuleNames)
```

AST · строки 1450–1712

```
1452 Если (IsDetailsPanelRefreshSuspended())
1454   Завершает вызов без значения
1457 Вызывает ClearDetailObject()
1459 Объявляет — FControlRigAssetInterfacePtr RigBlueprint = GetControlRigAssetInterface();
1460 Объявляет — UModularRig* RigBeingDebugged = Cast<UModularRig>(RigBlueprint->GetDebuggedControlRig());
1462 Если (!RigBeingDebugged)
1464   Завершает вызов без значения
1467 Записывает в ModulesSelected значение InModuleNames
1468 Объявляет — TArray<UObject*> Objects;
1470 Перебор — for(const FName& ModuleName : InModuleNames)
1472   Объявляет — const FRigModuleInstance* Element = RigBeingDebugged->FindModule(ModuleName);
1473   Если (Element == nullptr)
1475     Переходит к следующей итерации — continue;
1478   Если (UControlRig* ModuleInstance = Element->GetRig())
1480     Вызывает Objects.Add(ModuleInstance)
1484 Если (!Objects.IsEmpty() && CVarControlRigEnableOverrides.GetValueOnAnyThread())
1486   Объявляет — TSharedPtr<FOverrideStatusDetailsViewObjectFilter> ObjectFilter = FOverrideStatusDetailsViewObjectFilter::Create();
1488   Вызывает ObjectFilter->OnCanMergeObjects().BindLambda([](const UObject* InObjectA, const UObject* InObjectB) -> bool { if(InObjectA && InObjectB) { return InObjectA->IsA<UControlRig>() && InObjectB->IsA<UControlRig>(); } return false; })
1497   Вызывает ObjectFilter->OnCanCreateWidget().BindLambda([](const FOverrideStatusSubject& InSubject) -> bool { static const TSet<FName> CategoriesToIgnore = { TEXT("General"), TEXT("Connections"), }; return InSubject.Contains<UControlRig>() && !CategoriesToIgnore.Contains(InSubject.GetCategory()); })
1506   Вызывает ObjectFilter->OnGetStatus().BindLambda([RigBlueprint](const FOverrideStatusSubject& InSubject) { const FString PropertyPath = InSubject.GetPropertyPathString(); return InSubject.GetStatus<UControlRig>( [PropertyPath, RigBlueprint](const FOverrideStatusObjectHandle<UControlRig>& InModuleRig) -> TOptional<EOverrideWidgetStatus::Type> { if(const FRigModuleReference* ModuleReference = RigBlueprint->GetModularRigModel().FindModule(InModuleRig->GetFName())) { if(PropertyPath.IsEmpty()) { if(!ModuleReference->ConfigOverrides.IsEmpty()) { return EOverrideWidgetStatus::ChangedInside; } } else { if(ModuleReference->ConfigOverrides.Contains(PropertyPath, ModuleReference->Name)) { return EOverrideWidgetStatus::ChangedHere; } if(ModuleReference->ConfigOverrides.ContainsChildPathOf(PropertyPath, ModuleReference->Name)) { return EOverrideWidgetStatus::ChangedInside; } if(ModuleReference->ConfigOverrides.ContainsParentPathOf(PropertyPath, ModuleReference->Name)) { return EOverrideWidgetStatus::ChangedOutside; } } return EOverrideWidgetStatus::None; } return {}; } ).Get(EOverrideWidgetStatus::Mixed); })
1544   Вызывает ObjectFilter->OnAddOverride().BindLambda([RigBlueprint](const FOverrideStatusSubject& InSubject) { FScopedTransaction Transaction(LOCTEXT("AddOverride", "Add Override")); RigBlueprint->Modify(); InSubject.ForEach<UControlRig>( [RigBlueprint, InSubject](const FOverrideStatusObjectHandle<UControlRig>& InModuleRig) { if(InSubject.HasPropertyPath()) { const FControlRigOverrideValue Value(InSubject.GetPropertyPathString(), InModuleRig->GetVariablesStruct(), const_cast<UControlRig*>(InModuleRig.GetObject())->GetVariablesMemory()); if(Value.IsValid()) { RigBlueprint->GetModularRigController()->SetConfigValueInModule(InModuleRig->GetFName(), Value); } } else { const TArray<FRigVMExternalVariable> Variables = InModuleRig->GetPublicVariables(); for(const FRigVMExternalVariable& Variable : Variables) { const FString PropertyPath = Variable.GetName().ToString(); const FControlRigOverrideValue Value(PropertyPath, InModuleRig->GetVariablesStruct(), const_cast<UControlRig*>(InModuleRig.GetObject())->GetVariablesMemory()); RigBlueprint->GetModularRigController()->SetConfigValueInModule(InModuleRig->GetFName(), Value); } } } ); return FReply::Handled(); })
1576   Вызывает ObjectFilter->OnClearOverride().BindLambda( [this, RigBlueprint](const FOverrideStatusSubject& InSubject) { FScopedTransaction Transaction(LOCTEXT("ClearOverride", "Clear Override")); RigBlueprint->Modify(); InSubject.ForEach<UControlRig>( [RigBlueprint, InSubject](const FOverrideStatusObjectHandle<UControlRig>& InModuleRig) { if(InSubject.HasPropertyPath()) { RigBlueprint->GetModularRigController()->ResetConfigValueInModule( InModuleRig->GetFName(), InSubject.GetPropertyPathString(), true); } else { if(const FRigModuleReference* ModuleReference = RigBlueprint->GetModularRigModel().FindModule(InModuleRig->GetFName())) { TArray<FString> PathsToClear; for(const FControlRigOverrideValue& Override : ModuleReference->ConfigOverrides) { if(Override.IsValid()) { PathsToClear.Add(Override.GetPath()); } } for(const FString& Path : PathsToClear) { RigBlueprint->GetModularRigController()->ResetConfigValueInModule(ModuleReference->GetFName(), Path, true); } } } } ); return FReply::Handled(); })
1614   Вызывает ObjectFilter->OnResetToDefault().BindLambda( [this, RigBlueprint](const FOverrideStatusSubject& InSubject) { FScopedTransaction Transaction(LOCTEXT("ResetConfigValue", "Reset Config Value")); RigBlueprint->Modify(); InSubject.ForEach<UControlRig>( [RigBlueprint, InSubject](const FOverrideStatusObjectHandle<UControlRig>& InModuleRig) { if(InSubject.HasPropertyPath()) { RigBlueprint->GetModularRigController()->ResetConfigValueInModule( InModuleRig->GetFName(), InSubject.GetPropertyPathString(), false); } else { if(const FRigModuleReference* ModuleReference = RigBlueprint->GetModularRigModel().FindModule(InModuleRig->GetFName())) { TArray<FString> PathsToClear; for(const FControlRigOverrideValue& Override : ModuleReference->ConfigOverrides) { if(Override.IsValid()) { PathsToClear.Add(Override.GetPath()); } } for(const FString& Path : PathsToClear) { RigBlueprint->GetModularRigController()->ResetConfigValueInModule(ModuleReference->GetFName(), Path, false); } } } } ); return FReply::Handled(); })
1652   Вызывает ObjectFilter->OnValueDiffersFromDefault().BindLambda( [this, RigBlueprint](const FOverrideStatusSubject& InSubject) { return InSubject.GetCommonValue<bool, UControlRig>( [RigBlueprint, InSubject](const FOverrideStatusObjectHandle<UControlRig>& InModuleRig) { if(const FRigModuleReference* ModuleReference = RigBlueprint->GetModularRigModel().FindModule(InModuleRig->GetFName())) { TArray<TSharedPtr<const FPropertyPath>> PropertyPathsToCheck; if(InSubject.HasPropertyPath()) { PropertyPathsToCheck.Add(InSubject.GetPropertyPath()); } else { const TArray<FRigVMExternalVariable> Variables = InModuleRig->GetPublicVariables(); for(const FRigVMExternalVariable& Variable : Variables) { if(FProperty* Property = InModuleRig->GetClass()->FindPropertyByName(Variable.GetName())) { PropertyPathsToCheck.Add(FPropertyPath::Create(TWeakFieldPtr<FProperty>(Property))); } } } FControlRigAssetStrongReference AssetReference = ModuleReference->ControlRigAssetReference.LoadStrongReference(); uint8* CDO = AssetReference.GetVariablesMemory(); for(const TSharedPtr<const FPropertyPath>& PropertyPath : PropertyPathsToCheck) { const FString PropertyPathString = PropertyPath->ToString(); const FString PropertyPathPrefix = PropertyPathString + TEXT("->"); for(const FControlRigOverrideValue& Override : ModuleReference->ConfigOverrides) { if(!Override.IdenticalValueInSubject(CDO)) { const FString& ValuePathString = Override.GetPath(); if(ValuePathString == PropertyPathString || ValuePathString.StartsWith(PropertyPathPrefix)) { return true; } } } } } return false; } ).Get(false); })
1702   Вызывает SetDetailObjectFilter(ObjectFilter)
1705 Вызывает SetDetailObjects(Objects)
1708 Если (Objects.IsEmpty())
1710   Записывает в ModulesSelected значение InModuleNames
```

<a id="sym-47452"></a>

## FControlRigBaseEditor::SetDetailViewForRigModules::__anon01d72d0b1902

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 1489 · function

```
bool FControlRigBaseEditor::SetDetailViewForRigModules::__anon01d72d0b1902(const UObject* InObjectA, const UObject* InObjectB)
```

Лямбда AST · строки 1489–1495

```
1488 Захват лямбды — []
1490 Если (InObjectA && InObjectB)
1492   Возвращает InObjectA->IsA<UControlRig>() && InObjectB->IsA<UControlRig>()
1494 Возвращает false
```

<a id="sym-47453"></a>

## FControlRigBaseEditor::SetDetailViewForRigModules::__anon01d72d0b1a02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 1498 · function

```
bool FControlRigBaseEditor::SetDetailViewForRigModules::__anon01d72d0b1a02(const FOverrideStatusSubject& InSubject)
```

Лямбда AST · строки 1498–1504

```
1497 Захват лямбды — []
1499 Объявляет — static const TSet<FName> CategoriesToIgnore = { TEXT("General"), TEXT("Connections"), };
1503 Возвращает InSubject.Contains<UControlRig>() && !CategoriesToIgnore.Contains(InSubject.GetCategory())
```

<a id="sym-47454"></a>

## FControlRigBaseEditor::SetDetailViewForRigModules::__anon01d72d0b1b02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 1507 · function

```
FControlRigBaseEditor::SetDetailViewForRigModules::__anon01d72d0b1b02(const FOverrideStatusSubject& InSubject)
```

Лямбда AST · строки 1507–1542

```
1506 Захват лямбды — [RigBlueprint]
1508 Объявляет — const FString PropertyPath = InSubject.GetPropertyPathString();
1509 Возвращает InSubject.GetStatus<UControlRig>( [PropertyPath, RigBlueprint](const FOverrideStatusObjectHandle<UControlRig>& InModuleRig) -> TOptional<EOverrideWidgetStatus::Type> { if(const FRigModuleReference* ModuleReference = RigBlueprint->GetModularRigModel().FindModule(InModuleRig->GetFName())) { if(PropertyPath.IsEmpty()) { if(!ModuleReference->ConfigOverrides.IsEmpty()) { return EOverrideWidgetStatus::ChangedInside; } } else { if(ModuleReference->ConfigOverrides.Contains(PropertyPath, ModuleReference->Name)) { return EOverrideWidgetStatus::ChangedHere; } if(ModuleReference->ConfigOverrides.ContainsChildPathOf(PropertyPath, ModuleReference->Name)) { return EOverrideWidgetStatus::ChangedInside; } if(ModuleReference->ConfigOverrides.ContainsParentPathOf(PropertyPath, ModuleReference->Name)) { return EOverrideWidgetStatus::ChangedOutside; } } return EOverrideWidgetStatus::None; } return {}; } ).Get(EOverrideWidgetStatus::Mixed)
```

<a id="sym-47455"></a>

## FControlRigBaseEditor::SetDetailViewForRigModules::__anon01d72d0b1b02::__anon01d72d0b1c02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 1511 · function

```
TOptional<EOverrideWidgetStatus::Type> FControlRigBaseEditor::SetDetailViewForRigModules::__anon01d72d0b1b02::__anon01d72d0b1c02(const FOverrideStatusObjectHandle<UControlRig>& InModuleRig)
```

Лямбда AST · строки 1511–1540

```
1510 Захват лямбды — [PropertyPath, RigBlueprint]
1512 Если (const FRigModuleReference* ModuleReference = RigBlueprint->GetModularRigModel().FindModule(InModuleRig->GetFName()))
1514   Если (PropertyPath.IsEmpty())
1516     Если (!ModuleReference->ConfigOverrides.IsEmpty())
1518       Возвращает EOverrideWidgetStatus::ChangedInside
1521   Иначе
1523     Если (ModuleReference->ConfigOverrides.Contains(PropertyPath, ModuleReference->Name))
1525       Возвращает EOverrideWidgetStatus::ChangedHere
1528     Если (ModuleReference->ConfigOverrides.ContainsChildPathOf(PropertyPath, ModuleReference->Name))
1530       Возвращает EOverrideWidgetStatus::ChangedInside
1532     Если (ModuleReference->ConfigOverrides.ContainsParentPathOf(PropertyPath, ModuleReference->Name))
1534       Возвращает EOverrideWidgetStatus::ChangedOutside
1537   Возвращает EOverrideWidgetStatus::None
1539 Возвращает {}
```

<a id="sym-47456"></a>

## FControlRigBaseEditor::SetDetailViewForRigModules::__anon01d72d0b1d02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 1545 · function

```
FControlRigBaseEditor::SetDetailViewForRigModules::__anon01d72d0b1d02(const FOverrideStatusSubject& InSubject)
```

Лямбда AST · строки 1545–1574

```
1544 Захват лямбды — [RigBlueprint]
1546 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddOverride", "Add Override"));
1547 Вызывает RigBlueprint->Modify()
1549 Вызывает InSubject.ForEach<UControlRig>( [RigBlueprint, InSubject](const FOverrideStatusObjectHandle<UControlRig>& InModuleRig) { if(InSubject.HasPropertyPath()) { const FControlRigOverrideValue Value(InSubject.GetPropertyPathString(), InModuleRig->GetVariablesStruct(), const_cast<UControlRig*>(InModuleRig.GetObject())->GetVariablesMemory()); if(Value.IsValid()) { RigBlueprint->GetModularRigController()->SetConfigValueInModule(InModuleRig->GetFName(), Value); } } else { const TArray<FRigVMExternalVariable> Variables = InModuleRig->GetPublicVariables(); for(const FRigVMExternalVariable& Variable : Variables) { const FString PropertyPath = Variable.GetName().ToString(); const FControlRigOverrideValue Value(PropertyPath, InModuleRig->GetVariablesStruct(), const_cast<UControlRig*>(InModuleRig.GetObject())->GetVariablesMemory()); RigBlueprint->GetModularRigController()->SetConfigValueInModule(InModuleRig->GetFName(), Value); } } } )
1573 Возвращает FReply::Handled()
```

<a id="sym-47457"></a>

## FControlRigBaseEditor::SetDetailViewForRigModules::__anon01d72d0b1d02::__anon01d72d0b1e02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 1551 · function

```
FControlRigBaseEditor::SetDetailViewForRigModules::__anon01d72d0b1d02::__anon01d72d0b1e02(const FOverrideStatusObjectHandle<UControlRig>& InModuleRig)
```

Лямбда AST · строки 1551–1570

```
1550 Захват лямбды — [RigBlueprint, InSubject]
1552 Если (InSubject.HasPropertyPath())
1554   Объявляет — const FControlRigOverrideValue Value(InSubject.GetPropertyPathString(), InModuleRig->GetVariablesStruct(), const_cast<UControlRig*>(InModuleRig.GetObject())->GetVariablesMemory());
1555   Если (Value.IsValid())
1557     Вызывает RigBlueprint->GetModularRigController()->SetConfigValueInModule(InModuleRig->GetFName(), Value)
1560 Иначе
1562   Объявляет — const TArray<FRigVMExternalVariable> Variables = InModuleRig->GetPublicVariables();
1563   Перебор — for(const FRigVMExternalVariable& Variable : Variables)
1565     Объявляет — const FString PropertyPath = Variable.GetName().ToString();
1566     Объявляет — const FControlRigOverrideValue Value(PropertyPath, InModuleRig->GetVariablesStruct(), const_cast<UControlRig*>(InModuleRig.GetObject())->GetVariablesMemory());
1567     Вызывает RigBlueprint->GetModularRigController()->SetConfigValueInModule(InModuleRig->GetFName(), Value)
```

<a id="sym-47458"></a>

## FControlRigBaseEditor::SetDetailViewForRigModules::__anon01d72d0b1f02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 1578 · function

```
FControlRigBaseEditor::SetDetailViewForRigModules::__anon01d72d0b1f02(const FOverrideStatusSubject& InSubject)
```

Лямбда AST · строки 1578–1612

```
1577 Захват лямбды — [this, RigBlueprint]
1579 Объявляет — FScopedTransaction Transaction(LOCTEXT("ClearOverride", "Clear Override"));
1580 Вызывает RigBlueprint->Modify()
1582 Вызывает InSubject.ForEach<UControlRig>( [RigBlueprint, InSubject](const FOverrideStatusObjectHandle<UControlRig>& InModuleRig) { if(InSubject.HasPropertyPath()) { RigBlueprint->GetModularRigController()->ResetConfigValueInModule( InModuleRig->GetFName(), InSubject.GetPropertyPathString(), true); } else { if(const FRigModuleReference* ModuleReference = RigBlueprint->GetModularRigModel().FindModule(InModuleRig->GetFName())) { TArray<FString> PathsToClear; for(const FControlRigOverrideValue& Override : ModuleReference->ConfigOverrides) { if(Override.IsValid()) { PathsToClear.Add(Override.GetPath()); } } for(const FString& Path : PathsToClear) { RigBlueprint->GetModularRigController()->ResetConfigValueInModule(ModuleReference->GetFName(), Path, true); } } } } )
1611 Возвращает FReply::Handled()
```

<a id="sym-47459"></a>

## FControlRigBaseEditor::SetDetailViewForRigModules::__anon01d72d0b1f02::__anon01d72d0b2002

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 1584 · function

```
FControlRigBaseEditor::SetDetailViewForRigModules::__anon01d72d0b1f02::__anon01d72d0b2002(const FOverrideStatusObjectHandle<UControlRig>& InModuleRig)
```

Лямбда AST · строки 1584–1608

```
1583 Захват лямбды — [RigBlueprint, InSubject]
1585 Если (InSubject.HasPropertyPath())
1587   Вызывает RigBlueprint->GetModularRigController()->ResetConfigValueInModule( InModuleRig->GetFName(), InSubject.GetPropertyPathString(), true)
1590 Иначе
1592   Если (const FRigModuleReference* ModuleReference = RigBlueprint->GetModularRigModel().FindModule(InModuleRig->GetFName()))
1594     Объявляет — TArray<FString> PathsToClear;
1595     Перебор — for(const FControlRigOverrideValue& Override : ModuleReference->ConfigOverrides)
1597       Если (Override.IsValid())
1599         Вызывает PathsToClear.Add(Override.GetPath())
1602     Перебор — for(const FString& Path : PathsToClear)
1604       Вызывает RigBlueprint->GetModularRigController()->ResetConfigValueInModule(ModuleReference->GetFName(), Path, true)
```

<a id="sym-47460"></a>

## FControlRigBaseEditor::SetDetailViewForRigModules::__anon01d72d0b2102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 1616 · function

```
FControlRigBaseEditor::SetDetailViewForRigModules::__anon01d72d0b2102(const FOverrideStatusSubject& InSubject)
```

Лямбда AST · строки 1616–1650

```
1615 Захват лямбды — [this, RigBlueprint]
1617 Объявляет — FScopedTransaction Transaction(LOCTEXT("ResetConfigValue", "Reset Config Value"));
1618 Вызывает RigBlueprint->Modify()
1620 Вызывает InSubject.ForEach<UControlRig>( [RigBlueprint, InSubject](const FOverrideStatusObjectHandle<UControlRig>& InModuleRig) { if(InSubject.HasPropertyPath()) { RigBlueprint->GetModularRigController()->ResetConfigValueInModule( InModuleRig->GetFName(), InSubject.GetPropertyPathString(), false); } else { if(const FRigModuleReference* ModuleReference = RigBlueprint->GetModularRigModel().FindModule(InModuleRig->GetFName())) { TArray<FString> PathsToClear; for(const FControlRigOverrideValue& Override : ModuleReference->ConfigOverrides) { if(Override.IsValid()) { PathsToClear.Add(Override.GetPath()); } } for(const FString& Path : PathsToClear) { RigBlueprint->GetModularRigController()->ResetConfigValueInModule(ModuleReference->GetFName(), Path, false); } } } } )
1649 Возвращает FReply::Handled()
```

<a id="sym-47461"></a>

## FControlRigBaseEditor::SetDetailViewForRigModules::__anon01d72d0b2102::__anon01d72d0b2202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 1622 · function

```
FControlRigBaseEditor::SetDetailViewForRigModules::__anon01d72d0b2102::__anon01d72d0b2202(const FOverrideStatusObjectHandle<UControlRig>& InModuleRig)
```

Лямбда AST · строки 1622–1646

```
1621 Захват лямбды — [RigBlueprint, InSubject]
1623 Если (InSubject.HasPropertyPath())
1625   Вызывает RigBlueprint->GetModularRigController()->ResetConfigValueInModule( InModuleRig->GetFName(), InSubject.GetPropertyPathString(), false)
1628 Иначе
1630   Если (const FRigModuleReference* ModuleReference = RigBlueprint->GetModularRigModel().FindModule(InModuleRig->GetFName()))
1632     Объявляет — TArray<FString> PathsToClear;
1633     Перебор — for(const FControlRigOverrideValue& Override : ModuleReference->ConfigOverrides)
1635       Если (Override.IsValid())
1637         Вызывает PathsToClear.Add(Override.GetPath())
1640     Перебор — for(const FString& Path : PathsToClear)
1642       Вызывает RigBlueprint->GetModularRigController()->ResetConfigValueInModule(ModuleReference->GetFName(), Path, false)
```

<a id="sym-47462"></a>

## FControlRigBaseEditor::SetDetailViewForRigModules::__anon01d72d0b2302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 1654 · function

```
FControlRigBaseEditor::SetDetailViewForRigModules::__anon01d72d0b2302(const FOverrideStatusSubject& InSubject)
```

Лямбда AST · строки 1654–1700

```
1653 Захват лямбды — [this, RigBlueprint]
1655 Возвращает InSubject.GetCommonValue<bool, UControlRig>( [RigBlueprint, InSubject](const FOverrideStatusObjectHandle<UControlRig>& InModuleRig) { if(const FRigModuleReference* ModuleReference = RigBlueprint->GetModularRigModel().FindModule(InModuleRig->GetFName())) { TArray<TSharedPtr<const FPropertyPath>> PropertyPathsToCheck; if(InSubject.HasPropertyPath()) { PropertyPathsToCheck.Add(InSubject.GetPropertyPath()); } else { const TArray<FRigVMExternalVariable> Variables = InModuleRig->GetPublicVariables(); for(const FRigVMExternalVariable& Variable : Variables) { if(FProperty* Property = InModuleRig->GetClass()->FindPropertyByName(Variable.GetName())) { PropertyPathsToCheck.Add(FPropertyPath::Create(TWeakFieldPtr<FProperty>(Property))); } } } FControlRigAssetStrongReference AssetReference = ModuleReference->ControlRigAssetReference.LoadStrongReference(); uint8* CDO = AssetReference.GetVariablesMemory(); for(const TSharedPtr<const FPropertyPath>& PropertyPath : PropertyPathsToCheck) { const FString PropertyPathString = PropertyPath->ToString(); const FString PropertyPathPrefix = PropertyPathString + TEXT("->"); for(const FControlRigOverrideValue& Override : ModuleReference->ConfigOverrides) { if(!Override.IdenticalValueInSubject(CDO)) { const FString& ValuePathString = Override.GetPath(); if(ValuePathString == PropertyPathString || ValuePathString.StartsWith(PropertyPathPrefix)) { return true; } } } } } return false; } ).Get(false)
```

<a id="sym-47463"></a>

## FControlRigBaseEditor::SetDetailViewForRigModules::__anon01d72d0b2302::__anon01d72d0b2402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 1657 · function

```
FControlRigBaseEditor::SetDetailViewForRigModules::__anon01d72d0b2302::__anon01d72d0b2402(const FOverrideStatusObjectHandle<UControlRig>& InModuleRig)
```

Лямбда AST · строки 1657–1698

```
1656 Захват лямбды — [RigBlueprint, InSubject]
1658 Если (const FRigModuleReference* ModuleReference = RigBlueprint->GetModularRigModel().FindModule(InModuleRig->GetFName()))
1660   Объявляет — TArray<TSharedPtr<const FPropertyPath>> PropertyPathsToCheck;
1661   Если (InSubject.HasPropertyPath())
1663     Вызывает PropertyPathsToCheck.Add(InSubject.GetPropertyPath())
1665   Иначе
1667     Объявляет — const TArray<FRigVMExternalVariable> Variables = InModuleRig->GetPublicVariables();
1668     Перебор — for(const FRigVMExternalVariable& Variable : Variables)
1670       Если (FProperty* Property = InModuleRig->GetClass()->FindPropertyByName(Variable.GetName()))
1672         Вызывает PropertyPathsToCheck.Add(FPropertyPath::Create(TWeakFieldPtr<FProperty>(Property)))
1677   Объявляет — FControlRigAssetStrongReference AssetReference = ModuleReference->ControlRigAssetReference.LoadStrongReference();
1678   Объявляет — uint8* CDO = AssetReference.GetVariablesMemory();
1680   Перебор — for(const TSharedPtr<const FPropertyPath>& PropertyPath : PropertyPathsToCheck)
1682     Объявляет — const FString PropertyPathString = PropertyPath->ToString();
1683     Объявляет — const FString PropertyPathPrefix = PropertyPathString + TEXT("->");
1684     Перебор — for(const FControlRigOverrideValue& Override : ModuleReference->ConfigOverrides)
1686       Если (!Override.IdenticalValueInSubject(CDO))
1688         Объявляет — const FString& ValuePathString = Override.GetPath();
1689         Если (ValuePathString == PropertyPathString || ValuePathString.StartsWith(PropertyPathPrefix))
1691           Возвращает true
1697 Возвращает false
```

<a id="sym-47464"></a>

## FControlRigBaseEditor::DetailViewShowsAnyRigModule

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 1714 · function

```
bool FControlRigBaseEditor::DetailViewShowsAnyRigModule() const
```

AST · строки 1714–1717

```
1716 Возвращает DetailViewShowsStruct(FRigModuleInstance::StaticStruct())
```

<a id="sym-47465"></a>

## FControlRigBaseEditor::DetailViewShowsRigModule

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 1719 · function

```
bool FControlRigBaseEditor::DetailViewShowsRigModule(FName InModuleName) const
```

AST · строки 1719–1742

```
1721 Объявляет — TArray< TWeakObjectPtr<UObject> > SelectedObjects = GetSelectedObjectsFromDetailView();
1722 Перебор — for (TWeakObjectPtr<UObject> SelectedObject : SelectedObjects)
1724   Если (SelectedObject.IsValid())
1726     Если (URigVMDetailsViewWrapperObject* WrapperObject = Cast<URigVMDetailsViewWrapperObject>(SelectedObject.Get()))
1728       Если (const UScriptStruct* WrappedStruct = WrapperObject->GetWrappedStruct())
1730         Если (WrappedStruct->IsChildOf(FRigModuleInstance::StaticStruct()))
1732           Если (WrapperObject->GetContent<FRigModuleInstance>().Name == InModuleName)
1734             Возвращает true
1741 Возвращает false
```

<a id="sym-47466"></a>

## FControlRigBaseEditor::CompileBaseImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 1744 · function

```
void FControlRigBaseEditor::CompileBaseImpl()
```

AST с фрагментами · строки 1744–1868

```
1747 Операция — struct FScopedRestoreEventQueue : FNoncopyable { FScopedRestoreEventQueue(FControlRigBaseEditor& InEditor) : Editor(InEditor) , RestoreEventQueue(Editor.GetEventQueue()) { } ~FScopedRestoreEventQueue() { constexpr bool bCompile = false; Editor.SetEventQueue(RestoreEventQueue, bCompile); } private: FControlRigBaseEditor& Editor; const TArray<FName> RestoreEventQueue; }
1764 Объявляет — TUniquePtr<const FScopedRestoreEventQueue> ScopedRestoreEventQueue;
1765 Если (!UControlRigEditorSettings::Get()->bCompileResetsEventQueue)
1767   Записывает в ScopedRestoreEventQueue значение MakeUnique<FScopedRestoreEventQueue>(*this)
1771 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
1773 Объявляет — TUniquePtr<IControlRigEditorAssetInterface::FControlValueScope> ValueScope;
1774 Если (!UControlRigEditorSettings::Get()->bResetControlsOnCompile)
1776   Записывает в ValueScope значение MakeUnique<IControlRigEditorAssetInterface::FControlValueScope>(GetControlRigAssetInterface())
1779 Объявляет — FControlRigAssetInterfacePtr ControlRigBlueprint = GetControlRigAssetInterface();
1780 Если (ControlRigBlueprint == nullptr)
1782   Завершает вызов без значения
1785 Объявляет — const TArray< TWeakObjectPtr<UObject> > SelectedObjects = GetSelectedObjectsFromDetailView();
1786 Объявляет — const TArray<FRigHierarchyKey> SelectedHierarchyKeysInDetailsView = GetSelectedRigElementsFromDetailView();
1787 Объявляет — const TArray<FRigHierarchyKey> SelectedHierarchyKeysInHierarchy = ControlRigBlueprint->GetHierarchy()->GetSelectedHierarchyKeys();
1789 Если (IsConstructionModeEnabled())
1791   Вызывает SetEventQueue(ForwardsSolveEventQueue, false)
1799 Вызывает ControlRigBlueprint->ClearTransientControls()
1802 Вызывает ResetAllBoneModification()
1805 Если (FControlRigEditorEditMode* EditoMode = GetEditMode())
1807   Вызывает EditoMode->ModifiedRigElements.Reset()
1811 Вызывает CompileSuper()
1814 Вызывает ControlRigBlueprint->RecompileModularRig()
1817 Объявляет — UControlRigSkeletalMeshComponent* SkelMeshComponent = Cast<UControlRigSkeletalMeshComponent>(GetPersonaToolkit()->GetPreviewScene()->GetPreviewMeshComponent());
1818 Если (SkelMeshComponent)
1820   Объявляет — bool bWasCreated = false;
1821   Вызывает FAnimCustomInstanceHelper::BindToSkeletalMeshComponent<UControlRigLayerInstance>(SkelMeshComponent, bWasCreated)
1822   Если (bWasCreated)
1824     Вызывает OnAnimInitialized()
1828 Если (UControlRigEditorSettings::Get()->bResetControlTransformsOnCompile)
1830   Вызывает ControlRigBlueprint->GetHierarchy()->ForEach<FRigControlElement>([ControlRigBlueprint](FRigControlElement* ControlElement) -> bool { const FTransform Transform = ControlRigBlueprint->GetHierarchy()->GetInitialLocalTransform(ControlElement->GetIndex()); /*/ if (UControlRig* ControlRig = GetControlRig()) { ControlRig->Modify(); ControlRig->GetControlHierarchy().SetLocalTransform(Control.Index, Transform); ControlRig->ControlModified().Broadcast(ControlRig, Control, EControlRigSetKey::DoNotCare); } */ ControlRigBlueprint->GetHierarchy()->SetLocalTransform(ControlElement->GetIndex(), Transform); return true; })
1848 Вызывает ControlRigBlueprint->PropagatePoseFromBPToInstances()
1850 Если (FControlRigEditMode* EditMode = GetEditMode())
1852   Вызывает EditMode->RecreateControlShapeActors()
1855 Если (!SelectedHierarchyKeysInDetailsView.IsEmpty())
1857   Вызывает SetDetailViewForRigElements(SelectedHierarchyKeysInDetailsView)
1859 Иначе
1859   Если (!SelectedObjects.IsEmpty())
1861     Вызывает RefreshDetailView()
1863 Если (!SelectedHierarchyKeysInHierarchy.IsEmpty())
1865   Вызывает ControlRigBlueprint->GetHierarchyController()->SetHierarchySelection(SelectedHierarchyKeysInHierarchy)
```

<a id="sym-47467"></a>

## FControlRigBaseEditor::CompileBaseImpl::FScopedRestoreEventQueue::FScopedRestoreEventQueue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 1749 · function

```
FControlRigBaseEditor::CompileBaseImpl::FScopedRestoreEventQueue::FScopedRestoreEventQueue(FControlRigBaseEditor & InEditor)
```

AST · строки 1749–1753

```
1750 Инициализирует — : Editor(InEditor) , RestoreEventQueue(Editor.GetEventQueue())
1752 Пустое тело функции.
```

<a id="sym-47468"></a>

## FControlRigBaseEditor::CompileBaseImpl::FScopedRestoreEventQueue::~FScopedRestoreEventQueue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 1754 · function

```
FControlRigBaseEditor::CompileBaseImpl::FScopedRestoreEventQueue::~FScopedRestoreEventQueue()
```

AST · строки 1754–1758

```
1756 Объявляет — constexpr bool bCompile = false;
1757 Вызывает Editor.SetEventQueue(RestoreEventQueue, bCompile)
```

<a id="sym-47469"></a>

## FControlRigBaseEditor::CompileBaseImpl::__anon01d72d0b2502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 1831 · function

```
bool FControlRigBaseEditor::CompileBaseImpl::__anon01d72d0b2502(FRigControlElement* ControlElement)
```

Лямбда AST · строки 1831–1845

```
1830 Захват лямбды — [ControlRigBlueprint]
1832 Объявляет — const FTransform Transform = ControlRigBlueprint->GetHierarchy()->GetInitialLocalTransform(ControlElement->GetIndex());
1843 Вызывает ControlRigBlueprint->GetHierarchy()->SetLocalTransform(ControlElement->GetIndex(), Transform)
1844 Возвращает true
```

<a id="sym-47470"></a>

## FControlRigBaseEditor::HandleModifiedEventImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 1870 · function

```
void FControlRigBaseEditor::HandleModifiedEventImpl(ERigVMGraphNotifType InNotifType,URigVMGraph * InGraph,UObject * InSubject)
```

AST · строки 1870–1921

```
1872 Вызывает HandleModifiedEventSuper(InNotifType, InGraph, InSubject)
1874 Если (InNotifType == ERigVMGraphNotifType::NodeSelected)
1876   Если (const URigVMUnitNode* UnitNode = Cast<URigVMUnitNode>(InSubject))
1878     Вызывает SetDirectionManipulationSubject(UnitNode)
1881 Иначе
1881   Если (InNotifType == ERigVMGraphNotifType::NodeSelectionChanged)
1883     Объявляет — bool bNeedsToClearManipulationSubject = true;
1884     Объявляет — const TArray<FName> SelectedNodes = InGraph->GetSelectNodes();
1885     Если (SelectedNodes.Num() == 1)
1887       Если (const URigVMUnitNode* UnitNode = Cast<URigVMUnitNode>(InGraph->FindNodeByName(SelectedNodes[0])))
1889         Вызывает SetDirectionManipulationSubject(UnitNode)
1890         Записывает в bNeedsToClearManipulationSubject значение false
1894     Если (bNeedsToClearManipulationSubject)
1896       Вызывает ClearDirectManipulationSubject()
1899   Иначе
1899     Если (InNotifType == ERigVMGraphNotifType::PinDefaultValueChanged)
1901       Если (const URigVMPin* Pin = Cast<URigVMPin>(InSubject))
1903         Если (Pin->GetNode() == DirectManipulationSubject.Get())
1905           Записывает в bRefreshDirectionManipulationTargetsRequired значение true
1909     Иначе
1909       Если (InNotifType == ERigVMGraphNotifType::LinkAdded || InNotifType == ERigVMGraphNotifType::LinkRemoved)
1912         Если (const URigVMLink* Link = Cast<URigVMLink>(InSubject))
1914           Если ((Link->GetSourceNode() == DirectManipulationSubject.Get()) || (Link->GetTargetNode() == DirectManipulationSubject.Get()))
1917             Записывает в bRefreshDirectionManipulationTargetsRequired значение true
```

<a id="sym-47471"></a>

## FControlRigBaseEditor::OnCreateGraphEditorCommandsImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 1923 · function

```
void FControlRigBaseEditor::OnCreateGraphEditorCommandsImpl(TSharedPtr<FUICommandList> GraphEditorCommandsList)
```

AST · строки 1923–1938

```
1925 Вызывает OnCreateGraphEditorCommandsSuper(GraphEditorCommandsList)
1927 Объявляет — TSharedRef<FControlRigBaseEditor> EditorRef = SharedRef();
1929 Вызывает GraphEditorCommandsList->MapAction( FControlRigEditorCommands::Get().RequestDirectManipulationPosition, FExecuteAction::CreateSP(EditorRef, &FControlRigBaseEditor::HandleRequestDirectManipulationPosition))
1932 Вызывает GraphEditorCommandsList->MapAction( FControlRigEditorCommands::Get().RequestDirectManipulationRotation, FExecuteAction::CreateSP(EditorRef, &FControlRigBaseEditor::HandleRequestDirectManipulationRotation))
1935 Вызывает GraphEditorCommandsList->MapAction( FControlRigEditorCommands::Get().RequestDirectManipulationScale, FExecuteAction::CreateSP(EditorRef, &FControlRigBaseEditor::HandleRequestDirectManipulationScale))
```

<a id="sym-47472"></a>

## FControlRigBaseEditor::HandleVMCompiledEventImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 1940 · function

```
void FControlRigBaseEditor::HandleVMCompiledEventImpl(UObject * InCompiledObject,URigVM * InVM,FRigVMExtendedExecuteContext & InContext)
```

AST · строки 1940–1961

```
1942 Вызывает HandleVMCompiledEventSuper(InCompiledObject, InVM, InContext)
1944 Если (bRefreshDirectionManipulationTargetsRequired)
1946   Вызывает RefreshDirectManipulationTextList()
1947   Записывает в bRefreshDirectionManipulationTargetsRequired значение false
1950 Если (FControlRigAssetInterfacePtr ControlRigBlueprint = GetControlRigAssetInterface())
1952   Если (UControlRig* ControlRig = InVM->GetTypedOuter<UControlRig>())
1954     Вызывает ControlRigBlueprint->UpdateElementKeyRedirector(ControlRig)
1956   Иначе
1958     Вызывает ControlRigBlueprint->UpdateElementKeyRedirector(nullptr)
```

<a id="sym-47473"></a>

## FControlRigBaseEditor::SaveAsset_ExecuteImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 1963 · function

```
void FControlRigBaseEditor::SaveAsset_ExecuteImpl()
```

AST · строки 1963–1982

```
1965 Вызывает SaveAsset_ExecuteSuper()
1968 Объявляет — FControlRigAssetInterfacePtr RigBlueprint = GetControlRigAssetInterface();
1969 Если (const UControlRig* ControlRig = GetControlRig())
1971   Если (RigBlueprint->GetRigVMAssetInterface()->IsBlueprintAsset())
1973     Объявляет — UControlRig* CDO = ControlRig->GetClass()->GetDefaultObject<UControlRig>();
1974     Вызывает CDO->DynamicHierarchy->CopyHierarchy(RigBlueprint->GetHierarchy())
1975     Вызывает RigBlueprint->UpdateElementKeyRedirector(CDO)
1979 Объявляет — FBlueprintActionDatabase& ActionDatabase = FBlueprintActionDatabase::Get();
1980 Вызывает ActionDatabase.ClearAssetActions(UControlRigEditorAssetInterface::StaticClass())
1981 Вызывает ActionDatabase.RefreshClassActions(UControlRigEditorAssetInterface::StaticClass())
```

<a id="sym-47474"></a>

## FControlRigBaseEditor::SaveAssetAs_ExecuteImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 1984 · function

```
void FControlRigBaseEditor::SaveAssetAs_ExecuteImpl()
```

AST · строки 1984–2003

```
1986 Вызывает SaveAssetAs_ExecuteSuper()
1989 Объявляет — FControlRigAssetInterfacePtr RigBlueprint = GetControlRigAssetInterface();
1990 Если (const UControlRig* ControlRig = GetControlRig())
1992   Если (RigBlueprint->GetRigVMAssetInterface()->IsBlueprintAsset())
1994     Объявляет — UControlRig* CDO = ControlRig->GetClass()->GetDefaultObject<UControlRig>();
1995     Вызывает CDO->DynamicHierarchy->CopyHierarchy(RigBlueprint->GetHierarchy())
1996     Вызывает RigBlueprint->UpdateElementKeyRedirector(CDO)
2000 Объявляет — FBlueprintActionDatabase& ActionDatabase = FBlueprintActionDatabase::Get();
2001 Вызывает ActionDatabase.ClearAssetActions(UControlRigEditorAssetInterface::StaticClass())
2002 Вызывает ActionDatabase.RefreshClassActions(UControlRigEditorAssetInterface::StaticClass())
```

<a id="sym-47475"></a>

## FControlRigBaseEditor::IsModularRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 2005 · function

```
bool FControlRigBaseEditor::IsModularRig() const
```

AST · строки 2005–2012

```
2007 Если (FControlRigAssetInterfacePtr RigBlueprint = GetControlRigAssetInterface())
2009   Возвращает RigBlueprint->IsModularRig()
2011 Возвращает false
```

<a id="sym-47476"></a>

## FControlRigBaseEditor::IsRigModule

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 2014 · function

```
bool FControlRigBaseEditor::IsRigModule() const
```

AST · строки 2014–2021

```
2016 Если (FControlRigAssetInterfacePtr RigBlueprint = GetControlRigAssetInterface())
2018   Возвращает RigBlueprint->IsControlRigModule()
2020 Возвращает false
```

<a id="sym-47477"></a>

## FControlRigBaseEditor::GetToolkitFNameImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 2023 · function

```
FName FControlRigBaseEditor::GetToolkitFNameImpl() const
```

Возвращает результат FName с аргументами "ControlRigEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2023–2026

```
2025 Возвращает FName("ControlRigEditor")
```

<a id="sym-47478"></a>

## FControlRigBaseEditor::GetBaseToolkitNameImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 2028 · function

```
FText FControlRigBaseEditor::GetBaseToolkitNameImpl() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Control Rig Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2028–2031

```
2030 Возвращает LOCTEXT("AppLabel", "Control Rig Editor")
```

<a id="sym-47479"></a>

## FControlRigBaseEditor::GetWorldCentricTabPrefixImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 2033 · function

```
FString FControlRigBaseEditor::GetWorldCentricTabPrefixImpl() const
```

AST · строки 2033–2036

```
2035 Возвращает LOCTEXT("WorldCentricTabPrefix", "Control Rig Editor ").ToString()
```

<a id="sym-47480"></a>

## FControlRigBaseEditor::OnSpawnGraphNodeByShortcutImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 2038 · function

```
FReply FControlRigBaseEditor::OnSpawnGraphNodeByShortcutImpl(FInputChord InChord,const FVector2f & InPosition,UEdGraph * InGraph)
```

AST · строки 2038–2082

```
2040 Объявляет — const FReply SuperReply = OnSpawnGraphNodeByShortcutSuper(InChord, InPosition, InGraph);
2041 Если (SuperReply.IsEventHandled())
2043   Возвращает SuperReply
2046 Если (!InChord.HasAnyModifierKeys())
2048   Если (UControlRigGraph* RigGraph = Cast<UControlRigGraph>(InGraph))
2050     Если (URigVMController* Controller = RigGraph->GetController())
2052       Объявляет — FDeprecateSlateVector2D Position = InPosition;
2053       Если (InChord.Key == EKeys::S)
2055         Вызывает Controller->AddUnitNode(FRigVMFunction_Sequence::StaticStruct(), FRigUnit::GetMethodName(), Position, FString(), true, true)
2057       Иначе
2057         Если (InChord.Key == EKeys::One)
2059           Вызывает Controller->AddUnitNode(FRigUnit_GetTransform::StaticStruct(), FRigUnit::GetMethodName(), Position, FString(), true, true)
2061         Иначе
2061           Если (InChord.Key == EKeys::Two)
2063             Вызывает Controller->AddUnitNode(FRigUnit_SetTransform::StaticStruct(), FRigUnit::GetMethodName(), Position, FString(), true, true)
2065           Иначе
2065             Если (InChord.Key == EKeys::Three)
2067               Вызывает Controller->AddUnitNode(FRigUnit_ParentConstraint::StaticStruct(), FRigUnit::GetMethodName(), Position, FString(), true, true)
2069             Иначе
2069               Если (InChord.Key == EKeys::Four)
2071                 Вызывает Controller->AddUnitNode(FRigUnit_GetControlFloat::StaticStruct(), FRigUnit::GetMethodName(), Position, FString(), true, true)
2073               Иначе
2073                 Если (InChord.Key == EKeys::Five)
2075                   Вызывает Controller->AddUnitNode(FRigUnit_SetCurveValue::StaticStruct(), FRigUnit::GetMethodName(), Position, FString(), true, true)
2081 Возвращает FReply::Unhandled()
```

<a id="sym-47481"></a>

## FControlRigBaseEditor::PostTransactionImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 2084 · function

```
void FControlRigBaseEditor::PostTransactionImpl(bool bSuccess,const FTransaction * Transaction,bool bIsRedo)
```

AST · строки 2084–2157

```
2086 Если (Transaction == nullptr)
2088   Завершает вызов без значения
2091 Объявляет — FControlRigAssetInterfacePtr RigBlueprint = GetControlRigAssetInterface();
2092 Если (RigBlueprint == nullptr)
2094   Завершает вызов без значения
2097 Объявляет — const UPackage* Package = RigBlueprint.GetObject()->GetPackage();
2099 Объявляет — TArray<UObject*> TransactedObjects;
2100 Вызывает Transaction->GetTransactionObjects(TransactedObjects)
2102 Объявляет — bool bAffectsThisAsset = false;
2103 Перебор — for(const UObject* Object : TransactedObjects)
2105   Если (Object == RigBlueprint->GetObjectBeingDebugged())
2107     Записывает в bAffectsThisAsset значение true
2108     Выходит из ближайшего цикла или switch — break;
2110   Если (Object->GetPackage() == Package)
2112     Записывает в bAffectsThisAsset значение true
2113     Выходит из ближайшего цикла или switch — break;
2117 Если (!bAffectsThisAsset)
2119   Завершает вызов без значения
2122 Вызывает EnsureValidRigElementsInDetailPanel()
2128 Вызывает UpdateRigVMHost()
2131 Объявляет — TSharedPtr<FControlRigBaseEditor> SharedPointer = SharedRef().ToSharedPtr();
2132 Объявляет — USkeletalMesh* PreviewMesh = GetPersonaToolkit()->GetPreviewScene()->GetPreviewMesh();
2133 Если (PreviewMesh != RigBlueprint->GetPreviewMesh())
2135   Вызывает RigBlueprint->SetPreviewMesh(PreviewMesh)
2136   Вызывает GetPersonaToolkit()->SetPreviewMesh(PreviewMesh, true)
2139 Если (SharedPointer.IsValid())
2141   Если (UControlRig* DebuggedControlRig = Cast<UControlRig>(RigBlueprint->GetObjectBeingDebugged()))
2143     Если (URigHierarchy* Hierarchy = DebuggedControlRig->GetHierarchy())
2145       Если (Hierarchy->Num() == 0)
2147         Вызывает OnHierarchyChanged()
2152   Если (FControlRigEditMode* EditMode = GetEditMode())
2154     Вызывает EditMode->RequestToRecreateControlShapeActors()
```

<a id="sym-47482"></a>

## FControlRigBaseEditor::EnsureValidRigElementsInDetailPanel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 2159 · function

```
void FControlRigBaseEditor::EnsureValidRigElementsInDetailPanel()
```

AST · строки 2159–2185

```
2161 Объявляет — FControlRigAssetInterfacePtr ControlRigBP = GetControlRigAssetInterface();
2162 Объявляет — URigHierarchy* Hierarchy = ControlRigBP->GetHierarchy();
2164 Объявляет — TArray< TWeakObjectPtr<UObject> > SelectedObjects = GetSelectedObjectsFromDetailView();
2165 Перебор — for (TWeakObjectPtr<UObject> SelectedObject : SelectedObjects)
2167   Если (SelectedObject.IsValid())
2169     Если (URigVMDetailsViewWrapperObject* WrapperObject = Cast<URigVMDetailsViewWrapperObject>(SelectedObject.Get()))
2171       Если (const UScriptStruct* WrappedStruct = WrapperObject->GetWrappedStruct())
2173         Если (WrappedStruct->IsChildOf(FRigBaseElement::StaticStruct()))
2175           Объявляет — FRigElementKey Key = WrapperObject->GetContent<FRigBaseElement>().GetKey();
2176           Если (!Hierarchy->Contains(Key))
2178             Вызывает ClearDetailObject()
```

<a id="sym-47483"></a>

## FControlRigBaseEditor::OnAnimInitialized

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 2187 · function

```
void FControlRigBaseEditor::OnAnimInitialized()
```

AST · строки 2187–2204

```
2189 Объявляет — UControlRigSkeletalMeshComponent* EditorSkelComp = Cast<UControlRigSkeletalMeshComponent>(GetPersonaToolkit()->GetPreviewScene()->GetPreviewMeshComponent());
2190 Если (EditorSkelComp)
2192   Записывает в EditorSkelComp->bRequiredBonesUpToDateDuringTick значение 0
2194   Объявляет — UControlRigLayerInstance* AnimInstance = Cast<UControlRigLayerInstance>(EditorSkelComp->GetAnimInstance());
2195   Если (AnimInstance && GetControlRig())
2198     Объявляет — FInputBlendPose Filter;
2199     Вызывает AnimInstance->ResetControlRigTracks()
2200     Вызывает AnimInstance->AddControlRigTrack(0, GetControlRig())
2201     Вызывает AnimInstance->UpdateControlRigTrack(0, 1.0f, FControlRigIOSettings::MakeEnabled(), bExecutionControlRig)
```

<a id="sym-47484"></a>

## FControlRigBaseEditor::HandleVMExecutedEventImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 2206 · function

```
void FControlRigBaseEditor::HandleVMExecutedEventImpl(URigVMHost * InHost,const FName & InEventName)
```

AST · строки 2206–2314

```
2208 Вызывает HandleVMExecutedEventSuper(InHost, InEventName)
2210 Если (FControlRigAssetInterfacePtr ControlRigBP = GetControlRigAssetInterface())
2212   Объявляет — URigHierarchy* Hierarchy = GetHierarchyBeingDebugged();
2214   Объявляет — TArray< TWeakObjectPtr<UObject> > SelectedObjects = GetSelectedObjectsFromDetailView();
2215   Перебор — for (TWeakObjectPtr<UObject> SelectedObject : SelectedObjects)
2217     Если (SelectedObject.IsValid())
2219       Если (URigVMDetailsViewWrapperObject* WrapperObject = Cast<URigVMDetailsViewWrapperObject>(SelectedObject.Get()))
2221         Если (const UScriptStruct* Struct = WrapperObject->GetWrappedStruct())
2223           Если (Struct->IsChildOf(FRigBaseElement::StaticStruct()))
2225             Объявляет — const FRigElementKey Key = WrapperObject->GetContent<FRigBaseElement>().GetKey();
2227             Объявляет — FRigBaseElement* Element = Hierarchy->Find(Key);
2228             Если (Element == nullptr)
2230               Вызывает ClearDetailObject()
2231               Выходит из ближайшего цикла или switch — break;
2234             Если (FRigControlElement* ControlElement = Cast<FRigControlElement>(Element))
2237               Вызывает Hierarchy->GetTransform(ControlElement, ERigTransformType::CurrentGlobal)
2238               Вызывает Hierarchy->GetTransform(ControlElement, ERigTransformType::CurrentLocal)
2239               Вызывает Hierarchy->GetTransform(ControlElement, ERigTransformType::InitialGlobal)
2240               Вызывает Hierarchy->GetTransform(ControlElement, ERigTransformType::InitialLocal)
2241               Вызывает Hierarchy->GetControlOffsetTransform(ControlElement, ERigTransformType::CurrentGlobal)
2242               Вызывает Hierarchy->GetControlOffsetTransform(ControlElement, ERigTransformType::CurrentLocal)
2243               Вызывает Hierarchy->GetControlOffsetTransform(ControlElement, ERigTransformType::InitialGlobal)
2244               Вызывает Hierarchy->GetControlOffsetTransform(ControlElement, ERigTransformType::InitialLocal)
2245               Вызывает Hierarchy->GetControlShapeTransform(ControlElement, ERigTransformType::CurrentGlobal)
2246               Вызывает Hierarchy->GetControlShapeTransform(ControlElement, ERigTransformType::CurrentLocal)
2247               Вызывает Hierarchy->GetControlShapeTransform(ControlElement, ERigTransformType::InitialGlobal)
2248               Вызывает Hierarchy->GetControlShapeTransform(ControlElement, ERigTransformType::InitialLocal)
2250               Вызывает WrapperObject->SetContent<FRigControlElement>(*ControlElement)
2252             Иначе
2252               Если (FRigTransformElement* TransformElement = Cast<FRigTransformElement>(Element))
2255                 Вызывает Hierarchy->GetTransform(TransformElement, ERigTransformType::CurrentGlobal)
2256                 Вызывает Hierarchy->GetTransform(TransformElement, ERigTransformType::CurrentLocal)
2257                 Вызывает Hierarchy->GetTransform(TransformElement, ERigTransformType::InitialGlobal)
2258                 Вызывает Hierarchy->GetTransform(TransformElement, ERigTransformType::InitialLocal)
2260                 Вызывает WrapperObject->SetContent<FRigTransformElement>(*TransformElement)
2262               Иначе
2264                 Вызывает WrapperObject->SetContent<FRigBaseElement>(*Element)
2273   Если (UControlRig* DebuggedControlRig = Cast<UControlRig>(ControlRigBP->GetObjectBeingDebugged()))
2275     Если (!DebuggedControlRig->RigUnitManipulationInfos.IsEmpty())
2277       Объявляет — const FRigHierarchyRedirectorGuard RedirectorGuard(DebuggedControlRig);
2278       Объявляет — FControlRigExecuteContext& ExecuteContext = DebuggedControlRig->GetRigVMExtendedExecuteContext().GetPublicDataSafe<FControlRigExecuteContext>();
2280       Перебор — for(const TSharedPtr<FRigDirectManipulationInfo>& ManipulationInfo : DebuggedControlRig->RigUnitManipulationInfos)
2282         Если (const URigVMUnitNode* Node = ManipulationInfo->Node.Get())
2284           Объявляет — const UScriptStruct* ScriptStruct = Node->GetScriptStruct();
2285           Если (ScriptStruct == nullptr)
2287             Переходит к следующей итерации — continue;
2290           Объявляет — TSharedPtr<FStructOnScope> NodeInstance = Node->ConstructLiveStructInstance(DebuggedControlRig);
2291           Если (!NodeInstance.IsValid() || !NodeInstance->IsValid())
2293             Переходит к следующей итерации — continue;
2297           Если (FControlRigEditorEditMode* EditMode = GetEditMode())
2299             Если (!EditMode->bIsTracking)
2301               Вызывает ManipulationInfo->Reset()
2305           Объявляет — FRigUnit* UnitInstance = UControlRig::GetRigUnitInstanceFromScope(NodeInstance);
2306           Вызывает UnitInstance->UpdateHierarchyForDirectManipulation(Node, NodeInstance, ExecuteContext, ManipulationInfo)
2307           Записывает в ManipulationInfo->bInitialized значение true
2308           Вызывает UnitInstance->PerformDebugDrawingForDirectManipulation(Node, NodeInstance, ExecuteContext, ManipulationInfo)
```

<a id="sym-47485"></a>

## FControlRigBaseEditor::CreateEditorModeManagerImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 2316 · function

```
void FControlRigBaseEditor::CreateEditorModeManagerImpl()
```

AST · строки 2316–2319

```
2318 Вызывает SetEditorModeManager(MakeShareable(FModuleManager::LoadModuleChecked<FPersonaModule>("Persona").CreatePersonaEditorModeManager()))
```

<a id="sym-47486"></a>

## FControlRigBaseEditor::TickImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 2321 · function

```
void FControlRigBaseEditor::TickImpl(float DeltaTime)
```

AST · строки 2321–2434

```
2323 Вызывает TickSuper(DeltaTime)
2325 Объявляет — bool bDrawHierarchyBones = false;
2328 Если (FControlRigAssetInterfacePtr Blueprint = GetControlRigAssetInterface())
2330   Объявляет — UControlRig* ControlRig = GetControlRig();
2331   Если (Blueprint->GetPreviewMesh() == nullptr && ControlRig != nullptr && bExecutionControlRig)
2337     Объявляет — UControlRig::FTransientControlPoseScope PoseScope(ControlRig);
2339     Вызывает ControlRig->GetHierarchy()->ResetPoseToInitial(ERigElementType::Bone)
2342     Если (PreviewInstance)
2346       Объявляет — const TArray<FAnimNode_ModifyBone>& BoneControllers = PreviewInstance->GetBoneControllers();
2347       Перебор — for(const FAnimNode_ModifyBone& ModifyBone : BoneControllers)
2349         Объявляет — const FRigElementKey BoneKey(ModifyBone.BoneToModify.BoneName, ERigElementType::Bone);
2350         Объявляет — const FTransform BoneTransform(ModifyBone.Rotation, ModifyBone.Translation, ModifyBone.Scale);
2351         Вызывает ControlRig->GetHierarchy()->SetLocalTransform(BoneKey, BoneTransform)
2355     Вызывает ControlRig->SetDeltaTime(DeltaTime)
2356     Вызывает ControlRig->Evaluate_AnyThread()
2357     Записывает в bDrawHierarchyBones значение true
2361 Если (FControlRigEditorEditMode* EditMode = GetEditMode())
2363   Если (bDrawHierarchyBones)
2365     Записывает в EditMode->bDrawHierarchyBones значение bDrawHierarchyBones
2375 Если (bPendingInitialViewportFocus)
2379   Объявляет — static constexpr int32 MaxPendingFocusTicks = 60;
2380   Операция — ++PendingInitialViewportFocusTickCount
2385   Если (PendingInitialViewportFocusTickCount > 1)
2387     Если (FControlRigEditorEditMode* EditMode = GetEditMode())
2389       Если (URigHierarchy* Hierarchy = GetHierarchyBeingDebugged())
2391         Объявляет — TArray<FRigElementKey> VisibleControlKeys;
2392         Вызывает Hierarchy->ForEach<FRigControlElement>([&VisibleControlKeys](const FRigControlElement* ControlElement) -> bool { if (!ControlElement || !ControlElement->Settings.IsVisible()) { return true; } // Proxy controls with BasedOnSelection visibility are currently hidden until the user // selects something they're proxying for; including them would pull the camera off the // actually-visible part of the rig. if (ControlElement->Settings.AnimationType == ERigControlAnimationType::ProxyControl && ControlElement->Settings.ShapeVisibility == ERigControlVisibility::BasedOnSelection) { return true; } VisibleControlKeys.Add(ControlElement->GetKey()); return true; })
2412         Если (VisibleControlKeys.Num() > 0)
2414           Вызывает EditMode->FrameItems(VisibleControlKeys)
2415           Записывает в bPendingInitialViewportFocus значение false
2421   Если (PendingInitialViewportFocusTickCount >= MaxPendingFocusTicks)
2423     Записывает в bPendingInitialViewportFocus значение false
2427 Если (WeakGroundActorPtr.IsValid())
2429   Объявляет — const TSharedRef<IPersonaPreviewScene> CurrentPreviewScene = GetPersonaToolkit()->GetPreviewScene();
2430   Объявляет — const float FloorOffset = CurrentPreviewScene->GetFloorOffset();
2431   Объявляет — const FTransform FloorTransform(FRotator(0, 0, 0), FVector(0, 0, -(FloorOffset)), FVector(4.0f, 4.0f, 1.0f));
2432   Вызывает WeakGroundActorPtr->GetStaticMeshComponent()->SetRelativeTransform(FloorTransform)
```

<a id="sym-47487"></a>

## FControlRigBaseEditor::TickImpl::__anon01d72d0b2602

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 2393 · function

```
bool FControlRigBaseEditor::TickImpl::__anon01d72d0b2602(const FRigControlElement* ControlElement)
```

Лямбда AST · строки 2393–2410

```
2392 Захват лямбды — [&VisibleControlKeys]
2394 Если (!ControlElement || !ControlElement->Settings.IsVisible())
2396   Возвращает true
2402 Если (ControlElement->Settings.AnimationType == ERigControlAnimationType::ProxyControl && ControlElement->Settings.ShapeVisibility == ERigControlVisibility::BasedOnSelection)
2405   Возвращает true
2408 Вызывает VisibleControlKeys.Add(ControlElement->GetKey())
2409 Возвращает true
```

<a id="sym-47488"></a>

## FControlRigBaseEditor::HandleViewportCreated

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 2436 · function

```
void FControlRigBaseEditor::HandleViewportCreated(const TSharedRef<class IPersonaViewport> & InViewport)
```

AST с фрагментами · строки 2436–3043

```
2438 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
2440 Записывает в PreviewViewport значение InViewport
2443 Объявляет — auto GetCompilationStateText = [this]() { if (FRigVMEditorAssetInterfacePtr Blueprint = GetRigVMAssetInterface()) { switch (Blueprint->GetAssetStatus()) { case RVMA_UpToDate: case RVMA_UpToDateWithWarnings: // Fall thru and return empty string break; case RVMA_Dirty: return LOCTEXT("ControlRigBP_Dirty", "Preview out of date"); case RVMA_Error: return LOCTEXT("ControlRigBP_CompileError", "Compile Error"); default: return LOCTEXT("ControlRigBP_UnknownStatus", "Unknown Status"); } } return FText::GetEmpty(); };
2465 Объявляет — auto GetCompilationStateVisibility = [this]() { if (const FControlRigAssetInterfacePtr Blueprint = GetControlRigAssetInterface()) { if(Blueprint->IsModularRig()) { if(Blueprint->GetPreviewMesh() == nullptr) { return EVisibility::Collapsed; } } const bool bUpToDate = (Blueprint->GetRigVMAssetInterface()->GetAssetStatus() == RVMA_UpToDate) || (Blueprint->GetRigVMAssetInterface()->GetAssetStatus() == RVMA_UpToDateWithWarnings); return bUpToDate ? EVisibility::Collapsed : EVisibility::Visible; } return EVisibility::Collapsed; };
2483 Объявляет — auto GetCompileButtonVisibility = [this]() { if (const FControlRigAssetInterfacePtr Blueprint = GetControlRigAssetInterface()) { return (Blueprint->GetRigVMAssetInterface()->GetAssetStatus() == RVMA_Dirty) ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; };
2492 Объявляет — auto CompileBlueprint = [this]() { if (FRigVMEditorAssetInterfacePtr Blueprint = GetRigVMAssetInterface()) { if (!Blueprint->IsUpToDate()) { Compile(); } } return FReply::Handled(); };
2505 Объявляет — auto GetErrorSeverity = [this]() { if (FRigVMEditorAssetInterfacePtr Blueprint = GetRigVMAssetInterface()) { return (Blueprint->GetAssetStatus() == RVMA_Error) ? EMessageSeverity::Error : EMessageSeverity::Warning; } return EMessageSeverity::Warning; };
2515 Объявляет — auto GetIcon = [this]() { if (FRigVMEditorAssetInterfacePtr Blueprint = GetRigVMAssetInterface()) { return (Blueprint->GetAssetStatus() == RVMA_Error) ? FEditorFontGlyphs::Exclamation_Triangle : FEditorFontGlyphs::Eye; } return FEditorFontGlyphs::Eye; };
2525 Объявляет — auto GetChangingShapeTransformText = [this]() { if (FControlRigEditMode* EditMode = GetEditMode()) { FText HotKeyText = EditMode->GetToggleControlShapeTransformEditHotKey(); if (!HotKeyText.IsEmpty()) { FFormatNamedArguments Args; Args.Add(TEXT("HotKey"), HotKeyText); return FText::Format(LOCTEXT("ControlRigBPViewportShapeTransformEditNotificationPress", "Currently Manipulating Shape Transform - Press {HotKey} to Exit"), Args); } } return LOCTEXT("ControlRigBPViewportShapeTransformEditNotificationAssign", "Currently Manipulating Shape Transform - Assign a Hotkey and Use It to Exit"); };
2542 Объявляет — auto GetChangingShapeTransformTextVisibility = [this]() { if (FControlRigEditMode* EditMode = GetEditMode()) { return EditMode->bIsChangingControlShapeTransform ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; };
2552 Объявляет — FPersonaViewportNotificationOptions DirectManipulationNotificationOptions(TAttribute<EVisibility>::CreateRaw(this, &FControlRigBaseEditor::GetDirectManipulationVisibility));
2553 Записывает в DirectManipulationNotificationOptions.OnGetBrushOverride значение TAttribute<const FSlateBrush*>(FControlRigEditorStyle::Get().GetBrush("ControlRig.Viewport.Notification.DirectManipulation"))
2555 Вызывает InViewport->AddNotification( EMessageSeverity::Info, false, SNew(SHorizontalBox) .Visibility(SharedRef(), &FControlRigBaseEditor::GetDirectManipulationVisibility) .ToolTipText(LOCTEXT("DirectManipulation", "Direct Manipulation")) +SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(4.0f, 4.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "AnimViewport.MessageText") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.9")) .Text(FEditorFontGlyphs::Crosshairs) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SAssignNew(DirectManipulationCombo, SComboBox<TSharedPtr<FString>>) .ContentPadding(FMargin(4.0f, 2.0f)) .OptionsSource(&DirectManipulationTextList) .OnGenerateWidget_Lambda([this](TSharedPtr<FString> Item) { return SNew(SBox) .MaxDesiredWidth(600.0f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "AnimViewport.MessageText") .Text(FText::FromString(*Item)) ]; } ) .OnSelectionChanged(SharedRef(), &FControlRigBaseEditor::OnDirectManipulationChanged) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "AnimViewport.MessageText") .Text(SharedRef(), &FControlRigBaseEditor::GetDirectionManipulationText) ] ] ], DirectManipulationNotificationOptions )
2606 Вызывает InViewport->AddNotification( EMessageSeverity::Warning, false, SNew(SHorizontalBox) .Visibility(SharedRef(), &FControlRigBaseEditor::GetConnectorWarningVisibility) .ToolTipText(LOCTEXT("ConnectorWarningTooltip", "This rig has unresolved connectors.")) +SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(4.0f, 4.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "AnimViewport.MessageText") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.9")) .Text(FEditorFontGlyphs::Exclamation_Triangle) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "AnimViewport.MessageText") .Text(SharedRef(), &FControlRigBaseEditor::GetConnectorWarningText) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) [ SNew(SButton) .ForegroundColor(FSlateColor::UseForeground()) .ButtonStyle(FAppStyle::Get(), "FlatButton.Primary") .ToolTipText(LOCTEXT("ConnectorWarningNavigateTooltip", "Navigate to the first unresolved connector in the hierarchy")) .OnClicked(SharedRef(), &FControlRigBaseEditor::OnNavigateToConnectorWarning) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "AnimViewport.MessageText") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.9")) .Text(FEditorFontGlyphs::Cog) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "AnimViewport.MessageText") .Text(LOCTEXT("ConnectorWarningNavigateButtonLabel", "Discover")) ] ] ] ], FPersonaViewportNotificationOptions(TAttribute<EVisibility>::CreateRaw(this, &FControlRigBaseEditor::GetConnectorWarningVisibility)) )
2672 Объявляет — FPersonaViewportNotificationOptions PreviewingNodeNotificationOptions(TAttribute<EVisibility>::CreateRaw(this, &FControlRigBaseEditor::GetPreviewingNodeVisibility));
2673 Записывает в PreviewingNodeNotificationOptions.OnGetBrushOverride значение TAttribute<const FSlateBrush*>(FControlRigEditorStyle::Get().GetBrush("ControlRig.Viewport.Notification.PreviewingNode"))
2675 Вызывает InViewport->AddNotification( EMessageSeverity::Info, false, SNew(SHorizontalBox) .Visibility(SharedRef(), &FControlRigBaseEditor::GetPreviewingNodeVisibility) .ToolTipText(LOCTEXT("PreviewingNodeTooltip", "Previewing Node in the graph,\nthe full rig is not running.\nClick here to jump to the node.")) +SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(4.0f, 4.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "AnimViewport.MessageText") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.9")) .Text(FEditorFontGlyphs::Eye) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .ButtonStyle( FAppStyle::Get(), "SimpleButton" ) .OnClicked_Lambda([this]() { OnPreviewingNodeJumpTo(); return FReply::Handled(); }) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "AnimViewport.MessageText") .Text(LOCTEXT("PreviewingNode", "Previewing Node")) ] ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .ToolTipText(LOCTEXT("CancelPreviewingNodeTooltip", "Stop previewing and run the full rig.")) .ButtonStyle( FAppStyle::Get(), "SimpleButton" ) .OnClicked_Lambda([this]() { OnPreviewingNodeCancel(); return FReply::Handled(); }) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush("Icons.X")) ] ] ], PreviewingNodeNotificationOptions )
2738 Если (CVarControlRigShowTestingToolbar.GetValueOnAnyThread())
2741   Объявляет — FPersonaViewportNotificationOptions ReplayValidationNotificationOptions(TAttribute<EVisibility>::CreateRaw<>(this, &FControlRigBaseEditor::GetReplayValidationErrorVisibility));
2742   Записывает в ReplayValidationNotificationOptions.OnGetBrushOverride значение TAttribute<const FSlateBrush*>(FControlRigEditorStyle::Get().GetBrush("ControlRig.Viewport.Notification.ReplayValidation"))
2744   Вызывает InViewport->AddNotification( EMessageSeverity::Info, false, SNew(SHorizontalBox) .Visibility(SharedRef(), &FControlRigBaseEditor::GetReplayValidationErrorVisibility) .ToolTipText(SharedRef(), &FControlRigBaseEditor::GetReplayValidationErrorTooltip) +SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(4.0f, 4.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "AnimViewport.MessageText") .Text(LOCTEXT("ReplayValidationErrorButtonText", "Replay Validation Error")) ] ], ReplayValidationNotificationOptions )
2769 Вызывает InViewport->AddNotification(MakeAttributeLambda(GetErrorSeverity), false, SNew(SHorizontalBox) .Visibility_Lambda(GetCompilationStateVisibility) +SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(4.0f, 4.0f) [ SNew(SHorizontalBox) .ToolTipText_Lambda(GetCompilationStateText) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "AnimViewport.MessageText") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.9")) .Text_Lambda(GetIcon) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.0f) [ SNew(STextBlock) .Text_Lambda(GetCompilationStateText) .TextStyle(FAppStyle::Get(), "AnimViewport.MessageText") ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) [ SNew(SButton) .ForegroundColor(FSlateColor::UseForeground()) .ButtonStyle(FAppStyle::Get(), "FlatButton.Success") .Visibility_Lambda(GetCompileButtonVisibility) .ToolTipText(LOCTEXT("ControlRigBPViewportCompileButtonToolTip", "Compile this Animation Blueprint to update the preview to reflect any recent changes.")) .OnClicked_Lambda(CompileBlueprint) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "AnimViewport.MessageText") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.9")) .Text(FEditorFontGlyphs::Cog) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "AnimViewport.MessageText") .Text(LOCTEXT("ControlRigBPViewportCompileButtonLabel", "Compile")) ] ] ], FPersonaViewportNotificationOptions(TAttribute<EVisibility>::Create(GetCompilationStateVisibility)) )
2833 Объявляет — FPersonaViewportNotificationOptions ChangePreviewMeshNotificationOptions;
2834 Записывает в ChangePreviewMeshNotificationOptions.OnGetVisibility значение IsModularRig() ? EVisibility::Visible : EVisibility::Collapsed
2838 Вызывает InViewport->AddNotification(TAttribute<EMessageSeverity::Type>::CreateLambda([this]() { if(const FControlRigAssetInterfacePtr Blueprint = GetControlRigAssetInterface()) { if(Blueprint->GetPreviewMesh() == nullptr) { return EMessageSeverity::Warning; } } return EMessageSeverity::Info; }), false, SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 4.0f) [ SNew(STextBlock) .Text(LOCTEXT("MissingPreviewMesh", "Please choose a preview mesh!")) .TextStyle(FAppStyle::Get(), "AnimViewport.MessageText") .Visibility_Lambda([this]() { if(const FControlRigAssetInterfacePtr Blueprint = GetControlRigAssetInterface()) { if(Blueprint->GetPreviewMesh()) { return EVisibility::Collapsed; } } return EVisibility::Visible; }) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 4.0f) [ SNew(SObjectPropertyEntryBox) .ObjectPath_Lambda([this]() { if(const FControlRigAssetInterfacePtr Blueprint = GetControlRigAssetInterface()) { if(const USkeletalMesh* PreviewMesh = Blueprint->GetPreviewMesh()) { return PreviewMesh->GetPathName(); } } return FString(); }) .AllowedClass(USkeletalMesh::StaticClass()) .OnObjectChanged_Lambda([this](const FAssetData& InAssetData) { if(const FControlRigAssetInterfacePtr Blueprint = GetControlRigAssetInterface()) { if(USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(InAssetData.GetAsset())) { const TSharedRef<IPersonaPreviewScene> CurrentPreviewScene = GetPersonaToolkit()->GetPreviewScene(); CurrentPreviewScene->SetPreviewMesh(SkeletalMesh); } } }) .AllowCreate(false) .AllowClear(false) .DisplayUseSelected(false) .DisplayBrowse(false) .NewAssetFactories(TArray<UFactory*>()) ], ChangePreviewMeshNotificationOptions )
2908 Объявляет — FPersonaViewportNotificationOptions ChangeShapeTransformNotificationOptions;
2909 Записывает в ChangeShapeTransformNotificationOptions.OnGetVisibility значение TAttribute<EVisibility>::Create(GetChangingShapeTransformTextVisibility)
2910 Записывает в ChangeShapeTransformNotificationOptions.OnGetBrushOverride значение TAttribute<const FSlateBrush*>(FControlRigEditorStyle::Get().GetBrush("ControlRig.Viewport.Notification.ChangeShapeTransform"))
2913 Вызывает InViewport->AddNotification(EMessageSeverity::Type::Info, false, SNew(SHorizontalBox) .Visibility_Lambda(GetChangingShapeTransformTextVisibility) +SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(4.0f, 4.0f) [ SNew(SHorizontalBox) .ToolTipText_Lambda(GetChangingShapeTransformText) +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text_Lambda(GetChangingShapeTransformText) .TextStyle(FAppStyle::Get(), "AnimViewport.MessageText") ] ], ChangeShapeTransformNotificationOptions )
2935 Вызывает UE::ControlRigEditor::PopulateControlRigViewportToolbarControlRigSubmenu()
2937 Объявляет — auto GetBorderColorAndOpacity = [this]() { FLinearColor Color = FLinearColor::Transparent; const TArray<FName> EventQueue = GetEventQueue(); if(EventQueue == ConstructionEventQueue) { Color = UControlRigEditorSettings::Get()->ConstructionEventBorderColor; } if(EventQueue == BackwardsSolveEventQueue) { Color = UControlRigEditorSettings::Get()->BackwardsSolveBorderColor; } if(EventQueue == BackwardsAndForwardsSolveEventQueue) { Color = UControlRigEditorSettings::Get()->BackwardsAndForwardsBorderColor; } return Color; };
2956 Объявляет — auto GetBorderVisibility = [this]() { EVisibility Visibility = EVisibility::Collapsed; if (GetEventQueueComboValue() != 0) { Visibility = EVisibility::HitTestInvisible; } return Visibility; };
2966 Вызывает InViewport->AddOverlayWidget( SNew(SBorder) .BorderImage(FControlRigEditorStyle::Get().GetBrush( "ControlRig.Viewport.Border")) .BorderBackgroundColor_Lambda(GetBorderColorAndOpacity) .Visibility_Lambda(GetBorderVisibility) .Padding(0.0f) .ShowEffectWhenDisabled(false) )
2975 Если (CVarShowSchematicPanelOverlay->GetBool())
2977   Если (FControlRigAssetInterfacePtr Blueprint = GetControlRigAssetInterface())
2979     Если (Blueprint->IsModularRig())
2981       Записывает в SchematicViewport значение SNew(SSchematicGraphPanel) .GraphDataModel(SchematicModel) .IsOverlay(true) .PaddingLeft(30) .PaddingRight(30) .PaddingTop(60) .PaddingBottom(60) .PaddingInterNode(5) .Visibility(SharedRef(), &FControlRigBaseEditor::GetSchematicOverlayVisibility)
2991       Вызывает InViewport->AddOverlayWidget(SchematicViewport.ToSharedRef())
2996 Вызывает InViewport->GetKeyDownDelegate().BindLambda([&](const FGeometry& MyGeometry, const FKeyEvent& InKeyEvent) -> FReply { if (OnKeyDownDelegate.IsBound()) { FReply Reply = OnKeyDownDelegate.Execute(MyGeometry, InKeyEvent); if(Reply.IsEventHandled()) { return Reply; } } if(GetToolkitCommands()->ProcessCommandBindings(InKeyEvent.GetKey(), InKeyEvent.GetModifierKeys(), false)) { return FReply::Handled(); } return FReply::Unhandled(); })
3013 Объявляет — FEditorViewportClient& ViewportClient = InViewport->GetViewportClient();
3014 Если (FAnimationViewportClient* AnimViewportClient = static_cast<FAnimationViewportClient*>(&ViewportClient))
3017   Объявляет — TWeakPtr<FControlRigBaseEditor> WeakThis = SharedRef();
3018   Вызывает AnimViewportClient->OnSetBoneSize.BindLambda([WeakThis](float InBoneSize) { if (TSharedPtr<FControlRigBaseEditor> PinnedThis = WeakThis.Pin()) { if (FControlRigAssetInterfacePtr RigBlueprint = PinnedThis->GetControlRigAssetInterface()) { RigBlueprint->Modify(); RigBlueprint->GetDebugBoneRadius() = InBoneSize; } } })
3030   Вызывает AnimViewportClient->OnGetBoneSize.BindLambda([WeakThis]() -> float { if (TSharedPtr<FControlRigBaseEditor> PinnedThis = WeakThis.Pin()) { if (FControlRigAssetInterfacePtr RigBlueprint = PinnedThis->GetControlRigAssetInterface()) { return RigBlueprint->GetDebugBoneRadius(); } } return 1.0f; })
```

<a id="sym-47489"></a>

## FControlRigBaseEditor::HandleViewportCreated::__anon01d72d0b2702

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 2444 · function

```
FControlRigBaseEditor::HandleViewportCreated::__anon01d72d0b2702()
```

Лямбда AST · строки 2444–2463

```
2443 Захват лямбды — [this]
2445 Если (FRigVMEditorAssetInterfacePtr Blueprint = GetRigVMAssetInterface())
2447   Выбор ветви — switch (Blueprint->GetAssetStatus())
2449     Ветка RVMA_UpToDate
2450     Ветка RVMA_UpToDateWithWarnings
2452       Выходит из ближайшего цикла или switch — break;
2453     Ветка RVMA_Dirty
2454       Возвращает LOCTEXT("ControlRigBP_Dirty", "Preview out of date")
2455     Ветка RVMA_Error
2456       Возвращает LOCTEXT("ControlRigBP_CompileError", "Compile Error")
2457     Ветка default
2458       Возвращает LOCTEXT("ControlRigBP_UnknownStatus", "Unknown Status")
2462 Возвращает FText::GetEmpty()
```

<a id="sym-47490"></a>

## FControlRigBaseEditor::HandleViewportCreated::__anon01d72d0b2802

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 2466 · function

```
FControlRigBaseEditor::HandleViewportCreated::__anon01d72d0b2802()
```

Лямбда AST · строки 2466–2481

```
2465 Захват лямбды — [this]
2467 Если (const FControlRigAssetInterfacePtr Blueprint = GetControlRigAssetInterface())
2469   Если (Blueprint->IsModularRig())
2471     Если (Blueprint->GetPreviewMesh() == nullptr)
2473       Возвращает EVisibility::Collapsed
2476   Объявляет — const bool bUpToDate = (Blueprint->GetRigVMAssetInterface()->GetAssetStatus() == RVMA_UpToDate) || (Blueprint->GetRigVMAssetInterface()->GetAssetStatus() == RVMA_UpToDateWithWarnings);
2477   Возвращает bUpToDate ? EVisibility::Collapsed : EVisibility::Visible
2480 Возвращает EVisibility::Collapsed
```

<a id="sym-47491"></a>

## FControlRigBaseEditor::HandleViewportCreated::__anon01d72d0b2902

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 2484 · function

```
FControlRigBaseEditor::HandleViewportCreated::__anon01d72d0b2902()
```

Лямбда AST · строки 2484–2490

```
2483 Захват лямбды — [this]
2485 Если (const FControlRigAssetInterfacePtr Blueprint = GetControlRigAssetInterface())
2487   Возвращает (Blueprint->GetRigVMAssetInterface()->GetAssetStatus() == RVMA_Dirty) ? EVisibility::Visible : EVisibility::Collapsed
2489 Возвращает EVisibility::Collapsed
```

<a id="sym-47492"></a>

## FControlRigBaseEditor::HandleViewportCreated::__anon01d72d0b2a02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 2493 · function

```
FControlRigBaseEditor::HandleViewportCreated::__anon01d72d0b2a02()
```

Лямбда AST · строки 2493–2503

```
2492 Захват лямбды — [this]
2494 Если (FRigVMEditorAssetInterfacePtr Blueprint = GetRigVMAssetInterface())
2496   Если (!Blueprint->IsUpToDate())
2498     Вызывает Compile()
2502 Возвращает FReply::Handled()
```

<a id="sym-47493"></a>

## FControlRigBaseEditor::HandleViewportCreated::__anon01d72d0b2b02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 2506 · function

```
FControlRigBaseEditor::HandleViewportCreated::__anon01d72d0b2b02()
```

Лямбда AST · строки 2506–2513

```
2505 Захват лямбды — [this]
2507 Если (FRigVMEditorAssetInterfacePtr Blueprint = GetRigVMAssetInterface())
2509   Возвращает (Blueprint->GetAssetStatus() == RVMA_Error) ? EMessageSeverity::Error : EMessageSeverity::Warning
2512 Возвращает EMessageSeverity::Warning
```

<a id="sym-47494"></a>

## FControlRigBaseEditor::HandleViewportCreated::__anon01d72d0b2c02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 2516 · function

```
FControlRigBaseEditor::HandleViewportCreated::__anon01d72d0b2c02()
```

Лямбда AST · строки 2516–2523

```
2515 Захват лямбды — [this]
2517 Если (FRigVMEditorAssetInterfacePtr Blueprint = GetRigVMAssetInterface())
2519   Возвращает (Blueprint->GetAssetStatus() == RVMA_Error) ? FEditorFontGlyphs::Exclamation_Triangle : FEditorFontGlyphs::Eye
2522 Возвращает FEditorFontGlyphs::Eye
```

<a id="sym-47495"></a>

## FControlRigBaseEditor::HandleViewportCreated::__anon01d72d0b2d02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 2526 · function

```
FControlRigBaseEditor::HandleViewportCreated::__anon01d72d0b2d02()
```

Лямбда AST · строки 2526–2540

```
2525 Захват лямбды — [this]
2527 Если (FControlRigEditMode* EditMode = GetEditMode())
2529   Объявляет — FText HotKeyText = EditMode->GetToggleControlShapeTransformEditHotKey();
2531   Если (!HotKeyText.IsEmpty())
2533     Объявляет — FFormatNamedArguments Args;
2534     Вызывает Args.Add(TEXT("HotKey"), HotKeyText)
2535     Возвращает FText::Format(LOCTEXT("ControlRigBPViewportShapeTransformEditNotificationPress", "Currently Manipulating Shape Transform - Press {HotKey} to Exit"), Args)
2539 Возвращает LOCTEXT("ControlRigBPViewportShapeTransformEditNotificationAssign", "Currently Manipulating Shape Transform - Assign a Hotkey and Use It to Exit")
```

<a id="sym-47496"></a>

## FControlRigBaseEditor::HandleViewportCreated::__anon01d72d0b2e02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 2543 · function

```
FControlRigBaseEditor::HandleViewportCreated::__anon01d72d0b2e02()
```

Лямбда AST · строки 2543–2549

```
2542 Захват лямбды — [this]
2544 Если (FControlRigEditMode* EditMode = GetEditMode())
2546   Возвращает EditMode->bIsChangingControlShapeTransform ? EVisibility::Visible : EVisibility::Collapsed
2548 Возвращает EVisibility::Collapsed
```

<a id="sym-47497"></a>

## FControlRigBaseEditor::HandleViewportCreated::__anon01d72d0b2f02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 2584 · function

```
FControlRigBaseEditor::HandleViewportCreated::__anon01d72d0b2f02(TSharedPtr<FString> Item)
```

Лямбда AST · строки 2584–2592

```
2583 Захват лямбды — [this]
2585 Возвращает SNew(SBox) .MaxDesiredWidth(600.0f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "AnimViewport.MessageText") .Text(FText::FromString(*Item)) ]
```

<a id="sym-47498"></a>

## FControlRigBaseEditor::HandleViewportCreated::__anon01d72d0b3002

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 2704 · function

```
FControlRigBaseEditor::HandleViewportCreated::__anon01d72d0b3002()
```

Лямбда AST · строки 2704–2707

```
2703 Захват лямбды — [this]
2705 Вызывает OnPreviewingNodeJumpTo()
2706 Возвращает FReply::Handled()
```

<a id="sym-47499"></a>

## FControlRigBaseEditor::HandleViewportCreated::__anon01d72d0b3102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 2723 · function

```
FControlRigBaseEditor::HandleViewportCreated::__anon01d72d0b3102()
```

Лямбда AST · строки 2723–2726

```
2722 Захват лямбды — [this]
2724 Вызывает OnPreviewingNodeCancel()
2725 Возвращает FReply::Handled()
```

<a id="sym-47500"></a>

## FControlRigBaseEditor::HandleViewportCreated::__anon01d72d0b3202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 2839 · function

```
FControlRigBaseEditor::HandleViewportCreated::__anon01d72d0b3202()
```

Лямбда AST · строки 2839–2848

```
2838 Захват лямбды — [this]
2840 Если (const FControlRigAssetInterfacePtr Blueprint = GetControlRigAssetInterface())
2842   Если (Blueprint->GetPreviewMesh() == nullptr)
2844     Возвращает EMessageSeverity::Warning
2847 Возвращает EMessageSeverity::Info
```

<a id="sym-47501"></a>

## FControlRigBaseEditor::HandleViewportCreated::__anon01d72d0b3302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 2860 · function

```
FControlRigBaseEditor::HandleViewportCreated::__anon01d72d0b3302()
```

Лямбда AST · строки 2860–2869

```
2859 Захват лямбды — [this]
2861 Если (const FControlRigAssetInterfacePtr Blueprint = GetControlRigAssetInterface())
2863   Если (Blueprint->GetPreviewMesh())
2865     Возвращает EVisibility::Collapsed
2868 Возвращает EVisibility::Visible
```

<a id="sym-47502"></a>

## FControlRigBaseEditor::HandleViewportCreated::__anon01d72d0b3402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 2877 · function

```
FControlRigBaseEditor::HandleViewportCreated::__anon01d72d0b3402()
```

Лямбда AST · строки 2877–2886

```
2876 Захват лямбды — [this]
2878 Если (const FControlRigAssetInterfacePtr Blueprint = GetControlRigAssetInterface())
2880   Если (const USkeletalMesh* PreviewMesh = Blueprint->GetPreviewMesh())
2882     Возвращает PreviewMesh->GetPathName()
2885 Возвращает FString()
```

<a id="sym-47503"></a>

## FControlRigBaseEditor::HandleViewportCreated::__anon01d72d0b3502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 2889 · function

```
FControlRigBaseEditor::HandleViewportCreated::__anon01d72d0b3502(const FAssetData& InAssetData)
```

Лямбда AST · строки 2889–2898

```
2888 Захват лямбды — [this]
2890 Если (const FControlRigAssetInterfacePtr Blueprint = GetControlRigAssetInterface())
2892   Если (USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(InAssetData.GetAsset()))
2894     Объявляет — const TSharedRef<IPersonaPreviewScene> CurrentPreviewScene = GetPersonaToolkit()->GetPreviewScene();
2895     Вызывает CurrentPreviewScene->SetPreviewMesh(SkeletalMesh)
```

<a id="sym-47504"></a>

## FControlRigBaseEditor::HandleViewportCreated::__anon01d72d0b3602

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 2938 · function

```
FControlRigBaseEditor::HandleViewportCreated::__anon01d72d0b3602()
```

Лямбда AST · строки 2938–2954

```
2937 Захват лямбды — [this]
2939 Объявляет — FLinearColor Color = FLinearColor::Transparent;
2940 Объявляет — const TArray<FName> EventQueue = GetEventQueue();
2941 Если (EventQueue == ConstructionEventQueue)
2943   Записывает в Color значение UControlRigEditorSettings::Get()->ConstructionEventBorderColor
2945 Если (EventQueue == BackwardsSolveEventQueue)
2947   Записывает в Color значение UControlRigEditorSettings::Get()->BackwardsSolveBorderColor
2949 Если (EventQueue == BackwardsAndForwardsSolveEventQueue)
2951   Записывает в Color значение UControlRigEditorSettings::Get()->BackwardsAndForwardsBorderColor
2953 Возвращает Color
```

<a id="sym-47505"></a>

## FControlRigBaseEditor::HandleViewportCreated::__anon01d72d0b3702

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 2957 · function

```
FControlRigBaseEditor::HandleViewportCreated::__anon01d72d0b3702()
```

Лямбда AST · строки 2957–2964

```
2956 Захват лямбды — [this]
2958 Объявляет — EVisibility Visibility = EVisibility::Collapsed;
2959 Если (GetEventQueueComboValue() != 0)
2961   Записывает в Visibility значение EVisibility::HitTestInvisible
2963 Возвращает Visibility
```

<a id="sym-47506"></a>

## FControlRigBaseEditor::HandleViewportCreated::__anon01d72d0b3802

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 2996 · function

```
FReply FControlRigBaseEditor::HandleViewportCreated::__anon01d72d0b3802(const FGeometry& MyGeometry, const FKeyEvent& InKeyEvent)
```

Лямбда AST · строки 2996–3010

```
2996 Захват лямбды — [&]
2997 Если (OnKeyDownDelegate.IsBound())
2999   Объявляет — FReply Reply = OnKeyDownDelegate.Execute(MyGeometry, InKeyEvent);
3000   Если (Reply.IsEventHandled())
3002     Возвращает Reply
3005 Если (GetToolkitCommands()->ProcessCommandBindings(InKeyEvent.GetKey(), InKeyEvent.GetModifierKeys(), false))
3007   Возвращает FReply::Handled()
3009 Возвращает FReply::Unhandled()
```

<a id="sym-47507"></a>

## FControlRigBaseEditor::HandleViewportCreated::__anon01d72d0b3902

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3019 · function

```
FControlRigBaseEditor::HandleViewportCreated::__anon01d72d0b3902(float InBoneSize)
```

Лямбда AST · строки 3019–3028

```
3018 Захват лямбды — [WeakThis]
3020 Если (TSharedPtr<FControlRigBaseEditor> PinnedThis = WeakThis.Pin())
3022   Если (FControlRigAssetInterfacePtr RigBlueprint = PinnedThis->GetControlRigAssetInterface())
3024     Вызывает RigBlueprint->Modify()
3025     Записывает в RigBlueprint->GetDebugBoneRadius() значение InBoneSize
```

<a id="sym-47508"></a>

## FControlRigBaseEditor::HandleViewportCreated::__anon01d72d0b3a02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3031 · function

```
float FControlRigBaseEditor::HandleViewportCreated::__anon01d72d0b3a02()
```

Лямбда AST · строки 3031–3041

```
3030 Захват лямбды — [WeakThis]
3032 Если (TSharedPtr<FControlRigBaseEditor> PinnedThis = WeakThis.Pin())
3034   Если (FControlRigAssetInterfacePtr RigBlueprint = PinnedThis->GetControlRigAssetInterface())
3036     Возвращает RigBlueprint->GetDebugBoneRadius()
3040 Возвращает 1.0f
```

<a id="sym-47509"></a>

## FControlRigBaseEditor::SetNextSolveMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3045 · function

```
void FControlRigBaseEditor::SetNextSolveMode()
```

Передаёт управление SetNextEventQueue без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3045–3049

```
3048 Вызывает SetNextEventQueue()
```

<a id="sym-47510"></a>

## FControlRigBaseEditor::SetNextEventQueue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3051 · function

```
void FControlRigBaseEditor::SetNextEventQueue()
```

AST · строки 3051–3072

```
3053 Объявляет — const TArray<FName> EventQueue = GetEventQueue();
3055 Объявляет — constexpr bool bCompile = false;
3056 Если (EventQueue == ConstructionEventQueue)
3058   Вызывает SetEventQueueSuper(ForwardsSolveEventQueue, bCompile)
3060 Если (EventQueue == ForwardsSolveEventQueue)
3062   Вызывает SetEventQueueSuper(BackwardsSolveEventQueue, bCompile)
3064 Если (EventQueue == BackwardsSolveEventQueue)
3066   Вызывает SetEventQueueSuper(BackwardsAndForwardsSolveEventQueue, bCompile)
3068 Если (EventQueue == BackwardsAndForwardsSolveEventQueue)
3070   Вызывает SetEventQueueSuper(ConstructionEventQueue, bCompile)
```

<a id="sym-47511"></a>

## FControlRigBaseEditor::SetPriorEventQueue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3074 · function

```
void FControlRigBaseEditor::SetPriorEventQueue()
```

AST · строки 3074–3083

```
3076 Объявляет — const TArray<FName> PriorEventQueue = GetLastEventQueue();
3078 Если (!PriorEventQueue.IsEmpty())
3080   Объявляет — constexpr bool bCompile = false;
3081   Вызывает SetEventQueueSuper(PriorEventQueue, bCompile)
```

<a id="sym-47512"></a>

## FControlRigBaseEditor::ToggleForwardsSolveAndConstruction

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3085 · function

```
void FControlRigBaseEditor::ToggleForwardsSolveAndConstruction()
```

AST · строки 3085–3098

```
3087 Объявляет — const TArray<FName> EventQueue = GetEventQueue();
3089 Объявляет — constexpr bool bCompile = false;
3090 Если (EventQueue == ForwardsSolveEventQueue)
3092   Вызывает SetEventQueueSuper(ConstructionEventQueue, bCompile)
3094 Иначе
3096   Вызывает SetEventQueueSuper(ForwardsSolveEventQueue, bCompile)
```

<a id="sym-47513"></a>

## FControlRigBaseEditor::HandleToggleControlVisibility

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3100 · function

```
void FControlRigBaseEditor::HandleToggleControlVisibility()
```

AST · строки 3100–3106

```
3102 Если (FControlRigEditMode* EditMode = GetEditMode())
3104   Вызывает EditMode->ToggleDisplayControlsEnabled()
```

<a id="sym-47514"></a>

## FControlRigBaseEditor::AreControlsVisible

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3108 · function

```
bool FControlRigBaseEditor::AreControlsVisible() const
```

AST · строки 3108–3115

```
3110 Если (FControlRigEditMode* EditMode = GetEditMode())
3112   Возвращает EditMode->IsDisplayControlsEnabled()
3114 Возвращает false
```

<a id="sym-47515"></a>

## FControlRigBaseEditor::HandleToggleControlsAsOverlay

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3117 · function

```
void FControlRigBaseEditor::HandleToggleControlsAsOverlay()
```

AST · строки 3117–3123

```
3119 Если (FControlRigEditMode* EditMode = GetEditMode())
3121   Вызывает EditMode->ToggleControlsAsOverlay()
```

<a id="sym-47516"></a>

## FControlRigBaseEditor::AreControlsAsOverlay

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3125 · function

```
bool FControlRigBaseEditor::AreControlsAsOverlay() const
```

AST · строки 3125–3132

```
3127 Если (FControlRigEditMode* EditMode = GetEditMode())
3129   Возвращает EditMode->IsControlsAsOverlayEnabled()
3131 Возвращает false
```

<a id="sym-47517"></a>

## FControlRigBaseEditor::HandleToggleSchematicViewport

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3134 · function

```
void FControlRigBaseEditor::HandleToggleSchematicViewport()
```

AST · строки 3134–3142

```
3136 Если (SchematicViewport.IsValid())
3138   Вызывает SchematicModel->UpdateControlRigContent()
3139   Записывает в UControlRigEditorSettings::Get()->bShowSchematicViewInModularRig значение !UControlRigEditorSettings::Get()->bShowSchematicViewInModularRig
3140   Вызывает UControlRigEditorSettings::Get()->SaveConfig()
```

<a id="sym-47518"></a>

## FControlRigBaseEditor::IsSchematicViewportActive

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3144 · function

```
bool FControlRigBaseEditor::IsSchematicViewportActive() const
```

AST · строки 3144–3151

```
3146 Если (SchematicViewport.IsValid())
3148   Возвращает SchematicViewport->GetVisibility() != EVisibility::Hidden
3150 Возвращает false
```

<a id="sym-47519"></a>

## FControlRigBaseEditor::HandleToggleSchematicViewportShowEmptySocketsOnly

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3153 · function

```
void FControlRigBaseEditor::HandleToggleSchematicViewportShowEmptySocketsOnly()
```

AST · строки 3153–3162

```
3155 Если (SchematicViewport.IsValid())
3157   Записывает в UControlRigEditorSettings::Get()->bSchematicViewportShowEmptySocketsOnly значение !UControlRigEditorSettings::Get()->bSchematicViewportShowEmptySocketsOnly
3158   Вызывает UControlRigEditorSettings::Get()->SaveConfig()
3160   Вызывает SchematicModel->UpdateControlRigContent()
```

<a id="sym-47520"></a>

## FControlRigBaseEditor::IsSchematicViewportShowEmptySocketsOnlyActive

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3164 · function

```
bool FControlRigBaseEditor::IsSchematicViewportShowEmptySocketsOnlyActive() const
```

AST · строки 3164–3169

```
3166 Возвращает IsSchematicViewportActive() && UControlRigEditorSettings::Get()->bSchematicViewportShowEmptySocketsOnly
```

<a id="sym-47521"></a>

## FControlRigBaseEditor::HandleToggleCompileResetsEventQueue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3171 · function

```
void FControlRigBaseEditor::HandleToggleCompileResetsEventQueue()
```

AST · строки 3171–3177

```
3173 Объявляет — UControlRigEditorSettings* EditorSettings = GetMutableDefault<UControlRigEditorSettings>();
3174 Записывает в EditorSettings->bCompileResetsEventQueue значение !EditorSettings->bCompileResetsEventQueue
3176 Вызывает EditorSettings->SaveConfig()
```

<a id="sym-47522"></a>

## FControlRigBaseEditor::IsToggleCompileResetsEventQueueActive

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3179 · function

```
bool FControlRigBaseEditor::IsToggleCompileResetsEventQueueActive() const
```

AST · строки 3179–3182

```
3181 Возвращает UControlRigEditorSettings::Get()->bCompileResetsEventQueue
```

<a id="sym-47523"></a>

## FControlRigBaseEditor::GetSchematicOverlayVisibility

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3184 · function

```
EVisibility FControlRigBaseEditor::GetSchematicOverlayVisibility() const
```

AST · строки 3184–3203

```
3186 Если (!UControlRigEditorSettings::Get()->bShowSchematicViewInModularRig)
3188   Возвращает EVisibility::Hidden
3191 Если (const URigHierarchy* Hierarchy = GetHierarchyBeingDebugged())
3193   Объявляет — TArray<const FRigBaseElement*> SelectedElements = Hierarchy->GetSelectedElements();
3194   Если (SelectedElements.ContainsByPredicate([](const FRigBaseElement* InSelectedElement) -> bool { return InSelectedElement->IsA<FRigControlElement>(); }))
3199     Возвращает EVisibility::Hidden
3202 Возвращает EVisibility::SelfHitTestInvisible
```

<a id="sym-47524"></a>

## FControlRigBaseEditor::GetSchematicOverlayVisibility::__anon01d72d0b3b02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3195 · function

```
bool FControlRigBaseEditor::GetSchematicOverlayVisibility::__anon01d72d0b3b02(const FRigBaseElement* InSelectedElement)
```

Лямбда AST · строки 3195–3197

```
3194 Захват лямбды — []
3196 Возвращает InSelectedElement->IsA<FRigControlElement>()
```

<a id="sym-47525"></a>

## FControlRigBaseEditor::IsRunningForwardSolve

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3205 · function

```
bool FControlRigBaseEditor::IsRunningForwardSolve() const
```

AST · строки 3205–3208

```
3207 Возвращает GetEventQueue() == ForwardsSolveEventQueue
```

<a id="sym-47526"></a>

## FControlRigBaseEditor::OnRunGraphOnceToggledImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3210 · function

```
void FControlRigBaseEditor::OnRunGraphOnceToggledImpl(bool bRunGraphOnceEnabled)
```

AST · строки 3210–3223

```
3212 Если (UControlRig* ControlRig = GetControlRig())
3214   Если (bRunGraphOnceEnabled)
3216     Вызывает ControlRig->SetEvaluationsLeft(1)
3218   Иначе
3220     Вызывает ControlRig->ResetEvaluationsLeft()
```

<a id="sym-47527"></a>

## FControlRigBaseEditor::GetToolbarDrawAxesOnSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3225 · function

```
bool FControlRigBaseEditor::GetToolbarDrawAxesOnSelection() const
```

AST · строки 3225–3232

```
3227 Если (const UControlRigEditorSettings* Settings = GetDefault<UControlRigEditorSettings>())
3229   Возвращает Settings->bDisplayAxesOnSelection
3231 Возвращает false
```

<a id="sym-47528"></a>

## FControlRigBaseEditor::HandleToggleToolbarDrawAxesOnSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3234 · function

```
void FControlRigBaseEditor::HandleToggleToolbarDrawAxesOnSelection()
```

AST · строки 3234–3241

```
3236 Если (UControlRigEditorSettings* Settings = GetMutableDefault<UControlRigEditorSettings>())
3238   Записывает в Settings->bDisplayAxesOnSelection значение !Settings->bDisplayAxesOnSelection
3239   Вызывает Settings->SaveConfig()
```

<a id="sym-47529"></a>

## FControlRigBaseEditor::IsToolbarDrawNullsEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3243 · function

```
bool FControlRigBaseEditor::IsToolbarDrawNullsEnabled() const
```

AST · строки 3243–3253

```
3245 Если (const UControlRig* ControlRig = GetControlRig())
3247   Если (!ControlRig->IsConstructionModeEnabled())
3249     Возвращает true
3252 Возвращает false
```

<a id="sym-47530"></a>

## FControlRigBaseEditor::GetToolbarDrawNulls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3255 · function

```
bool FControlRigBaseEditor::GetToolbarDrawNulls() const
```

AST · строки 3255–3259

```
3257 Объявляет — const FControlRigEditMode* EditMode = GetEditMode();
3258 Возвращает EditMode ? EditMode->IsDisplayNullsEnabled() : false
```

<a id="sym-47531"></a>

## FControlRigBaseEditor::HandleToggleToolbarDrawNulls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3261 · function

```
void FControlRigBaseEditor::HandleToggleToolbarDrawNulls()
```

AST · строки 3261–3267

```
3263 Если (FControlRigEditMode* EditMode = GetEditMode())
3265   Вызывает EditMode->ToggleDisplayNulls()
```

<a id="sym-47532"></a>

## FControlRigBaseEditor::IsToolbarDrawSocketsEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3269 · function

```
bool FControlRigBaseEditor::IsToolbarDrawSocketsEnabled() const
```

AST · строки 3269–3279

```
3271 Если (const UControlRig* ControlRig = GetControlRig())
3273   Если (!ControlRig->IsConstructionModeEnabled())
3275     Возвращает true
3278 Возвращает false
```

<a id="sym-47533"></a>

## FControlRigBaseEditor::GetToolbarDrawSockets

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3281 · function

```
bool FControlRigBaseEditor::GetToolbarDrawSockets() const
```

AST · строки 3281–3285

```
3283 Объявляет — const FControlRigEditMode* EditMode = GetEditMode();
3284 Возвращает EditMode ? EditMode->IsDisplaySocketsEnabled() : false
```

<a id="sym-47534"></a>

## FControlRigBaseEditor::HandleToggleToolbarDrawSockets

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3287 · function

```
void FControlRigBaseEditor::HandleToggleToolbarDrawSockets()
```

AST · строки 3287–3293

```
3289 Если (FControlRigEditMode* EditMode = GetEditMode())
3291   Вызывает EditMode->ToggleDisplaySockets()
```

<a id="sym-47535"></a>

## FControlRigBaseEditor::IsConstructionModeEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3295 · function

```
bool FControlRigBaseEditor::IsConstructionModeEnabled() const
```

AST · строки 3295–3298

```
3297 Возвращает GetEventQueue() == ConstructionEventQueue
```

<a id="sym-47536"></a>

## FControlRigBaseEditor::IsDebuggingExternalControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3300 · function

```
bool FControlRigBaseEditor::IsDebuggingExternalControlRig(const UControlRig * InControlRig) const
```

AST · строки 3300–3310

```
3302 Если (InControlRig == nullptr)
3304   Если (const FControlRigAssetInterfacePtr ControlRigBlueprint = GetControlRigAssetInterface())
3306     Записывает в InControlRig значение Cast<UControlRig>(ControlRigBlueprint->GetObjectBeingDebugged())
3309 Возвращает InControlRig != GetControlRig()
```

<a id="sym-47537"></a>

## FControlRigBaseEditor::ShouldExecuteControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3312 · function

```
bool FControlRigBaseEditor::ShouldExecuteControlRig(const UControlRig * InControlRig) const
```

AST · строки 3312–3315

```
3314 Возвращает (!IsDebuggingExternalControlRig(InControlRig)) && bExecutionControlRig
```

<a id="sym-47538"></a>

## FControlRigBaseEditor::HandlePreviewSceneCreated

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3317 · function

```
void FControlRigBaseEditor::HandlePreviewSceneCreated(const TSharedRef<IPersonaPreviewScene> & InPersonaPreviewScene)
```

AST с фрагментами · строки 3317–3389

```
3319 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
3322 Объявляет — static const TCHAR* GroundAssetPath = TEXT("/Engine/MapTemplates/SM_Template_Map_Floor.SM_Template_Map_Floor");
3323 Если (UStaticMesh* FloorMesh = Cast<UStaticMesh>(StaticLoadObject(UStaticMesh::StaticClass(), NULL, GroundAssetPath, NULL, LOAD_None, NULL)))
3325   Объявляет — UMaterial* DefaultMaterial = UMaterial::GetDefaultMaterial(MD_Surface);
3326   Вызывает ensureMsgf(DefaultMaterial, TEXT("Control Rig editor default material can not be created"))
3329   Объявляет — AStaticMeshActor* GroundActor = InPersonaPreviewScene->GetWorld()->SpawnActor<AStaticMeshActor>(AStaticMeshActor::StaticClass(), FTransform::Identity);
3330   Вызывает GroundActor->SetFlags(RF_Transient)
3331   Вызывает GroundActor->GetStaticMeshComponent()->SetStaticMesh(FloorMesh)
3332   Если (DefaultMaterial)
3334     Вызывает GroundActor->GetStaticMeshComponent()->SetMaterial(0, DefaultMaterial)
3336   Вызывает GroundActor->SetMobility(EComponentMobility::Static)
3337   Вызывает GroundActor->GetStaticMeshComponent()->SetCollisionEnabled(ECollisionEnabled::QueryAndPhysics)
3338   Вызывает GroundActor->GetStaticMeshComponent()->SetCollisionProfileName(UCollisionProfile::BlockAll_ProfileName)
3339   Записывает в GroundActor->GetStaticMeshComponent()->bSelectable значение false
3341   Вызывает GroundActor->GetStaticMeshComponent()->SetVisibility(false)
3343   Записывает в WeakGroundActorPtr значение GroundActor
3345 Иначе
3347   Вызывает UE_LOGF(LogControlRig, Error, "Control Rig editor ground asset not found :%ls", GroundAssetPath)
3351 Если (FWorldContext* WorldContext = GEngine->GetWorldContextFromWorld(InPersonaPreviewScene->GetWorld()))
3353   Объявляет — static constexpr TCHAR Format[] = TEXT("ControlRigEditor (%s)");
3354   Записывает в WorldContext->CustomDescription значение FString::Printf(Format, *GetRigVMAssetInterface()->GetObject()->GetName())
3357 Объявляет — AAnimationEditorPreviewActor* Actor = InPersonaPreviewScene->GetWorld()->SpawnActor<AAnimationEditorPreviewActor>(AAnimationEditorPreviewActor::StaticClass(), FTransform::Identity);
3358 Вызывает Actor->SetFlags(RF_Transient)
3359 Вызывает InPersonaPreviewScene->SetActor(Actor)
3362 Объявляет — UControlRigSkeletalMeshComponent* EditorSkelComp = NewObject<UControlRigSkeletalMeshComponent>(Actor);
3363 Вызывает EditorSkelComp->SetSkeletalMesh(InPersonaPreviewScene->GetPersonaToolkit()->GetPreviewMesh())
3364 Вызывает InPersonaPreviewScene->SetPreviewMeshComponent(EditorSkelComp)
3365 Объявляет — bool bWasCreated = false;
3366 Вызывает FAnimCustomInstanceHelper::BindToSkeletalMeshComponent<UControlRigLayerInstance>(EditorSkelComp, bWasCreated)
3367 Вызывает InPersonaPreviewScene->AddComponent(EditorSkelComp, FTransform::Identity)
3370 Вызывает Actor->SetRootComponent(EditorSkelComp)
3371 Записывает в EditorSkelComp->bSelectable значение false
3372 Вызывает EditorSkelComp->MarkRenderStateDirty()
3374 Вызывает InPersonaPreviewScene->SetAllowMeshHitProxies(false)
3375 Вызывает InPersonaPreviewScene->SetAdditionalMeshesSelectable(false)
3377 Записывает в PreviewInstance значение nullptr
3378 Если (UControlRigLayerInstance* ControlRigLayerInstance = Cast<UControlRigLayerInstance>(EditorSkelComp->GetAnimInstance()))
3380   Записывает в PreviewInstance значение Cast<UAnimPreviewInstance>(ControlRigLayerInstance->GetSourceAnimInstance())
3382 Иначе
3384   Записывает в PreviewInstance значение Cast<UAnimPreviewInstance>(EditorSkelComp->GetAnimInstance())
3388 Вызывает InPersonaPreviewScene->UnregisterForUndo()
```

<a id="sym-47539"></a>

## FControlRigBaseEditor::UpdateRigVMHostImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3391 · function

```
void FControlRigBaseEditor::UpdateRigVMHostImpl()
```

AST с фрагментами · строки 3391–3471

```
3393 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
3395 Вызывает UpdateRigVMHostSuper()
3397 Объявляет — FControlRigAssetInterfacePtr Blueprint = GetControlRigAssetInterface();
3400 Объявляет — TScriptInterface<IRigVMRuntimeAssetInterface> RuntimeAsset = Blueprint->GetRuntimeAssetInterface().GetObject();
3401 Если (!RuntimeAsset)
3403   Если (UControlRigBlueprint* CRBP = Cast<UControlRigBlueprint>(Blueprint.GetObject()))
3405     Записывает в RuntimeAsset значение CRBP->GetRigVMBlueprintGeneratedClass()
3408 Если (RuntimeAsset)
3410   Объявляет — UControlRigSkeletalMeshComponent* EditorSkelComp = Cast<UControlRigSkeletalMeshComponent>(GetPersonaToolkit()->GetPreviewScene()->GetPreviewMeshComponent());
3411   Объявляет — UControlRigLayerInstance* AnimInstance = Cast<UControlRigLayerInstance>(EditorSkelComp->GetAnimInstance());
3412   Объявляет — UControlRig* ControlRig = GetControlRig();
3414   Если (AnimInstance && ControlRig)
3416     Записывает в PreviewInstance значение Cast<UAnimPreviewInstance>(AnimInstance->GetSourceAnimInstance())
3417     Записывает в ControlRig->PreviewInstance значение PreviewInstance
3419     Если (TScriptInterface<IControlRigRuntimeAssetInterface> CRRuntimeAsset = Blueprint->GetRuntimeAssetInterface())
3421       Записывает в CRRuntimeAsset->GetShapeLibraries() значение Blueprint->GetShapeLibraries()
3423     Иначе
3425       Если (UControlRig* CDO = Cast<UControlRig>(RuntimeAsset.GetObject()->GetClass()->GetDefaultObject()))
3427         Записывает в CDO->ShapeLibraries значение GetControlRigAssetInterface()->GetShapeLibraries()
3431     Вызывает CacheNameLists()
3434     Если (!ControlRig->GetObjectBinding().IsValid())
3436       Вызывает ControlRig->SetObjectBinding(MakeShared<FControlRigObjectBinding>())
3440     Вызывает AnimInstance->ResetControlRigTracks()
3441     Вызывает AnimInstance->AddControlRigTrack(0, ControlRig)
3442     Вызывает AnimInstance->UpdateControlRigTrack(0, 1.0f, FControlRigIOSettings::MakeEnabled(), bExecutionControlRig)
3443     Вызывает AnimInstance->RecalcRequiredBones()
3446     Вызывает EditorSkelComp->RebuildDebugDrawSkeleton()
3447     Если (FControlRigEditMode* EditMode = GetEditMode())
3449       Вызывает EditMode->SetObjects(ControlRig, EditorSkelComp,nullptr)
3452     Вызывает ControlRig->OnPreForwardsSolve_AnyThread().RemoveAll(this)
3453     Вызывает ControlRig->OnPostForwardsSolve_AnyThread().RemoveAll(this)
3454     Вызывает ControlRig->OnEarlyExit_AnyThread().RemoveAll(this)
3455     Вызывает ControlRig->ControlModified().RemoveAll(this)
3457     Вызывает ControlRig->OnPreForwardsSolve_AnyThread().AddSP(SharedRef(), &FControlRigBaseEditor::OnPreForwardsSolve_AnyThread)
3458     Вызывает ControlRig->OnPostForwardsSolve_AnyThread().AddSP(SharedRef(), &FControlRigBaseEditor::OnPostForwardsSolve_AnyThread)
3459     Вызывает ControlRig->OnEarlyExit_AnyThread().AddSP(SharedRef(), &FControlRigBaseEditor::OnEarlyExit_AnyThread)
3460     Вызывает ControlRig->ControlModified().AddSP(SharedRef(), &FControlRigBaseEditor::HandleOnControlModified)
3463   Если (IsModularRig() && ControlRig)
3465     Если (SchematicModel->ControlRigBlueprint.IsValid())
3467       Вызывает SchematicModel->OnSetObjectBeingDebugged(ControlRig)
```

<a id="sym-47540"></a>

## FControlRigBaseEditor::UpdateRigVMHost_PreClearOldHostImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3473 · function

```
void FControlRigBaseEditor::UpdateRigVMHost_PreClearOldHostImpl(URigVMHost * InPreviousHost)
```

AST · строки 3473–3479

```
3475 Если (ReplayStrongPtr.IsValid())
3477   Вызывает ReplayStrongPtr->StopReplay()
```

<a id="sym-47541"></a>

## FControlRigBaseEditor::CacheNameListsImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3481 · function

```
void FControlRigBaseEditor::CacheNameListsImpl()
```

AST с фрагментами · строки 3481–3509

```
3483 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
3485 Вызывает CacheNameListsSuper()
3487 Если (FControlRigAssetInterfacePtr ControlRigBP = GetControlRigAssetInterface())
3489   Объявляет — TArray<UEdGraph*> EdGraphs;
3490   Вызывает ControlRigBP->GetRigVMAssetInterface()->GetAllEdGraphs(EdGraphs)
3492   Объявляет — URigHierarchy* Hierarchy = GetHierarchyBeingDebugged();
3493   Перебор — for (UEdGraph* Graph : EdGraphs)
3495     Объявляет — UControlRigGraph* RigGraph = Cast<UControlRigGraph>(Graph);
3496     Если (RigGraph == nullptr)
3498       Переходит к следующей итерации — continue;
3501     Объявляет — const TArray<TSoftObjectPtr<UControlRigShapeLibrary>>* ShapeLibraries = &ControlRigBP->GetShapeLibraries();
3502     Если (const UControlRig* DebuggedControlRig = Hierarchy->GetTypedOuter<UControlRig>())
3504       Записывает в ShapeLibraries значение &DebuggedControlRig->GetShapeLibraries()
3506     Вызывает RigGraph->CacheNameLists(Hierarchy, &ControlRigBP->GetDrawContainer(), *ShapeLibraries)
```

<a id="sym-47542"></a>

## FControlRigBaseEditor::ComputePersonaProjectedScreenPos

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3511 · function

```
FVector2D FControlRigBaseEditor::ComputePersonaProjectedScreenPos(const FVector & InWorldPos,bool bClampToScreenRectangle)
```

AST · строки 3511–3555

```
3513 Если (PreviewViewport.IsValid())
3515   Объявляет — FEditorViewportClient& Client = PreviewViewport->GetViewportClient();
3516   Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( Client.Viewport, Client.GetScene(), Client.EngineShowFlags));
3521   Объявляет — FSceneView* SceneView = Client.CalcSceneView(&ViewFamily);
3524   Объявляет — const FMatrix& WorldToView = SceneView->ViewMatrices.GetWorldToView();
3525   Объявляет — const FMatrix& ViewToProj = SceneView->ViewMatrices.GetViewToClip();
3526   Объявляет — const float NearClippingDistance = SceneView->NearClippingDistance + SMALL_NUMBER;
3527   Объявляет — const FIntRect ViewRect = SceneView->UnconstrainedViewRect;
3530   Объявляет — FPlane P_View = WorldToView.TransformFVector4(FVector4(InWorldPos, 1.f));
3531   Если (P_View.Z <= NearClippingDistance)
3533     Записывает в P_View.Z значение NearClippingDistance
3537   Объявляет — FVector2D MinP(FLT_MAX, FLT_MAX);
3538   Объявляет — FVector2D MaxP(-FLT_MAX, -FLT_MAX);
3539   Объявляет — FVector2D ScreenPos;
3540   Объявляет — const bool bIsValid = FSceneView::ProjectWorldToScreen(P_View, ViewRect, ViewToProj, ScreenPos);
3543   Записывает в ScreenPos значение FIntPoint(FMath::FloorToInt(ScreenPos.X), FMath::FloorToInt(ScreenPos.Y))
3546   Если (bClampToScreenRectangle)
3548     Записывает в ScreenPos.X значение FMath::Clamp(ScreenPos.X, ViewRect.Min.X, ViewRect.Max.X)
3549     Записывает в ScreenPos.Y значение FMath::Clamp(ScreenPos.Y, ViewRect.Min.Y, ViewRect.Max.Y)
3552   Возвращает FVector2D(ScreenPos.X, ScreenPos.Y)
3554 Возвращает FVector2D::ZeroVector
```

<a id="sym-47543"></a>

## FControlRigBaseEditor::FindReferencesOfItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3557 · function

```
void FControlRigBaseEditor::FindReferencesOfItem(const FRigHierarchyKey & InKey)
```

AST · строки 3557–3573

```
3559 Если (InKey.IsElement())
3561   Объявляет — static constexpr TCHAR Format[] = TEXT("Type,%s,Name,%s");
3562   Объявляет — static const UEnum* TypeEnum = StaticEnum<ERigElementType>();
3563   Объявляет — const FText TypeText = TypeEnum->GetDisplayNameTextByValue((int64)InKey.GetElement().Type);
3564   Объявляет — const FString Query = FString::Printf(Format, *TypeText.ToString(), *InKey.GetName());
3565   Вызывает SummonSearchUI(true, Query, true)
3567 Если (InKey.IsComponent())
3569   Объявляет — static constexpr TCHAR Format[] = TEXT("Name,%s");
3570   Объявляет — const FString Query = FString::Printf(Format, *InKey.GetName());
3571   Вызывает SummonSearchUI(true, Query, true)
```

<a id="sym-47544"></a>

## FControlRigBaseEditor::HandlePreviewMeshChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3575 · function

```
void FControlRigBaseEditor::HandlePreviewMeshChanged(USkeletalMesh * InOldSkeletalMesh,USkeletalMesh * InNewSkeletalMesh)
```

AST · строки 3575–3767

```
3577 Вызывает RebindToSkeletalMeshComponent()
3579 Если (GetObjectsCurrentlyBeingEdited()->Num() > 0)
3581   Если (FControlRigAssetInterfacePtr ControlRigBP = GetControlRigAssetInterface())
3583     Объявляет — const bool bTransact = !GIsTransacting && IsEditorInitialized();
3584     Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("ControlRigEditor", "SetPreviewMesh", "Set Preview Mesh"), bTransact);
3586     Вызывает ControlRigBP->SetPreviewMesh(InNewSkeletalMesh)
3587     Объявляет — URigHierarchy* BPHierarchy = ControlRigBP->GetHierarchy();
3589     Объявляет — FModularRigConnections PreviousConnections;
3590     Если (IsModularRig())
3592       Записывает в PreviousConnections значение ControlRigBP->GetModularRigModel().Connections
3594       Объявляет — TGuardValue<bool> SuspendBlueprintNotifs(ControlRigBP->GetRigVMAssetInterface()->bSuspendAllNotifications, true);
3595       Если (URigHierarchyController* Controller = ControlRigBP->GetHierarchyController())
3600         Объявляет — TArray<FRigElementKey> ConnectorsAndSockets = Controller->GetHierarchy()->GetConnectorKeys();
3601         Вызывает ConnectorsAndSockets.Append(Controller->GetHierarchy()->GetSocketKeys())
3603         Объявляет — TArray<TTuple<FRigElementKey, FRigElementKey, FTransform>> ConnectorsAndSocketsToParents;
3604         Вызывает ConnectorsAndSocketsToParents.Reserve(ConnectorsAndSockets.Num())
3606         Перебор — for(const FRigElementKey& Key : ConnectorsAndSockets)
3609           Если (BPHierarchy->GetModuleFName(Key).IsNone())
3611             Объявляет — const FRigElementKey& Parent = BPHierarchy->GetDefaultParent(Key);
3612             Вызывает ConnectorsAndSocketsToParents.Emplace(Key, Parent, BPHierarchy->GetLocalTransform(Key))
3614           Операция — (void)Controller->RemoveElement(Key, bTransact, true)
3617         Объявляет — USkeleton* Skeleton = InNewSkeletalMesh ? InNewSkeletalMesh->GetSkeleton() : nullptr;
3618         Вызывает Controller->ImportBones(Skeleton, NAME_None, true, true, false, bTransact, true)
3619         Если (InNewSkeletalMesh)
3621           Вызывает Controller->ImportCurvesFromSkeletalMesh(InNewSkeletalMesh, NAME_None, false, bTransact, true)
3622           Вызывает Controller->ImportSocketsFromSkeletalMesh(InNewSkeletalMesh, NAME_None, true, true, false, bTransact, true)
3624         Иначе
3626           Вызывает Controller->ImportCurves(Skeleton, NAME_None, false, bTransact, true)
3630         Перебор — for (const TTuple<FRigElementKey, FRigElementKey, FTransform>& Tuple : ConnectorsAndSocketsToParents)
3632           Объявляет — const FRigElementKey& Key = Tuple.Get<0>();
3633           Объявляет — const FRigElementKey& Parent = Tuple.Get<1>();
3634           Объявляет — const FTransform& Transform = Tuple.Get<2>();
3636           Если (!Parent.IsValid() || BPHierarchy->Contains(Parent))
3638             Выбор ветви — switch (Key.Type)
3640               Ветка ERigElementType::Socket
3640                 Вызывает Controller->AddSocket(Key.Name, Parent, Transform, false, FLinearColor::White, FString(), bTransact)
3640                 Выходит из ближайшего цикла или switch — break;
3641               Ветка ERigElementType::Connector
3641                 Вызывает Controller->AddConnector(Key.Name, FRigConnectorSettings(), bTransact)
3641                 Выходит из ближайшего цикла или switch — break;
3647       Вызывает ControlRigBP->PropagateHierarchyFromBPToInstances()
3650     Вызывает UpdateRigVMHost()
3652     Если (UControlRig* DebuggedControlRig = Cast<UControlRig>(ControlRigBP->GetObjectBeingDebugged()))
3654       Вызывает DebuggedControlRig->GetHierarchy()->Notify(ERigHierarchyNotification::HierarchyReset, {})
3655       Вызывает DebuggedControlRig->Initialize(true)
3658     Вызывает Compile()
3660     Если (IsModularRig())
3662       Если (UControlRig* DebuggedControlRig = Cast<UControlRig>(ControlRigBP->GetObjectBeingDebugged()))
3664         Вызывает DebuggedControlRig->RequestConstruction()
3665         Вызывает DebuggedControlRig->Execute(FRigUnit_PrepareForExecution::EventName)
3667         Если (URigHierarchy* Hierarchy = DebuggedControlRig->GetHierarchy())
3669           Объявляет — FModularRigModel* Model = &ControlRigBP->GetModularRigModel();
3672           Объявляет — UModularRigController* ModularRigController = ControlRigBP->GetModularRigController();
3673           Объявляет — const bool bAutoResolve = ControlRigBP->GetModularRigSettings().bAutoResolve;
3674           Вызывает Model->ForEachModule( [&Model, Hierarchy, ModularRigController, &PreviousConnections, bAutoResolve, bTransact] (const FRigModuleReference* Module) -> bool { bool bContinueResolval; TArray<uint32> AttemptedTargets; do { bContinueResolval = false; const TArray<const FRigConnectorElement*> Connectors = Module->FindConnectors(Hierarchy); TArray<FRigElementKey> PrimaryConnectors, SecondaryConnectors, OptionalConnectors; for(const FRigConnectorElement* ExistingConnector : Connectors) { if(ExistingConnector->IsPrimary()) { PrimaryConnectors.Add(ExistingConnector->GetKey()); } else if(ExistingConnector->IsOptional()) { OptionalConnectors.Add(ExistingConnector->GetKey()); } else { SecondaryConnectors.Add(ExistingConnector->GetKey()); } } TArray<FRigElementKey> ConnectorKeys; ConnectorKeys.Append(PrimaryConnectors); ConnectorKeys.Append(SecondaryConnectors); ConnectorKeys.Append(OptionalConnectors); for(const FRigElementKey& ConnectorKey : ConnectorKeys) { const bool bIsPrimary = ConnectorKey == ConnectorKeys[0]; const bool bIsSecondary = !bIsPrimary; if(!Model->Connections.HasConnection(ConnectorKey, Hierarchy)) { // try to reapply the connection if(PreviousConnections.HasConnection(ConnectorKey, Hierarchy)) { const FRigElementKey Target = PreviousConnections.FindTargetFromConnector(ConnectorKey); if(ModularRigController->ConnectConnectorToElement(ConnectorKey, Target, bTransact)) { bContinueResolval = true; } } // try to auto resolve it if(!bContinueResolval && bIsSecondary && bAutoResolve) { if(ModularRigController->AutoConnectSecondaryConnectors({ConnectorKey}, true, bTransact)) { bContinueResolval = true; } } // only do one connector at a time break; } } // Avoid looping forever if (bContinueResolval) { uint32 Attempt = 0; for(const FRigElementKey& ConnectorKey : ConnectorKeys) { const FString ConnectionStr = FString::Printf(TEXT("%s -> %s"), *ConnectorKey.ToString(), *Model->Connections.FindTargetFromConnector(ConnectorKey).ToString()); const uint32 ConnectionHash = HashCombine(GetTypeHash(ConnectorKey), GetTypeHash(Model->Connections.FindTargetFromConnector(ConnectorKey))); Attempt = HashCombine(Attempt, ConnectionHash); } if (AttemptedTargets.Contains(Attempt)) { bContinueResolval = false; } else { AttemptedTargets.Add(Attempt); } } } while (bContinueResolval); return true; // continue to the next module } )
```

<a id="sym-47545"></a>

## FControlRigBaseEditor::HandlePreviewMeshChanged::__anon01d72d0b3c02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3677 · function

```
bool FControlRigBaseEditor::HandlePreviewMeshChanged::__anon01d72d0b3c02(const FRigModuleReference* Module)
```

Лямбда AST · строки 3677–3760

```
3675 Захват лямбды — [&Model, Hierarchy, ModularRigController, &PreviousConnections, bAutoResolve, bTransact]
3678 Объявляет — bool bContinueResolval;
3679 Объявляет — TArray<uint32> AttemptedTargets;
3680 Тело цикла — do
3682   Записывает в bContinueResolval значение false
3684   Объявляет — const TArray<const FRigConnectorElement*> Connectors = Module->FindConnectors(Hierarchy);
3685   Объявляет — TArray<FRigElementKey> PrimaryConnectors, SecondaryConnectors, OptionalConnectors;
3686   Перебор — for(const FRigConnectorElement* ExistingConnector : Connectors)
3688     Если (ExistingConnector->IsPrimary())
3690       Вызывает PrimaryConnectors.Add(ExistingConnector->GetKey())
3692     Иначе
3692       Если (ExistingConnector->IsOptional())
3694         Вызывает OptionalConnectors.Add(ExistingConnector->GetKey())
3696       Иначе
3698         Вызывает SecondaryConnectors.Add(ExistingConnector->GetKey())
3701   Объявляет — TArray<FRigElementKey> ConnectorKeys;
3702   Вызывает ConnectorKeys.Append(PrimaryConnectors)
3703   Вызывает ConnectorKeys.Append(SecondaryConnectors)
3704   Вызывает ConnectorKeys.Append(OptionalConnectors)
3706   Перебор — for(const FRigElementKey& ConnectorKey : ConnectorKeys)
3708     Объявляет — const bool bIsPrimary = ConnectorKey == ConnectorKeys[0];
3709     Объявляет — const bool bIsSecondary = !bIsPrimary;
3711     Если (!Model->Connections.HasConnection(ConnectorKey, Hierarchy))
3714       Если (PreviousConnections.HasConnection(ConnectorKey, Hierarchy))
3716         Объявляет — const FRigElementKey Target = PreviousConnections.FindTargetFromConnector(ConnectorKey);
3717         Если (ModularRigController->ConnectConnectorToElement(ConnectorKey, Target, bTransact))
3719           Записывает в bContinueResolval значение true
3724       Если (!bContinueResolval && bIsSecondary && bAutoResolve)
3726         Если (ModularRigController->AutoConnectSecondaryConnectors({ConnectorKey}, true, bTransact))
3728           Записывает в bContinueResolval значение true
3733       Выходит из ближайшего цикла или switch — break;
3738   Если (bContinueResolval)
3740     Объявляет — uint32 Attempt = 0;
3741     Перебор — for(const FRigElementKey& ConnectorKey : ConnectorKeys)
3743       Объявляет — const FString ConnectionStr = FString::Printf(TEXT("%s -> %s"), *ConnectorKey.ToString(), *Model->Connections.FindTargetFromConnector(ConnectorKey).ToString());
3744       Объявляет — const uint32 ConnectionHash = HashCombine(GetTypeHash(ConnectorKey), GetTypeHash(Model->Connections.FindTargetFromConnector(ConnectorKey)));
3745       Записывает в Attempt значение HashCombine(Attempt, ConnectionHash)
3747     Если (AttemptedTargets.Contains(Attempt))
3749       Записывает в bContinueResolval значение false
3751     Иначе
3753       Вызывает AttemptedTargets.Add(Attempt)
3680 Условие продолжения — (bContinueResolval)
3759 Возвращает true
```

<a id="sym-47546"></a>

## FControlRigBaseEditor::RebindToSkeletalMeshComponent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3769 · function

```
void FControlRigBaseEditor::RebindToSkeletalMeshComponent()
```

AST с фрагментами · строки 3769–3779

```
3771 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
3773 Объявляет — UDebugSkelMeshComponent* MeshComponent = GetPersonaToolkit()->GetPreviewScene()->GetPreviewMeshComponent();
3774 Если (MeshComponent)
3776   Объявляет — bool bWasCreated = false;
3777   Вызывает FAnimCustomInstanceHelper::BindToSkeletalMeshComponent<UControlRigLayerInstance>(MeshComponent , bWasCreated)
```

<a id="sym-47547"></a>

## FControlRigBaseEditor::GenerateEventQueueMenuContentImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3781 · function

```
void FControlRigBaseEditor::GenerateEventQueueMenuContentImpl(FMenuBuilder & MenuBuilder)
```

AST · строки 3781–3833

```
3783 Вызывает MenuBuilder.BeginSection(TEXT("Events"))
3784 Вызывает MenuBuilder.AddMenuEntry(FControlRigEditorCommands::Get().ConstructionEvent, TEXT("Setup"), TAttribute<FText>(), TAttribute<FText>(), GetEventQueueIconImpl(ConstructionEventQueue))
3785 Вызывает MenuBuilder.AddMenuEntry(FControlRigEditorCommands::Get().ForwardsSolveEvent, TEXT("Forwards Solve"), TAttribute<FText>(), TAttribute<FText>(), GetEventQueueIconImpl(ForwardsSolveEventQueue))
3786 Вызывает MenuBuilder.AddMenuEntry(FControlRigEditorCommands::Get().BackwardsSolveEvent, TEXT("Backwards Solve"), TAttribute<FText>(), TAttribute<FText>(), GetEventQueueIconImpl(BackwardsSolveEventQueue))
3787 Вызывает MenuBuilder.EndSection()
3789 Вызывает MenuBuilder.BeginSection(TEXT("Validation"))
3790 Вызывает MenuBuilder.AddMenuEntry(FControlRigEditorCommands::Get().BackwardsAndForwardsSolveEvent, TEXT("BackwardsAndForwards"), TAttribute<FText>(), TAttribute<FText>(), GetEventQueueIconImpl(BackwardsAndForwardsSolveEventQueue))
3791 Вызывает MenuBuilder.EndSection()
3793 Вызывает MenuBuilder.BeginSection(TEXT("Settings"), LOCTEXT("EventQueueSettings", "Settings"))
3794 Вызывает MenuBuilder.AddMenuEntry(FControlRigEditorCommands::Get().ToggleCompileResetsEventQueue, TEXT("ToggleCompileResetsEventQueue"), TAttribute<FText>(), TAttribute<FText>(), GetEventQueueIconImpl(BackwardsAndForwardsSolveEventQueue))
3795 Вызывает MenuBuilder.EndSection()
3797 Если (const FControlRigAssetInterfacePtr RigBlueprint = GetRigVMAssetInterface()->GetObject())
3799   Объявляет — URigVMEdGraphSchema* Schema = CastChecked<URigVMEdGraphSchema>(RigBlueprint->GetRigVMEdGraphSchemaClass()->GetDefaultObject());
3801   Объявляет — bool bFoundUserDefinedEvent = false;
3802   Объявляет — const TArray<FName> EntryNames = RigBlueprint->GetRigVMClient()->GetEntryNames();
3803   Перебор — for(const FName& EntryName : EntryNames)
3805     Если (Schema->IsRigVMDefaultEvent(EntryName))
3807       Переходит к следующей итерации — continue;
3810     Если (!bFoundUserDefinedEvent)
3812       Вызывает MenuBuilder.AddSeparator()
3813       Записывает в bFoundUserDefinedEvent значение true
3816     Объявляет — FString EventNameStr = EntryName.ToString();
3817     Если (!EventNameStr.EndsWith(TEXT("Event")))
3819       Обновляет EventNameStr операцией += с TEXT(" Event")
3822     Вызывает MenuBuilder.AddMenuEntry( FText::FromString(EventNameStr), FText::FromString(FString::Printf(TEXT("Runs the user defined %s"), *EventNameStr)), GetEventQueueIconImpl({EntryName}), FUIAction( FExecuteAction::CreateSP(SharedRef(), &FControlRigBaseEditor::SetEventQueueSuper, TArray<FName>({EntryName})), FCanExecuteAction() ) )
```

<a id="sym-47548"></a>

## FControlRigBaseEditor::FilterDraggedKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3835 · function

```
void FControlRigBaseEditor::FilterDraggedKeys(TArray<FRigElementKey> & Keys,bool bRemoveNameSpace)
```

AST · строки 3835–3880

```
3838 Если (FControlRigAssetInterfacePtr ControlRigBlueprint = GetControlRigAssetInterface())
3840   Объявляет — TArray<FRigElementKey> FilteredKeys;
3841   Вызывает FilteredKeys.Reserve(Keys.Num())
3842   Перебор — for (FRigElementKey Key : Keys)
3844     Перебор — for(const FModularRigSingleConnection& Connection : ControlRigBlueprint->GetModularRigModel().Connections)
3846       Если (Connection.Targets.Contains(Key))
3848         Записывает в Key значение Connection.Connector
3849         Выходит из ближайшего цикла или switch — break;
3853     Если (bRemoveNameSpace)
3855       Объявляет — const FString Name = Key.Name.ToString();
3856       Объявляет — int32 LastCharIndex = INDEX_NONE;
3857       Если (Name.FindLastChar(FRigHierarchyModulePath::ModuleNameSuffixChar, LastCharIndex))
3859         Записывает в Key.Name значение *Name.Mid(LastCharIndex+1)
3862     Иначе
3864       Если (const UControlRig* DebuggedControlRig = Cast<UControlRig>(ControlRigBlueprint->GetObjectBeingDebugged()))
3866         Если (!DebuggedControlRig->GetHierarchy()->Contains(Key))
3868           Объявляет — const FString ModulePrefix = DebuggedControlRig->GetRigModulePrefix();
3869           Если (!ModulePrefix.IsEmpty())
3871             Записывает в Key.Name значение *(ModulePrefix + Key.Name.ToString())
3876     Вызывает FilteredKeys.Add(Key)
3878   Записывает в Keys значение FilteredKeys
```

<a id="sym-47549"></a>

## FControlRigBaseEditor::GetRigElementTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3882 · function

```
FTransform FControlRigBaseEditor::GetRigElementTransform(const FRigElementKey & InElement,bool bLocal,bool bOnDebugInstance) const
```

AST с фрагментами · строки 3882–3909

```
3884 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
3886 Если (bOnDebugInstance)
3888   Объявляет — UControlRig* DebuggedControlRig = Cast<UControlRig>(GetRigVMAssetInterface()->GetObjectBeingDebugged());
3889   Если (DebuggedControlRig == nullptr)
3891     Записывает в DebuggedControlRig значение GetControlRig()
3894   Если (DebuggedControlRig)
3896     Если (bLocal)
3898       Возвращает DebuggedControlRig->GetHierarchy()->GetLocalTransform(InElement)
3900     Возвращает DebuggedControlRig->GetHierarchy()->GetGlobalTransform(InElement)
3904 Если (bLocal)
3906   Возвращает GetHierarchyBeingDebugged()->GetLocalTransform(InElement)
3908 Возвращает GetHierarchyBeingDebugged()->GetGlobalTransform(InElement)
```

<a id="sym-47550"></a>

## FControlRigBaseEditor::SetRigElementTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3911 · function

```
void FControlRigBaseEditor::SetRigElementTransform(const FRigElementKey & InElement,const FTransform & InTransform,bool bLocal)
```

AST с фрагментами · строки 3911–3994

```
3913 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
3915 Объявляет — FScopedTransaction Transaction(LOCTEXT("Move Bone", "Move Bone transform"));
3916 Объявляет — FControlRigAssetInterfacePtr ControlRigBP = GetControlRigAssetInterface();
3917 Вызывает ControlRigBP->Modify()
3919 Выбор ветви — switch (InElement.Type)
3921   Ветка ERigElementType::Bone
3922   Ветка ERigElementType::Connector
3923   Ветка ERigElementType::Socket
3925     Объявляет — FTransform Transform = InTransform;
3926     Если (bLocal)
3928       Объявляет — FTransform ParentTransform = FTransform::Identity;
3929       Объявляет — FRigElementKey ParentKey = ControlRigBP->GetHierarchy()->GetFirstParent(InElement);
3930       Если (ParentKey.IsValid())
3932         Записывает в ParentTransform значение GetRigElementTransform(ParentKey, false, false)
3934       Записывает в Transform значение Transform * ParentTransform
3935       Вызывает Transform.NormalizeRotation()
3938     Вызывает ControlRigBP->GetHierarchy()->SetInitialGlobalTransform(InElement, Transform)
3939     Вызывает ControlRigBP->GetHierarchy()->SetGlobalTransform(InElement, Transform)
3940     Вызывает OnHierarchyChanged()
3941     Выходит из ближайшего цикла или switch — break;
3943   Ветка ERigElementType::Control
3945     Объявляет — FTransform LocalTransform = InTransform;
3946     Объявляет — FTransform GlobalTransform = InTransform;
3947     Если (!bLocal)
3949       Вызывает ControlRigBP->GetHierarchy()->SetGlobalTransform(InElement, InTransform)
3950       Записывает в LocalTransform значение ControlRigBP->GetHierarchy()->GetLocalTransform(InElement)
3952     Иначе
3954       Вызывает ControlRigBP->GetHierarchy()->SetLocalTransform(InElement, InTransform)
3955       Записывает в GlobalTransform значение ControlRigBP->GetHierarchy()->GetGlobalTransform(InElement)
3957     Вызывает ControlRigBP->GetHierarchy()->SetInitialLocalTransform(InElement, LocalTransform)
3958     Вызывает ControlRigBP->GetHierarchy()->SetGlobalTransform(InElement, GlobalTransform)
3959     Вызывает OnHierarchyChanged()
3960     Выходит из ближайшего цикла или switch — break;
3962   Ветка ERigElementType::Null
3964     Объявляет — FTransform LocalTransform = InTransform;
3965     Объявляет — FTransform GlobalTransform = InTransform;
3966     Если (!bLocal)
3968       Вызывает ControlRigBP->GetHierarchy()->SetGlobalTransform(InElement, InTransform)
3969       Записывает в LocalTransform значение ControlRigBP->GetHierarchy()->GetLocalTransform(InElement)
3971     Иначе
3973       Вызывает ControlRigBP->GetHierarchy()->SetLocalTransform(InElement, InTransform)
3974       Записывает в GlobalTransform значение ControlRigBP->GetHierarchy()->GetGlobalTransform(InElement)
3977     Вызывает ControlRigBP->GetHierarchy()->SetInitialLocalTransform(InElement, LocalTransform)
3978     Вызывает ControlRigBP->GetHierarchy()->SetGlobalTransform(InElement, GlobalTransform)
3979     Вызывает OnHierarchyChanged()
3980     Выходит из ближайшего цикла или switch — break;
3982   Ветка default
3984     Вызывает ensureMsgf(false, TEXT("Unsupported RigElement Type : %d"), EnumToUnderlyingType(InElement.Type))
3985     Выходит из ближайшего цикла или switch — break;
3989 Объявляет — UControlRigSkeletalMeshComponent* EditorSkelComp = Cast<UControlRigSkeletalMeshComponent>(GetPersonaToolkit()->GetPreviewScene()->GetPreviewMeshComponent());
3990 Если (EditorSkelComp)
3992   Вызывает EditorSkelComp->RebuildDebugDrawSkeleton()
```

<a id="sym-47551"></a>

## FControlRigBaseEditor::OnFinishedChangingPropertiesImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 3996 · function

```
void FControlRigBaseEditor::OnFinishedChangingPropertiesImpl(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST с фрагментами · строки 3996–4026

```
3998 Вызывает OnFinishedChangingPropertiesSuper(PropertyChangedEvent)
4000 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
4002 Объявляет — FControlRigAssetInterfacePtr ControlRigBP = GetControlRigAssetInterface();
4004 Если (ControlRigBP)
4006   Если (PropertyChangedEvent.Property->GetNameCPP() == GET_MEMBER_NAME_STRING_CHECKED(FRigHierarchySettings, ElementNameDisplayMode))
4008     Вызывает Compile()
4011   Иначе
4011     Если (PropertyChangedEvent.MemberProperty->GetNameCPP() == TEXT("HierarchySettings"))
4013       Вызывает ControlRigBP->PropagateHierarchyFromBPToInstances()
4016     Иначе
4016       Если (PropertyChangedEvent.MemberProperty->GetNameCPP() == TEXT("DrawContainer"))
4018         Вызывает ControlRigBP->PropagateDrawInstructionsFromBPToInstances()
4021       Иначе
4021         Если (PropertyChangedEvent.MemberProperty->GetNameCPP() == TEXT("RigModuleSettings"))
4023           Вызывает ControlRigBP->PropagateHierarchyFromBPToInstances()
```

<a id="sym-47552"></a>

## FControlRigBaseEditor::OnWrappedPropertyChangedChainEventImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 4028 · function

```
void FControlRigBaseEditor::OnWrappedPropertyChangedChainEventImpl(URigVMDetailsViewWrapperObject * InWrapperObject,const FString & InPropertyPath,FPropertyChangedChainEvent & InPropertyChangedChainEvent)
```

AST · строки 4028–4208

```
4030 Вызывает OnWrappedPropertyChangedChainEventSuper(InWrapperObject, InPropertyPath, InPropertyChangedChainEvent)
4032 Вызывает check(InWrapperObject)
4033 Вызывает check(!GetWrapperObjects().IsEmpty())
4035 Объявляет — TGuardValue<bool> SuspendDetailsPanelRefresh(GetSuspendDetailsPanelRefreshFlag(), true);
4037 Объявляет — FControlRigAssetInterfacePtr ControlRigBP = GetControlRigAssetInterface();
4039 Объявляет — FString PropertyPath = InPropertyPath;
4040 Если (UScriptStruct* WrappedStruct = InWrapperObject->GetWrappedStruct())
4042   Если (WrappedStruct->IsChildOf(FRigBaseElement::StaticStruct()))
4044     Вызывает check(WrappedStruct == GetWrapperObjects()[0]->GetWrappedStruct())
4046     Объявляет — URigHierarchy* Hierarchy = CastChecked<URigHierarchy>(InWrapperObject->GetSubject());
4047     Объявляет — const FRigBaseElement WrappedElement = InWrapperObject->GetContent<FRigBaseElement>();
4048     Объявляет — const FRigBaseElement FirstWrappedElement = GetWrapperObjects()[0]->GetContent<FRigBaseElement>();
4049     Объявляет — const FRigElementKey& Key = WrappedElement.GetKey();
4050     Если (!Hierarchy->Contains(Key))
4052       Завершает вызов без значения
4055     Объявляет — static constexpr TCHAR PropertyChainElementFormat[] = TEXT("%s->");
4056     Объявляет — static const FString PoseString = FString::Printf(PropertyChainElementFormat, GET_MEMBER_NAME_STRING_CHECKED(FRigTransformElement, PoseStorage));
4057     Объявляет — static const FString OffsetString = FString::Printf(PropertyChainElementFormat, GET_MEMBER_NAME_STRING_CHECKED(FRigControlElement, OffsetStorage));
4058     Объявляет — static const FString ShapeString = FString::Printf(PropertyChainElementFormat, GET_MEMBER_NAME_STRING_CHECKED(FRigControlElement, ShapeStorage));
4059     Объявляет — static const FString SettingsString = FString::Printf(PropertyChainElementFormat, GET_MEMBER_NAME_STRING_CHECKED(FRigControlElement, Settings));
4061     Операция — struct Local { static ERigTransformType::Type GetTransformTypeFromPath(FString& PropertyPath) { static const FString InitialString = FString::Printf(PropertyChainElementFormat, GET_MEMBER_NAME_STRING_CHECKED(FRigCurrentAndInitialTransform, Initial)); static const FString CurrentString = FString::Printf(PropertyChainElementFormat, GET_MEMBER_NAME_STRING_CHECKED(FRigCurrentAndInitialTransform, Current)); static const FString GlobalString = FString::Printf(PropertyChainElementFormat, GET_MEMBER_NAME_STRING_CHECKED(FRigLocalAndGlobalTransform, Global)); static const FString LocalString = FString::Printf(PropertyChainElementFormat, GET_MEMBER_NAME_STRING_CHECKED(FRigLocalAndGlobalTransform, Local)); ERigTransformType::Type TransformType = ERigTransformType::CurrentLocal; if(PropertyPath.RemoveFromStart(InitialString)) { TransformType = ERigTransformType::MakeInitial(TransformType); } else { verify(PropertyPath.RemoveFromStart(CurrentString)); TransformType = ERigTransformType::MakeCurrent(TransformType); } if(PropertyPath.RemoveFromStart(GlobalString)) { TransformType = ERigTransformType::MakeGlobal(TransformType); } else { verify(PropertyPath.RemoveFromStart(LocalString)); TransformType = ERigTransformType::MakeLocal(TransformType); } return TransformType; } }
4096     Объявляет — bool bIsInitial = false;
4097     Если (PropertyPath.RemoveFromStart(PoseString))
4099       Объявляет — const ERigTransformType::Type TransformType = Local::GetTransformTypeFromPath(PropertyPath);
4100       Записывает в bIsInitial значение bIsInitial || ERigTransformType::IsInitial(TransformType)
4102       Если (ERigTransformType::IsInitial(TransformType) || IsConstructionModeEnabled())
4104         Записывает в Hierarchy значение ControlRigBP->GetHierarchy()
4107       Объявляет — FRigTransformElement* TransformElement = Hierarchy->Find<FRigTransformElement>(WrappedElement.GetKey());
4108       Если (TransformElement == nullptr)
4110         Завершает вызов без значения
4113       Объявляет — const FTransform Transform = InWrapperObject->GetContent<FRigTransformElement>().GetTransform().Get(TransformType);
4115       Если (ERigTransformType::IsLocal(TransformType) && TransformElement->IsA<FRigControlElement>())
4117         Объявляет — FRigControlElement* ControlElement = Cast<FRigControlElement>(TransformElement);
4119         Объявляет — FRigControlValue Value;
4120         Вызывает Value.SetFromTransform(Transform, ControlElement->Settings.ControlType, ControlElement->Settings.PrimaryAxis)
4122         Если (ERigTransformType::IsInitial(TransformType) || IsConstructionModeEnabled())
4124           Вызывает Hierarchy->SetControlValue(ControlElement, Value, ERigControlValueType::Initial, true, true, true)
4126         Вызывает Hierarchy->SetControlValue(ControlElement, Value, ERigControlValueType::Current, true, true, true)
4128       Иначе
4130         Вызывает Hierarchy->SetTransform(TransformElement, Transform, TransformType, true, true, false, true)
4133     Иначе
4133       Если (PropertyPath.RemoveFromStart(OffsetString))
4135         Объявляет — FRigControlElement* ControlElement = ControlRigBP->GetHierarchy()->Find<FRigControlElement>(WrappedElement.GetKey());
4136         Если (ControlElement == nullptr)
4138           Завершает вызов без значения
4141         Объявляет — ERigTransformType::Type TransformType = Local::GetTransformTypeFromPath(PropertyPath);
4142         Записывает в bIsInitial значение bIsInitial || ERigTransformType::IsInitial(TransformType)
4144         Объявляет — const FTransform Transform = GetWrapperObjects()[0]->GetContent<FRigControlElement>().GetOffsetTransform().Get(TransformType);
4146         Вызывает ControlRigBP->GetHierarchy()->SetControlOffsetTransform(ControlElement, Transform, ERigTransformType::MakeInitial(TransformType), true, true, false, true)
4148       Иначе
4148         Если (PropertyPath.RemoveFromStart(ShapeString))
4150           Объявляет — FRigControlElement* ControlElement = ControlRigBP->GetHierarchy()->Find<FRigControlElement>(WrappedElement.GetKey());
4151           Если (ControlElement == nullptr)
4153             Завершает вызов без значения
4156           Объявляет — ERigTransformType::Type TransformType = Local::GetTransformTypeFromPath(PropertyPath);
4157           Записывает в bIsInitial значение bIsInitial || ERigTransformType::IsInitial(TransformType)
4159           Объявляет — const FTransform Transform = GetWrapperObjects()[0]->GetContent<FRigControlElement>().GetShapeTransform().Get(TransformType);
4161           Вызывает ControlRigBP->GetHierarchy()->SetControlShapeTransform(ControlElement, Transform, ERigTransformType::MakeInitial(TransformType), true, false, true)
4163         Иначе
4163           Если (PropertyPath.RemoveFromStart(SettingsString))
4165             Если (Key.Type == ERigElementType::Control)
4167               Объявляет — const FRigControlSettings Settings = InWrapperObject->GetContent<FRigControlElement>().Settings;
4169               Объявляет — FRigControlElement* ControlElement = ControlRigBP->GetHierarchy()->Find<FRigControlElement>(WrappedElement.GetKey());
4170               Если (ControlElement == nullptr)
4172                 Завершает вызов без значения
4175               Вызывает ControlRigBP->GetHierarchy()->SetControlSettings(ControlElement, Settings, true, false, true)
4177             Иначе
4177               Если (Key.Type == ERigElementType::Connector)
4179                 Объявляет — const FRigConnectorSettings Settings = InWrapperObject->GetContent<FRigConnectorElement>().Settings;
4181                 Объявляет — FRigConnectorElement* ConnectorElement = ControlRigBP->GetHierarchy()->Find<FRigConnectorElement>(WrappedElement.GetKey());
4182                 Если (ConnectorElement == nullptr)
4184                   Завершает вызов без значения
4187                 Вызывает ControlRigBP->GetHierarchy()->SetConnectorSettings(ConnectorElement, Settings, true, false, true)
4191     Если (IsConstructionModeEnabled() || bIsInitial)
4193       Вызывает ControlRigBP->PropagatePoseFromBPToInstances()
4194       Вызывает ControlRigBP->Modify()
4195       Вызывает ControlRigBP.GetObject()->MarkPackageDirty()
4198   Иначе
4198     Если (WrappedStruct->IsChildOf(FRigBaseComponent::StaticStruct()))
4200       Объявляет — FStructOnScope Content(WrappedStruct);
4201       Вызывает InWrapperObject->GetContent(Content.GetStructMemory(), Content.GetStruct())
4203       Объявляет — const FRigBaseComponent* WrappedComponent = reinterpret_cast<const FRigBaseComponent*>(Content.GetStructMemory());
4204       Объявляет — const FRigComponentState State = WrappedComponent->GetState();
4205       Операция — (void)ControlRigBP->GetHierarchyController()->SetComponentState(WrappedComponent->GetKey(), State, true)
```

<a id="sym-47553"></a>

## FControlRigBaseEditor::OnWrappedPropertyChangedChainEventImpl::Local::GetTransformTypeFromPath

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 4063 · function

```
ERigTransformType::Type FControlRigBaseEditor::OnWrappedPropertyChangedChainEventImpl::Local::GetTransformTypeFromPath(FString & PropertyPath)
```

AST · строки 4063–4093

```
4065 Объявляет — static const FString InitialString = FString::Printf(PropertyChainElementFormat, GET_MEMBER_NAME_STRING_CHECKED(FRigCurrentAndInitialTransform, Initial));
4066 Объявляет — static const FString CurrentString = FString::Printf(PropertyChainElementFormat, GET_MEMBER_NAME_STRING_CHECKED(FRigCurrentAndInitialTransform, Current));
4067 Объявляет — static const FString GlobalString = FString::Printf(PropertyChainElementFormat, GET_MEMBER_NAME_STRING_CHECKED(FRigLocalAndGlobalTransform, Global));
4068 Объявляет — static const FString LocalString = FString::Printf(PropertyChainElementFormat, GET_MEMBER_NAME_STRING_CHECKED(FRigLocalAndGlobalTransform, Local));
4070 Объявляет — ERigTransformType::Type TransformType = ERigTransformType::CurrentLocal;
4072 Если (PropertyPath.RemoveFromStart(InitialString))
4074   Записывает в TransformType значение ERigTransformType::MakeInitial(TransformType)
4076 Иначе
4078   Вызывает verify(PropertyPath.RemoveFromStart(CurrentString))
4079   Записывает в TransformType значение ERigTransformType::MakeCurrent(TransformType)
4082 Если (PropertyPath.RemoveFromStart(GlobalString))
4084   Записывает в TransformType значение ERigTransformType::MakeGlobal(TransformType)
4086 Иначе
4088   Вызывает verify(PropertyPath.RemoveFromStart(LocalString))
4089   Записывает в TransformType значение ERigTransformType::MakeLocal(TransformType)
4092 Возвращает TransformType
```

<a id="sym-47554"></a>

## FControlRigBaseEditor::OnClose

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 4210 · function

```
void FControlRigBaseEditor::OnClose()
```

AST · строки 4210–4217

```
4212 Если (ControlRigEditorClosedDelegate.IsBound())
4214   Вызывает ControlRigEditorClosedDelegate.Broadcast(this, GetControlRigAssetInterface())
4216 Вызывает OnCloseSuper()
```

<a id="sym-47555"></a>

## FControlRigBaseEditor::HandleRequestDirectManipulation

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 4219 · function

```
bool FControlRigBaseEditor::HandleRequestDirectManipulation(ERigControlType InControlType) const
```

AST · строки 4219–4272

```
4221 Объявляет — TArray<FRigDirectManipulationTarget> Targets = GetDirectManipulationTargets();
4222 Перебор — for(const FRigDirectManipulationTarget& Target : Targets)
4224   Если (Target.ControlType == InControlType || Target.ControlType == ERigControlType::EulerTransform)
4226     Если (FControlRigEditorEditMode* EditMode = GetEditMode())
4228       Выбор ветви — switch(InControlType)
4230         Ветка ERigControlType::Position
4232           Вызывает EditMode->RequestTransformWidgetMode(UE::Widget::WM_Translate)
4233           Выходит из ближайшего цикла или switch — break;
4235         Ветка ERigControlType::Rotator
4237           Вызывает EditMode->RequestTransformWidgetMode(UE::Widget::WM_Rotate)
4238           Выходит из ближайшего цикла или switch — break;
4240         Ветка ERigControlType::Scale
4242           Вызывает EditMode->RequestTransformWidgetMode(UE::Widget::WM_Scale)
4243           Выходит из ближайшего цикла или switch — break;
4245         Ветка default
4247           Выходит из ближайшего цикла или switch — break;
4252     Если (FControlRigAssetInterfacePtr Blueprint = GetControlRigAssetInterface())
4257       Если (DirectManipulationSubject.IsValid())
4259         Объявляет — auto& ASTSettings = Blueprint->GetRigVMAssetInterface()->GetVMCompileSettings().ASTSettings;
4260         Если (!ASTSettings.InteractiveNodes.Contains(FObjectKey(DirectManipulationSubject.Get())))
4262           Вызывает ASTSettings.InteractiveNodes.Add(FObjectKey(DirectManipulationSubject.Get()))
4263           Вызывает Blueprint->GetRigVMAssetInterface()->RecompileVM()
4266       Вызывает Blueprint->AddTransientControl(DirectManipulationSubject.Get(), Target)
4268     Возвращает true
4271 Возвращает false
```

<a id="sym-47556"></a>

## FControlRigBaseEditor::SetDirectionManipulationSubject

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 4274 · function

```
bool FControlRigBaseEditor::SetDirectionManipulationSubject(const URigVMUnitNode * InNode)
```

AST · строки 4274–4289

```
4276 Если (DirectManipulationSubject.Get() == InNode)
4278   Возвращает false
4280 Если (FControlRigAssetInterfacePtr Blueprint = GetControlRigAssetInterface())
4282   Вызывает Blueprint->ClearTransientControls()
4284 Записывает в DirectManipulationSubject значение InNode
4287 Вызывает RefreshDirectManipulationTextList()
4288 Возвращает true
```

<a id="sym-47557"></a>

## FControlRigBaseEditor::IsDirectManipulationEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 4291 · function

```
bool FControlRigBaseEditor::IsDirectManipulationEnabled() const
```

AST · строки 4291–4294

```
4293 Возвращает !GetDirectManipulationTargets().IsEmpty()
```

<a id="sym-47558"></a>

## FControlRigBaseEditor::GetDirectManipulationVisibility

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 4296 · function

```
EVisibility FControlRigBaseEditor::GetDirectManipulationVisibility() const
```

AST · строки 4296–4299

```
4298 Возвращает IsDirectManipulationEnabled() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-47559"></a>

## FControlRigBaseEditor::GetDirectionManipulationText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 4301 · function

```
FText FControlRigBaseEditor::GetDirectionManipulationText() const
```

AST · строки 4301–4320

```
4303 Если (UControlRig* DebuggedControlRig = Cast<UControlRig>(GetRigVMAssetInterface()->GetObjectBeingDebugged()))
4305   Если (URigHierarchy* Hierarchy = DebuggedControlRig->GetHierarchy())
4307     Объявляет — TArray<FRigControlElement*> TransientControls = Hierarchy->GetTransientControls();
4308     Перебор — for(const FRigControlElement* TransientControl : TransientControls)
4310       Объявляет — const FString Target = UControlRig::GetTargetFromTransientControl(TransientControl->GetKey());
4311       Если (!Target.IsEmpty())
4313         Возвращает FText::FromString(Target)
4318 Объявляет — static const FText DefaultText = LOCTEXT("ControlRigDirectManipulation", "Direct Manipulation");
4319 Возвращает DefaultText
```

<a id="sym-47560"></a>

## FControlRigBaseEditor::OnDirectManipulationChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 4322 · function

```
void FControlRigBaseEditor::OnDirectManipulationChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo)
```

AST · строки 4322–4367

```
4324 Если (!NewValue.IsValid())
4326   Завершает вызов без значения
4329 Объявляет — const URigVMUnitNode* UnitNode = DirectManipulationSubject.Get();
4330 Если (UnitNode == nullptr)
4332   Завершает вызов без значения
4335 Объявляет — FControlRigAssetInterfacePtr ControlRigBlueprint(GetRigVMAssetInterface().GetObject());
4336 Если (ControlRigBlueprint == nullptr)
4338   Завершает вызов без значения
4345 Объявляет — auto& ASTSettings = ControlRigBlueprint->GetRigVMAssetInterface()->GetVMCompileSettings().ASTSettings;
4346 Если (!ASTSettings.InteractiveNodes.Contains(FObjectKey(UnitNode)))
4348   Вызывает ASTSettings.InteractiveNodes.Add(FObjectKey(UnitNode))
4349   Вызывает ControlRigBlueprint->GetRigVMAssetInterface()->RecompileVM()
4353 Объявляет — const FString& DesiredTarget = *NewValue.Get();
4354 Объявляет — const TArray<FRigDirectManipulationTarget> Targets = GetDirectManipulationTargets();
4355 Перебор — for(const FRigDirectManipulationTarget& Target : Targets)
4357   Если (Target.Name.Equals(DesiredTarget, ESearchCase::CaseSensitive))
4360     Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [ControlRigBlueprint, UnitNode, Target]() { ControlRigBlueprint->AddTransientControl(UnitNode, Target); })
4364     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-47561"></a>

## FControlRigBaseEditor::OnDirectManipulationChanged::__anon01d72d0b3d02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 4361 · function

```
FControlRigBaseEditor::OnDirectManipulationChanged::__anon01d72d0b3d02()
```

Лямбда AST · строки 4361–4363

```
4360 Захват лямбды — [ControlRigBlueprint, UnitNode, Target]
4362 Вызывает ControlRigBlueprint->AddTransientControl(UnitNode, Target)
```

<a id="sym-47562"></a>

## FControlRigBaseEditor::GetDirectManipulationTargets

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 4369 · function

```
const TArray<FRigDirectManipulationTarget> FControlRigBaseEditor::GetDirectManipulationTargets() const
```

AST · строки 4369–4401

```
4371 Если (DirectManipulationSubject.IsValid())
4373   Если (UControlRig* DebuggedControlRig = Cast<UControlRig>(GetRigVMAssetInterface()->GetObjectBeingDebugged()))
4375     Если (DebuggedControlRig->GetVM() && !DebuggedControlRig->GetVM()->IsNativized())
4377       Если (const URigVMUnitNode* Node = DirectManipulationSubject.Get())
4379         Если (Node->IsPartOfRuntime(DebuggedControlRig))
4381           Объявляет — const TSharedPtr<FStructOnScope> NodeInstance = Node->ConstructLiveStructInstance(DebuggedControlRig);
4382           Если (NodeInstance.IsValid() && NodeInstance->IsValid())
4384             Если (const FRigUnit* UnitInstance = UControlRig::GetRigUnitInstanceFromScope(NodeInstance))
4386               Объявляет — TArray<FRigDirectManipulationTarget> Targets;
4387               Если (UnitInstance->GetDirectManipulationTargets(Node, NodeInstance, DebuggedControlRig->GetHierarchy(), Targets, nullptr))
4389                 Возвращает Targets
4399 Объявляет — static const TArray<FRigDirectManipulationTarget> EmptyTargets;
4400 Возвращает EmptyTargets
```

<a id="sym-47563"></a>

## FControlRigBaseEditor::GetDirectManipulationTargetTextList

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 4403 · function

```
const TArray<TSharedPtr<FString>> & FControlRigBaseEditor::GetDirectManipulationTargetTextList() const
```

Границы Ctags · строки 4403–4406

```
4405 Возвращает DirectManipulationTextList
```

<a id="sym-47564"></a>

## FControlRigBaseEditor::RefreshDirectManipulationTextList

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 4408 · function

```
void FControlRigBaseEditor::RefreshDirectManipulationTextList()
```

AST · строки 4408–4421

```
4410 Если (DirectManipulationCombo.IsValid())
4412   Вызывает DirectManipulationTextList.Reset()
4413   Перебор — for (const FRigDirectManipulationTarget& Target : GetDirectManipulationTargets())
4415     Вызывает DirectManipulationTextList.Emplace(new FString(Target.Name))
4418   Вызывает DirectManipulationCombo->ClearSelection()
4419   Вызывает DirectManipulationCombo->RefreshOptions()
```

<a id="sym-47565"></a>

## FControlRigBaseEditor::GetPreviewingNodeVisibility

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 4423 · function

```
EVisibility FControlRigBaseEditor::GetPreviewingNodeVisibility() const
```

AST · строки 4423–4433

```
4425 Если (UControlRig* DebuggedControlRig = Cast<UControlRig>(GetRigVMAssetInterface()->GetObjectBeingDebugged()))
4427   Если (DebuggedControlRig->GetDebugInfo().GetStepCondition().OriginInstruction != INDEX_NONE)
4429     Возвращает EVisibility::Visible
4432 Возвращает EVisibility::Collapsed
```

<a id="sym-47566"></a>

## FControlRigBaseEditor::OnPreviewingNodeJumpTo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 4435 · function

```
void FControlRigBaseEditor::OnPreviewingNodeJumpTo()
```

AST · строки 4435–4475

```
4437 Вызывает check(GetRigVMAssetInterface())
4439 Объявляет — UControlRig* DebuggedControlRig = Cast<UControlRig>(GetRigVMAssetInterface()->GetObjectBeingDebugged());
4440 Если (!DebuggedControlRig)
4442   Завершает вызов без значения
4444 Объявляет — const int32 InstructionToJumpTo = DebuggedControlRig->GetDebugInfo().GetStepCondition().OriginInstruction;
4445 Если (InstructionToJumpTo == INDEX_NONE)
4447   Завершает вызов без значения
4450 Объявляет — URigVM* VM = DebuggedControlRig->GetVM();
4451 Если (!VM)
4453   Завершает вызов без значения
4456 Объявляет — const URigVMNode* Subject = Cast<URigVMNode>(VM->GetByteCode().GetSubjectForInstruction(InstructionToJumpTo));
4457 Если (!Subject)
4459   Завершает вызов без значения
4462 Объявляет — FRigVMClient* Client = GetRigVMAssetInterface()->GetRigVMClient();
4463 Если (!Client)
4465   Завершает вызов без значения
4468 Объявляет — URigVMController* Controller = Client->GetOrCreateController(Subject->GetGraph());
4469 Если (!Controller)
4471   Завершает вызов без значения
4474 Вызывает Controller->RequestJumpToHyperLink(Subject)
```

<a id="sym-47567"></a>

## FControlRigBaseEditor::OnPreviewingNodeCancel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 4477 · function

```
void FControlRigBaseEditor::OnPreviewingNodeCancel()
```

AST · строки 4477–4481

```
4479 Вызывает check(GetRigVMAssetInterface())
4480 Вызывает GetRigVMAssetInterface()->ResetEarlyExitInstruction()
```

<a id="sym-47568"></a>

## FControlRigBaseEditor::GetConnectorWarningVisibility

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 4483 · function

```
EVisibility FControlRigBaseEditor::GetConnectorWarningVisibility() const
```

AST · строки 4483–4490

```
4485 Если (GetConnectorWarningText().IsEmpty())
4487   Возвращает EVisibility::Collapsed
4489 Возвращает EVisibility::Visible
```

<a id="sym-47569"></a>

## FControlRigBaseEditor::GetConnectorWarningText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 4492 · function

```
FText FControlRigBaseEditor::GetConnectorWarningText() const
```

AST · строки 4492–4514

```
4494 Если (const FControlRigAssetInterfacePtr Blueprint = GetControlRigAssetInterface())
4496   Если (Blueprint->IsControlRigModule())
4498     Если (UControlRig* ControlRig = GetControlRig())
4500       Объявляет — FString FailureReason;
4501       Если (!ControlRig->AllConnectorsAreResolved(&FailureReason))
4503         Если (FailureReason.IsEmpty())
4505           Объявляет — static const FText ConnectorWarningDefault = LOCTEXT("ConnectorWarningDefault", "This rig has unresolved connectors.");
4506           Возвращает ConnectorWarningDefault
4508         Возвращает FText::FromString(FailureReason)
4513 Возвращает FText()
```

<a id="sym-47570"></a>

## FControlRigBaseEditor::OnNavigateToConnectorWarning

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 4516 · function

```
FReply FControlRigBaseEditor::OnNavigateToConnectorWarning() const
```

AST · строки 4516–4520

```
4518 Вызывает RequestNavigateToConnectorWarningDelegate.Broadcast()
4519 Возвращает FReply::Handled()
```

<a id="sym-47571"></a>

## FControlRigBaseEditor::BindCommandsImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 4522 · function

```
void FControlRigBaseEditor::BindCommandsImpl()
```

AST · строки 4522–4620

```
4524 Вызывает BindCommandsSuper()
4526 Объявляет — TSharedRef<FControlRigBaseEditor> SharedEditor = SharedRef();
4528 Вызывает GetToolkitCommands()->MapAction( FControlRigEditorCommands::Get().ConstructionEvent, FExecuteAction::CreateSP(SharedEditor, &FControlRigBaseEditor::SetEventQueueSuper, TArray<FName>(ConstructionEventQueue)), FCanExecuteAction())
4533 Вызывает GetToolkitCommands()->MapAction( FControlRigEditorCommands::Get().ForwardsSolveEvent, FExecuteAction::CreateSP(SharedEditor, &FControlRigBaseEditor::SetEventQueueSuper, TArray<FName>(ForwardsSolveEventQueue)), FCanExecuteAction())
4538 Вызывает GetToolkitCommands()->MapAction( FControlRigEditorCommands::Get().BackwardsSolveEvent, FExecuteAction::CreateSP(SharedEditor, &FControlRigBaseEditor::SetEventQueueSuper, TArray<FName>(BackwardsSolveEventQueue)), FCanExecuteAction())
4543 Вызывает GetToolkitCommands()->MapAction( FControlRigEditorCommands::Get().BackwardsAndForwardsSolveEvent, FExecuteAction::CreateSP(SharedEditor, &FControlRigBaseEditor::SetEventQueueSuper, TArray<FName>(BackwardsAndForwardsSolveEventQueue)), FCanExecuteAction())
4548 Вызывает GetToolkitCommands()->MapAction( FControlRigEditorCommands::Get().SetNextEventQueue, FExecuteAction::CreateSP(SharedEditor, &FControlRigBaseEditor::SetNextEventQueue), FCanExecuteAction())
4553 Вызывает GetToolkitCommands()->MapAction( FControlRigEditorCommands::Get().SetPriorEventQueue, FExecuteAction::CreateSP(SharedEditor, &FControlRigBaseEditor::SetPriorEventQueue), FCanExecuteAction())
4558 Вызывает GetToolkitCommands()->MapAction( FControlRigEditorCommands::Get().ToggleForwardsSolveAndConstruction, FExecuteAction::CreateSP(SharedEditor, &FControlRigBaseEditor::ToggleForwardsSolveAndConstruction), FCanExecuteAction())
4563 Вызывает GetToolkitCommands()->MapAction( FControlRigEditorCommands::Get().ToggleControlVisibility, FExecuteAction::CreateSP(SharedEditor, &FControlRigBaseEditor::HandleToggleControlVisibility), FCanExecuteAction(), FIsActionChecked::CreateSP(SharedEditor, &FControlRigBaseEditor::AreControlsVisible))
4569 Вызывает GetToolkitCommands()->MapAction( FControlRigEditorCommands::Get().ToggleControlsAsOverlay, FExecuteAction::CreateSP(SharedEditor, &FControlRigBaseEditor::HandleToggleControlsAsOverlay), FCanExecuteAction(), FIsActionChecked::CreateSP(SharedEditor, &FControlRigBaseEditor::AreControlsAsOverlay))
4575 Вызывает GetToolkitCommands()->MapAction( FControlRigEditorCommands::Get().ToggleDrawNulls, FExecuteAction::CreateSP(SharedEditor, &FControlRigBaseEditor::HandleToggleToolbarDrawNulls), FCanExecuteAction::CreateSP(SharedEditor, &FControlRigBaseEditor::IsToolbarDrawNullsEnabled), FIsActionChecked::CreateSP(SharedEditor, &FControlRigBaseEditor::GetToolbarDrawNulls))
4581 Вызывает GetToolkitCommands()->MapAction( FControlRigEditorCommands::Get().ToggleDrawSockets, FExecuteAction::CreateSP(SharedEditor, &FControlRigBaseEditor::HandleToggleToolbarDrawSockets), FCanExecuteAction::CreateSP(SharedEditor, &FControlRigBaseEditor::IsToolbarDrawSocketsEnabled), FIsActionChecked::CreateSP(SharedEditor, &FControlRigBaseEditor::GetToolbarDrawSockets))
4587 Вызывает GetToolkitCommands()->MapAction( FControlRigEditorCommands::Get().ToggleDrawAxesOnSelection, FExecuteAction::CreateSP(SharedEditor, &FControlRigBaseEditor::HandleToggleToolbarDrawAxesOnSelection), FCanExecuteAction(), FIsActionChecked::CreateSP(SharedEditor, &FControlRigBaseEditor::GetToolbarDrawAxesOnSelection))
4593 Вызывает GetToolkitCommands()->MapAction( FControlRigEditorCommands::Get().ToggleSchematicViewportVisibility, FExecuteAction::CreateSP(SharedEditor, &FControlRigBaseEditor::HandleToggleSchematicViewport), FCanExecuteAction(), FIsActionChecked::CreateSP(SharedEditor, &FControlRigBaseEditor::IsSchematicViewportActive))
4599 Вызывает GetToolkitCommands()->MapAction( FControlRigEditorCommands::Get().ToggleSchematicViewportShowEmptySocketsOnly, FExecuteAction::CreateSP(SharedEditor, &FControlRigBaseEditor::HandleToggleSchematicViewportShowEmptySocketsOnly), FCanExecuteAction(), FIsActionChecked::CreateSP(SharedEditor, &FControlRigBaseEditor::IsSchematicViewportShowEmptySocketsOnlyActive))
4605 Вызывает GetToolkitCommands()->MapAction( FControlRigEditorCommands::Get().SwapModuleWithinAsset, FExecuteAction::CreateSP(SharedEditor, &FControlRigBaseEditor::SwapModuleWithinAsset), FCanExecuteAction::CreateSP(SharedEditor, &FControlRigBaseEditor::IsModularRig))
4610 Вызывает GetToolkitCommands()->MapAction( FControlRigEditorCommands::Get().SwapModuleAcrossProject, FExecuteAction::CreateSP(SharedEditor, &FControlRigBaseEditor::SwapModuleAcrossProject), FCanExecuteAction::CreateSP(SharedEditor, &FControlRigBaseEditor::IsRigModule))
4615 Вызывает GetToolkitCommands()->MapAction( FControlRigEditorCommands::Get().ToggleCompileResetsEventQueue, FExecuteAction::CreateSP(SharedEditor, &FControlRigBaseEditor::HandleToggleCompileResetsEventQueue), FCanExecuteAction(), FIsActionChecked::CreateSP(SharedEditor, &FControlRigBaseEditor::IsToggleCompileResetsEventQueueActive))
```

<a id="sym-47572"></a>

## FControlRigBaseEditor::UnbindCommandsImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 4622 · function

```
void FControlRigBaseEditor::UnbindCommandsImpl()
```

AST · строки 4622–4641

```
4624 Вызывает UnbindCommandsSuper()
4625 Вызывает GetToolkitCommands()->UnmapAction(FControlRigEditorCommands::Get().ConstructionEvent)
4626 Вызывает GetToolkitCommands()->UnmapAction(FControlRigEditorCommands::Get().ForwardsSolveEvent)
4627 Вызывает GetToolkitCommands()->UnmapAction(FControlRigEditorCommands::Get().BackwardsSolveEvent)
4628 Вызывает GetToolkitCommands()->UnmapAction(FControlRigEditorCommands::Get().BackwardsAndForwardsSolveEvent)
4629 Вызывает GetToolkitCommands()->UnmapAction(FControlRigEditorCommands::Get().SetNextEventQueue)
4630 Вызывает GetToolkitCommands()->UnmapAction(FControlRigEditorCommands::Get().SetPriorEventQueue)
4631 Вызывает GetToolkitCommands()->UnmapAction(FControlRigEditorCommands::Get().ToggleForwardsSolveAndConstruction)
4632 Вызывает GetToolkitCommands()->UnmapAction(FControlRigEditorCommands::Get().ToggleControlVisibility)
4633 Вызывает GetToolkitCommands()->UnmapAction(FControlRigEditorCommands::Get().ToggleControlsAsOverlay)
4634 Вызывает GetToolkitCommands()->UnmapAction(FControlRigEditorCommands::Get().ToggleDrawNulls)
4635 Вызывает GetToolkitCommands()->UnmapAction(FControlRigEditorCommands::Get().ToggleDrawSockets)
4636 Вызывает GetToolkitCommands()->UnmapAction(FControlRigEditorCommands::Get().ToggleDrawAxesOnSelection)
4637 Вызывает GetToolkitCommands()->UnmapAction(FControlRigEditorCommands::Get().ToggleSchematicViewportVisibility)
4638 Вызывает GetToolkitCommands()->UnmapAction(FControlRigEditorCommands::Get().SwapModuleWithinAsset)
4639 Вызывает GetToolkitCommands()->UnmapAction(FControlRigEditorCommands::Get().SwapModuleAcrossProject)
4640 Вызывает GetToolkitCommands()->UnmapAction(FControlRigEditorCommands::Get().ToggleCompileResetsEventQueue)
```

<a id="sym-47573"></a>

## FControlRigBaseEditor::GenerateBulkEditMenuImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 4643 · function

```
FMenuBuilder FControlRigBaseEditor::GenerateBulkEditMenuImpl()
```

AST · строки 4643–4660

```
4645 Объявляет — FMenuBuilder MenuBuilder = GenerateBulkEditMenuSuper();
4646 Вызывает MenuBuilder.BeginSection(TEXT("Asset"), LOCTEXT("Asset", "Asset"))
4647 Если (FControlRigAssetInterfacePtr Blueprint = GetControlRigAssetInterface())
4649   Если (Blueprint->IsModularRig())
4651     Вызывает MenuBuilder.AddMenuEntry(FControlRigEditorCommands::Get().SwapModuleWithinAsset, TEXT("SwapModuleWithinAsset"), TAttribute<FText>(), TAttribute<FText>(), FSlateIcon())
4653   Иначе
4653     Если (Blueprint->IsControlRigModule())
4655       Вызывает MenuBuilder.AddMenuEntry(FControlRigEditorCommands::Get().SwapModuleAcrossProject, TEXT("SwapModuleAcrossProject"), TAttribute<FText>(), TAttribute<FText>(), FSlateIcon())
4658 Вызывает MenuBuilder.EndSection()
4659 Возвращает MenuBuilder
```

<a id="sym-47574"></a>

## FControlRigBaseEditor::OnHierarchyChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 4662 · function

```
void FControlRigBaseEditor::OnHierarchyChanged()
```

AST с фрагментами · строки 4662–4699

```
4664 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
4666 Если (FControlRigAssetInterfacePtr ControlRigBP = GetControlRigAssetInterface())
4669   Объявляет — TGuardValue<bool> GuardNotifs(ControlRigBP->GetRigVMAssetInterface()->bSuspendAllNotifications, true);
4670   Вызывает ControlRigBP->PropagateHierarchyFromBPToInstances()
4673   Вызывает GetControlRigAssetInterface()->GetRigVMAssetInterface()->MarkAssetAsModified()
4675   Объявляет — TArray<const FRigBaseElement*> SelectedElements = GetHierarchyBeingDebugged()->GetSelectedElements();
4676   Перебор — for(const FRigBaseElement* SelectedElement : SelectedElements)
4678     Вызывает ControlRigBP->GetHierarchy()->OnModified().Broadcast(ERigHierarchyNotification::ElementSelected, ControlRigBP->GetHierarchy(), SelectedElement)
4680   Вызывает GetControlRigAssetInterface()->GetRigVMAssetInterface()->RequestAutoVMRecompilation()
4682   Вызывает SynchronizeViewportBoneSelection()
4684   Объявляет — UControlRigSkeletalMeshComponent* EditorSkelComp = Cast<UControlRigSkeletalMeshComponent>(GetPersonaToolkit()->GetPreviewScene()->GetPreviewMeshComponent());
4686   Если (EditorSkelComp)
4688     Вызывает EditorSkelComp->RebuildDebugDrawSkeleton()
4691   Вызывает RefreshDetailView()
4693 Иначе
4695   Вызывает ClearDetailObject()
4698 Вызывает CacheNameLists()
```

<a id="sym-47575"></a>

## FControlRigBaseEditor::OnHierarchyModified

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 4702 · function

```
void FControlRigBaseEditor::OnHierarchyModified(ERigHierarchyNotification InNotif,URigHierarchy * InHierarchy,const FRigNotificationSubject & InSubject)
```

AST · строки 4702–4846

```
4704 Объявляет — FControlRigAssetInterfacePtr RigBlueprint = GetControlRigAssetInterface();
4705 Если (RigBlueprint == nullptr)
4707   Завершает вызов без значения
4710 Если (RigBlueprint->GetRigVMAssetInterface()->bSuspendAllNotifications)
4712   Завершает вызов без значения
4715 Если (InHierarchy != RigBlueprint->GetHierarchy())
4717   Завершает вызов без значения
4720 Объявляет — const FRigBaseElement* InElement = InSubject.Element;
4721 Объявляет — const FRigBaseComponent* InComponent = InSubject.Component;
4723 Выбор ветви — switch(InNotif)
4725   Ветка ERigHierarchyNotification::ElementAdded
4727     Если (!RigBlueprint->IsModularRig())
4729       Если (InElement->GetType() == ERigElementType::Connector)
4731         Если (InHierarchy->GetConnectors().Num() == 1)
4733           Объявляет — FNotificationInfo Info(LOCTEXT("FirstConnectorEncountered", "Looks like you have added the first connector. This rig will now be configured as a module, settings can be found in the class settings Hierarchy -> Module Settings."));
4734           Записывает в Info.bFireAndForget значение true
4735           Записывает в Info.FadeOutDuration значение 5.0f
4736           Записывает в Info.ExpireDuration значение 5.0f
4738           Объявляет — TSharedPtr<SNotificationItem> NotificationPtr = FSlateNotificationManager::Get().AddNotification(Info);
4739           Вызывает NotificationPtr->SetCompletionState(SNotificationItem::CS_Success)
4741           Вызывает RigBlueprint->TurnIntoControlRigModule()
4747   Ветка ERigHierarchyNotification::ParentChanged
4748   Ветка ERigHierarchyNotification::HierarchyReset
4750     Вызывает OnHierarchyChanged()
4751     Выходит из ближайшего цикла или switch — break;
4753   Ветка ERigHierarchyNotification::ElementRemoved
4755     Объявляет — UEnum* RigElementTypeEnum = StaticEnum<ERigElementType>();
4756     Если (RigElementTypeEnum == nullptr)
4758       Завершает вызов без значения
4761     Вызывает CacheNameLists()
4763     Объявляет — const FString RemovedElementName = InElement->GetName();
4764     Объявляет — const ERigElementType RemovedElementType = InElement->GetType();
4766     Объявляет — TArray<UEdGraph*> EdGraphs;
4767     Вызывает RigBlueprint->GetRigVMAssetInterface()->GetAllEdGraphs(EdGraphs)
4769     Перебор — for (UEdGraph* Graph : EdGraphs)
4771       Объявляет — UControlRigGraph* RigGraph = Cast<UControlRigGraph>(Graph);
4772       Если (RigGraph == nullptr)
4774         Переходит к следующей итерации — continue;
4777       Перебор — for (UEdGraphNode* Node : RigGraph->Nodes)
4779         Если (UControlRigGraphNode* RigNode = Cast<UControlRigGraphNode>(Node))
4781           Если (URigVMNode* ModelNode = RigNode->GetModelNode())
4783             Объявляет — TArray<URigVMPin*> ModelPins = ModelNode->GetAllPinsRecursively();
4784             Перебор — for (URigVMPin* ModelPin : ModelPins)
4786               Если ((ModelPin->GetCPPType() == TEXT("FName") && ModelPin->GetCustomWidgetName() == TEXT("BoneName") && RemovedElementType == ERigElementType::Bone) || (ModelPin->GetCPPType() == TEXT("FName") && ModelPin->GetCustomWidgetName() == TEXT("ControlName") && RemovedElementType == ERigElementType::Control) || (ModelPin->GetCPPType() == TEXT("FName") && ModelPin->GetCustomWidgetName() == TEXT("SpaceName") && RemovedElementType == ERigElementType::Null) || (ModelPin->GetCPPType() == TEXT("FName") && ModelPin->GetCustomWidgetName() == TEXT("CurveName") && RemovedElementType == ERigElementType::Curve) || (ModelPin->GetCPPType() == TEXT("FName") && ModelPin->GetCustomWidgetName() == TEXT("ConnectorName") && RemovedElementType == ERigElementType::Connector))
4792                 Если (ModelPin->GetDefaultValue() == RemovedElementName)
4794                   Вызывает RigNode->ReconstructNode()
4795                   Выходит из ближайшего цикла или switch — break;
4798               Иначе
4798                 Если (ModelPin->GetCPPTypeObject() == FRigElementKey::StaticStruct())
4800                   Если (URigVMPin* TypePin = ModelPin->FindSubPin(TEXT("Type")))
4802                     Объявляет — FString TypeStr = TypePin->GetDefaultValue();
4803                     Объявляет — int64 TypeValue = RigElementTypeEnum->GetValueByNameString(TypeStr);
4804                     Если (TypeValue == (int64)RemovedElementType)
4806                       Если (URigVMPin* NamePin = ModelPin->FindSubPin(TEXT("Name")))
4808                         Объявляет — FString NameStr = NamePin->GetDefaultValue();
4809                         Если (NameStr == RemovedElementName)
4811                           Вызывает RigNode->ReconstructNode()
4812                           Выходит из ближайшего цикла или switch — break;
4824     Вызывает OnHierarchyChanged()
4825     Выходит из ближайшего цикла или switch — break;
4827   Ветка ERigHierarchyNotification::ElementRenamed
4829     Вызывает OnHierarchyChanged()
4831     Выходит из ближайшего цикла или switch — break;
4833   Ветка ERigHierarchyNotification::ComponentAdded
4834   Ветка ERigHierarchyNotification::ComponentRemoved
4835   Ветка ERigHierarchyNotification::ComponentRenamed
4836   Ветка ERigHierarchyNotification::ComponentReparented
4838     Вызывает OnHierarchyChanged()
4839     Выходит из ближайшего цикла или switch — break;
4841   Ветка default
4843     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-47576"></a>

## FControlRigBaseEditor::OnHierarchyModified_AnyThread

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 4848 · function

```
void FControlRigBaseEditor::OnHierarchyModified_AnyThread(ERigHierarchyNotification InNotif,URigHierarchy * InHierarchy,const FRigNotificationSubject & InSubject)
```

AST · строки 4848–5028

```
4850 Если (bIsConstructionEventRunning)
4852   Завершает вызов без значения
4855 Если (SchematicViewport)
4857   Вызывает SchematicModel->OnHierarchyModified(InNotif, InHierarchy, InSubject)
4860 Объявляет — FRigElementKey Key;
4861 Объявляет — FName ComponentName = NAME_None;
4862 Если (InSubject.Element)
4864   Записывает в Key значение InSubject.Element->GetKey()
4866 Иначе
4866   Если (InSubject.Component)
4868     Записывает в Key значение InSubject.Component->GetElementKey()
4869     Записывает в ComponentName значение InSubject.Component->GetFName()
4872 Если (IsInGameThread())
4874   Объявляет — FControlRigAssetInterfacePtr RigBlueprint = GetControlRigAssetInterface();
4875   Вызывает check(RigBlueprint)
4877   Если (RigBlueprint->GetRigVMAssetInterface()->bSuspendAllNotifications)
4879     Завершает вызов без значения
4883 Объявляет — TWeakObjectPtr<URigHierarchy> WeakHierarchy = InHierarchy;
4884 Объявляет — auto Task = [this, InNotif, WeakHierarchy, Key, ComponentName]() { if(!WeakHierarchy.IsValid()) { return; } FRigBaseComponent* Component = nullptr; FRigBaseElement* Element = WeakHierarchy.Get()->Find(Key); if(Element) { Component = Element->FindComponent(ComponentName); } switch(InNotif) { case ERigHierarchyNotification::ElementSelected: case ERigHierarchyNotification::ElementDeselected: { if(Element) { const bool bSelected = InNotif == ERigHierarchyNotification::ElementSelected; if (Element->GetType() == ERigElementType::Bone) { SynchronizeViewportBoneSelection(); } if (bSelected) { SetDetailViewForRigElements(); } else { TArray<FRigElementKey> CurrentSelection = GetHierarchyBeingDebugged()->GetSelectedKeys(); if (CurrentSelection.Num() > 0) { if(FRigBaseElement* LastSelectedElement = WeakHierarchy.Get()->Find(CurrentSelection.Last())) { OnHierarchyModified(ERigHierarchyNotification::ElementSelected, WeakHierarchy.Get(), LastSelectedElement); } } else { // only clear the details if we are not looking at a transient control if (UControlRig* DebuggedControlRig = Cast<UControlRig>(GetRigVMAssetInterface()->GetObjectBeingDebugged())) { if(DebuggedControlRig->RigUnitManipulationInfos.IsEmpty()) { ClearDetailObject(); } } } } } break; } case ERigHierarchyNotification::ElementAdded: case ERigHierarchyNotification::ElementRemoved: case ERigHierarchyNotification::ElementRenamed: { if (Key.IsValid() && Key.Type == ERigElementType::Connector) { FControlRigAssetInterfacePtr RigBlueprint = GetControlRigAssetInterface(); check(RigBlueprint); RigBlueprint->UpdateExposedModuleConnectors(); RigBlueprint->RecompileModularRig(); } // Fallthrough to next case } case ERigHierarchyNotification::ParentChanged: case ERigHierarchyNotification::HierarchyReset: { CacheNameLists(); break; } case ERigHierarchyNotification::ControlSettingChanged: { if(DetailViewShowsRigElement(Key)) { FControlRigAssetInterfacePtr RigBlueprint = GetControlRigAssetInterface(); check(RigBlueprint); const FRigControlElement* SourceControlElement = Cast<FRigControlElement>(Element); FRigControlElement* TargetControlElement = RigBlueprint->GetHierarchy()->Find<FRigControlElement>(Key); if(SourceControlElement && TargetControlElement) { TargetControlElement->Settings = SourceControlElement->Settings; } } break; } case ERigHierarchyNotification::ControlShapeTransformChanged: { if(DetailViewShowsRigElement(Key)) { FControlRigAssetInterfacePtr RigBlueprint = GetControlRigAssetInterface(); check(RigBlueprint); FRigControlElement* SourceControlElement = Cast<FRigControlElement>(Element); if(SourceControlElement) { FTransform InitialShapeTransform = WeakHierarchy.Get()->GetControlShapeTransform(SourceControlElement, ERigTransformType::InitialLocal); // set current shape transform = initial shape transform so that the viewport reflects this change WeakHierarchy.Get()->SetControlShapeTransform(SourceControlElement, InitialShapeTransform, ERigTransformType::CurrentLocal, false); RigBlueprint->GetHierarchy()->SetControlShapeTransform(Key, WeakHierarchy.Get()->GetControlShapeTransform(SourceControlElement, ERigTransformType::InitialLocal), true); RigBlueprint->GetHierarchy()->SetControlShapeTransform(Key, WeakHierarchy.Get()->GetControlShapeTransform(SourceControlElement, ERigTransformType::CurrentLocal), false); RigBlueprint->Modify(); RigBlueprint.GetObject()->MarkPackageDirty(); } } break; } case ERigHierarchyNotification::ConnectorSettingChanged: { FControlRigAssetInterfacePtr RigBlueprint = GetControlRigAssetInterface(); check(RigBlueprint); RigBlueprint->UpdateExposedModuleConnectors(); RigBlueprint->RecompileModularRig(); break; } default: { break; } } };
5017 Если (IsInGameThread())
5019   Вызывает Task()
5021 Иначе
5023   Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [Task]() { Task(); })
```

<a id="sym-47577"></a>

## FControlRigBaseEditor::OnHierarchyModified_AnyThread::__anon01d72d0b3e02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 4885 · function

```
FControlRigBaseEditor::OnHierarchyModified_AnyThread::__anon01d72d0b3e02()
```

Лямбда AST · строки 4885–5015

```
4884 Захват лямбды — [this, InNotif, WeakHierarchy, Key, ComponentName]
4886 Если (!WeakHierarchy.IsValid())
4888   Завершает вызов без значения
4891 Объявляет — FRigBaseComponent* Component = nullptr;
4892 Объявляет — FRigBaseElement* Element = WeakHierarchy.Get()->Find(Key);
4893 Если (Element)
4895   Записывает в Component значение Element->FindComponent(ComponentName)
4898 Выбор ветви — switch(InNotif)
4900   Ветка ERigHierarchyNotification::ElementSelected
4901   Ветка ERigHierarchyNotification::ElementDeselected
4903     Если (Element)
4905       Объявляет — const bool bSelected = InNotif == ERigHierarchyNotification::ElementSelected;
4907       Если (Element->GetType() == ERigElementType::Bone)
4909         Вызывает SynchronizeViewportBoneSelection()
4912       Если (bSelected)
4914         Вызывает SetDetailViewForRigElements()
4916       Иначе
4918         Объявляет — TArray<FRigElementKey> CurrentSelection = GetHierarchyBeingDebugged()->GetSelectedKeys();
4919         Если (CurrentSelection.Num() > 0)
4921           Если (FRigBaseElement* LastSelectedElement = WeakHierarchy.Get()->Find(CurrentSelection.Last()))
4923             Вызывает OnHierarchyModified(ERigHierarchyNotification::ElementSelected, WeakHierarchy.Get(), LastSelectedElement)
4926         Иначе
4929           Если (UControlRig* DebuggedControlRig = Cast<UControlRig>(GetRigVMAssetInterface()->GetObjectBeingDebugged()))
4931             Если (DebuggedControlRig->RigUnitManipulationInfos.IsEmpty())
4933               Вызывает ClearDetailObject()
4939     Выходит из ближайшего цикла или switch — break;
4941   Ветка ERigHierarchyNotification::ElementAdded
4942   Ветка ERigHierarchyNotification::ElementRemoved
4943   Ветка ERigHierarchyNotification::ElementRenamed
4945     Если (Key.IsValid() && Key.Type == ERigElementType::Connector)
4947       Объявляет — FControlRigAssetInterfacePtr RigBlueprint = GetControlRigAssetInterface();
4948       Вызывает check(RigBlueprint)
4949       Вызывает RigBlueprint->UpdateExposedModuleConnectors()
4950       Вызывает RigBlueprint->RecompileModularRig()
4954   Ветка ERigHierarchyNotification::ParentChanged
4955   Ветка ERigHierarchyNotification::HierarchyReset
4957     Вызывает CacheNameLists()
4958     Выходит из ближайшего цикла или switch — break;
4960   Ветка ERigHierarchyNotification::ControlSettingChanged
4962     Если (DetailViewShowsRigElement(Key))
4964       Объявляет — FControlRigAssetInterfacePtr RigBlueprint = GetControlRigAssetInterface();
4965       Вызывает check(RigBlueprint)
4967       Объявляет — const FRigControlElement* SourceControlElement = Cast<FRigControlElement>(Element);
4968       Объявляет — FRigControlElement* TargetControlElement = RigBlueprint->GetHierarchy()->Find<FRigControlElement>(Key);
4970       Если (SourceControlElement && TargetControlElement)
4972         Записывает в TargetControlElement->Settings значение SourceControlElement->Settings
4975     Выходит из ближайшего цикла или switch — break;
4977   Ветка ERigHierarchyNotification::ControlShapeTransformChanged
4979     Если (DetailViewShowsRigElement(Key))
4981       Объявляет — FControlRigAssetInterfacePtr RigBlueprint = GetControlRigAssetInterface();
4982       Вызывает check(RigBlueprint)
4984       Объявляет — FRigControlElement* SourceControlElement = Cast<FRigControlElement>(Element);
4985       Если (SourceControlElement)
4987         Объявляет — FTransform InitialShapeTransform = WeakHierarchy.Get()->GetControlShapeTransform(SourceControlElement, ERigTransformType::InitialLocal);
4990         Вызывает WeakHierarchy.Get()->SetControlShapeTransform(SourceControlElement, InitialShapeTransform, ERigTransformType::CurrentLocal, false)
4992         Вызывает RigBlueprint->GetHierarchy()->SetControlShapeTransform(Key, WeakHierarchy.Get()->GetControlShapeTransform(SourceControlElement, ERigTransformType::InitialLocal), true)
4993         Вызывает RigBlueprint->GetHierarchy()->SetControlShapeTransform(Key, WeakHierarchy.Get()->GetControlShapeTransform(SourceControlElement, ERigTransformType::CurrentLocal), false)
4995         Вызывает RigBlueprint->Modify()
4996         Вызывает RigBlueprint.GetObject()->MarkPackageDirty()
4999     Выходит из ближайшего цикла или switch — break;
5001   Ветка ERigHierarchyNotification::ConnectorSettingChanged
5003     Объявляет — FControlRigAssetInterfacePtr RigBlueprint = GetControlRigAssetInterface();
5004     Вызывает check(RigBlueprint)
5005     Вызывает RigBlueprint->UpdateExposedModuleConnectors()
5006     Вызывает RigBlueprint->RecompileModularRig()
5007     Выходит из ближайшего цикла или switch — break;
5009   Ветка default
5011     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-47578"></a>

## FControlRigBaseEditor::OnHierarchyModified_AnyThread::__anon01d72d0b3f02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 5024 · function

```
FControlRigBaseEditor::OnHierarchyModified_AnyThread::__anon01d72d0b3f02()
```

Лямбда AST · строки 5024–5026

```
5023 Захват лямбды — [Task]
5025 Вызывает Task()
```

<a id="sym-47579"></a>

## FControlRigBaseEditor::HandleRigTypeChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 5030 · function

```
void FControlRigBaseEditor::HandleRigTypeChanged(FControlRigAssetInterfacePtr InBlueprint)
```

Передаёт управление Compile без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 5030–5036

```
5035 Вызывает Compile()
```

<a id="sym-47580"></a>

## FControlRigBaseEditor::HandleModularRigModified

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 5038 · function

```
void FControlRigBaseEditor::HandleModularRigModified(EModularRigNotification InNotification,const FRigModuleReference * InModule)
```

AST · строки 5038–5088

```
5040 Объявляет — FControlRigAssetInterfacePtr RigBlueprint = GetControlRigAssetInterface();
5041 Если (RigBlueprint == nullptr)
5043   Завершает вызов без значения
5046 Объявляет — UModularRigController* ModularRigController = RigBlueprint->GetModularRigController();
5047 Если (ModularRigController == nullptr)
5049   Завершает вызов без значения
5052 Выбор ветви — switch(InNotification)
5054   Ветка EModularRigNotification::ModuleAdded
5056     Вызывает ModularRigController->SelectModule(InModule->Name)
5057     Выходит из ближайшего цикла или switch — break;
5059   Ветка EModularRigNotification::ModuleRemoved
5061     Если (DetailViewShowsAnyRigModule())
5063       Вызывает ClearDetailObject()
5067     Выходит из ближайшего цикла или switch — break;
5069   Ветка EModularRigNotification::ModuleReparented
5070   Ветка EModularRigNotification::ModuleReordered
5071   Ветка EModularRigNotification::ModuleRenamed
5073     Выходит из ближайшего цикла или switch — break;
5075   Ветка EModularRigNotification::ConnectionChanged
5078     Выходит из ближайшего цикла или switch — break;
5080   Ветка EModularRigNotification::ModuleSelected
5081   Ветка EModularRigNotification::ModuleDeselected
5083     Записывает в ModulesSelected значение ModularRigController->GetSelectedModules()
5084     Вызывает SetDetailViewForRigModules(ModulesSelected)
5085     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-47581"></a>

## FControlRigBaseEditor::HandlePostCompileModularRigs

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 5090 · function

```
void FControlRigBaseEditor::HandlePostCompileModularRigs(FRigVMEditorAssetInterfacePtr InBlueprint)
```

Передаёт управление RefreshDetailView без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 5090–5093

```
5092 Вызывает RefreshDetailView()
```

<a id="sym-47582"></a>

## FControlRigBaseEditor::SwapModuleWithinAsset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 5095 · function

```
void FControlRigBaseEditor::SwapModuleWithinAsset()
```

AST · строки 5095–5184

```
5097 Объявляет — const FControlRigAssetInterfacePtr Blueprint = GetControlRigAssetInterface();
5098 Объявляет — const FAssetData Asset = UE::RigVM::Editor::Tools::FindAssetFromAnyPath(GetRigVMAssetInterface()->GetObject()->GetPathName(), true);
5099 Объявляет — SRigVMSwapAssetReferencesWidget::FArguments WidgetArgs;
5101 Объявляет — FRigVMAssetDataFilter FilterModules = FRigVMAssetDataFilter::CreateLambda([](const FAssetData& AssetData) { return IControlRigEditorAssetInterface::GetRigType(AssetData) == EControlRigType::RigModule; });
5105 Объявляет — FRigVMAssetDataFilter FilterSourceModules = FRigVMAssetDataFilter::CreateLambda([Blueprint](const FAssetData& AssetData) { if (Blueprint) { return !Blueprint->GetModularRigModel().FindModuleInstancesOfClass(AssetData).IsEmpty(); } return false; });
5114 Объявляет — TArray<FRigVMAssetDataFilter> SourceFilters = {FilterModules, FilterSourceModules};
5115 Объявляет — TArray<FRigVMAssetDataFilter> TargetFilters = {FilterModules};
5117 Вызывает WidgetArgs .EnableUndo(true) .CloseOnSuccess(true) .OnGetReferences_Lambda([Blueprint, Asset](const FAssetData& InReferencedAsset) -> TArray<FSoftObjectPath> { TArray<FSoftObjectPath> Result; FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")); IAssetRegistry& AssetRegistry = AssetRegistryModule.GetRegistry(); FControlRigAssetStrongReference ReferencedAsset; if (FControlRigAssetInterfacePtr ReferencedBlueprint = InReferencedAsset.GetAsset()) { ReferencedAsset = ReferencedBlueprint->GetControlRigAssetReference(); } if (Blueprint) { if (Blueprint->IsModularRig()) { TArray<const FRigModuleReference*> Modules = Blueprint->GetModularRigModel().FindModuleInstancesOfClass(ReferencedAsset.GetEditorAsset()); for (const FRigModuleReference* Module : Modules) { FSoftObjectPath ModulePath = Asset.GetSoftObjectPath(); ModulePath.SetSubPathString(Module->GetModulePath().GetPath()); Result.Add(ModulePath); } } } return Result; }) .OnSwapReference_Lambda([](const FSoftObjectPath& ModulePath, const FAssetData& NewModuleAsset) -> bool { FControlRigAssetStrongReference NewModuleClass; if (const FControlRigAssetInterfacePtr ModuleBlueprint = NewModuleAsset.GetAsset()) { NewModuleClass = ModuleBlueprint->GetControlRigAssetReference(); } else if (UControlRigBlueprintGeneratedClass* GeneratedClass = Cast<UControlRigBlueprintGeneratedClass>(NewModuleAsset.GetAsset())) { NewModuleClass.Set(TSubclassOf<UControlRig>(GeneratedClass)); } else if (UControlRigRuntimeAsset* RuntimeAsset = Cast<UControlRigRuntimeAsset>(NewModuleAsset.GetAsset())) { NewModuleClass.Set(RuntimeAsset); } if (NewModuleClass.IsValid()) { if (FControlRigAssetInterfacePtr RigBlueprint = ModulePath.GetWithoutSubPath().ResolveObject()) { if(const FRigModuleReference* Module = RigBlueprint->GetModularRigModel().FindModuleByPath(ModulePath.GetSubPathString())) { return RigBlueprint->GetModularRigController()->SwapModuleSource(Module->Name, NewModuleClass); } } } return false; }) .SourceAssetFilters(SourceFilters) .TargetAssetFilters(TargetFilters)
5178 Объявляет — const TSharedRef<SRigVMBulkEditDialog<SRigVMSwapAssetReferencesWidget>> SwapModulesDialog = SNew(SRigVMBulkEditDialog<SRigVMSwapAssetReferencesWidget>) .WindowSize(FVector2D(800.0f, 640.0f)) .WidgetArgs(WidgetArgs);
5183 Вызывает SwapModulesDialog->ShowNormal()
```

<a id="sym-47583"></a>

## FControlRigBaseEditor::SwapModuleWithinAsset::__anon01d72d0b4002

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 5102 · function

```
FControlRigBaseEditor::SwapModuleWithinAsset::__anon01d72d0b4002(const FAssetData& AssetData)
```

Лямбда AST · строки 5102–5104

```
5101 Захват лямбды — []
5103 Возвращает IControlRigEditorAssetInterface::GetRigType(AssetData) == EControlRigType::RigModule
```

<a id="sym-47584"></a>

## FControlRigBaseEditor::SwapModuleWithinAsset::__anon01d72d0b4102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 5106 · function

```
FControlRigBaseEditor::SwapModuleWithinAsset::__anon01d72d0b4102(const FAssetData& AssetData)
```

Лямбда AST · строки 5106–5112

```
5105 Захват лямбды — [Blueprint]
5107 Если (Blueprint)
5109   Возвращает !Blueprint->GetModularRigModel().FindModuleInstancesOfClass(AssetData).IsEmpty()
5111 Возвращает false
```

<a id="sym-47585"></a>

## FControlRigBaseEditor::SwapModuleWithinAsset::__anon01d72d0b4202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 5121 · function

```
TArray<FSoftObjectPath> FControlRigBaseEditor::SwapModuleWithinAsset::__anon01d72d0b4202(const FAssetData& InReferencedAsset)
```

Лямбда AST · строки 5121–5147

```
5120 Захват лямбды — [Blueprint, Asset]
5122 Объявляет — TArray<FSoftObjectPath> Result;
5123 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
5124 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.GetRegistry();
5126 Объявляет — FControlRigAssetStrongReference ReferencedAsset;
5127 Если (FControlRigAssetInterfacePtr ReferencedBlueprint = InReferencedAsset.GetAsset())
5129   Записывает в ReferencedAsset значение ReferencedBlueprint->GetControlRigAssetReference()
5132 Если (Blueprint)
5134   Если (Blueprint->IsModularRig())
5136     Объявляет — TArray<const FRigModuleReference*> Modules = Blueprint->GetModularRigModel().FindModuleInstancesOfClass(ReferencedAsset.GetEditorAsset());
5137     Перебор — for (const FRigModuleReference* Module : Modules)
5139       Объявляет — FSoftObjectPath ModulePath = Asset.GetSoftObjectPath();
5140       Вызывает ModulePath.SetSubPathString(Module->GetModulePath().GetPath())
5141       Вызывает Result.Add(ModulePath)
5146 Возвращает Result
```

<a id="sym-47586"></a>

## FControlRigBaseEditor::SwapModuleWithinAsset::__anon01d72d0b4302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 5149 · function

```
bool FControlRigBaseEditor::SwapModuleWithinAsset::__anon01d72d0b4302(const FSoftObjectPath& ModulePath, const FAssetData& NewModuleAsset)
```

Лямбда AST · строки 5149–5174

```
5148 Захват лямбды — []
5150 Объявляет — FControlRigAssetStrongReference NewModuleClass;
5151 Если (const FControlRigAssetInterfacePtr ModuleBlueprint = NewModuleAsset.GetAsset())
5153   Записывает в NewModuleClass значение ModuleBlueprint->GetControlRigAssetReference()
5155 Иначе
5155   Если (UControlRigBlueprintGeneratedClass* GeneratedClass = Cast<UControlRigBlueprintGeneratedClass>(NewModuleAsset.GetAsset()))
5157     Вызывает NewModuleClass.Set(TSubclassOf<UControlRig>(GeneratedClass))
5159   Иначе
5159     Если (UControlRigRuntimeAsset* RuntimeAsset = Cast<UControlRigRuntimeAsset>(NewModuleAsset.GetAsset()))
5161       Вызывает NewModuleClass.Set(RuntimeAsset)
5163 Если (NewModuleClass.IsValid())
5165   Если (FControlRigAssetInterfacePtr RigBlueprint = ModulePath.GetWithoutSubPath().ResolveObject())
5167     Если (const FRigModuleReference* Module = RigBlueprint->GetModularRigModel().FindModuleByPath(ModulePath.GetSubPathString()))
5169       Возвращает RigBlueprint->GetModularRigController()->SwapModuleSource(Module->Name, NewModuleClass)
5173 Возвращает false
```

<a id="sym-47587"></a>

## FControlRigBaseEditor::SwapModuleAcrossProject

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 5186 · function

```
void FControlRigBaseEditor::SwapModuleAcrossProject()
```

AST · строки 5186–5239

```
5188 Объявляет — const FControlRigAssetInterfacePtr Blueprint = GetControlRigAssetInterface();
5189 Объявляет — const FAssetData Asset = UE::RigVM::Editor::Tools::FindAssetFromAnyPath(GetRigVMAssetInterface()->GetObject()->GetPathName(), true);
5190 Объявляет — SRigVMSwapAssetReferencesWidget::FArguments WidgetArgs;
5192 Объявляет — FRigVMAssetDataFilter FilterModules = FRigVMAssetDataFilter::CreateLambda([](const FAssetData& AssetData) { return IControlRigEditorAssetInterface::GetRigType(AssetData) == EControlRigType::RigModule; });
5197 Объявляет — TArray<FRigVMAssetDataFilter> TargetFilters = {FilterModules};
5199 Вызывает WidgetArgs .EnableUndo(false) .CloseOnSuccess(true) .OnGetReferences_Lambda([Blueprint, Asset](const FAssetData& ReferencedAsset) -> TArray<FSoftObjectPath> { return IControlRigEditorAssetInterface::GetReferencesToRigModule(Asset); }) .OnSwapReference_Lambda([](const FSoftObjectPath& ModulePath, const FAssetData& NewModuleAsset) -> bool { FControlRigAssetStrongReference NewModuleClass; if (const FControlRigAssetInterfacePtr ModuleBlueprint = NewModuleAsset.GetAsset()) { NewModuleClass = ModuleBlueprint->GetControlRigAssetReference(); } else if (UControlRigBlueprintGeneratedClass* GeneratedClass = Cast<UControlRigBlueprintGeneratedClass>(NewModuleAsset.GetAsset())) { NewModuleClass.Set(TSubclassOf<UControlRig>(GeneratedClass)); } else if (UControlRigRuntimeAsset* RuntimeAsset = Cast<UControlRigRuntimeAsset>(NewModuleAsset.GetAsset())) { NewModuleClass.Set(RuntimeAsset); } if (NewModuleClass.IsValid()) { if (FControlRigAssetInterfacePtr RigBlueprint = ModulePath.GetWithoutSubPath().ResolveObject()) { return RigBlueprint->GetModularRigController()->SwapModuleSource(*ModulePath.GetSubPathString(), NewModuleClass); } } return false; }) .Source(Asset) .TargetAssetFilters(TargetFilters)
5233 Объявляет — const TSharedRef<SRigVMBulkEditDialog<SRigVMSwapAssetReferencesWidget>> SwapModulesDialog = SNew(SRigVMBulkEditDialog<SRigVMSwapAssetReferencesWidget>) .WindowSize(FVector2D(800.0f, 640.0f)) .WidgetArgs(WidgetArgs);
5238 Вызывает SwapModulesDialog->ShowNormal()
```

<a id="sym-47588"></a>

## FControlRigBaseEditor::SwapModuleAcrossProject::__anon01d72d0b4402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 5193 · function

```
FControlRigBaseEditor::SwapModuleAcrossProject::__anon01d72d0b4402(const FAssetData& AssetData)
```

Лямбда AST · строки 5193–5195

```
5192 Захват лямбды — []
5194 Возвращает IControlRigEditorAssetInterface::GetRigType(AssetData) == EControlRigType::RigModule
```

<a id="sym-47589"></a>

## FControlRigBaseEditor::SwapModuleAcrossProject::__anon01d72d0b4502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 5203 · function

```
TArray<FSoftObjectPath> FControlRigBaseEditor::SwapModuleAcrossProject::__anon01d72d0b4502(const FAssetData& ReferencedAsset)
```

Лямбда AST · строки 5203–5205

```
5202 Захват лямбды — [Blueprint, Asset]
5204 Возвращает IControlRigEditorAssetInterface::GetReferencesToRigModule(Asset)
```

<a id="sym-47590"></a>

## FControlRigBaseEditor::SwapModuleAcrossProject::__anon01d72d0b4602

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 5207 · function

```
bool FControlRigBaseEditor::SwapModuleAcrossProject::__anon01d72d0b4602(const FSoftObjectPath& ModulePath, const FAssetData& NewModuleAsset)
```

Лямбда AST · строки 5207–5229

```
5206 Захват лямбды — []
5208 Объявляет — FControlRigAssetStrongReference NewModuleClass;
5209 Если (const FControlRigAssetInterfacePtr ModuleBlueprint = NewModuleAsset.GetAsset())
5211   Записывает в NewModuleClass значение ModuleBlueprint->GetControlRigAssetReference()
5213 Иначе
5213   Если (UControlRigBlueprintGeneratedClass* GeneratedClass = Cast<UControlRigBlueprintGeneratedClass>(NewModuleAsset.GetAsset()))
5215     Вызывает NewModuleClass.Set(TSubclassOf<UControlRig>(GeneratedClass))
5217   Иначе
5217     Если (UControlRigRuntimeAsset* RuntimeAsset = Cast<UControlRigRuntimeAsset>(NewModuleAsset.GetAsset()))
5219       Вызывает NewModuleClass.Set(RuntimeAsset)
5221 Если (NewModuleClass.IsValid())
5223   Если (FControlRigAssetInterfacePtr RigBlueprint = ModulePath.GetWithoutSubPath().ResolveObject())
5225     Возвращает RigBlueprint->GetModularRigController()->SwapModuleSource(*ModulePath.GetSubPathString(), NewModuleClass)
5228 Возвращает false
```

<a id="sym-47591"></a>

## FControlRigBaseEditor::SynchronizeViewportBoneSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 5241 · function

```
void FControlRigBaseEditor::SynchronizeViewportBoneSelection()
```

AST · строки 5241–5264

```
5243 Объявляет — FControlRigAssetInterfacePtr RigBlueprint = GetControlRigAssetInterface();
5244 Если (RigBlueprint == nullptr)
5246   Завершает вызов без значения
5249 Объявляет — UControlRigSkeletalMeshComponent* EditorSkelComp = Cast<UControlRigSkeletalMeshComponent>(GetPersonaToolkit()->GetPreviewScene()->GetPreviewMeshComponent());
5250 Если (EditorSkelComp)
5252   Вызывает EditorSkelComp->BonesOfInterest.Reset()
5254   Объявляет — TArray<const FRigBaseElement*> SelectedBones = GetHierarchyBeingDebugged()->GetSelectedElements(ERigElementType::Bone);
5255   Перебор — for (const FRigBaseElement* SelectedBone : SelectedBones)
5257     Объявляет — const int32 BoneIndex = EditorSkelComp->GetReferenceSkeleton().FindBoneIndex(SelectedBone->GetFName());
5258     Если (BoneIndex != INDEX_NONE)
5260       Вызывает EditorSkelComp->BonesOfInterest.AddUnique(BoneIndex)
```

<a id="sym-47592"></a>

## FControlRigBaseEditor::UpdateBoneModification

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 5266 · function

```
void FControlRigBaseEditor::UpdateBoneModification(FName BoneName,const FTransform & LocalTransform)
```

AST · строки 5266–5292

```
5268 Если (UControlRig* ControlRig = GetControlRig())
5270   Если (PreviewInstance)
5272     Если (FAnimNode_ModifyBone* Modify = PreviewInstance->FindModifiedBone(BoneName))
5274       Записывает в Modify->Translation значение LocalTransform.GetTranslation()
5275       Записывает в Modify->Rotation значение LocalTransform.GetRotation().Rotator()
5276       Записывает в Modify->TranslationSpace значение EBoneControlSpace::BCS_ParentBoneSpace
5277       Записывает в Modify->RotationSpace значение EBoneControlSpace::BCS_ParentBoneSpace
5281   Объявляет — TMap<FName, FTransform>* TransformOverrideMap = &ControlRig->TransformOverrideForUserCreatedBones;
5282   Если (UControlRig* DebuggedControlRig = Cast<UControlRig>(GetRigVMAssetInterface()->GetObjectBeingDebugged()))
5284     Записывает в TransformOverrideMap значение &DebuggedControlRig->TransformOverrideForUserCreatedBones
5287   Если (FTransform* Transform = TransformOverrideMap->Find(BoneName))
5289     Записывает в *Transform значение LocalTransform
```

<a id="sym-47593"></a>

## FControlRigBaseEditor::RemoveBoneModification

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 5294 · function

```
void FControlRigBaseEditor::RemoveBoneModification(FName BoneName)
```

AST · строки 5294–5311

```
5296 Если (UControlRig* ControlRig = GetControlRig())
5298   Если (PreviewInstance)
5300     Вызывает PreviewInstance->RemoveBoneModification(BoneName)
5303   Объявляет — TMap<FName, FTransform>* TransformOverrideMap = &ControlRig->TransformOverrideForUserCreatedBones;
5304   Если (UControlRig* DebuggedControlRig = Cast<UControlRig>(GetRigVMAssetInterface()->GetObjectBeingDebugged()))
5306     Записывает в TransformOverrideMap значение &DebuggedControlRig->TransformOverrideForUserCreatedBones
5309   Вызывает TransformOverrideMap->Remove(BoneName)
```

<a id="sym-47594"></a>

## FControlRigBaseEditor::ResetAllBoneModification

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 5313 · function

```
void FControlRigBaseEditor::ResetAllBoneModification()
```

AST · строки 5313–5330

```
5315 Если (UControlRig* ControlRig = GetControlRig())
5317   Если (IsValid(PreviewInstance))
5319     Вызывает PreviewInstance->ResetModifiedBone()
5322   Объявляет — TMap<FName, FTransform>* TransformOverrideMap = &ControlRig->TransformOverrideForUserCreatedBones;
5323   Если (UControlRig* DebuggedControlRig = Cast<UControlRig>(GetRigVMAssetInterface()->GetObjectBeingDebugged()))
5325     Записывает в TransformOverrideMap значение &DebuggedControlRig->TransformOverrideForUserCreatedBones
5328   Вызывает TransformOverrideMap->Reset()
```

<a id="sym-47595"></a>

## FControlRigBaseEditor::GetEditMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 5332 · function

```
FControlRigEditorEditMode * FControlRigBaseEditor::GetEditMode() const
```

AST · строки 5332–5339

```
5334 Если (IsModularRig())
5336   Возвращает static_cast<FModularRigEditorEditMode*>(GetEditorModeManagerImpl().GetActiveMode(GetEditorModeNameImpl()))
5338 Возвращает static_cast<FControlRigEditorEditMode*>(GetEditorModeManagerImpl().GetActiveMode(GetEditorModeNameImpl()))
```

<a id="sym-47596"></a>

## FControlRigBaseEditor::OnCurveContainerChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 5342 · function

```
void FControlRigBaseEditor::OnCurveContainerChanged()
```

AST с фрагментами · строки 5342–5367

```
5344 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
5346 Вызывает ClearDetailObject()
5348 Вызывает GetControlRigAssetInterface()->GetRigVMAssetInterface()->MarkAssetAsModified()
5350 Объявляет — UControlRigSkeletalMeshComponent* EditorSkelComp = Cast<UControlRigSkeletalMeshComponent>(GetPersonaToolkit()->GetPreviewScene()->GetPreviewMeshComponent());
5351 Если (EditorSkelComp)
5354   Вызывает EditorSkelComp->InitAnim(true)
5355   Вызывает UpdateRigVMHost()
5357 Вызывает CacheNameLists()
5360 Объявляет — FNotificationInfo Info(LOCTEXT("CurveContainerChangeHelpMessage", "CurveContainer has been successfully modified."));
5361 Записывает в Info.bFireAndForget значение true
5362 Записывает в Info.FadeOutDuration значение 5.0f
5363 Записывает в Info.ExpireDuration значение 5.0f
5365 Объявляет — TSharedPtr<SNotificationItem> NotificationPtr = FSlateNotificationManager::Get().AddNotification(Info);
5366 Вызывает NotificationPtr->SetCompletionState(SNotificationItem::CS_Success)
```

<a id="sym-47597"></a>

## FControlRigBaseEditor::CreateRigHierarchyToGraphDragAndDropMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 5369 · function

```
void FControlRigBaseEditor::CreateRigHierarchyToGraphDragAndDropMenu() const
```

AST · строки 5369–5788

```
5371 Объявляет — const FName MenuName = RigHierarchyToGraphDragAndDropMenuName;
5372 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
5374 Если (!ensure(ToolMenus))
5376   Завершает вызов без значения
5379 Если (!ToolMenus->IsMenuRegistered(MenuName))
5381   Объявляет — UToolMenu* Menu = ToolMenus->RegisterMenu(MenuName);
5383   Вызывает Menu->AddDynamicSection(NAME_None, FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { UControlRigContextMenuContext* MainContext = InMenu->FindContext<UControlRigContextMenuContext>(); if (IControlRigBaseEditor* ControlRigEditor = MainContext->GetControlRigEditor()) { const FControlRigRigHierarchyToGraphDragAndDropContext& DragDropContext = MainContext->GetRigHierarchyToGraphDragAndDropContext(); URigHierarchy* Hierarchy = ControlRigEditor->GetHierarchyBeingDebugged(); TArray<FRigElementKey> DraggedElements; TArray<FRigComponentKey> DraggedComponents; for(const FRigHierarchyKey& DraggedHierarchyKey : DragDropContext.DraggedHierarchyKeys) { if(DraggedHierarchyKey.IsElement()) { DraggedElements.Add(DraggedHierarchyKey.GetElement()); } if(DraggedHierarchyKey.IsComponent()) { DraggedComponents.Add(DraggedHierarchyKey.GetComponent()); } } UEdGraph* Graph = DragDropContext.Graph.Get(); const FVector2D& NodePosition = DragDropContext.NodePosition; if(DraggedComponents.Num() > 0) { const FText SectionText = FText::FromString(DragDropContext.GetSectionTitle()); FToolMenuSection& Section = InMenu->AddSection(NAME_None, SectionText); FText GetterLabel = LOCTEXT("GetComponent","Get Component"); FText GetterTooltip = LOCTEXT("GetComponent_ToolTip", "Getter For Component"); FText SetterLabel = LOCTEXT("SetComponent","Set Component"); FText SetterTooltip = LOCTEXT("SetComponent_ToolTip", "Setter For Component"); FToolMenuEntry GetComponentsEntry = FToolMenuEntry::InitMenuEntry( TEXT("GetComponents"), GetterLabel, GetterTooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(ControlRigEditor->SharedRef(), &FControlRigBaseEditor::HandleMakeComponentGetterSetter, true, DraggedComponents, Graph, NodePosition), FCanExecuteAction() ) ); GetComponentsEntry.InsertPosition.Name = NAME_None; GetComponentsEntry.InsertPosition.Position = EToolMenuInsertType::First; Section.AddEntry(GetComponentsEntry); FToolMenuEntry SetComponentsEntry = FToolMenuEntry::InitMenuEntry( TEXT("SetComponents"), SetterLabel, SetterTooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(ControlRigEditor->SharedRef(), &FControlRigBaseEditor::HandleMakeComponentGetterSetter, false, DraggedComponents, Graph, NodePosition), FCanExecuteAction() ) ); SetComponentsEntry.InsertPosition.Name = GetComponentsEntry.Name; SetComponentsEntry.InsertPosition.Position = EToolMenuInsertType::After; Section.AddEntry(SetComponentsEntry); } if(DraggedElements.Num() > 0) { ControlRigEditor->FilterDraggedKeys(DraggedElements, true); // if multiple types are selected, we show Get Elements/Set Elements bool bMultipleTypeSelected = false; ERigElementType LastType = DraggedElements[0].Type; uint8 DraggedTypes = 0; uint8 DraggedAnimationTypes = 2; for (const FRigElementKey& DraggedKey : DraggedElements) { if (DraggedKey.Type != LastType) { bMultipleTypeSelected = true; } else if(DraggedKey.Type == ERigElementType::Control) { if(const FRigControlElement* ControlElement = Hierarchy->Find<FRigControlElement>(DraggedKey)) { const uint8 DraggedAnimationType = ControlElement->IsAnimationChannel() ? 1 : 0; if(DraggedAnimationTypes == 2) { DraggedAnimationTypes = DraggedAnimationType; } else { if(DraggedAnimationTypes != DraggedAnimationType) { bMultipleTypeSelected = true; } } } } DraggedTypes = DraggedTypes | (uint8)DraggedKey.Type; } const FText SectionText = FText::FromString(DragDropContext.GetSectionTitle()); FToolMenuSection& Section = InMenu->AddSection(NAME_None, SectionText); FText GetterLabel = LOCTEXT("GetElement","Get Element"); FText GetterTooltip = LOCTEXT("GetElement_ToolTip", "Getter For Element"); FText SetterLabel = LOCTEXT("SetElement","Set Element"); FText SetterTooltip = LOCTEXT("SetElement_ToolTip", "Setter For Element"); // if multiple types are selected, we show Get Elements/Set Elements if (bMultipleTypeSelected) { GetterLabel = LOCTEXT("GetElements","Get Elements"); GetterTooltip = LOCTEXT("GetElements_ToolTip", "Getter For Elements"); SetterLabel = LOCTEXT("SetElements","Set Elements"); SetterTooltip = LOCTEXT("SetElements_ToolTip", "Setter For Elements"); } else { // otherwise, we show "Get Bone/NUll/Control" if ((DraggedTypes & (uint8)ERigElementType::Bone) != 0) { GetterLabel = LOCTEXT("GetBone","Get Bone"); GetterTooltip = LOCTEXT("GetBone_ToolTip", "Getter For Bone"); SetterLabel = LOCTEXT("SetBone","Set Bone"); SetterTooltip = LOCTEXT("SetBone_ToolTip", "Setter For Bone"); } else if ((DraggedTypes & (uint8)ERigElementType::Null) != 0) { GetterLabel = LOCTEXT("GetNull","Get Null"); GetterTooltip = LOCTEXT("GetNull_ToolTip", "Getter For Null"); SetterLabel = LOCTEXT("SetNull","Set Null"); SetterTooltip = LOCTEXT("SetNull_ToolTip", "Setter For Null"); } else if ((DraggedTypes & (uint8)ERigElementType::Control) != 0) { if(DraggedAnimationTypes == 0) { GetterLabel = LOCTEXT("GetControl","Get Control"); GetterTooltip = LOCTEXT("GetControl_ToolTip", "Getter For Control"); SetterLabel = LOCTEXT("SetControl","Set Control"); SetterTooltip = LOCTEXT("SetControl_ToolTip", "Setter For Control"); } else { GetterLabel = LOCTEXT("GetAnimationChannel","Get Animation Channel"); GetterTooltip = LOCTEXT("GetAnimationChannel_ToolTip", "Getter For Animation Channel"); SetterLabel = LOCTEXT("SetAnimationChannel","Set Animation Channel"); SetterTooltip = LOCTEXT("SetAnimationChannel_ToolTip", "Setter For Animation Channel"); } } else if ((DraggedTypes & (uint8)ERigElementType::Connector) != 0) { GetterLabel = LOCTEXT("GetConnector","Get Connector"); GetterTooltip = LOCTEXT("GetConnector_ToolTip", "Getter For Connector"); SetterLabel = LOCTEXT("SetConnector","Set Connector"); SetterTooltip = LOCTEXT("SetConnector_ToolTip", "Setter For Connector"); } } FToolMenuEntry GetElementsEntry = FToolMenuEntry::InitMenuEntry( TEXT("GetElements"), GetterLabel, GetterTooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(ControlRigEditor->SharedRef(), &FControlRigBaseEditor::HandleMakeElementGetterSetter, ERigElementGetterSetterType_Transform, true, DraggedElements, Graph, NodePosition), FCanExecuteAction() ) ); GetElementsEntry.InsertPosition.Name = NAME_None; GetElementsEntry.InsertPosition.Position = EToolMenuInsertType::First; Section.AddEntry(GetElementsEntry); FToolMenuEntry SetElementsEntry = FToolMenuEntry::InitMenuEntry( TEXT("SetElements"), SetterLabel, SetterTooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(ControlRigEditor->SharedRef(), &FControlRigBaseEditor::HandleMakeElementGetterSetter, ERigElementGetterSetterType_Transform, false, DraggedElements, Graph, NodePosition), FCanExecuteAction() ) ); SetElementsEntry.InsertPosition.Name = GetElementsEntry.Name; SetElementsEntry.InsertPosition.Position = EToolMenuInsertType::After; Section.AddEntry(SetElementsEntry); if (((DraggedTypes & (uint8)ERigElementType::Bone) != 0) || ((DraggedTypes & (uint8)ERigElementType::Control) != 0) || ((DraggedTypes & (uint8)ERigElementType::Null) != 0) || ((DraggedTypes & (uint8)ERigElementType::Connector) != 0)) { FToolMenuEntry& RotationTranslationSeparator = Section.AddSeparator(TEXT("RotationTranslationSeparator")); RotationTranslationSeparator.InsertPosition.Name = SetElementsEntry.Name; RotationTranslationSeparator.InsertPosition.Position = EToolMenuInsertType::After; FToolMenuEntry SetRotationEntry = FToolMenuEntry::InitMenuEntry( TEXT("SetRotation"), LOCTEXT("SetRotation","Set Rotation"), LOCTEXT("SetRotation_ToolTip","Setter for Rotation"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(ControlRigEditor->SharedRef(), &FControlRigBaseEditor::HandleMakeElementGetterSetter, ERigElementGetterSetterType_Rotation, false, DraggedElements, Graph, NodePosition), FCanExecuteAction() ) ); SetRotationEntry.InsertPosition.Name = RotationTranslationSeparator.Name; SetRotationEntry.InsertPosition.Position = EToolMenuInsertType::After; Section.AddEntry(SetRotationEntry); FToolMenuEntry SetTranslationEntry = FToolMenuEntry::InitMenuEntry( TEXT("SetTranslation"), LOCTEXT("SetTranslation","Set Translation"), LOCTEXT("SetTranslation_ToolTip","Setter for Translation"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(ControlRigEditor->SharedRef(), &FControlRigBaseEditor::HandleMakeElementGetterSetter, ERigElementGetterSetterType_Translation, false, DraggedElements, Graph, NodePosition), FCanExecuteAction() ) ); SetTranslationEntry.InsertPosition.Name = SetRotationEntry.Name; SetTranslationEntry.InsertPosition.Position = EToolMenuInsertType::After; Section.AddEntry(SetTranslationEntry); FToolMenuEntry AddOffsetEntry = FToolMenuEntry::InitMenuEntry( TEXT("AddOffset"), LOCTEXT("AddOffset","Add Offset"), LOCTEXT("AddOffset_ToolTip","Setter for Offset"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(ControlRigEditor->SharedRef(), &FControlRigBaseEditor::HandleMakeElementGetterSetter, ERigElementGetterSetterType_Offset, false, DraggedElements, Graph, NodePosition), FCanExecuteAction() ) ); AddOffsetEntry.InsertPosition.Name = SetTranslationEntry.Name; AddOffsetEntry.InsertPosition.Position = EToolMenuInsertType::After; Section.AddEntry(AddOffsetEntry); FToolMenuEntry& RelativeTransformSeparator = Section.AddSeparator(TEXT("RelativeTransformSeparator")); RelativeTransformSeparator.InsertPosition.Name = AddOffsetEntry.Name; RelativeTransformSeparator.InsertPosition.Position = EToolMenuInsertType::After; FToolMenuEntry GetRelativeTransformEntry = FToolMenuEntry::InitMenuEntry( TEXT("GetRelativeTransformEntry"), LOCTEXT("GetRelativeTransform", "Get Relative Transform"), LOCTEXT("GetRelativeTransform_ToolTip", "Getter for Relative Transform"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(ControlRigEditor->SharedRef(), &FControlRigBaseEditor::HandleMakeElementGetterSetter, ERigElementGetterSetterType_Relative, true, DraggedElements, Graph, NodePosition), FCanExecuteAction() ) ); GetRelativeTransformEntry.InsertPosition.Name = RelativeTransformSeparator.Name; GetRelativeTransformEntry.InsertPosition.Position = EToolMenuInsertType::After; Section.AddEntry(GetRelativeTransformEntry); FToolMenuEntry SetRelativeTransformEntry = FToolMenuEntry::InitMenuEntry( TEXT("SetRelativeTransformEntry"), LOCTEXT("SetRelativeTransform", "Set Relative Transform"), LOCTEXT("SetRelativeTransform_ToolTip", "Setter for Relative Transform"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(ControlRigEditor->SharedRef(), &FControlRigBaseEditor::HandleMakeElementGetterSetter, ERigElementGetterSetterType_Relative, false, DraggedElements, Graph, NodePosition), FCanExecuteAction() ) ); SetRelativeTransformEntry.InsertPosition.Name = GetRelativeTransformEntry.Name; SetRelativeTransformEntry.InsertPosition.Position = EToolMenuInsertType::After; Section.AddEntry(SetRelativeTransformEntry); } if (Hierarchy != nullptr) { FToolMenuEntry& ItemArraySeparator = Section.AddSeparator(TEXT("ItemArraySeparator")); ItemArraySeparator.InsertPosition.Name = TEXT("SetRelativeTransformEntry"), ItemArraySeparator.InsertPosition.Position = EToolMenuInsertType::After; FToolMenuEntry CreateItemArrayEntry = FToolMenuEntry::InitMenuEntry( TEXT("CreateItemArray"), LOCTEXT("CreateItemArray", "Create Item Array"), LOCTEXT("CreateItemArray_ToolTip", "Creates an item array from the selected elements in the hierarchy"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([ControlRigEditor, DraggedElements, NodePosition]() { if (URigVMController* Controller = ControlRigEditor->GetFocusedController()) { Controller->OpenUndoBracket(TEXT("Create Item Array From Selection")); const FRigVMDispatchFactory* ConstantFactory = FRigVMRegistry::Get().FindOrAddDispatchFactory(FRigVMDispatch_Constant::StaticStruct()); check(ConstantFactory); if (URigVMNode* ItemsNode = Controller->AddTemplateNode(ConstantFactory->GetTemplateNotation(), NodePosition, TEXT("ItemArray"), true, true)) { if (URigVMPin* ItemsPin = ItemsNode->FindPin(TEXT("Value"))) { const TRigVMTypeIndex RigElementKeyType = FRigVMRegistry::Get().FindOrAddType(FRigElementKey::StaticStruct()); const TRigVMTypeIndex RigElementKeyArrayType = FRigVMRegistry::Get().GetArrayTypeFromBaseTypeIndex(RigElementKeyType); Controller->ResolveWildCardPin(ItemsPin->GetPinPath(), RigElementKeyArrayType, true, true); Controller->SetArrayPinSize(ItemsPin->GetPinPath(), DraggedElements.Num()); TArray<URigVMPin*> ItemPins = ItemsPin->GetSubPins(); if(ensure(ItemPins.Num() == DraggedElements.Num())) { for (int32 ItemIndex = 0; ItemIndex < DraggedElements.Num(); ItemIndex++) { FString DefaultValue; FRigElementKey::StaticStruct()->ExportText(DefaultValue, &DraggedElements[ItemIndex], nullptr, nullptr, PPF_None, nullptr); Controller->SetPinDefaultValue(ItemPins[ItemIndex]->GetPinPath(), DefaultValue, true, true, false, true); Controller->SetPinExpansion(ItemPins[ItemIndex]->GetPinPath(), true, true, true); } Controller->SetPinExpansion(ItemsPin->GetPinPath(), true, true, true); } Controller->SelectNodeByName(ItemsNode->GetFName()); } if(URigVMEdGraph* EdGraph = Cast<URigVMEdGraph>(ControlRigEditor->GetControlRigAssetInterface()->GetRigVMAssetInterface()->GetEdGraph(ItemsNode->GetGraph()))) { if(URigVMEdGraphNode* EdGraphNode = Cast<URigVMEdGraphNode>(EdGraph->FindNodeForModelNodeName(ItemsNode->GetFName()))) { EdGraphNode->RequestRename(); } } } Controller->CloseUndoBracket(); } } ) ) ); CreateItemArrayEntry.InsertPosition.Name = ItemArraySeparator.Name, CreateItemArrayEntry.InsertPosition.Position = EToolMenuInsertType::After; Section.AddEntry(CreateItemArrayEntry); } // Meta data { FToolMenuEntry& MetadataSeparator = Section.AddSeparator(TEXT("MetadataSeparator")); MetadataSeparator.InsertPosition.Name = TEXT("CreateItemArray"), MetadataSeparator.InsertPosition.Position = EToolMenuInsertType::After; constexpr bool bGetMetadataEntry_IsGetter = true; FToolMenuEntry GetMetadataEntry = FToolMenuEntry::InitMenuEntry( TEXT("GetMetadataEntry"), LOCTEXT("GetMetadata", "Get Metadata"), LOCTEXT("GetMetadata_ToolTip", "Getter for Metadata"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( ControlRigEditor->SharedRef(), &FControlRigBaseEditor::HandleMakeMetadataGetterSetter, bGetMetadataEntry_IsGetter, DraggedElements, Graph, NodePosition), FCanExecuteAction() ) ); GetMetadataEntry.InsertPosition.Name = MetadataSeparator.Name; GetMetadataEntry.InsertPosition.Position = EToolMenuInsertType::After; Section.AddEntry(GetMetadataEntry); constexpr bool bSetMetadataEntry_IsGetter = false; FToolMenuEntry SetMetadataEntry = FToolMenuEntry::InitMenuEntry( TEXT("SetMetadataEntry"), LOCTEXT("SetMetadata", "Set Metadata"), LOCTEXT("SetMetadata_ToolTip", "Setter for Metadata"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( ControlRigEditor->SharedRef(), &FControlRigBaseEditor::HandleMakeMetadataGetterSetter, bSetMetadataEntry_IsGetter, DraggedElements, Graph, NodePosition), FCanExecuteAction() ) ); SetMetadataEntry.InsertPosition.Name = GetMetadataEntry.Name; SetMetadataEntry.InsertPosition.Position = EToolMenuInsertType::After; Section.AddEntry(SetMetadataEntry); } } } }) )
```

<a id="sym-47598"></a>

## FControlRigBaseEditor::CreateRigHierarchyToGraphDragAndDropMenu::__anon01d72d0b4702

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 5384 · function

```
FControlRigBaseEditor::CreateRigHierarchyToGraphDragAndDropMenu::__anon01d72d0b4702(UToolMenu* InMenu)
```

Лямбда AST · строки 5384–5785

```
5383 Захват лямбды — []
5385 Объявляет — UControlRigContextMenuContext* MainContext = InMenu->FindContext<UControlRigContextMenuContext>();
5387 Если (IControlRigBaseEditor* ControlRigEditor = MainContext->GetControlRigEditor())
5389   Объявляет — const FControlRigRigHierarchyToGraphDragAndDropContext& DragDropContext = MainContext->GetRigHierarchyToGraphDragAndDropContext();
5391   Объявляет — URigHierarchy* Hierarchy = ControlRigEditor->GetHierarchyBeingDebugged();
5392   Объявляет — TArray<FRigElementKey> DraggedElements;
5393   Объявляет — TArray<FRigComponentKey> DraggedComponents;
5394   Перебор — for(const FRigHierarchyKey& DraggedHierarchyKey : DragDropContext.DraggedHierarchyKeys)
5396     Если (DraggedHierarchyKey.IsElement())
5398       Вызывает DraggedElements.Add(DraggedHierarchyKey.GetElement())
5400     Если (DraggedHierarchyKey.IsComponent())
5402       Вызывает DraggedComponents.Add(DraggedHierarchyKey.GetComponent())
5406   Объявляет — UEdGraph* Graph = DragDropContext.Graph.Get();
5407   Объявляет — const FVector2D& NodePosition = DragDropContext.NodePosition;
5409   Если (DraggedComponents.Num() > 0)
5411     Объявляет — const FText SectionText = FText::FromString(DragDropContext.GetSectionTitle());
5412     Объявляет — FToolMenuSection& Section = InMenu->AddSection(NAME_None, SectionText);
5414     Объявляет — FText GetterLabel = LOCTEXT("GetComponent","Get Component");
5415     Объявляет — FText GetterTooltip = LOCTEXT("GetComponent_ToolTip", "Getter For Component");
5416     Объявляет — FText SetterLabel = LOCTEXT("SetComponent","Set Component");
5417     Объявляет — FText SetterTooltip = LOCTEXT("SetComponent_ToolTip", "Setter For Component");
5419     Объявляет — FToolMenuEntry GetComponentsEntry = FToolMenuEntry::InitMenuEntry( TEXT("GetComponents"), GetterLabel, GetterTooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(ControlRigEditor->SharedRef(), &FControlRigBaseEditor::HandleMakeComponentGetterSetter, true, DraggedComponents, Graph, NodePosition), FCanExecuteAction() ) );
5429     Записывает в GetComponentsEntry.InsertPosition.Name значение NAME_None
5430     Записывает в GetComponentsEntry.InsertPosition.Position значение EToolMenuInsertType::First
5432     Вызывает Section.AddEntry(GetComponentsEntry)
5434     Объявляет — FToolMenuEntry SetComponentsEntry = FToolMenuEntry::InitMenuEntry( TEXT("SetComponents"), SetterLabel, SetterTooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(ControlRigEditor->SharedRef(), &FControlRigBaseEditor::HandleMakeComponentGetterSetter, false, DraggedComponents, Graph, NodePosition), FCanExecuteAction() ) );
5444     Записывает в SetComponentsEntry.InsertPosition.Name значение GetComponentsEntry.Name
5445     Записывает в SetComponentsEntry.InsertPosition.Position значение EToolMenuInsertType::After
5447     Вызывает Section.AddEntry(SetComponentsEntry)
5450   Если (DraggedElements.Num() > 0)
5452     Вызывает ControlRigEditor->FilterDraggedKeys(DraggedElements, true)
5455     Объявляет — bool bMultipleTypeSelected = false;
5457     Объявляет — ERigElementType LastType = DraggedElements[0].Type;
5459     Объявляет — uint8 DraggedTypes = 0;
5460     Объявляет — uint8 DraggedAnimationTypes = 2;
5461     Перебор — for (const FRigElementKey& DraggedKey : DraggedElements)
5463       Если (DraggedKey.Type != LastType)
5465         Записывает в bMultipleTypeSelected значение true
5467       Иначе
5467         Если (DraggedKey.Type == ERigElementType::Control)
5469           Если (const FRigControlElement* ControlElement = Hierarchy->Find<FRigControlElement>(DraggedKey))
5471             Объявляет — const uint8 DraggedAnimationType = ControlElement->IsAnimationChannel() ? 1 : 0;
5472             Если (DraggedAnimationTypes == 2)
5474               Записывает в DraggedAnimationTypes значение DraggedAnimationType
5476             Иначе
5478               Если (DraggedAnimationTypes != DraggedAnimationType)
5480                 Записывает в bMultipleTypeSelected значение true
5486       Записывает в DraggedTypes значение DraggedTypes | (uint8)DraggedKey.Type
5489     Объявляет — const FText SectionText = FText::FromString(DragDropContext.GetSectionTitle());
5490     Объявляет — FToolMenuSection& Section = InMenu->AddSection(NAME_None, SectionText);
5492     Объявляет — FText GetterLabel = LOCTEXT("GetElement","Get Element");
5493     Объявляет — FText GetterTooltip = LOCTEXT("GetElement_ToolTip", "Getter For Element");
5494     Объявляет — FText SetterLabel = LOCTEXT("SetElement","Set Element");
5495     Объявляет — FText SetterTooltip = LOCTEXT("SetElement_ToolTip", "Setter For Element");
5497     Если (bMultipleTypeSelected)
5499       Записывает в GetterLabel значение LOCTEXT("GetElements","Get Elements")
5500       Записывает в GetterTooltip значение LOCTEXT("GetElements_ToolTip", "Getter For Elements")
5501       Записывает в SetterLabel значение LOCTEXT("SetElements","Set Elements")
5502       Записывает в SetterTooltip значение LOCTEXT("SetElements_ToolTip", "Setter For Elements")
5504     Иначе
5507       Если ((DraggedTypes & (uint8)ERigElementType::Bone) != 0)
5509         Записывает в GetterLabel значение LOCTEXT("GetBone","Get Bone")
5510         Записывает в GetterTooltip значение LOCTEXT("GetBone_ToolTip", "Getter For Bone")
5511         Записывает в SetterLabel значение LOCTEXT("SetBone","Set Bone")
5512         Записывает в SetterTooltip значение LOCTEXT("SetBone_ToolTip", "Setter For Bone")
5514       Иначе
5514         Если ((DraggedTypes & (uint8)ERigElementType::Null) != 0)
5516           Записывает в GetterLabel значение LOCTEXT("GetNull","Get Null")
5517           Записывает в GetterTooltip значение LOCTEXT("GetNull_ToolTip", "Getter For Null")
5518           Записывает в SetterLabel значение LOCTEXT("SetNull","Set Null")
5519           Записывает в SetterTooltip значение LOCTEXT("SetNull_ToolTip", "Setter For Null")
5521         Иначе
5521           Если ((DraggedTypes & (uint8)ERigElementType::Control) != 0)
5523             Если (DraggedAnimationTypes == 0)
5525               Записывает в GetterLabel значение LOCTEXT("GetControl","Get Control")
5526               Записывает в GetterTooltip значение LOCTEXT("GetControl_ToolTip", "Getter For Control")
5527               Записывает в SetterLabel значение LOCTEXT("SetControl","Set Control")
5528               Записывает в SetterTooltip значение LOCTEXT("SetControl_ToolTip", "Setter For Control")
5530             Иначе
5532               Записывает в GetterLabel значение LOCTEXT("GetAnimationChannel","Get Animation Channel")
5533               Записывает в GetterTooltip значение LOCTEXT("GetAnimationChannel_ToolTip", "Getter For Animation Channel")
5534               Записывает в SetterLabel значение LOCTEXT("SetAnimationChannel","Set Animation Channel")
5535               Записывает в SetterTooltip значение LOCTEXT("SetAnimationChannel_ToolTip", "Setter For Animation Channel")
5538           Иначе
5538             Если ((DraggedTypes & (uint8)ERigElementType::Connector) != 0)
5540               Записывает в GetterLabel значение LOCTEXT("GetConnector","Get Connector")
5541               Записывает в GetterTooltip значение LOCTEXT("GetConnector_ToolTip", "Getter For Connector")
5542               Записывает в SetterLabel значение LOCTEXT("SetConnector","Set Connector")
5543               Записывает в SetterTooltip значение LOCTEXT("SetConnector_ToolTip", "Setter For Connector")
5547     Объявляет — FToolMenuEntry GetElementsEntry = FToolMenuEntry::InitMenuEntry( TEXT("GetElements"), GetterLabel, GetterTooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(ControlRigEditor->SharedRef(), &FControlRigBaseEditor::HandleMakeElementGetterSetter, ERigElementGetterSetterType_Transform, true, DraggedElements, Graph, NodePosition), FCanExecuteAction() ) );
5557     Записывает в GetElementsEntry.InsertPosition.Name значение NAME_None
5558     Записывает в GetElementsEntry.InsertPosition.Position значение EToolMenuInsertType::First
5561     Вызывает Section.AddEntry(GetElementsEntry)
5563     Объявляет — FToolMenuEntry SetElementsEntry = FToolMenuEntry::InitMenuEntry( TEXT("SetElements"), SetterLabel, SetterTooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(ControlRigEditor->SharedRef(), &FControlRigBaseEditor::HandleMakeElementGetterSetter, ERigElementGetterSetterType_Transform, false, DraggedElements, Graph, NodePosition), FCanExecuteAction() ) );
5573     Записывает в SetElementsEntry.InsertPosition.Name значение GetElementsEntry.Name
5574     Записывает в SetElementsEntry.InsertPosition.Position значение EToolMenuInsertType::After
5576     Вызывает Section.AddEntry(SetElementsEntry)
5578     Если (((DraggedTypes & (uint8)ERigElementType::Bone) != 0) || ((DraggedTypes & (uint8)ERigElementType::Control) != 0) || ((DraggedTypes & (uint8)ERigElementType::Null) != 0) || ((DraggedTypes & (uint8)ERigElementType::Connector) != 0))
5583       Объявляет — FToolMenuEntry& RotationTranslationSeparator = Section.AddSeparator(TEXT("RotationTranslationSeparator"));
5584       Записывает в RotationTranslationSeparator.InsertPosition.Name значение SetElementsEntry.Name
5585       Записывает в RotationTranslationSeparator.InsertPosition.Position значение EToolMenuInsertType::After
5587       Объявляет — FToolMenuEntry SetRotationEntry = FToolMenuEntry::InitMenuEntry( TEXT("SetRotation"), LOCTEXT("SetRotation","Set Rotation"), LOCTEXT("SetRotation_ToolTip","Setter for Rotation"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(ControlRigEditor->SharedRef(), &FControlRigBaseEditor::HandleMakeElementGetterSetter, ERigElementGetterSetterType_Rotation, false, DraggedElements, Graph, NodePosition), FCanExecuteAction() ) );
5598       Записывает в SetRotationEntry.InsertPosition.Name значение RotationTranslationSeparator.Name
5599       Записывает в SetRotationEntry.InsertPosition.Position значение EToolMenuInsertType::After
5600       Вызывает Section.AddEntry(SetRotationEntry)
5602       Объявляет — FToolMenuEntry SetTranslationEntry = FToolMenuEntry::InitMenuEntry( TEXT("SetTranslation"), LOCTEXT("SetTranslation","Set Translation"), LOCTEXT("SetTranslation_ToolTip","Setter for Translation"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(ControlRigEditor->SharedRef(), &FControlRigBaseEditor::HandleMakeElementGetterSetter, ERigElementGetterSetterType_Translation, false, DraggedElements, Graph, NodePosition), FCanExecuteAction() ) );
5613       Записывает в SetTranslationEntry.InsertPosition.Name значение SetRotationEntry.Name
5614       Записывает в SetTranslationEntry.InsertPosition.Position значение EToolMenuInsertType::After
5615       Вызывает Section.AddEntry(SetTranslationEntry)
5617       Объявляет — FToolMenuEntry AddOffsetEntry = FToolMenuEntry::InitMenuEntry( TEXT("AddOffset"), LOCTEXT("AddOffset","Add Offset"), LOCTEXT("AddOffset_ToolTip","Setter for Offset"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(ControlRigEditor->SharedRef(), &FControlRigBaseEditor::HandleMakeElementGetterSetter, ERigElementGetterSetterType_Offset, false, DraggedElements, Graph, NodePosition), FCanExecuteAction() ) );
5628       Записывает в AddOffsetEntry.InsertPosition.Name значение SetTranslationEntry.Name
5629       Записывает в AddOffsetEntry.InsertPosition.Position значение EToolMenuInsertType::After
5630       Вызывает Section.AddEntry(AddOffsetEntry)
5632       Объявляет — FToolMenuEntry& RelativeTransformSeparator = Section.AddSeparator(TEXT("RelativeTransformSeparator"));
5633       Записывает в RelativeTransformSeparator.InsertPosition.Name значение AddOffsetEntry.Name
5634       Записывает в RelativeTransformSeparator.InsertPosition.Position значение EToolMenuInsertType::After
5636       Объявляет — FToolMenuEntry GetRelativeTransformEntry = FToolMenuEntry::InitMenuEntry( TEXT("GetRelativeTransformEntry"), LOCTEXT("GetRelativeTransform", "Get Relative Transform"), LOCTEXT("GetRelativeTransform_ToolTip", "Getter for Relative Transform"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(ControlRigEditor->SharedRef(), &FControlRigBaseEditor::HandleMakeElementGetterSetter, ERigElementGetterSetterType_Relative, true, DraggedElements, Graph, NodePosition), FCanExecuteAction() ) );
5647       Записывает в GetRelativeTransformEntry.InsertPosition.Name значение RelativeTransformSeparator.Name
5648       Записывает в GetRelativeTransformEntry.InsertPosition.Position значение EToolMenuInsertType::After
5649       Вызывает Section.AddEntry(GetRelativeTransformEntry)
5651       Объявляет — FToolMenuEntry SetRelativeTransformEntry = FToolMenuEntry::InitMenuEntry( TEXT("SetRelativeTransformEntry"), LOCTEXT("SetRelativeTransform", "Set Relative Transform"), LOCTEXT("SetRelativeTransform_ToolTip", "Setter for Relative Transform"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(ControlRigEditor->SharedRef(), &FControlRigBaseEditor::HandleMakeElementGetterSetter, ERigElementGetterSetterType_Relative, false, DraggedElements, Graph, NodePosition), FCanExecuteAction() ) );
5661       Записывает в SetRelativeTransformEntry.InsertPosition.Name значение GetRelativeTransformEntry.Name
5662       Записывает в SetRelativeTransformEntry.InsertPosition.Position значение EToolMenuInsertType::After
5663       Вызывает Section.AddEntry(SetRelativeTransformEntry)
5666     Если (Hierarchy != nullptr)
5668       Объявляет — FToolMenuEntry& ItemArraySeparator = Section.AddSeparator(TEXT("ItemArraySeparator"));
5669       Операция — ItemArraySeparator.InsertPosition.Name = TEXT("SetRelativeTransformEntry"), ItemArraySeparator.InsertPosition.Position = EToolMenuInsertType::After
5672       Объявляет — FToolMenuEntry CreateItemArrayEntry = FToolMenuEntry::InitMenuEntry( TEXT("CreateItemArray"), LOCTEXT("CreateItemArray", "Create Item Array"), LOCTEXT("CreateItemArray_ToolTip", "Creates an item array from the selected elements in the hierarchy"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([ControlRigEditor, DraggedElements, NodePosition]() { if (URigVMController* Controller = ControlRigEditor->GetFocusedController()) { Controller->OpenUndoBracket(TEXT("Create Item Array From Selection")); const FRigVMDispatchFactory* ConstantFactory = FRigVMRegistry::Get().FindOrAddDispatchFactory(FRigVMDispatch_Constant::StaticStruct()); check(ConstantFactory); if (URigVMNode* ItemsNode = Controller->AddTemplateNode(ConstantFactory->GetTemplateNotation(), NodePosition, TEXT("ItemArray"), true, true)) { if (URigVMPin* ItemsPin = ItemsNode->FindPin(TEXT("Value"))) { const TRigVMTypeIndex RigElementKeyType = FRigVMRegistry::Get().FindOrAddType(FRigElementKey::StaticStruct()); const TRigVMTypeIndex RigElementKeyArrayType = FRigVMRegistry::Get().GetArrayTypeFromBaseTypeIndex(RigElementKeyType); Controller->ResolveWildCardPin(ItemsPin->GetPinPath(), RigElementKeyArrayType, true, true); Controller->SetArrayPinSize(ItemsPin->GetPinPath(), DraggedElements.Num()); TArray<URigVMPin*> ItemPins = ItemsPin->GetSubPins(); if(ensure(ItemPins.Num() == DraggedElements.Num())) { for (int32 ItemIndex = 0; ItemIndex < DraggedElements.Num(); ItemIndex++) { FString DefaultValue; FRigElementKey::StaticStruct()->ExportText(DefaultValue, &DraggedElements[ItemIndex], nullptr, nullptr, PPF_None, nullptr); Controller->SetPinDefaultValue(ItemPins[ItemIndex]->GetPinPath(), DefaultValue, true, true, false, true); Controller->SetPinExpansion(ItemPins[ItemIndex]->GetPinPath(), true, true, true); } Controller->SetPinExpansion(ItemsPin->GetPinPath(), true, true, true); } Controller->SelectNodeByName(ItemsNode->GetFName()); } if(URigVMEdGraph* EdGraph = Cast<URigVMEdGraph>(ControlRigEditor->GetControlRigAssetInterface()->GetRigVMAssetInterface()->GetEdGraph(ItemsNode->GetGraph()))) { if(URigVMEdGraphNode* EdGraphNode = Cast<URigVMEdGraphNode>(EdGraph->FindNodeForModelNodeName(ItemsNode->GetFName()))) { EdGraphNode->RequestRename(); } } } Controller->CloseUndoBracket(); } } ) ) );
5728       Операция — CreateItemArrayEntry.InsertPosition.Name = ItemArraySeparator.Name, CreateItemArrayEntry.InsertPosition.Position = EToolMenuInsertType::After
5730       Вызывает Section.AddEntry(CreateItemArrayEntry)
5735     Объявляет — FToolMenuEntry& MetadataSeparator = Section.AddSeparator(TEXT("MetadataSeparator"));
5736     Операция — MetadataSeparator.InsertPosition.Name = TEXT("CreateItemArray"), MetadataSeparator.InsertPosition.Position = EToolMenuInsertType::After
5739     Объявляет — constexpr bool bGetMetadataEntry_IsGetter = true;
5740     Объявляет — FToolMenuEntry GetMetadataEntry = FToolMenuEntry::InitMenuEntry( TEXT("GetMetadataEntry"), LOCTEXT("GetMetadata", "Get Metadata"), LOCTEXT("GetMetadata_ToolTip", "Getter for Metadata"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( ControlRigEditor->SharedRef(), &FControlRigBaseEditor::HandleMakeMetadataGetterSetter, bGetMetadataEntry_IsGetter, DraggedElements, Graph, NodePosition), FCanExecuteAction() ) );
5757     Записывает в GetMetadataEntry.InsertPosition.Name значение MetadataSeparator.Name
5758     Записывает в GetMetadataEntry.InsertPosition.Position значение EToolMenuInsertType::After
5759     Вызывает Section.AddEntry(GetMetadataEntry)
5761     Объявляет — constexpr bool bSetMetadataEntry_IsGetter = false;
5762     Объявляет — FToolMenuEntry SetMetadataEntry = FToolMenuEntry::InitMenuEntry( TEXT("SetMetadataEntry"), LOCTEXT("SetMetadata", "Set Metadata"), LOCTEXT("SetMetadata_ToolTip", "Setter for Metadata"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( ControlRigEditor->SharedRef(), &FControlRigBaseEditor::HandleMakeMetadataGetterSetter, bSetMetadataEntry_IsGetter, DraggedElements, Graph, NodePosition), FCanExecuteAction() ) );
5779     Записывает в SetMetadataEntry.InsertPosition.Name значение GetMetadataEntry.Name
5780     Записывает в SetMetadataEntry.InsertPosition.Position значение EToolMenuInsertType::After
5781     Вызывает Section.AddEntry(SetMetadataEntry)
```

<a id="sym-47599"></a>

## FControlRigBaseEditor::CreateRigHierarchyToGraphDragAndDropMenu::__anon01d72d0b4702::__anon01d72d0b4802

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 5679 · function

```
FControlRigBaseEditor::CreateRigHierarchyToGraphDragAndDropMenu::__anon01d72d0b4702::__anon01d72d0b4802()
```

Лямбда AST · строки 5679–5723

```
5678 Захват лямбды — [ControlRigEditor, DraggedElements, NodePosition]
5680 Если (URigVMController* Controller = ControlRigEditor->GetFocusedController())
5682   Вызывает Controller->OpenUndoBracket(TEXT("Create Item Array From Selection"))
5684   Объявляет — const FRigVMDispatchFactory* ConstantFactory = FRigVMRegistry::Get().FindOrAddDispatchFactory(FRigVMDispatch_Constant::StaticStruct());
5685   Вызывает check(ConstantFactory)
5687   Если (URigVMNode* ItemsNode = Controller->AddTemplateNode(ConstantFactory->GetTemplateNotation(), NodePosition, TEXT("ItemArray"), true, true))
5689     Если (URigVMPin* ItemsPin = ItemsNode->FindPin(TEXT("Value")))
5691       Объявляет — const TRigVMTypeIndex RigElementKeyType = FRigVMRegistry::Get().FindOrAddType(FRigElementKey::StaticStruct());
5692       Объявляет — const TRigVMTypeIndex RigElementKeyArrayType = FRigVMRegistry::Get().GetArrayTypeFromBaseTypeIndex(RigElementKeyType);
5693       Вызывает Controller->ResolveWildCardPin(ItemsPin->GetPinPath(), RigElementKeyArrayType, true, true)
5694       Вызывает Controller->SetArrayPinSize(ItemsPin->GetPinPath(), DraggedElements.Num())
5696       Объявляет — TArray<URigVMPin*> ItemPins = ItemsPin->GetSubPins();
5697       Если (ensure(ItemPins.Num() == DraggedElements.Num()))
5699         Цикл — for (int32 ItemIndex = 0; ItemIndex < DraggedElements.Num(); ItemIndex++)
5701           Объявляет — FString DefaultValue;
5702           Вызывает FRigElementKey::StaticStruct()->ExportText(DefaultValue, &DraggedElements[ItemIndex], nullptr, nullptr, PPF_None, nullptr)
5703           Вызывает Controller->SetPinDefaultValue(ItemPins[ItemIndex]->GetPinPath(), DefaultValue, true, true, false, true)
5704           Вызывает Controller->SetPinExpansion(ItemPins[ItemIndex]->GetPinPath(), true, true, true)
5706         Вызывает Controller->SetPinExpansion(ItemsPin->GetPinPath(), true, true, true)
5709       Вызывает Controller->SelectNodeByName(ItemsNode->GetFName())
5712     Если (URigVMEdGraph* EdGraph = Cast<URigVMEdGraph>(ControlRigEditor->GetControlRigAssetInterface()->GetRigVMAssetInterface()->GetEdGraph(ItemsNode->GetGraph())))
5714       Если (URigVMEdGraphNode* EdGraphNode = Cast<URigVMEdGraphNode>(EdGraph->FindNodeForModelNodeName(ItemsNode->GetFName())))
5716         Вызывает EdGraphNode->RequestRename()
5721   Вызывает Controller->CloseUndoBracket()
```

<a id="sym-47600"></a>

## FControlRigBaseEditor::OnGraphNodeDropToPerformImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 5790 · function

```
void FControlRigBaseEditor::OnGraphNodeDropToPerformImpl(TSharedPtr<FDragDropOperation> InDragDropOp,UEdGraph * InGraph,const FVector2f & InNodePosition,const FVector2f & InScreenPosition)
```

AST с фрагментами · строки 5790–5831

```
5792 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
5794 Если (InDragDropOp->IsOfType<FRigHierarchyElementDragDropOp>())
5796   Объявляет — TSharedPtr<FRigHierarchyElementDragDropOp> RigHierarchyOp = StaticCastSharedPtr<FRigHierarchyElementDragDropOp>(InDragDropOp);
5798   Если (RigHierarchyOp->GetElements().Num() > 0 && GetFocusedGraphEd().IsValid())
5800     Объявляет — const FName MenuName = RigHierarchyToGraphDragAndDropMenuName;
5802     Объявляет — UControlRigContextMenuContext* MenuContext = NewObject<UControlRigContextMenuContext>();
5803     Объявляет — FControlRigMenuSpecificContext MenuSpecificContext;
5804     Записывает в MenuSpecificContext.RigHierarchyToGraphDragAndDropContext значение FControlRigRigHierarchyToGraphDragAndDropContext( RigHierarchyOp->GetElements(), InGraph, FDeprecateSlateVector2D(InNodePosition) )
5810     Вызывает MenuContext->Init(StaticCastSharedRef<FControlRigBaseEditor>(SharedControlRigEditorRef()), MenuSpecificContext)
5812     Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
5813     Объявляет — TSharedRef<SWidget> MenuWidget = ToolMenus->GenerateWidget(MenuName, FToolMenuContext(MenuContext));
5815     Объявляет — TSharedRef<SWidget> GraphEditorPanel = GetFocusedGraphEd().Pin().ToSharedRef();
5818     Вызывает FSlateApplication::Get().PushMenu( GraphEditorPanel, FWidgetPath(), MenuWidget, InScreenPosition, FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
5827   Завершает вызов без значения
5830 Вызывает OnGraphNodeDropToPerformSuper(InDragDropOp, InGraph, InNodePosition, InScreenPosition)
```

<a id="sym-47601"></a>

## FControlRigBaseEditor::HandleMakeElementGetterSetter

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 5833 · function

```
void FControlRigBaseEditor::HandleMakeElementGetterSetter(ERigElementGetterSetterType Type,bool bIsGetter,TArray<FRigElementKey> Keys,UEdGraph * Graph,FVector2D NodePosition)
```

AST с фрагментами · строки 5833–6342

```
5835 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
5837 Если (Keys.Num() == 0)
5839   Завершает вызов без значения
5842 Объявляет — URigHierarchy* Hierarchy = GetHierarchyBeingDebugged();
5843 Если (Hierarchy == nullptr)
5845   Завершает вызов без значения
5847 Если (GetFocusedController() == nullptr)
5849   Завершает вызов без значения
5852 Вызывает GetFocusedController()->OpenUndoBracket(TEXT("Adding Nodes from Hierarchy"))
5854 Операция — struct FNewNodeData { FName Name; FName ValuePinName; ERigControlType ValueType; FRigControlValue Value; }
5861 Объявляет — TArray<FNewNodeData> NewNodes;
5863 Объявляет — TArray<FRigElementKey> KeysIncludingNameSpace = Keys;
5864 Вызывает FilterDraggedKeys(KeysIncludingNameSpace, false)
5866 Цикл — for (int32 Index = 0; Index < Keys.Num(); Index++)
5868   Объявляет — const FRigElementKey& Key = Keys[Index];
5869   Объявляет — const FRigElementKey& KeyIncludingNameSpace = KeysIncludingNameSpace[Index];
5871   Объявляет — UScriptStruct* StructTemplate = nullptr;
5873   Объявляет — FNewNodeData NewNode;
5874   Записывает в NewNode.Name значение NAME_None
5875   Записывает в NewNode.ValuePinName значение NAME_None
5877   Объявляет — TArray<FName> ItemPins;
5878   Вызывает ItemPins.Add(TEXT("Item"))
5880   Объявляет — FName NameValue = Key.Name;
5881   Объявляет — FName ChannelValue = Key.Name;
5882   Объявляет — TArray<FName> NamePins;
5883   Объявляет — TArray<FName> ChannelPins;
5884   Объявляет — TMap<FName, int32> PinsToResolve;
5886   Если (FRigControlElement* ControlElement = Hierarchy->Find<FRigControlElement>(KeyIncludingNameSpace))
5888     Если (ControlElement->IsAnimationChannel())
5890       Записывает в ChannelValue значение ControlElement->GetDisplayName()
5892       Если (const FRigControlElement* ParentControlElement = Cast<FRigControlElement>(Hierarchy->GetFirstParent(ControlElement)))
5894         Записывает в NameValue значение ParentControlElement->GetFName()
5896       Иначе
5898         Записывает в NameValue значение NAME_None
5901       Вызывает ItemPins.Reset()
5902       Вызывает NamePins.Add(TEXT("Control"))
5903       Вызывает ChannelPins.Add(TEXT("Channel"))
5904       Объявляет — static const FName ValueName = GET_MEMBER_NAME_CHECKED(FRigUnit_GetBoolAnimationChannel, Value);
5906       Выбор ветви — switch (ControlElement->Settings.ControlType)
5908         Ветка ERigControlType::Bool
5910           Если (bIsGetter)
5912             Записывает в StructTemplate значение FRigUnit_GetBoolAnimationChannel::StaticStruct()
5914           Иначе
5916             Записывает в StructTemplate значение FRigUnit_SetBoolAnimationChannel::StaticStruct()
5918           Вызывает PinsToResolve.Add(ValueName, RigVMTypeUtils::TypeIndex::Bool)
5919           Выходит из ближайшего цикла или switch — break;
5921         Ветка ERigControlType::Float
5922         Ветка ERigControlType::ScaleFloat
5924           Если (bIsGetter)
5926             Записывает в StructTemplate значение FRigUnit_GetFloatAnimationChannel::StaticStruct()
5928           Иначе
5930             Записывает в StructTemplate значение FRigUnit_SetFloatAnimationChannel::StaticStruct()
5932           Вызывает PinsToResolve.Add(ValueName, RigVMTypeUtils::TypeIndex::Float)
5933           Выходит из ближайшего цикла или switch — break;
5935         Ветка ERigControlType::Integer
5937           Если (bIsGetter)
5939             Записывает в StructTemplate значение FRigUnit_GetIntAnimationChannel::StaticStruct()
5941           Иначе
5943             Записывает в StructTemplate значение FRigUnit_SetIntAnimationChannel::StaticStruct()
5945           Вызывает PinsToResolve.Add(ValueName, RigVMTypeUtils::TypeIndex::Int32)
5946           Выходит из ближайшего цикла или switch — break;
5948         Ветка ERigControlType::Vector2D
5950           Если (bIsGetter)
5952             Записывает в StructTemplate значение FRigUnit_GetVector2DAnimationChannel::StaticStruct()
5954           Иначе
5956             Записывает в StructTemplate значение FRigUnit_SetVector2DAnimationChannel::StaticStruct()
5959           Объявляет — UScriptStruct* ValueStruct = TBaseStructure<FVector2D>::Get();
5960           Объявляет — const FRigVMTemplateArgumentType TypeForStruct(*RigVMTypeUtils::GetUniqueStructTypeName(ValueStruct), ValueStruct);
5961           Объявляет — const int32 TypeIndex = FRigVMRegistry::Get().GetTypeIndex(TypeForStruct);
5962           Вызывает PinsToResolve.Add(ValueName, TypeIndex)
5963           Выходит из ближайшего цикла или switch — break;
5965         Ветка ERigControlType::Position
5966         Ветка ERigControlType::Scale
5968           Если (bIsGetter)
5970             Записывает в StructTemplate значение FRigUnit_GetVectorAnimationChannel::StaticStruct()
5972           Иначе
5974             Записывает в StructTemplate значение FRigUnit_SetVectorAnimationChannel::StaticStruct()
5976           Объявляет — UScriptStruct* ValueStruct = TBaseStructure<FVector>::Get();
5977           Объявляет — const FRigVMTemplateArgumentType TypeForStruct(*RigVMTypeUtils::GetUniqueStructTypeName(ValueStruct), ValueStruct);
5978           Объявляет — const int32 TypeIndex = FRigVMRegistry::Get().GetTypeIndex(TypeForStruct);
5979           Вызывает PinsToResolve.Add(ValueName, TypeIndex)
5980           Выходит из ближайшего цикла или switch — break;
5982         Ветка ERigControlType::Rotator
5984           Если (bIsGetter)
5986             Записывает в StructTemplate значение FRigUnit_GetRotatorAnimationChannel::StaticStruct()
5988           Иначе
5990             Записывает в StructTemplate значение FRigUnit_SetRotatorAnimationChannel::StaticStruct()
5992           Объявляет — UScriptStruct* ValueStruct = TBaseStructure<FRotator>::Get();
5993           Объявляет — const FRigVMTemplateArgumentType TypeForStruct(*ValueStruct->GetStructCPPName(), ValueStruct);
5994           Объявляет — const int32 TypeIndex = FRigVMRegistry::Get().GetTypeIndex(TypeForStruct);
5995           Вызывает PinsToResolve.Add(ValueName, TypeIndex)
5996           Выходит из ближайшего цикла или switch — break;
5998         Ветка ERigControlType::Transform
5999         Ветка ERigControlType::TransformNoScale
6000         Ветка ERigControlType::EulerTransform
6002           Если (bIsGetter)
6004             Записывает в StructTemplate значение FRigUnit_GetTransformAnimationChannel::StaticStruct()
6006           Иначе
6008             Записывает в StructTemplate значение FRigUnit_SetTransformAnimationChannel::StaticStruct()
6010           Объявляет — UScriptStruct* ValueStruct = TBaseStructure<FTransform>::Get();
6011           Объявляет — const FRigVMTemplateArgumentType TypeForStruct(*RigVMTypeUtils::GetUniqueStructTypeName(ValueStruct), ValueStruct);
6012           Объявляет — const int32 TypeIndex = FRigVMRegistry::Get().GetTypeIndex(TypeForStruct);
6013           Вызывает PinsToResolve.Add(ValueName, TypeIndex)
6014           Выходит из ближайшего цикла или switch — break;
6016         Ветка default
6018           Выходит из ближайшего цикла или switch — break;
6024   Если (bIsGetter && StructTemplate == nullptr)
6026     Выбор ветви — switch (Type)
6028       Ветка ERigElementGetterSetterType_Transform
6030         Если (Key.Type == ERigElementType::Control)
6032           Объявляет — FRigControlElement* ControlElement = Hierarchy->Find<FRigControlElement>(KeyIncludingNameSpace);
6033           Если (ControlElement == nullptr)
6035             Завершает вызов без значения
6038           Выбор ветви — switch (ControlElement->Settings.ControlType)
6040             Ветка ERigControlType::Bool
6042               Вызывает NamePins.Add(TEXT("Control"))
6043               Записывает в StructTemplate значение FRigUnit_GetControlBool::StaticStruct()
6044               Выходит из ближайшего цикла или switch — break;
6046             Ветка ERigControlType::Float
6047             Ветка ERigControlType::ScaleFloat
6049               Вызывает NamePins.Add(TEXT("Control"))
6050               Записывает в StructTemplate значение FRigUnit_GetControlFloat::StaticStruct()
6051               Выходит из ближайшего цикла или switch — break;
6053             Ветка ERigControlType::Integer
6055               Вызывает NamePins.Add(TEXT("Control"))
6056               Записывает в StructTemplate значение FRigUnit_GetControlInteger::StaticStruct()
6057               Выходит из ближайшего цикла или switch — break;
6059             Ветка ERigControlType::Vector2D
6061               Вызывает NamePins.Add(TEXT("Control"))
6062               Записывает в StructTemplate значение FRigUnit_GetControlVector2D::StaticStruct()
6063               Выходит из ближайшего цикла или switch — break;
6065             Ветка ERigControlType::Position
6066             Ветка ERigControlType::Scale
6068               Вызывает NamePins.Add(TEXT("Control"))
6069               Записывает в StructTemplate значение FRigUnit_GetControlVector::StaticStruct()
6070               Выходит из ближайшего цикла или switch — break;
6072             Ветка ERigControlType::Rotator
6074               Вызывает NamePins.Add(TEXT("Control"))
6075               Записывает в StructTemplate значение FRigUnit_GetControlRotator::StaticStruct()
6076               Выходит из ближайшего цикла или switch — break;
6078             Ветка ERigControlType::Transform
6079             Ветка ERigControlType::TransformNoScale
6080             Ветка ERigControlType::EulerTransform
6082               Записывает в StructTemplate значение FRigUnit_GetTransform::StaticStruct()
6083               Выходит из ближайшего цикла или switch — break;
6085             Ветка default
6087               Выходит из ближайшего цикла или switch — break;
6091         Иначе
6093           Записывает в StructTemplate значение FRigUnit_GetTransform::StaticStruct()
6095         Выходит из ближайшего цикла или switch — break;
6097       Ветка ERigElementGetterSetterType_Initial
6099         Записывает в StructTemplate значение FRigUnit_GetTransform::StaticStruct()
6100         Выходит из ближайшего цикла или switch — break;
6102       Ветка ERigElementGetterSetterType_Relative
6104         Записывает в StructTemplate значение FRigUnit_GetRelativeTransformForItem::StaticStruct()
6105         Вызывает ItemPins.Reset()
6106         Вызывает ItemPins.Add(TEXT("Child"))
6107         Вызывает ItemPins.Add(TEXT("Parent"))
6108         Выходит из ближайшего цикла или switch — break;
6110       Ветка default
6112         Выходит из ближайшего цикла или switch — break;
6116   Иначе
6116     Если (StructTemplate == nullptr)
6118       Выбор ветви — switch (Type)
6120         Ветка ERigElementGetterSetterType_Transform
6122           Если (Key.Type == ERigElementType::Control)
6124             Объявляет — FRigControlElement* ControlElement = Hierarchy->Find<FRigControlElement>(KeyIncludingNameSpace);
6125             Если (ControlElement == nullptr)
6127               Завершает вызов без значения
6130             Выбор ветви — switch (ControlElement->Settings.ControlType)
6132               Ветка ERigControlType::Bool
6134                 Вызывает NamePins.Add(TEXT("Control"))
6135                 Записывает в StructTemplate значение FRigUnit_SetControlBool::StaticStruct()
6136                 Выходит из ближайшего цикла или switch — break;
6138               Ветка ERigControlType::Float
6139               Ветка ERigControlType::ScaleFloat
6141                 Вызывает NamePins.Add(TEXT("Control"))
6142                 Записывает в StructTemplate значение FRigUnit_SetControlFloat::StaticStruct()
6143                 Выходит из ближайшего цикла или switch — break;
6145               Ветка ERigControlType::Integer
6147                 Вызывает NamePins.Add(TEXT("Control"))
6148                 Записывает в StructTemplate значение FRigUnit_SetControlInteger::StaticStruct()
6149                 Выходит из ближайшего цикла или switch — break;
6151               Ветка ERigControlType::Vector2D
6153                 Вызывает NamePins.Add(TEXT("Control"))
6154                 Записывает в StructTemplate значение FRigUnit_SetControlVector2D::StaticStruct()
6155                 Выходит из ближайшего цикла или switch — break;
6157               Ветка ERigControlType::Position
6159                 Вызывает NamePins.Add(TEXT("Control"))
6160                 Записывает в StructTemplate значение FRigUnit_SetControlVector::StaticStruct()
6161                 Записывает в NewNode.ValuePinName значение TEXT("Vector")
6162                 Записывает в NewNode.ValueType значение ERigControlType::Position
6163                 Записывает в NewNode.Value значение FRigControlValue::Make<FVector>(Hierarchy->GetGlobalTransform(Key).GetLocation())
6164                 Выходит из ближайшего цикла или switch — break;
6166               Ветка ERigControlType::Scale
6168                 Вызывает NamePins.Add(TEXT("Control"))
6169                 Записывает в StructTemplate значение FRigUnit_SetControlVector::StaticStruct()
6170                 Записывает в NewNode.ValuePinName значение TEXT("Vector")
6171                 Записывает в NewNode.ValueType значение ERigControlType::Scale
6172                 Записывает в NewNode.Value значение FRigControlValue::Make<FVector>(Hierarchy->GetGlobalTransform(Key).GetScale3D())
6173                 Выходит из ближайшего цикла или switch — break;
6175               Ветка ERigControlType::Rotator
6177                 Вызывает NamePins.Add(TEXT("Control"))
6178                 Записывает в StructTemplate значение FRigUnit_SetControlRotator::StaticStruct()
6179                 Записывает в NewNode.ValuePinName значение TEXT("Rotator")
6180                 Записывает в NewNode.ValueType значение ERigControlType::Rotator
6181                 Записывает в NewNode.Value значение FRigControlValue::Make<FRotator>(Hierarchy->GetGlobalTransform(Key).Rotator())
6182                 Выходит из ближайшего цикла или switch — break;
6184               Ветка ERigControlType::Transform
6185               Ветка ERigControlType::TransformNoScale
6186               Ветка ERigControlType::EulerTransform
6188                 Записывает в StructTemplate значение FRigUnit_SetTransform::StaticStruct()
6189                 Записывает в NewNode.ValuePinName значение TEXT("Transform")
6190                 Записывает в NewNode.ValueType значение ERigControlType::Transform
6191                 Записывает в NewNode.Value значение FRigControlValue::Make<FTransform>(Hierarchy->GetGlobalTransform(Key))
6192                 Выходит из ближайшего цикла или switch — break;
6194               Ветка default
6196                 Выходит из ближайшего цикла или switch — break;
6200           Иначе
6202             Записывает в StructTemplate значение FRigUnit_SetTransform::StaticStruct()
6203             Записывает в NewNode.ValuePinName значение TEXT("Transform")
6204             Записывает в NewNode.ValueType значение ERigControlType::Transform
6205             Записывает в NewNode.Value значение FRigControlValue::Make<FTransform>(Hierarchy->GetGlobalTransform(Key))
6207           Выходит из ближайшего цикла или switch — break;
6209         Ветка ERigElementGetterSetterType_Relative
6211           Записывает в StructTemplate значение FRigUnit_SetRelativeTransformForItem::StaticStruct()
6212           Вызывает ItemPins.Reset()
6213           Вызывает ItemPins.Add(TEXT("Child"))
6214           Вызывает ItemPins.Add(TEXT("Parent"))
6215           Выходит из ближайшего цикла или switch — break;
6217         Ветка ERigElementGetterSetterType_Rotation
6219           Записывает в StructTemplate значение FRigUnit_SetRotation::StaticStruct()
6220           Записывает в NewNode.ValuePinName значение TEXT("Rotation")
6221           Записывает в NewNode.ValueType значение ERigControlType::Rotator
6222           Записывает в NewNode.Value значение FRigControlValue::Make<FRotator>(Hierarchy->GetGlobalTransform(Key).Rotator())
6223           Выходит из ближайшего цикла или switch — break;
6225         Ветка ERigElementGetterSetterType_Translation
6227           Записывает в StructTemplate значение FRigUnit_SetTranslation::StaticStruct()
6228           Записывает в NewNode.ValuePinName значение TEXT("Translation")
6229           Записывает в NewNode.ValueType значение ERigControlType::Position
6230           Записывает в NewNode.Value значение FRigControlValue::Make<FVector>(Hierarchy->GetGlobalTransform(Key).GetLocation())
6231           Выходит из ближайшего цикла или switch — break;
6233         Ветка ERigElementGetterSetterType_Offset
6235           Записывает в StructTemplate значение FRigUnit_OffsetTransformForItem::StaticStruct()
6236           Выходит из ближайшего цикла или switch — break;
6238         Ветка default
6240           Выходит из ближайшего цикла или switch — break;
6245   Если (StructTemplate == nullptr)
6247     Завершает вызов без значения
6250   Объявляет — FVector2D NodePositionIncrement(0.f, 120.f);
6251   Если (!bIsGetter)
6253     Записывает в NodePositionIncrement значение FVector2D(380.f, 0.f)
6256   Объявляет — FName Name = FRigVMBlueprintUtils::ValidateName(GetControlRigAssetInterface()->GetRigVMAssetInterface(), StructTemplate->GetName());
6257   Если (URigVMUnitNode* ModelNode = GetFocusedController()->AddUnitNode(StructTemplate, FRigUnit::GetMethodName(), NodePosition, FString(), true, true))
6259     Объявляет — FString ItemTypeStr = StaticEnum<ERigElementType>()->GetDisplayNameTextByValue((int64)Key.Type).ToString();
6260     Записывает в NewNode.Name значение ModelNode->GetFName()
6261     Вызывает NewNodes.Add(NewNode)
6263     Перебор — for (const TPair<FName, int32>& PinToResolve : PinsToResolve)
6265       Если (URigVMPin* Pin = ModelNode->FindPin(PinToResolve.Key.ToString()))
6267         Вызывает GetFocusedController()->ResolveWildCardPin(Pin, PinToResolve.Value, true, true)
6271     Перебор — for (const FName& ItemPin : ItemPins)
6273       Вызывает GetFocusedController()->SetPinDefaultValue(FString::Printf(TEXT("%s.%s.Name"), *ModelNode->GetName(), *ItemPin.ToString()), Key.Name.ToString(), true, true, false, true)
6274       Вызывает GetFocusedController()->SetPinDefaultValue(FString::Printf(TEXT("%s.%s.Type"), *ModelNode->GetName(), *ItemPin.ToString()), ItemTypeStr, true, true, false, true)
6277     Перебор — for (const FName& NamePin : NamePins)
6279       Объявляет — const FString PinPath = FString::Printf(TEXT("%s.%s"), *ModelNode->GetName(), *NamePin.ToString());
6280       Вызывает GetFocusedController()->SetPinDefaultValue(PinPath, NameValue.ToString(), true, true, false, true)
6283     Перебор — for (const FName& ChannelPin : ChannelPins)
6285       Объявляет — const FString PinPath = FString::Printf(TEXT("%s.%s"), *ModelNode->GetName(), *ChannelPin.ToString());
6286       Вызывает GetFocusedController()->SetPinDefaultValue(PinPath, ChannelValue.ToString(), true, true, false, true)
6289     Если (!NewNode.ValuePinName.IsNone())
6291       Объявляет — FString DefaultValue;
6293       Выбор ветви — switch (NewNode.ValueType)
6295         Ветка ERigControlType::Position
6296         Ветка ERigControlType::Scale
6298           Записывает в DefaultValue значение NewNode.Value.ToString<FVector>()
6299           Выходит из ближайшего цикла или switch — break;
6301         Ветка ERigControlType::Rotator
6303           Записывает в DefaultValue значение NewNode.Value.ToString<FRotator>()
6304           Выходит из ближайшего цикла или switch — break;
6306         Ветка ERigControlType::Transform
6308           Записывает в DefaultValue значение NewNode.Value.ToString<FTransform>()
6309           Выходит из ближайшего цикла или switch — break;
6311         Ветка default
6313           Выходит из ближайшего цикла или switch — break;
6316       Если (!DefaultValue.IsEmpty())
6318         Вызывает GetFocusedController()->SetPinDefaultValue(FString::Printf(TEXT("%s.%s"), *ModelNode->GetName(), *NewNode.ValuePinName.ToString()), DefaultValue, true, true, false, true)
6322     Вызывает URigVMEdGraphUnitNodeSpawner::HookupMutableNode(ModelNode, GetControlRigAssetInterface()->GetRigVMAssetInterface())
6325   Обновляет NodePosition операцией += с NodePositionIncrement
6328 Если (NewNodes.Num() > 0)
6330   Объявляет — TArray<FName> NewNodeNames;
6331   Перебор — for (const FNewNodeData& NewNode : NewNodes)
6333     Вызывает NewNodeNames.Add(NewNode.Name)
6335   Вызывает GetFocusedController()->SetNodeSelection(NewNodeNames)
6336   Вызывает GetFocusedController()->CloseUndoBracket()
6338 Иначе
6340   Вызывает GetFocusedController()->CancelUndoBracket()
```

<a id="sym-47602"></a>

## FControlRigBaseEditor::HandleMakeMetadataGetterSetter

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 6344 · function

```
void FControlRigBaseEditor::HandleMakeMetadataGetterSetter(const bool bIsGetter,const TArray<FRigElementKey> Keys,UEdGraph * Graph,FVector2D NodePosition)
```

AST с фрагментами · строки 6344–6435

```
6346 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
6348 Объявляет — URigHierarchy* Hierarchy = GetHierarchyBeingDebugged();
6349 Объявляет — URigVMController* Controller = GetFocusedController();
6350 Если (Keys.IsEmpty() || !Hierarchy || !Controller)
6354   Завершает вызов без значения
6357 Объявляет — const FRigVMDispatchFactory* GetterDispatchFactory = FRigVMRegistry::Get().FindOrAddDispatchFactory(FRigDispatch_GetMetadata::StaticStruct());
6358 Объявляет — const FRigVMDispatchFactory* SetterDispatchFactory = FRigVMRegistry::Get().FindOrAddDispatchFactory(FRigDispatch_SetMetadata::StaticStruct());
6359 Если (!ensureMsgf(GetterDispatchFactory && SetterDispatchFactory, TEXT("Cannot find factory for meta data getter and setter nodes, skip creating nodes.")))
6361   Завершает вызов без значения
6364 Объявляет — const FRigVMDispatchFactory* Factory = bIsGetter ? GetterDispatchFactory : SetterDispatchFactory;
6365 Вызывает check(Factory)
6367 Объявляет — const FVector2D NodePositionIncrement = bIsGetter ? FVector2D(0.0, 200.0) : FVector2D(360.0, 0.0);
6369 Вызывает Controller->OpenUndoBracket(TEXT("Adding Nodes from Hierarchy"))
6371 Объявляет — TArray<FName> NewNodes;
6372 Цикл — for (int32 Index = 0; Index < Keys.Num(); Index++)
6374   Объявляет — const FRigElementKey Key = Keys[Index];
6376   Объявляет — constexpr const TCHAR* NodeNameOverride = TEXT("");
6377   Объявляет — constexpr bool bSetupUndoRedo_ForAddTemplateNode = true;
6378   Объявляет — constexpr bool bPrintPythonCommand_ForAddTemplateNode = true;
6379   Если (URigVMTemplateNode* ModelNode = Controller->AddTemplateNode( Factory->GetTemplateNotation(), NodePosition, NodeNameOverride, bSetupUndoRedo_ForAddTemplateNode, bPrintPythonCommand_ForAddTemplateNode))
6386     Вызывает NewNodes.Add(ModelNode->GetFName())
6388     Объявляет — constexpr bool bResizeArrays = true;
6389     Объявляет — constexpr bool bSetupUndoRedo = true;
6390     Объявляет — constexpr bool bPrintPythonCommand_ForSetPinDefaultValue = false;
6391     Объявляет — constexpr bool bSetValueOnLinkedPin_ForSetPinDefaultValue = true;
6395     Объявляет — const FString ItemTypePinPath = FString::Printf(TEXT("%s.%s.Type"), *ModelNode->GetName(), TEXT("Item"));
6396     Объявляет — const FString ItemTypeStr = StaticEnum<ERigElementType>()->GetDisplayNameTextByValue((int64)Key.Type).ToString();
6397     Вызывает Controller->SetPinDefaultValue( ItemTypePinPath, ItemTypeStr, bResizeArrays, bSetupUndoRedo, bPrintPythonCommand_ForSetPinDefaultValue, bSetValueOnLinkedPin_ForSetPinDefaultValue)
6408     Объявляет — const FString ItemNamePinPath = FString::Printf(TEXT("%s.%s.Name"), *ModelNode->GetName(), TEXT("Item"));
6409     Вызывает Controller->SetPinDefaultValue( ItemNamePinPath, Key.Name.ToString(), bResizeArrays, bSetupUndoRedo, bPrintPythonCommand_ForSetPinDefaultValue, bSetValueOnLinkedPin_ForSetPinDefaultValue)
6418     Вызывает URigVMEdGraphUnitNodeSpawner::HookupMutableNode(ModelNode, GetControlRigAssetInterface()->GetRigVMAssetInterface())
6420     Вызывает NewNodes.Add(ModelNode->GetFName())
6423   Обновляет NodePosition операцией += с NodePositionIncrement
6426 Если (NewNodes.Num() > 0)
6428   Вызывает Controller->SetNodeSelection(NewNodes)
6429   Вызывает Controller->CloseUndoBracket()
6431 Иначе
6433   Вызывает Controller->CancelUndoBracket()
```

<a id="sym-47603"></a>

## FControlRigBaseEditor::HandleMakeComponentGetterSetter

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 6437 · function

```
void FControlRigBaseEditor::HandleMakeComponentGetterSetter(bool bIsGetter,TArray<FRigComponentKey> Keys,UEdGraph * Graph,FVector2D NodePosition)
```

AST с фрагментами · строки 6437–6529

```
6439 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
6441 Если (Keys.Num() == 0)
6443   Завершает вызов без значения
6446 Объявляет — URigHierarchy* Hierarchy = GetHierarchyBeingDebugged();
6447 Если (Hierarchy == nullptr)
6449   Завершает вызов без значения
6451 Если (GetFocusedController() == nullptr)
6453   Завершает вызов без значения
6456 Вызывает GetFocusedController()->OpenUndoBracket(TEXT("Adding Nodes from Hierarchy"))
6458 Объявляет — static const FRigVMDispatchFactory* GetComponentFactory = FRigVMRegistry_RWLock::Get().FindDispatchFactory(FRigDispatch_GetComponentContent().GetFactoryName());
6459 Объявляет — static const FRigVMDispatchFactory* SetComponentFactory = FRigVMRegistry_RWLock::Get().FindDispatchFactory(FRigDispatch_SetComponentContent().GetFactoryName());
6461 Объявляет — TArray<FName> NewNodes;
6463 Цикл — for (int32 Index = 0; Index < Keys.Num(); Index++)
6465   Объявляет — const FRigComponentKey& Key = Keys[Index];
6466   Объявляет — const FRigBaseComponent* Component = Hierarchy->FindComponent(Key);
6467   Если (Component == nullptr)
6469     Переходит к следующей итерации — continue;
6472   Объявляет — const TRigVMTypeIndex ComponentTypeIndex = FRigVMRegistry_RWLock::Get().GetTypeIndex(Component->GetScriptStruct());
6473   Если (ComponentTypeIndex == INDEX_NONE)
6475     Переходит к следующей итерации — continue;
6478   Объявляет — const FRigVMDispatchFactory* Factory = nullptr;
6479   Записывает в Factory значение bIsGetter ? GetComponentFactory : SetComponentFactory
6481   Вызывает check(Factory)
6483   Объявляет — FVector2D NodePositionIncrement(0.f, 120.f);
6484   Если (!bIsGetter)
6486     Записывает в NodePositionIncrement значение FVector2D(380.f, 0.f)
6489   Если (URigVMTemplateNode* ModelNode = GetFocusedController()->AddTemplateNode(Factory->GetTemplateNotation(), NodePosition, FString(), true, true))
6491     Если (URigVMPin* ComponentPin = ModelNode->FindPin(FRigDispatch_ComponentBase::ComponentArgName.ToString()))
6493       Вызывает GetFocusedController()->ResolveWildCardPin(ComponentPin, ComponentTypeIndex, true, true)
6494       Если (!bIsGetter)
6496         Вызывает GetFocusedController()->SetPinDefaultValue(ComponentPin->GetPinPath(), Component->GetContentAsText(), true, true, false, true)
6500     Если (const URigVMPin* NamePin = ModelNode->FindPin(FRigDispatch_ComponentBase::NameArgName.ToString()))
6502       Вызывает GetFocusedController()->SetPinDefaultValue(NamePin->GetPinPath(), Component->GetName(), true, true, false, true)
6505     Если (const URigVMPin* KeyPin = ModelNode->FindPin(FRigDispatch_ComponentBase::KeyArgName.ToString()))
6507       Объявляет — FString DefaultValue;
6508       Вызывает FRigComponentKey::StaticStruct()->ExportText(DefaultValue, &Key, nullptr, nullptr, PPF_None, nullptr)
6509       Вызывает GetFocusedController()->SetPinDefaultValue(KeyPin->GetPinPath(), DefaultValue, true, true, false, true)
6512     Вызывает URigVMEdGraphUnitNodeSpawner::HookupMutableNode(ModelNode, GetControlRigAssetInterface()->GetRigVMAssetInterface())
6514     Вызывает NewNodes.Add(ModelNode->GetFName())
6517   Обновляет NodePosition операцией += с NodePositionIncrement
6520 Если (NewNodes.Num() > 0)
6522   Вызывает GetFocusedController()->SetNodeSelection(NewNodes)
6523   Вызывает GetFocusedController()->CloseUndoBracket()
6525 Иначе
6527   Вызывает GetFocusedController()->CancelUndoBracket()
```

<a id="sym-47604"></a>

## FControlRigBaseEditor::HandleOnControlModified

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 6531 · function

```
void FControlRigBaseEditor::HandleOnControlModified(UControlRig * Subject,FRigControlElement * ControlElement,const FRigControlModifiedContext & Context)
```

AST · строки 6531–6685

```
6533 Объявляет — UControlRig* DebuggedControlRig = Cast<UControlRig>(GetRigVMAssetInterface()->GetObjectBeingDebugged());
6534 Если (Subject != DebuggedControlRig)
6536   Завершает вызов без значения
6539 Объявляет — FControlRigAssetInterfacePtr Blueprint = GetControlRigAssetInterface();
6540 Если (Blueprint == nullptr)
6542   Завершает вызов без значения
6545 Объявляет — URigHierarchy* Hierarchy = Subject->GetHierarchy();
6547 Если (ControlElement->Settings.bIsTransientControl && !GIsTransacting)
6549   Объявляет — const URigVMUnitNode* UnitNode = nullptr;
6550   Объявляет — const FString NodeName = UControlRig::GetNodeNameFromTransientControl(ControlElement->GetKey());
6551   Объявляет — const FString PoseTarget = UControlRig::GetTargetFromTransientControl(ControlElement->GetKey());
6552   Объявляет — TSharedPtr<FStructOnScope> NodeInstance;
6553   Объявляет — TSharedPtr<FRigDirectManipulationInfo> ManipulationInfo;
6557   Если (DebuggedControlRig && !NodeName.IsEmpty() && !PoseTarget.IsEmpty())
6559     Записывает в UnitNode значение Cast<URigVMUnitNode>(GetFocusedModel()->FindNode(NodeName))
6560     Если (UnitNode)
6562       Если (UnitNode->GetScriptStruct())
6564         Записывает в NodeInstance значение UnitNode->ConstructStructInstance(false)
6565         Записывает в ManipulationInfo значение DebuggedControlRig->GetRigUnitManipulationInfoForTransientControl(ControlElement->GetKey())
6567       Иначе
6569         Записывает в UnitNode значение nullptr
6574   Если (UnitNode && NodeInstance.IsValid() && ManipulationInfo.IsValid())
6576     Объявляет — FRigUnit* UnitInstance = DebuggedControlRig->GetRigUnitInstanceFromScope(NodeInstance);
6577     Вызывает check(UnitInstance)
6579     Объявляет — const FRigPose Pose = DebuggedControlRig->GetHierarchy()->GetPose();
6583     Объявляет — FControlRigExecuteContext& ExecuteContext = DebuggedControlRig->GetRigVMExtendedExecuteContext().GetPublicDataSafe<FControlRigExecuteContext>();
6584     Объявляет — const FRigHierarchyRedirectorGuard RedirectorGuard(DebuggedControlRig);
6585     Если (UnitInstance->UpdateDirectManipulationFromHierarchy(UnitNode, NodeInstance, ExecuteContext, ManipulationInfo))
6587       Вызывает UnitNode->UpdateHostFromStructInstance(DebuggedControlRig, NodeInstance)
6588       Вызывает DebuggedControlRig->GetHierarchy()->SetPose(Pose)
6590       Объявляет — URigVMController* Controller = Blueprint->GetRigVMAssetInterface()->GetOrCreateController(UnitNode->GetGraph());
6591       Объявляет — TMap<FString, FString> PinPathToNewDefaultValue;
6592       Вызывает UnitNode->ComputePinValueDifferences(NodeInstance, PinPathToNewDefaultValue)
6593       Если (!PinPathToNewDefaultValue.IsEmpty())
6597         Объявляет — TGuardValue<bool> DisableBlueprintNotifs(Blueprint->GetRigVMAssetInterface()->bSuspendModelNotificationsForSelf, true);
6599         Если (PinPathToNewDefaultValue.Num() > 1)
6601           Вызывает Controller->OpenUndoBracket(TEXT("Set pin defaults during manipulation"))
6603         Объявляет — bool bChangedSomething = false;
6605         Перебор — for(const TPair<FString, FString>& Pair : PinPathToNewDefaultValue)
6607           Если (const URigVMPin* Pin = UnitNode->FindPin(Pair.Key))
6609             Если (Controller->SetPinDefaultValue(Pin->GetPinPath(), Pair.Value, true, true, true, false, false))
6611               Записывает в bChangedSomething значение true
6616         Если (PinPathToNewDefaultValue.Num() > 1)
6618           Если (bChangedSomething)
6620             Вызывает Controller->CloseUndoBracket()
6622           Иначе
6624             Вызывает Controller->CancelUndoBracket()
6631   Иначе
6633     Объявляет — FRigControlValue ControlValue = Hierarchy->GetControlValue(ControlElement, ERigControlValueType::Current);
6634     Объявляет — const FRigElementKey ElementKey = UControlRig::GetElementKeyFromTransientControl(ControlElement->GetKey());
6636     Если (ElementKey.Type == ERigElementType::Bone)
6638       Объявляет — const FTransform CurrentValue = ControlValue.Get<FRigControlValue::FTransform_Float>().ToTransform();
6639       Объявляет — const FTransform Transform = CurrentValue * Hierarchy->GetControlOffsetTransform(ControlElement, ERigTransformType::CurrentLocal);
6640       Вызывает Blueprint->GetHierarchy()->SetLocalTransform(ElementKey, Transform)
6641       Вызывает Hierarchy->SetLocalTransform(ElementKey, Transform)
6643       Если (IsConstructionModeEnabled())
6645         Вызывает Blueprint->GetHierarchy()->SetInitialLocalTransform(ElementKey, Transform)
6646         Вызывает Hierarchy->SetInitialLocalTransform(ElementKey, Transform)
6648       Иначе
6650         Вызывает UpdateBoneModification(ElementKey.Name, Transform)
6653     Иначе
6653       Если (ElementKey.Type == ERigElementType::Null)
6655         Объявляет — const FTransform GlobalTransform = GetControlRig()->GetControlGlobalTransform(ControlElement->GetFName());
6656         Вызывает Blueprint->GetHierarchy()->SetGlobalTransform(ElementKey, GlobalTransform)
6657         Вызывает Hierarchy->SetGlobalTransform(ElementKey, GlobalTransform)
6658         Если (IsConstructionModeEnabled())
6660           Вызывает Blueprint->GetHierarchy()->SetInitialGlobalTransform(ElementKey, GlobalTransform)
6661           Вызывает Hierarchy->SetInitialGlobalTransform(ElementKey, GlobalTransform)
6666 Иначе
6666   Если (IsConstructionModeEnabled())
6668     Объявляет — FRigControlElement* SourceControlElement = Hierarchy->Find<FRigControlElement>(ControlElement->GetKey());
6669     Объявляет — FRigControlElement* TargetControlElement = Blueprint->GetHierarchy()->Find<FRigControlElement>(ControlElement->GetKey());
6670     Если (SourceControlElement && TargetControlElement)
6672       Записывает в TargetControlElement->Settings значение SourceControlElement->Settings
6675       Если (!Subject->ElementsBeingInteracted.Contains(ControlElement->GetKey()))
6677         Вызывает Blueprint->GetHierarchy()->OnModified().Broadcast(ERigHierarchyNotification::ControlSettingChanged, Blueprint->GetHierarchy(), TargetControlElement)
6682       Вызывает TargetControlElement->CopyPose(SourceControlElement, true, true, true)
```

<a id="sym-47605"></a>

## FControlRigBaseEditor::HandleRefreshEditorFromBlueprintImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 6687 · function

```
void FControlRigBaseEditor::HandleRefreshEditorFromBlueprintImpl(FRigVMEditorAssetInterfacePtr InBlueprint)
```

AST · строки 6687–6691

```
6689 Вызывает OnHierarchyChanged()
6690 Вызывает HandleRefreshEditorFromBlueprintSuper(InBlueprint)
```

<a id="sym-47606"></a>

## FControlRigBaseEditor::HandleOnGetViewportContextMenuDelegate

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 6693 · function

```
UToolMenu * FControlRigBaseEditor::HandleOnGetViewportContextMenuDelegate()
```

AST · строки 6693–6700

```
6695 Если (OnGetViewportContextMenuDelegate.IsBound())
6697   Возвращает OnGetViewportContextMenuDelegate.Execute()
6699 Возвращает nullptr
```

<a id="sym-47607"></a>

## FControlRigBaseEditor::HandleOnViewportContextMenuCommandsDelegate

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 6702 · function

```
TSharedPtr<FUICommandList> FControlRigBaseEditor::HandleOnViewportContextMenuCommandsDelegate()
```

AST · строки 6702–6709

```
6704 Если (OnViewportContextMenuCommandsDelegate.IsBound())
6706   Возвращает OnViewportContextMenuCommandsDelegate.Execute()
6708 Возвращает TSharedPtr<FUICommandList>()
```

<a id="sym-47608"></a>

## FControlRigBaseEditor::OnPreForwardsSolve_AnyThread

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 6711 · function

```
void FControlRigBaseEditor::OnPreForwardsSolve_AnyThread(UControlRig * InRig,const FName & InEventName)
```

AST · строки 6711–6735

```
6714 Если (SharedRigVMEditorRef()->IsRunGraphOnceOn())
6716   Вызывает OnRunGraphOnceToggledImpl(true)
6721 Если (InRig->GetWorld()->IsPlayInEditor())
6723   Если (!InRig->GetWorld()->IsPaused())
6726     Записывает в InRig->InputPoseOnDebuggedRig значение InRig->GetHierarchy()->GetPose(false, false)
6728   Иначе
6732     Вызывает InRig->GetHierarchy()->SetPose(InRig->InputPoseOnDebuggedRig)
```

<a id="sym-47609"></a>

## FControlRigBaseEditor::OnPostForwardsSolve_AnyThread

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 6737 · function

```
void FControlRigBaseEditor::OnPostForwardsSolve_AnyThread(UControlRig * InRig,const FName & InEventName)
```

AST · строки 6737–6758

```
6739 Объявляет — const UControlRig* ControlRig = GetControlRig();
6740 Если (!ControlRig || ControlRig != InRig)
6742   Завершает вызов без значения
6746 Если (ControlRig->GetEvaluationsLeft() == 1)
6748   Если (const URigHierarchy* Hierarchy = ControlRig->GetHierarchy())
6750     Объявляет — static const FRigElementKeyCollection EmptyCollection;
6751     Записывает в BonePoseFromLastEvaluation значение Hierarchy->GetPose(false, ERigElementType::Bone, EmptyCollection, false)
6754 Иначе
6756   Вызывает BonePoseFromLastEvaluation.Reset()
```

<a id="sym-47610"></a>

## FControlRigBaseEditor::OnPreConstructionForUI_AnyThread

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 6760 · function

```
void FControlRigBaseEditor::OnPreConstructionForUI_AnyThread(UControlRig * InRig,const FName & InEventName)
```

AST · строки 6760–6784

```
6762 Записывает в bIsConstructionEventRunning значение true
6764 Если (ShouldExecuteControlRig(InRig))
6766   Вызывает PreConstructionPose.Reset()
6767   Если (FControlRigEditorEditMode* EditMode = GetEditMode())
6769     Если (!EditMode->ModifiedRigElements.IsEmpty())
6771       Записывает в PreConstructionPose значение InRig->GetHierarchy()->GetPose(false, ERigElementType::ToResetAfterConstructionEvent, TArrayView<FRigElementKey>(EditMode->ModifiedRigElements))
6775   Если (const FControlRigAssetInterfacePtr RigBlueprint = GetControlRigAssetInterface())
6777     Если (RigBlueprint->IsControlRigModule())
6779       Записывает в SocketStates значение InRig->GetHierarchy()->GetSocketStates()
6780       Записывает в ConnectorStates значение RigBlueprint->GetHierarchy()->GetConnectorStates()
```

<a id="sym-47611"></a>

## FControlRigBaseEditor::OnPreConstruction_AnyThread

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 6786 · function

```
void FControlRigBaseEditor::OnPreConstruction_AnyThread(UControlRig * InRig,const FName & InEventName)
```

AST · строки 6786–6810

```
6788 Если (FControlRigAssetInterfacePtr RigBlueprint = GetControlRigAssetInterface())
6790   Если (RigBlueprint->IsControlRigModule())
6792     Если (USkeletalMesh* PreviewSkeletalMesh = RigBlueprint->GetPreviewSkeletalMesh().Get())
6794       Если (URigHierarchy* Hierarchy = InRig->GetHierarchy())
6796         Если (URigHierarchyController* Controller = Hierarchy->GetController(true))
6798           Вызывает Controller->ImportPreviewSkeletalMesh(PreviewSkeletalMesh, false, false, false, false)
6802       Если (ShouldExecuteControlRig(InRig))
6804         Вызывает RigBlueprint->GetHierarchy()->RestoreSocketsFromStates(SocketStates)
6805         Вызывает InRig->GetHierarchy()->RestoreSocketsFromStates(SocketStates)
```

<a id="sym-47612"></a>

## FControlRigBaseEditor::OnPostConstruction_AnyThread

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 6812 · function

```
void FControlRigBaseEditor::OnPostConstruction_AnyThread(UControlRig * InRig,const FName & InEventName)
```

AST · строки 6812–6905

```
6814 Записывает в bIsConstructionEventRunning значение false
6815 Объявляет — const bool bShouldExecute = ShouldExecuteControlRig(InRig);
6817 Если (FControlRigAssetInterfacePtr RigBlueprint = GetControlRigAssetInterface())
6819   Если (bShouldExecute && RigBlueprint->IsControlRigModule())
6821     Вызывает RigBlueprint->GetHierarchy()->RestoreConnectorsFromStates(ConnectorStates)
6824   Если (bShouldExecute && RigBlueprint->IsModularRig())
6827     Если (RigBlueprint->GetModularRigModel().Connections.IsEmpty() && RigBlueprint->GetModularRigModel().Modules.Num() == 1 && RigBlueprint->GetHierarchy()->Num(ERigElementType::Bone) > 0)
6829       Объявляет — const FRigModuleReference& RootModule = RigBlueprint->GetModularRigModel().Modules[0];
6831       Объявляет — FSoftObjectPath DefaultRootModulePath = UControlRigSettings::Get()->DefaultRootModule;
6832       Объявляет — UObject* DefaultRootModuleObj = DefaultRootModulePath.TryLoad();
6833       Если (!DefaultRootModuleObj)
6835         Записывает в DefaultRootModulePath значение FString::Printf(TEXT("%s_C"), *UControlRigSettings::Get()->DefaultRootModule.GetAssetPathString())
6836         Записывает в DefaultRootModuleObj значение DefaultRootModulePath.TryLoad()
6838       Объявляет — FControlRigAssetStrongReference ControlRigAssetReference;
6839       Если (DefaultRootModuleObj)
6841         Записывает в ControlRigAssetReference значение FControlRigAssetStrongReference(DefaultRootModuleObj)
6844       Если (ControlRigAssetReference.IsValid())
6846         Если (ControlRigAssetReference.Get() == RootModule.ControlRigAssetReference.Get())
6848           Если (const FRigConnectorElement* PrimaryConnector = RootModule.FindPrimaryConnector(RigBlueprint->GetHierarchy()))
6850             Если (const FRigBoneElement* RootBone = RigBlueprint->GetHierarchy()->GetBones()[0])
6852               Если (UModularRigController* ModularRigController = RigBlueprint->GetModularRigModel().GetController())
6854                 Операция — (void)ModularRigController->ConnectConnectorToElement(PrimaryConnector->GetKey(), RootBone->GetKey(), false, false, false)
6864 Объявляет — const uint32 HierarchyHash = InRig->GetHierarchy()->GetTopologyHash(false);
6865 Если (LastHierarchyHash != HierarchyHash)
6867   Записывает в LastHierarchyHash значение HierarchyHash
6869   Объявляет — auto Task = [this, InRig]() { CacheNameLists(); SynchronizeViewportBoneSelection(); RebindToSkeletalMeshComponent(); if(DetailViewShowsAnyRigElement()) { const TArray<FRigHierarchyKey> Keys = GetSelectedRigElementsFromDetailView(); SetDetailViewForRigElements(Keys); } if (FControlRigEditorEditMode* EditMode = GetEditMode()) { if (InRig) { EditMode->bDrawHierarchyBones = !InRig->GetHierarchy()->GetBones().IsEmpty(); } } };
6889   Если (IsInGameThread())
6891     Вызывает Task()
6893   Иначе
6895     Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [Task]() { Task(); })
6901 Иначе
6901   Если (bShouldExecute)
6903     Вызывает InRig->GetHierarchy()->SetPose(PreConstructionPose, ERigTransformType::CurrentGlobal)
```

<a id="sym-47613"></a>

## FControlRigBaseEditor::OnPostConstruction_AnyThread::__anon01d72d0b4902

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 6870 · function

```
FControlRigBaseEditor::OnPostConstruction_AnyThread::__anon01d72d0b4902()
```

Лямбда AST · строки 6870–6887

```
6869 Захват лямбды — [this, InRig]
6871 Вызывает CacheNameLists()
6872 Вызывает SynchronizeViewportBoneSelection()
6873 Вызывает RebindToSkeletalMeshComponent()
6874 Если (DetailViewShowsAnyRigElement())
6876   Объявляет — const TArray<FRigHierarchyKey> Keys = GetSelectedRigElementsFromDetailView();
6877   Вызывает SetDetailViewForRigElements(Keys)
6880 Если (FControlRigEditorEditMode* EditMode = GetEditMode())
6882   Если (InRig)
6884     Записывает в EditMode->bDrawHierarchyBones значение !InRig->GetHierarchy()->GetBones().IsEmpty()
```

<a id="sym-47614"></a>

## FControlRigBaseEditor::OnPostConstruction_AnyThread::__anon01d72d0b4a02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 6896 · function

```
FControlRigBaseEditor::OnPostConstruction_AnyThread::__anon01d72d0b4a02()
```

Лямбда AST · строки 6896–6898

```
6895 Захват лямбды — [Task]
6897 Вызывает Task()
```

<a id="sym-47615"></a>

## FControlRigBaseEditor::OnEarlyExit_AnyThread

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 6907 · function

```
void FControlRigBaseEditor::OnEarlyExit_AnyThread(URigVMHost * InHost,URigVMHost::EEarlyExitReason InReason)
```

AST · строки 6907–6932

```
6909 Если (InReason != URigVMHost::EEarlyExitReason_NoEvaluationsLeft)
6911   Завершает вызов без значения
6914 Объявляет — UControlRig* ControlRig = GetControlRig();
6915 Если (!ControlRig || ControlRig != InHost)
6917   Завершает вызов без значения
6920 Объявляет — URigHierarchy* Hierarchy = ControlRig->GetHierarchy();
6921 Если (!Hierarchy)
6923   Завершает вызов без значения
6926 Если (BonePoseFromLastEvaluation.Num() == 0)
6928   Завершает вызов без значения
6931 Вызывает Hierarchy->SetPose(BonePoseFromLastEvaluation, ERigTransformType::CurrentGlobal)
```

<a id="sym-47616"></a>

## FControlRigBaseEditor::SetupTimelineDelegates

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 6934 · function

```
void FControlRigBaseEditor::SetupTimelineDelegates(FAnimationScrubPanelDelegates & InOutDelegates)
```

AST · строки 6934–6951

```
6936 Объявляет — TSharedRef<FControlRigBaseEditor> SharedEditor = SharedRef();
6937 Вызывает InOutDelegates.IsRecordingActiveDelegate.BindSP(SharedEditor, &FControlRigBaseEditor::HandleReplayIsRecordingActive)
6938 Вызывает InOutDelegates.GetRecordingVisibilityDelegate.BindSP(SharedEditor, &FControlRigBaseEditor::HandleGetReplayRecordButtonVisibility)
6939 Вызывает InOutDelegates.StartRecordingDelegate.BindSP(SharedEditor, &FControlRigBaseEditor::HandleReplayStartRecording)
6940 Вызывает InOutDelegates.StopRecordingDelegate.BindSP(SharedEditor, &FControlRigBaseEditor::HandleReplayStopRecording)
6941 Вызывает InOutDelegates.GetPlaybackModeDelegate.BindSP(SharedEditor, &FControlRigBaseEditor::HandleReplayGetPlaybackMode)
6942 Вызывает InOutDelegates.SetPlaybackModeDelegate.BindSP(SharedEditor, &FControlRigBaseEditor::HandleReplaySetPlaybackMode)
6943 Вызывает InOutDelegates.GetPlaybackTimeDelegate.BindSP(SharedEditor, &FControlRigBaseEditor::HandleReplayGetPlaybackTime)
6944 Вызывает InOutDelegates.SetPlaybackTimeDelegate.BindSP(SharedEditor, &FControlRigBaseEditor::HandleReplaySetPlaybackTime)
6945 Вызывает InOutDelegates.StepForwardDelegate.BindSP(SharedEditor, &FControlRigBaseEditor::HandleReplayStepForward)
6946 Вызывает InOutDelegates.StepBackwardDelegate.BindSP(SharedEditor, &FControlRigBaseEditor::HandleReplayStepBackward)
6947 Вызывает InOutDelegates.GetIsLoopingDelegate.BindSP(SharedEditor, &FControlRigBaseEditor::HandleReplayGetIsLooping)
6948 Вызывает InOutDelegates.SetIsLoopingDelegate.BindSP(SharedEditor, &FControlRigBaseEditor::HandleReplaySetIsLooping)
6949 Вызывает InOutDelegates.GetPlaybackTimeRangeDelegate.BindSP(SharedEditor, &FControlRigBaseEditor::HandleReplayGetPlaybackTimeRange)
6950 Вызывает InOutDelegates.GetNumberOfKeysDelegate.BindSP(SharedEditor, &FControlRigBaseEditor::HandleReplayGetNumberOfKeys)
```

<a id="sym-47617"></a>

## FControlRigBaseEditor::ShowReplayOnTimeline

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 6953 · function

```
bool FControlRigBaseEditor::ShowReplayOnTimeline() const
```

AST · строки 6953–6963

```
6955 Если (ReplayStrongPtr.IsValid())
6957   Если (GetControlRig()->Replay.Get() == ReplayStrongPtr.Get())
6959     Возвращает !ReplayStrongPtr->IsRecording()
6962 Возвращает false
```

<a id="sym-47618"></a>

## FControlRigBaseEditor::HandleReplayIsRecordingActive

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 6965 · function

```
TOptional<bool> FControlRigBaseEditor::HandleReplayIsRecordingActive() const
```

AST · строки 6965–6972

```
6967 Если (!ShowReplayOnTimeline())
6969   Возвращает TOptional<bool>()
6971 Возвращает ReplayStrongPtr->IsRecording()
```

<a id="sym-47619"></a>

## FControlRigBaseEditor::HandleGetReplayRecordButtonVisibility

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 6974 · function

```
TOptional<EVisibility> FControlRigBaseEditor::HandleGetReplayRecordButtonVisibility() const
```

AST · строки 6974–6981

```
6976 Если (ReplayStrongPtr.IsValid())
6978   Возвращает EVisibility::Collapsed
6980 Возвращает TOptional<EVisibility>()
```

<a id="sym-47620"></a>

## FControlRigBaseEditor::HandleReplayStartRecording

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 6983 · function

```
bool FControlRigBaseEditor::HandleReplayStartRecording()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 6983–6987

```
6986 Возвращает false
```

<a id="sym-47621"></a>

## FControlRigBaseEditor::HandleReplayStopRecording

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 6989 · function

```
bool FControlRigBaseEditor::HandleReplayStopRecording()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 6989–6993

```
6992 Возвращает false
```

<a id="sym-47622"></a>

## FControlRigBaseEditor::HandleReplayGetPlaybackMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 6995 · function

```
TOptional<int32> FControlRigBaseEditor::HandleReplayGetPlaybackMode() const
```

AST · строки 6995–7002

```
6997 Если (!ShowReplayOnTimeline())
6999   Возвращает TOptional<int32>()
7001 Возвращает (ReplayStrongPtr->IsReplaying() && !ReplayStrongPtr->IsPaused()) ? (int32)EPlaybackMode::PlayingForward : (int32)EPlaybackMode::Stopped
```

<a id="sym-47623"></a>

## FControlRigBaseEditor::HandleReplaySetPlaybackMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 7004 · function

```
bool FControlRigBaseEditor::HandleReplaySetPlaybackMode(int32 InPlaybackMode)
```

AST · строки 7004–7019

```
7006 Если (!ShowReplayOnTimeline())
7008   Возвращает false
7010 Если (InPlaybackMode == (int32)EPlaybackMode::Stopped)
7012   Вызывает ReplayStrongPtr->PauseReplay()
7014 Иначе
7016   Вызывает ReplayStrongPtr->StartReplay(GetControlRig())
7018 Возвращает true
```

<a id="sym-47624"></a>

## FControlRigBaseEditor::HandleReplayGetPlaybackTime

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 7021 · function

```
TOptional<float> FControlRigBaseEditor::HandleReplayGetPlaybackTime() const
```

AST · строки 7021–7028

```
7023 Если (!ShowReplayOnTimeline())
7025   Возвращает TOptional<float>()
7027 Возвращает GetControlRig()->GetAbsoluteTime()
```

<a id="sym-47625"></a>

## FControlRigBaseEditor::HandleReplaySetPlaybackTime

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 7030 · function

```
bool FControlRigBaseEditor::HandleReplaySetPlaybackTime(float InTime,bool bStopPlayback)
```

AST · строки 7030–7047

```
7032 Если (!ShowReplayOnTimeline())
7034   Возвращает false
7036 Если (bStopPlayback)
7038   Вызывает HandleReplaySetPlaybackMode(EPlaybackMode::Stopped)
7041 Объявляет — const int32 TimeIndex = ReplayStrongPtr->InputTracks.GetTimeIndex(InTime);
7042 Если (TimeIndex != INDEX_NONE)
7044   Вызывает GetControlRig()->SetReplayTimeIndex(TimeIndex)
7046 Возвращает true
```

<a id="sym-47626"></a>

## FControlRigBaseEditor::HandleReplayStepForward

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 7049 · function

```
bool FControlRigBaseEditor::HandleReplayStepForward()
```

AST · строки 7049–7064

```
7051 Если (!ShowReplayOnTimeline())
7053   Возвращает false
7056 Вызывает HandleReplaySetPlaybackMode(EPlaybackMode::Stopped)
7058 Объявляет — const int32 PreviousTimeIndex = GetControlRig()->GetReplayTimeIndex();
7059 Если (PreviousTimeIndex < ReplayStrongPtr->InputTracks.GetNumTimes() - 1)
7061   Вызывает GetControlRig()->SetReplayTimeIndex(PreviousTimeIndex + 1)
7063 Возвращает true
```

<a id="sym-47627"></a>

## FControlRigBaseEditor::HandleReplayStepBackward

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 7066 · function

```
bool FControlRigBaseEditor::HandleReplayStepBackward()
```

AST · строки 7066–7081

```
7068 Если (!ShowReplayOnTimeline())
7070   Возвращает false
7073 Вызывает HandleReplaySetPlaybackMode(EPlaybackMode::Stopped)
7075 Объявляет — const int32 PreviousTimeIndex = GetControlRig()->GetReplayTimeIndex();
7076 Если (PreviousTimeIndex > 0)
7078   Вызывает GetControlRig()->SetReplayTimeIndex(PreviousTimeIndex - 1)
7080 Возвращает true
```

<a id="sym-47628"></a>

## FControlRigBaseEditor::HandleReplayGetIsLooping

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 7083 · function

```
TOptional<bool> FControlRigBaseEditor::HandleReplayGetIsLooping() const
```

AST · строки 7083–7091

```
7085 Если (!ShowReplayOnTimeline())
7087   Возвращает TOptional<bool>()
7090 Возвращает true
```

<a id="sym-47629"></a>

## FControlRigBaseEditor::HandleReplaySetIsLooping

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 7093 · function

```
bool FControlRigBaseEditor::HandleReplaySetIsLooping(bool bIsLooping)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 7093–7097

```
7096 Возвращает true
```

<a id="sym-47630"></a>

## FControlRigBaseEditor::HandleReplayGetPlaybackTimeRange

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 7099 · function

```
TOptional<FVector2f> FControlRigBaseEditor::HandleReplayGetPlaybackTimeRange() const
```

AST · строки 7099–7106

```
7101 Если (!ShowReplayOnTimeline())
7103   Возвращает TOptional<FVector2f>()
7105 Возвращает FVector2f(ReplayStrongPtr->GetTimeRange())
```

<a id="sym-47631"></a>

## FControlRigBaseEditor::HandleReplayGetNumberOfKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 7108 · function

```
TOptional<uint32> FControlRigBaseEditor::HandleReplayGetNumberOfKeys() const
```

AST · строки 7108–7115

```
7110 Если (!ShowReplayOnTimeline())
7112   Возвращает TOptional<uint32>()
7114 Возвращает static_cast<uint32>(ReplayStrongPtr->InputTracks.GetNumTimes())
```

<a id="sym-47632"></a>

## FControlRigBaseEditor::GetReplayValidationErrorVisibility

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 7117 · function

```
EVisibility FControlRigBaseEditor::GetReplayValidationErrorVisibility() const
```

AST · строки 7117–7129

```
7119 Если (ReplayStrongPtr.IsValid())
7121   Если (ReplayStrongPtr->IsReplaying() && ReplayStrongPtr->GetPlaybackMode() == EControlRigReplayPlaybackMode::ReplayInputs && ReplayStrongPtr->HasValidationErrors())
7125     Возвращает EVisibility::Visible
7128 Возвращает EVisibility::Collapsed
```

<a id="sym-47633"></a>

## FControlRigBaseEditor::GetReplayValidationErrorTooltip

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.cpp, строка 7131 · function

```
FText FControlRigBaseEditor::GetReplayValidationErrorTooltip() const
```

AST · строки 7131–7144

```
7133 Если (ReplayStrongPtr.IsValid())
7135   Объявляет — const TArray<FString>& ValidationErrors = ReplayStrongPtr->GetValidationErrors();
7136   Если (!ValidationErrors.IsEmpty())
7138     Объявляет — static const FText Format = LOCTEXT("ReplayValidationErrorTooltipFormat", "The results from the rig don't match the expected values in the replay.\nSwitch to ground truth to compare or check the output log.\n{0}");
7139     Объявляет — const TArrayView<const FString> ClampedValidationErrors(ValidationErrors.GetData(), FMath::Min(20, ValidationErrors.Num()));
7140     Возвращает FText::Format(Format, FText::FromString(FString::Join(ClampedValidationErrors, TEXT("\n"))))
7143 Возвращает FText()
```

<a id="sym-47634"></a>

## FControlRigEditorModes::GetLocalizedMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 45 · function

```
FText FControlRigEditorModes::GetLocalizedMode(const FName InMode)
```

AST · строки 45–58

```
47 Объявляет — static TMap< FName, FText > LocModes;
49 Если (LocModes.Num() == 0)
51   Вызывает LocModes.Add(ControlRigEditorMode, NSLOCTEXT("ControlRigEditorModes", "ControlRigEditorMode", "Rigging"))
54 Вызывает check(InMode != NAME_None)
55 Объявляет — const FText* OutDesc = LocModes.Find(InMode);
56 Вызывает check(OutDesc)
57 Возвращает *OutDesc
```

<a id="sym-47635"></a>

## FControlRigEditorModes::FControlRigEditorModes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 60 · function

```
FControlRigEditorModes::FControlRigEditorModes()
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-47636"></a>

## IControlRigBaseEditor::SharedRigVMEditorRef

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 66 · prototype

```
TSharedRef<IRigVMEditor> IControlRigBaseEditor::SharedRigVMEditorRef()
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47637"></a>

## IControlRigBaseEditor::SharedControlRigEditorRef

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 67 · prototype

```
TSharedRef<IControlRigBaseEditor> IControlRigBaseEditor::SharedControlRigEditorRef()
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47638"></a>

## IControlRigBaseEditor::SharedRef

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 68 · prototype

```
TSharedRef<FControlRigBaseEditor> IControlRigBaseEditor::SharedRef()
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47639"></a>

## IControlRigBaseEditor::SharedRigVMEditorRef

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 69 · prototype

```
TSharedRef<const IRigVMEditor> IControlRigBaseEditor::SharedRigVMEditorRef() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47640"></a>

## IControlRigBaseEditor::GetControlRigBlueprint

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 72 · prototype

```
UControlRigBlueprint * IControlRigBaseEditor::GetControlRigBlueprint() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47641"></a>

## IControlRigBaseEditor::GetControlRigAssetInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 73 · prototype

```
FControlRigAssetInterfacePtr IControlRigBaseEditor::GetControlRigAssetInterface() const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47642"></a>

## IControlRigBaseEditor::GetHostingApp

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 74 · prototype

```
TSharedPtr<FAssetEditorToolkit> IControlRigBaseEditor::GetHostingApp()
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47643"></a>

## IControlRigBaseEditor::GetControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 75 · prototype

```
UControlRig * IControlRigBaseEditor::GetControlRig() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47644"></a>

## IControlRigBaseEditor::GetPersonaToolkit

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 77 · prototype

```
TSharedRef<IPersonaToolkit> IControlRigBaseEditor::GetPersonaToolkit() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47645"></a>

## IControlRigBaseEditor::Compile

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 79 · prototype

```
void IControlRigBaseEditor::Compile()
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47646"></a>

## IControlRigBaseEditor::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 81 · prototype

```
IControlRigBaseEditor::DECLARE_MULTICAST_DELEGATE_TwoParams(FControlRigEditorClosed,IControlRigBaseEditor *,FControlRigAssetInterfacePtr)
```

Явное объявление · строки 81–81

```
Объявляет многоадресный делегат. Аргументы объявления — (FControlRigEditorClosed,IControlRigBaseEditor *,FControlRigAssetInterfacePtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-47647"></a>

## IControlRigBaseEditor::OnEditorClosed

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 82 · prototype

```
FControlRigEditorClosed & IControlRigBaseEditor::OnEditorClosed()
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47648"></a>

## IControlRigBaseEditor::GetKeyDownDelegate

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 83 · prototype

```
FPersonaViewportKeyDownDelegate & IControlRigBaseEditor::GetKeyDownDelegate()
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47649"></a>

## IControlRigBaseEditor::OnGetViewportContextMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 84 · prototype

```
FOnGetContextMenu & IControlRigBaseEditor::OnGetViewportContextMenu()
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47650"></a>

## IControlRigBaseEditor::OnViewportContextMenuCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 85 · prototype

```
FNewMenuCommandsDelegate & IControlRigBaseEditor::OnViewportContextMenuCommands()
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47651"></a>

## IControlRigBaseEditor::OnRequestNavigateToConnectorWarning

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 86 · prototype

```
FSimpleMulticastDelegate & IControlRigBaseEditor::OnRequestNavigateToConnectorWarning()
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47652"></a>

## IControlRigBaseEditor::GetEditMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 87 · prototype

```
FControlRigEditorEditMode * IControlRigBaseEditor::GetEditMode() const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47653"></a>

## IControlRigBaseEditor::GetEventQueueComboValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 88 · prototype

```
int32 IControlRigBaseEditor::GetEventQueueComboValue() const
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47654"></a>

## IControlRigBaseEditor::OnHierarchyChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 89 · prototype

```
void IControlRigBaseEditor::OnHierarchyChanged()
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47655"></a>

## IControlRigBaseEditor::SetDetailViewForRigElements

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 91 · prototype

```
void IControlRigBaseEditor::SetDetailViewForRigElements()
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47656"></a>

## IControlRigBaseEditor::SetDetailViewForRigElements

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 92 · prototype

```
void IControlRigBaseEditor::SetDetailViewForRigElements(const TArray<FRigHierarchyKey> & InKeys)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47657"></a>

## IControlRigBaseEditor::ClearDetailObject

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 93 · prototype

```
void IControlRigBaseEditor::ClearDetailObject(bool bChangeUISelectionState=true)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47658"></a>

## IControlRigBaseEditor::FindReferencesOfItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 94 · prototype

```
void IControlRigBaseEditor::FindReferencesOfItem(const FRigHierarchyKey & InKey)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47659"></a>

## IControlRigBaseEditor::GetRigHierarchyTabCount

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 96 · prototype

```
int32 IControlRigBaseEditor::GetRigHierarchyTabCount() const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47660"></a>

## IControlRigBaseEditor::IncreaseRigHierarchyTabCount

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 97 · prototype

```
void IControlRigBaseEditor::IncreaseRigHierarchyTabCount()
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47661"></a>

## IControlRigBaseEditor::DecreaseRigHierarchyTabCount

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 98 · prototype

```
void IControlRigBaseEditor::DecreaseRigHierarchyTabCount()
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47662"></a>

## IControlRigBaseEditor::GetModularRigHierarchyTabCount

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 100 · prototype

```
int32 IControlRigBaseEditor::GetModularRigHierarchyTabCount() const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47663"></a>

## IControlRigBaseEditor::IncreaseModularRigHierarchyTabCount

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 101 · prototype

```
void IControlRigBaseEditor::IncreaseModularRigHierarchyTabCount()
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47664"></a>

## IControlRigBaseEditor::DecreaseModularRigHierarchyTabCount

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 102 · prototype

```
void IControlRigBaseEditor::DecreaseModularRigHierarchyTabCount()
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47665"></a>

## IControlRigBaseEditor::GetSuspendDetailsPanelRefreshFlag

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 104 · prototype

```
bool & IControlRigBaseEditor::GetSuspendDetailsPanelRefreshFlag()
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47666"></a>

## IControlRigBaseEditor::GetReplayPlaybackMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 105 · prototype

```
EControlRigReplayPlaybackMode IControlRigBaseEditor::GetReplayPlaybackMode() const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47667"></a>

## IControlRigBaseEditor::GetSelectedModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 106 · prototype

```
TArray<FName> IControlRigBaseEditor::GetSelectedModules() const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47668"></a>

## IControlRigBaseEditor::RefreshDetailView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 108 · prototype

```
void IControlRigBaseEditor::RefreshDetailView()
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47669"></a>

## IControlRigBaseEditor::ComputePersonaProjectedScreenPos

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 109 · prototype

```
FVector2D IControlRigBaseEditor::ComputePersonaProjectedScreenPos(const FVector & InWorldPos,bool bClampToScreenRectangle=false)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47670"></a>

## IControlRigBaseEditor::SetDetailViewForRigModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 110 · prototype

```
void IControlRigBaseEditor::SetDetailViewForRigModules(const TArray<FName> InModuleNames)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47671"></a>

## IControlRigBaseEditor::GetPreviewInstance

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 112 · prototype

```
UAnimPreviewInstance * IControlRigBaseEditor::GetPreviewInstance() const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47672"></a>

## IControlRigBaseEditor::SetPreviewInstance

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 113 · prototype

```
void IControlRigBaseEditor::SetPreviewInstance(UAnimPreviewInstance * InPreviewInstance)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47673"></a>

## IControlRigBaseEditor::RemoveBoneModification

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 115 · prototype

```
void IControlRigBaseEditor::RemoveBoneModification(FName BoneName)
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47674"></a>

## IControlRigBaseEditor::GetHierarchyBeingDebugged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 116 · prototype

```
URigHierarchy * IControlRigBaseEditor::GetHierarchyBeingDebugged() const
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47675"></a>

## IControlRigBaseEditor::FilterDraggedKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 118 · prototype

```
void IControlRigBaseEditor::FilterDraggedKeys(TArray<FRigElementKey> & Keys,bool bRemoveNameSpace)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47676"></a>

## IControlRigBaseEditor::GetFocusedController

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 119 · prototype

```
URigVMController * IControlRigBaseEditor::GetFocusedController() const
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47677"></a>

## IControlRigBaseEditor::InitRigVMEditorSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 123 · prototype

```
void IControlRigBaseEditor::InitRigVMEditorSuper(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,FRigVMEditorAssetInterfacePtr InRigVMBlueprint)
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47678"></a>

## IControlRigBaseEditor::IsControlRigLegacyEditor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 125 · prototype

```
bool IControlRigBaseEditor::IsControlRigLegacyEditor() const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47679"></a>

## IControlRigBaseEditor::GetRigVMAssetInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 126 · prototype

```
FRigVMEditorAssetInterfacePtr IControlRigBaseEditor::GetRigVMAssetInterface() const
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47680"></a>

## IControlRigBaseEditor::GetRigVMHost

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 127 · prototype

```
URigVMHost * IControlRigBaseEditor::GetRigVMHost() const
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47681"></a>

## IControlRigBaseEditor::IsEditorInitialized

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 128 · prototype

```
bool IControlRigBaseEditor::IsEditorInitialized() const
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47682"></a>

## IControlRigBaseEditor::GetToolkitCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 130 · prototype

```
TSharedRef<FUICommandList> IControlRigBaseEditor::GetToolkitCommands()
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47683"></a>

## IControlRigBaseEditor::GetPreviewScene

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 131 · prototype

```
FPreviewScene * IControlRigBaseEditor::GetPreviewScene()
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47684"></a>

## IControlRigBaseEditor::IsDetailsPanelRefreshSuspended

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 132 · prototype

```
bool IControlRigBaseEditor::IsDetailsPanelRefreshSuspended() const
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47685"></a>

## IControlRigBaseEditor::GetSelectedObjects

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 133 · prototype

```
TArray<TWeakObjectPtr<UObject>> IControlRigBaseEditor::GetSelectedObjects() const
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47686"></a>

## IControlRigBaseEditor::GetDetailWrapperClass

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 134 · prototype

```
UClass * IControlRigBaseEditor::GetDetailWrapperClass() const
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47687"></a>

## IControlRigBaseEditor::OnWrappedPropertyChangedChainEvent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 135 · prototype

```
void IControlRigBaseEditor::OnWrappedPropertyChangedChainEvent(URigVMDetailsViewWrapperObject * InWrapperObject,const FString & InPropertyPath,FPropertyChangedChainEvent & InPropertyChangedChainEvent)
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47688"></a>

## IControlRigBaseEditor::SetDetailObjects

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 136 · prototype

```
void IControlRigBaseEditor::SetDetailObjects(const TArray<UObject * > & InObjects)
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47689"></a>

## IControlRigBaseEditor::SetDetailObjectsSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 137 · prototype

```
void IControlRigBaseEditor::SetDetailObjectsSuper(const TArray<UObject * > & InObjects)
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47690"></a>

## IControlRigBaseEditor::SetDetailObjectFilter

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 138 · prototype

```
void IControlRigBaseEditor::SetDetailObjectFilter(TSharedPtr<FDetailsViewObjectFilter> InObjectFilter)
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47691"></a>

## IControlRigBaseEditor::DetailViewShowsStruct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 139 · prototype

```
bool IControlRigBaseEditor::DetailViewShowsStruct(UScriptStruct * InStruct) const
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47692"></a>

## IControlRigBaseEditor::GetInspector

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 140 · prototype

```
TSharedPtr<class SWidget> IControlRigBaseEditor::GetInspector() const
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47693"></a>

## IControlRigBaseEditor::GetEventQueue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 141 · prototype

```
TArray<FName> IControlRigBaseEditor::GetEventQueue() const
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47694"></a>

## IControlRigBaseEditor::SummonSearchUI

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 142 · prototype

```
void IControlRigBaseEditor::SummonSearchUI(bool bSetFindWithinBlueprint,FString NewSearchTerms=FString (),bool bSelectFirstResult=false)
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47695"></a>

## IControlRigBaseEditor::GetObjectsCurrentlyBeingEdited

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 143 · prototype

```
const TArray<UObject * > * IControlRigBaseEditor::GetObjectsCurrentlyBeingEdited() const
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47696"></a>

## IControlRigBaseEditor::UpdateRigVMHost

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 144 · prototype

```
void IControlRigBaseEditor::UpdateRigVMHost()
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47697"></a>

## IControlRigBaseEditor::RefreshDetailViewSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 145 · prototype

```
void IControlRigBaseEditor::RefreshDetailViewSuper()
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47698"></a>

## IControlRigBaseEditor::CacheNameLists

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 146 · prototype

```
void IControlRigBaseEditor::CacheNameLists()
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47699"></a>

## IControlRigBaseEditor::GetEditorModeManagerImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 147 · prototype

```
FEditorModeTools & IControlRigBaseEditor::GetEditorModeManagerImpl() const
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47700"></a>

## IControlRigBaseEditor::GetEditorModeNameImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 148 · prototype

```
const FName IControlRigBaseEditor::GetEditorModeNameImpl() const
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47701"></a>

## IControlRigBaseEditor::GetFocusedModel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 149 · prototype

```
URigVMGraph * IControlRigBaseEditor::GetFocusedModel() const
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47702"></a>

## IControlRigBaseEditor::GetOuterForHostSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 150 · prototype

```
UObject * IControlRigBaseEditor::GetOuterForHostSuper() const
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47703"></a>

## IControlRigBaseEditor::CompileSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 151 · prototype

```
void IControlRigBaseEditor::CompileSuper()
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47704"></a>

## IControlRigBaseEditor::HandleModifiedEventSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 152 · prototype

```
void IControlRigBaseEditor::HandleModifiedEventSuper(ERigVMGraphNotifType InNotifType,URigVMGraph * InGraph,UObject * InSubject)
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47705"></a>

## IControlRigBaseEditor::OnCreateGraphEditorCommandsSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 153 · prototype

```
void IControlRigBaseEditor::OnCreateGraphEditorCommandsSuper(TSharedPtr<FUICommandList> GraphEditorCommandsList)
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47706"></a>

## IControlRigBaseEditor::HandleVMCompiledEventSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 154 · prototype

```
void IControlRigBaseEditor::HandleVMCompiledEventSuper(UObject * InCompiledObject,URigVM * InVM,FRigVMExtendedExecuteContext & InContext)
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47707"></a>

## IControlRigBaseEditor::OnViewportDropSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 155 · prototype

```
FReply IControlRigBaseEditor::OnViewportDropSuper(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47708"></a>

## IControlRigBaseEditor::FillToolbarSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 156 · prototype

```
void IControlRigBaseEditor::FillToolbarSuper(FToolBarBuilder & ToolbarBuilder,bool bEndSection=true)
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47709"></a>

## IControlRigBaseEditor::GetLastEventQueue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 157 · prototype

```
TArray<FName> IControlRigBaseEditor::GetLastEventQueue() const
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47710"></a>

## IControlRigBaseEditor::GetEventQueueComboValueSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 158 · prototype

```
int32 IControlRigBaseEditor::GetEventQueueComboValueSuper() const
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47711"></a>

## IControlRigBaseEditor::HandleSetObjectBeingDebuggedSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 159 · prototype

```
void IControlRigBaseEditor::HandleSetObjectBeingDebuggedSuper(UObject * InObject)
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47712"></a>

## IControlRigBaseEditor::SetEventQueue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 160 · prototype

```
void IControlRigBaseEditor::SetEventQueue(TArray<FName> InEventQueue,bool bCompile)
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47713"></a>

## IControlRigBaseEditor::SetEventQueueSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 161 · prototype

```
void IControlRigBaseEditor::SetEventQueueSuper(TArray<FName> InEventQueue,bool bCompile)
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47714"></a>

## IControlRigBaseEditor::SetEventQueueSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 162 · prototype

```
void IControlRigBaseEditor::SetEventQueueSuper(TArray<FName> InEventQueue)
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47715"></a>

## IControlRigBaseEditor::SaveAsset_ExecuteSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 163 · prototype

```
void IControlRigBaseEditor::SaveAsset_ExecuteSuper()
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47716"></a>

## IControlRigBaseEditor::SaveAssetAs_ExecuteSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 164 · prototype

```
void IControlRigBaseEditor::SaveAssetAs_ExecuteSuper()
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47717"></a>

## IControlRigBaseEditor::OnSpawnGraphNodeByShortcutSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 165 · prototype

```
FReply IControlRigBaseEditor::OnSpawnGraphNodeByShortcutSuper(FInputChord InChord,const FVector2f & InPosition,UEdGraph * InGraph)
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47718"></a>

## IControlRigBaseEditor::HandleVMExecutedEventSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 166 · prototype

```
void IControlRigBaseEditor::HandleVMExecutedEventSuper(URigVMHost * InHost,const FName & InEventName)
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47719"></a>

## IControlRigBaseEditor::SetEditorModeManager

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 167 · prototype

```
void IControlRigBaseEditor::SetEditorModeManager(TSharedPtr<FEditorModeTools> InManager)
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47720"></a>

## IControlRigBaseEditor::TickSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 168 · prototype

```
void IControlRigBaseEditor::TickSuper(float DeltaTime)
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47721"></a>

## IControlRigBaseEditor::UpdateRigVMHostSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 169 · prototype

```
void IControlRigBaseEditor::UpdateRigVMHostSuper()
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47722"></a>

## IControlRigBaseEditor::CacheNameListsSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 170 · prototype

```
void IControlRigBaseEditor::CacheNameListsSuper()
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47723"></a>

## IControlRigBaseEditor::OnFinishedChangingPropertiesSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 171 · prototype

```
void IControlRigBaseEditor::OnFinishedChangingPropertiesSuper(const FPropertyChangedEvent & PropertyChangedEvent)
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47724"></a>

## IControlRigBaseEditor::OnWrappedPropertyChangedChainEventSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 172 · prototype

```
void IControlRigBaseEditor::OnWrappedPropertyChangedChainEventSuper(URigVMDetailsViewWrapperObject * InWrapperObject,const FString & InPropertyPath,FPropertyChangedChainEvent & InPropertyChangedChainEvent)
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47725"></a>

## IControlRigBaseEditor::GetWrapperObjects

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 173 · prototype

```
const TArray<TStrongObjectPtr<URigVMDetailsViewWrapperObject>> & IControlRigBaseEditor::GetWrapperObjects() const
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47726"></a>

## IControlRigBaseEditor::BindCommandsSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 174 · prototype

```
void IControlRigBaseEditor::BindCommandsSuper()
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47727"></a>

## IControlRigBaseEditor::UnbindCommandsSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 175 · prototype

```
void IControlRigBaseEditor::UnbindCommandsSuper()
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47728"></a>

## IControlRigBaseEditor::GenerateBulkEditMenuSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 176 · prototype

```
FMenuBuilder IControlRigBaseEditor::GenerateBulkEditMenuSuper()
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47729"></a>

## IControlRigBaseEditor::GetFocusedGraphEd

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 177 · prototype

```
TWeakPtr<class SGraphEditor> IControlRigBaseEditor::GetFocusedGraphEd() const
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47730"></a>

## IControlRigBaseEditor::OnGraphNodeDropToPerformSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 178 · prototype

```
void IControlRigBaseEditor::OnGraphNodeDropToPerformSuper(TSharedPtr<FDragDropOperation> InDragDropOp,UEdGraph * InGraph,const FVector2f & InNodePosition,const FVector2f & InScreenPosition)
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47731"></a>

## IControlRigBaseEditor::HandleRefreshEditorFromBlueprintSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 179 · prototype

```
void IControlRigBaseEditor::HandleRefreshEditorFromBlueprintSuper(FRigVMEditorAssetInterfacePtr InBlueprint)
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47732"></a>

## IControlRigBaseEditor::OnGraphNodeDropToPerform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 180 · prototype

```
void IControlRigBaseEditor::OnGraphNodeDropToPerform(TSharedPtr<FDragDropOperation> InDragDropOp,UEdGraph * InGraph,const FVector2f & InNodePosition,const FVector2f & InScreenPosition)
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47733"></a>

## IControlRigBaseEditor::OnCloseSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 182 · prototype

```
void IControlRigBaseEditor::OnCloseSuper()
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-47734"></a>

## FControlRigBaseEditor::GetFromAssetEditorInstance

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 190 · prototype

```
FControlRigBaseEditor * FControlRigBaseEditor::GetFromAssetEditorInstance(IAssetEditorInstance * Instance)
```

[Разбор связанной реализации](symbols-0048.md#sym-47388)

<a id="sym-47735"></a>

## FControlRigBaseEditor::SharedRef

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 191 · function

```
TSharedRef<FControlRigBaseEditor> FControlRigBaseEditor::SharedRef()
```

AST · строки 191–191

```
191 Возвращает StaticCastSharedRef<FControlRigBaseEditor>(SharedControlRigEditorRef())
```

<a id="sym-47736"></a>

## FControlRigBaseEditor::GetControlRigBlueprint

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 195 · prototype

```
UControlRigBlueprint * FControlRigBaseEditor::GetControlRigBlueprint() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47393)

Комментарий исходника

```
Gets the Control Rig Blueprint being edited/viewed
```

<a id="sym-47737"></a>

## FControlRigBaseEditor::GetControlRigAssetInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 196 · prototype

```
FControlRigAssetInterfacePtr FControlRigBaseEditor::GetControlRigAssetInterface() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47394)

<a id="sym-47738"></a>

## FControlRigBaseEditor::InitRigVMEditorImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 199 · prototype

```
void FControlRigBaseEditor::InitRigVMEditorImpl(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,FRigVMEditorAssetInterfacePtr InRigVMBlueprint)
```

[Разбор связанной реализации](symbols-0048.md#sym-47397)

<a id="sym-47739"></a>

## FControlRigBaseEditor::GetEditorAppNameImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 201 · prototype

```
const FName FControlRigBaseEditor::GetEditorAppNameImpl() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47399)

<a id="sym-47740"></a>

## FControlRigBaseEditor::GetEditorModeNameImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 202 · prototype

```
const FName FControlRigBaseEditor::GetEditorModeNameImpl() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47400)

<a id="sym-47741"></a>

## FControlRigBaseEditor::GetDefaultTabIconImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 203 · prototype

```
const FSlateBrush * FControlRigBaseEditor::GetDefaultTabIconImpl() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47401)

<a id="sym-47742"></a>

## FControlRigBaseEditor::FControlRigBaseEditor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 206 · prototype

```
FControlRigBaseEditor::FControlRigBaseEditor()
```

[Разбор связанной реализации](symbols-0048.md#sym-47387)

<a id="sym-47743"></a>

## FControlRigBaseEditor::~FControlRigBaseEditor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 207 · prototype

```
FControlRigBaseEditor::~FControlRigBaseEditor()
```

Явное объявление · строки 207–207

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-47744"></a>

## FControlRigBaseEditor::GetOuterForHostImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 209 · prototype

```
UObject * FControlRigBaseEditor::GetOuterForHostImpl() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47389)

<a id="sym-47745"></a>

## FControlRigBaseEditor::GetDetailWrapperClassImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 211 · prototype

```
UClass * FControlRigBaseEditor::GetDetailWrapperClassImpl() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47390)

<a id="sym-47746"></a>

## FControlRigBaseEditor::CompileBaseImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 212 · prototype

```
void FControlRigBaseEditor::CompileBaseImpl()
```

[Разбор связанной реализации](symbols-0048.md#sym-47466)

<a id="sym-47747"></a>

## FControlRigBaseEditor::HandleModifiedEventImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 213 · prototype

```
void FControlRigBaseEditor::HandleModifiedEventImpl(ERigVMGraphNotifType InNotifType,URigVMGraph * InGraph,UObject * InSubject)
```

[Разбор связанной реализации](symbols-0048.md#sym-47470)

<a id="sym-47748"></a>

## FControlRigBaseEditor::OnCreateGraphEditorCommandsImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 214 · prototype

```
void FControlRigBaseEditor::OnCreateGraphEditorCommandsImpl(TSharedPtr<FUICommandList> GraphEditorCommandsList)
```

[Разбор связанной реализации](symbols-0048.md#sym-47471)

<a id="sym-47749"></a>

## FControlRigBaseEditor::HandleVMCompiledEventImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 215 · prototype

```
void FControlRigBaseEditor::HandleVMCompiledEventImpl(UObject * InCompiledObject,URigVM * InVM,FRigVMExtendedExecuteContext & InContext)
```

[Разбор связанной реализации](symbols-0048.md#sym-47472)

<a id="sym-47750"></a>

## FControlRigBaseEditor::ShouldOpenGraphByDefaultImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 216 · function

```
bool FControlRigBaseEditor::ShouldOpenGraphByDefaultImpl() const
```

AST · строки 216–216

```
216 Возвращает !IsModularRig()
```

<a id="sym-47751"></a>

## FControlRigBaseEditor::OnViewportDropImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 217 · prototype

```
FReply FControlRigBaseEditor::OnViewportDropImpl(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0048.md#sym-47391)

<a id="sym-47752"></a>

## FControlRigBaseEditor::CreateEmptyGraphContentImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 220 · prototype

```
void FControlRigBaseEditor::CreateEmptyGraphContentImpl(URigVMController * InController)
```

[Разбор связанной реализации](symbols-0048.md#sym-47392)

Комментарий исходника

```
allows the editor to fill an empty graph
```

<a id="sym-47753"></a>

## FControlRigBaseEditor::GetRigHierarchyTabCount

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 222 · function

```
int32 FControlRigBaseEditor::GetRigHierarchyTabCount() const
```

AST · строки 222–222

```
222 Возвращает RigHierarchyTabCount
```

<a id="sym-47754"></a>

## FControlRigBaseEditor::IncreaseRigHierarchyTabCount

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 223 · function

```
void FControlRigBaseEditor::IncreaseRigHierarchyTabCount()
```

AST · строки 223–223

```
223 Операция — RigHierarchyTabCount++
```

<a id="sym-47755"></a>

## FControlRigBaseEditor::DecreaseRigHierarchyTabCount

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 224 · function

```
void FControlRigBaseEditor::DecreaseRigHierarchyTabCount()
```

AST · строки 224–224

```
224 Операция — RigHierarchyTabCount--
```

<a id="sym-47756"></a>

## FControlRigBaseEditor::GetModularRigHierarchyTabCount

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 225 · function

```
int32 FControlRigBaseEditor::GetModularRigHierarchyTabCount() const
```

AST · строки 225–225

```
225 Возвращает ModularRigHierarchyTabCount
```

<a id="sym-47757"></a>

## FControlRigBaseEditor::IncreaseModularRigHierarchyTabCount

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 226 · function

```
void FControlRigBaseEditor::IncreaseModularRigHierarchyTabCount()
```

AST · строки 226–226

```
226 Операция — ModularRigHierarchyTabCount++
```

<a id="sym-47758"></a>

## FControlRigBaseEditor::DecreaseModularRigHierarchyTabCount

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 227 · function

```
void FControlRigBaseEditor::DecreaseModularRigHierarchyTabCount()
```

AST · строки 227–227

```
227 Операция — ModularRigHierarchyTabCount--
```

<a id="sym-47759"></a>

## FControlRigBaseEditor::IsModularRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 229 · prototype

```
bool FControlRigBaseEditor::IsModularRig() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47475)

<a id="sym-47760"></a>

## FControlRigBaseEditor::IsRigModule

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 230 · prototype

```
bool FControlRigBaseEditor::IsRigModule() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47476)

<a id="sym-47761"></a>

## FControlRigBaseEditor::GetToolkitFNameImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 235 · prototype

```
FName FControlRigBaseEditor::GetToolkitFNameImpl() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47477)

Комментарий исходника

```
IToolkit Interface
```

<a id="sym-47762"></a>

## FControlRigBaseEditor::GetBaseToolkitNameImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 236 · prototype

```
FText FControlRigBaseEditor::GetBaseToolkitNameImpl() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47478)

<a id="sym-47763"></a>

## FControlRigBaseEditor::GetWorldCentricTabPrefixImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 237 · prototype

```
FString FControlRigBaseEditor::GetWorldCentricTabPrefixImpl() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47479)

<a id="sym-47764"></a>

## FControlRigBaseEditor::GetDocumentationLinkImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 238 · function

```
FString FControlRigBaseEditor::GetDocumentationLinkImpl() const
```

AST · строки 238–241

```
240 Возвращает FString(TEXT("Engine/Animation/ControlRig"))
```

<a id="sym-47765"></a>

## FControlRigBaseEditor::OnSpawnGraphNodeByShortcutImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 244 · prototype

```
FReply FControlRigBaseEditor::OnSpawnGraphNodeByShortcutImpl(FInputChord InChord,const FVector2f & InPosition,UEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-0048.md#sym-47480)

Комментарий исходника

```
BlueprintEditor interface
```

<a id="sym-47766"></a>

## FControlRigBaseEditor::PostTransactionImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 246 · prototype

```
void FControlRigBaseEditor::PostTransactionImpl(bool bSuccess,const FTransaction * Transaction,bool bIsRedo)
```

[Разбор связанной реализации](symbols-0048.md#sym-47481)

<a id="sym-47767"></a>

## FControlRigBaseEditor::EnsureValidRigElementsInDetailPanel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 248 · prototype

```
void FControlRigBaseEditor::EnsureValidRigElementsInDetailPanel()
```

[Разбор связанной реализации](symbols-0048.md#sym-47482)

<a id="sym-47768"></a>

## FControlRigBaseEditor::TickImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 251 · prototype

```
void FControlRigBaseEditor::TickImpl(float DeltaTime)
```

[Разбор связанной реализации](symbols-0048.md#sym-47486)

Комментарий исходника

```
FTickableEditorObject Interface
```

<a id="sym-47769"></a>

## FControlRigBaseEditor::GetControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 254 · prototype

```
UControlRig * FControlRigBaseEditor::GetControlRig() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47395)

Комментарий исходника

```
returns the hierarchy being debugged
```

<a id="sym-47770"></a>

## FControlRigBaseEditor::GetHierarchyBeingDebugged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 257 · prototype

```
URigHierarchy * FControlRigBaseEditor::GetHierarchyBeingDebugged() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47396)

Комментарий исходника

```
returns the hierarchy being debugged
```

<a id="sym-47771"></a>

## FControlRigBaseEditor::SetDetailViewForRigElements

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 259 · prototype

```
void FControlRigBaseEditor::SetDetailViewForRigElements()
```

[Разбор связанной реализации](symbols-0048.md#sym-47441)

<a id="sym-47772"></a>

## FControlRigBaseEditor::SetDetailViewForRigElements

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 260 · prototype

```
void FControlRigBaseEditor::SetDetailViewForRigElements(const TArray<FRigHierarchyKey> & InKeys)
```

[Разбор связанной реализации](symbols-0048.md#sym-47442)

<a id="sym-47773"></a>

## FControlRigBaseEditor::DetailViewShowsAnyRigElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 261 · prototype

```
bool FControlRigBaseEditor::DetailViewShowsAnyRigElement() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47446)

<a id="sym-47774"></a>

## FControlRigBaseEditor::DetailViewShowsRigElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 262 · prototype

```
bool FControlRigBaseEditor::DetailViewShowsRigElement(FRigHierarchyKey InKey) const
```

[Разбор связанной реализации](symbols-0048.md#sym-47447)

<a id="sym-47775"></a>

## FControlRigBaseEditor::GetSelectedRigElementsFromDetailView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 263 · prototype

```
TArray<FRigHierarchyKey> FControlRigBaseEditor::GetSelectedRigElementsFromDetailView() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47448)

<a id="sym-47776"></a>

## FControlRigBaseEditor::GetSelectedObjectsFromDetailView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 264 · prototype

```
TArray<TWeakObjectPtr<UObject>> FControlRigBaseEditor::GetSelectedObjectsFromDetailView() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47449)

<a id="sym-47777"></a>

## FControlRigBaseEditor::SetDetailViewForRigModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 266 · prototype

```
void FControlRigBaseEditor::SetDetailViewForRigModules()
```

[Разбор связанной реализации](symbols-0048.md#sym-47450)

<a id="sym-47778"></a>

## FControlRigBaseEditor::SetDetailViewForRigModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 267 · prototype

```
void FControlRigBaseEditor::SetDetailViewForRigModules(const TArray<FName> InModuleNames)
```

[Разбор связанной реализации](symbols-0048.md#sym-47451)

<a id="sym-47779"></a>

## FControlRigBaseEditor::DetailViewShowsAnyRigModule

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 268 · prototype

```
bool FControlRigBaseEditor::DetailViewShowsAnyRigModule() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47464)

<a id="sym-47780"></a>

## FControlRigBaseEditor::DetailViewShowsRigModule

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 269 · prototype

```
bool FControlRigBaseEditor::DetailViewShowsRigModule(FName InModuleName) const
```

[Разбор связанной реализации](symbols-0048.md#sym-47465)

<a id="sym-47781"></a>

## FControlRigBaseEditor::GetSelectedModules

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 272 · function

```
TArray<FName> FControlRigBaseEditor::GetSelectedModules() const
```

AST · строки 272–272

```
272 Возвращает ModulesSelected
```

<a id="sym-47782"></a>

## FControlRigBaseEditor::SetDetailObjectsImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 274 · prototype

```
void FControlRigBaseEditor::SetDetailObjectsImpl(const TArray<UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-0048.md#sym-47443)

<a id="sym-47783"></a>

## FControlRigBaseEditor::RefreshDetailViewImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 275 · prototype

```
void FControlRigBaseEditor::RefreshDetailViewImpl()
```

[Разбор связанной реализации](symbols-0048.md#sym-47445)

<a id="sym-47784"></a>

## FControlRigBaseEditor::CreatePersonaToolKitIfRequired

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 277 · prototype

```
void FControlRigBaseEditor::CreatePersonaToolKitIfRequired()
```

[Разбор связанной реализации](symbols-0048.md#sym-47398)

<a id="sym-47785"></a>

## FControlRigBaseEditor::GetPersonaToolkit

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 281 · function

```
TSharedRef<IPersonaToolkit> FControlRigBaseEditor::GetPersonaToolkit() const
```

Возвращает результат PersonaToolkit.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–281

```
281 Возвращает PersonaToolkit.ToSharedRef()
```

<a id="sym-47786"></a>

## FControlRigBaseEditor::GetEditMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 285 · prototype

```
FControlRigEditorEditMode * FControlRigBaseEditor::GetEditMode() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47595)

Комментарий исходника

```
Get the edit mode
```

<a id="sym-47787"></a>

## FControlRigBaseEditor::OnCurveContainerChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 287 · prototype

```
void FControlRigBaseEditor::OnCurveContainerChanged()
```

[Разбор связанной реализации](symbols-0048.md#sym-47596)

<a id="sym-47788"></a>

## FControlRigBaseEditor::OnHierarchyModified

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 289 · prototype

```
void FControlRigBaseEditor::OnHierarchyModified(ERigHierarchyNotification InNotif,URigHierarchy * InHierarchy,const FRigNotificationSubject & InSubject)
```

[Разбор связанной реализации](symbols-0048.md#sym-47575)

<a id="sym-47789"></a>

## FControlRigBaseEditor::OnHierarchyModified_AnyThread

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 290 · prototype

```
void FControlRigBaseEditor::OnHierarchyModified_AnyThread(ERigHierarchyNotification InNotif,URigHierarchy * InHierarchy,const FRigNotificationSubject & InSubject)
```

[Разбор связанной реализации](symbols-0048.md#sym-47576)

<a id="sym-47790"></a>

## FControlRigBaseEditor::HandleRigTypeChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 292 · prototype

```
void FControlRigBaseEditor::HandleRigTypeChanged(FControlRigAssetInterfacePtr InBlueprint)
```

[Разбор связанной реализации](symbols-0048.md#sym-47579)

<a id="sym-47791"></a>

## FControlRigBaseEditor::HandleModularRigModified

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 294 · prototype

```
void FControlRigBaseEditor::HandleModularRigModified(EModularRigNotification InNotification,const FRigModuleReference * InModule)
```

[Разбор связанной реализации](symbols-0048.md#sym-47580)

<a id="sym-47792"></a>

## FControlRigBaseEditor::HandlePostCompileModularRigs

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 295 · prototype

```
void FControlRigBaseEditor::HandlePostCompileModularRigs(FRigVMEditorAssetInterfacePtr InBlueprint)
```

[Разбор связанной реализации](symbols-0048.md#sym-47581)

<a id="sym-47793"></a>

## FControlRigBaseEditor::SwapModuleWithinAsset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 296 · prototype

```
void FControlRigBaseEditor::SwapModuleWithinAsset()
```

[Разбор связанной реализации](symbols-0048.md#sym-47582)

<a id="sym-47794"></a>

## FControlRigBaseEditor::SwapModuleAcrossProject

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 297 · prototype

```
void FControlRigBaseEditor::SwapModuleAcrossProject()
```

[Разбор связанной реализации](symbols-0048.md#sym-47587)

<a id="sym-47795"></a>

## FControlRigBaseEditor::CreateRigHierarchyToGraphDragAndDropMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 300 · prototype

```
void FControlRigBaseEditor::CreateRigHierarchyToGraphDragAndDropMenu() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47597)

<a id="sym-47796"></a>

## FControlRigBaseEditor::OnGraphNodeDropToPerformImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 301 · prototype

```
void FControlRigBaseEditor::OnGraphNodeDropToPerformImpl(TSharedPtr<FDragDropOperation> InDragDropOp,UEdGraph * InGraph,const FVector2f & InNodePosition,const FVector2f & InScreenPosition)
```

[Разбор связанной реализации](symbols-0048.md#sym-47600)

<a id="sym-47797"></a>

## FControlRigBaseEditor::GetKeyDownDelegate

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 303 · function

```
FPersonaViewportKeyDownDelegate & FControlRigBaseEditor::GetKeyDownDelegate()
```

Границы Ctags · строки 303–303

```
303 Возвращает OnKeyDownDelegate
```

<a id="sym-47798"></a>

## FControlRigBaseEditor::OnGetViewportContextMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 305 · function

```
FOnGetContextMenu & FControlRigBaseEditor::OnGetViewportContextMenu()
```

Границы Ctags · строки 305–305

```
305 Возвращает OnGetViewportContextMenuDelegate
```

<a id="sym-47799"></a>

## FControlRigBaseEditor::OnViewportContextMenuCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 306 · function

```
FNewMenuCommandsDelegate & FControlRigBaseEditor::OnViewportContextMenuCommands()
```

Границы Ctags · строки 306–306

```
306 Возвращает OnViewportContextMenuCommandsDelegate
```

<a id="sym-47800"></a>

## FControlRigBaseEditor::HandleRequestDirectManipulationPosition

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 309 · function

```
void FControlRigBaseEditor::HandleRequestDirectManipulationPosition() const
```

AST · строки 309–309

```
309 Операция — (void)HandleRequestDirectManipulation(ERigControlType::Position)
```

<a id="sym-47801"></a>

## FControlRigBaseEditor::HandleRequestDirectManipulationRotation

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 310 · function

```
void FControlRigBaseEditor::HandleRequestDirectManipulationRotation() const
```

AST · строки 310–310

```
310 Операция — (void)HandleRequestDirectManipulation(ERigControlType::Rotator)
```

<a id="sym-47802"></a>

## FControlRigBaseEditor::HandleRequestDirectManipulationScale

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 311 · function

```
void FControlRigBaseEditor::HandleRequestDirectManipulationScale() const
```

AST · строки 311–311

```
311 Операция — (void)HandleRequestDirectManipulation(ERigControlType::Scale)
```

<a id="sym-47803"></a>

## FControlRigBaseEditor::HandleRequestDirectManipulation

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 312 · prototype

```
bool FControlRigBaseEditor::HandleRequestDirectManipulation(ERigControlType InControlType) const
```

[Разбор связанной реализации](symbols-0048.md#sym-47555)

<a id="sym-47804"></a>

## FControlRigBaseEditor::SetDirectionManipulationSubject

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 313 · prototype

```
bool FControlRigBaseEditor::SetDirectionManipulationSubject(const URigVMUnitNode * InNode)
```

[Разбор связанной реализации](symbols-0048.md#sym-47556)

<a id="sym-47805"></a>

## FControlRigBaseEditor::IsDirectManipulationEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 314 · prototype

```
bool FControlRigBaseEditor::IsDirectManipulationEnabled() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47557)

<a id="sym-47806"></a>

## FControlRigBaseEditor::GetDirectManipulationVisibility

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 315 · prototype

```
EVisibility FControlRigBaseEditor::GetDirectManipulationVisibility() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47558)

<a id="sym-47807"></a>

## FControlRigBaseEditor::GetDirectionManipulationText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 316 · prototype

```
FText FControlRigBaseEditor::GetDirectionManipulationText() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47559)

<a id="sym-47808"></a>

## FControlRigBaseEditor::OnDirectManipulationChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 317 · prototype

```
void FControlRigBaseEditor::OnDirectManipulationChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0048.md#sym-47560)

<a id="sym-47809"></a>

## FControlRigBaseEditor::GetDirectManipulationTargets

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 318 · prototype

```
const TArray<FRigDirectManipulationTarget> FControlRigBaseEditor::GetDirectManipulationTargets() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47562)

<a id="sym-47810"></a>

## FControlRigBaseEditor::GetDirectManipulationTargetTextList

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 319 · prototype

```
const TArray<TSharedPtr<FString>> & FControlRigBaseEditor::GetDirectManipulationTargetTextList() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47563)

<a id="sym-47811"></a>

## FControlRigBaseEditor::ClearDirectManipulationSubject

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 320 · function

```
bool FControlRigBaseEditor::ClearDirectManipulationSubject()
```

Возвращает результат SetDirectionManipulationSubject с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–320

```
320 Возвращает SetDirectionManipulationSubject(nullptr)
```

<a id="sym-47812"></a>

## FControlRigBaseEditor::RefreshDirectManipulationTextList

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 321 · prototype

```
void FControlRigBaseEditor::RefreshDirectManipulationTextList()
```

[Разбор связанной реализации](symbols-0048.md#sym-47564)

<a id="sym-47813"></a>

## FControlRigBaseEditor::GetPreviewingNodeVisibility

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 322 · prototype

```
EVisibility FControlRigBaseEditor::GetPreviewingNodeVisibility() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47565)

<a id="sym-47814"></a>

## FControlRigBaseEditor::OnPreviewingNodeJumpTo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 323 · prototype

```
void FControlRigBaseEditor::OnPreviewingNodeJumpTo()
```

[Разбор связанной реализации](symbols-0048.md#sym-47566)

<a id="sym-47815"></a>

## FControlRigBaseEditor::OnPreviewingNodeCancel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 324 · prototype

```
void FControlRigBaseEditor::OnPreviewingNodeCancel()
```

[Разбор связанной реализации](symbols-0048.md#sym-47567)

<a id="sym-47816"></a>

## FControlRigBaseEditor::GetConnectorWarningVisibility

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 327 · prototype

```
EVisibility FControlRigBaseEditor::GetConnectorWarningVisibility() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47568)

Комментарий исходника

```
Rig connector functionality
```

<a id="sym-47817"></a>

## FControlRigBaseEditor::GetConnectorWarningText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 328 · prototype

```
FText FControlRigBaseEditor::GetConnectorWarningText() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47569)

<a id="sym-47818"></a>

## FControlRigBaseEditor::OnNavigateToConnectorWarning

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 329 · prototype

```
FReply FControlRigBaseEditor::OnNavigateToConnectorWarning() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47570)

<a id="sym-47819"></a>

## FControlRigBaseEditor::OnRequestNavigateToConnectorWarning

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 330 · function

```
FSimpleMulticastDelegate & FControlRigBaseEditor::OnRequestNavigateToConnectorWarning()
```

Границы Ctags · строки 330–330

```
330 Возвращает RequestNavigateToConnectorWarningDelegate
```

<a id="sym-47820"></a>

## FControlRigBaseEditor::ComputePersonaProjectedScreenPos

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 332 · prototype

```
FVector2D FControlRigBaseEditor::ComputePersonaProjectedScreenPos(const FVector & InWorldPos,bool bClampToScreenRectangle=false)
```

[Разбор связанной реализации](symbols-0048.md#sym-47542)

<a id="sym-47821"></a>

## FControlRigBaseEditor::FindReferencesOfItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 334 · prototype

```
void FControlRigBaseEditor::FindReferencesOfItem(const FRigHierarchyKey & InKey)
```

[Разбор связанной реализации](symbols-0048.md#sym-47543)

<a id="sym-47822"></a>

## FControlRigBaseEditor::BindCommandsImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 338 · prototype

```
void FControlRigBaseEditor::BindCommandsImpl()
```

[Разбор связанной реализации](symbols-0048.md#sym-47571)

<a id="sym-47823"></a>

## FControlRigBaseEditor::UnbindCommandsImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 339 · prototype

```
void FControlRigBaseEditor::UnbindCommandsImpl()
```

[Разбор связанной реализации](symbols-0048.md#sym-47572)

<a id="sym-47824"></a>

## FControlRigBaseEditor::GenerateBulkEditMenuImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 340 · prototype

```
FMenuBuilder FControlRigBaseEditor::GenerateBulkEditMenuImpl()
```

[Разбор связанной реализации](symbols-0048.md#sym-47573)

<a id="sym-47825"></a>

## FControlRigBaseEditor::OnHierarchyChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 342 · prototype

```
void FControlRigBaseEditor::OnHierarchyChanged()
```

[Разбор связанной реализации](symbols-0048.md#sym-47574)

<a id="sym-47826"></a>

## FControlRigBaseEditor::SynchronizeViewportBoneSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 344 · prototype

```
void FControlRigBaseEditor::SynchronizeViewportBoneSelection()
```

[Разбор связанной реализации](symbols-0048.md#sym-47591)

<a id="sym-47827"></a>

## FControlRigBaseEditor::SaveAsset_ExecuteImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 346 · prototype

```
void FControlRigBaseEditor::SaveAsset_ExecuteImpl()
```

[Разбор связанной реализации](symbols-0048.md#sym-47473)

<a id="sym-47828"></a>

## FControlRigBaseEditor::SaveAssetAs_ExecuteImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 347 · prototype

```
void FControlRigBaseEditor::SaveAssetAs_ExecuteImpl()
```

[Разбор связанной реализации](symbols-0048.md#sym-47474)

<a id="sym-47829"></a>

## FControlRigBaseEditor::UpdateBoneModification

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 350 · prototype

```
void FControlRigBaseEditor::UpdateBoneModification(FName BoneName,const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0048.md#sym-47592)

Комментарий исходника

```
update the cached modification value
```

<a id="sym-47830"></a>

## FControlRigBaseEditor::RemoveBoneModification

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 353 · prototype

```
void FControlRigBaseEditor::RemoveBoneModification(FName BoneName)
```

[Разбор связанной реализации](symbols-0048.md#sym-47593)

Комментарий исходника

```
remove a single bone modification across all instance
```

<a id="sym-47831"></a>

## FControlRigBaseEditor::ResetAllBoneModification

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 356 · prototype

```
void FControlRigBaseEditor::ResetAllBoneModification()
```

[Разбор связанной реализации](symbols-0048.md#sym-47594)

Комментарий исходника

```
reset all bone modification across all instance
```

<a id="sym-47832"></a>

## FControlRigBaseEditor::HandleVMExecutedEventImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 358 · prototype

```
void FControlRigBaseEditor::HandleVMExecutedEventImpl(URigVMHost * InHost,const FName & InEventName)
```

[Разбор связанной реализации](symbols-0048.md#sym-47484)

<a id="sym-47833"></a>

## FControlRigBaseEditor::CreateEditorModeManagerImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 361 · prototype

```
void FControlRigBaseEditor::CreateEditorModeManagerImpl()
```

[Разбор связанной реализации](symbols-0048.md#sym-47485)

Комментарий исходника

```
FBaseToolKit overrides
```

<a id="sym-47834"></a>

## FControlRigBaseEditor::FillToolbarImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 364 · prototype

```
void FControlRigBaseEditor::FillToolbarImpl(FToolBarBuilder & ToolbarBuilder,bool bEndSection=true)
```

[Разбор связанной реализации](symbols-0048.md#sym-47422)

Комментарий исходника

```
Fill the toolbar with content
```

<a id="sym-47835"></a>

## FControlRigBaseEditor::GetDefaultEventQueueImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 366 · prototype

```
TArray<FName> FControlRigBaseEditor::GetDefaultEventQueueImpl() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47435)

<a id="sym-47836"></a>

## FControlRigBaseEditor::SetEventQueueImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 367 · prototype

```
void FControlRigBaseEditor::SetEventQueueImpl(TArray<FName> InEventQueue,bool bCompile)
```

[Разбор связанной реализации](symbols-0048.md#sym-47436)

<a id="sym-47837"></a>

## FControlRigBaseEditor::GetEventQueueComboValueImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 368 · prototype

```
int32 FControlRigBaseEditor::GetEventQueueComboValueImpl() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47437)

<a id="sym-47838"></a>

## FControlRigBaseEditor::GetEventQueueLabelImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 369 · prototype

```
FText FControlRigBaseEditor::GetEventQueueLabelImpl() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47438)

<a id="sym-47839"></a>

## FControlRigBaseEditor::GetEventQueueIconImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 370 · prototype

```
FSlateIcon FControlRigBaseEditor::GetEventQueueIconImpl(const TArray<FName> & InEventQueue) const
```

[Разбор связанной реализации](symbols-0048.md#sym-47439)

<a id="sym-47840"></a>

## FControlRigBaseEditor::HandleSetObjectBeingDebuggedImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 371 · prototype

```
void FControlRigBaseEditor::HandleSetObjectBeingDebuggedImpl(UObject * InObject)
```

[Разбор связанной реализации](symbols-0048.md#sym-47440)

<a id="sym-47841"></a>

## FControlRigBaseEditor::HandlePreviewSceneCreated

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 375 · prototype

```
void FControlRigBaseEditor::HandlePreviewSceneCreated(const TSharedRef<IPersonaPreviewScene> & InPersonaPreviewScene)
```

[Разбор связанной реализации](symbols-0048.md#sym-47538)

Комментарий исходника

```
Handle preview scene setup
```

<a id="sym-47842"></a>

## FControlRigBaseEditor::HandleViewportCreated

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 377 · prototype

```
void FControlRigBaseEditor::HandleViewportCreated(const TSharedRef<class IPersonaViewport> & InViewport)
```

[Разбор связанной реализации](symbols-0048.md#sym-47488)

<a id="sym-47843"></a>

## FControlRigBaseEditor::SetNextSolveMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 381 · prototype

```
void FControlRigBaseEditor::SetNextSolveMode()
```

[Разбор связанной реализации](symbols-0048.md#sym-47509)

Комментарий исходника

```
Sets the next solve mode, for example Backwards Solve if the last entry in the Queue is ForwardsSolve
```

<a id="sym-47844"></a>

## FControlRigBaseEditor::SetNextEventQueue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 384 · prototype

```
void FControlRigBaseEditor::SetNextEventQueue()
```

[Разбор связанной реализации](symbols-0048.md#sym-47510)

Комментарий исходника

```
Sets the next Event Queue, for example Backwards Solve if the last entry in the Queue is ForwardsSolve
```

<a id="sym-47845"></a>

## FControlRigBaseEditor::SetPriorEventQueue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 387 · prototype

```
void FControlRigBaseEditor::SetPriorEventQueue()
```

[Разбор связанной реализации](symbols-0048.md#sym-47511)

Комментарий исходника

```
Sets the Event Queue that was set prior to the current one
```

<a id="sym-47846"></a>

## FControlRigBaseEditor::ToggleForwardsSolveAndConstruction

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 390 · prototype

```
void FControlRigBaseEditor::ToggleForwardsSolveAndConstruction()
```

[Разбор связанной реализации](symbols-0048.md#sym-47512)

Комментарий исходника

```
Toggles between forwards solve and construction
```

<a id="sym-47847"></a>

## FControlRigBaseEditor::HandleToggleControlVisibility

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 392 · prototype

```
void FControlRigBaseEditor::HandleToggleControlVisibility()
```

[Разбор связанной реализации](symbols-0048.md#sym-47513)

<a id="sym-47848"></a>

## FControlRigBaseEditor::AreControlsVisible

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 393 · prototype

```
bool FControlRigBaseEditor::AreControlsVisible() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47514)

<a id="sym-47849"></a>

## FControlRigBaseEditor::HandleToggleControlsAsOverlay

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 394 · prototype

```
void FControlRigBaseEditor::HandleToggleControlsAsOverlay()
```

[Разбор связанной реализации](symbols-0048.md#sym-47515)

<a id="sym-47850"></a>

## FControlRigBaseEditor::AreControlsAsOverlay

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 395 · prototype

```
bool FControlRigBaseEditor::AreControlsAsOverlay() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47516)

<a id="sym-47851"></a>

## FControlRigBaseEditor::IsToolbarDrawNullsEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 396 · prototype

```
bool FControlRigBaseEditor::IsToolbarDrawNullsEnabled() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47529)

<a id="sym-47852"></a>

## FControlRigBaseEditor::GetToolbarDrawNulls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 397 · prototype

```
bool FControlRigBaseEditor::GetToolbarDrawNulls() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47530)

<a id="sym-47853"></a>

## FControlRigBaseEditor::HandleToggleToolbarDrawNulls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 398 · prototype

```
void FControlRigBaseEditor::HandleToggleToolbarDrawNulls()
```

[Разбор связанной реализации](symbols-0048.md#sym-47531)

<a id="sym-47854"></a>

## FControlRigBaseEditor::IsToolbarDrawSocketsEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 399 · prototype

```
bool FControlRigBaseEditor::IsToolbarDrawSocketsEnabled() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47532)

<a id="sym-47855"></a>

## FControlRigBaseEditor::GetToolbarDrawSockets

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 400 · prototype

```
bool FControlRigBaseEditor::GetToolbarDrawSockets() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47533)

<a id="sym-47856"></a>

## FControlRigBaseEditor::HandleToggleToolbarDrawSockets

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 401 · prototype

```
void FControlRigBaseEditor::HandleToggleToolbarDrawSockets()
```

[Разбор связанной реализации](symbols-0048.md#sym-47534)

<a id="sym-47857"></a>

## FControlRigBaseEditor::GetToolbarDrawAxesOnSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 402 · prototype

```
bool FControlRigBaseEditor::GetToolbarDrawAxesOnSelection() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47527)

<a id="sym-47858"></a>

## FControlRigBaseEditor::HandleToggleToolbarDrawAxesOnSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 403 · prototype

```
void FControlRigBaseEditor::HandleToggleToolbarDrawAxesOnSelection()
```

[Разбор связанной реализации](symbols-0048.md#sym-47528)

<a id="sym-47859"></a>

## FControlRigBaseEditor::HandleToggleSchematicViewport

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 404 · prototype

```
void FControlRigBaseEditor::HandleToggleSchematicViewport()
```

[Разбор связанной реализации](symbols-0048.md#sym-47517)

<a id="sym-47860"></a>

## FControlRigBaseEditor::IsSchematicViewportActive

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 405 · prototype

```
bool FControlRigBaseEditor::IsSchematicViewportActive() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47518)

<a id="sym-47861"></a>

## FControlRigBaseEditor::HandleToggleSchematicViewportShowEmptySocketsOnly

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 406 · prototype

```
void FControlRigBaseEditor::HandleToggleSchematicViewportShowEmptySocketsOnly()
```

[Разбор связанной реализации](symbols-0048.md#sym-47519)

<a id="sym-47862"></a>

## FControlRigBaseEditor::IsSchematicViewportShowEmptySocketsOnlyActive

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 407 · prototype

```
bool FControlRigBaseEditor::IsSchematicViewportShowEmptySocketsOnlyActive() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47520)

<a id="sym-47863"></a>

## FControlRigBaseEditor::HandleToggleCompileResetsEventQueue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 408 · prototype

```
void FControlRigBaseEditor::HandleToggleCompileResetsEventQueue()
```

[Разбор связанной реализации](symbols-0048.md#sym-47521)

<a id="sym-47864"></a>

## FControlRigBaseEditor::IsToggleCompileResetsEventQueueActive

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 409 · prototype

```
bool FControlRigBaseEditor::IsToggleCompileResetsEventQueueActive() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47522)

<a id="sym-47865"></a>

## FControlRigBaseEditor::GetSchematicOverlayVisibility

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 410 · prototype

```
EVisibility FControlRigBaseEditor::GetSchematicOverlayVisibility() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47523)

<a id="sym-47866"></a>

## FControlRigBaseEditor::IsRunningForwardSolve

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 412 · prototype

```
bool FControlRigBaseEditor::IsRunningForwardSolve() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47525)

<a id="sym-47867"></a>

## FControlRigBaseEditor::OnRunGraphOnceToggledImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 413 · prototype

```
void FControlRigBaseEditor::OnRunGraphOnceToggledImpl(bool bRunGraphOnceEnabled)
```

[Разбор связанной реализации](symbols-0048.md#sym-47526)

<a id="sym-47868"></a>

## FControlRigBaseEditor::HandlePreviewMeshChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 416 · prototype

```
void FControlRigBaseEditor::HandlePreviewMeshChanged(USkeletalMesh * InOldSkeletalMesh,USkeletalMesh * InNewSkeletalMesh)
```

[Разбор связанной реализации](symbols-0048.md#sym-47544)

Комментарий исходника

```
Handle switching skeletal meshes
```

<a id="sym-47869"></a>

## FControlRigBaseEditor::UpdateRigVMHostImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 419 · prototype

```
void FControlRigBaseEditor::UpdateRigVMHostImpl()
```

[Разбор связанной реализации](symbols-0048.md#sym-47539)

Комментарий исходника

```
Push a newly compiled/opened control rig to the edit mode
```

<a id="sym-47870"></a>

## FControlRigBaseEditor::UpdateRigVMHost_PreClearOldHostImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 420 · prototype

```
void FControlRigBaseEditor::UpdateRigVMHost_PreClearOldHostImpl(URigVMHost * InPreviousHost)
```

[Разбор связанной реализации](symbols-0048.md#sym-47540)

<a id="sym-47871"></a>

## FControlRigBaseEditor::CacheNameListsImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 423 · prototype

```
void FControlRigBaseEditor::CacheNameListsImpl()
```

[Разбор связанной реализации](symbols-0048.md#sym-47541)

Комментарий исходника

```
Update the name lists for use in name combo boxes
```

<a id="sym-47872"></a>

## FControlRigBaseEditor::RebindToSkeletalMeshComponent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 426 · prototype

```
void FControlRigBaseEditor::RebindToSkeletalMeshComponent()
```

[Разбор связанной реализации](symbols-0048.md#sym-47546)

Комментарий исходника

```
Rebind our anim instance to the preview's skeletal mesh component
```

<a id="sym-47873"></a>

## FControlRigBaseEditor::GenerateEventQueueMenuContentImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 428 · prototype

```
void FControlRigBaseEditor::GenerateEventQueueMenuContentImpl(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0048.md#sym-47547)

<a id="sym-47874"></a>

## FControlRigBaseEditor::FilterDraggedKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 441 · prototype

```
void FControlRigBaseEditor::FilterDraggedKeys(TArray<FRigElementKey> & Keys,bool bRemoveNameSpace)
```

[Разбор связанной реализации](symbols-0048.md#sym-47548)

<a id="sym-47875"></a>

## FControlRigBaseEditor::HandleMakeElementGetterSetter

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 442 · prototype

```
void FControlRigBaseEditor::HandleMakeElementGetterSetter(ERigElementGetterSetterType Type,bool bIsGetter,TArray<FRigElementKey> Keys,UEdGraph * Graph,FVector2D NodePosition)
```

[Разбор связанной реализации](symbols-0048.md#sym-47601)

<a id="sym-47876"></a>

## FControlRigBaseEditor::HandleMakeMetadataGetterSetter

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 443 · prototype

```
void FControlRigBaseEditor::HandleMakeMetadataGetterSetter(const bool bIsGetter,const TArray<FRigElementKey> Keys,UEdGraph * Graph,FVector2D NodePosition)
```

[Разбор связанной реализации](symbols-0048.md#sym-47602)

<a id="sym-47877"></a>

## FControlRigBaseEditor::HandleMakeComponentGetterSetter

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 444 · prototype

```
void FControlRigBaseEditor::HandleMakeComponentGetterSetter(bool bIsGetter,TArray<FRigComponentKey> Keys,UEdGraph * Graph,FVector2D NodePosition)
```

[Разбор связанной реализации](symbols-0048.md#sym-47603)

<a id="sym-47878"></a>

## FControlRigBaseEditor::HandleOnControlModified

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 446 · prototype

```
void FControlRigBaseEditor::HandleOnControlModified(UControlRig * Subject,FRigControlElement * ControlElement,const FRigControlModifiedContext & Context)
```

[Разбор связанной реализации](symbols-0048.md#sym-47604)

<a id="sym-47879"></a>

## FControlRigBaseEditor::HandleRefreshEditorFromBlueprintImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 448 · prototype

```
void FControlRigBaseEditor::HandleRefreshEditorFromBlueprintImpl(FRigVMEditorAssetInterfacePtr InBlueprint)
```

[Разбор связанной реализации](symbols-0048.md#sym-47605)

<a id="sym-47880"></a>

## FControlRigBaseEditor::GetReplayAssetName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 450 · prototype

```
FText FControlRigBaseEditor::GetReplayAssetName() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47402)

<a id="sym-47881"></a>

## FControlRigBaseEditor::GetReplayAssetTooltip

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 451 · prototype

```
FText FControlRigBaseEditor::GetReplayAssetTooltip() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47403)

<a id="sym-47882"></a>

## FControlRigBaseEditor::SetReplayAssetPath

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 452 · prototype

```
bool FControlRigBaseEditor::SetReplayAssetPath(const FString & InAssetPath)
```

[Разбор связанной реализации](symbols-0048.md#sym-47404)

<a id="sym-47883"></a>

## FControlRigBaseEditor::GenerateReplayAssetModeMenuContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 453 · prototype

```
TSharedRef<SWidget> FControlRigBaseEditor::GenerateReplayAssetModeMenuContent()
```

[Разбор связанной реализации](symbols-0048.md#sym-47405)

<a id="sym-47884"></a>

## FControlRigBaseEditor::GenerateReplayAssetRecordMenuContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 454 · prototype

```
TSharedRef<SWidget> FControlRigBaseEditor::GenerateReplayAssetRecordMenuContent()
```

[Разбор связанной реализации](symbols-0048.md#sym-47409)

<a id="sym-47885"></a>

## FControlRigBaseEditor::GenerateReplayAssetPlaybackMenuContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 455 · prototype

```
TSharedRef<SWidget> FControlRigBaseEditor::GenerateReplayAssetPlaybackMenuContent()
```

[Разбор связанной реализации](symbols-0048.md#sym-47414)

<a id="sym-47886"></a>

## FControlRigBaseEditor::RecordReplay

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 456 · prototype

```
bool FControlRigBaseEditor::RecordReplay(double InRecordingDuration)
```

[Разбор связанной реализации](symbols-0048.md#sym-47418)

<a id="sym-47887"></a>

## FControlRigBaseEditor::ToggleReplay

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 457 · prototype

```
void FControlRigBaseEditor::ToggleReplay()
```

[Разбор связанной реализации](symbols-0048.md#sym-47420)

<a id="sym-47888"></a>

## FControlRigBaseEditor::GetReplayPlaybackMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 460 · prototype

```
EControlRigReplayPlaybackMode FControlRigBaseEditor::GetReplayPlaybackMode() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47421)

<a id="sym-47889"></a>

## FControlRigBaseEditor::GetPreviewInstance

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 474 · function

```
UAnimPreviewInstance * FControlRigBaseEditor::GetPreviewInstance() const
```

AST · строки 474–474

```
474 Возвращает PreviewInstance
```

<a id="sym-47890"></a>

## FControlRigBaseEditor::SetPreviewInstance

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 475 · function

```
void FControlRigBaseEditor::SetPreviewInstance(UAnimPreviewInstance * InPreviewInstance)
```

Выполняет присваивание PreviewInstance из InPreviewInstance. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 475–475

```
475 Записывает в PreviewInstance значение InPreviewInstance
```

<a id="sym-47891"></a>

## FControlRigBaseEditor::HandleOnGetViewportContextMenuDelegate

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 485 · prototype

```
UToolMenu * FControlRigBaseEditor::HandleOnGetViewportContextMenuDelegate()
```

[Разбор связанной реализации](symbols-0048.md#sym-47606)

<a id="sym-47892"></a>

## FControlRigBaseEditor::HandleOnViewportContextMenuCommandsDelegate

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 487 · prototype

```
TSharedPtr<FUICommandList> FControlRigBaseEditor::HandleOnViewportContextMenuCommandsDelegate()
```

[Разбор связанной реализации](symbols-0048.md#sym-47607)

<a id="sym-47893"></a>

## FControlRigBaseEditor::GetRigElementTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 490 · prototype

```
FTransform FControlRigBaseEditor::GetRigElementTransform(const FRigElementKey & InElement,bool bLocal,bool bOnDebugInstance) const
```

[Разбор связанной реализации](symbols-0048.md#sym-47549)

Комментарий исходника

```
Bone Selection related
```

<a id="sym-47894"></a>

## FControlRigBaseEditor::SetRigElementTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 491 · prototype

```
void FControlRigBaseEditor::SetRigElementTransform(const FRigElementKey & InElement,const FTransform & InTransform,bool bLocal)
```

[Разбор связанной реализации](symbols-0048.md#sym-47550)

<a id="sym-47895"></a>

## FControlRigBaseEditor::OnFinishedChangingPropertiesImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 494 · prototype

```
void FControlRigBaseEditor::OnFinishedChangingPropertiesImpl(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0048.md#sym-47551)

Комментарий исходника

```
delegate for changing property
```

<a id="sym-47896"></a>

## FControlRigBaseEditor::OnWrappedPropertyChangedChainEventImpl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 495 · prototype

```
void FControlRigBaseEditor::OnWrappedPropertyChangedChainEventImpl(URigVMDetailsViewWrapperObject * InWrapperObject,const FString & InPropertyPath,FPropertyChangedChainEvent & InPropertyChangedChainEvent)
```

[Разбор связанной реализации](symbols-0048.md#sym-47552)

<a id="sym-47897"></a>

## FControlRigBaseEditor::OnAnimInitialized

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 512 · prototype

```
void FControlRigBaseEditor::OnAnimInitialized()
```

[Разбор связанной реализации](symbols-0048.md#sym-47483)

<a id="sym-47898"></a>

## FControlRigBaseEditor::IsConstructionModeEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 514 · prototype

```
bool FControlRigBaseEditor::IsConstructionModeEnabled() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47535)

<a id="sym-47899"></a>

## FControlRigBaseEditor::IsDebuggingExternalControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 515 · prototype

```
bool FControlRigBaseEditor::IsDebuggingExternalControlRig(const UControlRig * InControlRig=nullptr) const
```

[Разбор связанной реализации](symbols-0048.md#sym-47536)

<a id="sym-47900"></a>

## FControlRigBaseEditor::ShouldExecuteControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 516 · prototype

```
bool FControlRigBaseEditor::ShouldExecuteControlRig(const UControlRig * InControlRig=nullptr) const
```

[Разбор связанной реализации](symbols-0048.md#sym-47537)

<a id="sym-47901"></a>

## FControlRigBaseEditor::OnPreForwardsSolve_AnyThread

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 522 · prototype

```
void FControlRigBaseEditor::OnPreForwardsSolve_AnyThread(UControlRig * InRig,const FName & InEventName)
```

[Разбор связанной реализации](symbols-0048.md#sym-47608)

<a id="sym-47902"></a>

## FControlRigBaseEditor::OnPostForwardsSolve_AnyThread

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 523 · prototype

```
void FControlRigBaseEditor::OnPostForwardsSolve_AnyThread(UControlRig * InRig,const FName & InEventName)
```

[Разбор связанной реализации](symbols-0048.md#sym-47609)

<a id="sym-47903"></a>

## FControlRigBaseEditor::OnPreConstructionForUI_AnyThread

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 524 · prototype

```
void FControlRigBaseEditor::OnPreConstructionForUI_AnyThread(UControlRig * InRig,const FName & InEventName)
```

[Разбор связанной реализации](symbols-0048.md#sym-47610)

<a id="sym-47904"></a>

## FControlRigBaseEditor::OnPreConstruction_AnyThread

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 525 · prototype

```
void FControlRigBaseEditor::OnPreConstruction_AnyThread(UControlRig * InRig,const FName & InEventName)
```

[Разбор связанной реализации](symbols-0048.md#sym-47611)

<a id="sym-47905"></a>

## FControlRigBaseEditor::OnPostConstruction_AnyThread

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 526 · prototype

```
void FControlRigBaseEditor::OnPostConstruction_AnyThread(UControlRig * InRig,const FName & InEventName)
```

[Разбор связанной реализации](symbols-0048.md#sym-47612)

<a id="sym-47906"></a>

## FControlRigBaseEditor::OnEarlyExit_AnyThread

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 527 · prototype

```
void FControlRigBaseEditor::OnEarlyExit_AnyThread(URigVMHost * InHost,URigVMHost::EEarlyExitReason InReason)
```

[Разбор связанной реализации](symbols-0048.md#sym-47615)

<a id="sym-47907"></a>

## FControlRigBaseEditor::SetupTimelineDelegates

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 547 · prototype

```
void FControlRigBaseEditor::SetupTimelineDelegates(FAnimationScrubPanelDelegates & InOutDelegates)
```

[Разбор связанной реализации](symbols-0048.md#sym-47616)

<a id="sym-47908"></a>

## FControlRigBaseEditor::ShowReplayOnTimeline

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 549 · prototype

```
bool FControlRigBaseEditor::ShowReplayOnTimeline() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47617)

<a id="sym-47909"></a>

## FControlRigBaseEditor::HandleReplayIsRecordingActive

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 550 · prototype

```
TOptional<bool> FControlRigBaseEditor::HandleReplayIsRecordingActive() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47618)

<a id="sym-47910"></a>

## FControlRigBaseEditor::HandleGetReplayRecordButtonVisibility

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 551 · prototype

```
TOptional<EVisibility> FControlRigBaseEditor::HandleGetReplayRecordButtonVisibility() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47619)

<a id="sym-47911"></a>

## FControlRigBaseEditor::HandleReplayStartRecording

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 552 · prototype

```
bool FControlRigBaseEditor::HandleReplayStartRecording()
```

[Разбор связанной реализации](symbols-0048.md#sym-47620)

<a id="sym-47912"></a>

## FControlRigBaseEditor::HandleReplayStopRecording

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 553 · prototype

```
bool FControlRigBaseEditor::HandleReplayStopRecording()
```

[Разбор связанной реализации](symbols-0048.md#sym-47621)

<a id="sym-47913"></a>

## FControlRigBaseEditor::HandleReplayGetPlaybackMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 554 · prototype

```
TOptional<int32> FControlRigBaseEditor::HandleReplayGetPlaybackMode() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47622)

<a id="sym-47914"></a>

## FControlRigBaseEditor::HandleReplaySetPlaybackMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 555 · prototype

```
bool FControlRigBaseEditor::HandleReplaySetPlaybackMode(int32 InPlaybackMode)
```

[Разбор связанной реализации](symbols-0048.md#sym-47623)

<a id="sym-47915"></a>

## FControlRigBaseEditor::HandleReplayGetPlaybackTime

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 556 · prototype

```
TOptional<float> FControlRigBaseEditor::HandleReplayGetPlaybackTime() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47624)

<a id="sym-47916"></a>

## FControlRigBaseEditor::HandleReplaySetPlaybackTime

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 557 · prototype

```
bool FControlRigBaseEditor::HandleReplaySetPlaybackTime(float InTime,bool bStopPlayback)
```

[Разбор связанной реализации](symbols-0048.md#sym-47625)

<a id="sym-47917"></a>

## FControlRigBaseEditor::HandleReplayStepForward

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 558 · prototype

```
bool FControlRigBaseEditor::HandleReplayStepForward()
```

[Разбор связанной реализации](symbols-0048.md#sym-47626)

<a id="sym-47918"></a>

## FControlRigBaseEditor::HandleReplayStepBackward

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 559 · prototype

```
bool FControlRigBaseEditor::HandleReplayStepBackward()
```

[Разбор связанной реализации](symbols-0048.md#sym-47627)

<a id="sym-47919"></a>

## FControlRigBaseEditor::HandleReplayGetIsLooping

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 560 · prototype

```
TOptional<bool> FControlRigBaseEditor::HandleReplayGetIsLooping() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47628)

<a id="sym-47920"></a>

## FControlRigBaseEditor::HandleReplaySetIsLooping

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 561 · prototype

```
bool FControlRigBaseEditor::HandleReplaySetIsLooping(bool bIsLooping)
```

[Разбор связанной реализации](symbols-0048.md#sym-47629)

<a id="sym-47921"></a>

## FControlRigBaseEditor::HandleReplayGetPlaybackTimeRange

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 562 · prototype

```
TOptional<FVector2f> FControlRigBaseEditor::HandleReplayGetPlaybackTimeRange() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47630)

<a id="sym-47922"></a>

## FControlRigBaseEditor::HandleReplayGetNumberOfKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 563 · prototype

```
TOptional<uint32> FControlRigBaseEditor::HandleReplayGetNumberOfKeys() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47631)

<a id="sym-47923"></a>

## FControlRigBaseEditor::GetReplayValidationErrorVisibility

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 565 · prototype

```
EVisibility FControlRigBaseEditor::GetReplayValidationErrorVisibility() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47632)

<a id="sym-47924"></a>

## FControlRigBaseEditor::GetReplayValidationErrorTooltip

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 566 · prototype

```
FText FControlRigBaseEditor::GetReplayValidationErrorTooltip() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47633)

<a id="sym-47925"></a>

## FControlRigBaseEditor::OnEditorClosed

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 568 · function

```
FControlRigEditorClosed & FControlRigBaseEditor::OnEditorClosed()
```

Границы Ctags · строки 568–568

```
568 Возвращает ControlRigEditorClosedDelegate
```

<a id="sym-47926"></a>

## FControlRigBaseEditor::OnClose

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditor.h, строка 571 · prototype

```
void FControlRigBaseEditor::OnClose()
```

[Разбор связанной реализации](symbols-0048.md#sym-47554)

<a id="sym-47927"></a>

## FControlRigEditorCommands::RegisterCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorCommands.cpp, строка 7 · function

```
void FControlRigEditorCommands::RegisterCommands()
```

AST · строки 7–29

```
9 Вызывает UI_COMMAND(ConstructionEvent, "Construction Event", "Enable the construction mode for the rig", EUserInterfaceActionType::Button, FInputChord())
10 Вызывает UI_COMMAND(ForwardsSolveEvent, "Forwards Solve", "Run the forwards solve graph", EUserInterfaceActionType::Button, FInputChord())
11 Вызывает UI_COMMAND(BackwardsSolveEvent, "Backwards Solve", "Run the backwards solve graph", EUserInterfaceActionType::Button, FInputChord())
12 Вызывает UI_COMMAND(BackwardsAndForwardsSolveEvent, "Backwards and Forwards", "Run backwards solve followed by forwards solve", EUserInterfaceActionType::Button, FInputChord())
13 Вызывает UI_COMMAND(SetNextEventQueue, "Next Event Queue", "Sets the next event queue executed on compile, for example Backwards Solve when the current queue is Forwards Solve", EUserInterfaceActionType::Button, FInputChord(EKeys::M))
14 Вызывает UI_COMMAND(SetPriorEventQueue, "Prior Event Queue", "Sets the prior event queue executed on compile, for example Borwards Solve when the current queue is Backwards Solve", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift, EKeys::M))
15 Вызывает UI_COMMAND(ToggleForwardsSolveAndConstruction, "Toggle Forwards and Construction", "Toggles between forwards solve and construction", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::M))
16 Вызывает UI_COMMAND(RequestDirectManipulationPosition, "Request Direct Manipulation for Position", "Request per node direct manipulation on a position", EUserInterfaceActionType::Button, FInputChord(EKeys::W))
17 Вызывает UI_COMMAND(RequestDirectManipulationRotation, "Request Direct Manipulation for Rotation", "Request per node direct manipulation on a rotation", EUserInterfaceActionType::Button, FInputChord(EKeys::E))
18 Вызывает UI_COMMAND(RequestDirectManipulationScale, "Request Direct Manipulation for Scale", "Request per node direct manipulation on a scale", EUserInterfaceActionType::Button, FInputChord(EKeys::R))
19 Вызывает UI_COMMAND(ToggleControlVisibility, "Controls", "Toggles the visibility of the controls.", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::T))
20 Вызывает UI_COMMAND(ToggleControlsAsOverlay, "Controls as Overlay", "If checked controls will be rendered on top of other controls.", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::U))
21 Вызывает UI_COMMAND(ToggleDrawNulls, "Nulls", "If checked all nulls are drawn as axes.", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::G))
22 Вызывает UI_COMMAND(ToggleDrawSockets, "Sockets", "If checked all sockets are drawn.", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::H))
23 Вызывает UI_COMMAND(ToggleDrawAxesOnSelection, "Axes On Selection", "If checked axes will be drawn for all selected rig elements.", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::J))
24 Вызывает UI_COMMAND(ToggleSchematicViewportVisibility, "Schematic Viewport", "Toggles the visibility of the viewport schematic", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::Y))
25 Вызывает UI_COMMAND(ToggleSchematicViewportShowEmptySocketsOnly, "Empty Sockets Only", "Toggles if the schematic viewport shows all sockets or empty sockets only", EUserInterfaceActionType::ToggleButton, FInputChord())
26 Вызывает UI_COMMAND(SwapModuleWithinAsset, "Swap Module (Asset)", "Swaps a module for all occurrences within this asset.", EUserInterfaceActionType::Button, FInputChord())
27 Вызывает UI_COMMAND(SwapModuleAcrossProject, "Swap Module (Project)", "Swaps a module for all occurrences in the project.", EUserInterfaceActionType::Button, FInputChord())
28 Вызывает UI_COMMAND(ToggleCompileResetsEventQueue, "Compile Resets Event Queue", "When enabled, the Event Queue is reset to Forward Solve after compiling.", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-47928"></a>

## FControlRigEditorCommands::FControlRigEditorCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorCommands.h, строка 12 · function

```
FControlRigEditorCommands::FControlRigEditorCommands()
```

AST · строки 12–19

```
12 Инициализирует — : TCommands<FControlRigEditorCommands> ( "ControlRigBlueprint", NSLOCTEXT("Contexts", "Animation", "Rig Blueprint"), NAME_None, // "MainFrame" // @todo Fix this crash FRigVMEditorStyle::Get().GetStyleSetName() // Icon Style Set )
19 Пустое тело функции.
```

<a id="sym-47929"></a>

## FControlRigEditorCommands::RegisterCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorCommands.h, строка 87 · prototype

```
void FControlRigEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0048.md#sym-47927)

Комментарий исходника

```
Initialize commands
```

<a id="sym-47930"></a>

## FControlRigEditorEditMode::FControlRigEditorEditMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorEditMode.cpp, строка 15 · function

```
FControlRigEditorEditMode::FControlRigEditorEditMode()
```

AST · строки 15–18

```
17 Записывает в bShowControlsAsOverlay значение IsControlsAsOverlayEnabled()
```

<a id="sym-47931"></a>

## FControlRigEditorEditMode::Render

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorEditMode.cpp, строка 20 · function

```
void FControlRigEditorEditMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 20–228

```
22 Вызывает FControlRigEditMode::Render(View, Viewport, PDI)
24 Если (ConfigOption == nullptr)
26   Записывает в ConfigOption значение UPersonaOptions::StaticClass()->GetDefaultObject<UPersonaOptions>()
28 Объявляет — EBoneDrawMode::Type BoneDrawMode = (EBoneDrawMode::Type)ConfigOption->DefaultBoneDrawSelection;
31 Объявляет — const bool bShouldDrawBones = bDrawHierarchyBones && BoneDrawMode != EBoneDrawMode::None;
32 Если (!bShouldDrawBones)
34   Завершает вызов без значения
38 Объявляет — TArray<UControlRig*> ControlRigs = GetControlRigsArray(true );
39 Если (ControlRigs.IsEmpty())
41   Завершает вызов без значения
44 Объявляет — UControlRig* ControlRig = ControlRigs[0];
45 Если (!ControlRig)
47   Завершает вызов без значения
50 Объявляет — URigHierarchy* Hierarchy = ControlRig->GetHierarchy();
51 Объявляет — URigHierarchy* HierarchyForSelection = Hierarchy;
53 Если (FControlRigAssetInterfacePtr EditorAsset = ControlRig->GetAssetReference().GetEditorAsset())
55   Записывает в HierarchyForSelection значение EditorAsset->GetHierarchy()
59 Объявляет — TBitArray<> BonesToDraw(false, Hierarchy->Num());
60 Объявляет — TBitArray<> SelectedBones(false, Hierarchy->Num());
61 Объявляет — TBitArray<> AffectedBones(false, Hierarchy->Num());
64 Объявляет — const bool bDrawAllBones = BoneDrawMode == EBoneDrawMode::All;
65 Объявляет — const bool bDrawSelected = BoneDrawMode == EBoneDrawMode::Selected;
66 Объявляет — const bool bDrawSelectedAndParents = BoneDrawMode == EBoneDrawMode::SelectedAndParents;
67 Объявляет — const bool bDrawSelectedAndChildren = BoneDrawMode == EBoneDrawMode::SelectedAndChildren;
68 Объявляет — const bool bDrawSelectedAndParentsAndChildren = BoneDrawMode == EBoneDrawMode::SelectedAndParentsAndChildren;
71 Цикл — for (int32 ElementIndex = 0; ElementIndex < Hierarchy->Num(); ElementIndex++)
73   Объявляет — FRigBoneElement* BoneElement = Cast<FRigBoneElement>(Hierarchy->Get(ElementIndex));
74   Если (!BoneElement)
76     Переходит к следующей итерации — continue;
80   Объявляет — const bool bPaintedByPersona = !Hierarchy->IsProcedural(BoneElement);
81   Если (bPaintedByPersona)
83     Переходит к следующей итерации — continue;
86   Объявляет — const int32 BoneIndex = BoneElement->GetIndex();
89   Если (bDrawAllBones)
91     Записывает в BonesToDraw[BoneIndex] значение true
95   Объявляет — const bool bIsSelected = HierarchyForSelection->IsSelected(BoneElement->GetKey());
96   Если (bIsSelected)
98     Записывает в SelectedBones[BoneIndex] значение true
102   Объявляет — const bool bFilterOnlySelected = bDrawSelected || bDrawSelectedAndParents || bDrawSelectedAndChildren || bDrawSelectedAndParentsAndChildren;
103   Если (bIsSelected && bFilterOnlySelected)
105     Записывает в BonesToDraw[BoneIndex] значение true
108     Если (bDrawSelectedAndChildren || bDrawSelectedAndParentsAndChildren)
110       Объявляет — FRigBaseElementChildrenArray AllChildren = Hierarchy->GetChildren(BoneElement, true);
111       Перебор — for (FRigBaseElement* Child : AllChildren)
113         Если (FRigBoneElement* ChildBone = Cast<FRigBoneElement>(Child))
115           Записывает в BonesToDraw[ChildBone->GetIndex()] значение true
123 Если (bDrawSelectedAndParents || bDrawSelectedAndParentsAndChildren)
125   Цикл — for (int32 ElementIndex=0; ElementIndex<Hierarchy->Num(); ++ElementIndex)
127     Если (!SelectedBones[ElementIndex])
129       Переходит к следующей итерации — continue;
132     Объявляет — int32 ParentIndex = Hierarchy->GetFirstParent(ElementIndex);
133     Цикл с условием — while (ParentIndex != INDEX_NONE)
135       Записывает в BonesToDraw[ParentIndex] значение true
136       Записывает в ParentIndex значение Hierarchy->GetFirstParent(ParentIndex)
142 Вызывает Hierarchy->ForEach<FRigBoneElement>([this, Hierarchy, &SelectedBones, &AffectedBones](FRigBoneElement* BoneElement) -> bool { const int32 BoneIndex = BoneElement->GetIndex(); int32 ParentIndex = Hierarchy->GetFirstParent(BoneIndex); while (ParentIndex != INDEX_NONE) { if (SelectedBones[ParentIndex]) { AffectedBones[BoneIndex] = true; return true; } ParentIndex = Hierarchy->GetFirstParent(ParentIndex); } return true; })
160 Объявляет — FBoneAxisDrawConfig AxisConfig;
161 Объявляет — float BoneRadius = 1.0f;
162 Если (FAnimationViewportClient* AnimViewportClient = static_cast<FAnimationViewportClient*>(Viewport->GetClient()))
164   Записывает в BoneRadius значение AnimViewportClient->GetBoneDrawSize()
168 Объявляет — const UPersonaOptions* PersonaOptions = GetDefault<UPersonaOptions>();
171 Объявляет — TArray<FVector> ChildPositions;
172 Объявляет — TArray<FLinearColor> ChildColors;
173 Объявляет — TArray<int32> ChildrenIndices;
174 Цикл — for ( int32 ElementIndex=0; ElementIndex<BonesToDraw.Num(); ++ElementIndex )
177   Если (!BonesToDraw[ElementIndex])
179     Переходит к следующей итерации — continue;
183   Объявляет — const bool bIsSelected = SelectedBones[ElementIndex];
184   Объявляет — const bool bIsAffected = AffectedBones[ElementIndex];
185   Объявляет — FLinearColor DefaultBoneColor = PersonaOptions->DefaultBoneColor;
186   Объявляет — FLinearColor BoneColor = bIsAffected ? PersonaOptions->AffectedBoneColor : DefaultBoneColor;
187   Записывает в BoneColor значение bIsSelected ? PersonaOptions->SelectedBoneColor : BoneColor
190   Записывает в AxisConfig.bDraw значение bIsAffected|| bIsSelected
194   Вызывает ChildPositions.Reset()
195   Вызывает ChildColors.Reset()
196   Записывает в ChildrenIndices значение Hierarchy->GetChildren(ElementIndex)
197   Перебор — for (int32 ChildIndex : ChildrenIndices)
199     Объявляет — FTransform ChildTransform = Hierarchy->GetGlobalTransform(ChildIndex);
200     Вызывает ChildPositions.Add(ChildTransform.GetLocation())
201     Объявляет — FLinearColor ChildLineColor = BoneColor;
202     Если (!bIsSelected && SelectedBones[ChildIndex])
204       Записывает в ChildLineColor значение PersonaOptions->ParentOfSelectedBoneColor
206     Вызывает ChildColors.Add(ChildLineColor)
209   Объявляет — const FName BoneName = Hierarchy->GetKey(ElementIndex).Name;
210   Объявляет — const FTransform BoneTransform = Hierarchy->GetGlobalTransform(ElementIndex);
212   Вызывает PDI->SetHitProxy(new HPersonaBoneHitProxy(ElementIndex, BoneName))
213   Вызывает SkeletalDebugRendering::DrawWireBoneAdvanced( PDI, BoneTransform, ChildPositions, ChildColors, BoneColor, SDPG_Foreground, BoneRadius, AxisConfig)
222   Если (Hierarchy->GetFirstParent(ElementIndex) == INDEX_NONE)
224     Вызывает SkeletalDebugRendering::DrawConeConnection(PDI, BoneTransform.GetLocation(), FVector::Zero(), BoneRadius, FLinearColor::Red)
226   Вызывает PDI->SetHitProxy(nullptr)
```

<a id="sym-47932"></a>

## FControlRigEditorEditMode::Render::__anoncbbec3b60102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorEditMode.cpp, строка 143 · function

```
bool FControlRigEditorEditMode::Render::__anoncbbec3b60102(FRigBoneElement* BoneElement)
```

Лямбда AST · строки 143–157

```
142 Захват лямбды — [this, Hierarchy, &SelectedBones, &AffectedBones]
144 Объявляет — const int32 BoneIndex = BoneElement->GetIndex();
145 Объявляет — int32 ParentIndex = Hierarchy->GetFirstParent(BoneIndex);
146 Цикл с условием — while (ParentIndex != INDEX_NONE)
148   Если (SelectedBones[ParentIndex])
150     Записывает в AffectedBones[BoneIndex] значение true
151     Возвращает true
153   Записывает в ParentIndex значение Hierarchy->GetFirstParent(ParentIndex)
156 Возвращает true
```

<a id="sym-47933"></a>

## FControlRigEditorEditMode::GetCameraTarget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorEditMode.cpp, строка 230 · function

```
bool FControlRigEditorEditMode::GetCameraTarget(FSphere & OutTarget) const
```

AST · строки 230–267

```
232 Объявляет — FTransform ComponentToWorld = FTransform::Identity;
233 Если (const USceneComponent* SceneComponent = GetHostingSceneComponent())
235   Записывает в ComponentToWorld значение SceneComponent->GetComponentToWorld()
238 Объявляет — FBox Box(ForceInit);
239 Объявляет — TArray<FRigElementKey> SelectedRigElements = GetSelectedRigElements();
240 Цикл — for (int32 Index = 0; Index < SelectedRigElements.Num(); ++Index)
242   Объявляет — static const float Radius = 20.f;
243   Если (SelectedRigElements[Index].Type == ERigElementType::Bone || SelectedRigElements[Index].Type == ERigElementType::Null)
245     Объявляет — FTransform Transform = OnGetRigElementTransformDelegate.Execute(SelectedRigElements[Index], false, true);
246     Записывает в Transform значение Transform * ComponentToWorld
247     Обновляет Box операцией += с Transform.TransformPosition(FVector::OneVector * Radius)
248     Обновляет Box операцией += с Transform.TransformPosition(FVector::OneVector * -Radius)
250   Иначе
250     Если (SelectedRigElements[Index].Type == ERigElementType::Control)
252       Объявляет — FTransform Transform = OnGetRigElementTransformDelegate.Execute(SelectedRigElements[Index], false, true);
253       Записывает в Transform значение Transform * ComponentToWorld
254       Обновляет Box операцией += с Transform.TransformPosition(FVector::OneVector * Radius)
255       Обновляет Box операцией += с Transform.TransformPosition(FVector::OneVector * -Radius)
259 Если (Box.IsValid)
261   Записывает в OutTarget.Center значение Box.GetCenter()
262   Записывает в OutTarget.W значение Box.GetExtent().GetAbsMax() * 1.25f
263   Возвращает true
266 Возвращает false
```

<a id="sym-47934"></a>

## FControlRigEditorEditMode::GetAnimPreviewScene

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorEditMode.cpp, строка 269 · function

```
IPersonaPreviewScene & FControlRigEditorEditMode::GetAnimPreviewScene() const
```

Границы Ctags · строки 269–272

```
271 Возвращает *static_cast<IPersonaPreviewScene*>(static_cast<FAssetEditorModeManager*>(Owner)->GetPreviewScene())
```

<a id="sym-47935"></a>

## FControlRigEditorEditMode::GetOnScreenDebugInfo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorEditMode.cpp, строка 274 · function

```
void FControlRigEditorEditMode::GetOnScreenDebugInfo(TArray<FText> & OutDebugInfo) const
```

AST · строки 274–277

```
275 Пустое тело функции.
```

<a id="sym-47936"></a>

## FControlRigEditorEditMode::HandleBeginTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorEditMode.cpp, строка 279 · function

```
bool FControlRigEditorEditMode::HandleBeginTransform(const FEditorViewportClient * InViewportClient)
```

AST · строки 279–297

```
281 Объявляет — const bool bResult = FControlRigEditMode::HandleBeginTransform(InViewportClient);
283 Перебор — for (TWeakObjectPtr<UControlRig>& RuntimeRigPtr : RuntimeControlRigs)
285   Если (UControlRig* ControlRig = RuntimeRigPtr.Get())
287     Объявляет — TArray<FRigElementKey> SelectedRigElements = GetSelectedRigElements(ControlRig);
288     Записывает в SelectedRigElements значение SelectedRigElements.FilterByPredicate([](FRigElementKey Key) { return Key.Type == ERigElementType::Control; })
289     Перебор — for (const FRigElementKey& Key : SelectedRigElements)
291       Вызывает ModifiedRigElements.AddUnique(Key)
296 Возвращает bResult
```

<a id="sym-47937"></a>

## FControlRigEditorEditMode::HandleBeginTransform::__anoncbbec3b60202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorEditMode.cpp, строка 288 · function

```
FControlRigEditorEditMode::HandleBeginTransform::__anoncbbec3b60202(FRigElementKey Key)
```

Лямбда AST · строки 288–288

```
288 Захват лямбды — []
288 Возвращает Key.Type == ERigElementType::Control
```

<a id="sym-47938"></a>

## FControlRigEditorEditMode::IsDisplayControlsEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorEditMode.cpp, строка 299 · function

```
bool FControlRigEditorEditMode::IsDisplayControlsEnabled() const
```

AST · строки 299–302

```
301 Возвращает !GetDefault<UControlRigEditorSettings>()->bHideControlShapes
```

<a id="sym-47939"></a>

## FControlRigEditorEditMode::ToggleDisplayControlsEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorEditMode.cpp, строка 304 · function

```
void FControlRigEditorEditMode::ToggleDisplayControlsEnabled()
```

AST · строки 304–309

```
306 Объявляет — UControlRigEditorSettings* Settings = GetMutableDefault<UControlRigEditorSettings>();
307 Записывает в Settings->bHideControlShapes значение !Settings->bHideControlShapes
308 Вызывает Settings->SaveConfig()
```

<a id="sym-47940"></a>

## FControlRigEditorEditMode::IsControlsAsOverlayEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorEditMode.cpp, строка 311 · function

```
bool FControlRigEditorEditMode::IsControlsAsOverlayEnabled() const
```

AST · строки 311–314

```
313 Возвращает GetDefault<UControlRigEditorSettings>()->bShowControlsAsOverlay
```

<a id="sym-47941"></a>

## FControlRigEditorEditMode::ToggleControlsAsOverlay

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorEditMode.cpp, строка 316 · function

```
void FControlRigEditorEditMode::ToggleControlsAsOverlay()
```

AST · строки 316–322

```
318 Объявляет — UControlRigEditorSettings* Settings = GetMutableDefault<UControlRigEditorSettings>();
319 Записывает в Settings->bShowControlsAsOverlay значение !Settings->bShowControlsAsOverlay
320 Вызывает Settings->SaveConfig()
321 Вызывает UControlRigEditModeSettings::OnSettingsChange.Broadcast(GetDefault<UControlRigEditModeSettings>())
```

<a id="sym-47942"></a>

## FControlRigEditorEditMode::IsDisplayNullsEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorEditMode.cpp, строка 324 · function

```
bool FControlRigEditorEditMode::IsDisplayNullsEnabled() const
```

AST · строки 324–327

```
326 Возвращает GetDefault<UControlRigEditorSettings>()->bDisplayNulls
```

<a id="sym-47943"></a>

## FControlRigEditorEditMode::ToggleDisplayNulls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorEditMode.cpp, строка 329 · function

```
void FControlRigEditorEditMode::ToggleDisplayNulls()
```

AST · строки 329–334

```
331 Объявляет — UControlRigEditorSettings* Settings = GetMutableDefault<UControlRigEditorSettings>();
332 Записывает в Settings->bDisplayNulls значение !Settings->bDisplayNulls
333 Вызывает Settings->SaveConfig()
```

<a id="sym-47944"></a>

## FControlRigEditorEditMode::IsDisplaySocketsEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorEditMode.cpp, строка 336 · function

```
bool FControlRigEditorEditMode::IsDisplaySocketsEnabled() const
```

AST · строки 336–339

```
338 Возвращает GetDefault<UControlRigEditorSettings>()->bDisplaySockets
```

<a id="sym-47945"></a>

## FControlRigEditorEditMode::ToggleDisplaySockets

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorEditMode.cpp, строка 341 · function

```
void FControlRigEditorEditMode::ToggleDisplaySockets()
```

AST · строки 341–346

```
343 Объявляет — UControlRigEditorSettings* Settings = GetMutableDefault<UControlRigEditorSettings>();
344 Записывает в Settings->bDisplaySockets значение !Settings->bDisplaySockets
345 Вызывает Settings->SaveConfig()
```

<a id="sym-47946"></a>

## FControlRigEditorEditMode::IsDisplayAxesOnSelectionEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorEditMode.cpp, строка 348 · function

```
bool FControlRigEditorEditMode::IsDisplayAxesOnSelectionEnabled() const
```

AST · строки 348–351

```
350 Возвращает GetDefault<UControlRigEditorSettings>()->bDisplayAxesOnSelection
```

<a id="sym-47947"></a>

## FControlRigEditorEditMode::ToggleDisplayAxesOnSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorEditMode.cpp, строка 353 · function

```
void FControlRigEditorEditMode::ToggleDisplayAxesOnSelection()
```

AST · строки 353–358

```
355 Объявляет — UControlRigEditorSettings* Settings = GetMutableDefault<UControlRigEditorSettings>();
356 Записывает в Settings->bDisplayAxesOnSelection значение !Settings->bDisplayAxesOnSelection
357 Вызывает Settings->SaveConfig()
```

<a id="sym-47948"></a>

## FControlRigEditorEditMode::GetAxesOnSelectionScale

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorEditMode.cpp, строка 360 · function

```
float FControlRigEditorEditMode::GetAxesOnSelectionScale() const
```

AST · строки 360–363

```
362 Возвращает GetDefault<UControlRigEditorSettings>()->AxisScale
```

<a id="sym-47949"></a>

## FControlRigEditorEditMode::FControlRigEditorEditMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorEditMode.h, строка 12 · prototype

```
FControlRigEditorEditMode::FControlRigEditorEditMode()
```

[Разбор связанной реализации](symbols-0048.md#sym-47930)

<a id="sym-47950"></a>

## FControlRigEditorEditMode::IsInLevelEditor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorEditMode.h, строка 15 · function

```
bool FControlRigEditorEditMode::IsInLevelEditor() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 15–15

```
15 Возвращает false
```

<a id="sym-47951"></a>

## FControlRigEditorEditMode::AreEditingControlRigDirectly

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorEditMode.h, строка 16 · function

```
bool FControlRigEditorEditMode::AreEditingControlRigDirectly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 16–16

```
16 Возвращает true
```

<a id="sym-47952"></a>

## FControlRigEditorEditMode::Render

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorEditMode.h, строка 19 · prototype

```
void FControlRigEditorEditMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0048.md#sym-47931)

Комментарий исходника

```
FEdMode interface
```

<a id="sym-47953"></a>

## FControlRigEditorEditMode::GetCameraTarget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorEditMode.h, строка 22 · prototype

```
bool FControlRigEditorEditMode::GetCameraTarget(FSphere & OutTarget) const
```

[Разбор связанной реализации](symbols-0048.md#sym-47933)

Комментарий исходника

```
IPersonaEditMode interface
```

<a id="sym-47954"></a>

## FControlRigEditorEditMode::GetAnimPreviewScene

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorEditMode.h, строка 23 · prototype

```
class:IPersonaPreviewScene & FControlRigEditorEditMode::GetAnimPreviewScene() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47934)

<a id="sym-47955"></a>

## FControlRigEditorEditMode::GetOnScreenDebugInfo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorEditMode.h, строка 24 · prototype

```
void FControlRigEditorEditMode::GetOnScreenDebugInfo(TArray<FText> & OutDebugInfo) const
```

[Разбор связанной реализации](symbols-0048.md#sym-47935)

<a id="sym-47956"></a>

## FControlRigEditorEditMode::HandleBeginTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorEditMode.h, строка 27 · prototype

```
bool FControlRigEditorEditMode::HandleBeginTransform(const FEditorViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-0048.md#sym-47936)

Комментарий исходника

```
FControlRigEditMode interface
```

<a id="sym-47957"></a>

## FControlRigEditorEditMode::IsDisplayControlsEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorEditMode.h, строка 29 · prototype

```
bool FControlRigEditorEditMode::IsDisplayControlsEnabled() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47938)

<a id="sym-47958"></a>

## FControlRigEditorEditMode::ToggleDisplayControlsEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorEditMode.h, строка 30 · prototype

```
void FControlRigEditorEditMode::ToggleDisplayControlsEnabled()
```

[Разбор связанной реализации](symbols-0048.md#sym-47939)

<a id="sym-47959"></a>

## FControlRigEditorEditMode::IsControlsAsOverlayEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorEditMode.h, строка 32 · prototype

```
bool FControlRigEditorEditMode::IsControlsAsOverlayEnabled() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47940)

<a id="sym-47960"></a>

## FControlRigEditorEditMode::ToggleControlsAsOverlay

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorEditMode.h, строка 33 · prototype

```
void FControlRigEditorEditMode::ToggleControlsAsOverlay()
```

[Разбор связанной реализации](symbols-0048.md#sym-47941)

<a id="sym-47961"></a>

## FControlRigEditorEditMode::IsDisplayNullsEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorEditMode.h, строка 35 · prototype

```
bool FControlRigEditorEditMode::IsDisplayNullsEnabled() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47942)

<a id="sym-47962"></a>

## FControlRigEditorEditMode::ToggleDisplayNulls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorEditMode.h, строка 36 · prototype

```
void FControlRigEditorEditMode::ToggleDisplayNulls()
```

[Разбор связанной реализации](symbols-0048.md#sym-47943)

<a id="sym-47963"></a>

## FControlRigEditorEditMode::IsDisplaySocketsEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorEditMode.h, строка 38 · prototype

```
bool FControlRigEditorEditMode::IsDisplaySocketsEnabled() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47944)

<a id="sym-47964"></a>

## FControlRigEditorEditMode::ToggleDisplaySockets

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorEditMode.h, строка 39 · prototype

```
void FControlRigEditorEditMode::ToggleDisplaySockets()
```

[Разбор связанной реализации](symbols-0048.md#sym-47945)

<a id="sym-47965"></a>

## FControlRigEditorEditMode::IsDisplayAxesOnSelectionEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorEditMode.h, строка 41 · prototype

```
bool FControlRigEditorEditMode::IsDisplayAxesOnSelectionEnabled() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47946)

<a id="sym-47966"></a>

## FControlRigEditorEditMode::ToggleDisplayAxesOnSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorEditMode.h, строка 42 · prototype

```
void FControlRigEditorEditMode::ToggleDisplayAxesOnSelection()
```

[Разбор связанной реализации](symbols-0048.md#sym-47947)

<a id="sym-47967"></a>

## FControlRigEditorEditMode::GetAxesOnSelectionScale

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorEditMode.h, строка 44 · prototype

```
float FControlRigEditorEditMode::GetAxesOnSelectionScale() const
```

[Разбор связанной реализации](symbols-0048.md#sym-47948)

<a id="sym-47968"></a>

## FControlRigLegacyEditorMode::FControlRigLegacyEditorMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorMode.cpp, строка 29 · function

```
FControlRigLegacyEditorMode::FControlRigLegacyEditorMode(const TSharedRef<FControlRigLegacyEditor> & InControlRigEditor,bool bCreateDefaultLayout)
```

AST · строки 29–146

```
30 Инициализирует — : FBlueprintEditorApplicationMode(InControlRigEditor.ToSharedPtr(), FControlRigEditorModes::ControlRigEditorMode, FControlRigEditorModes::GetLocalizedMode, false, false)
32 Записывает в ControlRigBlueprintPtr значение Cast<UControlRigBlueprint>(InControlRigEditor->GetControlRigAssetInterface().GetObject())
34 Вызывает TabFactories.RegisterFactory(MakeShared<FRigHierarchyTabSummoner>(InControlRigEditor))
35 Вызывает TabFactories.RegisterFactory(MakeShared<FRigVMExecutionStackTabSummoner>(InControlRigEditor))
36 Вызывает TabFactories.RegisterFactory(MakeShared<FRigVMEditorGraphExplorerTabSummoner>(InControlRigEditor))
37 Вызывает TabFactories.RegisterFactory(MakeShared<FRigCurveContainerTabSummoner>(InControlRigEditor))
38 Вызывает TabFactories.RegisterFactory(MakeShared<FRigValidationTabSummoner>(InControlRigEditor))
39 Вызывает TabFactories.RegisterFactory(MakeShared<FRigAnimAttributeTabSummoner>(InControlRigEditor))
40 Вызывает TabFactories.RegisterFactory(MakeShared<FRigDependencyGraphSummoner>(InControlRigEditor))
42 Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
44 Объявляет — FPersonaViewportArgs ViewportArgs(InControlRigEditor->GetPersonaToolkit()->GetPreviewScene());
45 Записывает в ViewportArgs.BlueprintEditor значение InControlRigEditor
46 Записывает в ViewportArgs.bShowStats значение false
47 Записывает в ViewportArgs.bShowPlaySpeedMenu значение false
48 Записывает в ViewportArgs.bShowTimeline значение true
49 Записывает в ViewportArgs.bShowTurnTable значение false
50 Записывает в ViewportArgs.bAlwaysShowTransformToolbar значение true
51 Записывает в ViewportArgs.OnViewportCreated значение FOnViewportCreated::CreateSP(InControlRigEditor, &FControlRigBaseEditor::HandleViewportCreated)
53 Вызывает InControlRigEditor->SetupTimelineDelegates(ViewportArgs.TimelineDelegates)
55 Объявляет — TSharedRef<FWorkflowCentricApplication> EditorSharedRef = StaticCastSharedRef<FWorkflowCentricApplication>(InControlRigEditor->GetHostingApp().ToSharedRef());
56 Вызывает TabFactories.RegisterFactory(PersonaModule.CreatePersonaViewportTabFactory(EditorSharedRef, ViewportArgs))
57 Вызывает TabFactories.RegisterFactory(PersonaModule.CreateAdvancedPreviewSceneTabFactory(EditorSharedRef, InControlRigEditor->GetPersonaToolkit()->GetPreviewScene()))
59 Если (bCreateDefaultLayout)
61   Записывает в TabLayout значение FTabManager::NewLayout("Standalone_ControlRigEditMode_Layout_v1.9") ->AddArea ( // Main application area FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.2f) ->Split ( // Left top - viewport FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->SetHideTabWell(true) ->AddTab(FPersonaTabs::PreviewViewportID, ETabState::OpenedTab) ) ->Split ( // Left bottom - rig/hierarchy FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(FRigHierarchyTabSummoner::TabID, ETabState::OpenedTab) ->AddTab(FRigVMExecutionStackTabSummoner::TabID, ETabState::OpenedTab) ->AddTab(FRigCurveContainerTabSummoner::TabID, ETabState::OpenedTab) ->AddTab(FBlueprintEditorTabs::MyBlueprintID, ETabState::OpenedTab) ) ) ->Split ( // Middle FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.6f) ->Split ( // Middle top - document edit area FTabManager::NewStack() ->SetSizeCoefficient(0.8f) ->AddTab("GraphEditor", ETabState::ClosedTab) ) ->Split ( // Middle bottom - compiler results & find FTabManager::NewStack() ->SetSizeCoefficient(0.2f) ->AddTab(FBlueprintEditorTabs::CompilerResultsID, ETabState::ClosedTab) ->AddTab(FBlueprintEditorTabs::FindResultsID, ETabState::ClosedTab) ) ) ->Split ( // Right side FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.2f) ->Split ( // Right top FTabManager::NewStack() ->SetHideTabWell(false) ->SetSizeCoefficient(1.f) ->AddTab(FBlueprintEditorTabs::DetailsID, ETabState::OpenedTab) ->AddTab(FPersonaTabs::AdvancedPreviewSceneSettingsID, ETabState::OpenedTab) ->AddTab(FRigAnimAttributeTabSummoner::TabID, ETabState::OpenedTab) ->SetForegroundTab(FBlueprintEditorTabs::DetailsID) ) ) ) )
140 Если (UToolMenu* Toolbar = InControlRigEditor->RegisterModeToolbarIfUnregistered(GetModeName()))
142   Вызывает InControlRigEditor->GetToolbarBuilder()->AddCompileToolbar(Toolbar)
143   Вызывает InControlRigEditor->GetToolbarBuilder()->AddScriptingToolbar(Toolbar)
144   Вызывает InControlRigEditor->GetToolbarBuilder()->AddBlueprintGlobalOptionsToolbar(Toolbar)
```

<a id="sym-47969"></a>

## FControlRigLegacyEditorMode::RegisterTabFactories

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorMode.cpp, строка 148 · function

```
void FControlRigLegacyEditorMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

AST · строки 148–158

```
150 Объявляет — TSharedPtr<FBlueprintEditor> BP = MyBlueprintEditor.Pin();
152 Вызывает BP->RegisterToolbarTab(InTabManager.ToSharedRef())
155 Вызывает BP->PushTabFactories(CoreTabFactories)
156 Вызывает BP->PushTabFactories(BlueprintEditorTabFactories)
157 Вызывает BP->PushTabFactories(TabFactories)
```

<a id="sym-47970"></a>

## FModularRigLegacyEditorMode::FModularRigLegacyEditorMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorMode.cpp, строка 161 · function

```
FModularRigLegacyEditorMode::FModularRigLegacyEditorMode(const TSharedRef<FControlRigLegacyEditor> & InControlRigEditor)
```

AST · строки 161–225

```
162 Инициализирует — : FControlRigLegacyEditorMode(InControlRigEditor, false)
165 Вызывает TabFactories.RegisterFactory(MakeShared<FModularRigModelTabSummoner>(InControlRigEditor))
166 Вызывает TabFactories.RegisterFactory(MakeShared<FRigModuleAssetBrowserTabSummoner>(InControlRigEditor->GetHostingApp()))
167 Вызывает TabFactories.RegisterFactory(MakeShared<FModularRigEventQueueTabSummoner>(InControlRigEditor))
169 Записывает в TabLayout значение FTabManager::NewLayout("Standalone_ModularRigEditMode_Layout_v1.5") ->AddArea ( // Main application area FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.2f) ->Split ( // Left top - Module Library FTabManager::NewStack() ->SetHideTabWell(false) ->SetSizeCoefficient(0.5f) ->AddTab(FRigModuleAssetBrowserTabSummoner::TabID, ETabState::OpenedTab) ->SetForegroundTab(FBlueprintEditorTabs::DetailsID) ) ->Split ( // Left bottom - rig/hierarchy/modules FTabManager::NewStack() ->SetHideTabWell(false) ->SetSizeCoefficient(0.5f) ->SetForegroundTab(FModularRigModelTabSummoner::TabID) ->AddTab(FModularRigModelTabSummoner::TabID, ETabState::OpenedTab) ->AddTab(FBlueprintEditorTabs::MyBlueprintID, ETabState::OpenedTab) ) ) ->Split ( // Center - viewport FTabManager::NewStack() ->SetSizeCoefficient(0.6f) ->SetHideTabWell(true) ->AddTab(FPersonaTabs::PreviewViewportID, ETabState::OpenedTab) ) ->Split ( // Right side FTabManager::NewStack() ->SetSizeCoefficient(0.2f) ->SetHideTabWell(false) ->SetForegroundTab(FBlueprintEditorTabs::DetailsID) ->AddTab(FBlueprintEditorTabs::DetailsID, ETabState::OpenedTab) ->AddTab(FPersonaTabs::AdvancedPreviewSceneSettingsID, ETabState::OpenedTab) ->AddTab(FRigHierarchyTabSummoner::TabID, ETabState::OpenedTab) ) ) )
```

<a id="sym-47971"></a>

## FModularRigLegacyEditorMode::RegisterTabFactories

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorMode.cpp, строка 227 · function

```
void FModularRigLegacyEditorMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

AST · строки 227–260

```
229 Объявляет — TSharedPtr<FBlueprintEditor> BP = MyBlueprintEditor.Pin();
231 Вызывает BP->RegisterToolbarTab(InTabManager.ToSharedRef())
233 Объявляет — static const TArray<FName> DisallowedTabs = { FBlueprintEditorTabs::PaletteID, FBlueprintEditorTabs::ReplaceNodeReferencesID, FBlueprintEditorTabs::CompilerResultsID, FBlueprintEditorTabs::FindResultsID, FBlueprintEditorTabs::BookmarksID, FRigVMExecutionStackTabSummoner::TabID };
242 Объявляет — auto PushTabFactories = [&](FWorkflowAllowedTabSet& Tabs) { for (auto FactoryIt = Tabs.CreateIterator(); FactoryIt; ++FactoryIt) { if (DisallowedTabs.Contains(FactoryIt->Key)) { continue; } FactoryIt.Value()->RegisterTabSpawner(InTabManager.ToSharedRef(), BP->GetCurrentModePtr().Get()); } };
255 Ветка препроцессора — #if WITH_RIGVMLEGACYEDITOR
256   Вызывает PushTabFactories(CoreTabFactories)
257   Вызывает PushTabFactories(BlueprintEditorTabFactories)
259 Вызывает PushTabFactories(TabFactories)
```

<a id="sym-47972"></a>

## FModularRigLegacyEditorMode::RegisterTabFactories::__anon5f7653300102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorMode.cpp, строка 243 · function

```
FModularRigLegacyEditorMode::RegisterTabFactories::__anon5f7653300102(FWorkflowAllowedTabSet& Tabs)
```

Лямбда AST · строки 243–252

```
242 Захват лямбды — [&]
244 Цикл — for (auto FactoryIt = Tabs.CreateIterator(); FactoryIt; ++FactoryIt)
246   Если (DisallowedTabs.Contains(FactoryIt->Key))
248     Переходит к следующей итерации — continue;
250   Вызывает FactoryIt.Value()->RegisterTabSpawner(InTabManager.ToSharedRef(), BP->GetCurrentModePtr().Get())
```

<a id="sym-47973"></a>

## FControlRigEditorMode::FControlRigEditorMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorMode.cpp, строка 263 · function

```
FControlRigEditorMode::FControlRigEditorMode(const TSharedRef<FControlRigEditor> & InControlRigEditor,bool bCreateDefaultLayout)
```

AST · строки 263–371

```
264 Инициализирует — : FRigVMNewEditorMode(InControlRigEditor)
266 Записывает в ControlRigBlueprintPtr значение InControlRigEditor->GetControlRigAssetInterface()
268 Вызывает TabFactories.RegisterFactory(MakeShared<FRigHierarchyTabSummoner>(InControlRigEditor))
269 Вызывает TabFactories.RegisterFactory(MakeShared<FRigCurveContainerTabSummoner>(InControlRigEditor))
270 Вызывает TabFactories.RegisterFactory(MakeShared<FRigValidationTabSummoner>(InControlRigEditor))
271 Вызывает TabFactories.RegisterFactory(MakeShared<FRigAnimAttributeTabSummoner>(InControlRigEditor))
272 Вызывает TabFactories.RegisterFactory(MakeShared<FRigDependencyGraphSummoner>(InControlRigEditor))
274 Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
276 Объявляет — FPersonaViewportArgs ViewportArgs(InControlRigEditor->GetPersonaToolkit()->GetPreviewScene());
278 Записывает в ViewportArgs.bShowStats значение false
279 Записывает в ViewportArgs.bShowPlaySpeedMenu значение false
280 Записывает в ViewportArgs.bShowTimeline значение true
281 Записывает в ViewportArgs.bShowTurnTable значение false
282 Записывает в ViewportArgs.bAlwaysShowTransformToolbar значение true
283 Записывает в ViewportArgs.OnViewportCreated значение FOnViewportCreated::CreateSP(InControlRigEditor, &FControlRigBaseEditor::HandleViewportCreated)
285 Вызывает InControlRigEditor->SetupTimelineDelegates(ViewportArgs.TimelineDelegates)
287 Объявляет — TSharedRef<FWorkflowCentricApplication> EditorSharedRef = StaticCastSharedRef<FWorkflowCentricApplication>(InControlRigEditor->GetHostingApp().ToSharedRef());
288 Вызывает TabFactories.RegisterFactory(PersonaModule.CreatePersonaViewportTabFactory(EditorSharedRef, ViewportArgs))
289 Вызывает TabFactories.RegisterFactory(PersonaModule.CreateAdvancedPreviewSceneTabFactory(EditorSharedRef, InControlRigEditor->GetPersonaToolkit()->GetPreviewScene()))
291 Если (bCreateDefaultLayout)
293   Записывает в TabLayout значение FTabManager::NewLayout("Standalone_ControlRigEditMode_Layout_v1.10") ->AddArea ( // Main application area FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.2f) ->Split ( // Left top - viewport FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->SetHideTabWell(true) ->AddTab(FPersonaTabs::PreviewViewportID, ETabState::OpenedTab) ) ->Split ( // Left bottom - rig/hierarchy FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(FRigHierarchyTabSummoner::TabID, ETabState::OpenedTab) ->AddTab(FRigVMExecutionStackTabSummoner::TabID, ETabState::OpenedTab) ->AddTab(FRigCurveContainerTabSummoner::TabID, ETabState::OpenedTab) ->AddTab(FRigVMEditorGraphExplorerTabSummoner::TabID(), ETabState::OpenedTab) ) ) ->Split ( // Middle FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.6f) ->Split ( // Middle top - document edit area FTabManager::NewStack() ->SetSizeCoefficient(0.8f) ->AddTab(FRigVMGraphEditorTabSummoner::TabID(), ETabState::ClosedTab) ) ->Split ( // Middle bottom - compiler results & find FTabManager::NewStack() ->SetSizeCoefficient(0.2f) ->AddTab(FRigVMCompilerResultsTabSummoner::TabID(), ETabState::OpenedTab) ->AddTab(FRigVMFindReferencesTabSummoner::TabID(), ETabState::OpenedTab) ) ) ->Split ( // Right side FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.2f) ->Split ( // Right top FTabManager::NewStack() ->SetHideTabWell(false) ->SetSizeCoefficient(1.f) ->AddTab(FRigVMDetailsInspectorTabSummoner::TabID(), ETabState::OpenedTab) ->AddTab(FPersonaTabs::AdvancedPreviewSceneSettingsID, ETabState::OpenedTab) ->AddTab(FRigAnimAttributeTabSummoner::TabID, ETabState::OpenedTab) ->SetForegroundTab(FRigVMDetailsInspectorTabSummoner::TabID()) ) ) ) )
```

<a id="sym-47974"></a>

## FControlRigEditorMode::RegisterTabFactories

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorMode.cpp, строка 373 · function

```
void FControlRigEditorMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

Передаёт управление FRigVMNewEditorMode::RegisterTabFactories с аргументами InTabManager. Сам вызов записан как отдельная инструкция.

AST · строки 373–376

```
375 Вызывает FRigVMNewEditorMode::RegisterTabFactories(InTabManager)
```

<a id="sym-47975"></a>

## FModularRigEditorMode::FModularRigEditorMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorMode.cpp, строка 379 · function

```
FModularRigEditorMode::FModularRigEditorMode(const TSharedRef<FControlRigEditor> & InControlRigEditor)
```

AST · строки 379–443

```
380 Инициализирует — : FControlRigEditorMode(InControlRigEditor, false)
383 Вызывает TabFactories.RegisterFactory(MakeShared<FModularRigModelTabSummoner>(InControlRigEditor))
384 Вызывает TabFactories.RegisterFactory(MakeShared<FRigModuleAssetBrowserTabSummoner>(InControlRigEditor))
385 Вызывает TabFactories.RegisterFactory(MakeShared<FModularRigEventQueueTabSummoner>(InControlRigEditor))
387 Записывает в TabLayout значение FTabManager::NewLayout("Standalone_ModularRigEditMode_Layout_v1.3") ->AddArea ( // Main application area FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.2f) ->Split ( // Left top - Module Library FTabManager::NewStack() ->SetHideTabWell(false) ->SetSizeCoefficient(0.5f) ->AddTab(FRigModuleAssetBrowserTabSummoner::TabID, ETabState::OpenedTab) ->SetForegroundTab(FRigVMDetailsInspectorTabSummoner::TabID()) ) ->Split ( // Left bottom - rig/hierarchy/modules FTabManager::NewStack() ->SetHideTabWell(false) ->SetSizeCoefficient(0.5f) ->SetForegroundTab(FModularRigModelTabSummoner::TabID) ->AddTab(FModularRigModelTabSummoner::TabID, ETabState::OpenedTab) ->AddTab(FRigVMEditorGraphExplorerTabSummoner::TabID(), ETabState::OpenedTab) ) ) ->Split ( // Center - viewport FTabManager::NewStack() ->SetSizeCoefficient(0.6f) ->SetHideTabWell(true) ->AddTab(FPersonaTabs::PreviewViewportID, ETabState::OpenedTab) ) ->Split ( // Right side FTabManager::NewStack() ->SetSizeCoefficient(0.2f) ->SetHideTabWell(false) ->SetForegroundTab(FRigVMDetailsInspectorTabSummoner::TabID()) ->AddTab(FRigVMDetailsInspectorTabSummoner::TabID(), ETabState::OpenedTab) ->AddTab(FPersonaTabs::AdvancedPreviewSceneSettingsID, ETabState::OpenedTab) ->AddTab(FRigHierarchyTabSummoner::TabID, ETabState::OpenedTab) ) ) )
```

<a id="sym-47976"></a>

## FModularRigEditorMode::RegisterTabFactories

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorMode.cpp, строка 445 · function

```
void FModularRigEditorMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

AST · строки 445–469

```
447 Объявляет — TSharedPtr<FRigVMNewEditor> BP = Editor.Pin();
449 Вызывает BP->RegisterToolbarTab(InTabManager.ToSharedRef())
451 Объявляет — static const TArray<FName> DisallowedTabs = { FRigVMExecutionStackTabSummoner::TabID };
455 Объявляет — auto PushTabFactories = [&](FWorkflowAllowedTabSet& Tabs) { for (auto FactoryIt = Tabs.CreateIterator(); FactoryIt; ++FactoryIt) { if (DisallowedTabs.Contains(FactoryIt->Key)) { continue; } FactoryIt.Value()->RegisterTabSpawner(InTabManager.ToSharedRef(), BP->GetCurrentModePtr().Get()); } };
468 Вызывает PushTabFactories(TabFactories)
```

<a id="sym-47977"></a>

## FModularRigEditorMode::RegisterTabFactories::__anon5f7653300202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorMode.cpp, строка 456 · function

```
FModularRigEditorMode::RegisterTabFactories::__anon5f7653300202(FWorkflowAllowedTabSet& Tabs)
```

Лямбда AST · строки 456–465

```
455 Захват лямбды — [&]
457 Цикл — for (auto FactoryIt = Tabs.CreateIterator(); FactoryIt; ++FactoryIt)
459   Если (DisallowedTabs.Contains(FactoryIt->Key))
461     Переходит к следующей итерации — continue;
463   Вызывает FactoryIt.Value()->RegisterTabSpawner(InTabManager.ToSharedRef(), BP->GetCurrentModePtr().Get())
```

<a id="sym-47978"></a>

## FControlRigLegacyEditorMode::FControlRigLegacyEditorMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorMode.h, строка 22 · prototype

```
FControlRigLegacyEditorMode::FControlRigLegacyEditorMode(const TSharedRef<FControlRigLegacyEditor> & InControlRigEditor,bool bCreateDefaultLayout=true)
```

[Разбор связанной реализации](symbols-0048.md#sym-47968)

<a id="sym-47979"></a>

## FControlRigLegacyEditorMode::RegisterTabFactories

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorMode.h, строка 25 · prototype

```
void FControlRigLegacyEditorMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-0048.md#sym-47969)

Комментарий исходника

```
FApplicationMode interface
```

<a id="sym-47980"></a>

## FModularRigLegacyEditorMode::FModularRigLegacyEditorMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorMode.h, строка 38 · prototype

```
FModularRigLegacyEditorMode::FModularRigLegacyEditorMode(const TSharedRef<FControlRigLegacyEditor> & InControlRigEditor)
```

[Разбор связанной реализации](symbols-0048.md#sym-47970)

<a id="sym-47981"></a>

## FModularRigLegacyEditorMode::RegisterTabFactories

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorMode.h, строка 41 · prototype

```
void FModularRigLegacyEditorMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-0048.md#sym-47971)

Комментарий исходника

```
FApplicationMode interface
```

<a id="sym-47982"></a>

## FModularRigLegacyEditorMode::PostActivateMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorMode.h, строка 44 · function

```
void FModularRigLegacyEditorMode::PostActivateMode()
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-47983"></a>

## FControlRigEditorMode::FControlRigEditorMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorMode.h, строка 51 · prototype

```
FControlRigEditorMode::FControlRigEditorMode(const TSharedRef<FControlRigEditor> & InControlRigEditor,bool bCreateDefaultLayout=true)
```

[Разбор связанной реализации](symbols-0048.md#sym-47973)

<a id="sym-47984"></a>

## FControlRigEditorMode::RegisterTabFactories

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorMode.h, строка 54 · prototype

```
void FControlRigEditorMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-0048.md#sym-47974)

Комментарий исходника

```
FApplicationMode interface
```

<a id="sym-47985"></a>

## FModularRigEditorMode::FModularRigEditorMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorMode.h, строка 63 · prototype

```
FModularRigEditorMode::FModularRigEditorMode(const TSharedRef<FControlRigEditor> & InControlRigEditor)
```

[Разбор связанной реализации](symbols-0048.md#sym-47975)

<a id="sym-47986"></a>

## FModularRigEditorMode::RegisterTabFactories

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorMode.h, строка 66 · prototype

```
void FModularRigEditorMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-0048.md#sym-47976)

Комментарий исходника

```
FApplicationMode interface
```

<a id="sym-47987"></a>

## FModularRigEditorMode::PostActivateMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigEditorMode.h, строка 69 · function

```
void FModularRigEditorMode::PostActivateMode()
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-47988"></a>

## FControlRigLegacyEditor::FControlRigLegacyEditor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.cpp, строка 14 · function

```
FControlRigLegacyEditor::FControlRigLegacyEditor()
```

AST · строки 14–19

```
15 Инициализирует — : IControlRigLegacyEditor() , FControlRigBaseEditor()
18 Записывает в LastEventQueue значение ConstructionEventQueue
```

<a id="sym-47989"></a>

## FControlRigLegacyEditor::~FControlRigLegacyEditor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.cpp, строка 21 · function

```
FControlRigLegacyEditor::~FControlRigLegacyEditor()
```

AST · строки 21–53

```
23 Объявляет — UControlRigBlueprint* RigBlueprint = GetControlRigBlueprint();
25 Если (RigBlueprint)
27   Вызывает UControlRigBlueprint::sCurrentlyOpenedRigBlueprints.Remove(RigBlueprint)
29   Вызывает RigBlueprint->OnHierarchyModified().RemoveAll(this)
30   Если (FControlRigEditMode* EditMode = GetEditMode())
32     Вызывает RigBlueprint->OnHierarchyModified().RemoveAll(EditMode)
33     Вызывает EditMode->OnEditorClosed()
36   Вызывает RigBlueprint->OnRigTypeChanged().RemoveAll(this)
37   Если (RigBlueprint->IsModularRig())
39     Вызывает RigBlueprint->GetModularRigController()->OnModified().RemoveAll(this)
40     Вызывает RigBlueprint->OnModularRigCompiled().RemoveAll(this)
42     Вызывает RigBlueprint->IRigVMEditorAssetInterface::OnSetObjectBeingDebugged().RemoveAll(&SchematicModel)
43     Вызывает RigBlueprint->OnHierarchyModified().RemoveAll(&SchematicModel)
44     Вызывает RigBlueprint->GetModularRigController()->OnModified().RemoveAll(&SchematicModel)
48 Если (PersonaToolkit.IsValid())
50   Объявляет — constexpr bool bSetPreviewMeshInAsset = false;
51   Вызывает PersonaToolkit->SetPreviewMesh(nullptr, bSetPreviewMeshInAsset)
```

<a id="sym-47990"></a>

## FControlRigLegacyEditor::CreateEditorMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.cpp, строка 55 · function

```
TSharedPtr<FApplicationMode> FControlRigLegacyEditor::CreateEditorMode()
```

AST · строки 55–64

```
57 Вызывает CreatePersonaToolKitIfRequired()
59 Если (IsModularRig())
61   Возвращает MakeShareable(new FModularRigLegacyEditorMode(SharedThis(this)))
63 Возвращает MakeShareable(new FControlRigLegacyEditorMode(SharedThis(this)))
```

<a id="sym-47991"></a>

## FControlRigLegacyEditor::IsSectionVisible

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.cpp, строка 66 · function

```
bool FControlRigLegacyEditor::IsSectionVisible(NodeSectionID::Type InSectionID) const
```

AST · строки 66–95

```
68 Если (!IControlRigLegacyEditor::IsSectionVisible(InSectionID))
70   Возвращает false
73 Если (const UControlRigBlueprint* RigBlueprint = GetControlRigBlueprint())
75   Если (IsModularRig())
77     Выбор ветви — switch (InSectionID)
79       Ветка NodeSectionID::GRAPH
81         Возвращает RigBlueprint->SupportsEventGraphs()
83       Ветка NodeSectionID::FUNCTION
85         Возвращает RigBlueprint->SupportsFunctions()
87       Ветка default
89         Выходит из ближайшего цикла или switch — break;
94 Возвращает true
```

<a id="sym-47992"></a>

## FControlRigLegacyEditor::NewDocument_IsVisibleForType

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.cpp, строка 97 · function

```
bool FControlRigLegacyEditor::NewDocument_IsVisibleForType(FBlueprintEditor::ECreatedDocumentType GraphType) const
```

AST · строки 97–127

```
99 Если (!IControlRigLegacyEditor::NewDocument_IsVisibleForType(GraphType))
101   Возвращает false
104 Если (const UControlRigBlueprint* RigBlueprint = GetControlRigBlueprint())
106   Если (IsModularRig())
108     Выбор ветви — switch(GraphType)
110       Ветка FBlueprintEditor::CGT_NewEventGraph
112         Возвращает RigBlueprint->SupportsEventGraphs()
114       Ветка FBlueprintEditor::CGT_NewFunctionGraph
116         Возвращает RigBlueprint->SupportsFunctions()
118       Ветка default
120         Выходит из ближайшего цикла или switch — break;
126 Возвращает true
```

<a id="sym-47993"></a>

## FControlRigLegacyEditor::InitToolMenuContext

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.cpp, строка 129 · function

```
void FControlRigLegacyEditor::InitToolMenuContext(FToolMenuContext & MenuContext)
```

AST · строки 129–140

```
131 Вызывает FRigVMLegacyEditor::InitToolMenuContext(MenuContext)
133 Если (FRigVMEditorAssetInterfacePtr RigVMAsset = GetRigVMAssetInterface())
135   Объявляет — UControlRigContextMenuContext* ContextObject = NewObject<UControlRigContextMenuContext>();
136   Вызывает ContextObject->Init(SharedThis(this))
138   Вызывает MenuContext.AddObject(ContextObject)
```

<a id="sym-47994"></a>

## FControlRigLegacyEditor::InitRigVMEditor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 17 · function

```
void FControlRigLegacyEditor::InitRigVMEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,FRigVMEditorAssetInterfacePtr InRigVMBlueprint)
```

Возвращает результат FControlRigBaseEditor::InitRigVMEditorImpl с аргументами Mode, InitToolkitHost, InRigVMBlueprint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает FControlRigBaseEditor::InitRigVMEditorImpl(Mode, InitToolkitHost, InRigVMBlueprint)
```

<a id="sym-47995"></a>

## FControlRigLegacyEditor::InitRigVMEditorSuper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 18 · function

```
void FControlRigLegacyEditor::InitRigVMEditorSuper(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,FRigVMEditorAssetInterfacePtr InRigVMBlueprint)
```

Возвращает результат IControlRigLegacyEditor::InitRigVMEditor с аргументами Mode, InitToolkitHost, InRigVMBlueprint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает IControlRigLegacyEditor::InitRigVMEditor(Mode, InitToolkitHost, InRigVMBlueprint)
```

<a id="sym-47996"></a>

## FControlRigLegacyEditor::GetEditorAppName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 20 · function

```
const FName FControlRigLegacyEditor::GetEditorAppName() const
```

Возвращает результат FControlRigBaseEditor::GetEditorAppNameImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает FControlRigBaseEditor::GetEditorAppNameImpl()
```

<a id="sym-47997"></a>

## FControlRigLegacyEditor::GetEditorModeName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 21 · function

```
const FName FControlRigLegacyEditor::GetEditorModeName() const
```

Возвращает результат FControlRigBaseEditor::GetEditorModeNameImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает FControlRigBaseEditor::GetEditorModeNameImpl()
```

<a id="sym-47998"></a>

## FControlRigLegacyEditor::CreateEditorMode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 22 · prototype

```
TSharedPtr<FApplicationMode> FControlRigLegacyEditor::CreateEditorMode()
```

[Разбор связанной реализации](symbols-0048.md#sym-47990)

<a id="sym-47999"></a>

## FControlRigLegacyEditor::GetDefaultTabIcon

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 23 · function

```
const FSlateBrush * FControlRigLegacyEditor::GetDefaultTabIcon() const
```

Возвращает результат FControlRigBaseEditor::GetDefaultTabIconImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает FControlRigBaseEditor::GetDefaultTabIconImpl()
```

<a id="sym-48000"></a>

## FControlRigLegacyEditor::FControlRigLegacyEditor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ControlRigLegacyEditor.h, строка 26 · prototype

```
FControlRigLegacyEditor::FControlRigLegacyEditor()
```

[Разбор связанной реализации](symbols-0048.md#sym-47988)

