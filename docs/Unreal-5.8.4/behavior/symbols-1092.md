# Записи 1091001–1092000

[По модулям](README.md) · [Предыдущий том](symbols-1091.md) · [Следующий том](symbols-1093.md)

<a id="sym-1091001"></a>

## SSequencerEntityComponentSystemDebugSlot::GetEntityIDText

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.cpp, строка 427 · function

```
FText SSequencerEntityComponentSystemDebugSlot::GetEntityIDText() const
```

AST · строки 427–437

```
429 Если (CachedEntityID.IsValid())
431   Возвращает FText::Format(LOCTEXT("DebugEntityID", "Entity ID:{0}"), CachedEntityID.AsIndex())
433 Иначе
435   Возвращает FText(LOCTEXT("DebugEntityID_None", "(No EntityID)"))
```

<a id="sym-1091002"></a>

## SSequencerEntityComponentSystemDebugVisualizer::Construct

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.cpp, строка 439 · function

```
void SSequencerEntityComponentSystemDebugVisualizer::Construct(const FArguments & InArgs,TSharedRef<FSequencer> InSequencer)
```

AST · строки 439–448

```
441 Записывает в WeakSequencer значение InSequencer
443 Вызывает SetClipping(EWidgetClipping::ClipToBounds)
445 Записывает в ViewRange значение InArgs._ViewRange
447 Вызывает Refresh()
```

<a id="sym-1091003"></a>

## SSequencerEntityComponentSystemDebugVisualizer::Refresh

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.cpp, строка 450 · function

```
void SSequencerEntityComponentSystemDebugVisualizer::Refresh()
```

AST · строки 450–456

```
452 Если (!DoRefresh())
454   Вызывает Children.Empty()
```

<a id="sym-1091004"></a>

## SSequencerEntityComponentSystemDebugVisualizer::DoRefresh

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.cpp, строка 458 · function

```
bool SSequencerEntityComponentSystemDebugVisualizer::DoRefresh()
```

AST · строки 458–533

```
460 Объявляет — using namespace UE::MovieScene;
461 Объявляет — using namespace UE::Sequencer;
463 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
464 Если (!Sequencer.IsValid())
466   Возвращает false
469 Объявляет — UMovieSceneSequence* ActiveSequence = Sequencer->GetFocusedMovieSceneSequence();
470 Если (!ActiveSequence)
472   Возвращает false
475 Объявляет — const FMovieSceneRootEvaluationTemplateInstance& RootEvalInstance = Sequencer->GetEvaluationTemplate();
476 Объявляет — UMovieSceneCompiledDataManager* CompiledDataManager = RootEvalInstance.GetCompiledDataManager();
477 Если (!CompiledDataManager)
479   Возвращает false
482 Объявляет — FMovieSceneCompiledDataID CompiledDataID = CompiledDataManager->GetDataID(ActiveSequence);
483 Объявляет — UMovieScene* ActiveMovieScene = ActiveSequence->GetMovieScene();
484 Если (!ActiveMovieScene)
486   Возвращает false
489 Записывает в CachedSelectionSerialNumber значение Sequencer->GetViewModel()->GetSelection()->GetSerialNumber()
490 Записывает в CachedSignature значение CompiledDataManager->GetEntryRef(CompiledDataID).CompiledSignature
492 Объявляет — const FFrameRate SequenceResolution = ActiveMovieScene->GetTickResolution();
494 Объявляет — TMap<const UMovieSceneSection*, TSharedRef<SSequencerEntityComponentSystemDebugSlot>> SectionToWidget;
495 Цикл — for (int32 WidgetIndex = 0; WidgetIndex < Children.Num(); ++WidgetIndex)
497   Объявляет — const TSharedRef<SSequencerEntityComponentSystemDebugSlot>& Child = Children[WidgetIndex];
498   Вызывает SectionToWidget.Add(Child->GetSection(), Child)
501 Перебор — for (TViewModelPtr<FSectionModel> SectionModel : Sequencer->GetViewModel()->GetSelection()->TrackArea.Filter<FSectionModel>())
503   Объявляет — UMovieSceneSection* Section = SectionModel->GetSection();
504   Если (Section != nullptr)
506     Объявляет — TSharedRef<SSequencerEntityComponentSystemDebugSlot>* ExistingChild = SectionToWidget.Find(Section);
507     Если (ExistingChild == nullptr)
510       Объявляет — const TRange<FFrameNumber> Range = Section->GetRange();
512       Вызывает Children.Add( SNew(SSequencerEntityComponentSystemDebugSlot, WeakSequencer, Section) .Visibility(this, &SSequencerEntityComponentSystemDebugVisualizer::GetSegmentVisibility, Range / SequenceResolution) )
517     Иначе
520       Вызывает SectionToWidget.Remove(Section)
521       Вызывает ExistingChild->Get().Refresh()
527 Перебор — for (auto It : SectionToWidget)
529   Вызывает Children.Remove(It.Value)
532 Возвращает true
```

<a id="sym-1091005"></a>

## SSequencerEntityComponentSystemDebugVisualizer::ComputeDesiredSize

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.cpp, строка 535 · function

```
FVector2D SSequencerEntityComponentSystemDebugVisualizer::ComputeDesiredSize(float) const
```

AST · строки 535–545

```
538 Объявляет — float Height = 0.f;
539 Цикл — for (int32 WidgetIndex = 0; WidgetIndex < Children.Num(); ++WidgetIndex)
541   Объявляет — const TSharedRef<SSequencerEntityComponentSystemDebugSlot>& Child = Children[WidgetIndex];
542   Записывает в Height значение FMath::Max(Height, Child->GetDesiredSize().Y)
544 Возвращает FVector2D(100, Height)
```

<a id="sym-1091006"></a>

## SSequencerEntityComponentSystemDebugVisualizer::GetSegmentGeometry

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.cpp, строка 547 · function

```
FGeometry SSequencerEntityComponentSystemDebugVisualizer::GetSegmentGeometry(const FGeometry & AllottedGeometry,const SSequencerEntityComponentSystemDebugSlot & Slot,const FTimeToPixel & TimeToPixelConverter) const
```

AST · строки 547–561

```
549 Объявляет — const TRange<FFrameNumber> SegmentRange = Slot.GetSection()->GetRange();
551 Объявляет — float PixelStartX = SegmentRange.GetLowerBound().IsOpen() ? 0.f : TimeToPixelConverter.FrameToPixel(UE::MovieScene::DiscreteInclusiveLower(SegmentRange));
552 Объявляет — float PixelEndX = SegmentRange.GetUpperBound().IsOpen() ? AllottedGeometry.GetLocalSize().X : TimeToPixelConverter.FrameToPixel(UE::MovieScene::DiscreteExclusiveUpper(SegmentRange));
554 Объявляет — const float MinSectionWidth = 0.f;
555 Объявляет — float SectionLength = FMath::Max(MinSectionWidth, PixelEndX - PixelStartX);
557 Возвращает AllottedGeometry.MakeChild( FVector2D(SectionLength, FMath::Max(Slot.GetDesiredSize().Y, 20.f)), FSlateLayoutTransform(FVector2D(PixelStartX, 0)) )
```

<a id="sym-1091007"></a>

## SSequencerEntityComponentSystemDebugVisualizer::GetSegmentVisibility

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.cpp, строка 563 · function

```
EVisibility SSequencerEntityComponentSystemDebugVisualizer::GetSegmentVisibility(TRange<double> Range) const
```

AST · строки 563–566

```
565 Возвращает ViewRange.Get().Overlaps(Range) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1091008"></a>

## SSequencerEntityComponentSystemDebugVisualizer::Tick

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.cpp, строка 568 · function

```
void SSequencerEntityComponentSystemDebugVisualizer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 568–600

```
570 Вызывает SPanel::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
572 Объявляет — bool bSignatureChanged = false;
573 Объявляет — bool bSelectionChanged = false;
575 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
576 Если (Sequencer.IsValid())
578   Записывает в bSelectionChanged значение CachedSelectionSerialNumber != Sequencer->GetViewModel()->GetSelection()->GetSerialNumber()
580   Объявляет — UMovieSceneSequence* ActiveSequence = Sequencer->GetFocusedMovieSceneSequence();
581   Если (ActiveSequence != nullptr)
583     Объявляет — const FMovieSceneRootEvaluationTemplateInstance& RootEvalInstance = Sequencer->GetEvaluationTemplate();
584     Объявляет — UMovieSceneCompiledDataManager* CompiledDataManager = RootEvalInstance.GetCompiledDataManager();
585     Если (CompiledDataManager != nullptr)
587       Объявляет — FMovieSceneCompiledDataID CompiledDataID = CompiledDataManager->GetDataID(ActiveSequence);
588       Если (CompiledDataManager->GetEntryRef(CompiledDataID).CompiledSignature != CachedSignature)
590         Записывает в bSignatureChanged значение true
596 Если (bSignatureChanged || bSelectionChanged)
598   Вызывает Refresh()
```

<a id="sym-1091009"></a>

## SSequencerEntityComponentSystemDebugVisualizer::OnArrangeChildren

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.cpp, строка 602 · function

```
void SSequencerEntityComponentSystemDebugVisualizer::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 602–633

```
604 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
605 Объявляет — const UMovieSceneSequence* ActiveSequence = Sequencer.IsValid() ? Sequencer->GetFocusedMovieSceneSequence() : nullptr;
606 Если (!ActiveSequence)
608   Завершает вызов без значения
611 Объявляет — const FTimeToPixel TimeToPixelConverter = FTimeToPixel( AllottedGeometry, ViewRange.Get(), ActiveSequence->GetMovieScene()->GetTickResolution());
616 Цикл — for (int32 WidgetIndex = 0; WidgetIndex < Children.Num(); ++WidgetIndex)
618   Объявляет — const TSharedRef<SSequencerEntityComponentSystemDebugSlot>& Child = Children[WidgetIndex];
620   Объявляет — EVisibility WidgetVisibility = Child->GetVisibility();
621   Если (ArrangedChildren.Accepts(WidgetVisibility))
623     Объявляет — FGeometry SegmentGeometry = GetSegmentGeometry(AllottedGeometry, *Child, TimeToPixelConverter);
624     Если (SegmentGeometry.GetLocalSize().X >= 1)
626       Вызывает ArrangedChildren.AddWidget( WidgetVisibility, AllottedGeometry.MakeChild(Child, FVector2D(SegmentGeometry.Position), SegmentGeometry.GetLocalSize()) )
```

<a id="sym-1091010"></a>

## SSequencerDebugVisualizer::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.h, строка 35 · function

```
SSequencerDebugVisualizer::SLATE_BEGIN_ARGS(SSequencerDebugVisualizer)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1091011"></a>

## SSequencerDebugVisualizer::SLATE_ATTRIBUTE

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.h, строка 36 · function

```
SSequencerDebugVisualizer::SLATE_ATTRIBUTE(TRange<double>,ViewRange)
```

Границы Ctags · строки 36–39

```
39 Пустое тело функции.
```

<a id="sym-1091012"></a>

## SSequencerDebugVisualizer::Construct

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.h, строка 41 · prototype

```
void SSequencerDebugVisualizer::Construct(const FArguments & InArgs,TSharedRef<FSequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090985)

<a id="sym-1091013"></a>

## SSequencerEvaluationTemplateDebugSlot::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.h, строка 46 · function

```
SSequencerEvaluationTemplateDebugSlot::SLATE_BEGIN_ARGS(SSequencerEvaluationTemplateDebugSlot)
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1091014"></a>

## SSequencerEvaluationTemplateDebugSlot::SLATE_DEFAULT_SLOT

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.h, строка 47 · function

```
SSequencerEvaluationTemplateDebugSlot::SLATE_DEFAULT_SLOT(FArguments,Content)
```

Границы Ctags · строки 47–58

```
52 Записывает в SegmentIndex значение InSegmentIndex
54 Операция — ChildSlot [ InArgs._Content.Widget ]
```

<a id="sym-1091015"></a>

## SSequencerEvaluationTemplateDebugSlot::GetSegmentIndex

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.h, строка 60 · function

```
int32 SSequencerEvaluationTemplateDebugSlot::GetSegmentIndex() const
```

AST · строки 60–60

```
60 Возвращает SegmentIndex
```

<a id="sym-1091016"></a>

## SSequencerEvaluationTemplateDebugVisualizer::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.h, строка 72 · function

```
SSequencerEvaluationTemplateDebugVisualizer::SLATE_BEGIN_ARGS(SSequencerEvaluationTemplateDebugVisualizer)
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-1091017"></a>

## SSequencerEvaluationTemplateDebugVisualizer::SLATE_ATTRIBUTE

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.h, строка 73 · function

```
SSequencerEvaluationTemplateDebugVisualizer::SLATE_ATTRIBUTE(TRange<double>,ViewRange)
```

Границы Ctags · строки 73–78

```
78 Пустое тело функции.
```

<a id="sym-1091018"></a>

## SSequencerEvaluationTemplateDebugVisualizer::Construct

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.h, строка 80 · prototype

```
void SSequencerEvaluationTemplateDebugVisualizer::Construct(const FArguments & InArgs,TSharedRef<FSequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090986)

<a id="sym-1091019"></a>

## SSequencerEvaluationTemplateDebugVisualizer::OnArrangeChildren

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.h, строка 84 · prototype

```
void SSequencerEvaluationTemplateDebugVisualizer::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090994)

Комментарий исходника

```
SPanel Interface
```

<a id="sym-1091020"></a>

## SSequencerEvaluationTemplateDebugVisualizer::Tick

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.h, строка 85 · prototype

```
void SSequencerEvaluationTemplateDebugVisualizer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1091.md#sym-1090993)

<a id="sym-1091021"></a>

## SSequencerEvaluationTemplateDebugVisualizer::ComputeDesiredSize

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.h, строка 86 · prototype

```
FVector2D SSequencerEvaluationTemplateDebugVisualizer::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090989)

<a id="sym-1091022"></a>

## SSequencerEvaluationTemplateDebugVisualizer::GetChildren

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.h, строка 87 · function

```
FChildren * SSequencerEvaluationTemplateDebugVisualizer::GetChildren()
```

Применяет унарный оператор & к Children и возвращает результат.

AST · строки 87–87

```
87 Возвращает &Children
```

<a id="sym-1091023"></a>

## SSequencerEvaluationTemplateDebugVisualizer::RequestRefresh

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.h, строка 90 · prototype

```
void SSequencerEvaluationTemplateDebugVisualizer::RequestRefresh()
```

Реализация для этой записи пока не установлена.

<a id="sym-1091024"></a>

## SSequencerEvaluationTemplateDebugVisualizer::Refresh

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.h, строка 91 · prototype

```
void SSequencerEvaluationTemplateDebugVisualizer::Refresh()
```

[Разбор связанной реализации](symbols-1091.md#sym-1090988)

<a id="sym-1091025"></a>

## SSequencerEvaluationTemplateDebugVisualizer::GetSegmentGeometry

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.h, строка 92 · prototype

```
FGeometry SSequencerEvaluationTemplateDebugVisualizer::GetSegmentGeometry(const FGeometry & AllottedGeometry,const SSequencerEvaluationTemplateDebugSlot & Slot,const FTimeToPixel & TimeToPixelConverter) const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090990)

<a id="sym-1091026"></a>

## SSequencerEvaluationTemplateDebugVisualizer::GetSegmentVisibility

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.h, строка 93 · prototype

```
EVisibility SSequencerEvaluationTemplateDebugVisualizer::GetSegmentVisibility(TRange<double> Range) const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090991)

<a id="sym-1091027"></a>

## SSequencerEvaluationTemplateDebugVisualizer::GetTooltipForSegment

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.h, строка 94 · prototype

```
TSharedRef<SWidget> SSequencerEvaluationTemplateDebugVisualizer::GetTooltipForSegment(int32 SegmentIndex) const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090992)

<a id="sym-1091028"></a>

## SSequencerEvaluationTemplateDebugVisualizer::OnSequenceActivated

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.h, строка 95 · prototype

```
void SSequencerEvaluationTemplateDebugVisualizer::OnSequenceActivated(FMovieSceneSequenceIDRef)
```

Реализация для этой записи пока не установлена.

<a id="sym-1091029"></a>

## SSequencerEvaluationTemplateDebugVisualizer::GetEvaluationField

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.h, строка 96 · prototype

```
const FMovieSceneEvaluationField * SSequencerEvaluationTemplateDebugVisualizer::GetEvaluationField() const
```

[Разбор связанной реализации](symbols-1091.md#sym-1090987)

<a id="sym-1091030"></a>

## SSequencerEntityComponentSystemDebugSlot::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.h, строка 110 · function

```
SSequencerEntityComponentSystemDebugSlot::SLATE_BEGIN_ARGS(SSequencerEntityComponentSystemDebugSlot)
```

AST · строки 110–110

```
110 Пустое тело функции.
```

<a id="sym-1091031"></a>

## SSequencerEntityComponentSystemDebugSlot::SLATE_DEFAULT_SLOT

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.h, строка 111 · prototype

```
SSequencerEntityComponentSystemDebugSlot::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-1091032"></a>

## SSequencerEntityComponentSystemDebugSlot::Refresh

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.h, строка 116 · prototype

```
void SSequencerEntityComponentSystemDebugSlot::Refresh()
```

[Разбор связанной реализации](symbols-1091.md#sym-1091000)

<a id="sym-1091033"></a>

## SSequencerEntityComponentSystemDebugSlot::GetSection

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.h, строка 117 · function

```
const UMovieSceneSection * SSequencerEntityComponentSystemDebugSlot::GetSection() const
```

AST · строки 117–117

```
117 Возвращает Section
```

<a id="sym-1091034"></a>

## SSequencerEntityComponentSystemDebugSlot::GetEntityIDText

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.h, строка 120 · prototype

```
FText SSequencerEntityComponentSystemDebugSlot::GetEntityIDText() const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091001)

<a id="sym-1091035"></a>

## SSequencerEntityComponentSystemDebugVisualizer::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.h, строка 135 · function

```
SSequencerEntityComponentSystemDebugVisualizer::SLATE_BEGIN_ARGS(SSequencerEntityComponentSystemDebugVisualizer)
```

AST · строки 135–135

```
135 Пустое тело функции.
```

<a id="sym-1091036"></a>

## SSequencerEntityComponentSystemDebugVisualizer::SLATE_ATTRIBUTE

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.h, строка 136 · function

```
SSequencerEntityComponentSystemDebugVisualizer::SLATE_ATTRIBUTE(TRange<double>,ViewRange)
```

Границы Ctags · строки 136–141

```
141 Пустое тело функции.
```

<a id="sym-1091037"></a>

## SSequencerEntityComponentSystemDebugVisualizer::Construct

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.h, строка 143 · prototype

```
void SSequencerEntityComponentSystemDebugVisualizer::Construct(const FArguments & InArgs,TSharedRef<FSequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091002)

<a id="sym-1091038"></a>

## SSequencerEntityComponentSystemDebugVisualizer::OnArrangeChildren

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.h, строка 147 · prototype

```
void SSequencerEntityComponentSystemDebugVisualizer::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091009)

Комментарий исходника

```
SPanel Interface
```

<a id="sym-1091039"></a>

## SSequencerEntityComponentSystemDebugVisualizer::Tick

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.h, строка 148 · prototype

```
void SSequencerEntityComponentSystemDebugVisualizer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091008)

<a id="sym-1091040"></a>

## SSequencerEntityComponentSystemDebugVisualizer::ComputeDesiredSize

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.h, строка 149 · prototype

```
FVector2D SSequencerEntityComponentSystemDebugVisualizer::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091005)

<a id="sym-1091041"></a>

## SSequencerEntityComponentSystemDebugVisualizer::GetChildren

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.h, строка 150 · function

```
FChildren * SSequencerEntityComponentSystemDebugVisualizer::GetChildren()
```

Применяет унарный оператор & к Children и возвращает результат.

AST · строки 150–150

```
150 Возвращает &Children
```

<a id="sym-1091042"></a>

## SSequencerEntityComponentSystemDebugVisualizer::GetSegmentGeometry

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.h, строка 152 · prototype

```
FGeometry SSequencerEntityComponentSystemDebugVisualizer::GetSegmentGeometry(const FGeometry & AllottedGeometry,const SSequencerEntityComponentSystemDebugSlot & Slot,const FTimeToPixel & TimeToPixelConverter) const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091006)

<a id="sym-1091043"></a>

## SSequencerEntityComponentSystemDebugVisualizer::GetSegmentVisibility

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.h, строка 153 · prototype

```
EVisibility SSequencerEntityComponentSystemDebugVisualizer::GetSegmentVisibility(TRange<double> Range) const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091007)

<a id="sym-1091044"></a>

## SSequencerEntityComponentSystemDebugVisualizer::Refresh

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.h, строка 156 · prototype

```
void SSequencerEntityComponentSystemDebugVisualizer::Refresh()
```

[Разбор связанной реализации](symbols-1092.md#sym-1091003)

<a id="sym-1091045"></a>

## SSequencerEntityComponentSystemDebugVisualizer::DoRefresh

Source/Editor/Sequencer/Private/SSequencerDebugVisualizer.h, строка 157 · prototype

```
bool SSequencerEntityComponentSystemDebugVisualizer::DoRefresh()
```

[Разбор связанной реализации](symbols-1092.md#sym-1091004)

<a id="sym-1091046"></a>

## FSequencerNodeGroupTreeNode::FSequencerNodeGroupTreeNode

Source/Editor/Sequencer/Private/SSequencerGroupManager.cpp, строка 47 · function

```
FSequencerNodeGroupTreeNode::FSequencerNodeGroupTreeNode(const FText & InDisplayText)
```

AST · строки 47–50

```
48 Инициализирует — : DisplayText(InDisplayText)
49 Пустое тело функции.
```

<a id="sym-1091047"></a>

## FSequencerNodeGroupTreeNode::~FSequencerNodeGroupTreeNode

Source/Editor/Sequencer/Private/SSequencerGroupManager.cpp, строка 51 · function

```
FSequencerNodeGroupTreeNode::~FSequencerNodeGroupTreeNode()
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-1091048"></a>

## FSequencerNodeGroupTreeNode::GetType

Source/Editor/Sequencer/Private/SSequencerGroupManager.cpp, строка 53 · function

```
Type FSequencerNodeGroupTreeNode::GetType() const
```

AST · строки 53–53

```
53 Возвращает BaseNode
```

<a id="sym-1091049"></a>

## FSequencerGroupItemNode::FSequencerGroupItemNode

Source/Editor/Sequencer/Private/SSequencerGroupManager.cpp, строка 62 · function

```
FSequencerGroupItemNode::FSequencerGroupItemNode(const FText & InDisplayText,const FString & InPath,TSharedPtr<FSequencerNodeGroupNode> InGroup)
```

AST · строки 62–65

```
63 Инициализирует — : FSequencerNodeGroupTreeNode(InDisplayText), Path(InPath), Group(InGroup)
64 Пустое тело функции.
```

<a id="sym-1091050"></a>

## FSequencerGroupItemNode::~FSequencerGroupItemNode

Source/Editor/Sequencer/Private/SSequencerGroupManager.cpp, строка 66 · function

```
FSequencerGroupItemNode::~FSequencerGroupItemNode()
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-1091051"></a>

## FSequencerGroupItemNode::GetType

Source/Editor/Sequencer/Private/SSequencerGroupManager.cpp, строка 68 · function

```
Type FSequencerGroupItemNode::GetType() const
```

AST · строки 68–68

```
68 Возвращает ItemNode
```

<a id="sym-1091052"></a>

## FSequencerNodeGroupNode::FSequencerNodeGroupNode

Source/Editor/Sequencer/Private/SSequencerGroupManager.cpp, строка 76 · function

```
FSequencerNodeGroupNode::FSequencerNodeGroupNode(const FText & InDisplayText,UMovieSceneNodeGroup * InGroup,TWeakPtr<SSequencerGroupManager> InGroupManager)
```

AST · строки 76–79

```
77 Инициализирует — : FSequencerNodeGroupTreeNode(InDisplayText), WeakGroupManager(InGroupManager), Group(InGroup)
78 Пустое тело функции.
```

<a id="sym-1091053"></a>

## FSequencerNodeGroupNode::~FSequencerNodeGroupNode

Source/Editor/Sequencer/Private/SSequencerGroupManager.cpp, строка 81 · function

```
FSequencerNodeGroupNode::~FSequencerNodeGroupNode()
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-1091054"></a>

## FSequencerNodeGroupNode::GetType

Source/Editor/Sequencer/Private/SSequencerGroupManager.cpp, строка 83 · function

```
Type FSequencerNodeGroupNode::GetType() const
```

AST · строки 83–83

```
83 Возвращает GroupNode
```

<a id="sym-1091055"></a>

## FSequencerNodeGroupNode::OnEnableFilterClicked

Source/Editor/Sequencer/Private/SSequencerGroupManager.cpp, строка 85 · function

```
FReply FSequencerNodeGroupNode::OnEnableFilterClicked()
```

AST · строки 85–92

```
87 Если (IsValid(Group))
89   Вызывает Group->SetEnableFilter(!Group->GetEnableFilter())
91 Возвращает FReply::Handled()
```

<a id="sym-1091056"></a>

## FSequencerNodeGroupNode::IsFilterEnabled

Source/Editor/Sequencer/Private/SSequencerGroupManager.cpp, строка 94 · function

```
bool FSequencerNodeGroupNode::IsFilterEnabled() const
```

Возвращает результат Group->GetEnableFilter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает Group->GetEnableFilter()
```

<a id="sym-1091057"></a>

## FSequencerNodeGroupNode::VerifyNodeTextChanged

Source/Editor/Sequencer/Private/SSequencerGroupManager.cpp, строка 99 · function

```
bool FSequencerNodeGroupNode::VerifyNodeTextChanged(const FText & NewLabel,FText & OutErrorMessage)
```

AST · строки 99–102

```
101 Возвращает !NewLabel.IsEmptyOrWhitespace()
```

<a id="sym-1091058"></a>

## FSequencerNodeGroupNode::HandleNodeLabelTextCommitted

Source/Editor/Sequencer/Private/SSequencerGroupManager.cpp, строка 104 · function

```
void FSequencerNodeGroupNode::HandleNodeLabelTextCommitted(const FText & NewLabel,ETextCommit::Type CommitType)
```

AST · строки 104–114

```
106 Объявляет — TSharedPtr<SSequencerGroupManager> GroupManager = WeakGroupManager.Pin();
107 Объявляет — UMovieScene* MovieScene = GroupManager ? GroupManager->GetMovieScene() : nullptr;
108 Если (MovieScene)
110   Объявляет — const FScopedTransaction Transaction(LOCTEXT("RenameGroupTransaction", "Rename Group"));
112   Вызывает Group->SetName(FName(*FText::TrimPrecedingAndTrailing(NewLabel).ToString()))
```

<a id="sym-1091059"></a>

## FSequencerNodeGroupNode::OnRenameRequested

Source/Editor/Sequencer/Private/SSequencerGroupManager.cpp, строка 116 · function

```
void FSequencerNodeGroupNode::OnRenameRequested()
```

AST · строки 116–122

```
118 Если (InlineEditableTextBlock)
120   Вызывает InlineEditableTextBlock->EnterEditingMode()
```

<a id="sym-1091060"></a>

## SSequencerGroupNodeRow::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/SSequencerGroupManager.cpp, строка 131 · function

```
SSequencerGroupNodeRow::SLATE_BEGIN_ARGS(SSequencerGroupNodeRow)
```

AST · строки 131–131

```
131 Пустое тело функции.
```

<a id="sym-1091061"></a>

## SSequencerGroupNodeRow::Construct

Source/Editor/Sequencer/Private/SSequencerGroupManager.cpp, строка 136 · function

```
void SSequencerGroupNodeRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,TWeakPtr<FSequencerNodeGroupTreeNode> InWeakSequencerGroupTreeNode,TWeakPtr<SSequencerGroupManager> InWeakSequencerGroupManager)
```

AST · строки 136–245

```
138 Записывает в WeakSequencerGroupManager значение InWeakSequencerGroupManager
139 Записывает в WeakSequencerGroupTreeNode значение InWeakSequencerGroupTreeNode
141 Вызывает STableRow<TSharedPtr<FSequencerNodeGroupTreeNode>>::ConstructInternal(STableRow::FArguments() .Padding(5.f) .OnCanAcceptDrop(this, &SSequencerGroupNodeRow::OnCanAcceptDrop) .OnAcceptDrop(this, &SSequencerGroupNodeRow::OnAcceptDrop) , InOwnerTableView)
147 Объявляет — TSharedPtr<FSequencerNodeGroupTreeNode> SequencerGroupTreeNode = WeakSequencerGroupTreeNode.Pin();
149 Если (!SequencerGroupTreeNode)
151   Завершает вызов без значения
154 Объявляет — TSharedPtr<SSequencerGroupManager> SequencerGroupManager = WeakSequencerGroupManager.Pin();
156 Объявляет — const FSlateBrush* IconBrush = SequencerGroupManager ? SequencerGroupManager->GetIconBrush(SequencerGroupTreeNode) : nullptr;
158 Если (SequencerGroupTreeNode)
160   Если (SequencerGroupTreeNode->GetType() == FSequencerNodeGroupTreeNode::Type::ItemNode)
162     Объявляет — TSharedPtr<FSequencerGroupItemNode> SequencerGroupItemNode = StaticCastSharedPtr<FSequencerGroupItemNode>(SequencerGroupTreeNode);
163     Операция — this->ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SExpanderArrow, SharedThis(this)) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(5.f, 0.f, 5.f, 0.f)) .AutoWidth() [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SImage) .Image(IconBrush ? IconBrush : FCoreStyle::Get().GetDefaultBrush()) .ColorAndOpacity(IconBrush ? FLinearColor::White : FLinearColor::Transparent) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(SequencerGroupTreeNode->DisplayText) .ToolTipText(FText::FromString(SequencerGroupItemNode->Path)) ] ]
196   Иначе
196     Если (SequencerGroupTreeNode->GetType() == FSequencerNodeGroupTreeNode::Type::GroupNode)
198       Объявляет — TSharedPtr<FSequencerNodeGroupNode> NodeGroupNode = StaticCastSharedPtr<FSequencerNodeGroupNode>(SequencerGroupTreeNode);
200       Операция — this->ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SExpanderArrow, SharedThis(this)) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(5.f, 0.f, 5.f, 0.f)) .AutoWidth() [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SButton) .OnClicked(FOnClicked::CreateSP(NodeGroupNode.ToSharedRef(), &FSequencerNodeGroupNode::OnEnableFilterClicked)) .ButtonStyle( FAppStyle::Get(), "NoBorder" ) .Content() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "GenericFilters.TextStyle") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.11")) .Text(FEditorFontGlyphs::Filter) .ColorAndOpacity(NodeGroupNode->Group->GetEnableFilter() ? FLinearColor::White : FLinearColor(0.66f, 0.66f, 0.66f, 0.66f)) ] ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SAssignNew(NodeGroupNode->InlineEditableTextBlock, SInlineEditableTextBlock) .OnVerifyTextChanged(NodeGroupNode.ToSharedRef(), &FSequencerNodeGroupNode::VerifyNodeTextChanged) .OnTextCommitted(NodeGroupNode.ToSharedRef(), &FSequencerNodeGroupNode::HandleNodeLabelTextCommitted) .Text(NodeGroupNode->DisplayText) .Clipping(EWidgetClipping::ClipToBounds) ] ]
```

<a id="sym-1091062"></a>

## SSequencerGroupNodeRow::OnCanAcceptDrop

Source/Editor/Sequencer/Private/SSequencerGroupManager.cpp, строка 249 · function

```
TOptional<EItemDropZone> SSequencerGroupNodeRow::OnCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone InItemDropZone,TSharedPtr<FSequencerNodeGroupTreeNode> SequencerGroupTreeNode)
```

AST · строки 249–272

```
251 Объявляет — using namespace UE::Sequencer;
253 Объявляет — TSharedPtr<FSequencerOutlinerDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FSequencerOutlinerDragDropOp>();
254 Если (DragDropOp.IsValid())
256   Вызывает DragDropOp->ResetToDefaultToolTip()
258   Объявляет — TOptional<EItemDropZone> AllowedDropZone;
259   Если (SequencerGroupTreeNode->GetType() == FSequencerNodeGroupTreeNode::Type::GroupNode)
261     Записывает в AllowedDropZone значение EItemDropZone::OntoItem
262     Записывает в DragDropOp->CurrentHoverText значение FText::Format(LOCTEXT("DragDropAddItemsFormat", "Add {0} item(s)"), FText::AsNumber(DragDropOp->GetDraggedViewModels().Num()))
265   Если (AllowedDropZone.IsSet() == false)
267     Записывает в DragDropOp->CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"))
269   Возвращает AllowedDropZone
271 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-1091063"></a>

## SSequencerGroupNodeRow::OnAcceptDrop

Source/Editor/Sequencer/Private/SSequencerGroupManager.cpp, строка 274 · function

```
FReply SSequencerGroupNodeRow::OnAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone InItemDropZone,TSharedPtr<FSequencerNodeGroupTreeNode> SequencerGroupTreeNode)
```

AST · строки 274–295

```
276 Объявляет — using namespace UE::Sequencer;
278 Объявляет — TSharedPtr<FSequencerOutlinerDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FSequencerOutlinerDragDropOp>();
279 Если (DragDropOp.IsValid())
281   Объявляет — TSharedPtr<SSequencerGroupManager> SequencerGroupManager = WeakSequencerGroupManager.Pin();
282   Объявляет — TSharedPtr<FSequencer> Sequencer = SequencerGroupManager ? SequencerGroupManager->GetSequencer() : nullptr;
283   Если (Sequencer.IsValid())
285     Если (SequencerGroupTreeNode->GetType() == FSequencerNodeGroupTreeNode::Type::GroupNode)
287       Объявляет — TSharedPtr<FSequencerNodeGroupNode> NodeGroupNode = StaticCastSharedPtr<FSequencerNodeGroupNode>(SequencerGroupTreeNode);
288       Вызывает Sequencer->AddNodesToExistingNodeGroup(DragDropOp->GetDraggedViewModels(), NodeGroupNode->Group)
290       Возвращает FReply::Handled()
294 Возвращает FReply::Unhandled()
```

<a id="sym-1091064"></a>

## SSequencerGroupManager::GetMovieScene

Source/Editor/Sequencer/Private/SSequencerGroupManager.cpp, строка 301 · function

```
UMovieScene * SSequencerGroupManager::GetMovieScene() const
```

AST · строки 301–308

```
303 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
304 Объявляет — UMovieSceneSequence* Sequence = Sequencer ? Sequencer->GetFocusedMovieSceneSequence() : nullptr;
305 Объявляет — UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
307 Возвращает MovieScene
```

<a id="sym-1091065"></a>

## SSequencerGroupManager::Construct

Source/Editor/Sequencer/Private/SSequencerGroupManager.cpp, строка 310 · function

```
void SSequencerGroupManager::Construct(const FArguments & InArgs,TWeakPtr<FSequencer> InWeakSequencer)
```

AST · строки 310–357

```
312 Записывает в WeakSequencer значение InWeakSequencer
314 Объявляет — UMovieScene* MovieScene = GetMovieScene();
316 Если (!ensure(MovieScene))
318   Завершает вызов без значения
321 Объявляет — TWeakPtr<SSequencerGroupManager> WeakTabManager = SharedThis(this);
322 Объявляет — auto HandleGenerateRow = [WeakTabManager](TSharedPtr<FSequencerNodeGroupTreeNode> InNode, const TSharedRef<STableViewBase>& InOwnerTableView) -> TSharedRef<ITableRow> { return SNew(SSequencerGroupNodeRow, InOwnerTableView, InNode, WeakTabManager); };
327 Объявляет — auto HandleGetChildren = [](TSharedPtr<FSequencerNodeGroupTreeNode> InParent, TArray<TSharedPtr<FSequencerNodeGroupTreeNode>>& OutChildren) { OutChildren.Append(InParent->Children); };
332 Записывает в TreeView значение SNew(STreeView<TSharedPtr<FSequencerNodeGroupTreeNode>>) .OnGenerateRow_Lambda(HandleGenerateRow) .OnGetChildren_Lambda(HandleGetChildren) .TreeItemsSource(&NodeGroupsTree) .OnSelectionChanged(this, &SSequencerGroupManager::HandleTreeSelectionChanged) .OnContextMenuOpening(this, &SSequencerGroupManager::OnContextMenuOpening)
339 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(SScrollBorder, TreeView.ToSharedRef()) [ TreeView.ToSharedRef() ] ] ] ]
356 Вызывает UpdateTree()
```

<a id="sym-1091066"></a>

## SSequencerGroupManager::Construct::__anon324707d60102

Source/Editor/Sequencer/Private/SSequencerGroupManager.cpp, строка 323 · function

```
TSharedRef<ITableRow> SSequencerGroupManager::Construct::__anon324707d60102(TSharedPtr<FSequencerNodeGroupTreeNode> InNode, const TSharedRef<STableViewBase>& InOwnerTableView)
```

Лямбда AST · строки 323–325

```
322 Захват лямбды — [WeakTabManager]
324 Возвращает SNew(SSequencerGroupNodeRow, InOwnerTableView, InNode, WeakTabManager)
```

<a id="sym-1091067"></a>

## SSequencerGroupManager::Construct::__anon324707d60202

Source/Editor/Sequencer/Private/SSequencerGroupManager.cpp, строка 328 · function

```
SSequencerGroupManager::Construct::__anon324707d60202(TSharedPtr<FSequencerNodeGroupTreeNode> InParent, TArray<TSharedPtr<FSequencerNodeGroupTreeNode>>& OutChildren)
```

Лямбда AST · строки 328–330

```
327 Захват лямбды — []
329 Вызывает OutChildren.Append(InParent->Children)
```

<a id="sym-1091068"></a>

## SSequencerGroupManager::~SSequencerGroupManager

Source/Editor/Sequencer/Private/SSequencerGroupManager.cpp, строка 359 · function

```
SSequencerGroupManager::~SSequencerGroupManager()
```

AST · строки 359–362

```
360 Пустое тело функции.
```

<a id="sym-1091069"></a>

## SSequencerGroupManager::UpdateTree

Source/Editor/Sequencer/Private/SSequencerGroupManager.cpp, строка 364 · function

```
void SSequencerGroupManager::UpdateTree()
```

AST · строки 364–435

```
366 Объявляет — using namespace UE::Sequencer;
368 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
369 Объявляет — UMovieScene* MovieScene = GetMovieScene();
371 Если (!ensure(Sequencer) || !ensure(MovieScene))
373   Завершает вызов без значения
376 Объявляет — TSharedRef<FSequencerNodeTree> NodeTree = Sequencer->GetNodeTree();
378 Объявляет — TArray<UMovieSceneNodeGroup*> ExpandedSets;
379 Объявляет — TSet<TSharedPtr<FSequencerNodeGroupTreeNode>> ExpandedTreeItems;
380 Вызывает TreeView->GetExpandedItems(ExpandedTreeItems)
381 Перебор — for(TSharedPtr<FSequencerNodeGroupTreeNode> ExpandedTreeItem : ExpandedTreeItems)
383   Если (ExpandedTreeItem->GetType() == FSequencerNodeGroupTreeNode::Type::GroupNode)
385     Объявляет — TSharedPtr<FSequencerNodeGroupNode> NodeGroupNode = StaticCastSharedPtr<FSequencerNodeGroupNode>(ExpandedTreeItem);
386     Вызывает ExpandedSets.Add(NodeGroupNode->Group)
390 Вызывает NodeGroupsTree.Empty()
391 Вызывает AllNodeGroupItems.Empty()
393 Перебор — for (UMovieSceneNodeGroup* NodeGroup : MovieScene->GetNodeGroups())
395   Объявляет — TSharedPtr<FSequencerNodeGroupNode> SequencerGroupNode = MakeShared<FSequencerNodeGroupNode>(FText::FromName(NodeGroup->GetName()), NodeGroup, SharedThis(this));
396   Вызывает NodeGroupsTree.Add(SequencerGroupNode)
397   Перебор — for (const FString& NodePath : NodeGroup->GetNodes())
399     Объявляет — TViewModelPtr<IOutlinerExtension> Node = NodeTree->GetNodeAtPath(NodePath);
400     Если (Node)
402       Объявляет — TSharedPtr<FSequencerGroupItemNode> SequencerGroupItemNode = MakeShared<FSequencerGroupItemNode>(Node->GetLabel(), NodePath, SequencerGroupNode);
403       Вызывает SequencerGroupNode->Children.Add(SequencerGroupItemNode)
404       Вызывает AllNodeGroupItems.Add(NodePath)
408   Вызывает SequencerGroupNode->Children.Sort([](const TSharedPtr<FSequencerNodeGroupTreeNode>& A, const TSharedPtr<FSequencerNodeGroupTreeNode>& B) { return A->DisplayText.CompareTo(B->DisplayText) < 0; })
413 Вызывает NodeGroupsTree.Sort([](const TSharedPtr<FSequencerNodeGroupTreeNode>& A, const TSharedPtr<FSequencerNodeGroupTreeNode>& B) { return A->DisplayText.CompareTo(B->DisplayText) < 0; })
417 Вызывает TreeView->SetTreeItemsSource(&NodeGroupsTree)
419 Перебор — for (TSharedPtr<FSequencerNodeGroupTreeNode> NodeGroupTreeNode : NodeGroupsTree)
421   Если (NodeGroupTreeNode->GetType() == FSequencerNodeGroupTreeNode::Type::GroupNode)
423     Объявляет — TSharedPtr<FSequencerNodeGroupNode> NodeGroupNode = StaticCastSharedPtr<FSequencerNodeGroupNode>(NodeGroupTreeNode);
425     Если (ExpandedSets.Contains(NodeGroupNode->Group))
427       Вызывает TreeView->SetItemExpansion(NodeGroupTreeNode,true)
432 Вызывает TreeView->RequestTreeRefresh()
434 Записывает в bNodeGroupsDirty значение false
```

<a id="sym-1091070"></a>

## SSequencerGroupManager::UpdateTree::__anon324707d60302

Source/Editor/Sequencer/Private/SSequencerGroupManager.cpp, строка 408 · function

```
SSequencerGroupManager::UpdateTree::__anon324707d60302(const TSharedPtr<FSequencerNodeGroupTreeNode>& A, const TSharedPtr<FSequencerNodeGroupTreeNode>& B)
```

Лямбда AST · строки 408–410

```
408 Захват лямбды — []
409 Возвращает A->DisplayText.CompareTo(B->DisplayText) < 0
```

<a id="sym-1091071"></a>

## SSequencerGroupManager::UpdateTree::__anon324707d60402

Source/Editor/Sequencer/Private/SSequencerGroupManager.cpp, строка 413 · function

```
SSequencerGroupManager::UpdateTree::__anon324707d60402(const TSharedPtr<FSequencerNodeGroupTreeNode>& A, const TSharedPtr<FSequencerNodeGroupTreeNode>& B)
```

Лямбда AST · строки 413–415

```
413 Захват лямбды — []
414 Возвращает A->DisplayText.CompareTo(B->DisplayText) < 0
```

<a id="sym-1091072"></a>

## SSequencerGroupManager::HandleTreeSelectionChanged

Source/Editor/Sequencer/Private/SSequencerGroupManager.cpp, строка 437 · function

```
void SSequencerGroupManager::HandleTreeSelectionChanged(TSharedPtr<FSequencerNodeGroupTreeNode> InSelectedNode,ESelectInfo::Type SelectionType)
```

Передаёт управление SelectSelectedItemsInSequencer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 437–440

```
439 Вызывает SelectSelectedItemsInSequencer()
```

<a id="sym-1091073"></a>

## SSequencerGroupManager::Tick

Source/Editor/Sequencer/Private/SSequencerGroupManager.cpp, строка 442 · function

```
void SSequencerGroupManager::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 442–466

```
444 Если (bNodeGroupsDirty)
446   Вызывает UpdateTree()
449 Если (RequestedRenameNodeGroup && !TreeView->IsPendingRefresh())
451   Перебор — for (const TSharedPtr<FSequencerNodeGroupTreeNode>& Node : NodeGroupsTree)
453     Если (Node->GetType() == FSequencerNodeGroupTreeNode::Type::GroupNode)
455       Объявляет — TSharedPtr<FSequencerNodeGroupNode> SequencerGroupItemNode = StaticCastSharedPtr<FSequencerNodeGroupNode>(Node);
456       Если (SequencerGroupItemNode->Group == RequestedRenameNodeGroup)
458         Вызывает SequencerGroupItemNode->OnRenameRequested()
459         Выходит из ближайшего цикла или switch — break;
464   Записывает в RequestedRenameNodeGroup значение nullptr
```

<a id="sym-1091074"></a>

## SSequencerGroupManager::GetIconBrush

Source/Editor/Sequencer/Private/SSequencerGroupManager.cpp, строка 468 · function

```
const FSlateBrush * SSequencerGroupManager::GetIconBrush(TSharedPtr<FSequencerNodeGroupTreeNode> NodeGroupTreeNode) const
```

AST · строки 468–493

```
470 Объявляет — using namespace UE::Sequencer;
472 Если (NodeGroupTreeNode->GetType() == FSequencerNodeGroupTreeNode::Type::ItemNode)
474   Объявляет — TSharedPtr<FSequencerGroupItemNode> SequencerGroupItemNode = StaticCastSharedPtr<FSequencerGroupItemNode>(NodeGroupTreeNode);
475   Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
476   Если (!Sequencer)
478     Возвращает nullptr
481   Объявляет — TSharedRef<FSequencerNodeTree> NodeTree = Sequencer->GetNodeTree();
485   Объявляет — TViewModelPtr<IOutlinerExtension> OutlinerNode = NodeTree->GetNodeAtPath(SequencerGroupItemNode->Path);
486   Если (OutlinerNode)
488     Возвращает OutlinerNode->GetIconBrush()
492 Возвращает nullptr
```

<a id="sym-1091075"></a>

## SSequencerGroupManager::SelectItemsInGroup

Source/Editor/Sequencer/Private/SSequencerGroupManager.cpp, строка 495 · function

```
void SSequencerGroupManager::SelectItemsInGroup(FSequencerNodeGroupNode * Node)
```

AST · строки 495–503

```
497 Вызывает TreeView->ClearSelection()
499 Перебор — for (TSharedPtr<FSequencerNodeGroupTreeNode> ChildNode : Node->Children)
501   Вызывает TreeView->SetItemSelection(ChildNode, true)
```

<a id="sym-1091076"></a>

## SSequencerGroupManager::RequestDeleteNodeGroup

Source/Editor/Sequencer/Private/SSequencerGroupManager.cpp, строка 505 · function

```
void SSequencerGroupManager::RequestDeleteNodeGroup(FSequencerNodeGroupNode * NodeGroupNode)
```

AST · строки 505–521

```
507 Объявляет — UMovieScene* MovieScene = GetMovieScene();
508 Если (!ensure(MovieScene) || !ensure(NodeGroupNode))
510   Завершает вызов без значения
513 Если (MovieScene->IsReadOnly())
515   Завершает вызов без значения
518 Объявляет — const FScopedTransaction Transaction(LOCTEXT("DeleteGroupTransaction", "Delete Group"));
520 Вызывает MovieScene->GetNodeGroups().RemoveNodeGroup(NodeGroupNode->Group)
```

<a id="sym-1091077"></a>

## SSequencerGroupManager::RemoveSelectedItemsFromNodeGroup

Source/Editor/Sequencer/Private/SSequencerGroupManager.cpp, строка 523 · function

```
void SSequencerGroupManager::RemoveSelectedItemsFromNodeGroup()
```

AST · строки 523–561

```
525 Объявляет — UMovieScene* MovieScene = GetMovieScene();
527 Если (!ensure(MovieScene))
529   Завершает вызов без значения
532 Если (MovieScene->IsReadOnly())
534   Завершает вызов без значения
537 Объявляет — TArray<TPair<UMovieSceneNodeGroup*,FString>> ItemsToRemove;
538 Объявляет — TArray<TSharedPtr<FSequencerNodeGroupTreeNode>> SelectedNodes = TreeView->GetSelectedItems();
539 Перебор — for (const TSharedPtr<FSequencerNodeGroupTreeNode>& Node : SelectedNodes)
541   Если (Node->GetType() == FSequencerNodeGroupTreeNode::Type::ItemNode)
543     Объявляет — TSharedPtr<FSequencerGroupItemNode> ItemNode = StaticCastSharedPtr<FSequencerGroupItemNode>(Node);
544     Вызывает ItemsToRemove.Add(TPair<UMovieSceneNodeGroup*, FString>(ItemNode->Group->Group,ItemNode->Path))
548 Если (ItemsToRemove.Num() < 1)
550   Завершает вызов без значения
553 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveItemFromGroupTransaction", "Remove Items From Group"));
555 Перебор — for (const TPair<UMovieSceneNodeGroup*, FString>& Item : ItemsToRemove)
557   Вызывает Item.Key->RemoveNode(Item.Value)
560 Вызывает RefreshNodeGroups()
```

<a id="sym-1091078"></a>

## SSequencerGroupManager::CreateNodeGroup

Source/Editor/Sequencer/Private/SSequencerGroupManager.cpp, строка 563 · function

```
void SSequencerGroupManager::CreateNodeGroup()
```

AST · строки 563–601

```
565 Объявляет — UMovieScene* MovieScene = GetMovieScene();
567 Если (!ensure(MovieScene))
569   Завершает вызов без значения
572 Если (MovieScene->IsReadOnly())
574   Завершает вызов без значения
577 Объявляет — TArray<FName> ExistingGroupNames;
578 Перебор — for (const UMovieSceneNodeGroup* NodeGroup : MovieScene->GetNodeGroups())
580   Вызывает ExistingGroupNames.Add(NodeGroup->GetName())
583 Объявляет — const FScopedTransaction Transaction(LOCTEXT("CreateNewGroupTransaction", "Create New Group"));
585 Вызывает MovieScene->Modify()
587 Объявляет — UMovieSceneNodeGroup* NewNodeGroup = NewObject<UMovieSceneNodeGroup>(&MovieScene->GetNodeGroups(), NAME_None, RF_Transactional);
588 Вызывает NewNodeGroup->SetName(FSequencerUtilities::GetUniqueName(FName("Group"), ExistingGroupNames))
590 Объявляет — TSet<FString> SelectedNodePaths;
591 Вызывает GetSelectedItemsNodePaths(SelectedNodePaths)
593 Перебор — for (const FString& NodeToAdd : SelectedNodePaths)
595   Вызывает NewNodeGroup->AddNode(NodeToAdd)
598 Вызывает MovieScene->GetNodeGroups().AddNodeGroup(NewNodeGroup)
600 Вызывает RequestRenameNodeGroup(NewNodeGroup)
```

<a id="sym-1091079"></a>

## SSequencerGroupManager::GetSelectedItemsNodePaths

Source/Editor/Sequencer/Private/SSequencerGroupManager.cpp, строка 603 · function

```
void SSequencerGroupManager::GetSelectedItemsNodePaths(TSet<FString> & OutSelectedNodePaths) const
```

AST · строки 603–614

```
605 Объявляет — TArray<TSharedPtr<FSequencerNodeGroupTreeNode>> SelectedNodes = TreeView->GetSelectedItems();
606 Перебор — for (const TSharedPtr<FSequencerNodeGroupTreeNode>& Node : SelectedNodes)
608   Если (Node->GetType() == FSequencerNodeGroupTreeNode::Type::ItemNode)
610     Объявляет — TSharedPtr<FSequencerGroupItemNode> ItemNode = StaticCastSharedPtr<FSequencerGroupItemNode>(Node);
611     Вызывает OutSelectedNodePaths.Add(ItemNode->Path)
```

<a id="sym-1091080"></a>

## SSequencerGroupManager::SelectSelectedItemsInSequencer

Source/Editor/Sequencer/Private/SSequencerGroupManager.cpp, строка 616 · function

```
void SSequencerGroupManager::SelectSelectedItemsInSequencer()
```

AST · строки 616–638

```
618 Если (bSynchronizingSelection)
620   Завершает вызов без значения
625 Объявляет — TGuardValue<bool> Guard(bSynchronizingSelection, true);
627 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
628 Если (!ensure(Sequencer))
630   Завершает вызов без значения
633 Объявляет — TSet<FString> SelectedNodePaths;
634 Вызывает GetSelectedItemsNodePaths(SelectedNodePaths)
636 Вызывает Sequencer->SelectNodesByPath(SelectedNodePaths)
```

<a id="sym-1091081"></a>

## SSequencerGroupManager::SelectItemsSelectedInSequencer

Source/Editor/Sequencer/Private/SSequencerGroupManager.cpp, строка 640 · function

```
void SSequencerGroupManager::SelectItemsSelectedInSequencer()
```

AST · строки 640–710

```
642 Объявляет — using namespace UE::Sequencer;
644 Если (bSynchronizingSelection)
646   Завершает вызов без значения
649 Объявляет — TGuardValue<bool> Guard(bSynchronizingSelection, true);
651 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
652 Если (!ensure(Sequencer))
654   Завершает вызов без значения
657 Объявляет — TStringBuilder<128> TempString;
660 Объявляет — TSet<FString> NodesPathsToSelect;
661 Перебор — for (FViewModelPtr Model : Sequencer->GetViewModel()->GetSelection()->Outliner)
663   Объявляет — TViewModelPtr<IGroupableExtension> Groupable = Model->FindAncestorOfType<IGroupableExtension>(true);
664   Если (Groupable)
666     Вызывает TempString.Reset()
667     Вызывает Groupable->GetIdentifierForGrouping(TempString)
669     Перебор — for (const FString& NodeGroupPath : AllNodeGroupItems)
672       Если (NodeGroupPath.Contains(TempString.ToString()))
674         Вызывает NodesPathsToSelect.Add(NodeGroupPath)
675         Выходит из ближайшего цикла или switch — break;
681 Вызывает TreeView->ClearSelection()
684 Перебор — for (const TSharedPtr<FSequencerNodeGroupTreeNode>& Node : NodeGroupsTree)
686   Если (Node->GetType() == FSequencerNodeGroupTreeNode::Type::ItemNode)
688     Объявляет — TSharedPtr<FSequencerGroupItemNode> ItemNode = StaticCastSharedPtr<FSequencerGroupItemNode>(Node);
689     Если (NodesPathsToSelect.Contains(ItemNode->Path))
691       Вызывает TreeView->SetItemSelection(Node, true)
694   Иначе
694     Если (Node->GetType() == FSequencerNodeGroupTreeNode::Type::GroupNode)
696       Перебор — for (TSharedPtr<FSequencerNodeGroupTreeNode> ChildNode : Node->Children)
699         Если (ChildNode->GetType() == FSequencerNodeGroupTreeNode::Type::ItemNode)
701           Объявляет — TSharedPtr<FSequencerGroupItemNode> ItemNode = StaticCastSharedPtr<FSequencerGroupItemNode>(ChildNode);
702           Если (NodesPathsToSelect.Contains(ItemNode->Path))
704             Вызывает TreeView->SetItemSelection(ChildNode, true)
```

<a id="sym-1091082"></a>

## SSequencerGroupManager::OnContextMenuOpening

Source/Editor/Sequencer/Private/SSequencerGroupManager.cpp, строка 712 · function

```
TSharedPtr<SWidget> SSequencerGroupManager::OnContextMenuOpening()
```

AST · строки 712–787

```
714 Объявляет — TArray<TSharedPtr<FSequencerNodeGroupTreeNode>> SelectedNodes = TreeView->GetSelectedItems();
716 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
718 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CreateNodeGroup", "Create Group"), LOCTEXT("CreateNodeGroupTooltip", "Create a new group and add any selected items to it"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SSequencerGroupManager::CreateNodeGroup)))
724 Объявляет — UMovieScene* MovieScene = GetMovieScene();
725 Объявляет — bool bIsReadOnly = MovieScene? MovieScene->IsReadOnly() : true;
727 Перебор — for (const TSharedPtr<FSequencerNodeGroupTreeNode>& Node : SelectedNodes)
729   Если (Node->GetType() == FSequencerNodeGroupTreeNode::Type::GroupNode)
731     Объявляет — TSharedPtr<FSequencerNodeGroupNode> NodeGroupNode = StaticCastSharedPtr<FSequencerNodeGroupNode>(Node);
733     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("NodeGroupToggleFilter", "Toggle Filter"), LOCTEXT("NodeGroupToggleFilterTooltip", "Toggle whether this group should be used to filter items"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([NodeGroupNode]() { NodeGroupNode->OnEnableFilterClicked(); }), FCanExecuteAction::CreateLambda([bIsReadOnly]() { return !bIsReadOnly; }), FIsActionChecked::CreateLambda([NodeGroupNode]() { return NodeGroupNode->IsFilterEnabled(); })), NAME_None, EUserInterfaceActionType::ToggleButton )
745     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SelectItemsInGroup", "Select Items in Group"), LOCTEXT("SelectItemsInGroupTooltip", "Select items in group"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SSequencerGroupManager::SelectItemsInGroup, NodeGroupNode.Get())))
751     Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("RenameNodeGroupFormat", "Rename {0}"), NodeGroupNode->DisplayText), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([NodeGroupNode]() { NodeGroupNode->OnRenameRequested(); })))
757     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DeleteNodeGroup", "Delete Group"), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SSequencerGroupManager::RequestDeleteNodeGroup, NodeGroupNode.Get())))
763     Выходит из ближайшего цикла или switch — break;
767 Объявляет — bool bAnyItemSelected = false;
768 Перебор — for (const TSharedPtr<FSequencerNodeGroupTreeNode>& Node : SelectedNodes)
770   Если (Node->GetType() == FSequencerNodeGroupTreeNode::Type::ItemNode)
772     Записывает в bAnyItemSelected значение true
773     Выходит из ближайшего цикла или switch — break;
777 Если (bAnyItemSelected)
779   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RemoveItemsFromNodeGropu", "Remove Items From Group"), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SSequencerGroupManager::RemoveSelectedItemsFromNodeGroup)))
786 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1091083"></a>

## SSequencerGroupManager::OnContextMenuOpening::__anon324707d60502

Source/Editor/Sequencer/Private/SSequencerGroupManager.cpp, строка 738 · function

```
SSequencerGroupManager::OnContextMenuOpening::__anon324707d60502()
```

Лямбда AST · строки 738–738

```
738 Захват лямбды — [NodeGroupNode]
738 Вызывает NodeGroupNode->OnEnableFilterClicked()
```

<a id="sym-1091084"></a>

## SSequencerGroupManager::OnContextMenuOpening::__anon324707d60602

Source/Editor/Sequencer/Private/SSequencerGroupManager.cpp, строка 739 · function

```
SSequencerGroupManager::OnContextMenuOpening::__anon324707d60602()
```

Лямбда AST · строки 739–739

```
739 Захват лямбды — [bIsReadOnly]
739 Возвращает !bIsReadOnly
```

<a id="sym-1091085"></a>

## SSequencerGroupManager::OnContextMenuOpening::__anon324707d60702

Source/Editor/Sequencer/Private/SSequencerGroupManager.cpp, строка 740 · function

```
SSequencerGroupManager::OnContextMenuOpening::__anon324707d60702()
```

Лямбда AST · строки 740–740

```
740 Захват лямбды — [NodeGroupNode]
740 Возвращает NodeGroupNode->IsFilterEnabled()
```

<a id="sym-1091086"></a>

## SSequencerGroupManager::OnContextMenuOpening::__anon324707d60802

Source/Editor/Sequencer/Private/SSequencerGroupManager.cpp, строка 755 · function

```
SSequencerGroupManager::OnContextMenuOpening::__anon324707d60802()
```

Лямбда AST · строки 755–755

```
755 Захват лямбды — [NodeGroupNode]
755 Вызывает NodeGroupNode->OnRenameRequested()
```

<a id="sym-1091087"></a>

## SSequencerGroupManager::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/SSequencerGroupManager.h, строка 21 · function

```
SSequencerGroupManager::SLATE_BEGIN_ARGS(SSequencerGroupManager)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1091088"></a>

## SSequencerGroupManager::SLATE_END_ARGS

Source/Editor/Sequencer/Private/SSequencerGroupManager.h, строка 22 · prototype

```
SSequencerGroupManager::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1091089"></a>

## SSequencerGroupManager::~SSequencerGroupManager

Source/Editor/Sequencer/Private/SSequencerGroupManager.h, строка 26 · prototype

```
SSequencerGroupManager::~SSequencerGroupManager()
```

[Разбор связанной реализации](symbols-1092.md#sym-1091068)

<a id="sym-1091090"></a>

## SSequencerGroupManager::GetSequencer

Source/Editor/Sequencer/Private/SSequencerGroupManager.h, строка 28 · function

```
TSharedPtr<FSequencer> SSequencerGroupManager::GetSequencer() const
```

Возвращает результат WeakSequencer.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает WeakSequencer.Pin()
```

<a id="sym-1091091"></a>

## SSequencerGroupManager::GetIconBrush

Source/Editor/Sequencer/Private/SSequencerGroupManager.h, строка 33 · prototype

```
const FSlateBrush * SSequencerGroupManager::GetIconBrush(TSharedPtr<FSequencerNodeGroupTreeNode> NodeGroupTreeNode) const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091074)

<a id="sym-1091092"></a>

## SSequencerGroupManager::RefreshNodeGroups

Source/Editor/Sequencer/Private/SSequencerGroupManager.h, строка 35 · function

```
void SSequencerGroupManager::RefreshNodeGroups()
```

Выполняет присваивание bNodeGroupsDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–35

```
35 Записывает в bNodeGroupsDirty значение true
```

<a id="sym-1091093"></a>

## SSequencerGroupManager::GetMovieScene

Source/Editor/Sequencer/Private/SSequencerGroupManager.h, строка 37 · prototype

```
UMovieScene * SSequencerGroupManager::GetMovieScene() const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091064)

<a id="sym-1091094"></a>

## SSequencerGroupManager::Tick

Source/Editor/Sequencer/Private/SSequencerGroupManager.h, строка 41 · prototype

```
void SSequencerGroupManager::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091073)

<a id="sym-1091095"></a>

## SSequencerGroupManager::UpdateTree

Source/Editor/Sequencer/Private/SSequencerGroupManager.h, строка 42 · prototype

```
void SSequencerGroupManager::UpdateTree()
```

[Разбор связанной реализации](symbols-1092.md#sym-1091069)

<a id="sym-1091096"></a>

## SSequencerGroupManager::HandleTreeSelectionChanged

Source/Editor/Sequencer/Private/SSequencerGroupManager.h, строка 43 · prototype

```
void SSequencerGroupManager::HandleTreeSelectionChanged(TSharedPtr<FSequencerNodeGroupTreeNode> InSelectedNode,ESelectInfo::Type SelectionType)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091072)

<a id="sym-1091097"></a>

## SSequencerGroupManager::SelectItemsInGroup

Source/Editor/Sequencer/Private/SSequencerGroupManager.h, строка 44 · prototype

```
void SSequencerGroupManager::SelectItemsInGroup(FSequencerNodeGroupNode * NodeGroupNode)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091075)

<a id="sym-1091098"></a>

## SSequencerGroupManager::RequestDeleteNodeGroup

Source/Editor/Sequencer/Private/SSequencerGroupManager.h, строка 45 · prototype

```
void SSequencerGroupManager::RequestDeleteNodeGroup(FSequencerNodeGroupNode * NodeGroupNode)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091076)

<a id="sym-1091099"></a>

## SSequencerGroupManager::RemoveSelectedItemsFromNodeGroup

Source/Editor/Sequencer/Private/SSequencerGroupManager.h, строка 46 · prototype

```
void SSequencerGroupManager::RemoveSelectedItemsFromNodeGroup()
```

[Разбор связанной реализации](symbols-1092.md#sym-1091077)

<a id="sym-1091100"></a>

## SSequencerGroupManager::CreateNodeGroup

Source/Editor/Sequencer/Private/SSequencerGroupManager.h, строка 47 · prototype

```
void SSequencerGroupManager::CreateNodeGroup()
```

[Разбор связанной реализации](symbols-1092.md#sym-1091078)

<a id="sym-1091101"></a>

## SSequencerGroupManager::GetSelectedItemsNodePaths

Source/Editor/Sequencer/Private/SSequencerGroupManager.h, строка 49 · prototype

```
void SSequencerGroupManager::GetSelectedItemsNodePaths(TSet<FString> & OutSelectedNodePaths) const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091079)

<a id="sym-1091102"></a>

## SSequencerGroupManager::SelectSelectedItemsInSequencer

Source/Editor/Sequencer/Private/SSequencerGroupManager.h, строка 52 · prototype

```
void SSequencerGroupManager::SelectSelectedItemsInSequencer()
```

[Разбор связанной реализации](symbols-1092.md#sym-1091080)

<a id="sym-1091103"></a>

## SSequencerGroupManager::SelectItemsSelectedInSequencer

Source/Editor/Sequencer/Private/SSequencerGroupManager.h, строка 53 · prototype

```
void SSequencerGroupManager::SelectItemsSelectedInSequencer()
```

[Разбор связанной реализации](symbols-1092.md#sym-1091081)

<a id="sym-1091104"></a>

## SSequencerGroupManager::RequestRenameNodeGroup

Source/Editor/Sequencer/Private/SSequencerGroupManager.h, строка 56 · function

```
void SSequencerGroupManager::RequestRenameNodeGroup(UMovieSceneNodeGroup * NodeGroup)
```

Выполняет присваивание RequestedRenameNodeGroup из NodeGroup. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–56

```
56 Записывает в RequestedRenameNodeGroup значение NodeGroup
```

<a id="sym-1091105"></a>

## SSequencerGroupManager::OnContextMenuOpening

Source/Editor/Sequencer/Private/SSequencerGroupManager.h, строка 59 · prototype

```
TSharedPtr<SWidget> SSequencerGroupManager::OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-1092.md#sym-1091082)

<a id="sym-1091106"></a>

## FSequencerHierarchyNode::FSequencerHierarchyNode

Source/Editor/Sequencer/Private/SSequencerHierarchyBrowser.cpp, строка 28 · function

```
FSequencerHierarchyNode::FSequencerHierarchyNode(const FText & InLabel,UMovieSceneSubSection * InSubSection)
```

AST · строки 28–30

```
29 Инициализирует — : Label(InLabel) , SubSection(InSubSection)
30 Пустое тело функции.
```

<a id="sym-1091107"></a>

## FSequencerHierarchyNode::~FSequencerHierarchyNode

Source/Editor/Sequencer/Private/SSequencerHierarchyBrowser.cpp, строка 32 · function

```
FSequencerHierarchyNode::~FSequencerHierarchyNode()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1091108"></a>

## SSequencerHierarchyNodeRow::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/SSequencerHierarchyBrowser.cpp, строка 42 · function

```
SSequencerHierarchyNodeRow::SLATE_BEGIN_ARGS(SSequencerHierarchyNodeRow)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1091109"></a>

## SSequencerHierarchyNodeRow::Construct

Source/Editor/Sequencer/Private/SSequencerHierarchyBrowser.cpp, строка 47 · function

```
void SSequencerHierarchyNodeRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,TWeakPtr<FSequencerHierarchyNode> InWeakSequencerHierarchyNode,TWeakPtr<SSequencerHierarchyBrowser> InWeakSequencerHierarchyBrowser)
```

AST · строки 47–110

```
49 Записывает в WeakSequencerHierarchyBrowser значение InWeakSequencerHierarchyBrowser
50 Записывает в WeakSequencerHierarchyNode значение InWeakSequencerHierarchyNode
52 Вызывает STableRow<TSharedPtr<FSequencerHierarchyNode>>::ConstructInternal(STableRow::FArguments() .Padding(5.f) , InOwnerTableView)
56 Объявляет — TSharedPtr<FSequencerHierarchyNode> SequencerHierarchyNode = WeakSequencerHierarchyNode.Pin();
58 Если (!SequencerHierarchyNode)
60   Завершает вызов без значения
63 Объявляет — TSharedPtr<SSequencerHierarchyBrowser> SequencerHierarchyBrowser = WeakSequencerHierarchyBrowser.Pin();
65 Операция — this->ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SExpanderArrow, SharedThis(this)) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SImage) .Image_Lambda([SequencerHierarchyNode] { if (!SequencerHierarchyNode->SubSection.IsValid()) { return FAppStyle::GetNoBrush(); } else if (SequencerHierarchyNode->SubSection.Get()->IsA<UMovieSceneCinematicShotSection>()) { return FAppStyle::GetBrush("Sequencer.Tracks.CinematicShot"); } else { return FAppStyle::GetBrush("Sequencer.Tracks.Sub"); } }) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(5.f, 5.f, 5.f, 5.f)) [ SNew(STextBlock) .Text(SequencerHierarchyNode->Label) ] ]
```

<a id="sym-1091110"></a>

## SSequencerHierarchyNodeRow::Construct::__anond39bf6b10102

Source/Editor/Sequencer/Private/SSequencerHierarchyBrowser.cpp, строка 85 · function

```
SSequencerHierarchyNodeRow::Construct::__anond39bf6b10102
```

Лямбда AST · строки 85–98

```
84 Захват лямбды — [SequencerHierarchyNode]
86 Если (!SequencerHierarchyNode->SubSection.IsValid())
88   Возвращает FAppStyle::GetNoBrush()
90 Иначе
90   Если (SequencerHierarchyNode->SubSection.Get()->IsA<UMovieSceneCinematicShotSection>())
92     Возвращает FAppStyle::GetBrush("Sequencer.Tracks.CinematicShot")
94   Иначе
96     Возвращает FAppStyle::GetBrush("Sequencer.Tracks.Sub")
```

<a id="sym-1091111"></a>

## SSequencerHierarchyBrowser::GetMovieScene

Source/Editor/Sequencer/Private/SSequencerHierarchyBrowser.cpp, строка 118 · function

```
UMovieScene * SSequencerHierarchyBrowser::GetMovieScene() const
```

AST · строки 118–125

```
120 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
121 Объявляет — UMovieSceneSequence* Sequence = Sequencer ? Sequencer->GetFocusedMovieSceneSequence() : nullptr;
122 Объявляет — UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
124 Возвращает MovieScene
```

<a id="sym-1091112"></a>

## SSequencerHierarchyBrowser::Construct

Source/Editor/Sequencer/Private/SSequencerHierarchyBrowser.cpp, строка 127 · function

```
void SSequencerHierarchyBrowser::Construct(const FArguments & InArgs,TWeakPtr<FSequencer> InWeakSequencer)
```

AST · строки 127–177

```
129 Записывает в WeakSequencer значение InWeakSequencer
131 Объявляет — UMovieScene* MovieScene = GetMovieScene();
133 Если (!ensure(MovieScene))
135   Завершает вызов без значения
138 Объявляет — TWeakPtr<SSequencerHierarchyBrowser> WeakTabManager = SharedThis(this);
139 Объявляет — auto HandleGenerateRow = [WeakTabManager](TSharedPtr<FSequencerHierarchyNode> InNode, const TSharedRef<STableViewBase>& InOwnerTableView) -> TSharedRef<ITableRow> { return SNew(SSequencerHierarchyNodeRow, InOwnerTableView, InNode, WeakTabManager); };
144 Объявляет — auto HandleGetChildren = [](TSharedPtr<FSequencerHierarchyNode> InParent, TArray<TSharedPtr<FSequencerHierarchyNode>>& OutChildren) { OutChildren.Append(InParent->Children); };
149 Объявляет — FDisplayMetrics DisplayMetrics;
150 Вызывает FSlateApplication::Get().GetCachedDisplayMetrics(DisplayMetrics)
152 Записывает в TreeView значение SNew(STreeView<TSharedPtr<FSequencerHierarchyNode>>) .OnGenerateRow_Lambda(HandleGenerateRow) .OnGetChildren_Lambda(HandleGetChildren) .TreeItemsSource(&NodeGroupsTree) .OnSelectionChanged(this, &SSequencerHierarchyBrowser::HandleTreeSelectionChanged)
158 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .MaxHeight(DisplayMetrics.PrimaryDisplayHeight * 0.5) [ SNew(SScrollBorder, TreeView.ToSharedRef()) [ TreeView.ToSharedRef() ] ] ] ]
176 Вызывает UpdateTree()
```

<a id="sym-1091113"></a>

## SSequencerHierarchyBrowser::Construct::__anond39bf6b10202

Source/Editor/Sequencer/Private/SSequencerHierarchyBrowser.cpp, строка 140 · function

```
TSharedRef<ITableRow> SSequencerHierarchyBrowser::Construct::__anond39bf6b10202(TSharedPtr<FSequencerHierarchyNode> InNode, const TSharedRef<STableViewBase>& InOwnerTableView)
```

Лямбда AST · строки 140–142

```
139 Захват лямбды — [WeakTabManager]
141 Возвращает SNew(SSequencerHierarchyNodeRow, InOwnerTableView, InNode, WeakTabManager)
```

<a id="sym-1091114"></a>

## SSequencerHierarchyBrowser::Construct::__anond39bf6b10302

Source/Editor/Sequencer/Private/SSequencerHierarchyBrowser.cpp, строка 145 · function

```
SSequencerHierarchyBrowser::Construct::__anond39bf6b10302(TSharedPtr<FSequencerHierarchyNode> InParent, TArray<TSharedPtr<FSequencerHierarchyNode>>& OutChildren)
```

Лямбда AST · строки 145–147

```
144 Захват лямбды — []
146 Вызывает OutChildren.Append(InParent->Children)
```

<a id="sym-1091115"></a>

## SSequencerHierarchyBrowser::~SSequencerHierarchyBrowser

Source/Editor/Sequencer/Private/SSequencerHierarchyBrowser.cpp, строка 179 · function

```
SSequencerHierarchyBrowser::~SSequencerHierarchyBrowser()
```

AST · строки 179–181

```
180 Пустое тело функции.
```

<a id="sym-1091116"></a>

## SSequencerHierarchyBrowser::AddChildren

Source/Editor/Sequencer/Private/SSequencerHierarchyBrowser.cpp, строка 183 · function

```
void SSequencerHierarchyBrowser::AddChildren(TSharedRef<FSequencerHierarchyNode> ParentNode,UMovieSceneSequence * Sequence)
```

AST · строки 183–236

```
185 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
187 Перебор — for (UMovieSceneTrack* Track : MovieScene->GetTracks())
189   Если (UMovieSceneCinematicShotTrack* CinematicShotTrack = Cast<UMovieSceneCinematicShotTrack>(Track))
191     Объявляет — TArray<UMovieSceneCinematicShotSection*> ShotSections;
192     Перебор — for (UMovieSceneSection* Section : CinematicShotTrack->GetAllSections())
194       Если (UMovieSceneCinematicShotSection* ShotSection = Cast<UMovieSceneCinematicShotSection>(Section))
196         Если (ShotSection->GetSequence())
198           Вызывает ShotSections.Add(ShotSection)
202     Вызывает ShotSections.Sort([](const UMovieSceneCinematicShotSection& A, const UMovieSceneCinematicShotSection& B) { return A.GetShotDisplayName().Compare(B.GetShotDisplayName()) < 0; })
204     Перебор — for (UMovieSceneCinematicShotSection* ShotSection : ShotSections)
206       Объявляет — TSharedPtr<FSequencerHierarchyNode> ChildNode = MakeShared<FSequencerHierarchyNode>(FText::FromString(ShotSection->GetShotDisplayName()), ShotSection);
207       Вызывает ParentNode->Children.Add(ChildNode)
209       Вызывает AddChildren(ChildNode.ToSharedRef(), ShotSection->GetSequence())
212   Иначе
212     Если (UMovieSceneSubTrack* SubTrack = Cast<UMovieSceneSubTrack>(Track))
214       Объявляет — TArray<UMovieSceneSubSection*> SubSections;
215       Перебор — for (UMovieSceneSection* Section : SubTrack->GetAllSections())
217         Если (UMovieSceneSubSection* SubSection = Cast<UMovieSceneSubSection>(Section))
219           Если (SubSection->GetSequence())
221             Вызывает SubSections.Add(SubSection)
225       Вызывает SubSections.Sort([](const UMovieSceneSubSection& A, const UMovieSceneSubSection& B) { return A.GetSequence()->GetDisplayName().CompareTo(B.GetSequence()->GetDisplayName()) < 0; })
227       Перебор — for (UMovieSceneSubSection* SubSection : SubSections)
229         Объявляет — TSharedPtr<FSequencerHierarchyNode> ChildNode = MakeShared<FSequencerHierarchyNode>(SubSection->GetSequence()->GetDisplayName(), SubSection);
230         Вызывает ParentNode->Children.Add(ChildNode)
232         Вызывает AddChildren(ChildNode.ToSharedRef(), SubSection->GetSequence())
```

<a id="sym-1091117"></a>

## SSequencerHierarchyBrowser::AddChildren::__anond39bf6b10402

Source/Editor/Sequencer/Private/SSequencerHierarchyBrowser.cpp, строка 202 · function

```
SSequencerHierarchyBrowser::AddChildren::__anond39bf6b10402(const UMovieSceneCinematicShotSection& A, const UMovieSceneCinematicShotSection& B)
```

Лямбда AST · строки 202–202

```
202 Захват лямбды — []
202 Возвращает A.GetShotDisplayName().Compare(B.GetShotDisplayName()) < 0
```

<a id="sym-1091118"></a>

## SSequencerHierarchyBrowser::AddChildren::__anond39bf6b10502

Source/Editor/Sequencer/Private/SSequencerHierarchyBrowser.cpp, строка 225 · function

```
SSequencerHierarchyBrowser::AddChildren::__anond39bf6b10502(const UMovieSceneSubSection& A, const UMovieSceneSubSection& B)
```

Лямбда AST · строки 225–225

```
225 Захват лямбды — []
225 Возвращает A.GetSequence()->GetDisplayName().CompareTo(B.GetSequence()->GetDisplayName()) < 0
```

<a id="sym-1091119"></a>

## SSequencerHierarchyBrowser::UpdateTree

Source/Editor/Sequencer/Private/SSequencerHierarchyBrowser.cpp, строка 238 · function

```
void SSequencerHierarchyBrowser::UpdateTree()
```

AST · строки 238–265

```
240 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
241 Объявляет — UMovieSceneSequence* Sequence = Sequencer ? Sequencer->GetRootMovieSceneSequence() : nullptr;
243 Если (!ensure(Sequencer) || !ensure(Sequence))
245   Завершает вызов без значения
248 Объявляет — TSharedRef<FSequencerNodeTree> NodeTree = Sequencer->GetNodeTree();
250 Вызывает NodeGroupsTree.Empty()
253 Объявляет — TSharedPtr<FSequencerHierarchyNode> ParentNode = MakeShared<FSequencerHierarchyNode>(Sequence->GetDisplayName(), nullptr);
254 Вызывает NodeGroupsTree.Add(ParentNode)
256 Вызывает AddChildren(ParentNode.ToSharedRef(), Sequence)
258 Вызывает NodeGroupsTree.Sort([](const TSharedPtr<FSequencerHierarchyNode>& A, const TSharedPtr<FSequencerHierarchyNode>& B) { return A->Label.CompareTo(B->Label) < 0; })
262 Вызывает TreeView->SetTreeItemsSource(&NodeGroupsTree)
264 Вызывает TreeView->SetItemExpansion(ParentNode, true)
```

<a id="sym-1091120"></a>

## SSequencerHierarchyBrowser::UpdateTree::__anond39bf6b10602

Source/Editor/Sequencer/Private/SSequencerHierarchyBrowser.cpp, строка 258 · function

```
SSequencerHierarchyBrowser::UpdateTree::__anond39bf6b10602(const TSharedPtr<FSequencerHierarchyNode>& A, const TSharedPtr<FSequencerHierarchyNode>& B)
```

Лямбда AST · строки 258–260

```
258 Захват лямбды — []
259 Возвращает A->Label.CompareTo(B->Label) < 0
```

<a id="sym-1091121"></a>

## SSequencerHierarchyBrowser::HandleTreeSelectionChanged

Source/Editor/Sequencer/Private/SSequencerHierarchyBrowser.cpp, строка 267 · function

```
void SSequencerHierarchyBrowser::HandleTreeSelectionChanged(TSharedPtr<FSequencerHierarchyNode> InSelectedNode,ESelectInfo::Type SelectionType)
```

AST · строки 267–290

```
269 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
270 Если (!ensure(Sequencer))
272   Завершает вызов без значения
275 Если (!InSelectedNode.IsValid())
277   Завершает вызов без значения
280 Если (!InSelectedNode->SubSection.IsValid())
282   Вызывает Sequencer->PopToSequenceInstance(MovieSceneSequenceID::Root)
284 Иначе
286   Вызывает Sequencer->FocusSequenceInstance(*InSelectedNode->SubSection.Get())
289 Вызывает FSlateApplication::Get().FindWidgetWindow(AsShared())->RequestDestroyWindow()
```

<a id="sym-1091122"></a>

## SSequencerHierarchyBrowser::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/SSequencerHierarchyBrowser.h, строка 19 · function

```
SSequencerHierarchyBrowser::SLATE_BEGIN_ARGS(SSequencerHierarchyBrowser)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-1091123"></a>

## SSequencerHierarchyBrowser::SLATE_END_ARGS

Source/Editor/Sequencer/Private/SSequencerHierarchyBrowser.h, строка 20 · prototype

```
SSequencerHierarchyBrowser::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1091124"></a>

## SSequencerHierarchyBrowser::~SSequencerHierarchyBrowser

Source/Editor/Sequencer/Private/SSequencerHierarchyBrowser.h, строка 24 · prototype

```
SSequencerHierarchyBrowser::~SSequencerHierarchyBrowser()
```

[Разбор связанной реализации](symbols-1092.md#sym-1091115)

<a id="sym-1091125"></a>

## SSequencerHierarchyBrowser::GetSequencer

Source/Editor/Sequencer/Private/SSequencerHierarchyBrowser.h, строка 26 · function

```
TSharedPtr<FSequencer> SSequencerHierarchyBrowser::GetSequencer() const
```

Возвращает результат WeakSequencer.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает WeakSequencer.Pin()
```

<a id="sym-1091126"></a>

## SSequencerHierarchyBrowser::GetMovieScene

Source/Editor/Sequencer/Private/SSequencerHierarchyBrowser.h, строка 31 · prototype

```
UMovieScene * SSequencerHierarchyBrowser::GetMovieScene() const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091111)

<a id="sym-1091127"></a>

## SSequencerHierarchyBrowser::AddChildren

Source/Editor/Sequencer/Private/SSequencerHierarchyBrowser.h, строка 35 · prototype

```
void SSequencerHierarchyBrowser::AddChildren(TSharedRef<FSequencerHierarchyNode> ParentNode,UMovieSceneSequence * Sequence)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091116)

<a id="sym-1091128"></a>

## SSequencerHierarchyBrowser::UpdateTree

Source/Editor/Sequencer/Private/SSequencerHierarchyBrowser.h, строка 36 · prototype

```
void SSequencerHierarchyBrowser::UpdateTree()
```

[Разбор связанной реализации](symbols-1092.md#sym-1091119)

<a id="sym-1091129"></a>

## SSequencerHierarchyBrowser::HandleTreeSelectionChanged

Source/Editor/Sequencer/Private/SSequencerHierarchyBrowser.h, строка 37 · prototype

```
void SSequencerHierarchyBrowser::HandleTreeSelectionChanged(TSharedPtr<FSequencerHierarchyNode> InSelectedNode,ESelectInfo::Type SelectionType)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091121)

<a id="sym-1091130"></a>

## SSequencerPlayRateCombo::Construct

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.cpp, строка 32 · function

```
void SSequencerPlayRateCombo::Construct(const FArguments & InArgs,TWeakPtr<FSequencer> InWeakSequencer,TWeakPtr<SSequencer> InWeakSequencerWidget)
```

AST · строки 32–115

```
34 Записывает в WeakSequencer значение InWeakSequencer
35 Записывает в WeakSequencerWidget значение InWeakSequencerWidget
37 Объявляет — const FToolBarStyle& SequencerToolBarStyle = FAppStyle::Get().GetWidgetStyle<FToolBarStyle>(InArgs._StyleName);
39 Вызывает SetToolTipText(MakeAttributeSP(this, &SSequencerPlayRateCombo::GetToolTipText))
41 Операция — ChildSlot .VAlign(VAlign_Fill) [ SNew(SComboButton) .ContentPadding(FMargin(2.f, 1.0f)) .VAlign(VAlign_Fill) .ComboButtonStyle(&SequencerToolBarStyle.ComboButtonStyle) .OnGetMenuContent(this, &SSequencerPlayRateCombo::OnCreateMenu) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(this, &SSequencerPlayRateCombo::GetFrameRateText) .TextStyle(&SequencerToolBarStyle.LabelStyle) ] + SHorizontalBox::Slot() .Padding(3.f, 0.f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Visibility(this, &SSequencerPlayRateCombo::GetFrameLockedVisibility) .TextStyle(&SequencerToolBarStyle.LabelStyle) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.11")) .Text(FEditorFontGlyphs::Lock) ] + SHorizontalBox::Slot() .Padding(3.f, 0.f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .Visibility(this, &SSequencerPlayRateCombo::GetClockSourceVisibility) [ SNew(SImage) .Image(this, &SSequencerPlayRateCombo::GetClockSourceImage) ] ] + SHorizontalBox::Slot() .Padding(0.f, 0.f, 3.f, 0.f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .ToolTipText(this, &SSequencerPlayRateCombo::GetFrameRateIsMultipleOfErrorDescription) .Visibility(this, &SSequencerPlayRateCombo::GetFrameRateIsMultipleOfErrorVisibility) .TextStyle(&SequencerToolBarStyle.LabelStyle) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.11")) .Text(FEditorFontGlyphs::Exclamation_Triangle) ] + SHorizontalBox::Slot() .Padding(0.f, 0.f, 3.f, 0.f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .ToolTipText(this, &SSequencerPlayRateCombo::GetFrameRateMismatchErrorDescription) .Visibility(this, &SSequencerPlayRateCombo::GetFrameRateMismatchErrorVisibility) .TextStyle(&SequencerToolBarStyle.LabelStyle) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.11")) .Text(FEditorFontGlyphs::Exclamation_Triangle) ] ] ]
```

<a id="sym-1091131"></a>

## SSequencerPlayRateCombo::GetFrameLockedVisibility

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.cpp, строка 117 · function

```
EVisibility SSequencerPlayRateCombo::GetFrameLockedVisibility() const
```

AST · строки 117–122

```
119 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
120 Объявляет — UMovieSceneSequence* Sequence = Sequencer.IsValid() ? Sequencer->GetFocusedMovieSceneSequence() : nullptr;
121 Возвращает Sequence && Sequence->GetMovieScene()->GetEvaluationType() == EMovieSceneEvaluationType::FrameLocked ? EVisibility::HitTestInvisible : EVisibility::Collapsed
```

<a id="sym-1091132"></a>

## SSequencerPlayRateCombo::GetFrameRateIsMultipleOfErrorVisibility

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.cpp, строка 124 · function

```
EVisibility SSequencerPlayRateCombo::GetFrameRateIsMultipleOfErrorVisibility() const
```

AST · строки 124–132

```
126 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
127 Если (!Sequencer.IsValid() || Sequencer->GetFocusedDisplayRate().IsMultipleOf(Sequencer->GetFocusedTickResolution()))
129   Возвращает EVisibility::Collapsed
131 Возвращает EVisibility::Visible
```

<a id="sym-1091133"></a>

## SSequencerPlayRateCombo::GetFrameRateMismatchErrorVisibility

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.cpp, строка 134 · function

```
EVisibility SSequencerPlayRateCombo::GetFrameRateMismatchErrorVisibility() const
```

AST · строки 134–162

```
136 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
137 Если (Sequencer.IsValid())
139   Объявляет — FFrameRate DisplayRate = Sequencer->GetRootDisplayRate();
141   Объявляет — const FMovieSceneRootEvaluationTemplateInstance& Template = Sequencer->GetEvaluationTemplate();
142   Объявляет — const FMovieSceneSequenceHierarchy* Hierarchy = Template.GetCompiledDataManager()->FindHierarchy(Template.GetCompiledDataID());
144   Если (!Hierarchy)
146     Возвращает EVisibility::Collapsed
149   Перебор — for (const TTuple<FMovieSceneSequenceID, FMovieSceneSubSequenceData>& Pair : Hierarchy->AllSubSequenceData())
151     Объявляет — UMovieSceneSequence* SubSequence = Pair.Value.GetSequence();
152     Объявляет — UMovieScene* MovieScene = SubSequence ? SubSequence->GetMovieScene() : nullptr;
154     Если (MovieScene && MovieScene->GetDisplayRate() != DisplayRate)
156       Возвращает EVisibility::Visible
161 Возвращает EVisibility::Collapsed
```

<a id="sym-1091134"></a>

## SSequencerPlayRateCombo::GetFrameRateIsMultipleOfErrorDescription

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.cpp, строка 164 · function

```
FText SSequencerPlayRateCombo::GetFrameRateIsMultipleOfErrorDescription() const
```

AST · строки 164–182

```
166 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
167 Если (Sequencer.IsValid())
169   Объявляет — FFrameRate DisplayRate = Sequencer->GetFocusedDisplayRate();
170   Объявляет — FFrameRate TickResolution = Sequencer->GetFocusedTickResolution();
172   Объявляет — const FCommonFrameRateInfo* DisplayRateInfo = FCommonFrameRates::Find(DisplayRate);
173   Объявляет — const FCommonFrameRateInfo* TickResolutionInfo = FCommonFrameRates::Find(TickResolution);
175   Объявляет — FText DisplayRateText = DisplayRateInfo ? DisplayRateInfo->DisplayName : FText::Format(LOCTEXT("DisplayRateFormat", "{0} fps"), DisplayRate.AsDecimal());
176   Объявляет — FText TickResolutionText = TickResolutionInfo ? TickResolutionInfo->DisplayName : FText::Format(LOCTEXT("TickResolutionFormat", "{0} ticks every second"), TickResolution.AsDecimal());
178   Возвращает FText::Format(LOCTEXT("FrameRateIsMultipleOfErrorDescription", "The current display rate of {0} is incompatible with this sequence's tick resolution of {1} ticks per second."), DisplayRateText, TickResolutionText)
181 Возвращает FText()
```

<a id="sym-1091135"></a>

## SSequencerPlayRateCombo::GetFrameRateMismatchErrorDescription

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.cpp, строка 184 · function

```
FText SSequencerPlayRateCombo::GetFrameRateMismatchErrorDescription() const
```

AST · строки 184–232

```
186 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
187 Если (Sequencer.IsValid())
189   Объявляет — FFrameRate DisplayRate = Sequencer->GetRootDisplayRate();
191   Объявляет — const FMovieSceneRootEvaluationTemplateInstance& Template = Sequencer->GetEvaluationTemplate();
192   Объявляет — const FMovieSceneSequenceHierarchy* Hierarchy = Template.GetCompiledDataManager()->FindHierarchy(Template.GetCompiledDataID());
194   Если (!Hierarchy)
196     Возвращает FText()
199   Объявляет — TArray<FText> SubSequenceDisplayRates;
201   Перебор — for (const TTuple<FMovieSceneSequenceID, FMovieSceneSubSequenceData>& Pair : Hierarchy->AllSubSequenceData())
203     Объявляет — UMovieSceneSequence* SubSequence = Pair.Value.GetSequence();
204     Объявляет — UMovieScene* MovieScene = SubSequence ? SubSequence->GetMovieScene() : nullptr;
206     Если (MovieScene && MovieScene->GetDisplayRate() != DisplayRate)
208       Объявляет — FFrameRate SubDisplayRate = MovieScene->GetDisplayRate();
210       Объявляет — const FCommonFrameRateInfo* SubDisplayRateInfo = FCommonFrameRates::Find(SubDisplayRate);
212       Объявляет — FText SubDisplayRateText = SubDisplayRateInfo ? SubDisplayRateInfo->DisplayName : FText::Format(LOCTEXT("SubDisplayRateFormat", "{0} fps"), SubDisplayRate.AsDecimal());
214       Объявляет — FText SubSequenceDescription = FText::Format(LOCTEXT("SubSequenceFrameRateMismatchDescription", "\t{0} is at {1}"), SubSequence->GetDisplayName(), SubDisplayRateText);
215       Вызывает SubSequenceDisplayRates.Add(SubSequenceDescription)
219   Если (SubSequenceDisplayRates.Num() != 0)
221     Объявляет — const FCommonFrameRateInfo* DisplayRateInfo = FCommonFrameRates::Find(DisplayRate);
222     Объявляет — FText DisplayRateText = DisplayRateInfo ? DisplayRateInfo->DisplayName : FText::Format(LOCTEXT("DisplayRateFormat", "{0} fps"), DisplayRate.AsDecimal());
224     Объявляет — FText Description = FText::Format(LOCTEXT("FrameRateMismatchDescription", "Mismatch in display rate: {0} is at {1}"), Sequencer->GetRootMovieSceneSequence()->GetDisplayName(), DisplayRateText);
225     Вызывает SubSequenceDisplayRates.Insert(Description, 0)
227     Возвращает FText::Join(FText::FromString(TEXT("\n")), SubSequenceDisplayRates)
231 Возвращает FText()
```

<a id="sym-1091136"></a>

## SSequencerPlayRateCombo::GetIsSequenceReadOnly

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.cpp, строка 234 · function

```
bool SSequencerPlayRateCombo::GetIsSequenceReadOnly() const
```

AST · строки 234–238

```
236 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
237 Возвращает !Sequencer.IsValid() || Sequencer->IsReadOnly()
```

<a id="sym-1091137"></a>

## SSequencerPlayRateCombo::OnCreateMenu

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.cpp, строка 240 · function

```
TSharedRef<SWidget> SSequencerPlayRateCombo::OnCreateMenu()
```

AST · строки 240–351

```
242 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
243 Объявляет — TSharedPtr<SSequencer> SequencerWidget = WeakSequencerWidget.Pin();
244 Если (!Sequencer.IsValid() || !SequencerWidget.IsValid())
246   Возвращает SNullWidget::NullWidget
249 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
251 Объявляет — FFrameRate TickResolution = Sequencer->GetFocusedTickResolution();
253 Объявляет — TArray<FCommonFrameRateInfo> CompatibleRates;
254 Перебор — for (const FCommonFrameRateInfo& Info : FCommonFrameRates::GetAll())
256   Если (Info.FrameRate.IsMultipleOf(TickResolution))
258     Вызывает CompatibleRates.Add(Info)
262 Вызывает CompatibleRates.Sort( [=](const FCommonFrameRateInfo& A, const FCommonFrameRateInfo& B) { return A.FrameRate.AsDecimal() < B.FrameRate.AsDecimal(); } )
269 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("RecommendedRates", "Sequence Display Rate"))
271 Перебор — for (const FCommonFrameRateInfo& Info : CompatibleRates)
273   Вызывает AddMenuEntry(MenuBuilder, Info)
276 Вызывает MenuBuilder.AddWidget( SNew(SBox) .HAlign(HAlign_Right) .MaxDesiredWidth(100.f) [ SNew(SFrameRateEntryBox) .Value(this, &SSequencerPlayRateCombo::GetDisplayRate) .OnValueChanged(this, &SSequencerPlayRateCombo::SetDisplayRate) .IsEnabled_Lambda([this] { return !GetIsSequenceReadOnly(); }) ], LOCTEXT("CustomFramerateDisplayLabel", "Custom") )
289 Если (CompatibleRates.Num() != FCommonFrameRates::GetAll().Num())
291   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("IncompatibleRates", "Incompatible Rates"), FText::Format(LOCTEXT("IncompatibleRates_Description", "Choose from a list of display rates that are incompatible with a resolution of {0} ticks per second"), TickResolution.AsDecimal()), FNewMenuDelegate::CreateSP(this, &SSequencerPlayRateCombo::PopulateIncompatibleRatesMenu) )
298 Вызывает MenuBuilder.EndSection()
300 Вызывает MenuBuilder.AddMenuSeparator()
302 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("ShowTimesAs", "Show Time As"), LOCTEXT("ShowTimesAs_Description", "Change how to display times in Sequencer"), FNewMenuDelegate::CreateLambda([this](FMenuBuilder& InMenuBuilder) { if (WeakSequencerWidget.IsValid()) { if (!UToolMenus::Get()->IsMenuRegistered("Sequencer.TimeDisplayMenu")) { UToolMenu* Toolbar = UToolMenus::Get()->RegisterMenu("Sequencer.TimeDisplayMenu", NAME_None, EMultiBoxType::Menu); Toolbar->AddDynamicSection("DefaultFormats", FNewToolMenuDelegate::CreateStatic(&SSequencer::FillTimeDisplayFormatMenu)); } USequencerToolMenuContext* ContextObject = NewObject<USequencerToolMenuContext>(); ContextObject->WeakSequencer = WeakSequencer; InMenuBuilder.AddWidget(UToolMenus::Get()->GenerateWidget("Sequencer.TimeDisplayMenu", FToolMenuContext(ContextObject)), FText(), true, false); } }) )
322 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("ClockSource", "Clock Source"), LOCTEXT("ClockSource_Description", "Change which clock should be used when playing back this sequence"), FNewMenuDelegate::CreateSP(this, &SSequencerPlayRateCombo::PopulateClockSourceMenu) )
328 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("LockPlayback", "Lock to Display Rate at Runtime"), LOCTEXT("LockPlayback_Description", "When enabled, causes all runtime evaluation and the engine FPS to be locked to the current display frame rate"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SSequencerPlayRateCombo::OnToggleFrameLocked), FCanExecuteAction::CreateLambda([this] { return !GetIsSequenceReadOnly(); } ), FGetActionCheckState::CreateSP(this, &SSequencerPlayRateCombo::OnGetFrameLockedCheckState) ), NAME_None, EUserInterfaceActionType::ToggleButton )
341 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AdvancedOptions", "Advanced Options"), LOCTEXT("AdvancedOptions_Description", "Open advanced time-related properties for this sequence"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(SequencerWidget.Get(), &SSequencer::OpenTickResolutionOptions) ) )
350 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1091138"></a>

## SSequencerPlayRateCombo::OnCreateMenu::__anona48136200102

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.cpp, строка 264 · function

```
SSequencerPlayRateCombo::OnCreateMenu::__anona48136200102(const FCommonFrameRateInfo& A, const FCommonFrameRateInfo& B)
```

Лямбда AST · строки 264–266

```
263 Захват лямбды — [=]
265 Возвращает A.FrameRate.AsDecimal() < B.FrameRate.AsDecimal()
```

<a id="sym-1091139"></a>

## SSequencerPlayRateCombo::OnCreateMenu::__anona48136200202

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.cpp, строка 284 · function

```
SSequencerPlayRateCombo::OnCreateMenu::__anona48136200202
```

Лямбда AST · строки 284–284

```
284 Захват лямбды — [this]
284 Возвращает !GetIsSequenceReadOnly()
```

<a id="sym-1091140"></a>

## SSequencerPlayRateCombo::OnCreateMenu::__anona48136200302

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.cpp, строка 305 · function

```
SSequencerPlayRateCombo::OnCreateMenu::__anona48136200302(FMenuBuilder& InMenuBuilder)
```

Лямбда AST · строки 305–319

```
305 Захват лямбды — [this]
306 Если (WeakSequencerWidget.IsValid())
308   Если (!UToolMenus::Get()->IsMenuRegistered("Sequencer.TimeDisplayMenu"))
310     Объявляет — UToolMenu* Toolbar = UToolMenus::Get()->RegisterMenu("Sequencer.TimeDisplayMenu", NAME_None, EMultiBoxType::Menu);
311     Вызывает Toolbar->AddDynamicSection("DefaultFormats", FNewToolMenuDelegate::CreateStatic(&SSequencer::FillTimeDisplayFormatMenu))
314   Объявляет — USequencerToolMenuContext* ContextObject = NewObject<USequencerToolMenuContext>();
315   Записывает в ContextObject->WeakSequencer значение WeakSequencer
317   Вызывает InMenuBuilder.AddWidget(UToolMenus::Get()->GenerateWidget("Sequencer.TimeDisplayMenu", FToolMenuContext(ContextObject)), FText(), true, false)
```

<a id="sym-1091141"></a>

## SSequencerPlayRateCombo::OnCreateMenu::__anona48136200402

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.cpp, строка 334 · function

```
SSequencerPlayRateCombo::OnCreateMenu::__anona48136200402
```

Лямбда AST · строки 334–334

```
334 Захват лямбды — [this]
334 Возвращает !GetIsSequenceReadOnly()
```

<a id="sym-1091142"></a>

## SSequencerPlayRateCombo::PopulateIncompatibleRatesMenu

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.cpp, строка 353 · function

```
void SSequencerPlayRateCombo::PopulateIncompatibleRatesMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 353–381

```
355 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
356 Если (Sequencer.IsValid())
358   Объявляет — FFrameRate TickResolution = Sequencer->GetFocusedTickResolution();
360   Объявляет — TArray<FCommonFrameRateInfo> IncompatibleRates;
361   Перебор — for (const FCommonFrameRateInfo& Info : FCommonFrameRates::GetAll())
363     Если (!Info.FrameRate.IsMultipleOf(TickResolution))
365       Вызывает IncompatibleRates.Add(Info)
369   Вызывает IncompatibleRates.Sort( [=](const FCommonFrameRateInfo& A, const FCommonFrameRateInfo& B) { return A.FrameRate.AsDecimal() < B.FrameRate.AsDecimal(); } )
376   Перебор — for (const FCommonFrameRateInfo& Info : IncompatibleRates)
378     Вызывает AddMenuEntry(MenuBuilder, Info)
```

<a id="sym-1091143"></a>

## SSequencerPlayRateCombo::PopulateIncompatibleRatesMenu::__anona48136200502

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.cpp, строка 371 · function

```
SSequencerPlayRateCombo::PopulateIncompatibleRatesMenu::__anona48136200502(const FCommonFrameRateInfo& A, const FCommonFrameRateInfo& B)
```

Лямбда AST · строки 371–373

```
370 Захват лямбды — [=]
372 Возвращает A.FrameRate.AsDecimal() < B.FrameRate.AsDecimal()
```

<a id="sym-1091144"></a>

## SSequencerPlayRateCombo::PopulateClockSourceMenu

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.cpp, строка 383 · function

```
void SSequencerPlayRateCombo::PopulateClockSourceMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 383–452

```
385 Объявляет — static const FName MenuName("Sequencer.PlayRateCombo.ClockSource");
386 Если (!UToolMenus::Get()->IsMenuRegistered(MenuName))
388   Объявляет — UToolMenu* ClockSourceMenu = UToolMenus::Get()->RegisterMenu(MenuName, NAME_None, EMultiBoxType::Menu);
390   Вызывает ClockSourceMenu->AddDynamicSection("StandardClocks", FNewToolMenuDelegate::CreateStatic([](UToolMenu* InMenu){ USequencerClockSourceMenuContext* ContextObject = InMenu->FindContext<USequencerClockSourceMenuContext>(); TSharedPtr<SSequencerPlayRateCombo> Combo = ContextObject ? ContextObject->WeakSequencerCombo.Pin() : nullptr; TSharedPtr<ISequencer> Sequencer = Combo ? Combo->WeakSequencer.Pin() : nullptr; UMovieSceneSequence* RootSequence = Sequencer.IsValid() ? Sequencer->GetRootMovieSceneSequence() : nullptr; const UEnum* ClockSourceEnum = StaticEnum<EUpdateClockSource>(); check(ClockSourceEnum); if (RootSequence) { const bool IsFocusedOnRootSequence = Sequencer->GetRootMovieSceneSequence() == Sequencer->GetFocusedMovieSceneSequence(); for (int32 Index = 0; Index < ClockSourceEnum->NumEnums() - 1; Index++) { if (!ClockSourceEnum->HasMetaData(TEXT("Hidden"), Index)) { EUpdateClockSource Value = (EUpdateClockSource)ClockSourceEnum->GetValueByIndex(Index); if (Value == EUpdateClockSource::Custom) { FToolMenuEntry Item = FToolMenuEntry::InitSubMenu(NAME_None, ClockSourceEnum->GetDisplayNameTextByIndex(Index), ClockSourceEnum->GetToolTipTextByIndex(Index), FNewToolMenuChoice(FNewMenuDelegate::CreateSP(Combo.Get(), &SSequencerPlayRateCombo::PopulateCustomClockSourceMenu)), FToolUIActionChoice(FUIAction( FExecuteAction::CreateSP(Combo.Get(), &SSequencerPlayRateCombo::SetClockSource, Value), FCanExecuteAction::CreateLambda([Combo, IsFocusedOnRootSequence]{ return !Combo->GetIsSequenceReadOnly() && IsFocusedOnRootSequence; }), FIsActionChecked::CreateLambda([=]{ return RootSequence->GetMovieScene()->GetClockSource() == Value; }) )), EUserInterfaceActionType::RadioButton); InMenu->AddMenuEntry("StandardClocks", Item); } else { FToolMenuEntry Item = FToolMenuEntry::InitMenuEntry( NAME_None, ClockSourceEnum->GetDisplayNameTextByIndex(Index), ClockSourceEnum->GetToolTipTextByIndex(Index), FSlateIcon(), FToolUIActionChoice(FUIAction( FExecuteAction::CreateSP(Combo.Get(), &SSequencerPlayRateCombo::SetClockSource, Value), FCanExecuteAction::CreateLambda([Combo, IsFocusedOnRootSequence]{ return !Combo->GetIsSequenceReadOnly() && IsFocusedOnRootSequence; }), FIsActionChecked::CreateLambda([=]{ return RootSequence->GetMovieScene()->GetClockSource() == Value; }) )), EUserInterfaceActionType::RadioButton ); InMenu->AddMenuEntry("StandardClocks", Item); } } } FToolMenuEntry Sep = FToolMenuEntry::InitSeparator("ExtensionClockTypes"); InMenu->AddMenuEntry("StandardClocks", Sep); } }))
447 Объявляет — USequencerClockSourceMenuContext* ContextObject = NewObject<USequencerClockSourceMenuContext>();
448 Записывает в ContextObject->WeakSequencer значение WeakSequencer
449 Записывает в ContextObject->WeakSequencerCombo значение StaticCastWeakPtr<SSequencerPlayRateCombo>(AsWeak())
450 Объявляет — FToolMenuContext MenuContext(ContextObject);
451 Вызывает MenuBuilder.AddWidget(UToolMenus::Get()->GenerateWidget(MenuName, MenuContext), FText(), true, false)
```

<a id="sym-1091145"></a>

## SSequencerPlayRateCombo::PopulateClockSourceMenu::__anona48136200602

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.cpp, строка 390 · function

```
SSequencerPlayRateCombo::PopulateClockSourceMenu::__anona48136200602(UToolMenu* InMenu)
```

Лямбда AST · строки 390–445

```
390 Захват лямбды — []
391 Объявляет — USequencerClockSourceMenuContext* ContextObject = InMenu->FindContext<USequencerClockSourceMenuContext>();
392 Объявляет — TSharedPtr<SSequencerPlayRateCombo> Combo = ContextObject ? ContextObject->WeakSequencerCombo.Pin() : nullptr;
393 Объявляет — TSharedPtr<ISequencer> Sequencer = Combo ? Combo->WeakSequencer.Pin() : nullptr;
394 Объявляет — UMovieSceneSequence* RootSequence = Sequencer.IsValid() ? Sequencer->GetRootMovieSceneSequence() : nullptr;
396 Объявляет — const UEnum* ClockSourceEnum = StaticEnum<EUpdateClockSource>();
398 Вызывает check(ClockSourceEnum)
399 Если (RootSequence)
401   Объявляет — const bool IsFocusedOnRootSequence = Sequencer->GetRootMovieSceneSequence() == Sequencer->GetFocusedMovieSceneSequence();
403   Цикл — for (int32 Index = 0; Index < ClockSourceEnum->NumEnums() - 1; Index++)
405     Если (!ClockSourceEnum->HasMetaData(TEXT("Hidden"), Index))
407       Объявляет — EUpdateClockSource Value = (EUpdateClockSource)ClockSourceEnum->GetValueByIndex(Index);
409       Если (Value == EUpdateClockSource::Custom)
411         Объявляет — FToolMenuEntry Item = FToolMenuEntry::InitSubMenu(NAME_None, ClockSourceEnum->GetDisplayNameTextByIndex(Index), ClockSourceEnum->GetToolTipTextByIndex(Index), FNewToolMenuChoice(FNewMenuDelegate::CreateSP(Combo.Get(), &SSequencerPlayRateCombo::PopulateCustomClockSourceMenu)), FToolUIActionChoice(FUIAction( FExecuteAction::CreateSP(Combo.Get(), &SSequencerPlayRateCombo::SetClockSource, Value), FCanExecuteAction::CreateLambda([Combo, IsFocusedOnRootSequence]{ return !Combo->GetIsSequenceReadOnly() && IsFocusedOnRootSequence; }), FIsActionChecked::CreateLambda([=]{ return RootSequence->GetMovieScene()->GetClockSource() == Value; }) )), EUserInterfaceActionType::RadioButton);
422         Вызывает InMenu->AddMenuEntry("StandardClocks", Item)
424       Иначе
426         Объявляет — FToolMenuEntry Item = FToolMenuEntry::InitMenuEntry( NAME_None, ClockSourceEnum->GetDisplayNameTextByIndex(Index), ClockSourceEnum->GetToolTipTextByIndex(Index), FSlateIcon(), FToolUIActionChoice(FUIAction( FExecuteAction::CreateSP(Combo.Get(), &SSequencerPlayRateCombo::SetClockSource, Value), FCanExecuteAction::CreateLambda([Combo, IsFocusedOnRootSequence]{ return !Combo->GetIsSequenceReadOnly() && IsFocusedOnRootSequence; }), FIsActionChecked::CreateLambda([=]{ return RootSequence->GetMovieScene()->GetClockSource() == Value; }) )), EUserInterfaceActionType::RadioButton );
438         Вызывает InMenu->AddMenuEntry("StandardClocks", Item)
442   Объявляет — FToolMenuEntry Sep = FToolMenuEntry::InitSeparator("ExtensionClockTypes");
443   Вызывает InMenu->AddMenuEntry("StandardClocks", Sep)
```

<a id="sym-1091146"></a>

## SSequencerPlayRateCombo::PopulateClockSourceMenu::__anona48136200602::__anona48136200702

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.cpp, строка 417 · function

```
SSequencerPlayRateCombo::PopulateClockSourceMenu::__anona48136200602::__anona48136200702
```

Лямбда AST · строки 417–417

```
417 Захват лямбды — [Combo, IsFocusedOnRootSequence]
417 Возвращает !Combo->GetIsSequenceReadOnly() && IsFocusedOnRootSequence
```

<a id="sym-1091147"></a>

## SSequencerPlayRateCombo::PopulateClockSourceMenu::__anona48136200602::__anona48136200802

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.cpp, строка 418 · function

```
SSequencerPlayRateCombo::PopulateClockSourceMenu::__anona48136200602::__anona48136200802
```

Лямбда AST · строки 418–418

```
418 Захват лямбды — [=]
418 Возвращает RootSequence->GetMovieScene()->GetClockSource() == Value
```

<a id="sym-1091148"></a>

## SSequencerPlayRateCombo::PopulateClockSourceMenu::__anona48136200602::__anona48136200902

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.cpp, строка 433 · function

```
SSequencerPlayRateCombo::PopulateClockSourceMenu::__anona48136200602::__anona48136200902
```

Лямбда AST · строки 433–433

```
433 Захват лямбды — [Combo, IsFocusedOnRootSequence]
433 Возвращает !Combo->GetIsSequenceReadOnly() && IsFocusedOnRootSequence
```

<a id="sym-1091149"></a>

## SSequencerPlayRateCombo::PopulateClockSourceMenu::__anona48136200602::__anona48136200a02

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.cpp, строка 434 · function

```
SSequencerPlayRateCombo::PopulateClockSourceMenu::__anona48136200602::__anona48136200a02
```

Лямбда AST · строки 434–434

```
434 Захват лямбды — [=]
434 Возвращает RootSequence->GetMovieScene()->GetClockSource() == Value
```

<a id="sym-1091150"></a>

## SSequencerPlayRateCombo::PopulateCustomClockSourceMenu

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.cpp, строка 454 · function

```
void SSequencerPlayRateCombo::PopulateCustomClockSourceMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 454–537

```
456 Объявляет — auto ActorClockSourceMenu = [this](FMenuBuilder& ActorMenuBuilder) { auto IsActorValid = [](const AActor* Actor) { if (!Actor) { return false; } if (Actor->GetClass()->ImplementsInterface(UMovieSceneCustomClockSource::StaticClass())) { return true; } TArray<UActorComponent*> ComponentsWithClockSource = Actor->GetComponentsByInterface(UMovieSceneCustomClockSource::StaticClass()); if (ComponentsWithClockSource.Num() > 0) { return true; } return false; }; // Set up a menu entry to assign an actor to the object binding node FSceneOutlinerInitializationOptions InitOptions; // We hide the header row to keep the UI compact. InitOptions.bShowHeaderRow = false; InitOptions.bShowSearchBox = true; InitOptions.bShowCreateNewFolder = false; InitOptions.bFocusSearchBoxWhenOpened = true; // Only want the actor label column InitOptions.ColumnMap.Add(FSceneOutlinerBuiltInColumnTypes::Label(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 0)); // Only display actors that are not possessed already InitOptions.Filters->AddFilterPredicate<FActorTreeItem>(FActorTreeItem::FFilterPredicate::CreateLambda( IsActorValid ) ); TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin(); const float WidthOverride = SequencerPtr.IsValid() ? SequencerPtr->GetSequencerSettings()->GetAssetBrowserWidth() : 500.f; const float HeightOverride = SequencerPtr.IsValid() ? SequencerPtr->GetSequencerSettings()->GetAssetBrowserHeight() : 400.f; // actor selector to allow the user to choose an actor FSceneOutlinerModule& SceneOutlinerModule = FModuleManager::LoadModuleChecked<FSceneOutlinerModule>("SceneOutliner"); ActorMenuBuilder.AddWidget( SNew(SBox) .WidthOverride(WidthOverride) .HeightOverride(HeightOverride) [ SceneOutlinerModule.CreateActorPicker(InitOptions, FOnActorPicked::CreateLambda([this](AActor* In){ this->SetCustomClockSource(In); })) ], FText(), true /*bNoIndent*/ ); };
511 Объявляет — auto AssetClockSourceMenu = [this](FMenuBuilder& ActorMenuBuilder) { FAssetPickerConfig AssetPickerConfig; AssetPickerConfig.Filter.ClassPaths.Add(UMovieSceneCustomClockSource::StaticClass()->GetClassPathName()); AssetPickerConfig.bAllowNullSelection = false; AssetPickerConfig.Filter.bRecursiveClasses = true; AssetPickerConfig.OnAssetSelected = FOnAssetSelected::CreateLambda([this](const FAssetData& In){ this->SetCustomClockSource(In.GetAsset()); }); AssetPickerConfig.InitialAssetViewType = EAssetViewType::List; AssetPickerConfig.bAllowDragging = false; FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser")); ActorMenuBuilder.AddWidget( SNew(SBox) .WidthOverride(300) .HeightOverride(300) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ], FText(), true /*bNoIndent*/ ); };
535 Вызывает MenuBuilder.AddSubMenu(LOCTEXT("ActorClockSource", "Actors"), FText(), FNewMenuDelegate::CreateLambda(ActorClockSourceMenu))
536 Вызывает MenuBuilder.AddSubMenu(LOCTEXT("AssetClockSource", "Assets"), FText(), FNewMenuDelegate::CreateLambda(AssetClockSourceMenu))
```

<a id="sym-1091151"></a>

## SSequencerPlayRateCombo::PopulateCustomClockSourceMenu::__anona48136200b02

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.cpp, строка 457 · function

```
SSequencerPlayRateCombo::PopulateCustomClockSourceMenu::__anona48136200b02(FMenuBuilder& ActorMenuBuilder)
```

Лямбда AST · строки 457–509

```
456 Захват лямбды — [this]
458 Объявляет — auto IsActorValid = [](const AActor* Actor) { if (!Actor) { return false; } if (Actor->GetClass()->ImplementsInterface(UMovieSceneCustomClockSource::StaticClass())) { return true; } TArray<UActorComponent*> ComponentsWithClockSource = Actor->GetComponentsByInterface(UMovieSceneCustomClockSource::StaticClass()); if (ComponentsWithClockSource.Num() > 0) { return true; } return false; };
480 Объявляет — FSceneOutlinerInitializationOptions InitOptions;
483 Записывает в InitOptions.bShowHeaderRow значение false
484 Записывает в InitOptions.bShowSearchBox значение true
485 Записывает в InitOptions.bShowCreateNewFolder значение false
486 Записывает в InitOptions.bFocusSearchBoxWhenOpened значение true
488 Вызывает InitOptions.ColumnMap.Add(FSceneOutlinerBuiltInColumnTypes::Label(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 0))
491 Вызывает InitOptions.Filters->AddFilterPredicate<FActorTreeItem>(FActorTreeItem::FFilterPredicate::CreateLambda( IsActorValid ) )
493 Объявляет — TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin();
494 Объявляет — const float WidthOverride = SequencerPtr.IsValid() ? SequencerPtr->GetSequencerSettings()->GetAssetBrowserWidth() : 500.f;
495 Объявляет — const float HeightOverride = SequencerPtr.IsValid() ? SequencerPtr->GetSequencerSettings()->GetAssetBrowserHeight() : 400.f;
498 Объявляет — FSceneOutlinerModule& SceneOutlinerModule = FModuleManager::LoadModuleChecked<FSceneOutlinerModule>("SceneOutliner");
499 Вызывает ActorMenuBuilder.AddWidget( SNew(SBox) .WidthOverride(WidthOverride) .HeightOverride(HeightOverride) [ SceneOutlinerModule.CreateActorPicker(InitOptions, FOnActorPicked::CreateLambda([this](AActor* In){ this->SetCustomClockSource(In); })) ], FText(), true /*bNoIndent*/ )
```

<a id="sym-1091152"></a>

## SSequencerPlayRateCombo::PopulateCustomClockSourceMenu::__anona48136200b02::__anona48136200c02

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.cpp, строка 459 · function

```
SSequencerPlayRateCombo::PopulateCustomClockSourceMenu::__anona48136200b02::__anona48136200c02(const AActor* Actor)
```

Лямбда AST · строки 459–477

```
458 Захват лямбды — []
460 Если (!Actor)
462   Возвращает false
465 Если (Actor->GetClass()->ImplementsInterface(UMovieSceneCustomClockSource::StaticClass()))
467   Возвращает true
470 Объявляет — TArray<UActorComponent*> ComponentsWithClockSource = Actor->GetComponentsByInterface(UMovieSceneCustomClockSource::StaticClass());
471 Если (ComponentsWithClockSource.Num() > 0)
473   Возвращает true
476 Возвращает false
```

<a id="sym-1091153"></a>

## SSequencerPlayRateCombo::PopulateCustomClockSourceMenu::__anona48136200b02::__anona48136200d02

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.cpp, строка 504 · function

```
SSequencerPlayRateCombo::PopulateCustomClockSourceMenu::__anona48136200b02::__anona48136200d02(AActor* In)
```

Лямбда AST · строки 504–504

```
504 Захват лямбды — [this]
504 Вызывает this->SetCustomClockSource(In)
```

<a id="sym-1091154"></a>

## SSequencerPlayRateCombo::PopulateCustomClockSourceMenu::__anona48136200e02

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.cpp, строка 512 · function

```
SSequencerPlayRateCombo::PopulateCustomClockSourceMenu::__anona48136200e02(FMenuBuilder& ActorMenuBuilder)
```

Лямбда AST · строки 512–533

```
511 Захват лямбды — [this]
513 Объявляет — FAssetPickerConfig AssetPickerConfig;
514 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UMovieSceneCustomClockSource::StaticClass()->GetClassPathName())
515 Записывает в AssetPickerConfig.bAllowNullSelection значение false
516 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
517 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateLambda([this](const FAssetData& In){ this->SetCustomClockSource(In.GetAsset()); })
518 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
519 Записывает в AssetPickerConfig.bAllowDragging значение false
521 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
523 Вызывает ActorMenuBuilder.AddWidget( SNew(SBox) .WidthOverride(300) .HeightOverride(300) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ], FText(), true /*bNoIndent*/ )
```

<a id="sym-1091155"></a>

## SSequencerPlayRateCombo::PopulateCustomClockSourceMenu::__anona48136200e02::__anona48136200f02

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.cpp, строка 517 · function

```
SSequencerPlayRateCombo::PopulateCustomClockSourceMenu::__anona48136200e02::__anona48136200f02(const FAssetData& In)
```

Лямбда AST · строки 517–517

```
517 Захват лямбды — [this]
517 Вызывает this->SetCustomClockSource(In.GetAsset())
```

<a id="sym-1091156"></a>

## SSequencerPlayRateCombo::AddMenuEntry

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.cpp, строка 539 · function

```
void SSequencerPlayRateCombo::AddMenuEntry(FMenuBuilder & MenuBuilder,const FCommonFrameRateInfo & Info)
```

AST · строки 539–553

```
541 Вызывает MenuBuilder.AddMenuEntry( Info.DisplayName, Info.Description, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SSequencerPlayRateCombo::SetDisplayRate, Info.FrameRate), FCanExecuteAction::CreateLambda([this]{ return !GetIsSequenceReadOnly(); }), FIsActionChecked::CreateSP(this, &SSequencerPlayRateCombo::IsSameDisplayRate, Info.FrameRate) ), NAME_None, EUserInterfaceActionType::RadioButton )
```

<a id="sym-1091157"></a>

## SSequencerPlayRateCombo::AddMenuEntry::__anona48136201002

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.cpp, строка 547 · function

```
SSequencerPlayRateCombo::AddMenuEntry::__anona48136201002
```

Лямбда AST · строки 547–547

```
547 Захват лямбды — [this]
547 Возвращает !GetIsSequenceReadOnly()
```

<a id="sym-1091158"></a>

## SSequencerPlayRateCombo::SetClockSource

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.cpp, строка 555 · function

```
void SSequencerPlayRateCombo::SetClockSource(EUpdateClockSource NewClockSource)
```

AST · строки 555–575

```
557 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
558 Объявляет — UMovieSceneSequence* RootSequence = Sequencer.IsValid() ? Sequencer->GetRootMovieSceneSequence() : nullptr;
559 Если (RootSequence)
561   Объявляет — UMovieScene* MovieScene = RootSequence->GetMovieScene();
563   Если (MovieScene->IsReadOnly())
565     Завершает вызов без значения
568   Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("SetClockSource", "Set Clock Source"));
570   Вызывает MovieScene->Modify()
571   Вызывает MovieScene->SetClockSource(NewClockSource)
573   Вызывает Sequencer->ResetTimeController()
```

<a id="sym-1091159"></a>

## SSequencerPlayRateCombo::SetCustomClockSource

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.cpp, строка 577 · function

```
void SSequencerPlayRateCombo::SetCustomClockSource(UObject * InClockSource)
```

AST · строки 577–606

```
579 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
580 Объявляет — UMovieSceneSequence* RootSequence = Sequencer.IsValid() ? Sequencer->GetRootMovieSceneSequence() : nullptr;
581 Если (RootSequence && InClockSource)
583   Объявляет — UMovieScene* MovieScene = RootSequence->GetMovieScene();
585   Если (MovieScene->IsReadOnly())
587     Завершает вызов без значения
590   Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("SetClockSource", "Set Clock Source"));
592   Вызывает MovieScene->Modify()
594   Объявляет — UMovieSceneExternalClock* External = MovieScene->GetCustomClockAs<UMovieSceneExternalClock>();
595   Если (External == nullptr)
597     Записывает в External значение NewObject<UMovieSceneExternalClock>(MovieScene)
598     Вызывает MovieScene->SetCustomClock(External)
601   Вызывает External->Modify()
602   Записывает в External->CustomClockSourcePath значение InClockSource
604   Вызывает Sequencer->ResetTimeController()
```

<a id="sym-1091160"></a>

## SSequencerPlayRateCombo::GetClockSourceVisibility

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.cpp, строка 608 · function

```
EVisibility SSequencerPlayRateCombo::GetClockSourceVisibility() const
```

AST · строки 608–622

```
610 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
611 Объявляет — UMovieSceneSequence* RootSequence = Sequencer.IsValid() ? Sequencer->GetRootMovieSceneSequence() : nullptr;
612 Если (RootSequence)
614   Объявляет — UMovieScene* MovieScene = RootSequence->GetMovieScene();
616   Если (MovieScene && MovieScene->GetClockSource() != EUpdateClockSource::Tick)
618     Возвращает EVisibility::Visible
621 Возвращает EVisibility::Hidden
```

<a id="sym-1091161"></a>

## SSequencerPlayRateCombo::GetClockSourceImage

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.cpp, строка 624 · function

```
const FSlateBrush * SSequencerPlayRateCombo::GetClockSourceImage() const
```

AST · строки 624–656

```
626 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
627 Объявляет — UMovieSceneSequence* RootSequence = Sequencer.IsValid() ? Sequencer->GetRootMovieSceneSequence() : nullptr;
628 Если (RootSequence)
630   Объявляет — UMovieScene* MovieScene = RootSequence->GetMovieScene();
632   Если (MovieScene)
634     Выбор ветви — switch (MovieScene->GetClockSource())
636       Ветка EUpdateClockSource::Tick
637         Возвращает nullptr
638       Ветка EUpdateClockSource::Platform
639         Возвращает FAppStyle::GetBrush("Sequencer.ClockSource.Platform")
640       Ветка EUpdateClockSource::Audio
641         Возвращает FAppStyle::GetBrush("Sequencer.ClockSource.Audio")
642       Ветка EUpdateClockSource::RelativeTimecode
643         Возвращает FAppStyle::GetBrush("Sequencer.ClockSource.RelativeTimecode")
644       Ветка EUpdateClockSource::Timecode
645         Возвращает FAppStyle::GetBrush("Sequencer.ClockSource.Timecode")
646       Ветка EUpdateClockSource::PlayEveryFrame
647         Возвращает FAppStyle::GetBrush("Sequencer.ClockSource.PlayEveryFrame")
648       Ветка EUpdateClockSource::Custom
649         Возвращает FAppStyle::GetBrush("Sequencer.ClockSource.Custom")
650       Ветка default
651         Возвращает nullptr
655 Возвращает nullptr
```

<a id="sym-1091162"></a>

## SSequencerPlayRateCombo::SetDisplayRate

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.cpp, строка 659 · function

```
void SSequencerPlayRateCombo::SetDisplayRate(FFrameRate InFrameRate)
```

AST · строки 659–694

```
661 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
662 Объявляет — UMovieSceneSequence* FocusedSequence = Sequencer.IsValid() ? Sequencer->GetFocusedMovieSceneSequence() : nullptr;
663 Если (FocusedSequence)
665   Объявляет — UMovieScene* MovieScene = FocusedSequence->GetMovieScene();
666   Если (MovieScene->IsReadOnly())
668     Завершает вызов без значения
671   Объявляет — FScopedTransaction ScopedTransaction(FText::Format(LOCTEXT("SetDisplayRate", "Set Display Rate to {0}"), InFrameRate.ToPrettyText()));
673   Вызывает MovieScene->Modify()
674   Вызывает MovieScene->SetDisplayRate(InFrameRate)
676   Объявляет — TArray<UMovieScene*> DescendantMovieScenes;
677   Вызывает MovieSceneHelpers::GetDescendantMovieScenes(FocusedSequence, DescendantMovieScenes)
679   Перебор — for (UMovieScene* DescendantMovieScene : DescendantMovieScenes)
681     Если (DescendantMovieScene && InFrameRate != DescendantMovieScene->GetDisplayRate())
683       Если (!DescendantMovieScene->IsReadOnly())
685         Вызывает DescendantMovieScene->Modify()
686         Вызывает DescendantMovieScene->SetDisplayRate(InFrameRate)
693 Вызывает Sequencer->SetLocalTime(Sequencer->GetLocalTime().Time, ESnapTimeMode::STM_Interval)
```

<a id="sym-1091163"></a>

## SSequencerPlayRateCombo::GetDisplayRate

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.cpp, строка 696 · function

```
FFrameRate SSequencerPlayRateCombo::GetDisplayRate() const
```

AST · строки 696–700

```
698 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
699 Возвращает Sequencer.IsValid() ? Sequencer->GetFocusedDisplayRate() : FFrameRate()
```

<a id="sym-1091164"></a>

## SSequencerPlayRateCombo::IsSameDisplayRate

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.cpp, строка 702 · function

```
bool SSequencerPlayRateCombo::IsSameDisplayRate(FFrameRate InFrameRate) const
```

AST · строки 702–705

```
704 Возвращает GetDisplayRate() == InFrameRate
```

<a id="sym-1091165"></a>

## SSequencerPlayRateCombo::GetFrameRateText

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.cpp, строка 707 · function

```
FText SSequencerPlayRateCombo::GetFrameRateText() const
```

AST · строки 707–712

```
709 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
711 Возвращает Sequencer.IsValid() ? Sequencer->GetFocusedDisplayRate().ToPrettyText() : FText()
```

<a id="sym-1091166"></a>

## SSequencerPlayRateCombo::GetToolTipText

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.cpp, строка 714 · function

```
FText SSequencerPlayRateCombo::GetToolTipText() const
```

AST · строки 714–737

```
716 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
717 Объявляет — UMovieSceneSequence* FocusedSequence = Sequencer.IsValid() ? Sequencer->GetFocusedMovieSceneSequence() : nullptr;
718 Объявляет — UMovieScene* FocusedMovieScene = FocusedSequence ? FocusedSequence->GetMovieScene() : nullptr;
720 Если (FocusedMovieScene)
722   Объявляет — FFrameRate DisplayRate = FocusedMovieScene->GetDisplayRate();
723   Объявляет — FFrameRate TickResolution = FocusedMovieScene->GetTickResolution();
725   Объявляет — const FCommonFrameRateInfo* DisplayRateInfo = FCommonFrameRates::Find(DisplayRate);
726   Объявляет — const FCommonFrameRateInfo* TickResolutionInfo = FCommonFrameRates::Find(TickResolution);
728   Объявляет — FText DisplayRateText = DisplayRateInfo ? DisplayRateInfo->DisplayName : FText::Format(LOCTEXT("DisplayRateFormat", "{0} fps"), DisplayRate.AsDecimal());
729   Объявляет — FText TickResolutionText = TickResolutionInfo ? TickResolutionInfo->DisplayName : FText::Format(LOCTEXT("TickResolutionFormat", "{0} ticks every second"), TickResolution.AsDecimal());
731   Возвращает FocusedMovieScene->GetEvaluationType() == EMovieSceneEvaluationType::FrameLocked ? FText::Format(LOCTEXT("ToolTip_Format_FrameLocked", "This sequence is locked at runtime to {0} and uses an underlying tick resolution of {1}."), DisplayRateText, TickResolutionText) : FText::Format(LOCTEXT("ToolTip_Format", "This sequence is being presented as {0} and uses an underlying tick resolution of {1}."), DisplayRateText, TickResolutionText)
736 Возвращает FText()
```

<a id="sym-1091167"></a>

## SSequencerPlayRateCombo::OnToggleFrameLocked

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.cpp, строка 740 · function

```
void SSequencerPlayRateCombo::OnToggleFrameLocked()
```

AST · строки 740–764

```
742 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
743 Объявляет — UMovieSceneSequence* FocusedSequence = Sequencer.IsValid() ? Sequencer->GetFocusedMovieSceneSequence() : nullptr;
744 Объявляет — UMovieScene* FocusedMovieScene = FocusedSequence ? FocusedSequence->GetMovieScene() : nullptr;
746 Если (FocusedMovieScene)
748   Если (FocusedMovieScene->IsReadOnly())
750     Завершает вызов без значения
753   Объявляет — EMovieSceneEvaluationType NewType = FocusedMovieScene->GetEvaluationType() == EMovieSceneEvaluationType::WithSubFrames ? EMovieSceneEvaluationType::FrameLocked : EMovieSceneEvaluationType::WithSubFrames;
757   Объявляет — FScopedTransaction ScopedTransaction(NewType == EMovieSceneEvaluationType::FrameLocked ? LOCTEXT("FrameLockedTransaction", "Lock to Display Rate at Runtime") : LOCTEXT("WithSubFramesTransaction", "Unlock to runtime frame rate"));
761   Вызывает FocusedMovieScene->Modify()
762   Вызывает FocusedMovieScene->SetEvaluationType(NewType)
```

<a id="sym-1091168"></a>

## SSequencerPlayRateCombo::OnGetFrameLockedCheckState

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.cpp, строка 766 · function

```
ECheckBoxState SSequencerPlayRateCombo::OnGetFrameLockedCheckState() const
```

AST · строки 766–773

```
768 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
769 Объявляет — UMovieSceneSequence* FocusedSequence = Sequencer.IsValid() ? Sequencer->GetFocusedMovieSceneSequence() : nullptr;
770 Объявляет — UMovieScene* FocusedMovieScene = FocusedSequence ? FocusedSequence->GetMovieScene() : nullptr;
772 Возвращает FocusedMovieScene && FocusedMovieScene->GetEvaluationType() == EMovieSceneEvaluationType::FrameLocked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1091169"></a>

## SSequencerPlayRateCombo::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.h, строка 24 · function

```
SSequencerPlayRateCombo::SLATE_BEGIN_ARGS(SSequencerPlayRateCombo)
```

AST · строки 24–28

```
25 Инициализирует — : _StyleSet(&FAppStyle::Get()) , _BlockLocation(EMultiBlockLocation::None) , _StyleName("SlimToolBar")
28 Пустое тело функции.
```

<a id="sym-1091170"></a>

## SSequencerPlayRateCombo::SLATE_ARGUMENT

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.h, строка 30 · prototype

```
SSequencerPlayRateCombo::SLATE_ARGUMENT(const ISlateStyle *,StyleSet)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1091171"></a>

## SSequencerPlayRateCombo::GetFrameRateText

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.h, строка 42 · prototype

```
FText SSequencerPlayRateCombo::GetFrameRateText() const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091165)

<a id="sym-1091172"></a>

## SSequencerPlayRateCombo::GetToolTipText

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.h, строка 43 · prototype

```
FText SSequencerPlayRateCombo::GetToolTipText() const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091166)

<a id="sym-1091173"></a>

## SSequencerPlayRateCombo::OnCreateMenu

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.h, строка 45 · prototype

```
TSharedRef<SWidget> SSequencerPlayRateCombo::OnCreateMenu()
```

[Разбор связанной реализации](symbols-1092.md#sym-1091137)

<a id="sym-1091174"></a>

## SSequencerPlayRateCombo::PopulateIncompatibleRatesMenu

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.h, строка 46 · prototype

```
void SSequencerPlayRateCombo::PopulateIncompatibleRatesMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091142)

<a id="sym-1091175"></a>

## SSequencerPlayRateCombo::PopulateClockSourceMenu

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.h, строка 47 · prototype

```
void SSequencerPlayRateCombo::PopulateClockSourceMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091144)

<a id="sym-1091176"></a>

## SSequencerPlayRateCombo::PopulateCustomClockSourceMenu

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.h, строка 48 · prototype

```
void SSequencerPlayRateCombo::PopulateCustomClockSourceMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091150)

<a id="sym-1091177"></a>

## SSequencerPlayRateCombo::AddMenuEntry

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.h, строка 49 · prototype

```
void SSequencerPlayRateCombo::AddMenuEntry(FMenuBuilder & MenuBuilder,const FCommonFrameRateInfo & Info)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091156)

<a id="sym-1091178"></a>

## SSequencerPlayRateCombo::SetCustomClockSource

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.h, строка 51 · prototype

```
void SSequencerPlayRateCombo::SetCustomClockSource(UObject * Object)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091159)

<a id="sym-1091179"></a>

## SSequencerPlayRateCombo::OnToggleFrameLocked

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.h, строка 53 · prototype

```
void SSequencerPlayRateCombo::OnToggleFrameLocked()
```

[Разбор связанной реализации](symbols-1092.md#sym-1091167)

<a id="sym-1091180"></a>

## SSequencerPlayRateCombo::OnGetFrameLockedCheckState

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.h, строка 54 · prototype

```
ECheckBoxState SSequencerPlayRateCombo::OnGetFrameLockedCheckState() const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091168)

<a id="sym-1091181"></a>

## SSequencerPlayRateCombo::SetDisplayRate

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.h, строка 56 · prototype

```
void SSequencerPlayRateCombo::SetDisplayRate(FFrameRate InFrameRate)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091162)

<a id="sym-1091182"></a>

## SSequencerPlayRateCombo::GetDisplayRate

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.h, строка 57 · prototype

```
FFrameRate SSequencerPlayRateCombo::GetDisplayRate() const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091163)

<a id="sym-1091183"></a>

## SSequencerPlayRateCombo::IsSameDisplayRate

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.h, строка 58 · prototype

```
bool SSequencerPlayRateCombo::IsSameDisplayRate(FFrameRate InFrameRate) const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091164)

<a id="sym-1091184"></a>

## SSequencerPlayRateCombo::SetClockSource

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.h, строка 60 · prototype

```
void SSequencerPlayRateCombo::SetClockSource(EUpdateClockSource NewClockSource)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091158)

<a id="sym-1091185"></a>

## SSequencerPlayRateCombo::GetFrameRateIsMultipleOfErrorDescription

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.h, строка 62 · prototype

```
FText SSequencerPlayRateCombo::GetFrameRateIsMultipleOfErrorDescription() const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091134)

<a id="sym-1091186"></a>

## SSequencerPlayRateCombo::GetFrameRateMismatchErrorDescription

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.h, строка 63 · prototype

```
FText SSequencerPlayRateCombo::GetFrameRateMismatchErrorDescription() const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091135)

<a id="sym-1091187"></a>

## SSequencerPlayRateCombo::GetFrameLockedVisibility

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.h, строка 65 · prototype

```
EVisibility SSequencerPlayRateCombo::GetFrameLockedVisibility() const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091131)

<a id="sym-1091188"></a>

## SSequencerPlayRateCombo::GetFrameRateIsMultipleOfErrorVisibility

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.h, строка 66 · prototype

```
EVisibility SSequencerPlayRateCombo::GetFrameRateIsMultipleOfErrorVisibility() const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091132)

<a id="sym-1091189"></a>

## SSequencerPlayRateCombo::GetFrameRateMismatchErrorVisibility

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.h, строка 67 · prototype

```
EVisibility SSequencerPlayRateCombo::GetFrameRateMismatchErrorVisibility() const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091133)

<a id="sym-1091190"></a>

## SSequencerPlayRateCombo::GetClockSourceVisibility

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.h, строка 69 · prototype

```
EVisibility SSequencerPlayRateCombo::GetClockSourceVisibility() const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091160)

<a id="sym-1091191"></a>

## SSequencerPlayRateCombo::GetClockSourceImage

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.h, строка 70 · prototype

```
const FSlateBrush * SSequencerPlayRateCombo::GetClockSourceImage() const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091161)

<a id="sym-1091192"></a>

## SSequencerPlayRateCombo::GetIsSequenceReadOnly

Source/Editor/Sequencer/Private/SSequencerPlayRateCombo.h, строка 72 · prototype

```
bool SSequencerPlayRateCombo::GetIsSequenceReadOnly() const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091136)

<a id="sym-1091193"></a>

## UE::Sequencer::FEasingCurvePoint::FEasingCurvePoint

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 60 · function

```
UE::Sequencer::FEasingCurvePoint::FEasingCurvePoint(FVector2D InLocation,const FLinearColor & InPointColor)
```

AST · строки 60–60

```
60 Инициализирует — : Location(InLocation), Color(InPointColor)
60 Пустое тело функции.
```

<a id="sym-1091194"></a>

## UE::Sequencer::IsSectionToKey

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 68 · function

```
bool UE::Sequencer::IsSectionToKey(const UMovieSceneTrack * Track,UMovieSceneSection * SectionObject)
```

AST · строки 68–76

```
70 Если (const IMovieSceneSectionsToKey* MultipleSectionsToKey = Cast<IMovieSceneSectionsToKey>(Track))
72   Объявляет — TArray<TWeakObjectPtr<UMovieSceneSection>> SectionsToKey = MultipleSectionsToKey->GetSectionsToKey();
73   Возвращает SectionsToKey.Contains(SectionObject)
75 Возвращает (Track->GetSectionToKey() == SectionObject)
```

<a id="sym-1091195"></a>

## UE::Sequencer::FSequencerSectionPainterImpl::FSequencerSectionPainterImpl

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 80 · function

```
UE::Sequencer::FSequencerSectionPainterImpl::FSequencerSectionPainterImpl(FSequencer & InSequencer,TSharedPtr<FTrackAreaViewModel> InTrackAreaViewModel,TSharedPtr<FSectionModel> InSection,FSlateWindowElementList & _OutDrawElements,const FGeometry & InSectionGeometry,const SSequencerSection & InSectionWidget)
```

AST · строки 80–96

```
81 Инициализирует — : FSequencerSectionPainter(_OutDrawElements, InSectionGeometry, InSection) , Sequencer(InSequencer) , SectionWidget(InSectionWidget) , TimeToPixelConverter(*InSectionWidget.GetTimeToPixel()) , TrackAreaViewModel(InTrackAreaViewModel) , bClipRectEnabled(false)
88 Вызывает CalculateSelectionColor()
90 Объявляет — const ISequencerEditTool* EditTool = TrackAreaViewModel->GetEditTool();
91 Записывает в Hotspot значение EditTool ? EditTool->GetDragHotspot() : nullptr
92 Если (!Hotspot)
94   Записывает в Hotspot значение TrackAreaViewModel->GetHotspot()
```

<a id="sym-1091196"></a>

## UE::Sequencer::FSequencerSectionPainterImpl::GetFinalTintColor

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 98 · function

```
FLinearColor UE::Sequencer::FSequencerSectionPainterImpl::GetFinalTintColor(const FLinearColor & Tint) const
```

AST · строки 98–110

```
100 Объявляет — FLinearColor FinalTint = STrackAreaView::BlendDefaultTrackColor(Tint);
101 Если (bIsHighlighted && SectionModel->GetRange() != TRange<FFrameNumber>::All())
103   Объявляет — float Lum = FinalTint.GetLuminance() * 0.2f;
104   Записывает в FinalTint значение FinalTint + FLinearColor(Lum, Lum, Lum, 0.f)
107 Обновляет FinalTint.A операцией *= с GhostAlpha
109 Возвращает FinalTint
```

<a id="sym-1091197"></a>

## UE::Sequencer::FSequencerSectionPainterImpl::PaintSectionBackground

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 112 · function

```
int32 UE::Sequencer::FSequencerSectionPainterImpl::PaintSectionBackground(const FLinearColor & Tint)
```

AST · строки 112–332

```
114 Объявляет — using namespace UE::MovieScene;
116 Объявляет — const USequencerSettings* const SequencerSettings = Sequencer.GetSequencerSettings();
117 Вызывает check(SequencerSettings)
119 Объявляет — TRange<FFrameNumber> SectionRange = SectionModel->GetRange();
121 Объявляет — const ESlateDrawEffect DrawEffects = bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
125 Объявляет — static const FSlateBrush* CollapsedSectionBackgroundBrush = FAppStyle::GetBrush("Sequencer.Section.Background_Collapsed");
126 Объявляет — static const FSlateBrush* SectionHeaderBackgroundBrush = FAppStyle::GetBrush("Sequencer.Section.Background_Header");
127 Объявляет — static const FSlateBrush* SectionContentsBackgroundBrush = FAppStyle::GetBrush("Sequencer.Section.Background_Contents");
129 Объявляет — static const FSlateBrush* CollapsedSelectedSectionOverlay = FAppStyle::GetBrush("Sequencer.Section.CollapsedSelectedSectionOverlay");
130 Объявляет — static const FSlateBrush* SectionHeaderSelectedSectionOverlay = FAppStyle::GetBrush("Sequencer.Section.SectionHeaderSelectedSectionOverlay");
132 Объявляет — FLinearColor FinalTint = GetFinalTintColor(Tint);
135 Объявляет — const float InfiniteLowerOffset = SectionRange.GetLowerBound().IsClosed() ? 0.f : 100.f;
136 Объявляет — const float InfiniteSizeOffset = InfiniteLowerOffset + (SectionRange.GetUpperBound().IsClosed() ? 0.f : 100.f);
138 Объявляет — FGeometry ExpandedSectionGeometry = SectionGeometry.MakeChild( SectionGeometry.GetLocalSize() + FVector2D(InfiniteSizeOffset, 0.f), FSlateLayoutTransform(FVector2D(-InfiniteLowerOffset, 0.f)) );
143 Если (SequencerSettings->ShouldShowPrePostRoll())
145   Объявляет — TOptional<FSlateClippingState> PreviousClipState = DrawElements.GetClippingState();
146   Если (PreviousClipState.IsSet())
148     Вызывает DrawElements.PopClip()
151   Объявляет — static const FSlateBrush* PreRollBrush = FAppStyle::GetBrush("Sequencer.Section.PreRoll");
152   Объявляет — float BrushHeight = 16.f, BrushWidth = 10.f;
154   Если (SectionRange.GetLowerBound().IsClosed())
156     Объявляет — FFrameNumber SectionStartTime = DiscreteInclusiveLower(SectionRange);
157     Объявляет — FFrameNumber PreRollStartTime = SectionStartTime - SectionModel->GetPreRollFrames();
159     Объявляет — const float PreRollPx = TimeToPixelConverter.FrameToPixel(SectionStartTime) - TimeToPixelConverter.FrameToPixel(PreRollStartTime);
160     Если (PreRollPx > 0)
162       Объявляет — const float RoundedPreRollPx = (int(PreRollPx / BrushWidth)+1) * BrushWidth;
165       Объявляет — FGeometry PreRollArea = SectionGeometry.MakeChild( FVector2D(RoundedPreRollPx, BrushHeight), FSlateLayoutTransform(FVector2D(-PreRollPx, (SectionGeometry.GetLocalSize().Y - BrushHeight)*.5f)) );
170       Вызывает FSlateDrawElement::MakeBox( DrawElements, LayerId, PreRollArea.ToPaintGeometry(), PreRollBrush, DrawEffects )
180   Если (SectionRange.GetUpperBound().IsClosed())
182     Объявляет — FFrameNumber SectionEndTime = DiscreteExclusiveUpper(SectionRange.GetUpperBound());
183     Объявляет — FFrameNumber PostRollEndTime = SectionEndTime + SectionModel->GetPostRollFrames();
185     Объявляет — const float PostRollPx = TimeToPixelConverter.FrameToPixel(PostRollEndTime) - TimeToPixelConverter.FrameToPixel(SectionEndTime);
186     Если (PostRollPx > 0)
188       Объявляет — const float RoundedPostRollPx = (int(PostRollPx / BrushWidth)+1) * BrushWidth;
189       Объявляет — const float Difference = RoundedPostRollPx - PostRollPx;
192       Объявляет — FGeometry PostRollArea = SectionGeometry.MakeChild( FVector2D(RoundedPostRollPx, BrushHeight), FSlateLayoutTransform(FVector2D(SectionGeometry.GetLocalSize().X - Difference, (SectionGeometry.GetLocalSize().Y - BrushHeight)*.5f)) );
197       Вызывает FSlateDrawElement::MakeBox( DrawElements, LayerId, PostRollArea.ToPaintGeometry(), PreRollBrush, DrawEffects )
207   Если (PreviousClipState.IsSet())
209     Вызывает DrawElements.GetClippingManager().PushClippingState(PreviousClipState.GetValue())
215 Объявляет — TViewModelPtr<IOutlinerExtension> Outliner = SectionModel->FindAncestorOfType<IOutlinerExtension>();
216 Объявляет — const bool bHasChildren = Outliner && Outliner.AsModel()->GetChildren(EViewModelListType::Outliner);
217 Объявляет — const bool bIsExpanded = Outliner && Outliner->IsExpanded();
219 Объявляет — const FLinearColor BlendedTint = BlendColor(Tint).CopyWithNewOpacity(SequencerSettings->GetSectionColorAlpha());
221 Если (!bHasChildren || !bIsExpanded)
223   Вызывает FSlateDrawElement::MakeBox( DrawElements, LayerId, ExpandedSectionGeometry.ToPaintGeometry(), CollapsedSectionBackgroundBrush, DrawEffects, BlendedTint )
233   Если (SelectionColor.IsSet())
235     Вызывает FSlateDrawElement::MakeBox( DrawElements, ++LayerId, ExpandedSectionGeometry.ToPaintGeometry(ExpandedSectionGeometry.GetLocalSize() - FVector2f(2.f,2.f), FSlateLayoutTransform(FVector2f(1.f, 1.f))), CollapsedSelectedSectionOverlay, DrawEffects, SelectionColor.GetValue().CopyWithNewOpacity(0.8f) )
245 Иначе
247   Объявляет — FGeometry LocalHeaderGeometry = ExpandedSectionGeometry.MakeChild( FVector2D(ExpandedSectionGeometry.GetLocalSize().X, HeaderGeometry.GetLocalSize().Y), FSlateLayoutTransform() );
251   Объявляет — const float HeaderHeight = LocalHeaderGeometry.GetLocalSize().Y;
252   Объявляет — FGeometry ContentsGeometry = ExpandedSectionGeometry.MakeChild( FVector2D(ExpandedSectionGeometry.GetLocalSize().X, ExpandedSectionGeometry.GetLocalSize().Y - HeaderHeight), FSlateLayoutTransform(FVector2D(0.f, HeaderHeight)) );
257   Вызывает FSlateDrawElement::MakeBox( DrawElements, LayerId, LocalHeaderGeometry.ToPaintGeometry(), SectionHeaderBackgroundBrush, DrawEffects, BlendedTint )
266   Объявляет — FLinearColor FillTint = BlendedTint.LinearRGBToHSV();
267   Обновляет FillTint.G операцией *= с .5f
268   Записывает в FillTint.B значение FMath::Max(.03f, FillTint.B*.1f)
271   Вызывает FSlateDrawElement::MakeBox( DrawElements, LayerId, ContentsGeometry.ToPaintGeometry(), SectionContentsBackgroundBrush, DrawEffects, FillTint.HSVToLinearRGB() )
281   Если (SelectionColor.IsSet())
283     Вызывает FSlateDrawElement::MakeBox( DrawElements, ++LayerId, LocalHeaderGeometry.ToPaintGeometry(LocalHeaderGeometry.GetLocalSize() - FVector2f(2.f, 2.f), FSlateLayoutTransform(FVector2f(1.f, 1.f))), SectionHeaderSelectedSectionOverlay, DrawEffects, SelectionColor.GetValue().CopyWithNewOpacity(0.8f) )
292     Объявляет — FLinearColor FillSelectionColor = SelectionColor.GetValue().LinearRGBToHSV();
293     Обновляет FillSelectionColor.G операцией *= с .5f
294     Записывает в FillSelectionColor.B значение FMath::Max(.03f, FillSelectionColor.B * .1f)
295     Вызывает FSlateDrawElement::MakeBox( DrawElements, ++LayerId, ContentsGeometry.ToPaintGeometry(ContentsGeometry.GetLocalSize() - FVector2f(2.f, 2.f), FSlateLayoutTransform(FVector2f(1.f, 1.f))), SectionHeaderSelectedSectionOverlay, DrawEffects, FillSelectionColor.HSVToLinearRGB().CopyWithNewOpacity(0.8f) )
306 Если (!ensure(!bClipRectEnabled))
308   Объявляет — FSlateClippingZone ClippingZone(SectionClippingRect);
309   Вызывает DrawElements.PushClip(ClippingZone)
311   Записывает в bClipRectEnabled значение true
314 Операция — ++LayerId
317 Вызывает DrawOverlaps(FinalTint)
320 Вызывает DrawEmptySpace()
323 Вызывает DrawBlendType()
326 Вызывает DrawBorder(FinalTint)
329 Вызывает DrawEasing(FinalTint)
331 Возвращает LayerId
```

<a id="sym-1091198"></a>

## UE::Sequencer::FSequencerSectionPainterImpl::GetTimeConverter

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 334 · function

```
const FTimeToPixel & UE::Sequencer::FSequencerSectionPainterImpl::GetTimeConverter() const
```

Границы Ctags · строки 334–337

```
336 Возвращает TimeToPixelConverter
```

<a id="sym-1091199"></a>

## UE::Sequencer::FSequencerSectionPainterImpl::CalculateSelectionColor

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 339 · function

```
void UE::Sequencer::FSequencerSectionPainterImpl::CalculateSelectionColor()
```

AST · строки 339–371

```
341 Объявляет — FSequencerSelection& Selection = *Sequencer.GetViewModel()->GetSelection();
342 Объявляет — FSequencerSelectionPreview& SelectionPreview = Sequencer.GetSelectionPreview();
344 Объявляет — ESelectionPreviewState SelectionPreviewState = SelectionPreview.GetSelectionState(SectionWidget.WeakSectionModel);
346 Если (SelectionPreviewState == ESelectionPreviewState::NotSelected)
349   Завершает вызов без значения
352 Если (SelectionPreviewState == ESelectionPreviewState::Undefined && !Selection.TrackArea.IsSelected(SectionModel))
355   Завершает вызов без значения
358 Записывает в SelectionColor значение FAppStyle::GetSlateColor(SequencerSectionConstants::SelectionColorName).GetColor(FWidgetStyle())
361 Если (SelectionPreviewState == ESelectionPreviewState::Selected)
363   Записывает в SelectionColor.GetValue() значение SelectionColor.GetValue().LinearRGBToHSV()
364   Обновляет SelectionColor.GetValue().R операцией += с 0.1f
365   Записывает в SelectionColor.GetValue().G значение 0.6f
367   Записывает в SelectionColor значение SelectionColor.GetValue().HSVToLinearRGB()
370 Обновляет SelectionColor->A операцией *= с GhostAlpha
```

<a id="sym-1091200"></a>

## UE::Sequencer::FSequencerSectionPainterImpl::DrawBlendType

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 373 · function

```
void UE::Sequencer::FSequencerSectionPainterImpl::DrawBlendType()
```

AST · строки 373–426

```
376 Объявляет — UMovieSceneSection* SectionObject = SectionModel->GetSection();
377 Объявляет — UMovieSceneTrack* Track = GetTrack();
378 Если (!Track || Track->GetSupportedBlendTypes().Num() <= 1 || !SectionObject->GetBlendType().IsValid() || !bIsHighlighted || SectionObject->GetBlendType().Get() == EMovieSceneBlendType::Absolute)
380   Завершает вызов без значения
383 Объявляет — TSharedPtr<STrackLane> TrackLane = SectionWidget.WeakOwningTrackLane.Pin();
384 Если (!TrackLane)
386   Завершает вызов без значения
389 Объявляет — const float LaneHeight = TrackLane->GetDesiredSize().Y;
391 Объявляет — TSharedRef<FSlateFontCache> FontCache = FSlateApplication::Get().GetRenderer()->GetFontCache();
393 Объявляет — UEnum* Enum = FindObjectChecked<UEnum>(nullptr, TEXT("/Script/MovieScene.EMovieSceneBlendType"), EFindObjectFlags::ExactClass);
394 Объявляет — FText DisplayText = Enum->GetDisplayNameTextByValue((int64)SectionObject->GetBlendType().Get());
396 Объявляет — FSlateFontInfo FontInfo = FAppStyle::GetFontStyle("Sequencer.Section.BackgroundText");
397 Записывает в FontInfo.Size значение 24
399 Объявляет — auto GetFontHeight = [&] { return FontCache->GetMaxCharacterHeight(FontInfo, 1.f) + FontCache->GetBaseline(FontInfo, 1.f); };
403 Цикл с условием — while( GetFontHeight() > SectionGeometry.Size.Y && FontInfo.Size > 11 )
405   Записывает в FontInfo.Size значение FMath::Max(FMath::FloorToInt(FontInfo.Size - 6.f), 11)
408 Объявляет — const float FontHeight = GetFontHeight();
411 Объявляет — FVector2D TextOffset = SectionModel->GetRange().HasLowerBound() ? FVector2D(8.f, LaneHeight - FontHeight - 4.f) : FVector2D(1.f, LaneHeight - FontHeight - 4.f);
412 Объявляет — FVector2D TextPosition = SectionGeometry.AbsoluteToLocal(SectionClippingRect.GetTopLeft()) + TextOffset;
414 Вызывает FSlateDrawElement::MakeText( DrawElements, LayerId, SectionGeometry.MakeChild( FVector2D(SectionGeometry.Size.X, FontHeight), FSlateLayoutTransform(TextPosition) ).ToPaintGeometry(), DisplayText, FontInfo, bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect, FLinearColor(1.f,1.f,1.f,.2f) )
```

<a id="sym-1091201"></a>

## UE::Sequencer::FSequencerSectionPainterImpl::DrawBlendType::__anon28d2f8a30102

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 400 · function

```
UE::Sequencer::FSequencerSectionPainterImpl::DrawBlendType::__anon28d2f8a30102
```

Лямбда AST · строки 400–402

```
399 Захват лямбды — [&]
401 Возвращает FontCache->GetMaxCharacterHeight(FontInfo, 1.f) + FontCache->GetBaseline(FontInfo, 1.f)
```

<a id="sym-1091202"></a>

## UE::Sequencer::FSequencerSectionPainterImpl::GetEaseHighlightAmount

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 428 · function

```
float UE::Sequencer::FSequencerSectionPainterImpl::GetEaseHighlightAmount(UMovieSceneSection * InSection,float EaseInInterp,float EaseOutInterp) const
```

AST · строки 428–472

```
430 Объявляет — using namespace UE::Sequencer;
432 Объявляет — float EaseInScale = 0.f, EaseOutScale = 0.f;
433 Если (TSharedPtr<FSectionEasingHandleHotspot> EasingHandleHotspot = HotspotCast<FSectionEasingHandleHotspot>(Hotspot))
435   Если (EasingHandleHotspot->GetSection() == InSection)
437     Если (EasingHandleHotspot->HandleType == ESequencerEasingType::In)
439       Записывает в EaseInScale значение 1.f
441     Иначе
443       Записывает в EaseOutScale значение 1.f
447 Иначе
447   Если (TSharedPtr<FSectionEasingAreaHotspot> EasingAreaHotspot = HotspotCast<FSectionEasingAreaHotspot>(Hotspot))
449     Перебор — for (const FEasingAreaHandle& Easing : EasingAreaHotspot->Easings)
451       Объявляет — TSharedPtr<FSectionModel> EasingSectionModel = Easing.WeakSectionModel.Pin();
452       Если (EasingSectionModel && EasingSectionModel->GetSection() == InSection)
454         Если (Easing.EasingType == ESequencerEasingType::In)
456           Записывает в EaseInScale значение 1.f
458         Иначе
460           Записывает в EaseOutScale значение 1.f
465   Иначе
467     Возвращает 0.f
470 Объявляет — const float TotalScale = EaseInScale + EaseOutScale;
471 Возвращает TotalScale > 0.f ? EaseInInterp * (EaseInScale/TotalScale) + ((1.f-EaseOutInterp) * (EaseOutScale/TotalScale)) : 0.f
```

<a id="sym-1091203"></a>

## UE::Sequencer::FSequencerSectionPainterImpl::MakeCurvePoint

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 474 · function

```
FEasingCurvePoint UE::Sequencer::FSequencerSectionPainterImpl::MakeCurvePoint(UMovieSceneSection * InSection,FFrameTime Time,const FLinearColor & FinalTint,const FLinearColor & EaseSelectionColor) const
```

AST · строки 474–484

```
476 Объявляет — TOptional<float> EaseInValue, EaseOutValue;
477 Объявляет — float EaseInInterp = 0.f, EaseOutInterp = 1.f;
478 Вызывает InSection->EvaluateEasing(Time, EaseInValue, EaseOutValue, &EaseInInterp, &EaseOutInterp)
480 Возвращает FEasingCurvePoint( FVector2D(Time / TimeToPixelConverter.GetTickResolution(), EaseInValue.Get(1.f) * EaseOutValue.Get(1.f)), FMath::Lerp(FinalTint, EaseSelectionColor, GetEaseHighlightAmount(InSection, EaseInInterp, EaseOutInterp)) )
```

<a id="sym-1091204"></a>

## UE::Sequencer::FSequencerSectionPainterImpl::RefineCurvePoints

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 487 · function

```
void UE::Sequencer::FSequencerSectionPainterImpl::RefineCurvePoints(UMovieSceneSection * SectionObject,const FLinearColor & FinalTint,const FLinearColor & EaseSelectionColor,TArray<FEasingCurvePoint> & InOutPoints)
```

AST · строки 487–518

```
489 Объявляет — static float GradientThreshold = .05f;
490 Объявляет — static float ValueThreshold = .05f;
492 Объявляет — float MinTimeSize = FMath::Max(0.0001, TimeToPixelConverter.PixelToSeconds(2.5) - TimeToPixelConverter.PixelToSeconds(0));
494 Цикл — for (int32 Index = 0; Index < InOutPoints.Num() - 1; ++Index)
496   Объявляет — const FEasingCurvePoint& Lower = InOutPoints[Index];
497   Объявляет — const FEasingCurvePoint& Upper = InOutPoints[Index + 1];
499   Если ((Upper.Location.X - Lower.Location.X)*.5f > MinTimeSize)
501     Объявляет — FVector2D::FReal NewPointTime = (Upper.Location.X + Lower.Location.X)*.5f;
502     Объявляет — FFrameTime FrameTime = NewPointTime * TimeToPixelConverter.GetTickResolution();
503     Объявляет — float NewPointValue = SectionObject->EvaluateEasing(FrameTime);
506     Объявляет — FVector2D::FReal LinearValue = (Upper.Location.Y + Lower.Location.Y) * .5f;
507     Объявляет — FVector2D::FReal PointGradient = NewPointValue - SectionObject->EvaluateEasing(FMath::Lerp(Lower.Location.X, NewPointTime, 0.9f) * TimeToPixelConverter.GetTickResolution());
508     Объявляет — FVector2D::FReal OuterGradient = Upper.Location.Y - Lower.Location.Y;
509     Если (!FMath::IsNearlyEqual(OuterGradient, PointGradient, GradientThreshold) || !FMath::IsNearlyEqual(LinearValue, NewPointValue, ValueThreshold))
513       Вызывает InOutPoints.Insert(MakeCurvePoint(SectionObject, FrameTime, FinalTint, EaseSelectionColor), Index+1)
514       Операция — --Index
```

<a id="sym-1091205"></a>

## UE::Sequencer::FSequencerSectionPainterImpl::DrawEasingForSegment

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 520 · function

```
void UE::Sequencer::FSequencerSectionPainterImpl::DrawEasingForSegment(const FOverlappingSections & Segment,const FGeometry & InnerSectionGeometry,const FLinearColor & FinalTint)
```

AST · строки 520–649

```
523 Объявляет — const float RangeStartPixel = TimeToPixelConverter.FrameToPixel(UE::MovieScene::DiscreteInclusiveLower(Segment.Range));
524 Объявляет — const float RangeEndPixel = TimeToPixelConverter.FrameToPixel(UE::MovieScene::DiscreteExclusiveUpper(Segment.Range));
525 Объявляет — const float RangeSizePixel = RangeEndPixel - RangeStartPixel;
527 Объявляет — TViewModelPtr<IGeometryExtension> Geometry = SectionModel->FindAncestorOfType<IOutlinerExtension>().ImplicitCast();
528 Объявляет — const float EasingHeight = (Geometry ? Geometry->GetVirtualGeometry().GetHeight() : InnerSectionGeometry.Size.Y) - 2.f;
530 Объявляет — FGeometry RangeGeometry = InnerSectionGeometry.MakeChild(FVector2D(RangeSizePixel, EasingHeight), FSlateLayoutTransform(FVector2D(RangeStartPixel, 1.f)));
531 Если (!FSlateRect::DoRectanglesIntersect(RangeGeometry.GetLayoutBoundingRect(), ParentClippingRect))
533   Завершает вызов без значения
536 Объявляет — UMovieSceneTrack* Track = GetTrack();
537 Если (!Track)
539   Завершает вызов без значения
542 Объявляет — const FSlateBrush* MyBrush = FAppStyle::Get().GetBrush("Sequencer.Timeline.EaseInOut");
544 Объявляет — FSlateResourceHandle ResourceHandle = FSlateApplication::Get().GetRenderer()->GetResourceHandle(*MyBrush);
545 Объявляет — const FSlateShaderResourceProxy* ResourceProxy = ResourceHandle.GetResourceProxy();
547 Объявляет — FVector2f AtlasOffset = ResourceProxy ? ResourceProxy->StartUV : FVector2f(0.f, 0.f);
548 Объявляет — FVector2f AtlasUVSize = ResourceProxy ? ResourceProxy->SizeUV : FVector2f(1.f, 1.f);
550 Объявляет — FSlateRenderTransform RenderTransform;
552 Объявляет — const FVector2f Pos = FVector2f(RangeGeometry.GetAbsolutePosition());
553 Объявляет — const FVector2D Size = RangeGeometry.GetLocalSize();
555 Объявляет — FLinearColor EaseSelectionColor = FAppStyle::GetSlateColor(SequencerSectionConstants::SelectionColorName).GetColor(FWidgetStyle());
557 Объявляет — FColor FillColor(0,0,0,51);
559 Объявляет — TArray<FEasingCurvePoint> CurvePoints;
562 Цикл — for (int32 CurveIndex = 0; CurveIndex < Segment.Sections.Num(); ++CurveIndex)
564   Объявляет — TSharedPtr<FSectionModel> CurveSectionModel = Segment.Sections[CurveIndex].Pin();
565   Объявляет — UMovieSceneSection* CurveSection = CurveSectionModel ? CurveSectionModel->GetSection() : nullptr;
566   Если (!CurveSection)
568     Переходит к следующей итерации — continue;
572   Вызывает CurvePoints.Reset(20)
574   Вызывает CurvePoints.Add(MakeCurvePoint(CurveSection, Segment.Range.GetLowerBoundValue(), FinalTint, EaseSelectionColor))
575   Вызывает CurvePoints.Add(MakeCurvePoint(CurveSection, Segment.Range.GetUpperBoundValue(), FinalTint, EaseSelectionColor))
578   Объявляет — int32 LastNumPoints;
579   Тело цикла — do
581     Записывает в LastNumPoints значение CurvePoints.Num()
582     Вызывает RefineCurvePoints(CurveSection, FinalTint, EaseSelectionColor, CurvePoints)
579   Условие продолжения — (LastNumPoints != CurvePoints.Num())
586   Объявляет — TArray<SlateIndex> Indices;
587   Объявляет — TArray<FSlateVertex> Verts;
588   Объявляет — TArray<FVector2D> BorderPoints;
589   Объявляет — TArray<FLinearColor> BorderPointColors;
591   Вызывает Indices.Reserve(CurvePoints.Num()*6)
592   Вызывает Verts.Reserve(CurvePoints.Num()*2)
594   Объявляет — const FVector2f SizeAsFloatVec = FVector2f(Size);
596   Перебор — for (const FEasingCurvePoint& Point : CurvePoints)
598     Объявляет — float SegmentStartTime = UE::MovieScene::DiscreteInclusiveLower(Segment.Range) / TimeToPixelConverter.GetTickResolution();
599     Объявляет — float U = (Point.Location.X - SegmentStartTime) / ( FFrameNumber(UE::MovieScene::DiscreteSize(Segment.Range)) / TimeToPixelConverter.GetTickResolution() );
602     Объявляет — FVector2f UV(U, 0.f);
603     Вызывает Verts.Add(FSlateVertex::Make<ESlateVertexRounding::Disabled>(RenderTransform, (Pos + UV*SizeAsFloatVec*RangeGeometry.Scale), AtlasOffset + UV*AtlasUVSize, FillColor))
605     Записывает в UV.Y значение 1.f - Point.Location.Y
606     Вызывает BorderPoints.Add(FVector2D(UV)*Size)
607     Вызывает BorderPointColors.Add(Point.Color)
608     Вызывает Verts.Add(FSlateVertex::Make<ESlateVertexRounding::Disabled>(RenderTransform, (Pos + UV*SizeAsFloatVec*RangeGeometry.Scale), AtlasOffset + FVector2f(UV.X, 0.5f)*AtlasUVSize, FillColor))
610     Если (Verts.Num() >= 4)
612       Объявляет — int32 Index0 = Verts.Num()-4, Index1 = Verts.Num()-3, Index2 = Verts.Num()-2, Index3 = Verts.Num()-1;
613       Вызывает Indices.Add(Index0)
614       Вызывает Indices.Add(Index1)
615       Вызывает Indices.Add(Index2)
617       Вызывает Indices.Add(Index1)
618       Вызывает Indices.Add(Index2)
619       Вызывает Indices.Add(Index3)
623   Если (Indices.Num())
625     Вызывает FSlateDrawElement::MakeCustomVerts( DrawElements, LayerId, ResourceHandle, Verts, Indices, nullptr, 0, 0, ESlateDrawEffect::PreMultipliedAlpha)
635     Объявляет — const ESlateDrawEffect DrawEffects = bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
636     Вызывает FSlateDrawElement::MakeLines( DrawElements, LayerId + 1, RangeGeometry.ToPaintGeometry(), BorderPoints, BorderPointColors, DrawEffects | ESlateDrawEffect::PreMultipliedAlpha, FLinearColor::White, true)
648 Операция — ++LayerId
```

<a id="sym-1091206"></a>

## UE::Sequencer::FSequencerSectionPainterImpl::DrawEasing

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 651 · function

```
void UE::Sequencer::FSequencerSectionPainterImpl::DrawEasing(const FLinearColor & FinalTint)
```

AST · строки 651–666

```
653 Если (!SectionModel->GetSection()->GetBlendType().IsValid())
655   Завершает вызов без значения
659 Объявляет — FGeometry InnerSectionGeometry = SectionGeometry.MakeChild(SectionGeometry.Size - FVector2D(2.f, 2.f), FSlateLayoutTransform(FVector2D(1.f, 1.f)));
660 Перебор — for (const FOverlappingSections& Segment : SectionWidget.UnderlappingEasingSegments)
662   Вызывает DrawEasingForSegment(Segment, InnerSectionGeometry, FinalTint)
665 Операция — ++LayerId
```

<a id="sym-1091207"></a>

## UE::Sequencer::FSequencerSectionPainterImpl::DrawOverlaps

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 668 · function

```
void UE::Sequencer::FSequencerSectionPainterImpl::DrawOverlaps(const FLinearColor & FinalTint)
```

AST · строки 668–725

```
670 Объявляет — using namespace UE::Sequencer;
672 Объявляет — FGeometry InnerSectionGeometry = SectionGeometry.MakeChild(SectionGeometry.Size - FVector2D(2.f, 2.f), FSlateLayoutTransform(FVector2D(1.f, 1.f)));
674 Объявляет — UMovieSceneTrack* Track = GetTrack();
675 Если (!Track)
677   Завершает вызов без значения
680 Объявляет — static const FSlateBrush* PinCusionBrush = FAppStyle::GetBrush("Sequencer.Section.PinCusion");
681 Объявляет — static const FSlateBrush* OverlapBorderBrush = FAppStyle::GetBrush("Sequencer.Section.OverlapBorder");
683 Объявляет — const ESlateDrawEffect DrawEffects = bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
685 Объявляет — const float StartTimePixel = SectionModel->GetSection()->HasStartFrame() ? TimeToPixelConverter.FrameToPixel(SectionModel->GetSection()->GetInclusiveStartFrame()) : 0.f;
687 Цикл — for (int32 SegmentIndex = 0; SegmentIndex < SectionWidget.UnderlappingSegments.Num(); ++SegmentIndex)
689   Объявляет — const FOverlappingSections& Segment = SectionWidget.UnderlappingSegments[SegmentIndex];
691   Объявляет — const float RangeStartPixel = Segment.Range.GetLowerBound().IsOpen() ? 0.f : TimeToPixelConverter.FrameToPixel(UE::MovieScene::DiscreteInclusiveLower(Segment.Range));
692   Объявляет — const float RangeEndPixel = Segment.Range.GetUpperBound().IsOpen() ? InnerSectionGeometry.Size.X : TimeToPixelConverter.FrameToPixel(UE::MovieScene::DiscreteExclusiveUpper(Segment.Range));
693   Объявляет — const float RangeSizePixel = RangeEndPixel - RangeStartPixel;
695   Объявляет — FGeometry RangeGeometry = InnerSectionGeometry.MakeChild(FVector2D(RangeSizePixel, InnerSectionGeometry.Size.Y), FSlateLayoutTransform(FVector2D(RangeStartPixel - StartTimePixel, 0.f)));
696   Если (!FSlateRect::DoRectanglesIntersect(RangeGeometry.GetLayoutBoundingRect(), ParentClippingRect))
698     Переходит к следующей итерации — continue;
701   Объявляет — const FOverlappingSections* NextSegment = SegmentIndex < SectionWidget.UnderlappingSegments.Num() - 1 ? &SectionWidget.UnderlappingSegments[SegmentIndex+1] : nullptr;
702   Объявляет — const bool bDrawRightMostBound = !NextSegment || !Segment.Range.Adjoins(NextSegment->Range);
704   Вызывает FSlateDrawElement::MakeBox( DrawElements, LayerId, RangeGeometry.ToPaintGeometry(), PinCusionBrush, DrawEffects, FinalTint )
713   Объявляет — FPaintGeometry PaintGeometry = bDrawRightMostBound ? RangeGeometry.ToPaintGeometry() : RangeGeometry.ToPaintGeometry(FVector2D(RangeGeometry.Size) + FVector2D(10.f, 0.f), FSlateLayoutTransform(FVector2D::ZeroVector));
714   Вызывает FSlateDrawElement::MakeBox( DrawElements, LayerId, PaintGeometry, OverlapBorderBrush, DrawEffects, FLinearColor(1.f,1.f,1.f,.3f) )
724 Операция — ++LayerId
```

<a id="sym-1091208"></a>

## UE::Sequencer::FSequencerSectionPainterImpl::DrawEmptySpace

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 727 · function

```
void UE::Sequencer::FSequencerSectionPainterImpl::DrawEmptySpace()
```

AST · строки 727–819

```
729 Объявляет — using namespace UE::Sequencer;
731 Объявляет — TSharedPtr<STrackLane> OwningTrackLane = SectionWidget.WeakOwningTrackLane.Pin();
732 Если (!OwningTrackLane)
734   Завершает вызов без значения
738 Объявляет — TArray<TSharedPtr<STrackLane>> EmptyChildLanes;
739 Вызывает Algo::Transform(OwningTrackLane->GetChildLanes(), EmptyChildLanes, [](const TWeakPtr<STrackLane>& In){ return In.Pin(); })
744 Цикл — for (int32 Index = EmptyChildLanes.Num()-1; Index >= 0; --Index)
746   Если (EmptyChildLanes[Index])
748     Объявляет — bool bHasOwnSection = false;
749     Перебор — for (const auto& Pair : EmptyChildLanes[Index]->GetAllWidgets())
751       Если (TSharedPtr<FViewModel> Model = Pair.Key.Pin())
753         Если (Model->IsA<FSectionModel>())
755           Записывает в bHasOwnSection значение true
756           Выходит из ближайшего цикла или switch — break;
760     Если (bHasOwnSection)
762       Вызывает EmptyChildLanes.RemoveAtSwap(Index, EAllowShrinking::No)
765   Иначе
767     Вызывает EmptyChildLanes.RemoveAtSwap(Index, EAllowShrinking::No)
771 Если (EmptyChildLanes.IsEmpty())
773   Завершает вызов без значения
778 Объявляет — const ESlateDrawEffect DrawEffects = bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
779 Объявляет — static const FSlateBrush* ContentsBrush = FAppStyle::GetBrush("Sequencer.Section.Background_Contents");
780 Если (!ContentsBrush)
782   Завершает вызов без значения
786 Объявляет — const USequencerSettings* const SequencerSettings = Sequencer.GetSequencerSettings();
787 Если (!SequencerSettings)
789   Завершает вызов без значения
791 Объявляет — UMovieSceneSection* SectionObject = SectionModel->GetSection();
792 Объявляет — UMovieSceneTrack* OuterTrack = SectionObject ? SectionObject->GetTypedOuter<UMovieSceneTrack>() : nullptr;
793 Объявляет — const FLinearColor TrackColor = OuterTrack ? OuterTrack->GetColorTint() : FLinearColor::White;
794 Объявляет — const FLinearColor BlendedTint = BlendColor(TrackColor).CopyWithNewOpacity(SequencerSettings->GetSectionColorAlpha());
795 Объявляет — FLinearColor FillTint = BlendedTint.LinearRGBToHSV();
796 Обновляет FillTint.G операцией *= с .5f
797 Записывает в FillTint.B значение FMath::Max(.03f, FillTint.B * .1f)
798 Объявляет — const FLinearColor FinalFillColor = FillTint.HSVToLinearRGB();
800 Перебор — for (TSharedPtr<STrackLane> EmptyTrackLane : EmptyChildLanes)
802   Объявляет — const float LaneTop = EmptyTrackLane->GetVerticalPosition() - OwningTrackLane->GetVerticalPosition();
803   Объявляет — const FVector2D LaneSize(SectionGeometry.GetLocalSize().X, EmptyTrackLane->GetOutlinerItem()->GetOutlinerSizing().Height);
805   Вызывает FSlateDrawElement::MakeBox( DrawElements, LayerId, SectionGeometry.MakeChild( LaneSize, FSlateLayoutTransform(FVector2D(0.f, LaneTop)) ).ToPaintGeometry(), ContentsBrush, DrawEffects, FinalFillColor )
818 Операция — ++LayerId
```

<a id="sym-1091209"></a>

## UE::Sequencer::FSequencerSectionPainterImpl::DrawEmptySpace::__anon28d2f8a30202

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 739 · function

```
UE::Sequencer::FSequencerSectionPainterImpl::DrawEmptySpace::__anon28d2f8a30202(const TWeakPtr<STrackLane>& In)
```

Лямбда AST · строки 739–739

```
739 Захват лямбды — []
739 Возвращает In.Pin()
```

<a id="sym-1091210"></a>

## UE::Sequencer::FSequencerSectionPainterImpl::DrawBorder

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 821 · function

```
void UE::Sequencer::FSequencerSectionPainterImpl::DrawBorder(const FLinearColor & FinalTint)
```

AST · строки 821–862

```
823 Объявляет — UMovieSceneSection* SectionObject = SectionModel->GetSection();
824 Объявляет — UMovieSceneTrack* Track = SectionObject->GetTypedOuter<UMovieSceneTrack>();
827 Объявляет — const bool bLocked = SectionObject->IsLocked() || SectionObject->IsReadOnly();
830 Объявляет — const bool bIsSectionToKey = Track && Track->GetAllSections().Num() > 1 && IsSectionToKey(Track,SectionObject);
832 Объявляет — const ESlateDrawEffect DrawEffects = bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
834 Если (bLocked)
836   Объявляет — static const FName SelectionBorder("Sequencer.Section.LockedBorder");
838   Вызывает FSlateDrawElement::MakeBox( DrawElements, LayerId, SectionGeometry.ToPaintGeometry(), FAppStyle::GetBrush(SelectionBorder), DrawEffects, FStyleColors::Error.GetColor(FWidgetStyle()) )
846   Операция — ++LayerId
848 Иначе
848   Если (bIsSectionToKey)
850     Объявляет — static const FName SelectionBorder("Sequencer.Section.LockedBorder");
852     Вызывает FSlateDrawElement::MakeBox( DrawElements, LayerId, SectionGeometry.ToPaintGeometry(), FAppStyle::GetBrush(SelectionBorder), DrawEffects, FStyleColors::Success.GetColor(FWidgetStyle()) )
860     Операция — ++LayerId
```

<a id="sym-1091211"></a>

## UE::Sequencer::SSequencerSection::Construct

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 877 · function

```
void UE::Sequencer::SSequencerSection::Construct(const FArguments & InArgs,TSharedPtr<FSequencer> InSequencer,TSharedPtr<FSectionModel> InSectionModel,TSharedPtr<STrackLane> OwningTrackLane)
```

AST · строки 877–930

```
879 Объявляет — using namespace UE::MovieScene;
881 Записывает в Sequencer значение InSequencer
882 Записывает в WeakSectionModel значение InSectionModel
883 Записывает в WeakOwningTrackLane значение OwningTrackLane
884 Записывает в SectionInterface значение InSectionModel->GetSectionInterface()
885 Записывает в HandleOffsetPx значение 0.f
886 Записывает в TimeToPixel значение MakeShared<FTimeToPixel>(100.f, TRange<double>(0.0, 1.0), FFrameRate())
888 Вызывает SetEnabled(MakeAttributeSP(this, &SSequencerSection::IsEnabled))
889 Вызывает SetToolTipText(MakeAttributeSP(this, &SSequencerSection::GetToolTipText))
891 Объявляет — UMovieSceneSection* Section = InSectionModel->GetSection();
892 Объявляет — UMovieSceneTrack* Track = Section ? Section->GetTypedOuter<UMovieSceneTrack>() : nullptr;
893 Если (ensure(Track))
895   Вызывает Track->EventHandlers.Link(TrackModifiedBinding, this)
898 Вызывает UpdateUnderlappingSegments()
900 Объявляет — TSharedRef<SOverlay> Overlay = SNew(SOverlay) + SOverlay::Slot(FCreateSectionViewWidgetParams::CompoundTrackLaneViewOrder) [ SAssignNew(ChildLaneWidgets, SCompoundTrackLaneView, SharedThis(this)) ] + SOverlay::Slot(FCreateSectionViewWidgetParams::ChannelViewOrder) [ SNew(SChannelView, InSectionModel, OwningTrackLane->GetTrackAreaView()) .KeyBarColor(this, &SSequencerSection::GetTopLevelKeyBarColor) .Visibility(this, &SSequencerSection::GetTopLevelChannelGroupVisibility) ];
916 Объявляет — FCreateSectionViewWidgetParams Params{ Overlay, SharedThis(this), OwningTrackLane.ToSharedRef(), OwningTrackLane->GetTrackAreaView().ToSharedRef(), InSectionModel.ToSharedRef() };
923 Вызывает SectionInterface->CreateViewWidgets(Params)
925 Операция — ChildSlot .Padding(MakeAttributeSP(this, &SSequencerSection::GetHandleOffsetPadding)) [ Overlay ]
```

<a id="sym-1091212"></a>

## UE::Sequencer::SSequencerSection::~SSequencerSection

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 932 · function

```
UE::Sequencer::SSequencerSection::~SSequencerSection()
```

AST · строки 932–939

```
934 Объявляет — TSharedPtr<FTrackAreaViewModel> TrackAreaViewModel = GetTrackAreaViewModel();
935 Если (TrackAreaViewModel.IsValid())
937   Вызывает TrackAreaViewModel->SetHotspot(nullptr)
```

<a id="sym-1091213"></a>

## UE::Sequencer::SSequencerSection::GetTopLevelChannelGroupVisibility

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 941 · function

```
EVisibility UE::Sequencer::SSequencerSection::GetTopLevelChannelGroupVisibility() const
```

AST · строки 941–960

```
943 Объявляет — using namespace UE::MovieScene;
945 Объявляет — TSharedPtr<FSectionModel> SectionModel = WeakSectionModel.Pin();
946 Объявляет — TViewModelPtr<IOutlinerExtension> Outliner = SectionModel ? SectionModel->FindAncestorOfType<IOutlinerExtension>() : nullptr;
948 Если (!SectionModel || !Outliner || Outliner->IsExpanded() || !SectionModel->GetDescendantsOfType<FChannelModel>())
950   Возвращает EVisibility::Collapsed
954 Если (SectionInterface && !SectionInterface->ShouldShowKeyAreaWhenCollapsed())
956   Возвращает EVisibility::Collapsed
959 Возвращает EVisibility::Visible
```

<a id="sym-1091214"></a>

## UE::Sequencer::SSequencerSection::GetTopLevelKeyBarColor

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 962 · function

```
FLinearColor UE::Sequencer::SSequencerSection::GetTopLevelKeyBarColor() const
```

AST · строки 962–980

```
964 Объявляет — TSharedPtr<FSectionModel> SectionModel = WeakSectionModel.Pin();
965 Объявляет — TSharedPtr<ITrackExtension> Track = SectionModel ? SectionModel->FindAncestorOfType<ITrackExtension>() : nullptr;
966 Объявляет — UMovieSceneTrack* TrackObject = Track ? Track->GetTrack() : nullptr;
968 Объявляет — FLinearColor Tint = FLinearColor::White;
969 Если (TrackObject)
971   Записывает в Tint значение FSequencerSectionPainter::BlendColor(TrackObject->GetColorTint()).CopyWithNewOpacity(1.f).LinearRGBToHSV()
975   Записывает в Tint.B значение FMath::Max(.03f, Tint.B*.25f)
976   Записывает в Tint значение Tint.HSVToLinearRGB()
979 Возвращает Tint
```

<a id="sym-1091215"></a>

## UE::Sequencer::SSequencerSection::GetHandleOffsetPadding

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 982 · function

```
FMargin UE::Sequencer::SSequencerSection::GetHandleOffsetPadding() const
```

Возвращает результат FMargin с аргументами HandleOffsetPx, 0.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 982–985

```
984 Возвращает FMargin(HandleOffsetPx, 0.0)
```

<a id="sym-1091216"></a>

## UE::Sequencer::SSequencerSection::GetToolTipText

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 987 · function

```
FText UE::Sequencer::SSequencerSection::GetToolTipText() const
```

AST · строки 987–1054

```
989 Объявляет — const UMovieSceneSection* SectionObject = SectionInterface->GetSectionObject();
990 Объявляет — const UMovieScene* MovieScene = SectionObject ? SectionObject->GetTypedOuter<UMovieScene>() : nullptr;
993 Объявляет — FText SectionToolTipContent = SectionInterface->GetSectionToolTip();
995 Объявляет — FText SectionTitleText = SectionInterface->GetSectionTitle();
996 Если (!SectionTitleText.IsEmpty())
998   Записывает в SectionTitleText значение FText::Format(FText::FromString(TEXT("{0}\n")), SectionTitleText)
1002 Если (SectionObject && MovieScene && SectionObject->HasStartFrame() && SectionObject->HasEndFrame())
1004   Объявляет — FFrameRate TickResolution = MovieScene->GetTickResolution();
1005   Объявляет — FFrameRate DisplayRate = MovieScene->GetDisplayRate();
1007   Объявляет — int32 StartFrame = ConvertFrameTime(SectionObject->GetInclusiveStartFrame(), MovieScene->GetTickResolution(), MovieScene->GetDisplayRate()).RoundToFrame().Value;
1008   Объявляет — int32 EndFrame = ConvertFrameTime(SectionObject->GetExclusiveEndFrame(), MovieScene->GetTickResolution(), MovieScene->GetDisplayRate()).RoundToFrame().Value;
1010   Объявляет — FText SectionToolTip;
1011   Если (SectionToolTipContent.IsEmpty())
1013     Записывает в SectionToolTip значение FText::Format(NSLOCTEXT("SequencerSection", "TooltipFormat", "{0}{1} - {2} ({3} frames)"), SectionTitleText, StartFrame, EndFrame, EndFrame - StartFrame)
1018   Иначе
1020     Записывает в SectionToolTip значение FText::Format(NSLOCTEXT("SequencerSection", "TooltipFormatWithSectionContent", "{0}{1} - {2} ({3} frames)\n{4}"), SectionTitleText, StartFrame, EndFrame, EndFrame - StartFrame, SectionToolTipContent)
1027   Если (SectionObject->Easing.EaseIn.GetObject() && SectionObject->Easing.GetEaseInDuration() > 0)
1029     Объявляет — int32 EaseInFrames = ConvertFrameTime(SectionObject->Easing.GetEaseInDuration(), TickResolution, DisplayRate).RoundToFrame().Value;
1030     Объявляет — FText EaseInText = FText::Format(NSLOCTEXT("SequencerSection", "EaseInFormat", "Ease In: {0} ({1} frames)"), SectionObject->Easing.EaseIn->GetDisplayName(), EaseInFrames);
1031     Записывает в SectionToolTip значение FText::Join(FText::FromString("\n"), SectionToolTip, EaseInText)
1034   Если (SectionObject->Easing.EaseOut.GetObject() && SectionObject->Easing.GetEaseOutDuration() > 0)
1036     Объявляет — int32 EaseOutFrames = ConvertFrameTime(SectionObject->Easing.GetEaseOutDuration(), TickResolution, DisplayRate).RoundToFrame().Value;
1037     Объявляет — FText EaseOutText = FText::Format(NSLOCTEXT("SequencerSection", "EaseOutFormat", "Ease Out: {0} ({1} frames)"), SectionObject->Easing.EaseOut->GetDisplayName(), EaseOutFrames);
1038     Записывает в SectionToolTip значение FText::Join(FText::FromString("\n"), SectionToolTip, EaseOutText)
1041   Возвращает SectionToolTip
1043 Иначе
1045   Если (SectionToolTipContent.IsEmpty())
1047     Возвращает SectionInterface->GetSectionTitle()
1049   Иначе
1051     Возвращает FText::Format(NSLOCTEXT("SequencerSection", "TooltipSectionContentFormat", "{0}{1}"), SectionTitleText, SectionToolTipContent)
```

<a id="sym-1091217"></a>

## UE::Sequencer::SSequencerSection::IsEnabled

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 1056 · function

```
bool UE::Sequencer::SSequencerSection::IsEnabled() const
```

AST · строки 1056–1059

```
1058 Возвращает !SectionInterface->IsReadOnly()
```

<a id="sym-1091218"></a>

## UE::Sequencer::SSequencerSection::ComputeDesiredSize

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 1061 · function

```
FVector2D UE::Sequencer::SSequencerSection::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами 0.f, 0.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1061–1064

```
1063 Возвращает FVector2D(0.f, 0.f)
```

<a id="sym-1091219"></a>

## UE::Sequencer::SSequencerSection::ReportParentGeometry

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 1066 · function

```
void UE::Sequencer::SSequencerSection::ReportParentGeometry(const FGeometry & InParentGeometry)
```

Выполняет присваивание ParentGeometry из InParentGeometry. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1066–1069

```
1068 Записывает в ParentGeometry значение InParentGeometry
```

<a id="sym-1091220"></a>

## UE::Sequencer::SSequencerSection::GetAlignment

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 1071 · function

```
FTrackLaneScreenAlignment UE::Sequencer::SSequencerSection::GetAlignment(const ITrackLaneWidgetSpace & InScreenSpace,const FGeometry & InParentGeometry) const
```

AST · строки 1071–1095

```
1073 Объявляет — using namespace UE::MovieScene;
1074 Объявляет — TSharedPtr<FSectionModel> SectionModel = WeakSectionModel.Pin();
1075 Если (!SectionModel)
1077   Возвращает FTrackLaneScreenAlignment()
1080 Объявляет — FTrackLaneVirtualAlignment VirtualAlignment = SectionModel->ArrangeVirtualTrackLaneView();
1081 Объявляет — FTrackLaneScreenAlignment ScreenAlignment = VirtualAlignment.ToScreen(InScreenSpace.GetScreenSpace(VirtualAlignment.ViewSpaceID), InParentGeometry);
1083 Если (TOptional<FFrameNumber> FiniteLength = VirtualAlignment.GetFiniteLength())
1085   Объявляет — constexpr float MinSectionWidth = 1.f;
1087   Объявляет — const float FinalSectionWidth = FMath::Max(MinSectionWidth + SectionInterface->GetSectionGripSize() * 2.f, ScreenAlignment.WidthPx);
1088   Объявляет — const float GripOffset = (FinalSectionWidth - ScreenAlignment.WidthPx) / 2.f;
1090   Обновляет ScreenAlignment.LeftPosPx операцией -= с GripOffset
1091   Записывает в ScreenAlignment.WidthPx значение FMath::Max(FinalSectionWidth, MinSectionWidth + SectionInterface->GetSectionGripSize() * 2.f)
1094 Возвращает ScreenAlignment
```

<a id="sym-1091221"></a>

## UE::Sequencer::SSequencerSection::GetOverlapPriority

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 1097 · function

```
int32 UE::Sequencer::SSequencerSection::GetOverlapPriority() const
```

AST · строки 1097–1107

```
1099 Если (TSharedPtr<FSectionModel> SectionModel = WeakSectionModel.Pin())
1101   Если (UMovieSceneSection* Section = SectionModel->GetSection())
1103     Возвращает Section->GetOverlapPriority()
1106 Возвращает 0
```

<a id="sym-1091222"></a>

## UE::Sequencer::SSequencerSection::CheckForEasingHandleInteraction

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 1109 · function

```
bool UE::Sequencer::SSequencerSection::CheckForEasingHandleInteraction(const FPointerEvent & MouseEvent,const FGeometry & AllottedGeometry)
```

AST · строки 1109–1191

```
1111 Объявляет — UMovieSceneSection* ThisSection = SectionInterface->GetSectionObject();
1112 Если (!ThisSection)
1114   Возвращает false
1117 Объявляет — UMovieSceneTrack* Track = ThisSection->GetTypedOuter<UMovieSceneTrack>();
1118 Если (!Track || Track->GetSupportedBlendTypes().Num() == 0)
1120   Возвращает false
1123 Объявляет — FMovieSceneSupportsEasingParams SupportsEasingParams(ThisSection);
1124 Объявляет — EMovieSceneTrackEasingSupportFlags EasingFlags = Track->SupportsEasing(SupportsEasingParams);
1125 Если (!EnumHasAnyFlags(EasingFlags, EMovieSceneTrackEasingSupportFlags::ManualEasing))
1127   Возвращает false
1130 Объявляет — FGeometry SectionGeometry = MakeHandlesGeometry(AllottedGeometry);
1132 Объявляет — const double MousePositionX = SectionGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition()).X;
1135 Объявляет — const double GripSizePx = SectionInterface->GetSectionGripSize();
1136 Объявляет — const double GripHalfSizePx = GripSizePx / 2.f;
1139 Объявляет — float LocalMouseY = SectionGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition()).Y;
1140 Если (LocalMouseY < 0.f || LocalMouseY > GripSizePx)
1142   Возвращает false
1146 Объявляет — TArray<TSharedPtr<FSectionModel>> AllUnderlappingSections;
1147 Если (TSharedPtr<FSectionModel> SectionModel = WeakSectionModel.Pin())
1149   Вызывает AllUnderlappingSections.Add(SectionModel)
1151 Перебор — for (const TSharedPtr<FSectionModel>& Section : GetUnderlappingSectionModels())
1153   Вызывает AllUnderlappingSections.AddUnique(Section)
1156 Объявляет — TSharedPtr<FTrackAreaViewModel> TrackAreaViewModel = GetTrackAreaViewModel();
1157 Перебор — for (const TSharedPtr<FSectionModel>& SectionModel : AllUnderlappingSections)
1159   Объявляет — UMovieSceneSection* EasingSectionObj = SectionModel->GetSection();
1161   Если (EasingSectionObj->HasStartFrame() && EnumHasAllFlags(EasingFlags, EMovieSceneTrackEasingSupportFlags::ManualEaseIn))
1164     Объявляет — const TRange<FFrameNumber> EaseInRange = EasingSectionObj->GetEaseInRange();
1165     Объявляет — const FFrameNumber HandleTime = EaseInRange.IsEmpty() ? EasingSectionObj->GetInclusiveStartFrame() : EaseInRange.GetUpperBoundValue();
1166     Объявляет — const double HandlePosition = TimeToPixel->FrameToPixel(HandleTime) - HandleOffsetPx;
1168     Если (FMath::IsNearlyEqual(MousePositionX, HandlePosition + GripHalfSizePx, GripHalfSizePx))
1170       Вызывает TrackAreaViewModel->SetHotspot(MakeShared<FSectionEasingHandleHotspot>(ESequencerEasingType::In, SectionModel, Sequencer))
1171       Возвращает true
1175   Если (EasingSectionObj->HasEndFrame() && EnumHasAllFlags(EasingFlags, EMovieSceneTrackEasingSupportFlags::ManualEaseOut))
1178     Объявляет — TRange<FFrameNumber> EaseOutRange = EasingSectionObj->GetEaseOutRange();
1179     Объявляет — const FFrameNumber HandleTime = EaseOutRange.IsEmpty() ? EasingSectionObj->GetExclusiveEndFrame() : EaseOutRange.GetLowerBoundValue();
1180     Объявляет — const double HandlePosition = TimeToPixel->FrameToPixel(HandleTime) + HandleOffsetPx;
1182     Если (FMath::IsNearlyEqual(MousePositionX, HandlePosition - GripHalfSizePx, GripHalfSizePx))
1184       Вызывает TrackAreaViewModel->SetHotspot(MakeShared<FSectionEasingHandleHotspot>(ESequencerEasingType::Out, SectionModel, Sequencer))
1185       Возвращает true
1190 Возвращает false
```

<a id="sym-1091223"></a>

## UE::Sequencer::SSequencerSection::CheckForEdgeInteraction

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 1194 · function

```
bool UE::Sequencer::SSequencerSection::CheckForEdgeInteraction(const FPointerEvent & MouseEvent,const FGeometry & AllottedGeometry)
```

AST · строки 1194–1269

```
1196 Объявляет — UMovieSceneSection* ThisSection = SectionInterface->GetSectionObject();
1197 Если (!ThisSection)
1199   Возвращает false
1202 Объявляет — TSharedPtr<FTrackAreaViewModel> TrackAreaViewModel = GetTrackAreaViewModel();
1203 Объявляет — const ISequencerEditTool* EditTool = TrackAreaViewModel->GetEditTool();
1204 Объявляет — TSharedPtr<ITrackAreaHotspot> Hotspot = EditTool ? EditTool->GetDragHotspot() : nullptr;
1205 Если (!Hotspot)
1207   Записывает в Hotspot значение TrackAreaViewModel->GetHotspot()
1210 Если (Hotspot && !Hotspot->IsA<FSectionHotspotBase>())
1212   Возвращает false
1215 Объявляет — TArray<TSharedPtr<FSectionModel>> AllUnderlappingSections;
1216 Если (TSharedPtr<FSectionModel> SectionModel = WeakSectionModel.Pin())
1218   Вызывает AllUnderlappingSections.Add(SectionModel)
1220 Перебор — for (const TSharedPtr<FSectionModel>& Section : GetUnderlappingSectionModels())
1222   Вызывает AllUnderlappingSections.AddUnique(Section)
1225 Объявляет — FGeometry SectionGeometry = MakeHandlesGeometry(AllottedGeometry);
1227 Перебор — for (const TSharedPtr<FSectionModel>& UnderlappingSection : AllUnderlappingSections)
1229   Объявляет — UMovieSceneSection* UnderlappingSectionObj = UnderlappingSection->GetSection();
1230   Объявляет — TSharedPtr<ISequencerSection> UnderlappingSectionInterface = UnderlappingSection->GetSectionInterface();
1231   Если (!UnderlappingSectionInterface->SectionIsResizable())
1233     Переходит к следующей итерации — continue;
1236   Объявляет — const float ThisHandleOffset = UnderlappingSectionObj == ThisSection ? HandleOffsetPx : 0.f;
1237   Объявляет — const FVector2D GripSize( UnderlappingSectionInterface->GetSectionGripSize(), SectionGeometry.Size.Y );
1239   Если (UnderlappingSectionObj->HasStartFrame())
1242     Объявляет — FGeometry SectionRectLeft = SectionGeometry.MakeChild( GripSize, FSlateLayoutTransform(FVector2D( TimeToPixel->FrameToPixel(UnderlappingSectionObj->GetInclusiveStartFrame()) - ThisHandleOffset, 0.f )) );
1247     Если ( SectionRectLeft.IsUnderLocation( MouseEvent.GetScreenSpacePosition() ) )
1249       Вызывает TrackAreaViewModel->SetHotspot(MakeShareable( new FSectionResizeHotspot(FSectionResizeHotspot::Left, UnderlappingSection, Sequencer)) )
1250       Возвращает true
1254   Если (UnderlappingSectionObj->HasEndFrame())
1256     Объявляет — FGeometry SectionRectRight = SectionGeometry.MakeChild( GripSize, FSlateLayoutTransform(FVector2D( TimeToPixel->FrameToPixel(UnderlappingSectionObj->GetExclusiveEndFrame()) - UnderlappingSectionInterface->GetSectionGripSize() + ThisHandleOffset, 0 )) );
1261     Если ( SectionRectRight.IsUnderLocation( MouseEvent.GetScreenSpacePosition() ) )
1263       Вызывает TrackAreaViewModel->SetHotspot(MakeShareable( new FSectionResizeHotspot(FSectionResizeHotspot::Right, UnderlappingSection, Sequencer)) )
1264       Возвращает true
1268 Возвращает false
```

<a id="sym-1091224"></a>

## UE::Sequencer::SSequencerSection::CheckForEasingAreaInteraction

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 1271 · function

```
bool UE::Sequencer::SSequencerSection::CheckForEasingAreaInteraction(const FPointerEvent & MouseEvent,const FGeometry & AllottedGeometry)
```

AST · строки 1271–1328

```
1273 Объявляет — TSharedPtr<FSectionModel> ThisSectionModel = WeakSectionModel.Pin();
1274 Если (!ThisSectionModel)
1276   Возвращает false
1279 Объявляет — FVector2D LocalMousePos = AllottedGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
1281 Объявляет — TViewModelPtr<IGeometryExtension> HeaderGeometry = ThisSectionModel->FindAncestorOfType<IOutlinerExtension>().ImplicitCast();
1282 Объявляет — const float EasingHeight = HeaderGeometry ? HeaderGeometry->GetVirtualGeometry().GetHeight() : AllottedGeometry.GetLocalSize().Y;
1284 Если (LocalMousePos.Y < 0 || LocalMousePos.Y > EasingHeight)
1286   Возвращает false
1289 Объявляет — UMovieSceneSection* ThisSection = SectionInterface->GetSectionObject();
1290 Объявляет — const FFrameNumber MouseTime = TimeToPixel->PixelToFrame(LocalMousePos.X).FrameNumber;
1293 Объявляет — TSharedPtr<FTrackAreaViewModel> TrackAreaViewModel = GetTrackAreaViewModel();
1294 Перебор — for (const FOverlappingSections& Segment : UnderlappingEasingSegments)
1296   Если (!Segment.Range.Contains(MouseTime))
1298     Переходит к следующей итерации — continue;
1301   Объявляет — TArray<FEasingAreaHandle> EasingAreas;
1302   Перебор — for (const TWeakPtr<FSectionModel>& WeakSection : Segment.Sections)
1304     Объявляет — TSharedPtr<FSectionModel> SectionModel = WeakSection.Pin();
1305     Объявляет — UMovieSceneSection* Section = SectionModel ? SectionModel->GetSection() : nullptr;
1306     Если (!Section)
1308       Переходит к следующей итерации — continue;
1311     Если (Section->GetEaseInRange().Contains(MouseTime))
1313       Вызывает EasingAreas.Add(FEasingAreaHandle{ WeakSection, ESequencerEasingType::In })
1315     Если (Section->GetEaseOutRange().Contains(MouseTime))
1317       Вызывает EasingAreas.Add(FEasingAreaHandle{ WeakSection, ESequencerEasingType::Out })
1321   Если (EasingAreas.Num())
1323     Вызывает TrackAreaViewModel->SetHotspot(MakeShared<FSectionEasingAreaHotspot>(EasingAreas, WeakSectionModel, Sequencer))
1324     Возвращает true
1327 Возвращает false
```

<a id="sym-1091225"></a>

## UE::Sequencer::SSequencerSection::CheckForSectionInteraction

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 1330 · function

```
bool UE::Sequencer::SSequencerSection::CheckForSectionInteraction(const FPointerEvent & MouseEvent,const FGeometry & AllottedGeometry)
```

AST · строки 1330–1341

```
1332 Объявляет — FGeometry SectionGeometry = MakeSectionGeometryWithoutHandles(AllottedGeometry);
1333 Если (SectionGeometry.IsUnderLocation(MouseEvent.GetScreenSpacePosition()))
1335   Объявляет — TSharedPtr<FTrackAreaViewModel> TrackAreaViewModel = GetTrackAreaViewModel();
1336   Вызывает TrackAreaViewModel->SetHotspot( MakeShareable( new FSectionHotspot(WeakSectionModel, Sequencer)) )
1337   Возвращает true
1340 Возвращает false
```

<a id="sym-1091226"></a>

## UE::Sequencer::SSequencerSection::GetSequencer

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 1343 · function

```
FSequencer & UE::Sequencer::SSequencerSection::GetSequencer() const
```

Границы Ctags · строки 1343–1346

```
1345 Возвращает *Sequencer.Pin().Get()
```

<a id="sym-1091227"></a>

## UE::Sequencer::SSequencerSection::GetTrackAreaView

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 1348 · function

```
TSharedPtr<STrackAreaView> UE::Sequencer::SSequencerSection::GetTrackAreaView() const
```

AST · строки 1348–1355

```
1350 Если (TSharedPtr<STrackLane> OwningTrackLane = WeakOwningTrackLane.Pin())
1352   Возвращает OwningTrackLane->GetTrackAreaView()
1354 Возвращает nullptr
```

<a id="sym-1091228"></a>

## UE::Sequencer::SSequencerSection::GetTrackAreaViewModel

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 1357 · function

```
TSharedPtr<FTrackAreaViewModel> UE::Sequencer::SSequencerSection::GetTrackAreaViewModel() const
```

AST · строки 1357–1364

```
1359 Если (TSharedPtr<STrackAreaView> TrackAreaView = GetTrackAreaView())
1361   Возвращает TrackAreaView->GetViewModel()
1363 Возвращает nullptr
```

<a id="sym-1091229"></a>

## UE::Sequencer::DrawFrameTimeHint

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 1366 · function

```
void UE::Sequencer::DrawFrameTimeHint(FSequencerSectionPainter & InPainter,const FFrameTime & CurrentTime,const FFrameTime & FrameTime,const TSharedPtr<INumericTypeInterface<double>> FrameNumberInterface,int32 LayerId)
```

AST · строки 1366–1416

```
1368 Объявляет — FString FrameTimeString;
1369 Если (FrameNumberInterface)
1371   Записывает в FrameTimeString значение FrameNumberInterface->ToString(FrameTime.AsDecimal())
1373 Иначе
1375   Записывает в FrameTimeString значение FString::FromInt(FrameTime.GetFrame().Value)
1378 Объявляет — const FSlateFontInfo SmallLayoutFont = FCoreStyle::GetDefaultFontStyle("Bold", 10);
1379 Объявляет — const TSharedRef< FSlateFontMeasure > FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
1380 Объявляет — FVector2D TextSize = FontMeasureService->Measure(FrameTimeString, SmallLayoutFont);
1382 Объявляет — const float PixelX = InPainter.GetTimeConverter().FrameToPixel(CurrentTime);
1385 Объявляет — static const float TextOffsetPx = 10.f;
1386 Объявляет — bool bDrawLeft = (InPainter.SectionGeometry.Size.X - PixelX) < (TextSize.X + 22.f) - TextOffsetPx;
1387 Объявляет — float TextPosition = bDrawLeft ? PixelX - TextSize.X - TextOffsetPx : PixelX + TextOffsetPx;
1389 Объявляет — const float MajorTickHeight = 9.0f;
1390 Объявляет — FVector2D TextOffset(TextPosition, InPainter.SectionGeometry.Size.Y - (MajorTickHeight + TextSize.Y));
1392 Объявляет — const FLinearColor DrawColor = FAppStyle::GetSlateColor("SelectionColor").GetColor(FWidgetStyle()).CopyWithNewOpacity(InPainter.GhostAlpha);
1393 Объявляет — const FVector2D BoxPadding = FVector2D(4.0f, 2.0f);
1396 Вызывает FSlateDrawElement::MakeBox( InPainter.DrawElements, LayerId, InPainter.SectionGeometry.ToPaintGeometry(TextSize + 2.0f * BoxPadding, FSlateLayoutTransform(TextOffset - BoxPadding)), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, FLinearColor::Black.CopyWithNewOpacity(0.5f * InPainter.GhostAlpha) )
1405 Объявляет — ESlateDrawEffect DrawEffects = InPainter.bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
1407 Вызывает FSlateDrawElement::MakeText( InPainter.DrawElements, LayerId, InPainter.SectionGeometry.ToPaintGeometry(TextSize, FSlateLayoutTransform(TextOffset)), FrameTimeString, SmallLayoutFont, DrawEffects, DrawColor )
```

<a id="sym-1091230"></a>

## UE::Sequencer::SSequencerSection::OnPaint

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 1418 · function

```
int32 UE::Sequencer::SSequencerSection::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 1418–1601

```
1420 Объявляет — TSharedPtr<FSectionModel> SectionModel = WeakSectionModel.Pin();
1421 Объявляет — UMovieSceneSection* SectionObject = SectionModel ? SectionModel->GetSection() : nullptr;
1422 Если (!SectionModel || !SectionObject)
1424   Возвращает LayerId
1427 Объявляет — TSharedPtr<FTrackAreaViewModel> TrackAreaViewModel = GetTrackAreaViewModel();
1428 Объявляет — const ISequencerEditTool* EditTool = TrackAreaViewModel->GetEditTool();
1429 Объявляет — TSharedPtr<ITrackAreaHotspot> Hotspot = EditTool ? EditTool->GetDragHotspot() : nullptr;
1430 Если (!Hotspot)
1432   Записывает в Hotspot значение TrackAreaViewModel->GetHotspot()
1435 Объявляет — UMovieSceneTrack* Track = SectionObject->GetTypedOuter<UMovieSceneTrack>();
1437 Объявляет — FGuid BindingID;
1438 Если (TSharedPtr<IObjectBindingExtension> ObjectBindingExtension = SectionModel->FindAncestorOfType<IObjectBindingExtension>())
1440   Записывает в BindingID значение ObjectBindingExtension->GetObjectGuid()
1442 Объявляет — const UMovieSceneCondition* Condition = MovieSceneHelpers::GetSequenceCondition(Track, SectionObject);
1444 Объявляет — const bool bConditionPasses = !Condition || MovieSceneHelpers::EvaluateSequenceCondition(BindingID, GetSequencer().GetFocusedTemplateID(), Condition, Track, GetSequencer().GetSharedPlaybackState());
1445 Объявляет — const bool bTrackDisabled = Track && (Track->IsEvalDisabled() || Track->IsRowEvalDisabled(SectionObject->GetRowIndex()));
1446 Объявляет — const bool bSectionLocalDisabled = SectionObject->IsLocalEvalDisabled();
1447 Объявляет — const bool bEnabled = bParentEnabled && SectionObject->IsActive() && bConditionPasses && !(bTrackDisabled) && !bSectionLocalDisabled;
1449 Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
1451 Объявляет — FGeometry SectionGeometry = MakeHandlesGeometry(AllottedGeometry);
1453 Объявляет — FSequencerSectionPainterImpl Painter(GetSequencer(), TrackAreaViewModel, SectionModel, OutDrawElements, SectionGeometry, *this);
1455 Объявляет — FGeometry PaintSpaceParentGeometry = ParentGeometry;
1456 Вызывает PaintSpaceParentGeometry.AppendTransform(FSlateLayoutTransform(Inverse(Args.GetWindowToDesktopTransform())))
1458 Записывает в Painter.ParentClippingRect значение PaintSpaceParentGeometry.GetLayoutBoundingRect()
1461 Записывает в Painter.ParentClippingRect.Top значение FMath::Max(Painter.ParentClippingRect.Top, MyCullingRect.Top)
1462 Записывает в Painter.ParentClippingRect.Bottom значение FMath::Min(Painter.ParentClippingRect.Bottom, MyCullingRect.Bottom)
1464 Записывает в Painter.SectionClippingRect значение Painter.SectionGeometry.GetLayoutBoundingRect().InsetBy(FMargin(1.f)).IntersectionWith(Painter.ParentClippingRect)
1466 Записывает в Painter.LayerId значение LayerId
1467 Записывает в Painter.bParentEnabled значение bEnabled
1468 Записывает в Painter.bIsHighlighted значение IsSectionHighlighted(SectionObject, Hotspot)
1469 Если (UMovieSceneSubSection* SubSection = Cast<UMovieSceneSubSection>(SectionObject))
1471   Если (( SubSection->GetNetworkMask() & GetSequencer().GetEvaluationTemplate().GetEmulatedNetworkMask() ) == EMovieSceneServerClientMask::None)
1473     Записывает в Painter.GhostAlpha значение .3f
1477 Записывает в Painter.bIsSelected значение GetSequencer().GetSelection().TrackArea.IsSelected(SectionModel)
1480 Записывает в LayerId значение SectionInterface->OnPaintSection(Painter)
1482 Объявляет — FLinearColor SelectionColor = FAppStyle::GetSlateColor(SequencerSectionConstants::SelectionColorName).GetColor(FWidgetStyle());
1484 Записывает в LayerId значение SCompoundWidget::OnPaint( Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bEnabled )
1488 Вызывает DrawSectionHandles(AllottedGeometry, OutDrawElements, LayerId, DrawEffects, SelectionColor, Hotspot)
1490 Записывает в Painter.LayerId значение (++LayerId)
1491 Вызывает PaintEasingHandles( Painter, SelectionColor, Hotspot )
1494 Обновляет LayerId операцией += с 10
1498 Объявляет — const float SectionThrobValue = GetSectionSelectionThrobValue();
1499 Если (SectionThrobValue != 0.f && GetSequencer().GetSelection().TrackArea.IsSelected(SectionModel))
1501   Объявляет — static const FName BackgroundTrackTintBrushName("Sequencer.Section.BackgroundTint");
1503   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry(), FAppStyle::GetBrush(BackgroundTrackTintBrushName), DrawEffects, SelectionColor.CopyWithNewOpacity(SectionThrobValue) )
1513 Записывает в LayerId значение Painter.LayerId
1516 Объявляет — FText SectionTitle = SectionInterface->GetSectionTitle();
1517 Объявляет — FMargin ContentPadding = SectionInterface->GetContentPadding();
1519 Объявляет — const int32 EaseInAmount = SectionObject->Easing.GetEaseInDuration();
1520 Если (EaseInAmount > 0)
1522   Обновляет ContentPadding.Left операцией += с Painter.GetTimeConverter().FrameToPixel(EaseInAmount) - Painter.GetTimeConverter().FrameToPixel(0)
1525 Если (!SectionTitle.IsEmpty())
1527   Объявляет — TViewModelPtr<IGeometryExtension> Geometry = SectionModel->FindAncestorOfType<IOutlinerExtension>().ImplicitCast();
1528   Объявляет — const float AllocatedFontHeight = (Geometry ? Geometry->GetVirtualGeometry().GetHeight() : SectionGeometry.Size.Y) - 4.f;
1531   Объявляет — FSlateClippingZone ClippingZone(Painter.SectionClippingRect);
1532   Вызывает OutDrawElements.PushClip(ClippingZone)
1534   Объявляет — FVector2D TopLeft = SectionGeometry.AbsoluteToLocal(Painter.SectionClippingRect.GetTopLeft()) + FVector2D(1.f, -1.f);
1535   Объявляет — FSlateFontInfo FontInfo = FAppStyle::GetFontStyle("NormalFont");
1537   Объявляет — TSharedRef<FSlateFontCache> FontCache = FSlateApplication::Get().GetRenderer()->GetFontCache();
1539   Объявляет — auto GetFontHeight = [&] { return FontCache->GetMaxCharacterHeight(FontInfo, 1.f) + FontCache->GetBaseline(FontInfo, 1.f); };
1543   Цикл с условием — while (GetFontHeight() > AllocatedFontHeight && FontInfo.Size > 7.f)
1545     Записывает в FontInfo.Size значение FMath::Max(FMath::FloorToInt(FontInfo.Size - 6.f), 7.f)
1548   Объявляет — float TitlePosition = ContentPadding.Top;
1549   Если (FontInfo.Size + ContentPadding.Top + ContentPadding.Bottom > AllocatedFontHeight)
1551     Записывает в TitlePosition значение (AllocatedFontHeight - FontInfo.Size) * 0.5f
1555   Вызывает FSlateDrawElement::MakeText( OutDrawElements, LayerId, SectionGeometry.MakeChild( FVector2D(SectionGeometry.Size.X, GetFontHeight()), FSlateLayoutTransform(TopLeft + FVector2D(ContentPadding.Left, TitlePosition) + FVector2D(1.f, 1.f)) ).ToPaintGeometry(), SectionTitle, FontInfo, DrawEffects, FLinearColor(0, 0, 0, .5f * Painter.GhostAlpha) )
1568   Вызывает FSlateDrawElement::MakeText( OutDrawElements, LayerId, SectionGeometry.MakeChild( FVector2D(SectionGeometry.Size.X, GetFontHeight()), FSlateLayoutTransform(TopLeft + FVector2D(ContentPadding.Left, TitlePosition)) ).ToPaintGeometry(), SectionTitle, FontInfo, DrawEffects, FColor(192, 192, 192, static_cast<uint8>(Painter.GhostAlpha * 255)) )
1581   Вызывает OutDrawElements.PopClip()
1584 Операция — ++LayerId
1586 Объявляет — TOptional<FFrameTime> SectionTime = SectionInterface->GetSectionTime(Painter);
1587 Если (SectionTime.IsSet())
1589   Объявляет — TSharedPtr<INumericTypeInterface<double>> NumericTypeInterface = GetSequencer().GetNumericTypeInterface(ENumericIntent::Position);
1590   Вызывает DrawFrameTimeHint(Painter, GetSequencer().GetLocalTime().Time, SectionTime.GetValue(), NumericTypeInterface, LayerId)
1593 Операция — ++LayerId
1595 Если (Painter.bClipRectEnabled)
1597   Вызывает OutDrawElements.PopClip()
1600 Возвращает LayerId
```

<a id="sym-1091231"></a>

## UE::Sequencer::SSequencerSection::OnPaint::__anon28d2f8a30302

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 1540 · function

```
UE::Sequencer::SSequencerSection::OnPaint::__anon28d2f8a30302
```

Лямбда AST · строки 1540–1542

```
1539 Захват лямбды — [&]
1541 Возвращает FontCache->GetMaxCharacterHeight(FontInfo, 1.f) + FontCache->GetBaseline(FontInfo, 1.f)
```

<a id="sym-1091232"></a>

## UE::Sequencer::SSequencerSection::PaintEasingHandles

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 1603 · function

```
void UE::Sequencer::SSequencerSection::PaintEasingHandles(FSequencerSectionPainter & InPainter,FLinearColor SelectionColor,TSharedPtr<ITrackAreaHotspot> Hotspot) const
```

AST · строки 1603–1796

```
1605 Если (!SectionInterface->GetSectionObject()->GetBlendType().IsValid())
1607   Завершает вызов без значения
1610 Если (Hotspot && !Hotspot->IsA<FSectionHotspotBase>())
1612   Завершает вызов без значения
1615 Объявляет — TSharedPtr<FSectionModel> SectionModel = WeakSectionModel.Pin();
1616 Объявляет — TSharedPtr<FSharedViewModelData> SharedModelData = SectionModel ? SectionModel->GetSharedData() : nullptr;
1617 Объявляет — TSharedPtr<FEditorSharedViewModelData> EditorSharedModelData = SharedModelData ? SharedModelData->CastThisShared<FEditorSharedViewModelData>() : nullptr;
1618 Если (!SectionModel || !EditorSharedModelData)
1620   Завершает вызов без значения
1623 Объявляет — TArray<TSharedPtr<FSectionModel>> AllUnderlappingSections;
1624 Если (IsSectionHighlighted(SectionInterface->GetSectionObject(), Hotspot))
1626   Если (SectionModel)
1628     Вызывает AllUnderlappingSections.Add(SectionModel)
1632 Перебор — for (const TSharedPtr<FSectionModel>& Section : GetUnderlappingSectionModels())
1634   Объявляет — UMovieSceneSection* SectionObject = Section->GetSection();
1635   Если (IsSectionHighlighted(SectionObject, Hotspot))
1637     Вызывает AllUnderlappingSections.AddUnique(Section)
1641 Объявляет — FTimeToPixel TimeToPixelConverter = InPainter.GetTimeConverter();
1642 Перебор — for (const TSharedPtr<FSectionModel>& UnderlappingSectionModel : AllUnderlappingSections)
1644   Объявляет — UMovieSceneSection* UnderlappingSectionObj = UnderlappingSectionModel->GetSection();
1645   Если (UnderlappingSectionObj->GetRange() == TRange<FFrameNumber>::All())
1647     Переходит к следующей итерации — continue;
1650   Объявляет — bool bDrawThisSectionsHandles = true;
1651   Объявляет — bool bLeftHandleActive = false;
1652   Объявляет — bool bRightHandleActive = false;
1655   Если (Hotspot)
1657     Если (const FSectionEasingHandleHotspot* EasingHotspot = Hotspot->CastThis<FSectionEasingHandleHotspot>())
1659       Записывает в bDrawThisSectionsHandles значение (EasingHotspot->WeakSectionModel.Pin() == UnderlappingSectionModel)
1660       Записывает в bLeftHandleActive значение EasingHotspot->HandleType == ESequencerEasingType::In
1661       Записывает в bRightHandleActive значение EasingHotspot->HandleType == ESequencerEasingType::Out
1663     Иначе
1663       Если (const FSectionEasingAreaHotspot* EasingAreaHotspot = Hotspot->CastThis<FSectionEasingAreaHotspot>())
1665         Перебор — for (const FEasingAreaHandle& Easing : EasingAreaHotspot->Easings)
1667           Объявляет — TSharedPtr<FSectionModel> EasingSectionModel = Easing.WeakSectionModel.Pin();
1668           Если (EasingSectionModel && EasingSectionModel->GetSection() == UnderlappingSectionObj)
1670             Если (Easing.EasingType == ESequencerEasingType::In)
1672               Записывает в bLeftHandleActive значение true
1674             Иначе
1676               Записывает в bRightHandleActive значение true
1679             Если (bLeftHandleActive && bRightHandleActive)
1681               Выходит из ближайшего цикла или switch — break;
1688   Объявляет — const UMovieSceneTrack* Track = UnderlappingSectionObj->GetTypedOuter<UMovieSceneTrack>();
1689   Объявляет — FMovieSceneSupportsEasingParams SupportsEasingParams(UnderlappingSectionObj);
1690   Объявляет — EMovieSceneTrackEasingSupportFlags EasingSupportFlags = Track->SupportsEasing(SupportsEasingParams);
1692   Если (!bDrawThisSectionsHandles || !EnumHasAnyFlags(EasingSupportFlags, EMovieSceneTrackEasingSupportFlags::ManualEasing))
1694     Переходит к следующей итерации — continue;
1699   Объявляет — const float HandleCornerRadius = 2.f;
1700   Объявляет — const float MinHandleSize = 8.f;
1702   Объявляет — const ESlateDrawEffect DrawEffects = InPainter.bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
1703   Объявляет — const bool bIsSectionToKey = Track->GetAllSections().Num() > 1 && IsSectionToKey(Track, UnderlappingSectionObj);
1709   Объявляет — const FLinearColor InactiveHandleColor = bIsSectionToKey ? FStyleColors::Success.GetColor(FWidgetStyle()) : FStyleColors::AccentYellow.GetColor(FWidgetStyle());
1710   Объявляет — const float HalfSectionHeight = SectionInterface->GetSectionHeight(EditorSharedModelData->GetEditor()->GetViewDensity()) / 2.f;
1711   Объявляет — const float HandleSize = FMath::Max(MinHandleSize, FMath::Min(HalfSectionHeight, SectionInterface->GetSectionGripSize())) + (bIsSectionToKey ? 3.f : 0.f);
1713   Объявляет — const FSlateBrush* HandleBrush = FAppStyle::GetBrush("Sequencer.Section.EasingHandle");
1714   Объявляет — FSlateResourceHandle HandleResource = FSlateApplication::Get().GetRenderer()->GetResourceHandle(*HandleBrush);
1716   Объявляет — const FSlateRenderTransform& HandleRenderTransform = InPainter.SectionGeometry.GetAccumulatedRenderTransform();
1718   Если (UnderlappingSectionObj->HasStartFrame() && EnumHasAllFlags(EasingSupportFlags, EMovieSceneTrackEasingSupportFlags::ManualEaseIn))
1720     Объявляет — TRange<FFrameNumber> EaseInRange = UnderlappingSectionObj->GetEaseInRange();
1721     Объявляет — const bool bHasEaseIn = !EaseInRange.IsEmpty();
1722     Объявляет — FFrameNumber HandleFrame = bHasEaseIn ? UE::MovieScene::DiscreteExclusiveUpper(EaseInRange) : UnderlappingSectionObj->GetInclusiveStartFrame();
1723     Объявляет — const float HandlePos(TimeToPixel->FrameToPixel(HandleFrame) - HandleOffsetPx);
1724     Объявляет — FColor HandleColor = (bLeftHandleActive ? SelectionColor : InactiveHandleColor).ToFColorSRGB();
1726     Объявляет — TArray<FSlateVertex> Verts;
1727     Вызывает Verts.Add(FSlateVertex::Make<ESlateVertexRounding::Disabled>(HandleRenderTransform, FVector2f(HandlePos, 0.f), FVector2f(0.f, 0.f), HandleColor))
1728     Вызывает Verts.Add(FSlateVertex::Make<ESlateVertexRounding::Disabled>(HandleRenderTransform, FVector2f(HandlePos, HandleCornerRadius), FVector2f(0.f, 0.1f), HandleColor))
1729     Вызывает Verts.Add(FSlateVertex::Make<ESlateVertexRounding::Disabled>(HandleRenderTransform, FVector2f(HandlePos + HandleCornerRadius, 0.f), FVector2f(0.1f, 0.f), HandleColor))
1730     Вызывает Verts.Add(FSlateVertex::Make<ESlateVertexRounding::Disabled>(HandleRenderTransform, FVector2f(HandlePos + HandleSize, 0.f), FVector2f(1.f, 0.f), HandleColor))
1731     Вызывает Verts.Add(FSlateVertex::Make<ESlateVertexRounding::Disabled>(HandleRenderTransform, FVector2f(HandlePos, HandleSize), FVector2f(0.f, 1.f), HandleColor))
1733     Объявляет — TArray<SlateIndex> Indices;
1734     Если (bHasEaseIn)
1736       Вызывает Indices.Add(0)
1736       Вызывает Indices.Add(3)
1736       Вызывает Indices.Add(4)
1738     Иначе
1740       Вызывает Indices.Add(1)
1740       Вызывает Indices.Add(2)
1740       Вызывает Indices.Add(3)
1741       Вызывает Indices.Add(1)
1741       Вызывает Indices.Add(3)
1741       Вызывает Indices.Add(4)
1744     Вызывает FSlateDrawElement::MakeCustomVerts( InPainter.DrawElements, InPainter.LayerId, HandleResource, Verts, Indices, nullptr, 0, 0, DrawEffects | ESlateDrawEffect::PreMultipliedAlpha )
1757   Если (UnderlappingSectionObj->HasEndFrame() && EnumHasAllFlags(EasingSupportFlags, EMovieSceneTrackEasingSupportFlags::ManualEaseOut))
1759     Объявляет — TRange<FFrameNumber> EaseOutRange = UnderlappingSectionObj->GetEaseOutRange();
1760     Объявляет — const bool bHasEaseOut = !EaseOutRange.IsEmpty();
1761     Объявляет — FFrameNumber HandleFrame = bHasEaseOut ? UE::MovieScene::DiscreteInclusiveLower(EaseOutRange) : UnderlappingSectionObj->GetExclusiveEndFrame();
1762     Объявляет — const float HandlePos(TimeToPixel->FrameToPixel(HandleFrame) + HandleOffsetPx);
1763     Объявляет — const FColor HandleColor = (bRightHandleActive ? SelectionColor : InactiveHandleColor).ToFColorSRGB();
1765     Объявляет — TArray<FSlateVertex> Verts;
1766     Вызывает Verts.Add(FSlateVertex::Make<ESlateVertexRounding::Disabled>(HandleRenderTransform, FVector2f(HandlePos, 0.f), FVector2f(1.f, 0.f), HandleColor))
1767     Вызывает Verts.Add(FSlateVertex::Make<ESlateVertexRounding::Disabled>(HandleRenderTransform, FVector2f(HandlePos - HandleCornerRadius, 0.f), FVector2f(0.9f, 0.f), HandleColor))
1768     Вызывает Verts.Add(FSlateVertex::Make<ESlateVertexRounding::Disabled>(HandleRenderTransform, FVector2f(HandlePos, HandleCornerRadius), FVector2f(1.f, 0.1f), HandleColor))
1769     Вызывает Verts.Add(FSlateVertex::Make<ESlateVertexRounding::Disabled>(HandleRenderTransform, FVector2f(HandlePos, HandleSize), FVector2f(1.f, 1.f), HandleColor))
1770     Вызывает Verts.Add(FSlateVertex::Make<ESlateVertexRounding::Disabled>(HandleRenderTransform, FVector2f(HandlePos - HandleSize, 0.f), FVector2f(0.f, 0.f), HandleColor))
1772     Объявляет — TArray<SlateIndex> Indices;
1773     Если (bHasEaseOut)
1775       Вызывает Indices.Add(0)
1775       Вызывает Indices.Add(3)
1775       Вызывает Indices.Add(4)
1777     Иначе
1779       Вызывает Indices.Add(4)
1779       Вызывает Indices.Add(1)
1779       Вызывает Indices.Add(2)
1780       Вызывает Indices.Add(4)
1780       Вызывает Indices.Add(2)
1780       Вызывает Indices.Add(3)
1783     Вызывает FSlateDrawElement::MakeCustomVerts( InPainter.DrawElements, InPainter.LayerId, HandleResource, Verts, Indices, nullptr, 0, 0, DrawEffects | ESlateDrawEffect::PreMultipliedAlpha )
```

<a id="sym-1091233"></a>

## UE::Sequencer::SSequencerSection::DrawSectionHandles

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 1799 · function

```
void UE::Sequencer::SSequencerSection::DrawSectionHandles(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId,ESlateDrawEffect DrawEffects,FLinearColor SelectionColor,TSharedPtr<ITrackAreaHotspot> Hotspot) const
```

AST · строки 1799–1932

```
1801 Если (CurveEditor::InputState::IsScrubTimeCommandPressed(FSequencerCommands::Get().ScrubTimeViewport))
1803   Завершает вызов без значения
1806 Объявляет — UMovieSceneSection* ThisSection = SectionInterface->GetSectionObject();
1807 Если (!ThisSection)
1809   Завершает вызов без значения
1812 Если (Hotspot && !Hotspot->IsA<FSectionHotspotBase>())
1814   Завершает вызов без значения
1817 Объявляет — TOptional<FSlateClippingState> PreviousClipState = OutDrawElements.GetClippingState();
1818 Если (PreviousClipState.IsSet())
1820   Вызывает OutDrawElements.PopClip()
1823 Вызывает OutDrawElements.PushClip(FSlateClippingZone(AllottedGeometry.GetLayoutBoundingRect()))
1825 Объявляет — TArray<TSharedPtr<FSectionModel>> AllUnderlappingSections;
1826 Если (IsSectionHighlighted(SectionInterface->GetSectionObject(), Hotspot))
1828   Если (TSharedPtr<FSectionModel> SectionModel = WeakSectionModel.Pin())
1830     Вызывает AllUnderlappingSections.Add(SectionModel)
1834 Перебор — for (const TSharedPtr<FSectionModel>& Section : GetUnderlappingSectionModels())
1836   Объявляет — UMovieSceneSection* SectionObject = Section->GetSection();
1837   Если (IsSectionHighlighted(SectionObject, Hotspot))
1839     Вызывает AllUnderlappingSections.AddUnique(Section)
1843 Объявляет — FGeometry SectionGeometry = MakeHandlesGeometry(AllottedGeometry);
1845 Перебор — for (TSharedPtr<FSectionModel> SectionModel : AllUnderlappingSections)
1847   Объявляет — UMovieSceneSection* UnderlappingSectionObj = SectionModel->GetSection();
1848   Объявляет — TSharedPtr<ISequencerSection> UnderlappingSection = SectionModel->GetSectionInterface();
1849   Если (!UnderlappingSection->SectionIsResizable() || UnderlappingSectionObj->GetRange() == TRange<FFrameNumber>::All())
1851     Переходит к следующей итерации — continue;
1854   Объявляет — bool bDrawThisSectionsHandles = (UnderlappingSectionObj == ThisSection && HandleOffsetPx != 0) || IsSectionHighlighted(UnderlappingSectionObj, Hotspot);
1855   Объявляет — bool bLeftHandleActive = false;
1856   Объявляет — bool bRightHandleActive = false;
1859   Если (TSharedPtr<FSectionResizeHotspot> ResizeHotspot = HotspotCast<FSectionResizeHotspot>(Hotspot))
1861     Если (ResizeHotspot->WeakSectionModel.Pin() == SectionModel)
1863       Записывает в bDrawThisSectionsHandles значение true
1864       Записывает в bLeftHandleActive значение ResizeHotspot->HandleType == FSectionResizeHotspot::Left
1865       Записывает в bRightHandleActive значение ResizeHotspot->HandleType == FSectionResizeHotspot::Right
1867     Иначе
1869       Записывает в bDrawThisSectionsHandles значение false
1873   Если (!bDrawThisSectionsHandles)
1875     Переходит к следующей итерации — continue;
1878   Объявляет — const float ThisHandleOffset = UnderlappingSectionObj == ThisSection ? HandleOffsetPx : 0.f;
1879   Объявляет — FVector2D GripSize( UnderlappingSection->GetSectionGripSize(), UnderlappingSection->GetSectionGripHeight(AllottedGeometry.Size.Y) );
1881   Объявляет — float Opacity = 0.85f;
1882   Если (ThisHandleOffset != 0)
1884     Записывает в Opacity значение FMath::Clamp(Opacity + ThisHandleOffset / GripSize.X * (1.f-Opacity), Opacity, 1.f)
1887   Объявляет — const FSlateBrush* LeftGripBrush = FAppStyle::GetBrush("Sequencer.Section.GripLeft");
1888   Объявляет — const FSlateBrush* RightGripBrush = FAppStyle::GetBrush("Sequencer.Section.GripRight");
1891   Если (UnderlappingSectionObj->HasStartFrame())
1893     Объявляет — FGeometry SectionRectLeft = SectionGeometry.MakeChild( GripSize, FSlateLayoutTransform(FVector2D( TimeToPixel->FrameToPixel(UnderlappingSectionObj->GetInclusiveStartFrame()) - ThisHandleOffset, 0.f )) );
1897     Вызывает FSlateDrawElement::MakeBox ( OutDrawElements, LayerId, SectionRectLeft.ToPaintGeometry(), LeftGripBrush, DrawEffects, (bLeftHandleActive ? SelectionColor : LeftGripBrush->GetTint(FWidgetStyle())).CopyWithNewOpacity(Opacity) )
1909   Если (UnderlappingSectionObj->HasEndFrame())
1911     Объявляет — FGeometry SectionRectRight = SectionGeometry.MakeChild( GripSize, FSlateLayoutTransform(FVector2D( TimeToPixel->FrameToPixel(UnderlappingSectionObj->GetExclusiveEndFrame()) - UnderlappingSection->GetSectionGripSize() + ThisHandleOffset, 0 )) );
1915     Вызывает FSlateDrawElement::MakeBox ( OutDrawElements, LayerId, SectionRectRight.ToPaintGeometry(), RightGripBrush, DrawEffects, (bRightHandleActive ? SelectionColor : RightGripBrush->GetTint(FWidgetStyle())).CopyWithNewOpacity(Opacity) )
1927 Вызывает OutDrawElements.PopClip()
1928 Если (PreviousClipState.IsSet())
1930   Вызывает OutDrawElements.GetClippingManager().PushClippingState(PreviousClipState.GetValue())
```

<a id="sym-1091234"></a>

## UE::Sequencer::SSequencerSection::Tick

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 1934 · function

```
void UE::Sequencer::SSequencerSection::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 1934–1984

```
1936 Объявляет — UMovieSceneSection* Section = SectionInterface->GetSectionObject();
1937 Объявляет — TSharedPtr<FSequencer> SequencerPtr = Sequencer.Pin();
1938 Объявляет — TSharedPtr<FSectionModel> SectionModel = WeakSectionModel.Pin();
1939 Объявляет — UMovieScene* MovieScene = Section ? Section->GetTypedOuter<UMovieScene>() : nullptr;
1941 Если (!Section || !SequencerPtr || !SectionModel || !MovieScene)
1943   Завершает вызов без значения
1946 Если (GetVisibility() == EVisibility::Visible)
1948   Если (Section->HasStartFrame() && Section->HasEndFrame())
1950     Объявляет — constexpr float MinSectionWidth = 1.f;
1952     Объявляет — FTimeToPixel TimeToPixelConverter(ParentGeometry, GetSequencer().GetViewRange(), MovieScene->GetTickResolution());
1953     Объявляет — const FFrameNumber SectionLength = UE::MovieScene::DiscreteSize(Section->ComputeEffectiveRange());
1954     Объявляет — const float SectionWidth = TimeToPixelConverter.FrameDeltaToPixel(SectionLength);
1956     Объявляет — const float GripSize = SectionInterface->GetSectionGripSize();
1957     Объявляет — const float FinalSectionWidth = FMath::Max(MinSectionWidth + GripSize * 2.f, SectionWidth);
1958     Записывает в HandleOffsetPx значение FMath::RoundToFloat((FinalSectionWidth - SectionWidth) * 0.5f)
1960   Иначе
1962     Записывает в HandleOffsetPx значение 0
1965   Объявляет — FGeometry SectionGeometry = MakeSectionGeometryWithoutHandles(AllottedGeometry);
1967   Объявляет — FTrackLaneVirtualAlignment VirtualAlignment = SectionModel->ArrangeVirtualTrackLaneView();
1968   Записывает в *TimeToPixel значение *WeakOwningTrackLane.Pin()->GetTrackAreaView()->GetTimeToPixel(VirtualAlignment.ViewSpaceID)
1969   Если (Section->HasStartFrame())
1971     Записывает в *TimeToPixel значение TimeToPixel->RelativeTo(Section->GetInclusiveStartFrame())
1973   Вызывает SectionInterface->Tick(SectionGeometry, ParentGeometry, InCurrentTime, InDeltaTime)
1975 Иначе
1977   Объявляет — FTrackLaneVirtualAlignment VirtualAlignment = SectionModel->ArrangeVirtualTrackLaneView();
1978   Записывает в *TimeToPixel значение *WeakOwningTrackLane.Pin()->GetTrackAreaView()->GetTimeToPixel(VirtualAlignment.ViewSpaceID)
1979   Если (Section->HasStartFrame())
1981     Записывает в *TimeToPixel значение TimeToPixel->RelativeTo(Section->GetInclusiveStartFrame())
```

<a id="sym-1091235"></a>

## UE::Sequencer::SSequencerSection::AddChildView

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 1986 · function

```
void UE::Sequencer::SSequencerSection::AddChildView(TSharedPtr<ITrackLaneWidget> ChildWidget,TWeakPtr<STrackLane> InWeakOwningLane)
```

Передаёт управление ChildLaneWidgets->AddWeakWidget с аргументами ChildWidget, InWeakOwningLane. Сам вызов записан как отдельная инструкция.

AST · строки 1986–1989

```
1988 Вызывает ChildLaneWidgets->AddWeakWidget(ChildWidget, InWeakOwningLane)
```

<a id="sym-1091236"></a>

## UE::Sequencer::SSequencerSection::OnModifiedIndirectly

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 1991 · function

```
void UE::Sequencer::SSequencerSection::OnModifiedIndirectly(UMovieSceneSignedObject * Object)
```

AST · строки 1991–1997

```
1993 Если (Object->IsA<UMovieSceneSection>())
1995   Вызывает UpdateUnderlappingSegments()
```

<a id="sym-1091237"></a>

## UE::Sequencer::SSequencerSection::GetTimeToPixel

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 1999 · function

```
TSharedRef<FTimeToPixel> UE::Sequencer::SSequencerSection::GetTimeToPixel() const
```

Возвращает результат TimeToPixel.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1999–2002

```
2001 Возвращает TimeToPixel.ToSharedRef()
```

<a id="sym-1091238"></a>

## UE::Sequencer::SSequencerSection::GetScreenSpace

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 2004 · function

```
FTimeToPixel UE::Sequencer::SSequencerSection::GetScreenSpace(const FGuid & ViewSpaceID) const
```

AST · строки 2004–2028

```
2006 Объявляет — using namespace UE::MovieScene;
2008 Объявляет — TSharedPtr<STrackLane> TrackLane = WeakOwningTrackLane.Pin();
2009 Объявляет — TSharedPtr<STrackAreaView> TrackArea = TrackLane ? TrackLane->GetTrackAreaView() : nullptr;
2010 Если (TrackArea)
2012   Объявляет — TSharedPtr<FTimeToPixel> Space = TrackArea->GetTimeToPixel(ViewSpaceID);
2014   Объявляет — TSharedPtr<FSectionModel> Section = WeakSectionModel.Pin();
2015   Если (Section)
2017     Объявляет — TRange<FFrameNumber> Range = Section->GetRange();
2018     Если (Range.GetLowerBound().IsClosed())
2020       Возвращает Space->RelativeTo(DiscreteInclusiveLower(Range))
2024   Возвращает *Space
2027 Возвращает *TimeToPixel
```

<a id="sym-1091239"></a>

## UE::Sequencer::SSequencerSection::OnMouseButtonDown

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 2031 · function

```
FReply UE::Sequencer::SSequencerSection::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2031–2034

```
2033 Возвращает FReply::Unhandled()
```

<a id="sym-1091240"></a>

## UE::Sequencer::SSequencerSection::MakeSectionGeometryWithoutHandles

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 2036 · function

```
FGeometry UE::Sequencer::SSequencerSection::MakeSectionGeometryWithoutHandles(const FGeometry & AllottedGeometry) const
```

AST · строки 2036–2047

```
2038 Объявляет — const FVector2f LocalSize = AllottedGeometry.GetLocalSize();
2040 Объявляет — FVector2f SectionSizeWithoutHandles = LocalSize - FVector2f(HandleOffsetPx * 2.f, 0.0f);
2041 Записывает в SectionSizeWithoutHandles.X значение FMath::Max(1.f, SectionSizeWithoutHandles.X)
2043 Возвращает AllottedGeometry.MakeChild( SectionSizeWithoutHandles, FSlateLayoutTransform(FVector2D(HandleOffsetPx, 0)) )
```

<a id="sym-1091241"></a>

## UE::Sequencer::SSequencerSection::MakeHandlesGeometry

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 2049 · function

```
FGeometry UE::Sequencer::SSequencerSection::MakeHandlesGeometry(const FGeometry & AllottedGeometry) const
```

AST · строки 2049–2061

```
2051 Объявляет — const FVector2f LocalSize = AllottedGeometry.GetLocalSize();
2053 Объявляет — FVector2f SectionSizeWithoutHandles = LocalSize - FVector2f(HandleOffsetPx * 2.f, 0.f);
2054 Записывает в SectionSizeWithoutHandles.X значение FMath::Max(1.f, SectionSizeWithoutHandles.X)
2055 Записывает в SectionSizeWithoutHandles.Y значение FMath::Max(1.f, SectionInterface->GetSectionGripHeight(SectionSizeWithoutHandles.Y))
2057 Возвращает AllottedGeometry.MakeChild( SectionSizeWithoutHandles, FSlateLayoutTransform(FVector2D(HandleOffsetPx, 0)) )
```

<a id="sym-1091242"></a>

## UE::Sequencer::SSequencerSection::UpdateUnderlappingSegments

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 2063 · function

```
void UE::Sequencer::SSequencerSection::UpdateUnderlappingSegments()
```

AST · строки 2063–2076

```
2065 Объявляет — TSharedPtr<FSectionModel> SectionModel = WeakSectionModel.Pin();
2066 Если (SectionModel)
2068   Записывает в UnderlappingSegments значение SectionModel->GetUnderlappingSections()
2069   Записывает в UnderlappingEasingSegments значение SectionModel->GetEasingSegments()
2071 Иначе
2073   Вызывает UnderlappingSegments.Reset()
2074   Вызывает UnderlappingEasingSegments.Reset()
```

<a id="sym-1091243"></a>

## UE::Sequencer::SSequencerSection::GetUnderlappingSectionModels

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 2078 · function

```
TArray<TSharedPtr<FSectionModel>> UE::Sequencer::SSequencerSection::GetUnderlappingSectionModels() const
```

AST · строки 2078–2092

```
2080 Объявляет — TArray<TSharedPtr<FSectionModel>> ValidSectionModels;
2081 Перебор — for (const FOverlappingSections& Segment : UnderlappingSegments)
2083   Перебор — for (const TWeakPtr<FSectionModel>& WeakSection : Segment.Sections)
2085     Если (TSharedPtr<FSectionModel> Section = WeakSection.Pin())
2087       Вызывает ValidSectionModels.AddUnique(Section)
2091 Возвращает ValidSectionModels
```

<a id="sym-1091244"></a>

## UE::Sequencer::SSequencerSection::OnMouseButtonDoubleClick

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 2094 · function

```
FReply UE::Sequencer::SSequencerSection::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 2094–2128

```
2096 Объявляет — TSharedPtr<FSectionModel> SectionModel = WeakSectionModel.Pin();
2097 Если (!SectionModel)
2099   Возвращает FReply::Handled()
2102 Если ( MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton )
2104   Объявляет — FReply Reply = SectionInterface->OnSectionDoubleClicked( MyGeometry, MouseEvent );
2105   Если (!Reply.IsEventHandled())
2108     Объявляет — FGuid ObjectBinding;
2109     Если (TSharedPtr<IObjectBindingExtension> ObjectBindingExtension = SectionModel->FindAncestorOfType<IObjectBindingExtension>())
2111       Записывает в ObjectBinding значение ObjectBindingExtension->GetObjectGuid()
2114     Записывает в Reply значение SectionInterface->OnSectionDoubleClicked(MyGeometry, MouseEvent, ObjectBinding)
2117   Если (Reply.IsEventHandled())
2119     Возвращает Reply
2122   Вызывает GetSequencer().ZoomToFit()
2124   Возвращает FReply::Handled()
2127 Возвращает FReply::Unhandled()
```

<a id="sym-1091245"></a>

## UE::Sequencer::SSequencerSection::OnMouseMove

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 2131 · function

```
FReply UE::Sequencer::SSequencerSection::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 2131–2155

```
2133 Если (CurveEditor::InputState::IsScrubTimeCommandPressed(FSequencerCommands::Get().ScrubTimeViewport))
2135   Если (TSharedPtr<FTrackAreaViewModel> TrackAreaViewModel = GetTrackAreaViewModel())
2137     Вызывает TrackAreaViewModel->SetHotspot(nullptr)
2139   Возвращает FReply::Unhandled()
2142 Если (MouseEvent.GetCursorDelta().Size() > 0)
2144   Если (CheckForEasingHandleInteraction(MouseEvent, MyGeometry) || CheckForEdgeInteraction(MouseEvent, MyGeometry) || CheckForEasingAreaInteraction(MouseEvent, MyGeometry) || CheckForSectionInteraction(MouseEvent, MyGeometry))
2154 Возвращает FReply::Unhandled()
```

<a id="sym-1091246"></a>

## UE::Sequencer::SSequencerSection::OnMouseButtonUp

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 2157 · function

```
FReply UE::Sequencer::SSequencerSection::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2157–2160

```
2159 Возвращает FReply::Unhandled()
```

<a id="sym-1091247"></a>

## UE::Sequencer::SSequencerSection::OnMouseLeave

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 2162 · function

```
void UE::Sequencer::SSequencerSection::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 2162–2171

```
2164 Вызывает SCompoundWidget::OnMouseLeave( MouseEvent )
2166 Объявляет — TSharedPtr<FTrackAreaViewModel> TrackAreaViewModel = GetTrackAreaViewModel();
2167 Если (TrackAreaViewModel)
2169   Вызывает TrackAreaViewModel->SetHotspot(nullptr)
```

<a id="sym-1091248"></a>

## UE::Sequencer::SSequencerSection::ThrobSectionSelection

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 2174 · function

```
void UE::Sequencer::SSequencerSection::ThrobSectionSelection(int32 ThrobCount)
```

AST · строки 2174–2177

```
2176 Записывает в SectionSelectionThrobEndTime значение FPlatformTime::Seconds() + ThrobCount*SectionThrobDurationSeconds
```

<a id="sym-1091249"></a>

## UE::Sequencer::SSequencerSection::ThrobKeySelection

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 2180 · function

```
void UE::Sequencer::SSequencerSection::ThrobKeySelection(int32 ThrobCount)
```

AST · строки 2180–2183

```
2182 Записывает в KeySelectionThrobEndTime значение FPlatformTime::Seconds() + ThrobCount*KeyThrobDurationSeconds
```

<a id="sym-1091250"></a>

## UE::Sequencer::EvaluateThrob

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 2185 · function

```
float UE::Sequencer::EvaluateThrob(float Alpha)
```

AST · строки 2185–2188

```
2187 Возвращает .5f - FMath::Cos(FMath::Pow(Alpha, 0.5f) * 2 * PI) * .5f
```

<a id="sym-1091251"></a>

## UE::Sequencer::SSequencerSection::GetSectionSelectionThrobValue

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 2190 · function

```
float UE::Sequencer::SSequencerSection::GetSectionSelectionThrobValue()
```

AST · строки 2190–2201

```
2192 Объявляет — double CurrentTime = FPlatformTime::Seconds();
2194 Если (SectionSelectionThrobEndTime > CurrentTime)
2196   Объявляет — float Difference = SectionSelectionThrobEndTime - CurrentTime;
2197   Возвращает EvaluateThrob(1.f - FMath::Fmod(Difference, SectionThrobDurationSeconds))
2200 Возвращает 0.f
```

<a id="sym-1091252"></a>

## UE::Sequencer::SSequencerSection::GetKeySelectionThrobValue

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 2203 · function

```
float UE::Sequencer::SSequencerSection::GetKeySelectionThrobValue()
```

AST · строки 2203–2214

```
2205 Объявляет — double CurrentTime = FPlatformTime::Seconds();
2207 Если (KeySelectionThrobEndTime > CurrentTime)
2209   Объявляет — float Difference = KeySelectionThrobEndTime - CurrentTime;
2210   Возвращает EvaluateThrob(1.f - FMath::Fmod(Difference, KeyThrobDurationSeconds))
2213 Возвращает 0.f
```

<a id="sym-1091253"></a>

## UE::Sequencer::SSequencerSection::IsSectionHighlighted

Source/Editor/Sequencer/Private/SSequencerSection.cpp, строка 2216 · function

```
bool UE::Sequencer::SSequencerSection::IsSectionHighlighted(UMovieSceneSection * InSection,TSharedPtr<ITrackAreaHotspot> Hotspot)
```

AST · строки 2216–2246

```
2218 Если (!Hotspot)
2220   Возвращает false
2223 Если (FKeyHotspot* KeyHotspot = Hotspot->CastThis<FKeyHotspot>())
2225   Перебор — for (const FSequencerSelectedKey& Key : KeyHotspot->Keys)
2227     Если (Key.Section == InSection)
2229       Возвращает true
2233 Иначе
2233   Если (FSectionEasingAreaHotspot* EasingAreaHotspot = Hotspot->CastThis<FSectionEasingAreaHotspot>())
2235     Возвращает EasingAreaHotspot->Contains(InSection)
2237   Иначе
2237     Если (FSectionHotspotBase* SectionHotspot = Hotspot->CastThis<FSectionHotspotBase>())
2239       Если (TSharedPtr<FSectionModel> SectionModel = SectionHotspot->WeakSectionModel.Pin())
2241         Возвращает SectionModel->GetSection() == InSection
2245 Возвращает false
```

<a id="sym-1091254"></a>

## UE::Sequencer::SSequencerSection::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/SSequencerSection.h, строка 36 · function

```
UE::Sequencer::SSequencerSection::SLATE_BEGIN_ARGS(SSequencerSection)
```

AST · строки 36–37

```
37 Пустое тело функции.
```

<a id="sym-1091255"></a>

## UE::Sequencer::SSequencerSection::SLATE_END_ARGS

Source/Editor/Sequencer/Private/SSequencerSection.h, строка 38 · prototype

```
UE::Sequencer::SSequencerSection::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1091256"></a>

## UE::Sequencer::SSequencerSection::~SSequencerSection

Source/Editor/Sequencer/Private/SSequencerSection.h, строка 41 · prototype

```
UE::Sequencer::SSequencerSection::~SSequencerSection()
```

[Разбор связанной реализации](symbols-1092.md#sym-1091212)

<a id="sym-1091257"></a>

## UE::Sequencer::SSequencerSection::GetSectionInterface

Source/Editor/Sequencer/Private/SSequencerSection.h, строка 46 · function

```
TSharedPtr<ISequencerSection> UE::Sequencer::SSequencerSection::GetSectionInterface() const
```

AST · строки 46–46

```
46 Возвращает SectionInterface
```

<a id="sym-1091258"></a>

## UE::Sequencer::SSequencerSection::CheckForEdgeInteraction

Source/Editor/Sequencer/Private/SSequencerSection.h, строка 56 · prototype

```
bool UE::Sequencer::SSequencerSection::CheckForEdgeInteraction(const FPointerEvent & MousePosition,const FGeometry & SectionGeometry)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091223)

Комментарий исходника

```
Checks for mouse interaction with the left and right edge of the section

@param MousePosition		The current screen space position of the mouse
@param SectionGeometry	The geometry of the section
```

<a id="sym-1091259"></a>

## UE::Sequencer::SSequencerSection::CheckForEasingHandleInteraction

Source/Editor/Sequencer/Private/SSequencerSection.h, строка 64 · prototype

```
bool UE::Sequencer::SSequencerSection::CheckForEasingHandleInteraction(const FPointerEvent & MousePosition,const FGeometry & SectionGeometry)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091222)

Комментарий исходника

```
Checks for mouse interaction with the ease in/out handles of the section

@param MousePosition		The current screen space position of the mouse
@param SectionGeometry	The geometry of the section
```

<a id="sym-1091260"></a>

## UE::Sequencer::SSequencerSection::CheckForEasingAreaInteraction

Source/Editor/Sequencer/Private/SSequencerSection.h, строка 72 · prototype

```
bool UE::Sequencer::SSequencerSection::CheckForEasingAreaInteraction(const FPointerEvent & MousePosition,const FGeometry & SectionGeometry)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091224)

Комментарий исходника

```
Checks for mouse interaction with the ease in/out area of the section

@param MousePosition		The current screen space position of the mouse
@param SectionGeometry	The geometry of the section
```

<a id="sym-1091261"></a>

## UE::Sequencer::SSequencerSection::CheckForSectionInteraction

Source/Editor/Sequencer/Private/SSequencerSection.h, строка 80 · prototype

```
bool UE::Sequencer::SSequencerSection::CheckForSectionInteraction(const FPointerEvent & MousePosition,const FGeometry & SectionGeometry)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091225)

Комментарий исходника

```
Checks for mouse interaction with the left/right grip handles of the section

@param MousePosition		The current screen space position of the mouse
@param SectionGeometry	The geometry of the section
```

<a id="sym-1091262"></a>

## UE::Sequencer::SSequencerSection::ComputeDesiredSize

Source/Editor/Sequencer/Private/SSequencerSection.h, строка 83 · prototype

```
FVector2D UE::Sequencer::SSequencerSection::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091218)

Комментарий исходника

```
~ SWidget interface
```

<a id="sym-1091263"></a>

## UE::Sequencer::SSequencerSection::OnPaint

Source/Editor/Sequencer/Private/SSequencerSection.h, строка 84 · prototype

```
int32 UE::Sequencer::SSequencerSection::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091230)

<a id="sym-1091264"></a>

## UE::Sequencer::SSequencerSection::Tick

Source/Editor/Sequencer/Private/SSequencerSection.h, строка 85 · prototype

```
void UE::Sequencer::SSequencerSection::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091234)

<a id="sym-1091265"></a>

## UE::Sequencer::SSequencerSection::OnMouseButtonDown

Source/Editor/Sequencer/Private/SSequencerSection.h, строка 86 · prototype

```
FReply UE::Sequencer::SSequencerSection::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091239)

<a id="sym-1091266"></a>

## UE::Sequencer::SSequencerSection::OnMouseButtonDoubleClick

Source/Editor/Sequencer/Private/SSequencerSection.h, строка 87 · prototype

```
FReply UE::Sequencer::SSequencerSection::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091244)

<a id="sym-1091267"></a>

## UE::Sequencer::SSequencerSection::OnMouseMove

Source/Editor/Sequencer/Private/SSequencerSection.h, строка 88 · prototype

```
FReply UE::Sequencer::SSequencerSection::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091245)

<a id="sym-1091268"></a>

## UE::Sequencer::SSequencerSection::OnMouseButtonUp

Source/Editor/Sequencer/Private/SSequencerSection.h, строка 89 · prototype

```
FReply UE::Sequencer::SSequencerSection::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091246)

<a id="sym-1091269"></a>

## UE::Sequencer::SSequencerSection::OnMouseLeave

Source/Editor/Sequencer/Private/SSequencerSection.h, строка 90 · prototype

```
void UE::Sequencer::SSequencerSection::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091247)

<a id="sym-1091270"></a>

## UE::Sequencer::SSequencerSection::GetAlignment

Source/Editor/Sequencer/Private/SSequencerSection.h, строка 93 · prototype

```
FTrackLaneScreenAlignment UE::Sequencer::SSequencerSection::GetAlignment(const ITrackLaneWidgetSpace & ScreenSpace,const FGeometry & InParentGeometry) const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091220)

Комментарий исходника

```
~ ITrackLaneWidget interface
```

<a id="sym-1091271"></a>

## UE::Sequencer::SSequencerSection::GetOverlapPriority

Source/Editor/Sequencer/Private/SSequencerSection.h, строка 94 · prototype

```
int32 UE::Sequencer::SSequencerSection::GetOverlapPriority() const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091221)

<a id="sym-1091272"></a>

## UE::Sequencer::SSequencerSection::ReportParentGeometry

Source/Editor/Sequencer/Private/SSequencerSection.h, строка 95 · prototype

```
void UE::Sequencer::SSequencerSection::ReportParentGeometry(const FGeometry & InParentGeometry)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091219)

<a id="sym-1091273"></a>

## UE::Sequencer::SSequencerSection::AsWidget

Source/Editor/Sequencer/Private/SSequencerSection.h, строка 96 · function

```
TSharedRef<const SWidget> UE::Sequencer::SSequencerSection::AsWidget() const
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает AsShared()
```

<a id="sym-1091274"></a>

## UE::Sequencer::SSequencerSection::AcceptsChildren

Source/Editor/Sequencer/Private/SSequencerSection.h, строка 97 · function

```
bool UE::Sequencer::SSequencerSection::AcceptsChildren() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 97–97

```
97 Возвращает true
```

<a id="sym-1091275"></a>

## UE::Sequencer::SSequencerSection::AddChildView

Source/Editor/Sequencer/Private/SSequencerSection.h, строка 98 · prototype

```
void UE::Sequencer::SSequencerSection::AddChildView(TSharedPtr<ITrackLaneWidget> ChildWidget,TWeakPtr<STrackLane> InWeakOwningLane)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091235)

<a id="sym-1091276"></a>

## UE::Sequencer::SSequencerSection::OnModifiedIndirectly

Source/Editor/Sequencer/Private/SSequencerSection.h, строка 101 · prototype

```
void UE::Sequencer::SSequencerSection::OnModifiedIndirectly(UMovieSceneSignedObject * Object)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091236)

Комментарий исходника

```
~ ISignedObjectEventHandler interface
```

<a id="sym-1091277"></a>

## UE::Sequencer::SSequencerSection::GetTimeToPixel

Source/Editor/Sequencer/Private/SSequencerSection.h, строка 104 · prototype

```
TSharedRef<FTimeToPixel> UE::Sequencer::SSequencerSection::GetTimeToPixel() const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091237)

Комментарий исходника

```
~ ISectionView interface
```

<a id="sym-1091278"></a>

## UE::Sequencer::SSequencerSection::GetScreenSpace

Source/Editor/Sequencer/Private/SSequencerSection.h, строка 107 · prototype

```
FTimeToPixel UE::Sequencer::SSequencerSection::GetScreenSpace(const FGuid & ViewSpaceID=FGuid ()) const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091238)

Комментарий исходника

```
~ ITrackLaneWidgetSpace interface
```

<a id="sym-1091279"></a>

## UE::Sequencer::SSequencerSection::PaintEasingHandles

Source/Editor/Sequencer/Private/SSequencerSection.h, строка 112 · prototype

```
void UE::Sequencer::SSequencerSection::PaintEasingHandles(FSequencerSectionPainter & InPainter,FLinearColor SelectionColor,TSharedPtr<ITrackAreaHotspot> Hotspot) const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091232)

Комментарий исходника

```
Paint the easing handles for this section
```

<a id="sym-1091280"></a>

## UE::Sequencer::SSequencerSection::DrawSectionHandles

Source/Editor/Sequencer/Private/SSequencerSection.h, строка 117 · prototype

```
void UE::Sequencer::SSequencerSection::DrawSectionHandles(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId,ESlateDrawEffect DrawEffects,FLinearColor SelectionColor,TSharedPtr<ITrackAreaHotspot> Hotspot) const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091233)

Комментарий исходника

```
Draw the section resize handles.
```

<a id="sym-1091281"></a>

## UE::Sequencer::SSequencerSection::GetSequencer

Source/Editor/Sequencer/Private/SSequencerSection.h, строка 120 · prototype

```
FSequencer & UE::Sequencer::SSequencerSection::GetSequencer() const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091226)

Комментарий исходника

```
@return the sequencer interface
```

<a id="sym-1091282"></a>

## UE::Sequencer::SSequencerSection::GetTrackAreaView

Source/Editor/Sequencer/Private/SSequencerSection.h, строка 123 · prototype

```
TSharedPtr<STrackAreaView> UE::Sequencer::SSequencerSection::GetTrackAreaView() const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091227)

Комментарий исходника

```
@return the track area view that this section belongs to
```

<a id="sym-1091283"></a>

## UE::Sequencer::SSequencerSection::GetTrackAreaViewModel

Source/Editor/Sequencer/Private/SSequencerSection.h, строка 126 · prototype

```
TSharedPtr<FTrackAreaViewModel> UE::Sequencer::SSequencerSection::GetTrackAreaViewModel() const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091228)

Комментарий исходника

```
@return the track area view-model that this section belongs to
```

<a id="sym-1091284"></a>

## UE::Sequencer::SSequencerSection::UpdateUnderlappingSegments

Source/Editor/Sequencer/Private/SSequencerSection.h, строка 131 · prototype

```
void UE::Sequencer::SSequencerSection::UpdateUnderlappingSegments()
```

[Разбор связанной реализации](symbols-1092.md#sym-1091242)

Комментарий исходника

```
Ensure that the cached array of underlapping sections is up to date
```

<a id="sym-1091285"></a>

## UE::Sequencer::SSequencerSection::GetUnderlappingSectionModels

Source/Editor/Sequencer/Private/SSequencerSection.h, строка 134 · prototype

```
TArray<TSharedPtr<FSectionModel>> UE::Sequencer::SSequencerSection::GetUnderlappingSectionModels() const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091243)

Комментарий исходника

```
@return the underlapping section models
```

<a id="sym-1091286"></a>

## UE::Sequencer::SSequencerSection::GetToolTipText

Source/Editor/Sequencer/Private/SSequencerSection.h, строка 139 · prototype

```
FText UE::Sequencer::SSequencerSection::GetToolTipText() const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091216)

Комментарий исходника

```
Retrieve the tooltip text for this section
```

<a id="sym-1091287"></a>

## UE::Sequencer::SSequencerSection::IsEnabled

Source/Editor/Sequencer/Private/SSequencerSection.h, строка 144 · prototype

```
bool UE::Sequencer::SSequencerSection::IsEnabled() const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091217)

Комментарий исходника

```
Check whether this section widget is enabled or not
```

<a id="sym-1091288"></a>

## UE::Sequencer::SSequencerSection::GetTopLevelChannelGroupVisibility

Source/Editor/Sequencer/Private/SSequencerSection.h, строка 149 · prototype

```
EVisibility UE::Sequencer::SSequencerSection::GetTopLevelChannelGroupVisibility() const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091213)

Комментарий исходника

```
Gets the visibility of this section's top-level channel
```

<a id="sym-1091289"></a>

## UE::Sequencer::SSequencerSection::GetTopLevelKeyBarColor

Source/Editor/Sequencer/Private/SSequencerSection.h, строка 154 · prototype

```
FLinearColor UE::Sequencer::SSequencerSection::GetTopLevelKeyBarColor() const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091214)

Комментарий исходника

```
Gets the color of the top-level key bar
```

<a id="sym-1091290"></a>

## UE::Sequencer::SSequencerSection::GetHandleOffsetPadding

Source/Editor/Sequencer/Private/SSequencerSection.h, строка 159 · prototype

```
FMargin UE::Sequencer::SSequencerSection::GetHandleOffsetPadding() const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091215)

Комментарий исходника

```
Get the padding offset around the actual section's geometry
```

<a id="sym-1091291"></a>

## UE::Sequencer::SSequencerSection::MakeSectionGeometryWithoutHandles

Source/Editor/Sequencer/Private/SSequencerSection.h, строка 164 · prototype

```
FGeometry UE::Sequencer::SSequencerSection::MakeSectionGeometryWithoutHandles(const FGeometry & AllottedGeometry) const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091240)

Комментарий исходника

```
Creates geometry for a section without space for the handles
```

<a id="sym-1091292"></a>

## UE::Sequencer::SSequencerSection::MakeHandlesGeometry

Source/Editor/Sequencer/Private/SSequencerSection.h, строка 169 · prototype

```
FGeometry UE::Sequencer::SSequencerSection::MakeHandlesGeometry(const FGeometry & AllottedGeometry) const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091241)

Комментарий исходника

```
Creates geometry for the section handles
```

<a id="sym-1091293"></a>

## UE::Sequencer::SSequencerSection::ThrobSectionSelection

Source/Editor/Sequencer/Private/SSequencerSection.h, строка 174 · prototype

```
void UE::Sequencer::SSequencerSection::ThrobSectionSelection(int32 ThrobCount=1)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091248)

Комментарий исходника

```
Indicate that the current section selection should throb the specified number of times. A single throb takes 0.2s.
```

<a id="sym-1091294"></a>

## UE::Sequencer::SSequencerSection::ThrobKeySelection

Source/Editor/Sequencer/Private/SSequencerSection.h, строка 177 · prototype

```
void UE::Sequencer::SSequencerSection::ThrobKeySelection(int32 ThrobCount=1)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091249)

Комментарий исходника

```
Indicate that the current key selection should throb the specified number of times. A single throb takes 0.2s.
```

<a id="sym-1091295"></a>

## UE::Sequencer::SSequencerSection::GetKeySelectionThrobValue

Source/Editor/Sequencer/Private/SSequencerSection.h, строка 180 · prototype

```
float UE::Sequencer::SSequencerSection::GetKeySelectionThrobValue()
```

[Разбор связанной реализации](symbols-1092.md#sym-1091252)

Комментарий исходника

```
Get a value between 0 and 1 that indicates the amount of throb-scale to apply to the currently selected keys
```

<a id="sym-1091296"></a>

## UE::Sequencer::SSequencerSection::GetSectionSelectionThrobValue

Source/Editor/Sequencer/Private/SSequencerSection.h, строка 183 · prototype

```
float UE::Sequencer::SSequencerSection::GetSectionSelectionThrobValue()
```

[Разбор связанной реализации](symbols-1092.md#sym-1091251)

Комментарий исходника

```
Get a value between 0 and 1 that indicates the amount of throb-scale to apply to the currently selected sections
```

<a id="sym-1091297"></a>

## UE::Sequencer::SSequencerSection::IsSectionHighlighted

Source/Editor/Sequencer/Private/SSequencerSection.h, строка 186 · prototype

```
bool UE::Sequencer::SSequencerSection::IsSectionHighlighted(UMovieSceneSection * InSection,TSharedPtr<ITrackAreaHotspot> Hotspot)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091253)

Комментарий исходника

```
Check to see whether the specified section is highlighted
```

<a id="sym-1091298"></a>

## SSequencerSectionOverlay::OnPaint

Source/Editor/Sequencer/Private/SSequencerSectionOverlay.cpp, строка 5 · function

```
int32 SSequencerSectionOverlay::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 5–20

```
7 Объявляет — FPaintViewAreaArgs PaintArgs;
8 Записывает в PaintArgs.bDisplayTickLines значение bDisplayTickLines.Get()
9 Записывает в PaintArgs.bDisplayScrubPosition значение bDisplayScrubPosition.Get()
10 Записывает в PaintArgs.bDisplayMarkedFrames значение bDisplayMarkedFrames.Get()
12 Если (PaintPlaybackRangeArgs.IsSet())
14   Записывает в PaintArgs.PlaybackRangeArgs значение PaintPlaybackRangeArgs.Get()
17 Вызывает TimeSliderController->OnPaintViewArea( AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, ShouldBeEnabled( bParentEnabled ), PaintArgs )
19 Возвращает SCompoundWidget::OnPaint( Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled )
```

<a id="sym-1091299"></a>

## SSequencerSectionOverlay::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/SSequencerSectionOverlay.h, строка 20 · function

```
SSequencerSectionOverlay::SLATE_BEGIN_ARGS(SSequencerSectionOverlay)
```

AST · строки 20–24

```
21 Инициализирует — : _DisplayTickLines( true ) , _DisplayScrubPosition( false ) , _DisplayMarkedFrames( false )
24 Пустое тело функции.
```

<a id="sym-1091300"></a>

## SSequencerSectionOverlay::SLATE_ATTRIBUTE

Source/Editor/Sequencer/Private/SSequencerSectionOverlay.h, строка 25 · function

```
SSequencerSectionOverlay::SLATE_ATTRIBUTE(bool,DisplayTickLines)
```

Границы Ctags · строки 25–39

```
34 Записывает в bDisplayScrubPosition значение InArgs._DisplayScrubPosition
35 Записывает в bDisplayTickLines значение InArgs._DisplayTickLines
36 Записывает в bDisplayMarkedFrames значение InArgs._DisplayMarkedFrames
37 Записывает в PaintPlaybackRangeArgs значение InArgs._PaintPlaybackRangeArgs
38 Записывает в TimeSliderController значение InTimeSliderController
```

<a id="sym-1091301"></a>

## SSequencerSectionOverlay::OnPaint

Source/Editor/Sequencer/Private/SSequencerSectionOverlay.h, строка 43 · prototype

```
int32 SSequencerSectionOverlay::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091298)

Комментарий исходника

```
SWidget Interface
```

<a id="sym-1091302"></a>

## SSequencerShotFilterOverlay::Construct

Source/Editor/Sequencer/Private/SSequencerShotFilterOverlay.cpp, строка 11 · function

```
void SSequencerShotFilterOverlay::Construct(const FArguments & InArgs,TSharedRef<FSequencer> InSequencer)
```

AST · строки 11–15

```
13 Записывает в ViewRange значение InArgs._ViewRange
14 Записывает в Sequencer значение InSequencer
```

<a id="sym-1091303"></a>

## SSequencerShotFilterOverlay::OnPaint

Source/Editor/Sequencer/Private/SSequencerShotFilterOverlay.cpp, строка 21 · function

```
int32 SSequencerShotFilterOverlay::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 21–53

```
23 Объявляет — float Alpha = Sequencer.Pin()->GetOverlayFadeCurve();
25 Если (Alpha > 0.f)
27   Объявляет — FTimeToPixel TimeToPixelConverter(AllottedGeometry, ViewRange.Get(), Sequencer.Pin()->GetFocusedTickResolution());
29   Объявляет — TRange<float> TimeBounds = TRange<float>( TimeToPixelConverter.PixelToSeconds(0), TimeToPixelConverter.PixelToSeconds(AllottedGeometry.GetLocalSize().X) );
34   Объявляет — TArray< TRange<float> > OverlayRanges = ComputeOverlayRanges(TimeBounds, CachedFilteredRanges);
36   Цикл — for (int32 i = 0; i < OverlayRanges.Num(); ++i)
38     Объявляет — float LowerBound = TimeToPixelConverter.SecondsToPixel(OverlayRanges[i].GetLowerBoundValue());
39     Объявляет — float UpperBound = TimeToPixelConverter.SecondsToPixel(OverlayRanges[i].GetUpperBoundValue());
41     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FVector2f(UpperBound - LowerBound, AllottedGeometry.GetLocalSize().Y), FSlateLayoutTransform(FVector2f(LowerBound, 0.f))), FAppStyle::GetBrush("Sequencer.ShotFilter"), ESlateDrawEffect::None, FLinearColor(1.f, 1.f, 1.f, Alpha) )
52 Возвращает LayerId
```

<a id="sym-1091304"></a>

## SSequencerShotFilterOverlay::ComputeDesiredSize

Source/Editor/Sequencer/Private/SSequencerShotFilterOverlay.cpp, строка 56 · function

```
FVector2D SSequencerShotFilterOverlay::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами 100, 100. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает FVector2D(100, 100)
```

<a id="sym-1091305"></a>

## SSequencerShotFilterOverlay::ComputeOverlayRanges

Source/Editor/Sequencer/Private/SSequencerShotFilterOverlay.cpp, строка 65 · function

```
TArray<TRange<float>> SSequencerShotFilterOverlay::ComputeOverlayRanges(TRange<float> TimeBounds,TArray<TRange<float>> RangesToSubtract) const
```

AST · строки 65–94

```
67 Объявляет — TArray<TRange<float>> FilteredRanges;
68 Вызывает FilteredRanges.Add(TimeBounds)
74 Цикл — for (int32 i = 0; i < RangesToSubtract.Num(); ++i)
76   Объявляет — TRange<float>& CurrentRange = RangesToSubtract[i];
79   Если (CurrentRange.Overlaps(TimeBounds))
81     Объявляет — TArray<TRange<float>> NewFilteredRanges;
83     Цикл — for (int32 j = 0; j < FilteredRanges.Num(); ++j)
85       Объявляет — TArray<TRange<float>> SubtractedRanges = TRange<float>::Difference(FilteredRanges[j], CurrentRange);
86       Вызывает NewFilteredRanges.Append(SubtractedRanges)
89     Записывает в FilteredRanges значение NewFilteredRanges
93 Возвращает FilteredRanges
```

<a id="sym-1091306"></a>

## SSequencerShotFilterOverlay::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/SSequencerShotFilterOverlay.h, строка 24 · function

```
SSequencerShotFilterOverlay::SLATE_BEGIN_ARGS(SSequencerShotFilterOverlay)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1091307"></a>

## SSequencerShotFilterOverlay::SLATE_ATTRIBUTE

Source/Editor/Sequencer/Private/SSequencerShotFilterOverlay.h, строка 25 · prototype

```
SSequencerShotFilterOverlay::SLATE_ATTRIBUTE(TRange<double>,ViewRange)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1091308"></a>

## SSequencerShotFilterOverlay::OnPaint

Source/Editor/Sequencer/Private/SSequencerShotFilterOverlay.h, строка 34 · prototype

```
int32 SSequencerShotFilterOverlay::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091303)

<a id="sym-1091309"></a>

## SSequencerShotFilterOverlay::ComputeDesiredSize

Source/Editor/Sequencer/Private/SSequencerShotFilterOverlay.h, строка 35 · prototype

```
FVector2D SSequencerShotFilterOverlay::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091304)

<a id="sym-1091310"></a>

## SSequencerShotFilterOverlay::ComputeOverlayRanges

Source/Editor/Sequencer/Private/SSequencerShotFilterOverlay.h, строка 43 · prototype

```
TArray<TRange<float>> SSequencerShotFilterOverlay::ComputeOverlayRanges(TRange<float> TimeBounds,TArray<TRange<float>> RangesToSubtract) const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091305)

Комментарий исходника

```
Given a range of time bounds, find what ranges still should be
filtered based on shot filters
```

<a id="sym-1091311"></a>

## SSequencerSplitterOverlay::Construct

Source/Editor/Sequencer/Private/SSequencerSplitterOverlay.h, строка 23 · function

```
void SSequencerSplitterOverlay::Construct(const FArguments & InArgs)
```

AST · строки 23–43

```
25 Вызывает SetVisibility(EVisibility::SelfHitTestInvisible)
27 Записывает в Splitter значение SArgumentNew(InArgs, SSplitter)
28 Вызывает Splitter->SetVisibility(EVisibility::HitTestInvisible)
29 Операция — AddSlot() [ Splitter.ToSharedRef() ]
34 Цикл — for (int32 Index = 0; Index < Splitter->GetChildren()->Num() - 1; ++Index)
36   Операция — AddSlot() .Padding(TAttribute<FMargin>::Create(TAttribute<FMargin>::FGetter::CreateSP(this, &SSequencerSplitterOverlay::GetSplitterHandlePadding, Index))) [ SNew(SBox) .Visibility(EVisibility::Visible) ]
```

<a id="sym-1091312"></a>

## SSequencerSplitterOverlay::OnArrangeChildren

Source/Editor/Sequencer/Private/SSequencerSplitterOverlay.h, строка 45 · function

```
void SSequencerSplitterOverlay::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 45–78

```
47 Объявляет — FArrangedChildren SplitterChildren(ArrangedChildren.GetFilter());
48 Вызывает Splitter->ArrangeChildren(AllottedGeometry, SplitterChildren)
50 Вызывает SlotPadding.Reset()
52 Цикл — for (int32 Index = 0; Index < SplitterChildren.Num() - 1; ++Index)
54   Объявляет — const auto& ThisGeometry = SplitterChildren[Index].Geometry;
55   Объявляет — const auto& NextGeometry = SplitterChildren[Index + 1].Geometry;
57   Если (Splitter->GetOrientation() == EOrientation::Orient_Horizontal)
59     Вызывает SlotPadding.Add(FMargin( ThisGeometry.Position.X + ThisGeometry.GetLocalSize().X, 0, AllottedGeometry.Size.X - NextGeometry.Position.X, 0) )
66   Иначе
68     Вызывает SlotPadding.Add(FMargin( 0, ThisGeometry.Position.Y + ThisGeometry.GetLocalSize().Y, 0, AllottedGeometry.Size.Y - NextGeometry.Position.Y) )
77 Вызывает SOverlay::OnArrangeChildren(AllottedGeometry, ArrangedChildren)
```

<a id="sym-1091313"></a>

## SSequencerSplitterOverlay::GetSplitterHandlePadding

Source/Editor/Sequencer/Private/SSequencerSplitterOverlay.h, строка 80 · function

```
FMargin SSequencerSplitterOverlay::GetSplitterHandlePadding(int32 Index) const
```

AST · строки 80–88

```
82 Если (SlotPadding.IsValidIndex(Index))
84   Возвращает SlotPadding[Index]
87 Возвращает 0.f
```

<a id="sym-1091314"></a>

## SSequencerSplitterOverlay::OnCursorQuery

Source/Editor/Sequencer/Private/SSequencerSplitterOverlay.h, строка 90 · function

```
FCursorReply SSequencerSplitterOverlay::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

Возвращает результат Splitter->OnCursorQuery с аргументами MyGeometry, CursorEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает Splitter->OnCursorQuery(MyGeometry, CursorEvent)
```

<a id="sym-1091315"></a>

## SSequencerSplitterOverlay::OnMouseButtonDown

Source/Editor/Sequencer/Private/SSequencerSplitterOverlay.h, строка 95 · function

```
FReply SSequencerSplitterOverlay::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 95–105

```
97 Объявляет — FReply Reply = Splitter->OnMouseButtonDown(MyGeometry, MouseEvent);
98 Если (Reply.GetMouseCaptor().IsValid())
101   Вызывает Reply.CaptureMouse( SharedThis(this) )
102   Вызывает SetVisibility(EVisibility::Visible)
104 Возвращает Reply
```

<a id="sym-1091316"></a>

## SSequencerSplitterOverlay::OnMouseCaptureLost

Source/Editor/Sequencer/Private/SSequencerSplitterOverlay.h, строка 107 · function

```
void SSequencerSplitterOverlay::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

AST · строки 107–111

```
109 Вызывает SetVisibility(EVisibility::SelfHitTestInvisible)
110 Вызывает SOverlay::OnMouseCaptureLost(CaptureLostEvent)
```

<a id="sym-1091317"></a>

## SSequencerSplitterOverlay::OnMouseButtonUp

Source/Editor/Sequencer/Private/SSequencerSplitterOverlay.h, строка 113 · function

```
FReply SSequencerSplitterOverlay::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 113–121

```
115 Объявляет — FReply Reply = Splitter->OnMouseButtonUp(MyGeometry, MouseEvent);
116 Если (Reply.ShouldReleaseMouse())
118   Вызывает SetVisibility(EVisibility::SelfHitTestInvisible)
120 Возвращает Reply
```

<a id="sym-1091318"></a>

## SSequencerSplitterOverlay::OnMouseMove

Source/Editor/Sequencer/Private/SSequencerSplitterOverlay.h, строка 122 · function

```
FReply SSequencerSplitterOverlay::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат Splitter->OnMouseMove с аргументами MyGeometry, MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает Splitter->OnMouseMove(MyGeometry, MouseEvent)
```

<a id="sym-1091319"></a>

## SSequencerSplitterOverlay::OnMouseLeave

Source/Editor/Sequencer/Private/SSequencerSplitterOverlay.h, строка 126 · function

```
void SSequencerSplitterOverlay::OnMouseLeave(const FPointerEvent & MouseEvent)
```

Возвращает результат Splitter->OnMouseLeave с аргументами MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает Splitter->OnMouseLeave(MouseEvent)
```

<a id="sym-1091320"></a>

## SSequencerStretchBox::Construct

Source/Editor/Sequencer/Private/SSequencerStretchBox.cpp, строка 14 · function

```
void SSequencerStretchBox::Construct(const FArguments & InArgs,const TSharedRef<FSequencer> & InSequencer,USequencerSettings & InSettings,const TSharedRef<INumericTypeInterface<double>> & InNumericTypeInterface)
```

AST · строки 14–107

```
16 Записывает в SequencerPtr значение InSequencer
17 Записывает в Settings значение &InSettings
18 Записывает в NumericTypeInterface значение InNumericTypeInterface
20 Записывает в CachedStretchTime значение FFrameNumber(0)
21 Записывает в CachedShrinkTime значение FFrameNumber(0)
23 Объявляет — const FDockTabStyle* GenericTabStyle = &FCoreStyle::Get().GetWidgetStyle<FDockTabStyle>("Docking.Tab");
24 Объявляет — const FButtonStyle* const CloseButtonStyle = &GenericTabStyle->CloseButtonStyle;
26 Операция — ChildSlot [ SAssignNew(Border, SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.DarkGroupBorder")) .Padding(6.0f) .Visibility(EVisibility::Collapsed) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ToolTipText(LOCTEXT("StretchForward_Tooltip", "Stretch time from the current time forwards")) .OnClicked(this, &SSequencerStretchBox::OnStretchButtonClicked) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.14")) .Text(FEditorFontGlyphs::Angle_Right) ] ] + SHorizontalBox::Slot() .Padding(6.0f, 0.0f, 0.0f, 0.0f) .AutoWidth() [ SAssignNew(StretchEntryBox, SNumericEntryBox<double>) .MinDesiredValueWidth(32.0f) .TypeInterface(NumericTypeInterface) .ToolTipText(LOCTEXT("StretchDelta_Tooltip", "The amount of time to stretch forward in front of the current time")) .OnValueCommitted(this, &SSequencerStretchBox::OnStretchCommitted) .OnValueChanged(this, &SSequencerStretchBox::OnStretchChanged) .Value_Lambda([this](){ return CachedStretchTime.Value; }) ] + SHorizontalBox::Slot() .Padding(6.0f, 0.0f, 0.0f, 0.0f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ToolTipText(LOCTEXT("ShrinkForward_Tooltip", "Shrink time in front of the current time")) .OnClicked(this, &SSequencerStretchBox::OnShrinkButtonClicked) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.14")) .Text(FEditorFontGlyphs::Angle_Left) ] ] + SHorizontalBox::Slot() .Padding(6.0f, 0.0f, 0.0f, 0.0f) .AutoWidth() [ SAssignNew(ShrinkEntryBox, SNumericEntryBox<double>) .MinDesiredValueWidth(32.0f) .TypeInterface(NumericTypeInterface) .ToolTipText(LOCTEXT("ShrinkDelta_Tooltip", "The amount of time to shrink in front of the current time")) .OnValueCommitted(this, &SSequencerStretchBox::OnShrinkCommitted) .OnValueChanged(this, &SSequencerStretchBox::OnShrinkChanged) .Value_Lambda([this]() { return CachedShrinkTime.Value; }) ] + SHorizontalBox::Slot() .Padding(3.0f, 0.0f, 0.0f, 0.0f) .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle( CloseButtonStyle ) .OnClicked( this, &SSequencerStretchBox::OnCloseButtonClicked ) .ContentPadding( 0 ) [ SNew(SSpacer) .Size( CloseButtonStyle->Normal.ImageSize ) ] ] ] ]
```

<a id="sym-1091321"></a>

## SSequencerStretchBox::Construct::__anond95ba2f40102

Source/Editor/Sequencer/Private/SSequencerStretchBox.cpp, строка 59 · function

```
SSequencerStretchBox::Construct::__anond95ba2f40102()
```

Лямбда AST · строки 59–59

```
59 Захват лямбды — [this]
59 Возвращает CachedStretchTime.Value
```

<a id="sym-1091322"></a>

## SSequencerStretchBox::Construct::__anond95ba2f40202

Source/Editor/Sequencer/Private/SSequencerStretchBox.cpp, строка 87 · function

```
SSequencerStretchBox::Construct::__anond95ba2f40202()
```

Лямбда AST · строки 87–87

```
87 Захват лямбды — [this]
87 Возвращает CachedShrinkTime.Value
```

<a id="sym-1091323"></a>

## SSequencerStretchBox::ToggleVisibility

Source/Editor/Sequencer/Private/SSequencerStretchBox.cpp, строка 110 · function

```
void SSequencerStretchBox::ToggleVisibility()
```

AST · строки 110–129

```
112 Объявляет — FSlateApplication& SlateApplication = FSlateApplication::Get();
114 Если (Border->GetVisibility() == EVisibility::Visible)
116   Если (LastFocusedWidget.IsValid())
118     Вызывает SlateApplication.SetAllUserFocus(LastFocusedWidget.Pin(), EFocusCause::Navigation)
121   Вызывает Border->SetVisibility(EVisibility::Collapsed)
123 Иначе
125   Вызывает Border->SetVisibility(EVisibility::Visible)
126   Записывает в LastFocusedWidget значение SlateApplication.GetUserFocusedWidget(0)
127   Вызывает SlateApplication.SetAllUserFocus(StretchEntryBox, EFocusCause::Navigation)
```

<a id="sym-1091324"></a>

## SSequencerStretchBox::OnStretchCommitted

Source/Editor/Sequencer/Private/SSequencerStretchBox.cpp, строка 131 · function

```
void SSequencerStretchBox::OnStretchCommitted(double Value,ETextCommit::Type CommitType)
```

Передаёт управление OnStretchChanged с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 131–134

```
133 Вызывает OnStretchChanged(Value)
```

<a id="sym-1091325"></a>

## SSequencerStretchBox::OnStretchChanged

Source/Editor/Sequencer/Private/SSequencerStretchBox.cpp, строка 136 · function

```
void SSequencerStretchBox::OnStretchChanged(double Value)
```

AST · строки 136–139

```
138 Записывает в CachedStretchTime значение FFrameTime::FromDecimal(Value).GetFrame()
```

<a id="sym-1091326"></a>

## SSequencerStretchBox::OnShrinkCommitted

Source/Editor/Sequencer/Private/SSequencerStretchBox.cpp, строка 141 · function

```
void SSequencerStretchBox::OnShrinkCommitted(double Value,ETextCommit::Type CommitType)
```

Передаёт управление OnShrinkChanged с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 141–144

```
143 Вызывает OnShrinkChanged(Value)
```

<a id="sym-1091327"></a>

## SSequencerStretchBox::OnShrinkChanged

Source/Editor/Sequencer/Private/SSequencerStretchBox.cpp, строка 146 · function

```
void SSequencerStretchBox::OnShrinkChanged(double Value)
```

AST · строки 146–149

```
148 Записывает в CachedShrinkTime значение FFrameTime::FromDecimal(Value).GetFrame()
```

<a id="sym-1091328"></a>

## SSequencerStretchBox::OnStretchButtonClicked

Source/Editor/Sequencer/Private/SSequencerStretchBox.cpp, строка 151 · function

```
FReply SSequencerStretchBox::OnStretchButtonClicked()
```

AST · строки 151–161

```
153 Если (CachedStretchTime != 0)
155   Объявляет — TSharedPtr<FSequencer> Sequencer = SequencerPtr.Pin();
157   Вызывает Sequencer->StretchTime(CachedStretchTime)
160 Возвращает FReply::Handled()
```

<a id="sym-1091329"></a>

## SSequencerStretchBox::OnShrinkButtonClicked

Source/Editor/Sequencer/Private/SSequencerStretchBox.cpp, строка 163 · function

```
FReply SSequencerStretchBox::OnShrinkButtonClicked()
```

AST · строки 163–173

```
165 Если (CachedShrinkTime != 0)
167   Объявляет — TSharedPtr<FSequencer> Sequencer = SequencerPtr.Pin();
169   Вызывает Sequencer->ShrinkTime(CachedShrinkTime)
172 Возвращает FReply::Handled()
```

<a id="sym-1091330"></a>

## SSequencerStretchBox::OnCloseButtonClicked

Source/Editor/Sequencer/Private/SSequencerStretchBox.cpp, строка 175 · function

```
FReply SSequencerStretchBox::OnCloseButtonClicked()
```

AST · строки 175–180

```
177 Вызывает ToggleVisibility()
179 Возвращает FReply::Handled()
```

<a id="sym-1091331"></a>

## SSequencerStretchBox::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/SSequencerStretchBox.h, строка 21 · function

```
SSequencerStretchBox::SLATE_BEGIN_ARGS(SSequencerStretchBox)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1091332"></a>

## SSequencerStretchBox::SLATE_END_ARGS

Source/Editor/Sequencer/Private/SSequencerStretchBox.h, строка 22 · prototype

```
SSequencerStretchBox::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1091333"></a>

## SSequencerStretchBox::ToggleVisibility

Source/Editor/Sequencer/Private/SSequencerStretchBox.h, строка 28 · prototype

```
void SSequencerStretchBox::ToggleVisibility()
```

[Разбор связанной реализации](symbols-1092.md#sym-1091323)

Комментарий исходника

```
Toggle the widget's visibility.
```

<a id="sym-1091334"></a>

## SSequencerStretchBox::OnStretchButtonClicked

Source/Editor/Sequencer/Private/SSequencerStretchBox.h, строка 33 · prototype

```
FReply SSequencerStretchBox::OnStretchButtonClicked()
```

[Разбор связанной реализации](symbols-1092.md#sym-1091328)

Комментарий исходника

```
Callback for transform operations.
```

<a id="sym-1091335"></a>

## SSequencerStretchBox::OnShrinkButtonClicked

Source/Editor/Sequencer/Private/SSequencerStretchBox.h, строка 34 · prototype

```
FReply SSequencerStretchBox::OnShrinkButtonClicked()
```

[Разбор связанной реализации](symbols-1092.md#sym-1091329)

<a id="sym-1091336"></a>

## SSequencerStretchBox::OnStretchCommitted

Source/Editor/Sequencer/Private/SSequencerStretchBox.h, строка 35 · prototype

```
void SSequencerStretchBox::OnStretchCommitted(double Value,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091324)

<a id="sym-1091337"></a>

## SSequencerStretchBox::OnStretchChanged

Source/Editor/Sequencer/Private/SSequencerStretchBox.h, строка 36 · prototype

```
void SSequencerStretchBox::OnStretchChanged(double Value)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091325)

<a id="sym-1091338"></a>

## SSequencerStretchBox::OnShrinkCommitted

Source/Editor/Sequencer/Private/SSequencerStretchBox.h, строка 37 · prototype

```
void SSequencerStretchBox::OnShrinkCommitted(double Value,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091326)

<a id="sym-1091339"></a>

## SSequencerStretchBox::OnShrinkChanged

Source/Editor/Sequencer/Private/SSequencerStretchBox.h, строка 38 · prototype

```
void SSequencerStretchBox::OnShrinkChanged(double Value)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091327)

<a id="sym-1091340"></a>

## SSequencerStretchBox::OnCloseButtonClicked

Source/Editor/Sequencer/Private/SSequencerStretchBox.h, строка 41 · prototype

```
FReply SSequencerStretchBox::OnCloseButtonClicked()
```

[Разбор связанной реализации](symbols-1092.md#sym-1091330)

Комментарий исходника

```
Callback for when the close button is clicked.
```

<a id="sym-1091341"></a>

## SSequencerTimePanel::Construct

Source/Editor/Sequencer/Private/SSequencerTimePanel.cpp, строка 26 · function

```
void SSequencerTimePanel::Construct(const FArguments & InArgs,TWeakPtr<FSequencer> InSequencer)
```

AST · строки 26–218

```
28 Записывает в WeakSequencer значение InSequencer
30 Объявляет — TArray<FCommonFrameRateInfo> TickResolutionRates;
32 Объявляет — TArrayView<const FCommonFrameRateInfo> CommonRates = FCommonFrameRates::GetAll();
33 Вызывает TickResolutionRates.Append(CommonRates.GetData(), CommonRates.Num())
35 Вызывает TickResolutionRates.Add(FCommonFrameRateInfo{ FFrameRate(1000, 1), LOCTEXT("1000_Name", "1000 fps (ms precision)"), LOCTEXT("1000_Description", "Allows placement of sequence keys and sections with millisecond precision") })
36 Вызывает TickResolutionRates.Add(FCommonFrameRateInfo{ FFrameRate(24000, 1), LOCTEXT("24000_Name", "24000 fps (all integer rates + 23.976)"), LOCTEXT("24000_Description", "A very high framerate that allows frame-accurate evaluation of all common integer frame rates as well as NTSC 24.") })
37 Вызывает TickResolutionRates.Add(FCommonFrameRateInfo{ FFrameRate(60000, 1), LOCTEXT("60000_Name", "60000 fps (all integer rates + 29.97 & 59.94)"), LOCTEXT("60000_Description", "A very high framerate that allows frame-accurate evaluation of all common integer frame rates as well as NTSC 30 and 60.") })
38 Вызывает TickResolutionRates.Add(FCommonFrameRateInfo{ FFrameRate(120000, 1), LOCTEXT("120000_Name", "120000 fps (all common rates)"), LOCTEXT("120000_Description", "A very high framerate that allows frame-accurate evaluation of all common integer and NTSC frame rates.") })
41 Объявляет — FText Description = LOCTEXT("Description", "Sequences stores section start times and keys at points in time called 'ticks'.\n\nThe size of a single tick is defined per-sequence; it is recommended that you choose a tick-interval that fits into your desired display rate or content frame rates. Increasing the resolution will reduce the total supported time range.");
43 Объявляет — static float VerticalGridPadding = 15.f;
44 Объявляет — static float HorizontalGridPadding = 10.f;
46 Объявляет — static FMargin Col1Padding(0.f, 0.f, HorizontalGridPadding, VerticalGridPadding);
47 Объявляет — static FMargin Col2Padding(HorizontalGridPadding, 0.f, 0.f, VerticalGridPadding);
48 Записывает в bIsRecursive значение true
50 Объявляет — static FLinearColor WarningColor(FColor(0xffbbbb44));
51 Операция — ChildSlot [ SNew(SScrollBox) + SScrollBox::Slot() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(16.f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .AutoWrapText(true) .Text(Description) ] +SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f, 10.0f) [ SNew(SBorder) .Padding(FMargin(10.0f, 10.0f)) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) [ SNew(SGridPanel) .FillColumn(1, 1.f) + SGridPanel::Slot(0, 0) .Padding(Col1Padding) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(LOCTEXT("NewTickInterval", "Desired Tick Interval")) ] + SGridPanel::Slot(1, 0) .HAlign(HAlign_Left) .Padding(Col2Padding) [ SNew(SFrameRatePicker) .RecommendedText(LOCTEXT("CompatibleWithDisplayRate", "Compatible with this sequence")) .NotRecommendedText(LOCTEXT("NotCompatibleWithDisplayRate", "Other")) .NotRecommendedToolTip(LOCTEXT("NotCompatibleWithDisplayRate_Tip", "All other preset frame rates that are not compatible with the current display and tick rate")) .IsPresetRecommended(this, &SSequencerTimePanel::IsRecommendedResolution) .PresetValues(MoveTemp(TickResolutionRates)) .Value(this, &SSequencerTimePanel::GetCurrentTickResolution) .OnValueChanged(this, &SSequencerTimePanel::OnSetTickResolution) ] + SGridPanel::Slot(0, 1) .HAlign(HAlign_Right) .Padding(FMargin(0, 0, HorizontalGridPadding, 0)) [ SNew(STextBlock) .Text(LOCTEXT("ApplyRecursively", "Apply Recursively")) .ToolTipText(LOCTEXT("ApplyRecursively_Tooltip", "If true then the tick rate change will propagate to all child sub-sequences of the current sequence. The UI warnings only apply to the top level sequence.")) ] + SGridPanel::Slot(1, 1) .HAlign(HAlign_Left) .Padding(FMargin(HorizontalGridPadding, 0, 0, 0)) [ SNew(SCheckBox) .IsChecked(this, &SSequencerTimePanel::GetIsRecursive) .OnCheckStateChanged(this, &SSequencerTimePanel::OnSetIsRecursive) ] + SGridPanel::Slot(0, 2) .ColumnSpan(2) .Padding(FMargin(0.f, VerticalGridPadding, 0.f, VerticalGridPadding)) .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ SNew(STextBlock) .Text(LOCTEXT("NewTickInterval_Tip", "Sequence will have the following properties if applied:")) ] + SGridPanel::Slot(0, 3) .Padding(Col1Padding) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(LOCTEXT("ResultingRange", "Time Range")) ] + SGridPanel::Slot(1, 3) .Padding(Col2Padding) [ SNew(STextBlock) .Text(this, &SSequencerTimePanel::GetSupportedTimeRange) ] + SGridPanel::Slot(0, 4) .Padding(Col1Padding) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(LOCTEXT("SupportedFrameRates", "Supported Rates")) ] + SGridPanel::Slot(1, 4) .Padding(Col2Padding) [ SAssignNew(CommonFrameRates, SVerticalBox) ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(5.f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) .Visibility(this, &SSequencerTimePanel::GetWarningVisibility) + SHorizontalBox::Slot() .Padding(FMargin(0.f, 0.f, 7.f, 0.f)) .AutoWidth() [ SNew(STextBlock) .ColorAndOpacity(WarningColor) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.11")) .Text(FText::FromString(FString(TEXT("\xf071"))) /*fa-exclamation-triangle*/) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .ColorAndOpacity(WarningColor) .Text(LOCTEXT("ApplyWarning", "Applying these settings may result in changes to key positions or section boundaries.")) ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(0.0f, 3.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Bottom) .Padding(8, 0) [ SNew(SPrimaryButton) .Text(LOCTEXT("ApplyButtonText", "Apply")) .OnClicked(this, &SSequencerTimePanel::Apply) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Bottom) [ SNew(SButton) .Text(LOCTEXT("CancelButtonText", "Cancel")) .OnClicked(this, &SSequencerTimePanel::Close) ] ] ] ] ]
217 Вызывает UpdateCommonFrameRates()
```

<a id="sym-1091342"></a>

## SSequencerTimePanel::Close

Source/Editor/Sequencer/Private/SSequencerTimePanel.cpp, строка 220 · function

```
FReply SSequencerTimePanel::Close()
```

AST · строки 220–226

```
222 Вызывает CurrentTickResolution.Reset()
223 Объявляет — TSharedRef<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow( AsShared() ).ToSharedRef();
224 Вызывает FSlateApplication::Get().RequestDestroyWindow( ParentWindow )
225 Возвращает FReply::Handled()
```

<a id="sym-1091343"></a>

## SSequencerTimePanel::Apply

Source/Editor/Sequencer/Private/SSequencerTimePanel.cpp, строка 228 · function

```
FReply SSequencerTimePanel::Apply()
```

AST · строки 228–285

```
230 Объявляет — UMovieSceneSequence* Sequence = GetFocusedSequence();
231 Объявляет — UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
233 Если (MovieScene)
235   Объявляет — FFrameRate Src = MovieScene->GetTickResolution();
236   Объявляет — FFrameRate Dst = GetCurrentTickResolution();
237   Объявляет — bool bRecursive = GetIsRecursive() == ECheckBoxState::Checked;
239   Объявляет — FScopedTransaction ScopedTransaction(FText::Format(LOCTEXT("MigrateFrameTimes", "Convert sequence tick interval from {0} to {1}"), Src.ToPrettyText(), Dst.ToPrettyText()));
245   Операция — struct FSequenceReadOnlyVisitor : UE::MovieScene::ISequenceVisitor { virtual void VisitSubSequence(UMovieSceneSequence* InSequence, const FGuid&, const UE::MovieScene::FSubSequenceSpace& LocalSpace) { if (InSequence->GetMovieScene()->IsReadOnly()) { ReadOnlyMovieScenes.Add(InSequence->GetMovieScene()); } } TArray<UMovieScene*> ReadOnlyMovieScenes; }
257   Объявляет — UE::MovieScene::FSequenceVisitParams Params;
258   Записывает в Params.bVisitRootTracks значение true
259   Записывает в Params.bVisitSubSequences значение true
260   Объявляет — FSequenceReadOnlyVisitor ReadOnlyVisitor;
261   Вызывает VisitSequence(Sequence, Params, ReadOnlyVisitor)
263   Перебор — for (UMovieScene* ReadOnlyMovieScene : ReadOnlyVisitor.ReadOnlyMovieScenes)
265     Вызывает UE_LOGF(LogMovieScene, Log, "The following sequence was read-only but had its tick resolution adjusted automatically. No action is required. %ls", *ReadOnlyMovieScene->GetPathName())
268   Если (ReadOnlyVisitor.ReadOnlyMovieScenes.Num() > 0)
270     Объявляет — FNotificationInfo Info(LOCTEXT("ReadOnlyScenesEdited", "Edited read-only sequence, see output log for details. No action is required."));
271     Записывает в Info.bFireAndForget значение true
272     Записывает в Info.FadeOutDuration значение 0.5f
273     Записывает в Info.ExpireDuration значение 5.0f
275     Объявляет — TSharedPtr<SNotificationItem> NotificationPtr = FSlateNotificationManager::Get().AddNotification(Info);
276     Вызывает NotificationPtr->SetCompletionState(SNotificationItem::CS_Success)
281   Вызывает UE::MovieScene::TimeHelpers::MigrateFrameTimes(Src, Dst, MovieScene, bRecursive)
284 Возвращает Close()
```

<a id="sym-1091344"></a>

## SSequencerTimePanel::Apply::FSequenceReadOnlyVisitor::VisitSubSequence

Source/Editor/Sequencer/Private/SSequencerTimePanel.cpp, строка 247 · function

```
void SSequencerTimePanel::Apply::FSequenceReadOnlyVisitor::VisitSubSequence(UMovieSceneSequence * InSequence,const FGuid &,const UE::MovieScene::FSubSequenceSpace & LocalSpace)
```

AST · строки 247–253

```
249 Если (InSequence->GetMovieScene()->IsReadOnly())
251   Вызывает ReadOnlyMovieScenes.Add(InSequence->GetMovieScene())
```

<a id="sym-1091345"></a>

## SSequencerTimePanel::GetWarningVisibility

Source/Editor/Sequencer/Private/SSequencerTimePanel.cpp, строка 287 · function

```
EVisibility SSequencerTimePanel::GetWarningVisibility() const
```

AST · строки 287–291

```
289 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
290 Возвращает Sequencer.IsValid() && Sequencer->GetFocusedTickResolution().IsMultipleOf(GetCurrentTickResolution()) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1091346"></a>

## SSequencerTimePanel::UpdateCommonFrameRates

Source/Editor/Sequencer/Private/SSequencerTimePanel.cpp, строка 293 · function

```
void SSequencerTimePanel::UpdateCommonFrameRates()
```

AST · строки 293–320

```
295 Объявляет — TArray<FCommonFrameRateInfo> CompatibleRates;
296 Перебор — for (const FCommonFrameRateInfo& Info : FCommonFrameRates::GetAll())
298   Если (Info.FrameRate.IsMultipleOf(GetCurrentTickResolution()))
300     Вызывает CompatibleRates.Add(Info)
304 Вызывает CompatibleRates.Sort( [=](const FCommonFrameRateInfo& A, const FCommonFrameRateInfo& B) { return A.FrameRate.AsDecimal() < B.FrameRate.AsDecimal(); } )
311 Вызывает CommonFrameRates->ClearChildren()
312 Перебор — for (const FCommonFrameRateInfo& FrameRate : CompatibleRates)
314   Операция — CommonFrameRates->AddSlot() [ SNew(STextBlock) .Text(FrameRate.DisplayName) ]
```

<a id="sym-1091347"></a>

## SSequencerTimePanel::UpdateCommonFrameRates::__anoneaaa504d0102

Source/Editor/Sequencer/Private/SSequencerTimePanel.cpp, строка 306 · function

```
SSequencerTimePanel::UpdateCommonFrameRates::__anoneaaa504d0102(const FCommonFrameRateInfo& A, const FCommonFrameRateInfo& B)
```

Лямбда AST · строки 306–308

```
305 Захват лямбды — [=]
307 Возвращает A.FrameRate.AsDecimal() < B.FrameRate.AsDecimal()
```

<a id="sym-1091348"></a>

## SSequencerTimePanel::GetSupportedTimeRange

Source/Editor/Sequencer/Private/SSequencerTimePanel.cpp, строка 322 · function

```
FText SSequencerTimePanel::GetSupportedTimeRange() const
```

AST с фрагментами · строки 322–338

```
324 Объявляет — double FrameRate = GetCurrentTickResolution().AsDecimal();
326 Объявляет — int64 TotalMaxSeconds = static_cast<int64>(TNumericLimits<int32>::Max() / FrameRate);
328 Объявляет — int64 Days = (TotalMaxSeconds ) / 86400;
329 Объявляет — int64 Hours = (TotalMaxSeconds % 86400) / 3600;
330 Объявляет — int64 Minutes = (TotalMaxSeconds % 3600 ) / 60;
331 Объявляет — int64 Seconds = (TotalMaxSeconds % 60 );
333 Объявляет — FString String = Days > 0 ? FString::Printf(TEXT("+/- %02" INT64_FMT "d %02" INT64_FMT "h %02" INT64_FMT "m %02" INT64_FMT "s"), Days, Hours, Minutes, Seconds) : FString::Printf(TEXT("+/- %02" INT64_FMT "h %02" INT64_FMT "m %02" INT64_FMT "s"), Hours, Minutes, Seconds);
337 Возвращает FText::FromString(String)
```

<a id="sym-1091349"></a>

## SSequencerTimePanel::GetFocusedSequence

Source/Editor/Sequencer/Private/SSequencerTimePanel.cpp, строка 340 · function

```
UMovieSceneSequence * SSequencerTimePanel::GetFocusedSequence() const
```

AST · строки 340–344

```
342 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
343 Возвращает Sequencer.IsValid() ? Sequencer->GetFocusedMovieSceneSequence() : nullptr
```

<a id="sym-1091350"></a>

## SSequencerTimePanel::IsRecommendedResolution

Source/Editor/Sequencer/Private/SSequencerTimePanel.cpp, строка 346 · function

```
bool SSequencerTimePanel::IsRecommendedResolution(FFrameRate InFrameRate) const
```

AST · строки 346–350

```
348 Объявляет — UMovieSceneSequence* Sequence = GetFocusedSequence();
349 Возвращает !Sequence || (InFrameRate.IsFactorOf(Sequence->GetMovieScene()->GetDisplayRate()) && InFrameRate.IsFactorOf(Sequence->GetMovieScene()->GetTickResolution()))
```

<a id="sym-1091351"></a>

## SSequencerTimePanel::GetCurrentTickResolution

Source/Editor/Sequencer/Private/SSequencerTimePanel.cpp, строка 352 · function

```
FFrameRate SSequencerTimePanel::GetCurrentTickResolution() const
```

AST · строки 352–356

```
354 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
355 Возвращает CurrentTickResolution.Get(Sequencer.IsValid() ? Sequencer->GetFocusedTickResolution() : FFrameRate(24000, 1))
```

<a id="sym-1091352"></a>

## SSequencerTimePanel::OnSetTickResolution

Source/Editor/Sequencer/Private/SSequencerTimePanel.cpp, строка 358 · function

```
void SSequencerTimePanel::OnSetTickResolution(FFrameRate InTickResolution)
```

AST · строки 358–362

```
360 Записывает в CurrentTickResolution значение InTickResolution
361 Вызывает UpdateCommonFrameRates()
```

<a id="sym-1091353"></a>

## SSequencerTimePanel::GetIsRecursive

Source/Editor/Sequencer/Private/SSequencerTimePanel.cpp, строка 365 · function

```
ECheckBoxState SSequencerTimePanel::GetIsRecursive() const
```

Выбирает возвращаемое выражение по условию bIsRecursive. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 365–368

```
367 Возвращает bIsRecursive ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1091354"></a>

## SSequencerTimePanel::OnSetIsRecursive

Source/Editor/Sequencer/Private/SSequencerTimePanel.cpp, строка 370 · function

```
void SSequencerTimePanel::OnSetIsRecursive(ECheckBoxState InCheckBoxState)
```

AST · строки 370–373

```
372 Записывает в bIsRecursive значение InCheckBoxState == ECheckBoxState::Checked
```

<a id="sym-1091355"></a>

## SSequencerTimePanel::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/SSequencerTimePanel.h, строка 25 · function

```
SSequencerTimePanel::SLATE_BEGIN_ARGS(SSequencerTimePanel)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-1091356"></a>

## SSequencerTimePanel::SLATE_END_ARGS

Source/Editor/Sequencer/Private/SSequencerTimePanel.h, строка 26 · prototype

```
SSequencerTimePanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1091357"></a>

## SSequencerTimePanel::Close

Source/Editor/Sequencer/Private/SSequencerTimePanel.h, строка 32 · prototype

```
FReply SSequencerTimePanel::Close()
```

[Разбор связанной реализации](symbols-1092.md#sym-1091342)

<a id="sym-1091358"></a>

## SSequencerTimePanel::Apply

Source/Editor/Sequencer/Private/SSequencerTimePanel.h, строка 33 · prototype

```
FReply SSequencerTimePanel::Apply()
```

[Разбор связанной реализации](symbols-1092.md#sym-1091343)

<a id="sym-1091359"></a>

## SSequencerTimePanel::GetWarningVisibility

Source/Editor/Sequencer/Private/SSequencerTimePanel.h, строка 35 · prototype

```
EVisibility SSequencerTimePanel::GetWarningVisibility() const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091345)

<a id="sym-1091360"></a>

## SSequencerTimePanel::GetCurrentTickResolution

Source/Editor/Sequencer/Private/SSequencerTimePanel.h, строка 37 · prototype

```
FFrameRate SSequencerTimePanel::GetCurrentTickResolution() const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091351)

<a id="sym-1091361"></a>

## SSequencerTimePanel::IsRecommendedResolution

Source/Editor/Sequencer/Private/SSequencerTimePanel.h, строка 38 · prototype

```
bool SSequencerTimePanel::IsRecommendedResolution(FFrameRate InFrameRate) const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091350)

<a id="sym-1091362"></a>

## SSequencerTimePanel::GetSupportedTimeRange

Source/Editor/Sequencer/Private/SSequencerTimePanel.h, строка 40 · prototype

```
FText SSequencerTimePanel::GetSupportedTimeRange() const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091348)

<a id="sym-1091363"></a>

## SSequencerTimePanel::OnSetTickResolution

Source/Editor/Sequencer/Private/SSequencerTimePanel.h, строка 42 · prototype

```
void SSequencerTimePanel::OnSetTickResolution(FFrameRate InTickResolution)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091352)

<a id="sym-1091364"></a>

## SSequencerTimePanel::UpdateCommonFrameRates

Source/Editor/Sequencer/Private/SSequencerTimePanel.h, строка 44 · prototype

```
void SSequencerTimePanel::UpdateCommonFrameRates()
```

[Разбор связанной реализации](symbols-1092.md#sym-1091346)

<a id="sym-1091365"></a>

## SSequencerTimePanel::GetIsRecursive

Source/Editor/Sequencer/Private/SSequencerTimePanel.h, строка 46 · prototype

```
ECheckBoxState SSequencerTimePanel::GetIsRecursive() const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091353)

<a id="sym-1091366"></a>

## SSequencerTimePanel::OnSetIsRecursive

Source/Editor/Sequencer/Private/SSequencerTimePanel.h, строка 47 · prototype

```
void SSequencerTimePanel::OnSetIsRecursive(ECheckBoxState InCheckBoxState)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091354)

<a id="sym-1091367"></a>

## SSequencerTimePanel::GetFocusedSequence

Source/Editor/Sequencer/Private/SSequencerTimePanel.h, строка 50 · prototype

```
UMovieSceneSequence * SSequencerTimePanel::GetFocusedSequence() const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091349)

<a id="sym-1091368"></a>

## SSequencerTimePanel::MigrateFrameTimes

Source/Editor/Sequencer/Private/SSequencerTimePanel.h, строка 52 · prototype

```
void SSequencerTimePanel::MigrateFrameTimes(FFrameRate SourceRate,FFrameRate DestinationRate,UMovieScene * MovieScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1091369"></a>

## SSequencerTimePanel::MigrateFrameTimes

Source/Editor/Sequencer/Private/SSequencerTimePanel.h, строка 53 · prototype

```
void SSequencerTimePanel::MigrateFrameTimes(FFrameRate SourceRate,FFrameRate DestinationRate,UMovieSceneTrack * Track)
```

Реализация для этой записи пока не установлена.

<a id="sym-1091370"></a>

## SSequencerTimePanel::MigrateFrameTimes

Source/Editor/Sequencer/Private/SSequencerTimePanel.h, строка 54 · prototype

```
void SSequencerTimePanel::MigrateFrameTimes(FFrameRate SourceRate,FFrameRate DestinationRate,UMovieSceneSection * Section)
```

Реализация для этой записи пока не установлена.

<a id="sym-1091371"></a>

## SSequencerTransformBox::Construct

Source/Editor/Sequencer/Private/SSequencerTransformBox.cpp, строка 15 · function

```
void SSequencerTransformBox::Construct(const FArguments & InArgs,const TSharedRef<FSequencer> & InSequencer,USequencerSettings & InSettings,const TSharedRef<INumericTypeInterface<double>> & InNumericTypeInterface)
```

AST · строки 15–114

```
17 Записывает в SequencerPtr значение InSequencer
18 Записывает в Settings значение &InSettings
19 Записывает в NumericTypeInterface значение InNumericTypeInterface
21 Записывает в ScaleFactor значение 1.f
23 Объявляет — const FDockTabStyle* GenericTabStyle = &FCoreStyle::Get().GetWidgetStyle<FDockTabStyle>("Docking.Tab");
24 Объявляет — const FButtonStyle* const CloseButtonStyle = &GenericTabStyle->CloseButtonStyle;
26 Операция — ChildSlot [ SAssignNew(Border, SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.DarkGroupBorder")) .Padding(6.0f) .Visibility(EVisibility::Collapsed) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("PlusLabel", "+")) .OnClicked(this, &SSequencerTransformBox::OnPlusButtonClicked) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("MinusLabel", "-")) .OnClicked(this, &SSequencerTransformBox::OnMinusButtonClicked) ] + SHorizontalBox::Slot() .Padding(6.0f, 0.0f, 0.0f, 0.0f) .AutoWidth() [ SAssignNew(OffsetEntryBox, SNumericEntryBox<double>) .MinDesiredValueWidth(32.0f) .TypeInterface(NumericTypeInterface) .ToolTipText(LOCTEXT("TransformDelta_Tooltip", "The amount to offset the selected keys/sections by")) .OnValueCommitted(this, &SSequencerTransformBox::OnDeltaCommitted) .OnValueChanged(this, &SSequencerTransformBox::OnDeltaChanged) .Value_Lambda([this](){ return DeltaTime.IsSet() ? DeltaTime.GetValue().Value : 0.0; }) ] + SHorizontalBox::Slot() .Padding(6.0f, 0.0f, 0.0f, 0.0f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("MultiplyLabel", "*")) .OnClicked(this, &SSequencerTransformBox::OnMultiplyButtonClicked) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("DivideLabel", "/")) .OnClicked(this, &SSequencerTransformBox::OnDivideButtonClicked) ] + SHorizontalBox::Slot() .Padding(6.0f, 0.0f, 0.0f, 0.0f) .AutoWidth() [ SAssignNew(ScaleEntryBox, SNumericEntryBox<float>) .MinDesiredValueWidth(32.0f) .ToolTipText(LOCTEXT("TransformScale_Tooltip", "The amount to scale the selected keys/section by (about the local time)")) .OnValueCommitted(this, &SSequencerTransformBox::OnScaleCommitted) .OnValueChanged(this, &SSequencerTransformBox::OnScaleChanged) .Value_Lambda([this](){ return ScaleFactor; }) ] + SHorizontalBox::Slot() .Padding(3.0f, 0.0f, 0.0f, 0.0f) .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle( CloseButtonStyle ) .OnClicked( this, &SSequencerTransformBox::OnCloseButtonClicked ) .ContentPadding( 0 ) [ SNew(SSpacer) .Size( CloseButtonStyle->Normal.ImageSize ) ] ] ] ]
```

<a id="sym-1091372"></a>

## SSequencerTransformBox::Construct::__anon15f666330102

Source/Editor/Sequencer/Private/SSequencerTransformBox.cpp, строка 63 · function

```
SSequencerTransformBox::Construct::__anon15f666330102()
```

Лямбда AST · строки 63–63

```
63 Захват лямбды — [this]
63 Возвращает DeltaTime.IsSet() ? DeltaTime.GetValue().Value : 0.0
```

<a id="sym-1091373"></a>

## SSequencerTransformBox::Construct::__anon15f666330202

Source/Editor/Sequencer/Private/SSequencerTransformBox.cpp, строка 94 · function

```
SSequencerTransformBox::Construct::__anon15f666330202()
```

Лямбда AST · строки 94–94

```
94 Захват лямбды — [this]
94 Возвращает ScaleFactor
```

<a id="sym-1091374"></a>

## SSequencerTransformBox::ToggleVisibility

Source/Editor/Sequencer/Private/SSequencerTransformBox.cpp, строка 117 · function

```
void SSequencerTransformBox::ToggleVisibility()
```

AST · строки 117–141

```
119 Объявляет — FSlateApplication& SlateApplication = FSlateApplication::Get();
121 Если (Border->GetVisibility() == EVisibility::Visible)
123   Если (LastFocusedWidget.IsValid())
125     Вызывает SlateApplication.SetAllUserFocus(LastFocusedWidget.Pin(), EFocusCause::Navigation)
128   Вызывает Border->SetVisibility(EVisibility::Collapsed)
130 Иначе
132   Если (!DeltaTime.IsSet())
134     Вызывает InitializeDeltaTime()
137   Вызывает Border->SetVisibility(EVisibility::Visible)
138   Записывает в LastFocusedWidget значение SlateApplication.GetUserFocusedWidget(0)
139   Вызывает SlateApplication.SetAllUserFocus(OffsetEntryBox, EFocusCause::Navigation)
```

<a id="sym-1091375"></a>

## SSequencerTransformBox::OnDeltaCommitted

Source/Editor/Sequencer/Private/SSequencerTransformBox.cpp, строка 143 · function

```
void SSequencerTransformBox::OnDeltaCommitted(double Value,ETextCommit::Type CommitType)
```

Передаёт управление OnDeltaChanged с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 143–146

```
145 Вызывает OnDeltaChanged(Value)
```

<a id="sym-1091376"></a>

## SSequencerTransformBox::OnDeltaChanged

Source/Editor/Sequencer/Private/SSequencerTransformBox.cpp, строка 148 · function

```
void SSequencerTransformBox::OnDeltaChanged(double Value)
```

AST · строки 148–151

```
150 Записывает в DeltaTime значение FFrameTime::FromDecimal(Value).GetFrame()
```

<a id="sym-1091377"></a>

## SSequencerTransformBox::OnScaleCommitted

Source/Editor/Sequencer/Private/SSequencerTransformBox.cpp, строка 153 · function

```
void SSequencerTransformBox::OnScaleCommitted(float Value,ETextCommit::Type CommitType)
```

Передаёт управление OnScaleChanged с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 153–156

```
155 Вызывает OnScaleChanged(Value)
```

<a id="sym-1091378"></a>

## SSequencerTransformBox::OnScaleChanged

Source/Editor/Sequencer/Private/SSequencerTransformBox.cpp, строка 158 · function

```
void SSequencerTransformBox::OnScaleChanged(float Value)
```

Выполняет присваивание ScaleFactor из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 158–161

```
160 Записывает в ScaleFactor значение Value
```

<a id="sym-1091379"></a>

## SSequencerTransformBox::OnPlusButtonClicked

Source/Editor/Sequencer/Private/SSequencerTransformBox.cpp, строка 163 · function

```
FReply SSequencerTransformBox::OnPlusButtonClicked()
```

AST · строки 163–178

```
165 Если (!DeltaTime.IsSet())
167   Вызывает InitializeDeltaTime()
170 Если (DeltaTime.GetValue() != 0)
172   Объявляет — TSharedPtr<FSequencer> Sequencer = SequencerPtr.Pin();
174   Вызывает Sequencer->TransformSelection(DeltaTime.GetValue(), 1.f)
177 Возвращает FReply::Handled()
```

<a id="sym-1091380"></a>

## SSequencerTransformBox::OnMinusButtonClicked

Source/Editor/Sequencer/Private/SSequencerTransformBox.cpp, строка 180 · function

```
FReply SSequencerTransformBox::OnMinusButtonClicked()
```

AST · строки 180–195

```
182 Если (!DeltaTime.IsSet())
184   Вызывает InitializeDeltaTime()
187 Если (DeltaTime.GetValue() != 0)
189   Объявляет — TSharedPtr<FSequencer> Sequencer = SequencerPtr.Pin();
191   Вызывает Sequencer->TransformSelection(-DeltaTime.GetValue(), 1.f)
194 Возвращает FReply::Handled()
```

<a id="sym-1091381"></a>

## SSequencerTransformBox::OnMultiplyButtonClicked

Source/Editor/Sequencer/Private/SSequencerTransformBox.cpp, строка 197 · function

```
FReply SSequencerTransformBox::OnMultiplyButtonClicked()
```

AST · строки 197–207

```
199 Если (ScaleFactor != 0.f && ScaleFactor != 1.f)
201   Объявляет — TSharedPtr<FSequencer> Sequencer = SequencerPtr.Pin();
203   Вызывает Sequencer->TransformSelection(0, ScaleFactor)
206 Возвращает FReply::Handled()
```

<a id="sym-1091382"></a>

## SSequencerTransformBox::OnDivideButtonClicked

Source/Editor/Sequencer/Private/SSequencerTransformBox.cpp, строка 209 · function

```
FReply SSequencerTransformBox::OnDivideButtonClicked()
```

AST · строки 209–218

```
211 Если (ScaleFactor != 0.f && ScaleFactor != 1.f)
213   Объявляет — TSharedPtr<FSequencer> Sequencer = SequencerPtr.Pin();
215   Вызывает Sequencer->TransformSelection(0, 1.f/ScaleFactor)
217 Возвращает FReply::Handled()
```

<a id="sym-1091383"></a>

## SSequencerTransformBox::OnCloseButtonClicked

Source/Editor/Sequencer/Private/SSequencerTransformBox.cpp, строка 220 · function

```
FReply SSequencerTransformBox::OnCloseButtonClicked()
```

AST · строки 220–225

```
222 Вызывает ToggleVisibility()
224 Возвращает FReply::Handled()
```

<a id="sym-1091384"></a>

## SSequencerTransformBox::InitializeDeltaTime

Source/Editor/Sequencer/Private/SSequencerTransformBox.cpp, строка 227 · function

```
void SSequencerTransformBox::InitializeDeltaTime()
```

AST · строки 227–235

```
229 Объявляет — TSharedPtr<FSequencer> Sequencer = SequencerPtr.Pin();
232 Объявляет — const FFrameRate DisplayRate = Sequencer->GetFocusedDisplayRate();
233 Объявляет — const FFrameRate TickResolution = Sequencer->GetFocusedTickResolution();
234 Записывает в DeltaTime значение FFrameRate::TransformTime(FFrameTime(1), DisplayRate, TickResolution).FrameNumber
```

<a id="sym-1091385"></a>

## SSequencerTransformBox::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/SSequencerTransformBox.h, строка 21 · function

```
SSequencerTransformBox::SLATE_BEGIN_ARGS(SSequencerTransformBox)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1091386"></a>

## SSequencerTransformBox::SLATE_END_ARGS

Source/Editor/Sequencer/Private/SSequencerTransformBox.h, строка 22 · prototype

```
SSequencerTransformBox::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1091387"></a>

## SSequencerTransformBox::ToggleVisibility

Source/Editor/Sequencer/Private/SSequencerTransformBox.h, строка 28 · prototype

```
void SSequencerTransformBox::ToggleVisibility()
```

[Разбор связанной реализации](symbols-1092.md#sym-1091374)

Комментарий исходника

```
Toggle the widget's visibility.
```

<a id="sym-1091388"></a>

## SSequencerTransformBox::OnPlusButtonClicked

Source/Editor/Sequencer/Private/SSequencerTransformBox.h, строка 33 · prototype

```
FReply SSequencerTransformBox::OnPlusButtonClicked()
```

[Разбор связанной реализации](symbols-1092.md#sym-1091379)

Комментарий исходника

```
Callback for transform operations.
```

<a id="sym-1091389"></a>

## SSequencerTransformBox::OnMinusButtonClicked

Source/Editor/Sequencer/Private/SSequencerTransformBox.h, строка 34 · prototype

```
FReply SSequencerTransformBox::OnMinusButtonClicked()
```

[Разбор связанной реализации](symbols-1092.md#sym-1091380)

<a id="sym-1091390"></a>

## SSequencerTransformBox::OnMultiplyButtonClicked

Source/Editor/Sequencer/Private/SSequencerTransformBox.h, строка 35 · prototype

```
FReply SSequencerTransformBox::OnMultiplyButtonClicked()
```

[Разбор связанной реализации](symbols-1092.md#sym-1091381)

<a id="sym-1091391"></a>

## SSequencerTransformBox::OnDivideButtonClicked

Source/Editor/Sequencer/Private/SSequencerTransformBox.h, строка 36 · prototype

```
FReply SSequencerTransformBox::OnDivideButtonClicked()
```

[Разбор связанной реализации](symbols-1092.md#sym-1091382)

<a id="sym-1091392"></a>

## SSequencerTransformBox::OnDeltaCommitted

Source/Editor/Sequencer/Private/SSequencerTransformBox.h, строка 37 · prototype

```
void SSequencerTransformBox::OnDeltaCommitted(double Value,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091375)

<a id="sym-1091393"></a>

## SSequencerTransformBox::OnDeltaChanged

Source/Editor/Sequencer/Private/SSequencerTransformBox.h, строка 38 · prototype

```
void SSequencerTransformBox::OnDeltaChanged(double Value)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091376)

<a id="sym-1091394"></a>

## SSequencerTransformBox::OnScaleCommitted

Source/Editor/Sequencer/Private/SSequencerTransformBox.h, строка 39 · prototype

```
void SSequencerTransformBox::OnScaleCommitted(float Value,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091377)

<a id="sym-1091395"></a>

## SSequencerTransformBox::OnScaleChanged

Source/Editor/Sequencer/Private/SSequencerTransformBox.h, строка 40 · prototype

```
void SSequencerTransformBox::OnScaleChanged(float Value)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091378)

<a id="sym-1091396"></a>

## SSequencerTransformBox::OnCloseButtonClicked

Source/Editor/Sequencer/Private/SSequencerTransformBox.h, строка 43 · prototype

```
FReply SSequencerTransformBox::OnCloseButtonClicked()
```

[Разбор связанной реализации](symbols-1092.md#sym-1091383)

Комментарий исходника

```
Callback for when the close button is clicked.
```

<a id="sym-1091397"></a>

## SSequencerTransformBox::InitializeDeltaTime

Source/Editor/Sequencer/Private/SSequencerTransformBox.h, строка 45 · prototype

```
void SSequencerTransformBox::InitializeDeltaTime()
```

[Разбор связанной реализации](symbols-1092.md#sym-1091384)

<a id="sym-1091398"></a>

## SSequencerTreeFilterStatusBar::Construct

Source/Editor/Sequencer/Private/SSequencerTreeFilterStatusBar.cpp, строка 20 · function

```
void SSequencerTreeFilterStatusBar::Construct(const FArguments & InArgs,TSharedPtr<FSequencer> InSequencer)
```

AST · строки 20–56

```
22 Записывает в WeakSequencer значение InSequencer
24 Операция — ChildSlot .Padding(FMargin(5.f, 0.f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(3.f, 0.f, 0.f, 0.f)) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(FMargin(3.0f, 3.0f)) [ SNew(SHyperlink) .Visibility(this, &SSequencerTreeFilterStatusBar::GetVisibilityFromFilter) .Text(LOCTEXT("ClearFilters", "clear")) .OnNavigate(this, &SSequencerTreeFilterStatusBar::ClearFilters) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(FMargin(3.0f, 3.0f)) .Visibility(EVisibility::HitTestInvisible) [ SAssignNew(TextBlock, STextBlock) ] ] ]
```

<a id="sym-1091399"></a>

## SSequencerTreeFilterStatusBar::ClearFilters

Source/Editor/Sequencer/Private/SSequencerTreeFilterStatusBar.cpp, строка 58 · function

```
void SSequencerTreeFilterStatusBar::ClearFilters()
```

AST · строки 58–64

```
60 Если (const TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin())
62   Вызывает Sequencer->ClearFilters()
```

<a id="sym-1091400"></a>

## SSequencerTreeFilterStatusBar::GetVisibilityFromFilter

Source/Editor/Sequencer/Private/SSequencerTreeFilterStatusBar.cpp, строка 66 · function

```
EVisibility SSequencerTreeFilterStatusBar::GetVisibilityFromFilter() const
```

AST · строки 66–73

```
68 Если (const TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin())
70   Возвращает Sequencer->GetFilterInterface()->HasAnyFilterActive() ? EVisibility::Visible : EVisibility::Collapsed
72 Возвращает EVisibility::Collapsed
```

<a id="sym-1091401"></a>

## SSequencerTreeFilterStatusBar::UpdateText

Source/Editor/Sequencer/Private/SSequencerTreeFilterStatusBar.cpp, строка 75 · function

```
void SSequencerTreeFilterStatusBar::UpdateText()
```

AST · строки 75–141

```
77 Объявляет — using namespace UE::Sequencer;
79 Объявляет — const TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
80 Если (!Sequencer.IsValid())
82   Завершает вызов без значения
85 Объявляет — FText NewText;
86 Объявляет — FLinearColor NewColor = FLinearColor::White;
88 Объявляет — const TSharedRef<FSequencerNodeTree> NodeTree = Sequencer->GetNodeTree();
89 Объявляет — const FOutlinerSelection& SelectedOutlinerItems = Sequencer->GetViewModel()->GetSelection()->Outliner;
91 Объявляет — FFormatNamedArguments NamedArgs;
92 Вызывает NamedArgs.Add("Total", NodeTree->GetTotalDisplayNodeCount())
94 Объявляет — const bool bHasSelection = SelectedOutlinerItems.Num() != 0;
95 Объявляет — const bool bHasFilter = Sequencer->GetFilterInterface()->HasAnyFilterActive();
96 Объявляет — const int32 NumFiltered = NodeTree->GetFilteredDisplayNodeCount();
98 Если (bHasSelection)
100   Вызывает NamedArgs.Add("NumSelected", SelectedOutlinerItems.Num())
103 Если (bHasFilter)
105   Вызывает NamedArgs.Add("NumMatched", NumFiltered)
108 Если (bHasFilter)
110   Если (NumFiltered == 0)
113     Записывает в NewColor значение FLinearColor( 1.0f, 0.4f, 0.4f )
115   Иначе
118     Записывает в NewColor значение FLinearColor( 0.4f, 1.0f, 0.4f )
121   Если (bHasSelection)
123     Записывает в NewText значение FText::Format(LOCTEXT("FilteredStatus_WithSelection", "Showing {NumMatched} of {Total} items ({NumSelected} selected)"), NamedArgs)
125   Иначе
127     Записывает в NewText значение FText::Format(LOCTEXT("FilteredStatus_NoSelection", "Showing {NumMatched} of {Total} items"), NamedArgs)
130 Иначе
130   Если (bHasSelection)
132     Записывает в NewText значение FText::Format(LOCTEXT("UnfilteredStatus_WithSelection", "{Total} items ({NumSelected} selected)"), NamedArgs)
134   Иначе
136     Записывает в NewText значение FText::Format(LOCTEXT("UnfilteredStatus_NoSelection", "{Total} items"), NamedArgs)
139 Вызывает TextBlock->SetColorAndOpacity(NewColor)
140 Вызывает TextBlock->SetText(NewText)
```

<a id="sym-1091402"></a>

## SSequencerTreeFilterStatusBar::Tick

Source/Editor/Sequencer/Private/SSequencerTreeFilterStatusBar.cpp, строка 145 · function

```
void SSequencerTreeFilterStatusBar::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 145–180

```
147 Если (GetVisibility() == EVisibility::Visible && OpacityThrobEndTime != FLT_MAX)
149   Если (IsHovered())
152     Вызывает ShowStatusBar()
153     Вызывает FadeOutStatusBar()
155   Иначе
157     Объявляет — double CurrentTime = FPlatformTime::Seconds();
159     Объявляет — float Opacity = 0.f;
160     Если (OpacityThrobEndTime > CurrentTime)
162       Объявляет — double Difference = OpacityThrobEndTime - CurrentTime;
163       Записывает в Opacity значение Difference / SequencerOpacityDurationSeconds
166     Если (Opacity > 0.f)
168       Объявляет — FLinearColor BorderColor = GetColorAndOpacity();
169       Записывает в BorderColor.A значение Opacity
170       Вызывает SetColorAndOpacity(BorderColor)
172     Иначе
174       Вызывает SetVisibility(EVisibility::Hidden)
179 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-1091403"></a>

## SSequencerTreeFilterStatusBar::ShowStatusBar

Source/Editor/Sequencer/Private/SSequencerTreeFilterStatusBar.cpp, строка 182 · function

```
void SSequencerTreeFilterStatusBar::ShowStatusBar()
```

AST · строки 182–189

```
184 Записывает в OpacityThrobEndTime значение FLT_MAX
185 Объявляет — FLinearColor BorderColor = GetColorAndOpacity();
186 Записывает в BorderColor.A значение 1.f
187 Вызывает SetColorAndOpacity(BorderColor)
188 Вызывает SetVisibility(EVisibility::Visible)
```

<a id="sym-1091404"></a>

## SSequencerTreeFilterStatusBar::HideStatusBar

Source/Editor/Sequencer/Private/SSequencerTreeFilterStatusBar.cpp, строка 191 · function

```
void SSequencerTreeFilterStatusBar::HideStatusBar()
```

Передаёт управление SetVisibility с аргументами EVisibility::Hidden. Сам вызов записан как отдельная инструкция.

AST · строки 191–194

```
193 Вызывает SetVisibility(EVisibility::Hidden)
```

<a id="sym-1091405"></a>

## SSequencerTreeFilterStatusBar::FadeOutStatusBar

Source/Editor/Sequencer/Private/SSequencerTreeFilterStatusBar.cpp, строка 196 · function

```
void SSequencerTreeFilterStatusBar::FadeOutStatusBar()
```

AST · строки 196–200

```
199 Записывает в OpacityThrobEndTime значение FPlatformTime::Seconds() + SequencerOpacityDurationSeconds
```

<a id="sym-1091406"></a>

## SSequencerTreeFilterStatusBar::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/SSequencerTreeFilterStatusBar.h, строка 15 · function

```
SSequencerTreeFilterStatusBar::SLATE_BEGIN_ARGS(SSequencerTreeFilterStatusBar)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-1091407"></a>

## SSequencerTreeFilterStatusBar::SLATE_END_ARGS

Source/Editor/Sequencer/Private/SSequencerTreeFilterStatusBar.h, строка 16 · prototype

```
SSequencerTreeFilterStatusBar::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1091408"></a>

## SSequencerTreeFilterStatusBar::UpdateText

Source/Editor/Sequencer/Private/SSequencerTreeFilterStatusBar.h, строка 22 · prototype

```
void SSequencerTreeFilterStatusBar::UpdateText()
```

[Разбор связанной реализации](symbols-1092.md#sym-1091401)

Комментарий исходника

```
Update the filter text to represent the current filter states in the tree
```

<a id="sym-1091409"></a>

## SSequencerTreeFilterStatusBar::Tick

Source/Editor/Sequencer/Private/SSequencerTreeFilterStatusBar.h, строка 24 · prototype

```
void SSequencerTreeFilterStatusBar::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091402)

<a id="sym-1091410"></a>

## SSequencerTreeFilterStatusBar::ShowStatusBar

Source/Editor/Sequencer/Private/SSequencerTreeFilterStatusBar.h, строка 26 · prototype

```
void SSequencerTreeFilterStatusBar::ShowStatusBar()
```

[Разбор связанной реализации](symbols-1092.md#sym-1091403)

<a id="sym-1091411"></a>

## SSequencerTreeFilterStatusBar::HideStatusBar

Source/Editor/Sequencer/Private/SSequencerTreeFilterStatusBar.h, строка 27 · prototype

```
void SSequencerTreeFilterStatusBar::HideStatusBar()
```

[Разбор связанной реализации](symbols-1092.md#sym-1091404)

<a id="sym-1091412"></a>

## SSequencerTreeFilterStatusBar::FadeOutStatusBar

Source/Editor/Sequencer/Private/SSequencerTreeFilterStatusBar.h, строка 28 · prototype

```
void SSequencerTreeFilterStatusBar::FadeOutStatusBar()
```

[Разбор связанной реализации](symbols-1092.md#sym-1091405)

<a id="sym-1091413"></a>

## SSequencerTreeFilterStatusBar::GetVisibilityFromFilter

Source/Editor/Sequencer/Private/SSequencerTreeFilterStatusBar.h, строка 33 · prototype

```
EVisibility SSequencerTreeFilterStatusBar::GetVisibilityFromFilter() const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091400)

Комментарий исходника

```
Request the visibility of the clear hyperlink widget based on whether there's a filter active or not
```

<a id="sym-1091414"></a>

## SSequencerTreeFilterStatusBar::ClearFilters

Source/Editor/Sequencer/Private/SSequencerTreeFilterStatusBar.h, строка 36 · prototype

```
void SSequencerTreeFilterStatusBar::ClearFilters()
```

[Разбор связанной реализации](symbols-1092.md#sym-1091399)

Комментарий исходника

```
Clear all the filters in the tree - called as a result of the user clicking on the 'clear' hyperlink
```

<a id="sym-1091415"></a>

## USequencerModuleOutlinerScriptingObject::GetSections

Source/Editor/Sequencer/Private/Scripting/SequencerModuleOutlinerScriptingObject.cpp, строка 27 · function

```
TArray<UMovieSceneSection * > USequencerModuleOutlinerScriptingObject::GetSections(const TArray<FSequencerViewModelScriptingStruct> & InNodes) const
```

AST · строки 27–58

```
29 Объявляет — using namespace UE::Sequencer;
31 Объявляет — TViewModelPtr<FSequencerOutlinerViewModel> Outliner = CastViewModel<FSequencerOutlinerViewModel>(WeakOutliner.Pin());
32 Если (!Outliner)
34   Вызывает FFrame::KismetExecutionMessage(*LOCTEXT("OutlinerInvalid", "Outliner is no longer valid.").ToString(), ELogVerbosity::Error)
35   Возвращает TArray<UMovieSceneSection*>()
38 Объявляет — TSet<TWeakObjectPtr<UMovieSceneSection> > AllSections;
39 Объявляет — TArray<TSharedRef<FViewModel>> Nodes;
40 Перебор — for (const FSequencerViewModelScriptingStruct& InNode : InNodes)
42   Объявляет — FViewModelPtr Item = InNode.WeakViewModel.ImplicitPin();
43   Если (Item)
45     Вызывает SequencerHelpers::GetAllSections(Item, AllSections)
49 Объявляет — TArray<UMovieSceneSection*> Sections;
50 Перебор — for (TWeakObjectPtr<UMovieSceneSection> WeakSection : AllSections)
52   Если (WeakSection.IsValid())
54     Вызывает Sections.Add(WeakSection.Get())
57 Возвращает Sections
```

<a id="sym-1091416"></a>

## USequencerModuleOutlinerScriptingObject::GetNextKey

Source/Editor/Sequencer/Private/Scripting/SequencerModuleOutlinerScriptingObject.cpp, строка 60 · function

```
FFrameNumber USequencerModuleOutlinerScriptingObject::GetNextKey(const TArray<FSequencerViewModelScriptingStruct> & InNodes,FFrameNumber FrameNumber,EMovieSceneTimeUnit TimeUnit,const bool bAllowLoop) const
```

AST · строки 60–84

```
62 Объявляет — using namespace UE::Sequencer;
64 Объявляет — TViewModelPtr<FSequencerOutlinerViewModel> Outliner = CastViewModel<FSequencerOutlinerViewModel>(WeakOutliner.Pin());
65 Если (!Outliner)
67   Вызывает FFrame::KismetExecutionMessage(*LOCTEXT("OutlinerInvalid", "Outliner is no longer valid.").ToString(), ELogVerbosity::Error)
68   Возвращает FFrameNumber()
71 Объявляет — TRange<FFrameNumber> Range = TRange<FFrameNumber>::All();
73 Объявляет — TArray<TSharedRef<FViewModel>> Nodes;
74 Перебор — for (const FSequencerViewModelScriptingStruct& InNode : InNodes)
76   Объявляет — FViewModelPtr Item = InNode.WeakViewModel.ImplicitPin();
77   Если (Item)
79     Вызывает Nodes.Add(Item.ToSharedRef())
83 Возвращает Outliner->GetNextKey(Nodes, FrameNumber, TimeUnit, Range, bAllowLoop)
```

<a id="sym-1091417"></a>

## USequencerModuleOutlinerScriptingObject::GetPreviousKey

Source/Editor/Sequencer/Private/Scripting/SequencerModuleOutlinerScriptingObject.cpp, строка 86 · function

```
FFrameNumber USequencerModuleOutlinerScriptingObject::GetPreviousKey(const TArray<FSequencerViewModelScriptingStruct> & InNodes,FFrameNumber FrameNumber,EMovieSceneTimeUnit TimeUnit,const bool bAllowLoop) const
```

AST · строки 86–110

```
88 Объявляет — using namespace UE::Sequencer;
90 Объявляет — TViewModelPtr<FSequencerOutlinerViewModel> Outliner = CastViewModel<FSequencerOutlinerViewModel>(WeakOutliner.Pin());
91 Если (!Outliner)
93   Вызывает FFrame::KismetExecutionMessage(*LOCTEXT("OutlinerInvalid", "Outliner is no longer valid.").ToString(), ELogVerbosity::Error)
94   Возвращает FFrameNumber()
97 Объявляет — TRange<FFrameNumber> Range = TRange<FFrameNumber>::All();
99 Объявляет — TArray<TSharedRef<FViewModel>> Nodes;
100 Перебор — for (const FSequencerViewModelScriptingStruct& InNode : InNodes)
102   Объявляет — TViewModelPtr<FViewModel> Item = InNode.WeakViewModel.ImplicitPin();
103   Если (Item)
105     Вызывает Nodes.Add(Item.ToSharedRef())
109 Возвращает Outliner->GetPreviousKey(Nodes, FrameNumber, TimeUnit, Range, bAllowLoop)
```

<a id="sym-1091418"></a>

## USequencerModuleOutlinerScriptingObject::AddBindingTags

Source/Editor/Sequencer/Private/Scripting/SequencerModuleOutlinerScriptingObject.cpp, строка 112 · function

```
void USequencerModuleOutlinerScriptingObject::AddBindingTags(const TArray<FSequencerViewModelScriptingStruct> & InNodes,const TArray<FName> & TagNames)
```

AST · строки 112–150

```
114 Объявляет — using namespace UE::Sequencer;
116 Объявляет — TSharedPtr<FSequencer> Sequencer = GetSequencer();
117 Если (!Sequencer)
119   Вызывает FFrame::KismetExecutionMessage(*LOCTEXT("SequencerInvalid", "Sequencer is no longer valid.").ToString(), ELogVerbosity::Error)
120   Завершает вызов без значения
123 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
124 Объявляет — UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
126 Если (!MovieScene)
128   Вызывает FFrame::KismetExecutionMessage(*LOCTEXT("MovieSceneInvalid", "Movie Scene is not an object binding.").ToString(), ELogVerbosity::Error)
129   Завершает вызов без значения
132 Перебор — for (const FSequencerViewModelScriptingStruct& InNode : InNodes)
134   Объявляет — TViewModelPtr<FObjectBindingModel> ObjectBindingModel = CastViewModel<FObjectBindingModel>(InNode.WeakViewModel.Pin());
135   Если (!ObjectBindingModel)
137     Вызывает FFrame::KismetExecutionMessage(*LOCTEXT("NodeInvalid", "Node is not an object binding.").ToString(), ELogVerbosity::Error)
138     Завершает вызов без значения
141   Объявляет — const FGuid& ObjectID = ObjectBindingModel->GetObjectGuid();
142   Объявляет — FMovieSceneSequenceIDRef SequenceID = Sequencer->GetFocusedTemplateID();
144   Перебор — for (const FName& TagName : TagNames)
146     Объявляет — UE::MovieScene::FFixedObjectBindingID BindingID(ObjectID, SequenceID);
147     Вызывает MovieScene->TagBinding(TagName, BindingID)
```

<a id="sym-1091419"></a>

## USequencerModuleOutlinerScriptingObject::RemoveBindingTags

Source/Editor/Sequencer/Private/Scripting/SequencerModuleOutlinerScriptingObject.cpp, строка 152 · function

```
void USequencerModuleOutlinerScriptingObject::RemoveBindingTags(const TArray<FSequencerViewModelScriptingStruct> & InNodes,const TArray<FName> & TagNames)
```

AST · строки 152–190

```
154 Объявляет — using namespace UE::Sequencer;
156 Объявляет — TSharedPtr<FSequencer> Sequencer = GetSequencer();
157 Если (!Sequencer)
159   Вызывает FFrame::KismetExecutionMessage(*LOCTEXT("SequencerInvalid", "Sequencer is no longer valid.").ToString(), ELogVerbosity::Error)
160   Завершает вызов без значения
163 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
164 Объявляет — UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
166 Если (!MovieScene)
168   Вызывает FFrame::KismetExecutionMessage(*LOCTEXT("MovieSceneInvalid", "Movie Scene is not an object binding.").ToString(), ELogVerbosity::Error)
169   Завершает вызов без значения
172 Перебор — for (const FSequencerViewModelScriptingStruct& InNode : InNodes)
174   Объявляет — TViewModelPtr<FObjectBindingModel> ObjectBindingModel = CastViewModel<FObjectBindingModel>(InNode.WeakViewModel.Pin());
175   Если (!ObjectBindingModel)
177     Вызывает FFrame::KismetExecutionMessage(*LOCTEXT("NodeInvalid", "Node is not an object binding.").ToString(), ELogVerbosity::Error)
178     Завершает вызов без значения
181   Объявляет — const FGuid& ObjectID = ObjectBindingModel->GetObjectGuid();
182   Объявляет — FMovieSceneSequenceIDRef SequenceID = Sequencer->GetFocusedTemplateID();
184   Перебор — for (const FName& TagName : TagNames)
186     Объявляет — UE::MovieScene::FFixedObjectBindingID BindingID(ObjectID, SequenceID);
187     Вызывает MovieScene->UntagBinding(TagName, BindingID)
```

<a id="sym-1091420"></a>

## USequencerModuleOutlinerScriptingObject::GetBindingTags

Source/Editor/Sequencer/Private/Scripting/SequencerModuleOutlinerScriptingObject.cpp, строка 192 · function

```
TArray<FName> USequencerModuleOutlinerScriptingObject::GetBindingTags(FSequencerViewModelScriptingStruct InNode)
```

AST · строки 192–231

```
194 Объявляет — using namespace UE::Sequencer;
196 Объявляет — TArray<FName> Tags;
198 Объявляет — TSharedPtr<FSequencer> Sequencer = GetSequencer();
199 Если (!Sequencer)
201   Вызывает FFrame::KismetExecutionMessage(*LOCTEXT("SequencerInvalid", "Sequencer is no longer valid.").ToString(), ELogVerbosity::Error)
202   Возвращает Tags
205 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
206 Объявляет — UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
208 Если (!MovieScene)
210   Вызывает FFrame::KismetExecutionMessage(*LOCTEXT("MovieSceneInvalid", "Movie Scene is not an object binding.").ToString(), ELogVerbosity::Error)
211   Возвращает Tags
214 Объявляет — TViewModelPtr<FObjectBindingModel> ObjectBindingModel = CastViewModel<FObjectBindingModel>(InNode.WeakViewModel.Pin());
215 Если (!ObjectBindingModel)
217   Вызывает FFrame::KismetExecutionMessage(*LOCTEXT("NodeInvalid", "Node is not an object binding.").ToString(), ELogVerbosity::Error)
218   Возвращает Tags
221 Объявляет — const FGuid& ObjectID = ObjectBindingModel->GetObjectGuid();
222 Объявляет — FMovieSceneSequenceIDRef SequenceID = Sequencer->GetFocusedTemplateID();
224 Объявляет — UE::MovieScene::FFixedObjectBindingID BindingID(ObjectID, SequenceID);
225 Цикл — for (auto It = Sequencer->GetObjectBindingTagCache()->IterateTags(BindingID); It; ++It)
227   Вызывает Tags.Add(It.Value())
230 Возвращает Tags
```

<a id="sym-1091421"></a>

## USequencerModuleOutlinerScriptingObject::GetSequencer

Source/Editor/Sequencer/Private/Scripting/SequencerModuleOutlinerScriptingObject.cpp, строка 233 · function

```
TSharedPtr<FSequencer> USequencerModuleOutlinerScriptingObject::GetSequencer()
```

AST · строки 233–253

```
235 Объявляет — using namespace UE::Sequencer;
237 Объявляет — TViewModelPtr<FSequencerOutlinerViewModel> Outliner = CastViewModel<FSequencerOutlinerViewModel>(WeakOutliner.Pin());
238 Если (!Outliner)
240   Вызывает FFrame::KismetExecutionMessage(*LOCTEXT("SequencerOutlinerInvalid", "Sequencer Outliner is no longer valid.").ToString(), ELogVerbosity::Error)
241   Возвращает nullptr
244 Объявляет — TViewModelPtr<FSequencerEditorViewModel> Editor = CastViewModel<FSequencerEditorViewModel>(Outliner->GetEditor());
245 Если (!Editor)
247   Вызывает FFrame::KismetExecutionMessage(*LOCTEXT("SequencerEditorInvalid", "Sequencer Editor is no longer valid.").ToString(), ELogVerbosity::Error)
248   Возвращает nullptr
251 Объявляет — TSharedPtr<FSequencer> Sequencer = Editor->GetSequencerImpl();
252 Возвращает Sequencer
```

<a id="sym-1091422"></a>

## USequencerModuleOutlinerScriptingObject::GetSections

Source/Editor/Sequencer/Private/Scripting/SequencerModuleOutlinerScriptingObject.h, строка 26 · prototype

```
TArray<UMovieSceneSection * > USequencerModuleOutlinerScriptingObject::GetSections(const TArray<FSequencerViewModelScriptingStruct> & InNodes) const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091415)

<a id="sym-1091423"></a>

## USequencerModuleOutlinerScriptingObject::GetNextKey

Source/Editor/Sequencer/Private/Scripting/SequencerModuleOutlinerScriptingObject.h, строка 29 · prototype

```
FFrameNumber USequencerModuleOutlinerScriptingObject::GetNextKey(const TArray<FSequencerViewModelScriptingStruct> & InNodes,FFrameNumber FrameNumber,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate,bool bAllowLoop=true) const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091416)

<a id="sym-1091424"></a>

## USequencerModuleOutlinerScriptingObject::GetPreviousKey

Source/Editor/Sequencer/Private/Scripting/SequencerModuleOutlinerScriptingObject.h, строка 32 · prototype

```
FFrameNumber USequencerModuleOutlinerScriptingObject::GetPreviousKey(const TArray<FSequencerViewModelScriptingStruct> & InNodes,FFrameNumber FrameNumber,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate,bool bAllowLoop=true) const
```

[Разбор связанной реализации](symbols-1092.md#sym-1091417)

<a id="sym-1091425"></a>

## USequencerModuleOutlinerScriptingObject::AddBindingTags

Source/Editor/Sequencer/Private/Scripting/SequencerModuleOutlinerScriptingObject.h, строка 36 · prototype

```
void USequencerModuleOutlinerScriptingObject::AddBindingTags(const TArray<FSequencerViewModelScriptingStruct> & InNodes,const TArray<FName> & TagNames)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091418)

Комментарий исходника

```
Tags
```

<a id="sym-1091426"></a>

## USequencerModuleOutlinerScriptingObject::RemoveBindingTags

Source/Editor/Sequencer/Private/Scripting/SequencerModuleOutlinerScriptingObject.h, строка 39 · prototype

```
void USequencerModuleOutlinerScriptingObject::RemoveBindingTags(const TArray<FSequencerViewModelScriptingStruct> & InNodes,const TArray<FName> & TagNames)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091419)

<a id="sym-1091427"></a>

## USequencerModuleOutlinerScriptingObject::GetBindingTags

Source/Editor/Sequencer/Private/Scripting/SequencerModuleOutlinerScriptingObject.h, строка 42 · prototype

```
TArray<FName> USequencerModuleOutlinerScriptingObject::GetBindingTags(FSequencerViewModelScriptingStruct InNode)
```

[Разбор связанной реализации](symbols-1092.md#sym-1091420)

<a id="sym-1091428"></a>

## USequencerModuleOutlinerScriptingObject::GetSequencer

Source/Editor/Sequencer/Private/Scripting/SequencerModuleOutlinerScriptingObject.h, строка 46 · prototype

```
TSharedPtr<FSequencer> USequencerModuleOutlinerScriptingObject::GetSequencer()
```

[Разбор связанной реализации](symbols-1092.md#sym-1091421)

<a id="sym-1091429"></a>

## USequencerModuleScriptingLayer::Initialize

Source/Editor/Sequencer/Private/Scripting/SequencerModuleScriptingLayer.cpp, строка 11 · function

```
void USequencerModuleScriptingLayer::Initialize(TSharedPtr<UE::Sequencer::FEditorViewModel> InViewModel)
```

AST · строки 11–15

```
13 Записывает в Outliner значение NewObject<USequencerModuleOutlinerScriptingObject>(this, "Outliner")
14 Вызывает Outliner->Initialize(InViewModel->GetOutliner())
```

<a id="sym-1091430"></a>

## USequencerModuleScriptingLayer::GetOutliner

Source/Editor/Sequencer/Private/Scripting/SequencerModuleScriptingLayer.cpp, строка 17 · function

```
USequencerModuleOutlinerScriptingObject * USequencerModuleScriptingLayer::GetOutliner()
```

AST · строки 17–20

```
19 Возвращает Cast<USequencerModuleOutlinerScriptingObject>(Outliner)
```

<a id="sym-1091431"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 211 · prototype

```
DEFINE_LOG_CATEGORY(LogSequencer)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1091432"></a>

## UE::Sequencer::FDeferredSignedObjectChangeHandler::FDeferredSignedObjectChangeHandler

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 251 · function

```
UE::Sequencer::FDeferredSignedObjectChangeHandler::FDeferredSignedObjectChangeHandler()
```

Передаёт управление Init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 251–254

```
253 Вызывает Init()
```

<a id="sym-1091433"></a>

## UE::Sequencer::FDeferredSignedObjectChangeHandler::~FDeferredSignedObjectChangeHandler

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 256 · function

```
UE::Sequencer::FDeferredSignedObjectChangeHandler::~FDeferredSignedObjectChangeHandler()
```

AST · строки 256–262

```
258 Если (UTransBuffer* TransBuffer = WeakBuffer.Get())
260   Вызывает TransBuffer->OnTransactionStateChanged().RemoveAll(this)
```

<a id="sym-1091434"></a>

## UE::Sequencer::FDeferredSignedObjectChangeHandler::Init

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 264 · function

```
void UE::Sequencer::FDeferredSignedObjectChangeHandler::Init()
```

AST · строки 264–280

```
266 Объявляет — UTransBuffer* TransBuffer = GUnrealEd ? Cast<UTransBuffer>(GUnrealEd->Trans) : nullptr;
267 Если (TransBuffer)
269   Записывает в WeakBuffer значение TransBuffer
270   Вызывает TransBuffer->OnTransactionStateChanged().AddRaw(this, &FDeferredSignedObjectChangeHandler::OnTransactionStateChanged)
271   Если (TransBuffer->IsActive())
273     Вызывает DeferTransactionChanges.Emplace()
276 Иначе
278   Вызывает FCoreDelegates::GetOnPostEngineInit().AddLambda([this] { this->Init(); })
```

<a id="sym-1091435"></a>

## UE::Sequencer::FDeferredSignedObjectChangeHandler::Init::__anon4dfadc5b0102

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 278 · function

```
UE::Sequencer::FDeferredSignedObjectChangeHandler::Init::__anon4dfadc5b0102
```

Лямбда AST · строки 278–278

```
278 Захват лямбды — [this]
278 Вызывает this->Init()
```

<a id="sym-1091436"></a>

## UE::Sequencer::FDeferredSignedObjectChangeHandler::OnTransactionStateChanged

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 282 · function

```
void UE::Sequencer::FDeferredSignedObjectChangeHandler::OnTransactionStateChanged(const FTransactionContext & TransactionContext,ETransactionStateEventType TransactionState)
```

AST · строки 282–298

```
285 Выбор ветви — switch (TransactionState)
287   Ветка ETransactionStateEventType::TransactionStarted
288   Ветка ETransactionStateEventType::UndoRedoStarted
289     Вызывает DeferTransactionChanges.Emplace()
290     Выходит из ближайшего цикла или switch — break;
292   Ветка ETransactionStateEventType::TransactionCanceled
293   Ветка ETransactionStateEventType::PreTransactionFinalized
294   Ветка ETransactionStateEventType::UndoRedoFinalized
295     Вызывает DeferTransactionChanges.Reset()
296     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1091437"></a>

## UE::Sequencer::FDeferredSignedObjectChangeHandler::Flush

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 300 · function

```
void UE::Sequencer::FDeferredSignedObjectChangeHandler::Flush()
```

AST · строки 300–312

```
302 Объявляет — TSet<TWeakObjectPtr<UMovieSceneSignedObject>> SignedObjectsTmp = SignedObjects;
303 Вызывает SignedObjects.Empty()
305 Перебор — for (TWeakObjectPtr<UMovieSceneSignedObject> WeakObject : SignedObjectsTmp)
307   Если (UMovieSceneSignedObject* Object = WeakObject.Get())
309     Вызывает Object->BroadcastChanged()
```

<a id="sym-1091438"></a>

## UE::Sequencer::FDeferredSignedObjectChangeHandler::DeferMarkAsChanged

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 314 · function

```
void UE::Sequencer::FDeferredSignedObjectChangeHandler::DeferMarkAsChanged(UMovieSceneSignedObject * SignedObject)
```

Передаёт управление SignedObjects.Add с аргументами SignedObject. Сам вызов записан как отдельная инструкция.

AST · строки 314–317

```
316 Вызывает SignedObjects.Add(SignedObject)
```

<a id="sym-1091439"></a>

## UE::Sequencer::FDeferredSignedObjectChangeHandler::CreateImplicitScopedModifyDefer

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 319 · function

```
bool UE::Sequencer::FDeferredSignedObjectChangeHandler::CreateImplicitScopedModifyDefer()
```

AST · строки 319–324

```
321 Вызывает ensure(!DeferImplicitChanges.IsSet())
322 Вызывает DeferImplicitChanges.Emplace()
323 Возвращает true
```

<a id="sym-1091440"></a>

## UE::Sequencer::FDeferredSignedObjectChangeHandler::ResetImplicitScopedModifyDefer

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 326 · function

```
void UE::Sequencer::FDeferredSignedObjectChangeHandler::ResetImplicitScopedModifyDefer()
```

Передаёт управление DeferImplicitChanges.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 326–329

```
328 Вызывает DeferImplicitChanges.Reset()
```

<a id="sym-1091441"></a>

## UE::Sequencer::FPositionNumericTypeInterface::FPositionNumericTypeInterface

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 341 · function

```
UE::Sequencer::FPositionNumericTypeInterface::FPositionNumericTypeInterface(TSharedRef<FFrameNumberInterface> InInterface)
```

AST · строки 341–343

```
342 Инициализирует — : FSequencerNumericTypeInterface(InInterface, ENumericIntent::Position)
343 Пустое тело функции.
```

<a id="sym-1091442"></a>

## UE::Sequencer::FDurationNumericTypeInterface::FDurationNumericTypeInterface

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 348 · function

```
UE::Sequencer::FDurationNumericTypeInterface::FDurationNumericTypeInterface(TSharedRef<FFrameNumberInterface> InInterface)
```

AST · строки 348–350

```
349 Инициализирует — : FSequencerNumericTypeInterface(InInterface, ENumericIntent::Duration)
350 Пустое тело функции.
```

<a id="sym-1091443"></a>

## FSequencer::InitSequencer

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 360 · function

```
void FSequencer::InitSequencer(const FSequencerInitParams & InitParams,const TSharedRef<ISequencerObjectChangeListener> & InObjectChangeListener,const TArray<FOnCreateTrackEditor> & TrackEditorDelegates,const TArray<FOnCreateDecorationEditor> & DecorationEditorDelegates,const TArray<FOnCreateEditorObjectBinding> & EditorObjectBindingDelegates,const TArray<FOnCreateOutlinerColumn> & OutlinerColumnDelegates,const TArray<FOnCreateOutlinerIndicator> & OutlinerIndicatorDelegates)
```

AST с фрагментами · строки 360–834

```
368 Объявляет — using namespace UE::MovieScene;
369 Объявляет — using namespace UE::Sequencer;
371 Объявляет — const TSharedRef<FSequencer> SharedThisRef = SharedThis(this);
373 Записывает в bIsEditingWithinLevelEditor значение InitParams.bEditWithinLevelEditor
374 Записывает в ScrubStyle значение InitParams.ViewParams.ScrubberStyle
375 Записывает в HostCapabilities значение InitParams.HostCapabilities
377 Записывает в CurrentTimeBreadcrumbs значение FMovieSceneTransformBreadcrumbs(EMovieSceneBreadcrumbMode::Dense)
379 Записывает в SilentModeCount значение 0
380 Записывает в bReadOnly значение InitParams.ViewParams.bReadOnly
382 Записывает в GetPlaybackSpeeds значение InitParams.ViewParams.OnGetPlaybackSpeeds
384 Объявляет — const int32 IndexOfOne = GetPlaybackSpeeds.Execute().Find(1.f);
385 Вызывает check(IndexOfOne != INDEX_NONE)
386 Записывает в CurrentSpeedIndex значение IndexOfOne
387 Записывает в SpeedIndexBeforePlay значение CurrentSpeedIndex
389 Если (InitParams.SpawnRegister.IsValid())
391   Записывает в SpawnRegister значение InitParams.SpawnRegister
393 Иначе
396   Записывает в SpawnRegister значение MakeShareable(new FNullMovieSceneSpawnRegister)
399 Записывает в EventContextsAttribute значение InitParams.EventContexts
400 Если (EventContextsAttribute.IsSet())
402   Вызывает CachedEventContexts.Reset()
403   Перебор — for (UObject* Object : EventContextsAttribute.Get())
405     Вызывает CachedEventContexts.Add(Object)
409 Записывает в PlaybackContextAttribute значение InitParams.PlaybackContext
410 Записывает в CachedPlaybackContext значение PlaybackContextAttribute.Get(nullptr)
412 Записывает в PlaybackClientAttribute значение InitParams.PlaybackClient
413 Записывает в CachedPlaybackClient значение TWeakInterfacePtr<IMovieScenePlaybackClient>(PlaybackClientAttribute.Get(nullptr))
415 Записывает в Settings значение USequencerSettingsContainer::GetOrCreate<USequencerSettings>(*InitParams.ViewParams.UniqueName)
417 Вызывает BindToSequencerSettingsDelegates(Settings)
419 Объявляет — const FString TracksSettingsUniqueName = FString::Format(TEXT("{0}.TracksSettings"), { InitParams.ViewParams.UniqueName });
420 Записывает в TracksSettings значение USequencerSettingsContainer::GetOrCreate<UMovieSceneTracksSettings>(*TracksSettingsUniqueName)
425 Объявляет — TAttribute<EFrameNumberDisplayFormats> GetDisplayFormatAttr = MakeAttributeLambda( [this] { return GetSequencerSettings()->GetTimeDisplayFormat(); } );
431 Объявляет — TAttribute<uint8> GetZeroPadFramesAttr = MakeAttributeLambda( [this]()->uint8 { return GetSequencerSettings()->GetZeroPadFrames(); } );
438 Объявляет — TAttribute<FFrameRate> GetTickResolutionAttr = MakeAttributeSP(this, &FSequencer::GetFocusedTickResolution);
439 Объявляет — TAttribute<FFrameRate> GetDisplayRateAttr = MakeAttributeSP(this, &FSequencer::GetFocusedDisplayRate);
441 Вызывает NumericTypeInterfaces.Add(MakeShared<FPositionNumericTypeInterface>( MakeShared<FFrameNumberInterface>(GetDisplayFormatAttr, GetZeroPadFramesAttr, GetTickResolutionAttr, GetDisplayRateAttr) ) )
446 Вызывает NumericTypeInterfaces.Add(MakeShared<FDurationNumericTypeInterface>( MakeShared<FFrameNumberInterface>(GetDisplayFormatAttr, GetZeroPadFramesAttr, GetTickResolutionAttr, GetDisplayRateAttr) ) )
453 Записывает в ObjectBindingTagCache значение MakeUnique<FObjectBindingTagCache>()
456 Объявляет — FDelegateHandle OnBlueprintPreCompileHandle = GEditor->OnBlueprintPreCompile().AddLambda([&](UBlueprint* InBlueprint) { if (CVarRestorePreAnimatedStateOnBlueprintPreCompile->GetBool()) { // Restore pre animate state since objects will be reinstanced and current cached state will no longer be valid. if (InBlueprint && InBlueprint->GeneratedClass.Get()) { PreAnimatedState.RestorePreAnimatedState(InBlueprint->GeneratedClass.Get()); } } });
467 Вызывает AcquiredResources.Add([=] { GEditor->OnBlueprintPreCompile().Remove(OnBlueprintPreCompileHandle); })
469 Объявляет — FDelegateHandle OnBlueprintCompiledHandle = GEditor->OnBlueprintCompiled().AddLambda([&] { PRAGMA_DISABLE_DEPRECATION_WARNINGS State.InvalidateExpiredObjects(); PRAGMA_ENABLE_DEPRECATION_WARNINGS // Force re-evaluation since animated state was restored in PreCompile bNeedsEvaluate = true; });
478 Вызывает AcquiredResources.Add([=] { GEditor->OnBlueprintCompiled().Remove(OnBlueprintCompiledHandle); })
482 Объявляет — FDelegateHandle OnObjectsReplacedHandle = FCoreUObjectDelegates::OnObjectsReplaced.AddLambda([&](const TMap<UObject*, UObject*>& ReplacementMap) { // Close sequencer if any of the objects being replaced is itself TArray<UPackage*> AllSequences; if (UMovieSceneSequence* Sequence = RootSequence.Get()) { if (UPackage* Package = Sequence->GetOutermost()) { AllSequences.AddUnique(Package); } } FMovieSceneCompiledDataID DataID = CompiledDataManager->GetDataID(RootSequence.Get()); if (const FMovieSceneSequenceHierarchy* Hierarchy = CompiledDataManager->FindHierarchy(DataID)) { for (const TTuple<FMovieSceneSequenceID, FMovieSceneSubSequenceData>& Pair : Hierarchy->AllSubSequenceData()) { if (UMovieSceneSequence* Sequence = Pair.Value.GetSequence()) { if (UPackage* Package = Sequence->GetOutermost()) { AllSequences.AddUnique(Package); } } } } for (TPair<UObject*, UObject*> ReplacedObject : ReplacementMap) { if (AllSequences.Contains(ReplacedObject.Value) || AllSequences.Contains(ReplacedObject.Key)) { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->CloseAllEditorsForAsset(GetRootMovieSceneSequence()); return; } } // Update our playback context and client if they were replaced. // This needs to happen before we resting our object bindings (below) because object binding resolution // can sometimes try to access the playback context. if (UObject* OldPlaybackContext = CachedPlaybackContext.Get()) { if (UObject* const* NewPlaybackContext = ReplacementMap.Find(OldPlaybackContext)) { CachedPlaybackContext = *NewPlaybackContext; } } if (UObject* OldPlaybackClient = CachedPlaybackClient.GetObject()) { if (UObject* const* NewPlaybackClient = ReplacementMap.Find(OldPlaybackClient)) { IMovieScenePlaybackClient* ClientInterface = Cast<IMovieScenePlaybackClient>(*NewPlaybackClient); CachedPlaybackClient = TWeakInterfacePtr<IMovieScenePlaybackClient>(ClientInterface); } } if (UObject* PlaybackContext = CachedPlaybackContext.Get()) { if (ReplacementMap.Contains(PlaybackContext->GetClass())) { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->CloseAllEditorsForAsset(GetRootMovieSceneSequence()); return; } } // Reset Bindings for replaced objects. bool bAnythingReplaced = false; for (TPair<UObject*, UObject*> ReplacedObject : ReplacementMap) { FGuid Guid = GetHandleToObject(ReplacedObject.Key, false); if (Guid.IsValid()) { bAnythingReplaced = true; } } if (bAnythingReplaced) { PRAGMA_DISABLE_DEPRECATION_WARNINGS State.InvalidateExpiredObjects(); PRAGMA_ENABLE_DEPRECATION_WARNINGS } });
564 Вызывает AcquiredResources.Add([=] { FCoreUObjectDelegates::OnObjectsReplaced.Remove(OnObjectsReplacedHandle); })
567 Если (FAssetRegistryModule* AssetRegistryModule = FModuleManager::GetModulePtr<FAssetRegistryModule>(TEXT("AssetRegistry")))
569   Объявляет — FDelegateHandle OnAssetRenamedHandle = AssetRegistryModule->Get().OnAssetRenamed().AddLambda([this](const FAssetData& AssetData, const FString& AssetOldName) { UMovieSceneSequence* MovieScene = GetFocusedMovieSceneSequence(); if (AssetData.GetAsset() == MovieScene) { UMovieSceneSequence* RootSequencePtr = RootSequence.Get(); if (RootSequencePtr) { ResetToNewRootSequence(*RootSequencePtr); } } });
581   Вызывает AcquiredResources.Add([=] { AssetRegistryModule->Get().OnAssetRenamed().Remove(OnAssetRenamedHandle); })
584 Записывает в ToolkitHost значение InitParams.ToolkitHost
586 Записывает в PlaybackSpeed значение 1.f
587 Записывает в PlaybackSpeedBeforePlay значение PlaybackSpeed
588 Записывает в ShuttleMultiplier значение 0
589 Записывает в ObjectChangeListener значение InObjectChangeListener
590 Записывает в PropertyKeyedStatusHandler значение MakeShared<FSequencerPropertyKeyedStatusHandler>(SharedThisRef)
592 Вызывает check( ObjectChangeListener.IsValid() )
594 Записывает в RootSequence значение InitParams.RootSequence
597 Записывает в CompiledDataManager значение FindObject<UMovieSceneCompiledDataManager>(GetTransientPackage(), TEXT("SequencerCompiledDataManager"))
598 Если (!CompiledDataManager)
600   Записывает в CompiledDataManager значение NewObject<UMovieSceneCompiledDataManager>(GetTransientPackage(), "SequencerCompiledDataManager")
604 Вызывает ActiveTemplateIDs.Add(MovieSceneSequenceID::Root)
605 Вызывает ActiveTemplateStates.Add(true)
607 Вызывает RootTemplateInstance.Initialize(*InitParams.RootSequence, *this, CompiledDataManager)
608 Записывает в Runner значение RootTemplateInstance.GetRunner()
610 Вызывает RootTemplateInstance.EnableGlobalPreAnimatedStateCapture()
612 Записывает в InitialValueCache значение UE::MovieScene::FInitialValueCache::GetGlobalInitialValues()
613 Вызывает RootTemplateInstance.GetEntitySystemLinker()->AddExtension(InitialValueCache.Get())
615 Вызывает InitRootSequenceInstance()
618 Цикл — for( int32 DelegateIndex = 0; DelegateIndex < TrackEditorDelegates.Num(); ++DelegateIndex )
620   Вызывает check( TrackEditorDelegates[DelegateIndex].IsBound() )
622   Объявляет — TSharedRef<ISequencerTrackEditor> TrackEditor = TrackEditorDelegates[DelegateIndex].Execute( SharedThis( this ) );
624   Если (TrackEditor->SupportsSequence(InitParams.RootSequence))
626     Вызывает TrackEditors.Add( TrackEditor )
631 Перебор — for (const FOnCreateDecorationEditor& Factory : DecorationEditorDelegates)
633   Вызывает check(Factory.IsBound())
634   Вызывает DecorationEditors.Add(Factory.Execute(SharedThis(this)))
638 Цикл — for (int32 DelegateIndex = 0; DelegateIndex < OutlinerColumnDelegates.Num(); ++DelegateIndex)
640   Вызывает check(OutlinerColumnDelegates[DelegateIndex].IsBound())
641   Объявляет — TSharedRef<IOutlinerColumn> OutlinerColumn = OutlinerColumnDelegates[DelegateIndex].Execute();
643   Если (OutlinerColumn->SupportsSequence(InitParams.RootSequence))
645     Вызывает check(!OutlinerColumns.Contains(OutlinerColumn->GetColumnName()))
646     Вызывает OutlinerColumns.Add(OutlinerColumn->GetColumnName(), OutlinerColumn)
651 Цикл — for (int32 DelegateIndex = 0; DelegateIndex < OutlinerIndicatorDelegates.Num(); ++DelegateIndex)
653   Вызывает check(OutlinerIndicatorDelegates[DelegateIndex].IsBound())
654   Объявляет — TSharedRef<IOutlinerIndicatorBuilder> OutlinerIndicator = OutlinerIndicatorDelegates[DelegateIndex].Execute();
656   Если (OutlinerIndicator->SupportsSequence(InitParams.RootSequence))
658     Вызывает check(!OutlinerIndicators.Contains(OutlinerIndicator->GetIndicatorName()))
659     Вызывает OutlinerIndicators.Add(OutlinerIndicator->GetIndicatorName(), OutlinerIndicator)
663 Объявляет — TWeakPtr<UE::MovieScene::IDeferredSignedObjectChangeHandler> WeakDeferredSignedObjectChangeHandler = UMovieSceneSignedObject::GetDeferredHandler();
664 Если (WeakDeferredSignedObjectChangeHandler.IsValid())
666   Записывает в DeferredSignedObjectChangeHandler значение WeakDeferredSignedObjectChangeHandler.Pin()
668 Иначе
670   Записывает в DeferredSignedObjectChangeHandler значение MakeShared<FDeferredSignedObjectChangeHandler>()
671   Вызывает UMovieSceneSignedObject::SetDeferredHandler(DeferredSignedObjectChangeHandler)
674 Записывает в ViewModel значение MakeShared<FSequencerEditorViewModelImpl>(SharedThisRef, GetHostCapabilities())
675 Вызывает ViewModel->InitializeEditor()
676 Вызывает ViewModel->SetSequence(InitParams.RootSequence)
677 Вызывает ViewModel->GetRootSequenceModel()->InitializeExtensions()
680 Вызывает ViewModel->GetSelection()->OnChanged.AddRaw(this, &FSequencer::OnSelectionChanged)
682 Объявляет — FSequencerOutlinerViewModel* OutlinerViewModel = ViewModel->GetOutliner()->CastThisChecked<FSequencerOutlinerViewModel>();
684 Записывает в OutlinerViewModel->OnGetAddMenuContent значение InitParams.ViewParams.OnGetAddMenuContent
685 Записывает в OutlinerViewModel->OnBuildCustomContextMenuForGuid значение InitParams.ViewParams.OnBuildCustomContextMenuForGuid
688 Вызывает NodeTree->SetRootNode(ViewModel->GetRootModel())
690 Вызывает ResetTimeController()
692 Вызывает UpdateTimeBases()
693 Вызывает PlayPosition.Reset(ConvertFrameTime(GetPlaybackRange().GetLowerBoundValue(), GetRootTickResolution(), PlayPosition.GetInputRate()))
695 Если (!GetSelectionRange().IsEmpty() && GetLoopMode() != SLM_LoopSelectionRange)
697   Вызывает Settings->SetLoopMode(SLM_LoopSelectionRange)
701 Записывает в SequencerWidget значение SNew( SSequencer, SharedThis( this ) ) .ViewRange( this, &FSequencer::GetViewRange ) .ClampRange( this, &FSequencer::GetClampRange ) .PlaybackRange( this, &FSequencer::GetPlaybackRange ) .TimeBounds( this, &FSequencer::GetTimeBounds ) .PlaybackStatus( this, &FSequencer::GetPlaybackStatus ) .SelectionRange( this, &FSequencer::GetSelectionRange ) .VerticalFrames(this, &FSequencer::GetVerticalFrames) .MarkedFrames(this, &FSequencer::GetMarkedFrames) .GlobalMarkedFrames(this, &FSequencer::GetGlobalMarkedFrames) .OnSetMarkedFrame(this, &FSequencer::SetMarkedFrame) .OnAddMarkedFrame(this, &FSequencer::AddMarkedFrame) .OnDeleteAllMarkedFrames(this, &FSequencer::DeleteAllMarkedFrames) .AreMarkedFramesLocked(this, &FSequencer::AreMarkedFramesLocked) .OnToggleMarkedFramesLocked(this, &FSequencer::ToggleMarkedFramesLocked) .SubSequenceRange( this, &FSequencer::GetSubSequenceRange ) .OnPlaybackRangeChanged( this, &FSequencer::SetPlaybackRange ) .OnPlaybackRangeBeginDrag( this, &FSequencer::OnPlaybackRangeBeginDrag ) .OnPlaybackRangeEndDrag( this, &FSequencer::OnPlaybackRangeEndDrag ) .OnSelectionRangeChanged( this, &FSequencer::SetSelectionRange ) .OnSelectionRangeBeginDrag( this, &FSequencer::OnSelectionRangeBeginDrag ) .OnSelectionRangeEndDrag( this, &FSequencer::OnSelectionRangeEndDrag ) .OnMarkBeginDrag(this, &FSequencer::OnMarkBeginDrag) .OnMarkEndDrag(this, &FSequencer::OnMarkEndDrag) .IsPlaybackRangeLocked( this, &FSequencer::IsPlaybackRangeLocked ) .OnTogglePlaybackRangeLocked( this, &FSequencer::TogglePlaybackRangeLocked ) .ScrubPosition( this, &FSequencer::GetScrubPosition ) .ScrubPositionText( this, &FSequencer::GetFrameTimeText ) .ScrubPositionParent( this, &FSequencer::GetScrubPositionParent) .ScrubPositionParentChain( this, &FSequencer::GetScrubPositionParentChain) .OnScrubPositionParentChanged(this, &FSequencer::OnScrubPositionParentChanged) .OnBeginScrubbing( this, &FSequencer::OnBeginScrubbing ) .OnEndScrubbing( this, &FSequencer::OnEndScrubbing ) .OnScrubPositionChanged( this, &FSequencer::OnScrubPositionChanged ) .OnViewRangeChanged( this, &FSequencer::SetViewRange ) .OnClampRangeChanged( this, &FSequencer::OnClampRangeChanged ) .OnGetNearestKey( this, &FSequencer::OnGetNearestKey ) .OnGetPlaybackSpeeds(InitParams.ViewParams.OnGetPlaybackSpeeds) .OnReceivedFocus(InitParams.ViewParams.OnReceivedFocus) .OnInitToolMenuContext(InitParams.ViewParams.OnInitToolMenuContext) .AddMenuExtender(InitParams.ViewParams.AddMenuExtender) .ToolbarExtender(InitParams.ViewParams.ToolbarExtender) .ShowPlaybackRangeInTimeSlider(InitParams.ViewParams.bShowPlaybackRangeInTimeSlider)
744 Записывает в SequencerWrapperWidget значение SNew(SSequencerWrapperWidget, SequencerWidget.ToSharedRef())
746 Если (GetHostCapabilities().bSupportsCurveEditor)
748   Объявляет — FCurveEditorExtension* CurveEditorExtension = ViewModel->CastDynamic<FCurveEditorExtension>();
749   Вызывает check(CurveEditorExtension)
750   Объявляет — TSharedPtr<FCurveEditor> CurveEditor = CurveEditorExtension->GetCurveEditor();
752   Вызывает CurveEditor->OnCurveArrayChanged.AddRaw(this, &FSequencer::OnCurveModelDisplayChanged)
754   Вызывает SetShowCurveEditor(GetSequencerSettings()->GetCurveEditorVisible())
758 Вызывает GEditor->RegisterForUndo(this)
760 Цикл — for (int32 DelegateIndex = 0; DelegateIndex < EditorObjectBindingDelegates.Num(); ++DelegateIndex)
762   Вызывает check(EditorObjectBindingDelegates[DelegateIndex].IsBound())
764   Объявляет — TSharedRef<ISequencerEditorObjectBinding> ObjectBinding = EditorObjectBindingDelegates[DelegateIndex].Execute(SharedThisRef);
765   Вызывает ObjectBindings.Add(ObjectBinding)
768 Вызывает FMovieSceneObjectBindingIDCustomization::BindTo(AsShared())
770 Записывает в ZoomAnimation значение FCurveSequence()
771 Записывает в ZoomCurve значение ZoomAnimation.AddCurve(0.f, 0.2f, ECurveEaseFunction::QuadIn)
772 Записывает в OverlayAnimation значение FCurveSequence()
773 Записывает в OverlayCurve значение OverlayAnimation.AddCurve(0.f, 0.2f, ECurveEaseFunction::QuadIn)
774 Записывает в RecordingAnimation значение FCurveSequence()
775 Вызывает RecordingAnimation.AddCurve(0.f, 1.5f, ECurveEaseFunction::Linear)
778 Вызывает NotifyMovieSceneDataChanged( EMovieSceneDataChangeType::ActiveMovieSceneChanged )
780 Если (CVarTimeUndo->GetBool())
782   Записывает в TimeUndoRedoHandler.UndoRedoProxy значение NewObject<USequencerTimeChangeUndoRedoProxy>(GetTransientPackage(), NAME_None)
783   Вызывает TimeUndoRedoHandler.SetSequencer(SharedThisRef)
784   Вызывает TimeUndoRedoHandler.UndoRedoProxy->SetFlags(RF_Transactional | RF_Transient)
788 Вызывает UpdateTimeBoundsToFocusedMovieScene()
792 Вызывает BindCommands()
795 Если (FMovieSceneSequenceEditor* SequenceEditor = FMovieSceneSequenceEditor::Find(InitParams.RootSequence))
797   Объявляет — UBlueprint* Blueprint = SequenceEditor->FindDirectorBlueprint(InitParams.RootSequence);
798   Если (Blueprint)
800     Если (FBlueprintActionDatabase* Database = FBlueprintActionDatabase::TryGet())
802       Вызывает Database->RefreshAssetActions(Blueprint)
807 Перебор — for (auto TrackEditor : TrackEditors)
809   Вызывает TrackEditor->OnInitialize()
812 Вызывает UpdateSequencerCustomizations(nullptr)
814 Вызывает AddNodeGroupsCollectionChangedDelegate()
816 Вызывает OnActivateSequenceEvent.Broadcast(ActiveTemplateIDs[0])
819 Если (HostCapabilities.bSupportsSidebar)
821   Объявляет — FSidebarDrawerConfig DetailsDrawer;
822   Записывает в DetailsDrawer.UniqueId значение SelectionDrawerId
823   Записывает в DetailsDrawer.SortOrder значение 0.f
824   Записывает в DetailsDrawer.ButtonText значение LOCTEXT("SelectionDetailsPanelLabel", "Selection")
825   Записывает в DetailsDrawer.ToolTipText значение TAttribute<FText>::CreateSP(this, &FSequencer::GetSidebarSelectionDrawerToolTipText)
826   Записывает в DetailsDrawer.Icon значение FAppStyle::GetBrush(TEXT("EditorPreferences.TabIcon"))
827   Записывает в DetailsDrawer.InitialState значение Settings->GetSidebarState().FindOrAddDrawerState(SelectionDrawerId)
828   Вызывает RegisterDrawer(MoveTemp(DetailsDrawer))
830   Вызывает SequencerWidget->SetSelectionDetailsPoppedOut(Settings->IsSelectionDetailsPoppedOut())
833 Вызывает SynchronizeSequencerSelectionWithExternalSelection()
```

<a id="sym-1091444"></a>

## FSequencer::InitSequencer::__anon4dfadc5b0202

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 427 · function

```
FSequencer::InitSequencer::__anon4dfadc5b0202
```

Лямбда AST · строки 427–429

```
426 Захват лямбды — [this]
428 Возвращает GetSequencerSettings()->GetTimeDisplayFormat()
```

<a id="sym-1091445"></a>

## FSequencer::InitSequencer::__anon4dfadc5b0302

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 433 · function

```
uint8 FSequencer::InitSequencer::__anon4dfadc5b0302()
```

Лямбда AST · строки 433–435

```
432 Захват лямбды — [this]
434 Возвращает GetSequencerSettings()->GetZeroPadFrames()
```

<a id="sym-1091446"></a>

## FSequencer::InitSequencer::__anon4dfadc5b0402

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 457 · function

```
FSequencer::InitSequencer::__anon4dfadc5b0402(UBlueprint* InBlueprint)
```

Лямбда AST · строки 457–466

```
456 Захват лямбды — [&]
458 Если (CVarRestorePreAnimatedStateOnBlueprintPreCompile->GetBool())
461   Если (InBlueprint && InBlueprint->GeneratedClass.Get())
463     Вызывает PreAnimatedState.RestorePreAnimatedState(InBlueprint->GeneratedClass.Get())
```

<a id="sym-1091447"></a>

## FSequencer::InitSequencer::__anon4dfadc5b0502

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 467 · function

```
FSequencer::InitSequencer::__anon4dfadc5b0502
```

Лямбда AST · строки 467–467

```
467 Захват лямбды — [=]
467 Вызывает GEditor->OnBlueprintPreCompile().Remove(OnBlueprintPreCompileHandle)
```

<a id="sym-1091448"></a>

## FSequencer::InitSequencer::__anon4dfadc5b0602

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 470 · function

```
FSequencer::InitSequencer::__anon4dfadc5b0602
```

Лямбда AST с фрагментами · строки 470–477

```
469 Захват лямбды — [&]
471 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS State.InvalidateExpiredObjects();
473 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Force re-evaluation since animated state was restored in PreCompile bNeedsEvaluate = true;
```

<a id="sym-1091449"></a>

## FSequencer::InitSequencer::__anon4dfadc5b0702

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 478 · function

```
FSequencer::InitSequencer::__anon4dfadc5b0702
```

Лямбда AST · строки 478–478

```
478 Захват лямбды — [=]
478 Вызывает GEditor->OnBlueprintCompiled().Remove(OnBlueprintCompiledHandle)
```

<a id="sym-1091450"></a>

## FSequencer::InitSequencer::__anon4dfadc5b0802

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 483 · function

```
FSequencer::InitSequencer::__anon4dfadc5b0802(const TMap<UObject*, UObject*>& ReplacementMap)
```

Лямбда AST с фрагментами · строки 483–563

```
482 Захват лямбды — [&]
485 Объявляет — TArray<UPackage*> AllSequences;
486 Если (UMovieSceneSequence* Sequence = RootSequence.Get())
488   Если (UPackage* Package = Sequence->GetOutermost())
490     Вызывает AllSequences.AddUnique(Package)
494 Объявляет — FMovieSceneCompiledDataID DataID = CompiledDataManager->GetDataID(RootSequence.Get());
495 Если (const FMovieSceneSequenceHierarchy* Hierarchy = CompiledDataManager->FindHierarchy(DataID))
497   Перебор — for (const TTuple<FMovieSceneSequenceID, FMovieSceneSubSequenceData>& Pair : Hierarchy->AllSubSequenceData())
499     Если (UMovieSceneSequence* Sequence = Pair.Value.GetSequence())
501       Если (UPackage* Package = Sequence->GetOutermost())
503         Вызывает AllSequences.AddUnique(Package)
509 Перебор — for (TPair<UObject*, UObject*> ReplacedObject : ReplacementMap)
511   Если (AllSequences.Contains(ReplacedObject.Value) || AllSequences.Contains(ReplacedObject.Key))
513     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->CloseAllEditorsForAsset(GetRootMovieSceneSequence())
514     Завершает вызов без значения
521 Если (UObject* OldPlaybackContext = CachedPlaybackContext.Get())
523   Если (UObject* const* NewPlaybackContext = ReplacementMap.Find(OldPlaybackContext))
525     Записывает в CachedPlaybackContext значение *NewPlaybackContext
528 Если (UObject* OldPlaybackClient = CachedPlaybackClient.GetObject())
530   Если (UObject* const* NewPlaybackClient = ReplacementMap.Find(OldPlaybackClient))
532     Объявляет — IMovieScenePlaybackClient* ClientInterface = Cast<IMovieScenePlaybackClient>(*NewPlaybackClient);
533     Записывает в CachedPlaybackClient значение TWeakInterfacePtr<IMovieScenePlaybackClient>(ClientInterface)
537 Если (UObject* PlaybackContext = CachedPlaybackContext.Get())
539   Если (ReplacementMap.Contains(PlaybackContext->GetClass()))
541     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->CloseAllEditorsForAsset(GetRootMovieSceneSequence())
542     Завершает вызов без значения
547 Объявляет — bool bAnythingReplaced = false;
548 Перебор — for (TPair<UObject*, UObject*> ReplacedObject : ReplacementMap)
550   Объявляет — FGuid Guid = GetHandleToObject(ReplacedObject.Key, false);
551   Если (Guid.IsValid())
553     Записывает в bAnythingReplaced значение true
557 Если (bAnythingReplaced)
559   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS State.InvalidateExpiredObjects();
561   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1091451"></a>

## FSequencer::InitSequencer::__anon4dfadc5b0902

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 564 · function

```
FSequencer::InitSequencer::__anon4dfadc5b0902
```

Лямбда AST · строки 564–564

```
564 Захват лямбды — [=]
564 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.Remove(OnObjectsReplacedHandle)
```

<a id="sym-1091452"></a>

## FSequencer::InitSequencer::__anon4dfadc5b0a02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 570 · function

```
FSequencer::InitSequencer::__anon4dfadc5b0a02(const FAssetData& AssetData, const FString& AssetOldName)
```

Лямбда AST · строки 570–580

```
569 Захват лямбды — [this]
571 Объявляет — UMovieSceneSequence* MovieScene = GetFocusedMovieSceneSequence();
572 Если (AssetData.GetAsset() == MovieScene)
574   Объявляет — UMovieSceneSequence* RootSequencePtr = RootSequence.Get();
575   Если (RootSequencePtr)
577     Вызывает ResetToNewRootSequence(*RootSequencePtr)
```

<a id="sym-1091453"></a>

## FSequencer::InitSequencer::__anon4dfadc5b0b02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 581 · function

```
FSequencer::InitSequencer::__anon4dfadc5b0b02
```

Лямбда AST · строки 581–581

```
581 Захват лямбды — [=]
581 Вызывает AssetRegistryModule->Get().OnAssetRenamed().Remove(OnAssetRenamedHandle)
```

<a id="sym-1091454"></a>

## FSequencer::SetSequencerSettings

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 836 · function

```
void FSequencer::SetSequencerSettings(USequencerSettings * InSettings)
```

AST · строки 836–843

```
838 Вызывает UnbindFromSequencerSettingsDelegates(Settings)
839 Записывает в Settings значение InSettings
840 Вызывает BindToSequencerSettingsDelegates(Settings)
842 Вызывает OnTimeDisplayFormatChanged()
```

<a id="sym-1091455"></a>

## FSequencer::OnPlaybackContextChanged

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 845 · function

```
void FSequencer::OnPlaybackContextChanged()
```

AST · строки 845–851

```
847 Вызывает RootTemplateInstance.PlaybackContextChanged(*this)
849 Записывает в Runner значение RootTemplateInstance.GetRunner()
850 Вызывает InitRootSequenceInstance()
```

<a id="sym-1091456"></a>

## FSequencer::OnEvaluateSubSequencesInIsolationChanged

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 853 · function

```
void FSequencer::OnEvaluateSubSequencesInIsolationChanged()
```

AST · строки 853–860

```
855 Вызывает RestorePreAnimatedState()
856 Объявляет — FMovieSceneSequenceID NewOverrideRoot = Settings->ShouldEvaluateSubSequencesInIsolation() ? ActiveTemplateIDs.Top() : MovieSceneSequenceID::Root;
857 Объявляет — UMovieSceneEntitySystemLinker* Linker = RootTemplateInstance.GetEntitySystemLinker();
858 Вызывает RootTemplateInstance.FindInstance(MovieSceneSequenceID::Root)->OverrideRootSequence(NewOverrideRoot)
859 Вызывает ForceEvaluate()
```

<a id="sym-1091457"></a>

## FSequencer::InitRootSequenceInstance

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 862 · function

```
void FSequencer::InitRootSequenceInstance()
```

AST · строки 862–873

```
864 Объявляет — using namespace UE::MovieScene;
867 Объявляет — TSharedPtr<FSharedPlaybackState> SharedPlaybackState = RootTemplateInstance.GetSharedPlaybackState();
868 Если (ensure(SharedPlaybackState.IsValid()))
870   Вызывает SharedPlaybackState->SetOrAddCapabilityRaw<FCameraCutPlaybackCapability>((FCameraCutPlaybackCapability*)this)
871   Вызывает SharedPlaybackState->SetOrAddCapabilityRaw<FCameraCutViewTargetCacheCapability>((FCameraCutViewTargetCacheCapability*)this)
```

<a id="sym-1091458"></a>

## FSequencer::FSequencer

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 875 · function

```
FSequencer::FSequencer()
```

AST · строки 875–899

```
876 Инициализирует — : SequencerCommandBindings( new FUICommandList ) , SequencerSharedBindings(new FUICommandList) , CurveEditorSharedBindings(new FUICommandList) , TargetViewRange(0.f, 5.f) , LastViewRange(0.f, 5.f) , ViewRangeBeforeZoom(TRange<double>::Empty()) , PlaybackState( EMovieScenePlayerStatus::Stopped ) , bPerspectiveViewportPossessionEnabled( true ) , bPerspectiveViewportCameraCutEnabled( false ) , bIsEditingWithinLevelEditor( false ) , bNeedTreeRefresh( false ) , NodeTree( MakeShareable( new FSequencerNodeTree( *this ) ) ) , bUpdatingSequencerSelection( false ) , bUpdatingExternalSelection( false ) , bNeedsEvaluate(false) , bNeedsInvalidateCachedData(false) , TimeControllerState(ETimeControllerState::ReadyToPlay)
895 Вызывает FInputBindingManager::Get().RegisterCommandList(FSequencerCommands::Get().GetContextName(), SequencerCommandBindings)
896 Вызывает FInputBindingManager::Get().RegisterCommandList(FCurveEditorCommands::Get().GetContextName(), CurveEditorSharedBindings)
898 Записывает в TimeOperationDomain значение UE::Sequencer::ETimeDomain::Warped
```

<a id="sym-1091459"></a>

## FSequencer::~FSequencer

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 902 · function

```
FSequencer::~FSequencer()
```

AST · строки 902–947

```
908 Объявляет — UE::MovieScene::FScopedSignedObjectModifySuppress SuppressFlush;
909 Если (Runner)
911   Вызывает Runner->QueueFinalUpdate(RootTemplateInstance.GetRootInstanceHandle())
912   Вызывает Runner->Flush()
915 Если (GEditor)
917   Вызывает GEditor->UnregisterForUndo(this)
920 Если (!GExitPurge)
922   Если (OldMaxTickRate.IsSet())
924     Вызывает GEngine->SetMaxFPS(OldMaxTickRate.GetValue())
925     Вызывает OldMaxTickRate.Reset()
929 Перебор — for (auto TrackEditor : TrackEditors)
931   Вызывает TrackEditor->OnRelease()
934 Вызывает AcquiredResources.Release()
936 Если (ViewModel && ViewModel->GetSelection())
938   Вызывает ViewModel->GetSelection()->OnChanged.RemoveAll(this)
941 Вызывает ViewModel.Reset()
942 Вызывает DestroySequencerWidget()
944 Вызывает TrackEditors.Empty()
946 Вызывает RootTemplateInstance.TearDown()
```

<a id="sym-1091460"></a>

## FSequencer::Close

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 949 · function

```
void FSequencer::Close()
```

AST · строки 949–995

```
951 Перебор — for (FLevelEditorViewportClient* LevelVC : GEditor->GetLevelViewportClients())
953   Если (LevelVC != nullptr)
955     Вызывает LevelVC->ViewModifiers.RemoveAll(this)
959 Если (OldMaxTickRate.IsSet())
961   Вызывает GEngine->SetMaxFPS(OldMaxTickRate.GetValue())
962   Вызывает OldMaxTickRate.Reset()
965 Если (Runner)
967   Вызывает Runner->QueueFinalUpdate(RootTemplateInstance.GetRootInstanceHandle())
968   Вызывает Runner->Flush()
972 Если (GetHostCapabilities().bSupportsCurveEditor)
974   Вызывает GetSequencerSettings()->SetCurveEditorVisible(GetCurveEditorIsVisible())
977 Вызывает RestorePreAnimatedState()
979 Перебор — for (auto TrackEditor : TrackEditors)
981   Вызывает TrackEditor->OnRelease()
984 Вызывает DestroySequencerWidget()
985 Вызывает TrackEditors.Empty()
987 Вызывает GUnrealEd->UpdatePivotLocationForSelection()
990 Вызывает GEditor->RedrawLevelEditingViewports()
992 Вызывает CachedViewState.RestoreViewState()
994 Вызывает OnCloseEventDelegate.Broadcast(AsShared())
```

<a id="sym-1091461"></a>

## FSequencer::GetTrackEditor

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 997 · function

```
TSharedPtr<ISequencerTrackEditor> FSequencer::GetTrackEditor(UMovieSceneTrack * InTrack)
```

AST · строки 997–1018

```
999 Объявляет — UClass* TrackClass = InTrack->GetClass();
1000 Объявляет — FObjectKey TrackClassKey(TrackClass);
1002 Объявляет — TSharedPtr<ISequencerTrackEditor> TrackEditor = TrackEditorsByType.FindRef(TrackClassKey);
1003 Если (!TrackEditor)
1005   Перебор — for (TSharedPtr<ISequencerTrackEditor> OtherTrackEditor : TrackEditors)
1007     Если (OtherTrackEditor->SupportsType(TrackClass))
1009       Записывает в TrackEditor значение OtherTrackEditor
1010       Вызывает TrackEditorsByType.Add(TrackClassKey, TrackEditor)
1011       Выходит из ближайшего цикла или switch — break;
1016 Вызывает ensureAlwaysMsgf(TrackEditor, TEXT("Unable to find a track editor for track type %s"), *TrackClass->GetName())
1017 Возвращает TrackEditor
```

<a id="sym-1091462"></a>

## __anon4dfadc5b0c11::FDefaultDecorationEditor::GetDecorationClass

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 1028 · function

```
UClass * __anon4dfadc5b0c11::FDefaultDecorationEditor::GetDecorationClass() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1028–1028

```
1028 Возвращает nullptr
```

<a id="sym-1091463"></a>

## FSequencer::FindDecorationEditor

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 1032 · function

```
ISequencerDecorationEditor * FSequencer::FindDecorationEditor(UClass * DecorationClass) const
```

AST · строки 1032–1046

```
1034 Если (!DecorationClass)
1036   Возвращает nullptr
1038 Перебор — for (const TSharedPtr<ISequencerDecorationEditor>& Editor : DecorationEditors)
1040   Если (Editor && Editor->GetDecorationClass() == DecorationClass)
1042     Возвращает Editor.Get()
1045 Возвращает nullptr
```

<a id="sym-1091464"></a>

## FSequencer::GetOrCreateDefaultDecorationEditor

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 1048 · function

```
ISequencerDecorationEditor * FSequencer::GetOrCreateDefaultDecorationEditor() const
```

AST · строки 1048–1055

```
1050 Если (!DefaultDecorationEditor.IsValid())
1052   Записывает в DefaultDecorationEditor значение MakeShared<FDefaultDecorationEditor>()
1054 Возвращает DefaultDecorationEditor.Get()
```

<a id="sym-1091465"></a>

## FSequencer::FindDecorationOwner

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 1057 · function

```
TTuple<ISequencerDecorationEditor *,UObject * > FSequencer::FindDecorationOwner(const FMovieSceneChannelHandle & ChannelHandle,UMovieSceneSection * Section) const
```

AST · строки 1057–1074

```
1060 Если (const FMovieSceneChannelMetaData* MetaData = ChannelHandle.GetMetaData())
1062   Объявляет — UObject* OwningObject = MetaData->WeakOwningObject.Get();
1063   Если (OwningObject && OwningObject != static_cast<UObject*>(Section))
1065     Объявляет — ISequencerDecorationEditor* Editor = FindDecorationEditor(OwningObject->GetClass());
1066     Если (!Editor)
1068       Записывает в Editor значение GetOrCreateDefaultDecorationEditor()
1070     Возвращает MakeTuple(Editor, OwningObject)
1073 Возвращает MakeTuple(nullptr, static_cast<UObject*>(nullptr))
```

<a id="sym-1091466"></a>

## FSequencer::Tick

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 1076 · function

```
void FSequencer::Tick(float InDeltaTime)
```

AST · строки 1076–1339

```
1078 Объявляет — using namespace UE::MovieScene;
1079 Объявляет — using namespace UE::Sequencer;
1081 Объявляет — static bool bEnableRefCountCheck = true;
1083 Если (!FSlateApplication::Get().AnyMenusVisible())
1085   Если (bEnableRefCountCheck)
1087     Объявляет — const int32 SequencerRefCount = AsShared().GetSharedReferenceCount() - 1;
1088     Вызывает ensureAlwaysMsgf(SequencerRefCount == 1, TEXT("Multiple persistent shared references detected for Sequencer. There should only be one persistent authoritative reference. Found %d additional references which will result in FSequencer not being released correctly."), SequencerRefCount - 1)
1092 Объявляет — TSharedPtr<FSharedViewModelData> SharedModelData = ViewModel->GetRootModel()->GetSharedData();
1093 Если (SharedModelData)
1095   Вызывает SharedModelData->ReportLatentHierarchicalOperations()
1099 Объявляет — FViewModelHierarchyOperation Operation(GetViewModel()->GetRootSequenceModel()->GetSharedData());
1100 Вызывает UMovieSceneSignedObject::ResetImplicitScopedModifyDefer()
1103 Если (bNeedsInvalidateCachedData)
1105   Вызывает InvalidateCachedData()
1106   Записывает в bNeedsInvalidateCachedData значение false
1110 Вызывает UpdateTimeBases()
1112 Объявляет — UMovieSceneSequence* RootSequencePtr = RootSequence.Get();
1113 Вызывает ObjectBindingTagCache->ConditionalUpdate(RootSequencePtr)
1115 Вызывает UpdateCachedPlaybackContextAndClient()
1118 Если (CompiledDataManager->IsDirty(RootSequencePtr))
1123   Объявляет — FMovieSceneSequenceTransform CachedRootToUnwarpedLocalTransform = RootToUnwarpedLocalTransform;
1124   Объявляет — FFrameTime OldLocalTime = GetUnwarpedLocalTime().Time;
1126   Вызывает CompiledDataManager->Compile(RootSequencePtr)
1129   Если (!GetFocusedMovieSceneSequence() || !GetFocusedMovieSceneSequence()->GetMovieScene())
1131     Вызывает PopToSequenceInstance(MovieSceneSequenceID::Root)
1135   Если (!SuppressAutoEvalSignature.IsSet())
1137     Записывает в bNeedsEvaluate значение true
1139   Иначе
1141     Объявляет — UMovieSceneSequence* SuppressSequence = SuppressAutoEvalSignature->Get<0>().Get();
1142     Объявляет — const FGuid& SuppressSignature = SuppressAutoEvalSignature->Get<1>();
1144     Если (!SuppressSequence || SuppressSequence->GetSignature() != SuppressSignature)
1146       Записывает в bNeedsEvaluate значение true
1150   Если (CachedRootToUnwarpedLocalTransform != RootToUnwarpedLocalTransform)
1152     Объявляет — FTimeDomainOverride TimeDomain = OverrideTimeDomain(ETimeDomain::Unwarped);
1153     Вызывает SetLocalTime(OldLocalTime, ESnapTimeMode::STM_None, false /* bEvaluate */)
1156   Вызывает SuppressAutoEvalSignature.Reset()
1160 Если (bNeedTreeRefresh || NodeTree->NeedsFilterUpdate())
1162   Объявляет — EMovieScenePlayerStatus::Type StoredPlaybackState = GetPlaybackStatus();
1163   Вызывает SetPlaybackStatus(EMovieScenePlayerStatus::Stopped)
1165   Вызывает SelectionPreview.Empty()
1166   Вызывает RefreshTree()
1168   Вызывает SetPlaybackStatus(StoredPlaybackState)
1172 Объявляет — UObject* PlaybackContext = GetPlaybackContext();
1173 Объявляет — UWorld* World = PlaybackContext ? PlaybackContext->GetWorld() : nullptr;
1174 Объявляет — float Dilation = World ? World->GetWorldSettings()->CinematicTimeDilation : 1.f;
1176 Если (TimeControllerState == ETimeControllerState::PreparingToPlay && TimeController->IsReadyToPlay())
1178   Вызывает SetPlaybackStatus(EMovieScenePlayerStatus::Playing)
1179   Записывает в TimeControllerState значение ETimeControllerState::ReadyToPlay
1182 Вызывает TimeController->Tick(InDeltaTime, PlaybackSpeed * Dilation)
1184 Объявляет — FQualifiedFrameTime GlobalTime = GetGlobalTime();
1186 Объявляет — static const float AutoScrollFactor = 0.1f;
1188 Объявляет — UMovieSceneSequence* Sequence = GetFocusedMovieSceneSequence();
1189 Объявляет — UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
1192 Если (AutoscrollOffset.IsSet())
1194   Объявляет — float Offset = AutoscrollOffset.GetValue() * AutoScrollFactor;
1195   Вызывает SetViewRange(TRange<double>(TargetViewRange.GetLowerBoundValue() + Offset, TargetViewRange.GetUpperBoundValue() + Offset), EViewRangeInterpolation::Immediate)
1197 Иначе
1197   Если (MovieScene)
1199     Объявляет — FMovieSceneEditorData& EditorData = MovieScene->GetEditorData();
1200     Если (EditorData.GetViewRange() != TargetViewRange)
1202       Вызывает SetViewRange(EditorData.GetViewRange(), EViewRangeInterpolation::Immediate)
1207 Если (AutoscrubOffset.IsSet() && PlaybackState == EMovieScenePlayerStatus::Scrubbing )
1209   Объявляет — FQualifiedFrameTime CurrentTime = GetLocalTime();
1210   Объявляет — FFrameTime Offset = (AutoscrubOffset.GetValue() * AutoScrollFactor) * CurrentTime.Rate;
1211   Объявляет — const bool bForwards = PlaybackSpeed > 0;
1212   Вызывает SetLocalTimeLooped(CurrentTime.Time + Offset, CurrentTimeBreadcrumbs, bForwards)
1215 Если (GetSelectionRange().IsEmpty() && GetLoopMode() == SLM_LoopSelectionRange)
1217   Вызывает Settings->SetLoopMode(SLM_Loop)
1220 Если (PlaybackState == EMovieScenePlayerStatus::Playing)
1222   Объявляет — FFrameTime NewGlobalTime = TimeController->RequestCurrentTime(GlobalTime, PlaybackSpeed * Dilation, GetFocusedDisplayRate());
1225   Объявляет — FMovieSceneTransformBreadcrumbs Breadcrumbs;
1226   Объявляет — FFrameTime LocalTime = RootToUnwarpedLocalTransform.TransformTime(NewGlobalTime, FTransformTimeParams().HarvestBreadcrumbs(Breadcrumbs).IgnoreClamps());
1228   Объявляет — FTimeDomainOverride DomainOverride = OverrideTimeDomain(ETimeDomain::Unwarped);
1229   Объявляет — const bool bForwards = PlaybackSpeed > 0;
1230   Вызывает SetLocalTimeLooped(LocalTime, Breadcrumbs, bForwards)
1232   Если (GetPlaybackStatus() == EMovieScenePlayerStatus::Playing)
1234     Объявляет — const float ThresholdPercentage = 0.15f;
1235     Вызывает UpdateAutoScroll(GetLocalTime().Time / GetFocusedTickResolution(), ThresholdPercentage)
1238 Иначе
1240   Вызывает PlayPosition.Reset(GetGlobalTime().ConvertTo(PlayPosition.GetInputRate()))
1243 Если (AutoScrubTarget.IsSet())
1245   Объявляет — const double ScrubSpeed = CVarAutoScrubSpeed->GetFloat();
1246   Объявляет — const double AutoScrubExp = CVarAutoScrubCurveExponent->GetFloat();
1248   Объявляет — const double SecondsPerFrame = GetFocusedTickResolution().AsInterval() / ScrubSpeed;
1249   Объявляет — const int32 TotalFrames = FMath::Abs(AutoScrubTarget.GetValue().DestinationTime.GetFrame().Value - AutoScrubTarget.GetValue().SourceTime.GetFrame().Value);
1250   Объявляет — const double TargetSeconds = (double)TotalFrames * SecondsPerFrame;
1252   Объявляет — double ElapsedSeconds = FPlatformTime::Seconds() - AutoScrubTarget.GetValue().StartTime;
1253   Объявляет — float Alpha = ElapsedSeconds / TargetSeconds;
1254   Записывает в Alpha значение FMath::Clamp(Alpha, 0.f, 1.f)
1255   Объявляет — int32 NewFrameNumber = FMath::InterpEaseInOut(AutoScrubTarget.GetValue().SourceTime.GetFrame().Value, AutoScrubTarget.GetValue().DestinationTime.GetFrame().Value, Alpha, AutoScrubExp);
1257   Объявляет — FAutoScrubTarget CachedTarget = AutoScrubTarget.GetValue();
1259   Вызывает SetPlaybackStatus(EMovieScenePlayerStatus::Scrubbing)
1260   Вызывает PlayPosition.SetTimeBase(GetRootTickResolution(), GetRootTickResolution(), EMovieSceneEvaluationType::WithSubFrames)
1261   Вызывает SetLocalTimeDirectly(FFrameNumber(NewFrameNumber))
1263   Записывает в AutoScrubTarget значение CachedTarget
1265   Если (FMath::IsNearlyEqual(Alpha, 1.f, KINDA_SMALL_NUMBER))
1267     Вызывает SetPlaybackStatus(EMovieScenePlayerStatus::Stopped)
1268     Вызывает AutoScrubTarget.Reset()
1272 Если (PendingScrubPosition.IsSet())
1274   Объявляет — const bool bEvaluate = false;
1275   Объявляет — FTimeDomainOverride DomainOverride = OverrideTimeDomain(PendingScrubPosition->Get<1>());
1276   Вызывает SetLocalTimeDirectly(PendingScrubPosition->Get<0>(), bEvaluate)
1277   Вызывает PendingScrubPosition.Reset()
1279   Записывает в bNeedsEvaluate значение true
1282 Вызывает UpdateSubSequenceData()
1285 Цикл — for (int32 EditorIndex = 0; EditorIndex < TrackEditors.Num(); ++EditorIndex)
1287   Вызывает TrackEditors[EditorIndex]->Tick(InDeltaTime)
1291 Перебор — for (const TSharedPtr<ISequencerDecorationEditor>& DecorationEditor : DecorationEditors)
1293   Если (DecorationEditor)
1295     Вызывает DecorationEditor->Tick(InDeltaTime)
1299 Если (!IsInSilentMode())
1301   Если (bNeedsEvaluate)
1303     Вызывает EvaluateInternal(PlayPosition.GetCurrentPositionAsRange())
1308 Если (!IsPerspectiveViewportCameraCutEnabled() && PrePossessionViewTargets.Num())
1310   Перебор — for (const FCachedViewTarget& CachedView : PrePossessionViewTargets)
1312     Объявляет — APlayerController* PlayerController = CachedView.PlayerController.Get();
1313     Объявляет — AActor* ViewTarget = CachedView.ViewTarget.Get();
1315     Если (PlayerController && ViewTarget)
1317       Вызывает PlayerController->SetViewTarget(ViewTarget)
1320   Вызывает PrePossessionViewTargets.Reset()
1323 Вызывает UpdateCachedCameraActors()
1325 Вызывает UpdateLevelViewportClientsActorLocks()
1327 Если (!bGlobalMarkedFramesCached)
1329   Вызывает UpdateGlobalMarkedFramesCache()
1332 Перебор — for (TSharedRef<UE::Sequencer::FSequencerNumericTypeInterface> Interface : GetNumericTypeInterfaces())
1334   Если (Interface->Interface->GetOnSettingChanged() != nullptr)
1336     Вызывает Interface->Interface->GetOnSettingChanged()->Broadcast()
```

<a id="sym-1091467"></a>

## FSequencer::GetSequencerWidget

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 1342 · function

```
TSharedRef<SWidget> FSequencer::GetSequencerWidget() const
```

Возвращает результат SequencerWrapperWidget.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1342–1345

```
1344 Возвращает SequencerWrapperWidget.ToSharedRef()
```

<a id="sym-1091468"></a>

## FSequencer::GetSequencerWidgetInterface

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 1347 · function

```
UE::Sequencer::ISequencerWidget & FSequencer::GetSequencerWidgetInterface() const
```

Границы Ctags · строки 1347–1350

```
1349 Возвращает *SequencerWrapperWidget
```

<a id="sym-1091469"></a>

## FSequencer::GetRootMovieSceneSequence

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 1352 · function

```
UMovieSceneSequence * FSequencer::GetRootMovieSceneSequence() const
```

Возвращает результат RootSequence.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1352–1355

```
1354 Возвращает RootSequence.Get()
```

<a id="sym-1091470"></a>

## FSequencer::GetLocalTimeWarpTransform

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 1357 · function

```
FMovieSceneSequenceTransform FSequencer::GetLocalTimeWarpTransform() const
```

AST · строки 1357–1360

```
1359 Возвращает LocalToWarpedLocalTransform
```

<a id="sym-1091471"></a>

## FSequencer::GetGlobalPlaybackWarpTransform

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 1362 · function

```
FMovieSceneSequenceTransform FSequencer::GetGlobalPlaybackWarpTransform() const
```

AST · строки 1362–1365

```
1364 Возвращает GlobalPlaybackWarpTransform
```

<a id="sym-1091472"></a>

## FSequencer::GetFocusedMovieSceneSequenceTransform

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 1367 · function

```
FMovieSceneSequenceTransform FSequencer::GetFocusedMovieSceneSequenceTransform() const
```

AST · строки 1367–1370

```
1369 Возвращает RootToWarpedLocalTransform
```

<a id="sym-1091473"></a>

## FSequencer::GetFocusedMovieSceneSequenceTransformUnwarped

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 1372 · function

```
FMovieSceneSequenceTransform FSequencer::GetFocusedMovieSceneSequenceTransformUnwarped() const
```

AST · строки 1372–1375

```
1374 Возвращает RootToUnwarpedLocalTransform
```

<a id="sym-1091474"></a>

## FSequencer::GetFocusedMovieSceneSequence

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 1377 · function

```
UMovieSceneSequence * FSequencer::GetFocusedMovieSceneSequence() const
```

AST · строки 1377–1386

```
1380 Если (ActiveTemplateIDs.Num())
1382   Возвращает RootTemplateInstance.GetSequence(ActiveTemplateIDs.Last())
1385 Возвращает nullptr
```

<a id="sym-1091475"></a>

## FSequencer::FindSubSection

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 1388 · function

```
UMovieSceneSubSection * FSequencer::FindSubSection(FMovieSceneSequenceID SequenceID) const
```

AST · строки 1388–1417

```
1390 Если (SequenceID == MovieSceneSequenceID::Root)
1392   Возвращает nullptr
1395 Объявляет — FMovieSceneCompiledDataID DataID = CompiledDataManager->Compile(RootSequence.Get());
1396 Объявляет — const FMovieSceneSequenceHierarchy* Hierarchy = CompiledDataManager->FindHierarchy(DataID);
1397 Если (!Hierarchy)
1399   Возвращает nullptr
1402 Объявляет — const FMovieSceneSequenceHierarchyNode* SequenceNode = Hierarchy->FindNode(SequenceID);
1403 Объявляет — const FMovieSceneSubSequenceData* SubData = Hierarchy->FindSubData(SequenceID);
1405 Если (SubData && SequenceNode)
1407   Объявляет — UMovieSceneSequence* ParentSequence = RootTemplateInstance.GetSequence(SequenceNode->ParentID);
1408   Объявляет — UMovieScene* ParentMovieScene = ParentSequence ? ParentSequence->GetMovieScene() : nullptr;
1410   Если (ParentMovieScene)
1412     Возвращает FindObject<UMovieSceneSubSection>(ParentMovieScene, *SubData->SectionPath.ToString())
1416 Возвращает nullptr
```

<a id="sym-1091476"></a>

## FSequencer::ResetToNewRootSequence

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 1420 · function

```
void FSequencer::ResetToNewRootSequence(UMovieSceneSequence & NewSequence)
```

AST · строки 1420–1476

```
1422 Объявляет — using namespace UE::MovieScene;
1424 Вызывает OnPreNavigateToSequenceEvent.Broadcast()
1426 Вызывает RemoveNodeGroupsCollectionChangedDelegate()
1428 Объявляет — const UMovieSceneSequence* PreviousRootSequence = RootSequence.Get();
1429 Записывает в RootSequence значение &NewSequence
1430 Вызывает RestorePreAnimatedState()
1433 Если (FMovieSceneSequenceEditor* SequenceEditor = FMovieSceneSequenceEditor::Find(&NewSequence))
1435   Объявляет — UBlueprint* Blueprint = SequenceEditor->FindDirectorBlueprint(&NewSequence);
1436   Если (Blueprint)
1438     Если (FBlueprintActionDatabase* Database = FBlueprintActionDatabase::TryGet())
1440       Вызывает Database->RefreshAssetActions(Blueprint)
1445 Если (Runner)
1447   Вызывает Runner->QueueFinalUpdate(RootTemplateInstance.GetRootInstanceHandle())
1448   Вызывает Runner->Flush()
1451 Вызывает ActiveTemplateIDs.Reset()
1452 Вызывает ActiveTemplateIDs.Add(MovieSceneSequenceID::Root)
1453 Вызывает ActiveTemplateStates.Reset()
1454 Вызывает ActiveTemplateStates.Add(true)
1456 Вызывает RootTemplateInstance.Initialize(NewSequence, *this, CompiledDataManager)
1457 Вызывает RootTemplateInstance.EnableGlobalPreAnimatedStateCapture()
1459 Вызывает UpdateSubSequenceData()
1461 Вызывает CurrentTimeBreadcrumbs.Reset()
1463 Вызывает ResetPerMovieSceneData()
1464 Вызывает SequencerWidget->ResetBreadcrumbs()
1466 Вызывает PlayPosition.Reset(ConvertFrameTime(GetPlaybackRange().GetLowerBoundValue(), GetRootTickResolution(), PlayPosition.GetInputRate()))
1467 Вызывает TimeController->Reset(GetGlobalTime())
1469 Вызывает UpdateSequencerCustomizations(PreviousRootSequence)
1471 Вызывает AddNodeGroupsCollectionChangedDelegate()
1473 Вызывает InitRootSequenceInstance()
1475 Вызывает OnActivateSequenceEvent.Broadcast(ActiveTemplateIDs.Top())
```

<a id="sym-1091477"></a>

## FSequencer::FocusSequenceInstance

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 1479 · function

```
void FSequencer::FocusSequenceInstance(UMovieSceneSubSection & InSubSection)
```

AST с фрагментами · строки 1479–1620

```
1481 Вызывает OnPreNavigateToSequenceEvent.Broadcast()
1483 Вызывает RemoveNodeGroupsCollectionChangedDelegate()
1485 Объявляет — const UMovieSceneSequence* PreviousFocusedSequence = GetFocusedMovieSceneSequence();
1487 Вызывает TemplateIDBackwardStack.Push(ActiveTemplateIDs.Top())
1488 Вызывает TemplateIDForwardStack.Reset()
1490 Объявляет — UE::MovieScene::FSubSequencePath Path;
1493 Объявляет — FMovieSceneCompiledDataID DataID = CompiledDataManager->Compile(RootSequence.Get());
1494 Объявляет — const FMovieSceneSequenceHierarchy& Hierarchy = CompiledDataManager->GetHierarchyChecked(DataID);
1496 Вызывает Path.Reset(ActiveTemplateIDs.Last(), &Hierarchy)
1499 Объявляет — FMovieSceneSequenceID SequenceID = Path.ResolveChildSequenceID(InSubSection.GetSequenceID());
1502 Если (!Hierarchy.FindSubData(SequenceID))
1505   Цикл с условием — while (MovieSceneSequenceID::Root != ActiveTemplateIDs.Last())
1507     Вызывает ActiveTemplateIDs.Pop()
1508     Вызывает ActiveTemplateStates.Pop()
1510   Вызывает SequencerWidget->ResetBreadcrumbs()
1513   Записывает в SequenceID значение MovieSceneSequenceID::Invalid
1514   Перебор — for (const TTuple<FMovieSceneSequenceID, FMovieSceneSubSequenceData>& Pair : Hierarchy.AllSubSequenceData())
1516     Если (Pair.Value.DeterministicSequenceID == InSubSection.GetSequenceID())
1518       Записывает в SequenceID значение Pair.Key
1519       Выходит из ближайшего цикла или switch — break;
1524   Объявляет — TArray<FMovieSceneSequenceID> ParentChain;
1525   Объявляет — const FMovieSceneSequenceHierarchyNode* SequenceNode = Hierarchy.FindNode(SequenceID);
1526   Объявляет — FMovieSceneSequenceID ParentID = SequenceNode ? SequenceNode->ParentID : MovieSceneSequenceID::Invalid;
1527   Цикл с условием — while (ParentID.IsValid() && ParentID != MovieSceneSequenceID::Root)
1529     Вызывает ParentChain.Add(ParentID)
1531     Объявляет — const FMovieSceneSequenceHierarchyNode* ParentNode = Hierarchy.FindNode(ParentID);
1532     Записывает в ParentID значение ParentNode ? ParentNode->ParentID : MovieSceneSequenceID::Invalid
1536   Цикл — for (int32 ParentIDIndex = ParentChain.Num() - 1; ParentIDIndex >= 0; --ParentIDIndex)
1538     Объявляет — UMovieSceneSubSection* ParentSubSection = FindSubSection(ParentChain[ParentIDIndex]);
1539     Если (ParentSubSection)
1541       Вызывает ActiveTemplateIDs.Push(ParentChain[ParentIDIndex])
1542       Вызывает ActiveTemplateStates.Push(ParentSubSection->IsActive())
1544       Вызывает SequencerWidget->UpdateBreadcrumbs()
1548   Вызывает Path.Reset(ActiveTemplateIDs.Last(), &Hierarchy)
1551   Записывает в SequenceID значение Path.ResolveChildSequenceID(InSubSection.GetSequenceID())
1554 Если (!ensure(Hierarchy.FindSubData(SequenceID)))
1556   Завершает вызов без значения
1559 Вызывает ActiveTemplateIDs.Push(SequenceID)
1560 Вызывает ActiveTemplateStates.Push(InSubSection.IsActive())
1562 Если (Settings->ShouldEvaluateSubSequencesInIsolation())
1564   Вызывает RestorePreAnimatedState()
1566   Объявляет — UMovieSceneEntitySystemLinker* Linker = RootTemplateInstance.GetEntitySystemLinker();
1567   Вызывает RootTemplateInstance.FindInstance(MovieSceneSequenceID::Root)->OverrideRootSequence(ActiveTemplateIDs.Top())
1570 Вызывает UpdateSubSequenceData()
1572 Вызывает UpdateSequencerCustomizations(PreviousFocusedSequence)
1574 Вызывает ScrubPositionParent.Reset()
1577 Вызывает ViewModel->GetTrackArea()->SetHotspot(nullptr)
1580 Вызывает ResetPerMovieSceneData()
1581 Вызывает SequencerWidget->UpdateBreadcrumbs()
1583 Объявляет — UMovieSceneSequence* FocusedSequence = GetFocusedMovieSceneSequence();
1585 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!State.FindSequence(SequenceID))
1588 Вызывает State.AssignSequence(SequenceID, *FocusedSequence, *this)
1590 Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
1605 Вызывает OnActivateSequenceEvent.Broadcast(ActiveTemplateIDs.Top())
1607 Вызывает AddNodeGroupsCollectionChangedDelegate()
1609 Если (Settings->ShouldResetPlayheadWhenNavigating())
1611   Объявляет — FQualifiedFrameTime CurrentTime = GetLocalTime();
1612   Если (!SubSequenceRange.Contains(CurrentTime.Time.FloorToFrame()))
1614     Вызывает SetLocalTime(SubSequenceRange.GetLowerBoundValue(), ESnapTimeMode::STM_None)
1618 Записывает в bNeedsEvaluate значение true
1619 Записывает в bGlobalMarkedFramesCached значение false
```

<a id="sym-1091478"></a>

## FSequencer::GetViewModel

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 1622 · function

```
TSharedPtr<UE::Sequencer::FSequencerEditorViewModel> FSequencer::GetViewModel() const
```

AST · строки 1622–1625

```
1624 Возвращает ViewModel
```

<a id="sym-1091479"></a>

## FSequencer::SuppressAutoEvaluation

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 1627 · function

```
void FSequencer::SuppressAutoEvaluation(UMovieSceneSequence * Sequence,const FGuid & InSequenceSignature)
```

AST · строки 1627–1630

```
1629 Записывает в SuppressAutoEvalSignature значение MakeTuple(MakeWeakObjectPtr(Sequence), InSequenceSignature)
```

<a id="sym-1091480"></a>

## FSequencer::CreateBinding

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 1632 · function

```
FGuid FSequencer::CreateBinding(UObject & InObject,const UE::Sequencer::FCreateBindingParams & InParams)
```

AST · строки 1632–1635

```
1634 Возвращает FSequencerUtilities::CreateBinding(AsShared(), InObject, InParams)
```

<a id="sym-1091481"></a>

## FSequencer::GetPlaybackContext

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 1637 · function

```
UObject * FSequencer::GetPlaybackContext() const
```

Возвращает результат CachedPlaybackContext.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1637–1640

```
1639 Возвращает CachedPlaybackContext.Get()
```

<a id="sym-1091482"></a>

## FSequencer::GetPlaybackClient

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 1642 · function

```
IMovieScenePlaybackClient * FSequencer::GetPlaybackClient()
```

AST · строки 1642–1649

```
1644 Если (UObject* Obj = CachedPlaybackClient.GetObject())
1646   Возвращает Cast<IMovieScenePlaybackClient>(Obj)
1648 Возвращает nullptr
```

<a id="sym-1091483"></a>

## FSequencer::GetEventContexts

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 1651 · function

```
TArray<UObject * > FSequencer::GetEventContexts() const
```

AST · строки 1651–1656

```
1653 Объявляет — TArray<UObject*> Temp;
1654 Вызывает CopyFromWeakArray(Temp, CachedEventContexts)
1655 Возвращает Temp
```

<a id="sym-1091484"></a>

## FSequencer::GetKeysFromSelection

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 1658 · function

```
void FSequencer::GetKeysFromSelection(TUniquePtr<FSequencerKeyCollection> & KeyCollection,float DuplicateThresholdSeconds)
```

AST · строки 1658–1687

```
1660 Объявляет — using namespace UE::Sequencer;
1662 Если (!KeyCollection.IsValid())
1664   Вызывает KeyCollection.Reset(new FSequencerKeyCollection)
1667 Объявляет — TArray<TSharedRef<FViewModel>> SelectedItems;
1668 Вызывает SelectedItems.Reserve(ViewModel->GetSelection()->Outliner.Num())
1669 Перебор — for (FViewModelPtr SelectedItem : ViewModel->GetSelection()->Outliner)
1671   Вызывает SelectedItems.Add(SelectedItem.AsModel().ToSharedRef())
1674 Объявляет — int64 TotalMaxSeconds = static_cast<int64>(TNumericLimits<int32>::Max() / GetFocusedTickResolution().AsDecimal());
1676 Объявляет — FFrameNumber ThresholdFrames = (DuplicateThresholdSeconds * GetFocusedTickResolution()).FloorToFrame();
1677 Если (ThresholdFrames.Value < -TotalMaxSeconds)
1679   Записывает в ThresholdFrames.Value значение TotalMaxSeconds
1681 Иначе
1681   Если (ThresholdFrames.Value > TotalMaxSeconds)
1683     Записывает в ThresholdFrames.Value значение TotalMaxSeconds
1686 Вызывает KeyCollection->Update(FSequencerKeyCollectionSignature::FromNodesRecursive(SelectedItems, ThresholdFrames))
```

<a id="sym-1091485"></a>

## FSequencer::GetKeyCollection

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 1689 · function

```
FSequencerKeyCollection * FSequencer::GetKeyCollection()
```

AST · строки 1689–1697

```
1691 Если (!SelectedKeyCollection.IsValid())
1693   Вызывает SelectedKeyCollection.Reset(new FSequencerKeyCollection)
1696 Возвращает SelectedKeyCollection.Get()
```

<a id="sym-1091486"></a>

## FSequencer::GetAllKeys

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 1699 · function

```
void FSequencer::GetAllKeys(TUniquePtr<FSequencerKeyCollection> & KeyCollection,float DuplicateThresholdSeconds) const
```

AST · строки 1699–1710

```
1701 Объявляет — using namespace UE::Sequencer;
1703 Если (!KeyCollection.IsValid())
1705   Вызывает KeyCollection.Reset(new FSequencerKeyCollection)
1708 Объявляет — const FFrameNumber ThresholdFrames = (DuplicateThresholdSeconds * GetFocusedTickResolution()).FloorToFrame();
1709 Вызывает KeyCollection->Update(FSequencerKeyCollectionSignature::FromNodesRecursive({NodeTree->GetRootNode()->AsShared()}, ThresholdFrames))
```

<a id="sym-1091487"></a>

## FSequencer::PopToSequenceInstance

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 1713 · function

```
void FSequencer::PopToSequenceInstance(FMovieSceneSequenceIDRef SequenceID)
```

AST · строки 1713–1764

```
1715 Если ( ActiveTemplateIDs.Num() > 1 )
1717   Вызывает OnPreNavigateToSequenceEvent.Broadcast()
1719   Вызывает TemplateIDBackwardStack.Push(ActiveTemplateIDs.Top())
1720   Вызывает TemplateIDForwardStack.Reset()
1722   Вызывает RemoveNodeGroupsCollectionChangedDelegate()
1724   Объявляет — const UMovieSceneSequence* PreviousFocusedSequence = GetFocusedMovieSceneSequence();
1727   Цикл с условием — while( SequenceID != ActiveTemplateIDs.Last() )
1729     Вызывает ActiveTemplateIDs.Pop()
1730     Вызывает ActiveTemplateStates.Pop()
1733   Вызывает check( ActiveTemplateIDs.Num() > 0 )
1734   Вызывает UpdateSubSequenceData()
1736   Вызывает ResetPerMovieSceneData()
1738   Если (SequenceID == MovieSceneSequenceID::Root)
1740     Вызывает SequencerWidget->ResetBreadcrumbs()
1742   Иначе
1744     Вызывает SequencerWidget->UpdateBreadcrumbs()
1747   Если (Settings->ShouldEvaluateSubSequencesInIsolation())
1749     Объявляет — UMovieSceneEntitySystemLinker* Linker = RootTemplateInstance.GetEntitySystemLinker();
1750     Вызывает RootTemplateInstance.FindInstance(MovieSceneSequenceID::Root)->OverrideRootSequence(ActiveTemplateIDs.Top())
1753   Вызывает UpdateSequencerCustomizations(PreviousFocusedSequence)
1755   Вызывает AddNodeGroupsCollectionChangedDelegate()
1757   Вызывает ScrubPositionParent.Reset()
1759   Вызывает OnActivateSequenceEvent.Broadcast(ActiveTemplateIDs.Top())
1761   Записывает в bNeedsEvaluate значение true
1762   Записывает в bGlobalMarkedFramesCached значение false
```

<a id="sym-1091488"></a>

## FSequencer::UpdateSubSequenceData

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 1766 · function

```
void FSequencer::UpdateSubSequenceData()
```

AST · строки 1766–1885

```
1768 Объявляет — using namespace UE::MovieScene;
1770 Записывает в SubSequenceRange значение TRange<FFrameNumber>::Empty()
1772 Объявляет — const FMovieSceneSequenceHierarchy* Hierarchy = CompiledDataManager->FindHierarchy(RootTemplateInstance.GetCompiledDataID());
1777 Объявляет — FMovieSceneSequenceTransform RootTransform = Hierarchy ? Hierarchy->GetRootTransform() : FMovieSceneSequenceTransform();
1777 Операция — ;
1778 Если (Hierarchy && Hierarchy->GetRootTransform().FindFirstWarpDomain() == ETimeWarpChannelDomain::PlayRate)
1780   Записывает в GlobalPlaybackWarpTransform значение Hierarchy->GetRootTransform()
1782 Иначе
1784   Записывает в GlobalPlaybackWarpTransform значение FMovieSceneSequenceTransform()
1788 Если (ActiveTemplateIDs.Num() <= 1)
1791   Вызывает CurrentTimeBreadcrumbs.Reset()
1794   Записывает в RootToUnwarpedLocalTransform значение RootToWarpedLocalTransform = LocalToWarpedLocalTransform = FMovieSceneSequenceTransform()
1796   Если (Hierarchy)
1798     Записывает в LocalToWarpedLocalTransform значение Hierarchy->GetRootTransform()
1800   Записывает в RootToWarpedLocalTransform значение LocalToWarpedLocalTransform
1801   Завершает вызов без значения
1804 Вызывает check(Hierarchy)
1806 Объявляет — const FMovieSceneSubSequenceData* SubSequenceData = Hierarchy->FindSubData(ActiveTemplateIDs.Top());
1808 Если (SubSequenceData)
1810   Записывает в SubSequenceRange значение SubSequenceData->PlayRange.Value
1812   Записывает в RootToUnwarpedLocalTransform значение SubSequenceData->RootToUnwarpedLocalTransform * RootTransform
1813   Записывает в RootToWarpedLocalTransform значение SubSequenceData->RootToSequenceTransform * RootTransform
1814   Записывает в LocalToWarpedLocalTransform значение SubSequenceData->LocalToWarpedLocalTransform
1816   Объявляет — const bool bIsScrubbing = GetPlaybackStatus() == EMovieScenePlayerStatus::Scrubbing;
1818   Объявляет — FFrameTime CurrentTime = GetGlobalTime().Time;
1820   Вызывает CurrentTimeBreadcrumbs.Reset()
1821   Вызывает RootToWarpedLocalTransform.TransformTime(CurrentTime, FTransformTimeParams().HarvestBreadcrumbs(CurrentTimeBreadcrumbs).IgnoreClamps())
1824   Объявляет — UMovieSceneSequence* SubSequence = SubSequenceData->GetSequence();
1825   Объявляет — TRange<FFrameNumber> PlaybackRange = SubSequence->GetMovieScene()->GetPlaybackRange();
1827   Объявляет — FMovieSceneInverseSequenceTransform LocalToRootTransform = RootToUnwarpedLocalTransform.Inverse();
1828   Объявляет — const int32 PlaybackSize = UE::MovieScene::DiscreteSize(PlaybackRange);
1830   Объявляет — TOptional<FFrameTime> PlayStart = LocalToRootTransform.TryTransformTime(PlaybackRange.GetLowerBoundValue(), CurrentTimeBreadcrumbs, EInverseEvaluateFlags::Backwards | EInverseEvaluateFlags::Cycle);
1831   Объявляет — TOptional<FFrameTime> PlayEnd = LocalToRootTransform.TryTransformTime(PlaybackRange.GetUpperBoundValue(), CurrentTimeBreadcrumbs, EInverseEvaluateFlags::Forwards | EInverseEvaluateFlags::Cycle);
1833   Объявляет — TRange<FFrameTime> ValidRange = TRange<FFrameTime>::All();
1834   Если (PlayStart)
1836     Вызывает ValidRange.SetLowerBound(TRangeBound<FFrameTime>::Inclusive(PlayStart.GetValue()))
1838   Если (PlayEnd)
1840     Вызывает ValidRange.SetUpperBound(TRangeBound<FFrameTime>::Inclusive(PlayEnd.GetValue()))
1843   Цикл — for (int32 Index = 0; Index < ActiveTemplateIDs.Num(); ++Index)
1845     Объявляет — FMovieSceneSequenceID SequenceID = ActiveTemplateIDs[Index];
1846     Объявляет — const FMovieSceneSubSequenceData* SubData = Hierarchy->FindSubData(SequenceID);
1847     Если (SubData)
1850       Если (!SubData->ParentPlayRange.Value.Contains(CurrentTime.FrameNumber))
1852         Объявляет — FFrameNumber Lower = DiscreteInclusiveLower(SubData->ParentPlayRange.Value);
1853         Объявляет — FFrameNumber Upper = DiscreteExclusiveUpper(SubData->ParentPlayRange.Value);
1855         Если (CurrentTime.FrameNumber < Lower)
1857           Записывает в CurrentTime значение FFrameTime(Lower)
1859         Иначе
1859           Если (CurrentTime.FrameNumber >= Upper)
1861             Записывает в CurrentTime значение FFrameTime(Upper - 1, FFrameTime::MaxSubframe)
1865       Записывает в CurrentTime значение SubData->OuterToInnerTransform.TransformTime(CurrentTime)
1868       Записывает в ValidRange значение TRange<FFrameTime>::Intersection(ValidRange, ConvertToFrameTimeRange(SubData->ParentPlayRange.Value))
1869       Если (ValidRange.IsEmpty())
1871         Выходит из ближайшего цикла или switch — break;
1874       Записывает в ValidRange значение SubData->OuterToInnerTransform.ComputeTraversedHull(ValidRange)
1878   Записывает в SubSequenceRange значение ConvertToDiscreteRange(ValidRange)
1880 Иначе
1883   Вызывает CurrentTimeBreadcrumbs.Reset()
```

<a id="sym-1091489"></a>

## FSequencer::UpdateSequencerCustomizations

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 1887 · function

```
void FSequencer::UpdateSequencerCustomizations(const UMovieSceneSequence * PreviousFocusedSequence)
```

AST · строки 1887–1912

```
1889 Объявляет — UMovieSceneSequence* FocusedSequence = GetFocusedMovieSceneSequence();
1890 Вызывает check(FocusedSequence != nullptr)
1891 Вызывает ViewModel->UpdateSequencerCustomizations(PreviousFocusedSequence)
1892 Объявляет — TArrayView<const FSequencerCustomizationInfo> CustomizationInfos = ViewModel->GetActiveCustomizationInfos();
1895 Вызывает SequencerWidget->ApplySequencerCustomizations(CustomizationInfos)
1898 Вызывает OnPaste.Reset()
1900 Перебор — for (const FSequencerCustomizationInfo& CustomizationInfo : CustomizationInfos)
1902   Если (CustomizationInfo.OnPaste.IsBound())
1904     Вызывает OnPaste.Add(CustomizationInfo.OnPaste)
1911 Вызывает RefreshSupportedCustomBindingTypes()
```

<a id="sym-1091490"></a>

## FSequencer::RerunConstructionScripts

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 1914 · function

```
void FSequencer::RerunConstructionScripts()
```

AST с фрагментами · строки 1914–1967

```
1916 Объявляет — TSet<TWeakObjectPtr<AActor> > BoundActors;
1918 Объявляет — FMovieSceneRootEvaluationTemplateInstance& RootTemplate = GetEvaluationTemplate();
1920 Объявляет — UMovieSceneSequence* Sequence = RootTemplate.GetSequence(MovieSceneSequenceID::Root);
1921 Если (!Sequence)
1923   Завершает вызов без значения
1926 Объявляет — TArray < TPair<FMovieSceneSequenceID, FGuid> > BoundGuids;
1928 Вызывает GetConstructionScriptActors(Sequence->GetMovieScene(), MovieSceneSequenceID::Root, BoundActors, BoundGuids)
1930 Объявляет — const FMovieSceneSequenceHierarchy* Hierarchy = CompiledDataManager->FindHierarchy(RootTemplateInstance.GetCompiledDataID());
1931 Если (Hierarchy)
1933   Объявляет — FMovieSceneEvaluationTreeRangeIterator Iter = Hierarchy->GetTree().IterateFromTime(PlayPosition.GetCurrentPosition().FrameNumber);
1935   Перебор — for (const FMovieSceneSubSequenceTreeEntry& Entry : Hierarchy->GetTree().GetAllData(Iter.Node()))
1937     Объявляет — UMovieSceneSequence* SubSequence = Hierarchy->FindSubSequence(Entry.SequenceID);
1938     Если (SubSequence)
1940       Вызывает GetConstructionScriptActors(SubSequence->GetMovieScene(), Entry.SequenceID, BoundActors, BoundGuids)
1945 Перебор — for (TWeakObjectPtr<AActor> BoundActor : BoundActors)
1947   Объявляет — AActor* Actor = BoundActor.Get();
1948   Если (!Actor)
1950     Переходит к следующей итерации — continue;
1953   Если (!Actor->GetWorld())
1955     Переходит к следующей итерации — continue;
1958   Вызывает Actor->RerunConstructionScripts()
1961 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1966 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1091491"></a>

## FSequencer::GetConstructionScriptActors

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 1969 · function

```
void FSequencer::GetConstructionScriptActors(UMovieScene * MovieScene,FMovieSceneSequenceIDRef SequenceID,TSet<TWeakObjectPtr<AActor>> & BoundActors,TArray<TPair<FMovieSceneSequenceID,FGuid>> & BoundGuids)
```

AST · строки 1969–2045

```
1971 Объявляет — auto ShouldRerunConstructionScriptsForClass = [](UClass* Class) { // If any blueprints in the class hierarchy are marked as bRunConstructionScriptInSequencer, we need to rerun them while (Class) { UBlueprint* Blueprint = Cast<UBlueprint>(Class->ClassGeneratedBy); if (!Blueprint) { // As soon as we find a non BP class, we can't re-run construction scripts any more return false; } else if (Blueprint->bRunConstructionScriptInSequencer) { return true; } Class = Class->GetSuperClass(); } return false; };
1992 Цикл — for (int32 Index = 0; Index < MovieScene->GetPossessableCount(); ++Index)
1994   Объявляет — FGuid ThisGuid = MovieScene->GetPossessable(Index).GetGuid();
1996   Объявляет — FMovieSceneBinding* MovieSceneBinding = MovieScene->FindBinding(ThisGuid);
1997   Если (MovieSceneBinding)
1999     Если (UMovieSceneMuteSoloDecoration* MuteSoloDecoration = MovieSceneBinding->FindDecoration<UMovieSceneMuteSoloDecoration>())
2001       Если (MuteSoloDecoration->IsMuted())
2003         Переходит к следующей итерации — continue;
2008   Перебор — for (TWeakObjectPtr<> WeakObject : FindBoundObjects(ThisGuid, SequenceID))
2010     Объявляет — AActor* Actor = Cast<AActor>(WeakObject.Get());
2011     Если (Actor && ShouldRerunConstructionScriptsForClass(Actor->GetClass()))
2013       Вызывает BoundActors.Add(Actor)
2014       Вызывает BoundGuids.Add(TPair<FMovieSceneSequenceID, FGuid>(SequenceID, ThisGuid))
2019 Цикл — for (int32 Index = 0; Index < MovieScene->GetSpawnableCount(); ++Index)
2021   Объявляет — FGuid ThisGuid = MovieScene->GetSpawnable(Index).GetGuid();
2023   Объявляет — FMovieSceneBinding* MovieSceneBinding = MovieScene->FindBinding(ThisGuid);
2024   Если (MovieSceneBinding)
2026     Если (UMovieSceneMuteSoloDecoration* MuteSoloDecoration = MovieSceneBinding->FindDecoration<UMovieSceneMuteSoloDecoration>())
2028       Если (MuteSoloDecoration->IsMuted())
2030         Переходит к следующей итерации — continue;
2035   Перебор — for (TWeakObjectPtr<> WeakObject : FindBoundObjects(ThisGuid, SequenceID))
2037     Объявляет — AActor* Actor = Cast<AActor>(WeakObject.Get());
2038     Если (Actor && ShouldRerunConstructionScriptsForClass(Actor->GetClass()))
2040       Вызывает BoundActors.Add(Actor)
2041       Вызывает BoundGuids.Add(TPair<FMovieSceneSequenceID, FGuid>(SequenceID, ThisGuid))
```

<a id="sym-1091492"></a>

## FSequencer::GetConstructionScriptActors::__anon4dfadc5b0d02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 1972 · function

```
FSequencer::GetConstructionScriptActors::__anon4dfadc5b0d02(UClass* Class)
```

Лямбда AST · строки 1972–1990

```
1971 Захват лямбды — []
1974 Цикл с условием — while (Class)
1976   Объявляет — UBlueprint* Blueprint = Cast<UBlueprint>(Class->ClassGeneratedBy);
1977   Если (!Blueprint)
1980     Возвращает false
1982   Иначе
1982     Если (Blueprint->bRunConstructionScriptInSequencer)
1984       Возвращает true
1987   Записывает в Class значение Class->GetSuperClass()
1989 Возвращает false
```

<a id="sym-1091493"></a>

## FSequencer::DeleteSections

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 2047 · function

```
void FSequencer::DeleteSections(const TSet<UMovieSceneSection * > & Sections)
```

AST · строки 2047–2121

```
2049 Если (IsReadOnly())
2051   Вызывает FSequencerUtilities::ShowReadOnlyError()
2052   Завершает вызов без значения
2055 Объявляет — UMovieScene* MovieScene = GetFocusedMovieSceneSequence()->GetMovieScene();
2056 Объявляет — bool bAnythingRemoved = false;
2058 Объявляет — FScopedTransaction DeleteSectionTransaction( NSLOCTEXT("Sequencer", "DeleteSection_Transaction", "Delete Section") );
2060 Перебор — for (UMovieSceneSection* Section : Sections)
2062   Если (!Section || Section->IsLocked())
2064     Переходит к следующей итерации — continue;
2068   Объявляет — TSharedPtr<UE::Sequencer::FSectionModel> SectionModel = GetNodeTree()->GetSectionModel(Section);
2069   Если (SectionModel && SectionModel->GetSectionInterface() && !SectionModel->GetSectionInterface()->IsDeletable())
2071     Переходит к следующей итерации — continue;
2074   Объявляет — UObject* SectionOuter = Section->GetOuter();
2077   Если (IMovieSceneSectionProviderDecoration* SectionProvider = Cast<IMovieSceneSectionProviderDecoration>(SectionOuter))
2080     Объявляет — UMovieSceneDecorationContainerObject* Container = Cast<UMovieSceneDecorationContainerObject>(SectionOuter->GetOuter());
2081     Если (Container)
2083       Вызывает Container->SetFlags(RF_Transactional)
2084       Вызывает Container->Modify()
2085       Если (SectionProvider->SupportsMultipleSections() && SectionProvider->GetSections().Num() > 1)
2087         Вызывает SectionOuter->SetFlags(RF_Transactional)
2088         Вызывает SectionOuter->Modify()
2089         Вызывает SectionProvider->RemoveSection(*Section)
2090         Если (UMovieSceneTrack* OuterTrack = Section->GetTypedOuter<UMovieSceneTrack>())
2092           Вызывает OuterTrack->Modify()
2093           Вызывает OuterTrack->UpdateEasing()
2096       Иначе
2098         Вызывает Container->RemoveDecoration(SectionOuter->GetClass())
2100       Записывает в bAnythingRemoved значение true
2103   Иначе
2103     Если (UMovieSceneTrack* Track = Cast<UMovieSceneTrack>(SectionOuter))
2106       Вызывает Track->SetFlags(RF_Transactional)
2107       Вызывает Track->Modify()
2108       Вызывает Track->RemoveSection(*Section)
2109       Вызывает Track->UpdateEasing()
2110       Записывает в bAnythingRemoved значение true
2114 Если (bAnythingRemoved)
2117   Вызывает NotifyMovieSceneDataChanged( EMovieSceneDataChangeType::MovieSceneStructureItemRemoved )
2120 Вызывает ViewModel->GetSelection()->TrackArea.Empty()
```

<a id="sym-1091494"></a>

## FSequencer::DeleteSelectedKeys

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 2124 · function

```
void FSequencer::DeleteSelectedKeys()
```

AST · строки 2124–2196

```
2126 Объявляет — using namespace UE::Sequencer;
2127 Объявляет — const bool bUseParallel = true;
2129 Объявляет — FScopedTransaction DeleteKeysTransaction( NSLOCTEXT("Sequencer", "DeleteSelectedKeys_Transaction", "Delete Selected Keys") );
2130 Объявляет — bool bAnythingRemoved = false;
2132 Объявляет — FSelectedKeysByChannel KeysByChannel(ViewModel->GetSelection()->KeySelection);
2133 Объявляет — TSet<UObject*> ModifiedObjects;
2134 Перебор — for (const FSelectedChannelInfo& ChannelInfo : KeysByChannel.SelectedChannels)
2136   Если (ChannelInfo.OwningSection->IsReadOnly() || ChannelInfo.KeyHandles.Num() == 0)
2138     Переходит к следующей итерации — continue;
2141   Объявляет — UObject* Owner = nullptr;
2142   Объявляет — const FMovieSceneChannelMetaData* ChannelMetaData = ChannelInfo.Channel.GetMetaData();
2143   Если (ChannelMetaData)
2145     Записывает в Owner значение ChannelMetaData->WeakOwningObject.Get()
2147   Если (!Owner)
2149     Записывает в Owner значение ChannelInfo.OwningSection
2152   Если (!ModifiedObjects.Contains(Owner))
2154     Вызывает Owner->Modify()
2155     Вызывает ModifiedObjects.Add(Owner)
2156     Записывает в bAnythingRemoved значение true
2160 Вызывает ParallelFor(KeysByChannel.SelectedChannels.Num(), [this, &KeysByChannel](int32 Index) { const FSelectedChannelInfo& ChannelInfo = KeysByChannel.SelectedChannels[Index]; if (ChannelInfo.OwningSection->IsReadOnly()) { return; } if (ChannelInfo.KeyHandles.Num() == 0) { return; } TSharedPtr<FChannelModel> Channel = ViewModel->GetSelection()->KeySelection.GetModelForKey(ChannelInfo.KeyHandles[0]); if (!Channel) { return; } TSharedPtr<IKeyArea> KeyArea = Channel->GetKeyArea(); if (!KeyArea) { return; } KeyArea->DeleteKeys(ChannelInfo.KeyHandles, GetLocalTime().Time.FloorToFrame()); },bUseParallel ? EParallelForFlags::None : EParallelForFlags::ForceSingleThread)
2190 Если (bAnythingRemoved)
2192   Вызывает NotifyMovieSceneDataChanged( EMovieSceneDataChangeType::TrackValueChanged )
2194   Вызывает ViewModel->GetSelection()->KeySelection.Empty()
```

<a id="sym-1091495"></a>

## FSequencer::DeleteSelectedKeys::__anon4dfadc5b0e02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 2161 · function

```
FSequencer::DeleteSelectedKeys::__anon4dfadc5b0e02(int32 Index)
```

Лямбда AST · строки 2161–2188

```
2160 Захват лямбды — [this, &KeysByChannel]
2162 Объявляет — const FSelectedChannelInfo& ChannelInfo = KeysByChannel.SelectedChannels[Index];
2164 Если (ChannelInfo.OwningSection->IsReadOnly())
2166   Завершает вызов без значения
2169 Если (ChannelInfo.KeyHandles.Num() == 0)
2171   Завершает вызов без значения
2174 Объявляет — TSharedPtr<FChannelModel> Channel = ViewModel->GetSelection()->KeySelection.GetModelForKey(ChannelInfo.KeyHandles[0]);
2175 Если (!Channel)
2177   Завершает вызов без значения
2180 Объявляет — TSharedPtr<IKeyArea> KeyArea = Channel->GetKeyArea();
2181 Если (!KeyArea)
2183   Завершает вызов без значения
2186 Вызывает KeyArea->DeleteKeys(ChannelInfo.KeyHandles, GetLocalTime().Time.FloorToFrame())
```

<a id="sym-1091496"></a>

## FSequencer::SetInterpTangentMode

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 2199 · function

```
void FSequencer::SetInterpTangentMode(ERichCurveInterpMode InterpMode,ERichCurveTangentMode TangentMode)
```

AST · строки 2199–2280

```
2201 Если (ViewModel->GetSelection()->KeySelection.Num() == 0)
2203   Завершает вызов без значения
2206 Объявляет — FScopedTransaction SetInterpTangentModeTransaction(NSLOCTEXT("Sequencer", "SetInterpTangentMode_Transaction", "Set Interpolation and Tangent Mode"));
2207 Объявляет — bool bAnythingChanged = false;
2209 Объявляет — FSelectedKeysByChannel KeysByChannel(ViewModel->GetSelection()->KeySelection);
2210 Объявляет — TSet<UMovieSceneSection*> ModifiedSections;
2212 Объявляет — const FName FloatChannelTypeName = FMovieSceneFloatChannel::StaticStruct()->GetFName();
2213 Объявляет — const FName DoubleChannelTypeName = FMovieSceneDoubleChannel::StaticStruct()->GetFName();
2216 Перебор — for (const FSelectedChannelInfo& ChannelInfo : KeysByChannel.SelectedChannels)
2218   Объявляет — FMovieSceneChannel* ChannelPtr = ChannelInfo.Channel.Get();
2219   Если (!ChannelPtr)
2221     Переходит к следующей итерации — continue;
2224   Объявляет — const FName ChannelTypeName = ChannelInfo.Channel.GetChannelTypeName();
2225   Если (ChannelTypeName == FloatChannelTypeName || ChannelTypeName == DoubleChannelTypeName)
2227     Если (!ModifiedSections.Contains(ChannelInfo.OwningSection))
2229       Вызывает ChannelInfo.OwningSection->Modify()
2230       Вызывает ModifiedSections.Add(ChannelInfo.OwningSection)
2233     Если (ChannelTypeName == FloatChannelTypeName)
2235       Объявляет — FMovieSceneFloatChannel* Channel = static_cast<FMovieSceneFloatChannel*>(ChannelPtr);
2236       Объявляет — TMovieSceneChannelData<FMovieSceneFloatValue> ChannelData = Channel->GetData();
2238       Объявляет — TArrayView<FMovieSceneFloatValue> Values = ChannelData.GetValues();
2240       Перебор — for (FKeyHandle Handle : ChannelInfo.KeyHandles)
2242         Объявляет — const int32 KeyIndex = ChannelData.GetIndex(Handle);
2243         Если (KeyIndex != INDEX_NONE)
2245           Записывает в Values[KeyIndex].InterpMode значение InterpMode
2246           Записывает в Values[KeyIndex].TangentMode значение TangentMode
2247           Записывает в bAnythingChanged значение true
2251       Вызывает Channel->AutoSetTangents()
2253     Иначе
2253       Если (ChannelTypeName == DoubleChannelTypeName)
2255         Объявляет — FMovieSceneDoubleChannel* Channel = static_cast<FMovieSceneDoubleChannel*>(ChannelPtr);
2256         Объявляет — TMovieSceneChannelData<FMovieSceneDoubleValue> ChannelData = Channel->GetData();
2258         Объявляет — TArrayView<FMovieSceneDoubleValue> Values = ChannelData.GetValues();
2260         Перебор — for (FKeyHandle Handle : ChannelInfo.KeyHandles)
2262           Объявляет — const int32 KeyIndex = ChannelData.GetIndex(Handle);
2263           Если (KeyIndex != INDEX_NONE)
2265             Записывает в Values[KeyIndex].InterpMode значение InterpMode
2266             Записывает в Values[KeyIndex].TangentMode значение TangentMode
2267             Записывает в bAnythingChanged значение true
2271         Вызывает Channel->AutoSetTangents()
2276 Если (bAnythingChanged)
2278   Вызывает NotifyMovieSceneDataChanged( EMovieSceneDataChangeType::TrackValueChanged )
```

<a id="sym-1091497"></a>

## FSequencer::ToggleInterpTangentWeightMode

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 2282 · function

```
void FSequencer::ToggleInterpTangentWeightMode()
```

AST · строки 2282–2412

```
2285 Если (ViewModel->GetSelection()->KeySelection.Num() == 0)
2287   Завершает вызов без значения
2290 Объявляет — FScopedTransaction SetInterpTangentWeightModeTransaction(NSLOCTEXT("Sequencer", "ToggleInterpTangentWeightMode_Transaction", "Toggle Tangent Weight Mode"));
2291 Объявляет — bool bAnythingChanged = false;
2293 Объявляет — FSelectedKeysByChannel KeysByChannel(ViewModel->GetSelection()->KeySelection);
2294 Объявляет — TSet<UMovieSceneSection*> ModifiedSections;
2296 Объявляет — const FName FloatChannelTypeName = FMovieSceneFloatChannel::StaticStruct()->GetFName();
2297 Объявляет — const FName DoubleChannelTypeName = FMovieSceneDoubleChannel::StaticStruct()->GetFName();
2300 Объявляет — ERichCurveTangentWeightMode WeightModeToApply = RCTWM_WeightedNone;
2303 Перебор — for (const FSelectedChannelInfo& ChannelInfo : KeysByChannel.SelectedChannels)
2305   Объявляет — FMovieSceneChannel* ChannelPtr = ChannelInfo.Channel.Get();
2306   Если (!ChannelPtr)
2308     Переходит к следующей итерации — continue;
2311   Если (ChannelInfo.Channel.GetChannelTypeName() == FloatChannelTypeName)
2313     Объявляет — FMovieSceneFloatChannel* Channel = static_cast<FMovieSceneFloatChannel*>(ChannelPtr);
2314     Объявляет — TMovieSceneChannelData<FMovieSceneFloatValue> ChannelData = Channel->GetData();
2316     Объявляет — TArrayView<FMovieSceneFloatValue> Values = ChannelData.GetValues();
2318     Перебор — for (FKeyHandle Handle : ChannelInfo.KeyHandles)
2320       Объявляет — const int32 KeyIndex = ChannelData.GetIndex(Handle);
2321       Если (KeyIndex != INDEX_NONE && Values[KeyIndex].InterpMode == RCIM_Cubic && Values[KeyIndex].Tangent.TangentWeightMode == RCTWM_WeightedNone)
2323         Записывает в WeightModeToApply значение RCTWM_WeightedBoth
2324         Переходит к метке — goto assign_weights;
2328   Иначе
2328     Если (ChannelInfo.Channel.GetChannelTypeName() == DoubleChannelTypeName)
2330       Объявляет — FMovieSceneDoubleChannel* Channel = static_cast<FMovieSceneDoubleChannel*>(ChannelPtr);
2331       Объявляет — TMovieSceneChannelData<FMovieSceneDoubleValue> ChannelData = Channel->GetData();
2333       Объявляет — TArrayView<FMovieSceneDoubleValue> Values = ChannelData.GetValues();
2335       Перебор — for (FKeyHandle Handle : ChannelInfo.KeyHandles)
2337         Объявляет — const int32 KeyIndex = ChannelData.GetIndex(Handle);
2338         Если (KeyIndex != INDEX_NONE && Values[KeyIndex].InterpMode == RCIM_Cubic && Values[KeyIndex].Tangent.TangentWeightMode == RCTWM_WeightedNone)
2340           Записывает в WeightModeToApply значение RCTWM_WeightedBoth
2341           Переходит к метке — goto assign_weights;
2347 Операция — assign_weights: // Assign the new weight mode for all cubic keys for (const FSelectedChannelInfo& ChannelInfo : KeysByChannel.SelectedChannels) { FMovieSceneChannel* ChannelPtr = ChannelInfo.Channel.Get(); if (!ChannelPtr) { continue; } const FName ChannelTypeName = ChannelInfo.Channel.GetChannelTypeName(); if (ChannelTypeName == FloatChannelTypeName || ChannelTypeName == DoubleChannelTypeName) { if (!ModifiedSections.Contains(ChannelInfo.OwningSection)) { ChannelInfo.OwningSection->Modify(); ModifiedSections.Add(ChannelInfo.OwningSection); } if (ChannelTypeName == FloatChannelTypeName) { FMovieSceneFloatChannel* Channel = static_cast<FMovieSceneFloatChannel*>(ChannelPtr); TMovieSceneChannelData<FMovieSceneFloatValue> ChannelData = Channel->GetData(); TArrayView<FMovieSceneFloatValue> Values = ChannelData.GetValues(); for (FKeyHandle Handle : ChannelInfo.KeyHandles) { const int32 KeyIndex = ChannelData.GetIndex(Handle); if (KeyIndex != INDEX_NONE && Values[KeyIndex].InterpMode == RCIM_Cubic) { Values[KeyIndex].Tangent.TangentWeightMode = WeightModeToApply; bAnythingChanged = true; } } Channel->AutoSetTangents(); } else if (ChannelTypeName == DoubleChannelTypeName) { FMovieSceneDoubleChannel* Channel = static_cast<FMovieSceneDoubleChannel*>(ChannelPtr); TMovieSceneChannelData<FMovieSceneDoubleValue> ChannelData = Channel->GetData(); TArrayView<FMovieSceneDoubleValue> Values = ChannelData.GetValues(); for (FKeyHandle Handle : ChannelInfo.KeyHandles) { const int32 KeyIndex = ChannelData.GetIndex(Handle); if (KeyIndex != INDEX_NONE && Values[KeyIndex].InterpMode == RCIM_Cubic) { Values[KeyIndex].Tangent.TangentWeightMode = WeightModeToApply; bAnythingChanged = true; } } Channel->AutoSetTangents(); } } }
2408 Если (bAnythingChanged)
2410   Вызывает NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
```

<a id="sym-1091498"></a>

## FSequencer::SnapToFrame

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 2414 · function

```
void FSequencer::SnapToFrame()
```

AST · строки 2414–2461

```
2416 Объявляет — FScopedTransaction SnapToFrameTransaction(NSLOCTEXT("Sequencer", "SnapToFrame_Transaction", "Snap Selected Keys to Frame"));
2417 Объявляет — bool bAnythingChanged = false;
2419 Объявляет — FSelectedKeysByChannel KeysByChannel(ViewModel->GetSelection()->KeySelection);
2420 Объявляет — TSet<UMovieSceneSection*> ModifiedSections;
2422 Объявляет — TArray<FFrameNumber> KeyTimesScratch;
2423 Перебор — for (const FSelectedChannelInfo& ChannelInfo : KeysByChannel.SelectedChannels)
2425   Объявляет — FMovieSceneChannel* Channel = ChannelInfo.Channel.Get();
2426   Если (Channel)
2428     Если (!ModifiedSections.Contains(ChannelInfo.OwningSection))
2430       Вызывает ChannelInfo.OwningSection->Modify()
2431       Вызывает ModifiedSections.Add(ChannelInfo.OwningSection)
2434     Объявляет — const int32 NumKeys = ChannelInfo.KeyHandles.Num();
2435     Вызывает KeyTimesScratch.Reset(NumKeys)
2436     Вызывает KeyTimesScratch.SetNum(NumKeys)
2438     Вызывает Channel->GetKeyTimes(ChannelInfo.KeyHandles, KeyTimesScratch)
2440     Объявляет — FFrameRate TickResolution = GetFocusedTickResolution();
2441     Объявляет — FFrameRate DisplayRate = GetFocusedDisplayRate();
2443     Перебор — for (FFrameNumber& Time : KeyTimesScratch)
2446       Объявляет — FFrameNumber PlayFrame = FFrameRate::TransformTime(Time, TickResolution, DisplayRate).RoundToFrame();
2447       Объявляет — FFrameNumber SnappedFrame = FFrameRate::TransformTime(PlayFrame, DisplayRate, TickResolution).RoundToFrame();
2449       Записывает в Time значение SnappedFrame
2452     Вызывает Channel->SetKeyTimes(ChannelInfo.KeyHandles, KeyTimesScratch)
2453     Записывает в bAnythingChanged значение true
2457 Если (bAnythingChanged)
2459   Вызывает NotifyMovieSceneDataChanged( EMovieSceneDataChangeType::TrackValueChanged )
```

<a id="sym-1091499"></a>

## FSequencer::CanSnapToFrame

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 2464 · function

```
bool FSequencer::CanSnapToFrame() const
```

AST · строки 2464–2469

```
2466 Объявляет — const bool bKeysSelected = ViewModel->GetSelection()->KeySelection.Num() > 0;
2468 Возвращает bKeysSelected
```

<a id="sym-1091500"></a>

## FSequencer::TransformSelection

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 2471 · function

```
void FSequencer::TransformSelection(FFrameTime InDeltaTime,float InScale)
```

AST · строки 2471–2527

```
2473 Объявляет — using namespace UE::Sequencer;
2475 Если (!ViewModel.IsValid())
2477   Завершает вызов без значения
2480 Объявляет — const TViewModelPtr<FSequenceModel> RootSequenceModel = ViewModel->GetRootSequenceModel();
2481 Если (!RootSequenceModel.IsValid())
2483   Завершает вызов без значения
2486 Объявляет — TSet<FSequencerSelectedKey> SelectedKeys;
2487 Вызывает FSequencerSelectedKey::AppendKeySelection(SelectedKeys, GetSelection().KeySelection)
2489 Объявляет — TSet<TSharedPtr<FChannelModel>> AllChannels;
2490 Вызывает SequencerHelpers::GetAllChannels(RootSequenceModel, AllChannels)
2492 Объявляет — TSet<TWeakViewModelPtr<FChannelModel>> WeakChannels;
2493 Перебор — for (const TSharedPtr<FChannelModel>& Channel : AllChannels)
2495   Если (Channel.IsValid())
2497     Вызывает WeakChannels.Add(TWeakViewModelPtr<FChannelModel>(Channel))
2501 Объявляет — const TSet<int32> SelectedMarkedFrames = GetSelection().MarkedFrames.GetSelected();
2502 Объявляет — const TSet<UMovieSceneSection*> SelectedSections = GetSelection().GetSelectedSections();
2503 Если (SelectedMarkedFrames.IsEmpty() && SelectedSections.IsEmpty())
2505   Вызывает KeyHelperUtils::TransformSelectedOrRelativeKeys(*this, WeakChannels, SelectedKeys, InDeltaTime, InScale)
2506   Завершает вызов без значения
2509 Объявляет — const FScopedTransaction Transaction(LOCTEXT("TransformSelection_Transaction", "Transform Selection"));
2511 Цикл — for (TSet<FSequencerSelectedKey>::TIterator It = SelectedKeys.CreateIterator(); It; ++It)
2513   Если (SelectedSections.Contains(It->Section))
2515     Вызывает It.RemoveCurrent()
2519 Объявляет — const bool bSectionsChanged = KeyHelperUtils::TransformSectionSelection(*this, SelectedSections, InDeltaTime, InScale, false);
2520 Объявляет — const bool bKeysChanged = KeyHelperUtils::TransformKeySelection(*this, SelectedKeys, InDeltaTime, InScale, false);
2521 Объявляет — const bool bMarksChanged = KeyHelperUtils::TransformMarkedFrameSelection(*this, SelectedMarkedFrames, InDeltaTime, InScale);
2523 Если (bMarksChanged && !bKeysChanged && !bSectionsChanged)
2525   Вызывает NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
```

<a id="sym-1091501"></a>

## FSequencer::TranslateSelection

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 2529 · function

```
void FSequencer::TranslateSelection(bool bTranslateLeft)
```

AST · строки 2529–2540

```
2531 Если (IsReadOnly())
2533   Вызывает FSequencerUtilities::ShowReadOnlyError()
2534   Завершает вызов без значения
2537 Объявляет — int32 Shift = bTranslateLeft ? -1 : 1;
2538 Объявляет — FFrameTime Delta = FQualifiedFrameTime(Shift, GetFocusedDisplayRate()).ConvertTo(GetFocusedTickResolution());
2539 Вызывает TransformSelection(Delta, 1.f)
```

<a id="sym-1091502"></a>

## FSequencer::StretchTime

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 2542 · function

```
void FSequencer::StretchTime(FFrameTime InDeltaTime)
```

AST · строки 2542–2581

```
2545 Объявляет — UMovieScene* FocusedMovieScene = GetFocusedMovieSceneSequence()->GetMovieScene();
2546 Если (!FocusedMovieScene)
2548   Завершает вызов без значения
2551 Если (FocusedMovieScene->IsReadOnly())
2553   Вызывает FSequencerUtilities::ShowReadOnlyError()
2554   Завершает вызов без значения
2557 Объявляет — FScopedTransaction StretchTimeTransaction(NSLOCTEXT("Sequencer", "StretchTime", "Stretch Time"));
2559 Объявляет — TRange<FFrameNumber> CachedSelectionRange = GetSelectionRange();
2561 Объявляет — TRange<FFrameNumber> SelectionRange;
2563 Если (InDeltaTime > 0)
2565   Вызывает SelectionRange.SetLowerBound(GetLocalTime().Time.FrameNumber+1)
2566   Вызывает SelectionRange.SetUpperBound(TRangeBound<FFrameNumber>::Open())
2568 Иначе
2570   Вызывает SelectionRange.SetUpperBound(GetLocalTime().Time.FrameNumber-1)
2571   Вызывает SelectionRange.SetLowerBound(TRangeBound<FFrameNumber>::Open())
2574 Вызывает FocusedMovieScene->SetSelectionRange(SelectionRange)
2575 Вызывает SelectInSelectionRange(true, true, true)
2576 Вызывает TransformSelection(InDeltaTime, 1.f)
2579 Вызывает FocusedMovieScene->SetSelectionRange(CachedSelectionRange)
2580 Вызывает ViewModel->GetSelection()->Empty()
```

<a id="sym-1091503"></a>

## FSequencer::ShrinkTime

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 2583 · function

```
void FSequencer::ShrinkTime(FFrameTime InDeltaTime)
```

AST · строки 2583–2667

```
2585 Объявляет — using namespace UE::Sequencer;
2588 Объявляет — UMovieScene* FocusedMovieScene = GetFocusedMovieSceneSequence()->GetMovieScene();
2589 Если (!FocusedMovieScene)
2591   Завершает вызов без значения
2594 Если (FocusedMovieScene->IsReadOnly())
2596   Вызывает FSequencerUtilities::ShowReadOnlyError()
2597   Завершает вызов без значения
2600 Объявляет — FScopedTransaction StretchTimeTransaction(NSLOCTEXT("Sequencer", "ShrinkTime", "Shrink Time"));
2602 Объявляет — TRange<FFrameNumber> CachedSelectionRange = GetSelectionRange();
2606 Объявляет — TRange<FFrameNumber> CheckRange;
2608 Если (InDeltaTime > 0)
2610   Вызывает CheckRange.SetLowerBound(GetLocalTime().Time.FrameNumber + 1)
2611   Вызывает CheckRange.SetUpperBound(GetLocalTime().Time.FrameNumber + InDeltaTime.FrameNumber)
2613 Иначе
2615   Вызывает CheckRange.SetUpperBound(GetLocalTime().Time.FrameNumber - InDeltaTime.FrameNumber)
2616   Вызывает CheckRange.SetLowerBound(GetLocalTime().Time.FrameNumber - 1)
2619 Вызывает FocusedMovieScene->SetSelectionRange(CheckRange)
2620 Вызывает SelectInSelectionRange(true, true, true)
2622 Объявляет — TSharedPtr<FSequencerSelection> Selection = ViewModel->GetSelection();
2623 Если (Selection->KeySelection.Num() > 0)
2625   Объявляет — FNotificationInfo Info(FText::Format(NSLOCTEXT("Sequencer", "ShrinkTimeFailedKeys", "Shrink failed. There are {0} keys in between"), Selection->KeySelection.Num()));
2626   Записывает в Info.ExpireDuration значение 5.0f
2627   Вызывает FSlateNotificationManager::Get().AddNotification(Info)->SetCompletionState(SNotificationItem::CS_Fail)
2630   Вызывает FocusedMovieScene->SetSelectionRange(CachedSelectionRange)
2631   Вызывает Selection->Empty()
2632   Завершает вызов без значения
2635 Если (Selection->GetSelectedSections().Num() > 0)
2637   Объявляет — FNotificationInfo Info(FText::Format(NSLOCTEXT("Sequencer", "ShrinkTimeFailedSections", "Shrink failed. There are {0} sections in between"), Selection->GetSelectedSections().Num()));
2638   Записывает в Info.ExpireDuration значение 5.0f
2639   Вызывает FSlateNotificationManager::Get().AddNotification(Info)->SetCompletionState(SNotificationItem::CS_Fail)
2642   Вызывает FocusedMovieScene->SetSelectionRange(CachedSelectionRange)
2643   Вызывает Selection->Empty()
2644   Завершает вызов без значения
2647 Объявляет — TRange<FFrameNumber> SelectionRange;
2649 Если (InDeltaTime > 0)
2651   Вызывает SelectionRange.SetLowerBound(GetLocalTime().Time.FrameNumber + 1)
2652   Вызывает SelectionRange.SetUpperBound(TRangeBound<FFrameNumber>::Open())
2654 Иначе
2656   Вызывает SelectionRange.SetUpperBound(GetLocalTime().Time.FrameNumber - 1)
2657   Вызывает SelectionRange.SetLowerBound(TRangeBound<FFrameNumber>::Open())
2660 Вызывает FocusedMovieScene->SetSelectionRange(SelectionRange)
2661 Вызывает SelectInSelectionRange(true, true, true)
2662 Вызывает TransformSelection(-InDeltaTime, 1.f)
2665 Вызывает FocusedMovieScene->SetSelectionRange(CachedSelectionRange)
2666 Вызывает Selection->Empty()
```

<a id="sym-1091504"></a>

## FSequencer::GetSimpleViewTimeline

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 2669 · function

```
TSharedPtr<UE::Sequencer::SimpleView::FSimpleViewTimeline> FSequencer::GetSimpleViewTimeline() const
```

AST · строки 2669–2672

```
2671 Возвращает SequencerWidget.IsValid() ? SequencerWidget->GetSimpleViewTimeline() : nullptr
```

<a id="sym-1091505"></a>

## FSequencer::CanAddTransformKeysForSelectedObjects

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 2674 · function

```
bool FSequencer::CanAddTransformKeysForSelectedObjects(const EMovieSceneTransformChannel InChannel) const
```

AST · строки 2674–2683

```
2676 Объявляет — const TSharedPtr<UE::Sequencer::SimpleView::FSimpleViewTimeline> Timeline = GetSimpleViewTimeline();
2677 Если (Timeline.IsValid() && Timeline->IsInSimpleView())
2679   Возвращает Timeline->CanExecuteTransformKeyCommand(InChannel)
2682 Возвращает CanAddTransformKeysForSelectedObjectsInternal(InChannel)
```

<a id="sym-1091506"></a>

## FSequencer::CanAddTransformKeysForSelectedObjectsInternal

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 2685 · function

```
bool FSequencer::CanAddTransformKeysForSelectedObjectsInternal(const EMovieSceneTransformChannel InChannel) const
```

AST · строки 2685–2696

```
2687 Цикл — for (int32 i = 0; i < TrackEditors.Num(); ++i)
2689   Если (TrackEditors[i]->HasTransformKeyBindings() && TrackEditors[i]->CanAddTransformKeysForSelectedObjects())
2691     Возвращает true
2695 Возвращает false
```

<a id="sym-1091507"></a>

## FSequencer::CanDeleteTransformKeysForSelectedObjects

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 2698 · function

```
bool FSequencer::CanDeleteTransformKeysForSelectedObjects(const EMovieSceneTransformChannel InChannel) const
```

AST · строки 2698–2704

```
2700 Объявляет — const TSharedPtr<UE::Sequencer::SimpleView::FSimpleViewTimeline> Timeline = GetSimpleViewTimeline();
2701 Возвращает (Timeline.IsValid() && Timeline->IsInSimpleView()) ? Timeline->CanExecuteDeleteTransformKeyCommand(InChannel) : CanAddTransformKeysForSelectedObjects(InChannel)
```

<a id="sym-1091508"></a>

## FSequencer::OnAddTransformKeysForSelectedObjects

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 2706 · function

```
void FSequencer::OnAddTransformKeysForSelectedObjects(const EMovieSceneTransformChannel InChannel)
```

AST · строки 2706–2716

```
2708 Объявляет — const TSharedPtr<UE::Sequencer::SimpleView::FSimpleViewTimeline> Timeline = GetSimpleViewTimeline();
2709 Если (Timeline.IsValid() && Timeline->IsInSimpleView())
2711   Вызывает Timeline->ExecuteTransformKeyCommand(InChannel)
2712   Завершает вызов без значения
2715 Вызывает AddTransformKeysForSelectedObjectsInternal(InChannel)
```

<a id="sym-1091509"></a>

## FSequencer::AddTransformKeysForSelectedObjectsInternal

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 2718 · function

```
void FSequencer::AddTransformKeysForSelectedObjectsInternal(const EMovieSceneTransformChannel InChannel)
```

AST · строки 2718–2749

```
2720 Объявляет — FScopedTransaction SetKeyTransaction(NSLOCTEXT("Sequencer", "SetTransformKey_Transaction", "Set Transform Key"));
2722 Объявляет — TArray<TSharedPtr<ISequencerTrackEditor>> PossibleTrackEditors;
2723 Объявляет — bool AtLeastOneHasPriority = false;
2724 Цикл — for (int32 i = 0; i < TrackEditors.Num(); ++i)
2726   Если (TrackEditors[i]->HasTransformKeyBindings() && TrackEditors[i]->CanAddTransformKeysForSelectedObjects())
2728     Вызывает PossibleTrackEditors.Add(TrackEditors[i])
2729     Если (TrackEditors[i]->HasTransformKeyOverridePriority())
2731       Записывает в AtLeastOneHasPriority значение true
2735 Цикл — for (int32 i = 0; i < PossibleTrackEditors.Num(); ++i)
2737   Если (AtLeastOneHasPriority)
2739     Если (PossibleTrackEditors[i]->HasTransformKeyOverridePriority())
2741       Вызывает PossibleTrackEditors[i]->OnAddTransformKeysForSelectedObjects(InChannel)
2744   Иначе
2746     Вызывает PossibleTrackEditors[i]->OnAddTransformKeysForSelectedObjects(InChannel)
```

<a id="sym-1091510"></a>

## FSequencer::OnDeleteTransformKeysForSelectedObjects

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 2751 · function

```
void FSequencer::OnDeleteTransformKeysForSelectedObjects(const EMovieSceneTransformChannel InChannel)
```

AST · строки 2751–2789

```
2753 Объявляет — const TSharedPtr<UE::Sequencer::SimpleView::FSimpleViewTimeline> Timeline = GetSimpleViewTimeline();
2754 Если (Timeline.IsValid() && Timeline->IsInSimpleView())
2756   Вызывает Timeline->ExecuteDeleteTransformKeyCommand(InChannel)
2757   Завершает вызов без значения
2760 Объявляет — FScopedTransaction DeleteKeyTransaction(NSLOCTEXT("Sequencer", "DeleteTransformKey_Transaction", "Delete Transform Key"));
2762 Объявляет — TArray<TSharedPtr<ISequencerTrackEditor>> PossibleTrackEditors;
2763 Объявляет — bool AtLeastOneHasPriority = false;
2764 Цикл — for (int32 i = 0; i < TrackEditors.Num(); ++i)
2766   Если (TrackEditors[i]->HasTransformKeyBindings() && TrackEditors[i]->CanAddTransformKeysForSelectedObjects())
2768     Вызывает PossibleTrackEditors.Add(TrackEditors[i])
2769     Если (TrackEditors[i]->HasTransformKeyOverridePriority())
2771       Записывает в AtLeastOneHasPriority значение true
2775 Цикл — for (int32 i = 0; i < PossibleTrackEditors.Num(); ++i)
2777   Если (AtLeastOneHasPriority)
2779     Если (PossibleTrackEditors[i]->HasTransformKeyOverridePriority())
2781       Вызывает PossibleTrackEditors[i]->OnDeleteTransformKeysForSelectedObjects(InChannel)
2784   Иначе
2786     Вызывает PossibleTrackEditors[i]->OnDeleteTransformKeysForSelectedObjects(InChannel)
```

<a id="sym-1091511"></a>

## FSequencer::OnTogglePilotCamera

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 2791 · function

```
void FSequencer::OnTogglePilotCamera()
```

AST · строки 2791–2848

```
2793 Перебор — for (FLevelEditorViewportClient* LevelVC : GEditor->GetLevelViewportClients())
2795   Если (LevelVC != nullptr && LevelVC->AllowsCinematicControl() && LevelVC->GetViewMode() != VMI_Unknown)
2797     Объявляет — bool bLockedAny = false;
2800     Если (IsPerspectiveViewportCameraCutEnabled())
2802       Вызывает SetPerspectiveViewportCameraCutEnabled(false)
2804       Если (LevelVC->GetCinematicActorLock().HasValidLockedActor())
2806         Вызывает LevelVC->SetActorLock(LevelVC->GetCinematicActorLock().GetLockedActor())
2807         Вызывает LevelVC->SetCinematicActorLock(nullptr)
2808         Записывает в LevelVC->bLockedCameraView значение true
2809         Вызывает LevelVC->UpdateViewForLockedActor()
2810         Вызывает LevelVC->Invalidate()
2811         Записывает в bLockedAny значение true
2814     Иначе
2814       Если (!LevelVC->GetActorLock().HasValidLockedActor())
2817         Если (LevelVC->GetPreviousActorLock().HasValidLockedActor())
2819           Вызывает LevelVC->SetCinematicActorLock(nullptr)
2820           Вызывает LevelVC->SetActorLock(LevelVC->GetPreviousActorLock().GetLockedActor())
2821           Записывает в LevelVC->bLockedCameraView значение true
2822           Вызывает LevelVC->UpdateViewForLockedActor()
2823           Вызывает LevelVC->Invalidate()
2824           Записывает в bLockedAny значение true
2827         Иначе
2827           Если (LevelVC->GetPreviousCinematicActorLock().HasValidLockedActor())
2829             Вызывает LevelVC->SetCinematicActorLock(nullptr)
2830             Вызывает LevelVC->SetActorLock(LevelVC->GetPreviousCinematicActorLock().GetLockedActor())
2831             Записывает в LevelVC->bLockedCameraView значение true
2832             Вызывает LevelVC->UpdateViewForLockedActor()
2833             Вызывает LevelVC->Invalidate()
2834             Записывает в bLockedAny значение true
2838     Если (!bLockedAny)
2840       Вызывает LevelVC->SetCinematicActorLock(nullptr)
2841       Вызывает LevelVC->SetActorLock(nullptr)
2842       Записывает в LevelVC->bLockedCameraView значение false
2843       Вызывает LevelVC->UpdateViewForLockedActor()
2844       Вызывает LevelVC->Invalidate()
```

<a id="sym-1091512"></a>

## FSequencer::IsPilotCamera

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 2850 · function

```
bool FSequencer::IsPilotCamera() const
```

AST · строки 2850–2864

```
2852 Перебор — for (FLevelEditorViewportClient* LevelVC : GEditor->GetLevelViewportClients())
2854   Если (LevelVC != nullptr && LevelVC->AllowsCinematicControl() && LevelVC->GetViewMode() != VMI_Unknown)
2856     Если (LevelVC->GetActorLock().HasValidLockedActor())
2858       Возвращает true
2863 Возвращает false
```

<a id="sym-1091513"></a>

## FSequencer::OnActorsDropped

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 2866 · function

```
void FSequencer::OnActorsDropped(const TArray<TWeakObjectPtr<AActor>> & Actors)
```

Передаёт управление AddActors с аргументами Actors. Сам вызов записан как отдельная инструкция.

AST · строки 2866–2869

```
2868 Вызывает AddActors(Actors)
```

<a id="sym-1091514"></a>

## FSequencer::NotifyMovieSceneDataChangedInternal

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 2872 · function

```
void FSequencer::NotifyMovieSceneDataChangedInternal()
```

Передаёт управление NotifyMovieSceneDataChanged с аргументами  EMovieSceneDataChangeType::Unknown . Сам вызов записан как отдельная инструкция.

AST · строки 2872–2875

```
2874 Вызывает NotifyMovieSceneDataChanged( EMovieSceneDataChangeType::Unknown )
```

<a id="sym-1091515"></a>

## FSequencer::NotifyMovieSceneDataChanged

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 2878 · function

```
void FSequencer::NotifyMovieSceneDataChanged(EMovieSceneDataChangeType DataChangeType)
```

AST с фрагментами · строки 2878–2952

```
2880 Объявляет — UMovieSceneSequence* FocusedSequence = GetFocusedMovieSceneSequence();
2881 Если (!FocusedSequence || !FocusedSequence->GetMovieScene())
2883   Если (RootSequence.IsValid())
2885     Вызывает ResetToNewRootSequence(*RootSequence.Get())
2887   Иначе
2889     Вызывает UE_LOGF(LogSequencer, Error, "Fatal error, focused movie scene no longer valid and there is no root sequence to default to.")
2892 Объявляет — bool bResetCache = true;
2893 Если (DataChangeType == EMovieSceneDataChangeType::RefreshTree)
2895   Записывает в bNeedTreeRefresh значение true
2896   Вызывает OnMovieSceneDataChangedDelegate.Broadcast(DataChangeType)
2897   Завершает вызов без значения
2899 Иначе
2899   Если ( DataChangeType == EMovieSceneDataChangeType::MovieSceneStructureItemRemoved || DataChangeType == EMovieSceneDataChangeType::MovieSceneStructureItemsChanged || DataChangeType == EMovieSceneDataChangeType::Unknown )
2905     Объявляет — EMovieScenePlayerStatus::Type StoredPlaybackState = GetPlaybackStatus();
2906     Вызывает SetPlaybackStatus( EMovieScenePlayerStatus::Stopped )
2907     Вызывает SelectionPreview.Empty()
2908     Вызывает RefreshTree()
2909     Вызывает SetPlaybackStatus( StoredPlaybackState )
2911   Иначе
2911     Если (DataChangeType == EMovieSceneDataChangeType::TrackValueChangedRefreshImmediately)
2914       Вызывает EvaluateInternal(PlayPosition.GetCurrentPositionAsRange())
2915       Записывает в bResetCache значение false
2917     Иначе
2917       Если (DataChangeType == EMovieSceneDataChangeType::RefreshAllImmediately)
2919         Вызывает RefreshTree()
2922         Вызывает EvaluateInternal(PlayPosition.GetCurrentPositionAsRange())
2925       Иначе
2927         Если (DataChangeType != EMovieSceneDataChangeType::TrackValueChanged)
2929           Записывает в bNeedTreeRefresh значение true
2931         Иначе
2931           Если (NodeTree->UpdateFiltersOnTrackValueChanged())
2933             Записывает в bNeedTreeRefresh значение true
2935         Если (DataChangeType == EMovieSceneDataChangeType::TrackValueChanged)
2937           Записывает в bResetCache значение false
2941 Записывает в bGlobalMarkedFramesCached значение false
2942 Записывает в bNeedsEvaluate значение true
2943 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if(bResetCache == true)
2946 Вызывает State.ClearObjectCaches(*this)
2948 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS UpdatePlaybackRange();
2951 Вызывает OnMovieSceneDataChangedDelegate.Broadcast(DataChangeType)
```

<a id="sym-1091516"></a>

## FSequencer::RefreshTree

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 2955 · function

```
void FSequencer::RefreshTree()
```

AST · строки 2955–2965

```
2957 Если (bRefreshTreeGuard == false)
2959   Объявляет — TGuardValue<bool> Guard(bRefreshTreeGuard, true);
2961   Вызывает SequencerWidget->UpdateLayoutTree()
2962   Записывает в bNeedTreeRefresh значение false
2963   Вызывает OnTreeViewChangedDelegate.Broadcast()
```

<a id="sym-1091517"></a>

## FSequencer::RecreateCurveEditor

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 2967 · function

```
void FSequencer::RecreateCurveEditor()
```

AST · строки 2967–2977

```
2969 Объявляет — using namespace UE::Sequencer;
2971 Объявляет — FSequencerCurveEditorApp* CurveEditorIntegration = FSequencerCurveEditorApp::Get(*this);
2972 Если (ensure(CurveEditorIntegration))
2974   Вызывает CurveEditorIntegration->ResetCurveEditor()
2975   Вызывает CurveEditorIntegration->RequestSyncSelection()
```

<a id="sym-1091518"></a>

## FSequencer::GetViewRange

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 2979 · function

```
FAnimatedRange FSequencer::GetViewRange() const
```

AST · строки 2979–2990

```
2981 Объявляет — FAnimatedRange AnimatedRange(FMath::Lerp(LastViewRange.GetLowerBoundValue(), TargetViewRange.GetLowerBoundValue(), ZoomCurve.GetLerp()), FMath::Lerp(LastViewRange.GetUpperBoundValue(), TargetViewRange.GetUpperBoundValue(), ZoomCurve.GetLerp()));
2984 Если (ZoomAnimation.IsPlaying())
2986   Записывает в AnimatedRange.AnimationTarget значение TargetViewRange
2989 Возвращает AnimatedRange
```

<a id="sym-1091519"></a>

## FSequencer::GetClampRange

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 2993 · function

```
FAnimatedRange FSequencer::GetClampRange() const
```

AST · строки 2993–2996

```
2995 Возвращает GetFocusedMovieSceneSequence()->GetMovieScene()->GetEditorData().GetWorkingRange()
```

<a id="sym-1091520"></a>

## FSequencer::SetClampRange

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 2999 · function

```
void FSequencer::SetClampRange(TRange<double> InNewClampRange)
```

AST · строки 2999–3004

```
3001 Объявляет — FMovieSceneEditorData& EditorData = GetFocusedMovieSceneSequence()->GetMovieScene()->GetEditorData();
3002 Записывает в EditorData.WorkStart значение InNewClampRange.GetLowerBoundValue()
3003 Записывает в EditorData.WorkEnd значение InNewClampRange.GetUpperBoundValue()
```

<a id="sym-1091521"></a>

## FSequencer::GetSubSequenceRange

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3007 · function

```
TOptional<TRange<FFrameNumber>> FSequencer::GetSubSequenceRange() const
```

AST · строки 3007–3014

```
3009 Если (Settings->ShouldEvaluateSubSequencesInIsolation() || ActiveTemplateIDs.Num() == 1)
3011   Возвращает TOptional<TRange<FFrameNumber>>()
3013 Возвращает SubSequenceRange
```

<a id="sym-1091522"></a>

## FSequencer::GetSelectionRange

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3017 · function

```
TRange<FFrameNumber> FSequencer::GetSelectionRange() const
```

AST · строки 3017–3026

```
3019 Объявляет — UMovieScene* FocusedMovieScene = GetFocusedMovieSceneSequence()->GetMovieScene();
3020 Если (!FocusedMovieScene)
3022   Возвращает TRange<FFrameNumber>()
3025 Возвращает FocusedMovieScene->GetSelectionRange()
```

<a id="sym-1091523"></a>

## FSequencer::SetSelectionRange

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3029 · function

```
void FSequencer::SetSelectionRange(TRange<FFrameNumber> Range)
```

AST · строки 3029–3047

```
3031 Объявляет — UMovieScene* FocusedMovieScene = GetFocusedMovieSceneSequence()->GetMovieScene();
3032 Если (!FocusedMovieScene)
3034   Завершает вызов без значения
3037 Объявляет — const bool bInitiallyEmpty = GetSelectionRange().IsEmpty();
3039 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetSelectionRange_Transaction", "Set Selection Range"));
3040 Вызывает FocusedMovieScene->Modify()
3041 Вызывает FocusedMovieScene->SetSelectionRange(Range)
3043 Если (bInitiallyEmpty && GetLoopMode() != ESequencerLoopMode::SLM_LoopSelectionRange)
3045   Вызывает Settings->SetLoopMode(ESequencerLoopMode::SLM_LoopSelectionRange)
```

<a id="sym-1091524"></a>

## FSequencer::SetSelectionRangeEnd

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3050 · function

```
void FSequencer::SetSelectionRangeEnd(FFrameTime EndFrame)
```

AST · строки 3050–3075

```
3052 Объявляет — using namespace UE::MovieScene;
3054 Объявляет — const bool bInitiallyEmpty = GetSelectionRange().IsEmpty();
3055 Вызывает SnapSequencerTime(EndFrame)
3056 Объявляет — const FFrameNumber LocalTime = EndFrame.FrameNumber;
3058 Объявляет — const FFrameNumber StartFrame = (bInitiallyEmpty || GetSelectionRange().GetLowerBoundValue() >= LocalTime) ? DiscreteInclusiveLower(GetFocusedMovieSceneSequence()->GetMovieScene()->GetPlaybackRange()) : GetSelectionRange().GetLowerBoundValue();
3062 Если (StartFrame >= LocalTime)
3064   Вызывает SetSelectionRange(TRange<FFrameNumber>(LocalTime - 1, LocalTime))
3066 Иначе
3068   Вызывает SetSelectionRange(TRange<FFrameNumber>(StartFrame, LocalTime))
3071 Если (bInitiallyEmpty && GetLoopMode() != ESequencerLoopMode::SLM_LoopSelectionRange)
3073   Вызывает Settings->SetLoopMode(ESequencerLoopMode::SLM_LoopSelectionRange)
```

<a id="sym-1091525"></a>

## FSequencer::SetSelectionRangeStart

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3078 · function

```
void FSequencer::SetSelectionRangeStart(FFrameTime StartFrame)
```

AST · строки 3078–3103

```
3080 Объявляет — using namespace UE::MovieScene;
3082 Объявляет — const bool bInitiallyEmpty = GetSelectionRange().IsEmpty();
3083 Вызывает SnapSequencerTime(StartFrame)
3084 Объявляет — const FFrameNumber LocalTime = StartFrame.FrameNumber;
3086 Объявляет — const FFrameNumber EndFrame = (bInitiallyEmpty || GetSelectionRange().GetUpperBoundValue() <= LocalTime) ? DiscreteExclusiveUpper(GetFocusedMovieSceneSequence()->GetMovieScene()->GetPlaybackRange()) : GetSelectionRange().GetUpperBoundValue();
3090 Если (EndFrame <= LocalTime)
3092   Вызывает SetSelectionRange(TRange<FFrameNumber>(LocalTime, LocalTime + 1))
3094 Иначе
3096   Вызывает SetSelectionRange(TRange<FFrameNumber>(LocalTime, EndFrame))
3099 Если (bInitiallyEmpty && GetLoopMode() != ESequencerLoopMode::SLM_LoopSelectionRange)
3101   Вызывает Settings->SetLoopMode(ESequencerLoopMode::SLM_LoopSelectionRange)
```

<a id="sym-1091526"></a>

## FSequencer::SelectInSelectionRange

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3106 · function

```
void FSequencer::SelectInSelectionRange(const TSharedPtr<UE::Sequencer::FViewModel> & Item,const TRange<FFrameNumber> & SelectionRange,bool bSelectKeys,bool bSelectSections)
```

AST · строки 3106–3170

```
3108 Объявляет — using namespace UE::Sequencer;
3110 Объявляет — IOutlinerExtension* Outliner = Item->CastThis<IOutlinerExtension>();
3111 Если (Outliner && Outliner->IsFilteredOut())
3113   Завершает вызов без значения
3116 Объявляет — TSharedPtr<FSequencerSelection> Selection = ViewModel->GetSelection();
3118 Объявляет — TSet<UMovieSceneSection*> SectionsWithKeys;
3120 Если (bSelectKeys)
3122   Объявляет — TArray<FKeyHandle> HandlesScratch;
3124   Объявляет — TSet<TSharedPtr<FChannelModel>> Channels;
3125   Вызывает SequencerHelpers::GetAllChannels(Item, Channels)
3127   Перебор — for (TSharedPtr<FChannelModel> Channel : Channels)
3129     Объявляет — TSharedPtr<IKeyArea> KeyArea = Channel->GetKeyArea();
3130     Объявляет — UMovieSceneSection* Section = KeyArea->GetOwningSection();
3132     Если (Section)
3134       Вызывает HandlesScratch.Reset()
3135       Вызывает KeyArea->GetKeyHandles(HandlesScratch, SelectionRange)
3137       Если (HandlesScratch.Num() > 0)
3139         Вызывает SectionsWithKeys.Add(Section)
3142       Цикл — for (int32 Index = 0; Index < HandlesScratch.Num(); ++Index)
3144         Вызывает Selection->KeySelection.Select(Channel, HandlesScratch[Index])
3150 Если (bSelectSections)
3152   Перебор — for (TSharedPtr<FSectionModel> SectionModel : Item->GetDescendantsOfType<FSectionModel>())
3154     Объявляет — TRange<FFrameNumber> SectionRange = SectionModel->GetRange();
3155     Если (SectionRange.Overlaps(SelectionRange) && SectionRange.GetLowerBound().IsClosed() && SectionRange.GetUpperBound().IsClosed())
3157       Объявляет — UMovieSceneSection* Section = SectionModel->GetSection();
3158       Если (!SectionsWithKeys.Contains(Section))
3160         Вызывает Selection->TrackArea.Select(SectionModel)
3166 Перебор — for (TSharedPtr<FViewModel> Child : Item->GetChildren())
3168   Вызывает SelectInSelectionRange(Child, SelectionRange, bSelectKeys, bSelectSections)
```

<a id="sym-1091527"></a>

## FSequencer::ClearSelectionRange

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3172 · function

```
void FSequencer::ClearSelectionRange()
```

AST · строки 3172–3175

```
3174 Вызывает SetSelectionRange(TRange<FFrameNumber>::Empty())
```

<a id="sym-1091528"></a>

## FSequencer::SelectInSelectionRange

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3177 · function

```
void FSequencer::SelectInSelectionRange(bool bSelectKeys,bool bSelectSections,bool bSelectMarkers)
```

AST · строки 3177–3203

```
3179 Объявляет — using namespace UE::Sequencer;
3181 Объявляет — UMovieSceneSequence* Sequence = GetFocusedMovieSceneSequence();
3182 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
3183 Объявляет — TRange<FFrameNumber> SelectionRange = MovieScene->GetSelectionRange();
3185 Объявляет — TSharedPtr<FSequencerSelection> Selection = ViewModel->GetSelection();
3187 Объявляет — FSelectionEventSuppressor EventSuppressor = Selection->SuppressEvents();
3190 Вызывает Selection->KeySelection.Empty()
3191 Вызывает Selection->TrackArea.Empty()
3192 Вызывает Selection->MarkedFrames.Empty()
3194 Перебор — for (const TViewModelPtr<IOutlinerExtension>& DisplayNode : NodeTree->GetRootNodes())
3196   Вызывает SelectInSelectionRange(DisplayNode, SelectionRange, bSelectKeys, bSelectSections)
3199 Если (bSelectMarkers)
3201   Вызывает SelectMarkersInRange(SelectionRange)
```

<a id="sym-1091529"></a>

## FSequencer::SelectMarkersInRange

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3205 · function

```
void FSequencer::SelectMarkersInRange(const TRange<FFrameNumber> & Range)
```

AST · строки 3205–3221

```
3207 Объявляет — using namespace UE::Sequencer;
3209 Объявляет — UMovieSceneSequence* Sequence = GetFocusedMovieSceneSequence();
3210 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
3212 Объявляет — TSharedPtr<FSequencerSelection> Selection = ViewModel->GetSelection();
3214 Цикл — for (int32 Index = 0; Index < MovieScene->GetMarkedFrames().Num(); ++Index)
3216   Если (Range.Contains(MovieScene->GetMarkedFrames()[Index].FrameNumber))
3218     Вызывает Selection->MarkedFrames.Select(Index)
```

<a id="sym-1091530"></a>

## FSequencer::SelectForward

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3223 · function

```
void FSequencer::SelectForward()
```

AST · строки 3223–3259

```
3225 Объявляет — using namespace UE::Sequencer;
3227 Объявляет — FFrameRate TickResolution = GetFocusedTickResolution();
3228 Объявляет — FFrameNumber CurrentFrame = GetLocalTime().ConvertTo(TickResolution).CeilToFrame();
3229 Объявляет — TRange<FFrameNumber> SelectionRange(CurrentFrame, TNumericLimits<FFrameNumber>::Max());
3231 Объявляет — TSharedPtr<FSequencerSelection> Selection = ViewModel->GetSelection();
3233 Объявляет — FSelectionEventSuppressor EventSuppressor = Selection->SuppressEvents();
3235 Вызывает Selection->KeySelection.Empty()
3236 Вызывает Selection->TrackArea.Empty()
3237 Вызывает Selection->MarkedFrames.Empty()
3239 Если (Selection->GetNodesWithSelectedKeysOrSections().Num() != 0)
3241   Перебор — for (TViewModelPtr<IOutlinerExtension> Item : Selection->IterateIndirectOutlinerSelection())
3243     Вызывает SelectInSelectionRange(Item, SelectionRange, true, true)
3246 Иначе
3246   Если (Selection->Outliner.Num() != 0)
3248     Перебор — for (TViewModelPtr<IOutlinerExtension> Item : Selection->Outliner)
3250       Вызывает SelectInSelectionRange(Item, SelectionRange, true, true)
3253   Иначе
3255     Вызывает SelectInSelectionRange(ViewModel->GetRootModel(), SelectionRange, true, true)
3258 Вызывает SelectMarkersInRange(SelectionRange)
```

<a id="sym-1091531"></a>

## FSequencer::SelectBackward

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3262 · function

```
void FSequencer::SelectBackward()
```

AST · строки 3262–3298

```
3264 Объявляет — using namespace UE::Sequencer;
3266 Объявляет — FFrameRate TickResolution = GetFocusedTickResolution();
3267 Объявляет — FFrameNumber CurrentFrame = GetLocalTime().ConvertTo(TickResolution).CeilToFrame();
3268 Объявляет — TRange<FFrameNumber> SelectionRange(TNumericLimits<FFrameNumber>::Min(), CurrentFrame);
3270 Объявляет — TSharedPtr<FSequencerSelection> Selection = ViewModel->GetSelection();
3272 Объявляет — FSelectionEventSuppressor EventSuppressor = Selection->SuppressEvents();
3274 Вызывает Selection->KeySelection.Empty()
3275 Вызывает Selection->TrackArea.Empty()
3276 Вызывает Selection->MarkedFrames.Empty()
3278 Если (Selection->GetNodesWithSelectedKeysOrSections().Num() != 0)
3280   Перебор — for (TViewModelPtr<IOutlinerExtension> Item : Selection->IterateIndirectOutlinerSelection())
3282     Вызывает SelectInSelectionRange(Item, SelectionRange, true, true)
3285 Иначе
3285   Если (Selection->Outliner.Num() != 0)
3287     Перебор — for (TViewModelPtr<IOutlinerExtension> Item : Selection->Outliner)
3289       Вызывает SelectInSelectionRange(Item, SelectionRange, true, true)
3292   Иначе
3294     Вызывает SelectInSelectionRange(ViewModel->GetRootModel(), SelectionRange, true, true)
3297 Вызывает SelectMarkersInRange(SelectionRange)
```

<a id="sym-1091532"></a>

## FSequencer::GetPlaybackRange

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3301 · function

```
TRange<FFrameNumber> FSequencer::GetPlaybackRange() const
```

AST · строки 3301–3304

```
3303 Возвращает GetFocusedMovieSceneSequence()->GetMovieScene()->GetPlaybackRange()
```

<a id="sym-1091533"></a>

## FSequencer::SetPlaybackRange

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3307 · function

```
void FSequencer::SetPlaybackRange(TRange<FFrameNumber> Range)
```

AST · строки 3307–3364

```
3309 Если (ensure(Range.HasLowerBound() && Range.HasUpperBound()))
3311   Если (!IsPlaybackRangeLocked())
3313     Объявляет — UMovieScene* FocusedMovieScene = GetFocusedMovieSceneSequence()->GetMovieScene();
3314     Если (FocusedMovieScene)
3316       Объявляет — TRange<FFrameNumber> CurrentRange = FocusedMovieScene->GetPlaybackRange();
3317       Если (CurrentRange == Range)
3319         Завершает вызов без значения
3322       Объявляет — TOptional<FScopedTransaction> Transaction;
3324       Если (!bIsDraggingPlaybackRange)
3326         Вызывает Transaction.Emplace(LOCTEXT("SetPlaybackRange_Transaction", "Set Playback Range"))
3328       Иначе
3328         Если (!bPlaybackRangeChangedDuringDrag)
3330           Вызывает FocusedMovieScene->Modify()
3333       Вызывает FocusedMovieScene->SetPlaybackRange(Range, !bIsDraggingPlaybackRange)
3337       Если (ActiveTemplateIDs.Num() > 1)
3339         Если (UMovieSceneSubSection* SubSection = FindSubSection(ActiveTemplateIDs.Last()))
3341           Объявляет — FFrameNumber LowerBoundDiff = Range.GetLowerBoundValue() - CurrentRange.GetLowerBoundValue();
3342           Объявляет — FFrameNumber StartFrameOffset = SubSection->Parameters.StartFrameOffset - LowerBoundDiff;
3344           Если (!bIsDraggingPlaybackRange || !bPlaybackRangeChangedDuringDrag)
3346             Вызывает SubSection->Modify()
3348           Записывает в SubSection->Parameters.StartFrameOffset значение StartFrameOffset
3352       Записывает в bNeedsEvaluate значение true
3353       Если (bIsDraggingPlaybackRange)
3355         Записывает в bPlaybackRangeChangedDuringDrag значение true
3357       Иначе
3359         Вызывает NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
```

<a id="sym-1091534"></a>

## FSequencer::SetSelectionRangeToShot

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3366 · function

```
void FSequencer::SetSelectionRangeToShot(const bool bNextShot)
```

AST · строки 3366–3384

```
3368 Объявляет — UMovieSceneSequence* Sequence = GetFocusedMovieSceneSequence();
3369 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
3371 Объявляет — UMovieSceneTrack* CinematicShotTrack = MovieScene->FindTrack(UMovieSceneCinematicShotTrack::StaticClass());
3372 Если (!CinematicShotTrack)
3374   Завершает вызов без значения
3377 Объявляет — UMovieSceneSection* TargetShotSection = MovieSceneHelpers::FindNextSection(CinematicShotTrack->GetAllSections(), GetLocalTime().Time.FloorToFrame());
3379 Объявляет — TRange<FFrameNumber> NewSelectionRange = TargetShotSection ? TargetShotSection->GetRange() : TRange<FFrameNumber>::All();
3380 Если (NewSelectionRange.GetLowerBound().IsClosed() && NewSelectionRange.GetUpperBound().IsClosed())
3382   Вызывает SetSelectionRange(NewSelectionRange)
```

<a id="sym-1091535"></a>

## FSequencer::SetPlaybackRangeToAllShots

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3386 · function

```
void FSequencer::SetPlaybackRangeToAllShots()
```

AST · строки 3386–3408

```
3388 Объявляет — UMovieSceneSequence* Sequence = GetFocusedMovieSceneSequence();
3389 Объявляет — UMovieScene* OwnerMovieScene = Sequence->GetMovieScene();
3391 Объявляет — UMovieSceneTrack* CinematicShotTrack = OwnerMovieScene->FindTrack(UMovieSceneCinematicShotTrack::StaticClass());
3392 Если (!CinematicShotTrack || CinematicShotTrack->GetAllSections().Num() == 0)
3394   Завершает вызов без значения
3397 Объявляет — TRange<FFrameNumber> NewRange = CinematicShotTrack->GetAllSections()[0]->GetRange();
3399 Перебор — for (UMovieSceneSection* ShotSection : CinematicShotTrack->GetAllSections())
3401   Если (ShotSection && ShotSection->HasStartFrame() && ShotSection->HasEndFrame())
3403     Записывает в NewRange значение TRange<FFrameNumber>::Hull(ShotSection->GetRange(), NewRange)
3407 Вызывает SetPlaybackRange(NewRange)
```

<a id="sym-1091536"></a>

## FSequencer::IsPlaybackRangeLocked

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3410 · function

```
bool FSequencer::IsPlaybackRangeLocked() const
```

AST · строки 3410–3431

```
3412 Если (IsReadOnly())
3414   Возвращает true
3417 Объявляет — UMovieSceneSequence* FocusedMovieSceneSequence = GetFocusedMovieSceneSequence();
3418 Если (FocusedMovieSceneSequence != nullptr)
3420   Объявляет — UMovieScene* MovieScene = FocusedMovieSceneSequence->GetMovieScene();
3422   Если (MovieScene->IsReadOnly())
3424     Возвращает true
3427   Возвращает MovieScene->IsPlaybackRangeLocked()
3430 Возвращает false
```

<a id="sym-1091537"></a>

## FSequencer::TogglePlaybackRangeLocked

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3433 · function

```
void FSequencer::TogglePlaybackRangeLocked()
```

AST · строки 3433–3450

```
3435 Объявляет — UMovieSceneSequence* FocusedMovieSceneSequence = GetFocusedMovieSceneSequence();
3436 Если ( FocusedMovieSceneSequence != nullptr )
3438   Объявляет — UMovieScene* MovieScene = FocusedMovieSceneSequence->GetMovieScene();
3440   Если (MovieScene->IsReadOnly())
3442     Вызывает FSequencerUtilities::ShowReadOnlyError()
3443     Завершает вызов без значения
3446   Объявляет — FScopedTransaction TogglePlaybackRangeLockTransaction( NSLOCTEXT( "Sequencer", "TogglePlaybackRangeLocked", "Toggle playback range lock" ) );
3447   Вызывает MovieScene->Modify()
3448   Вызывает MovieScene->SetPlaybackRangeLocked( !MovieScene->IsPlaybackRangeLocked() )
```

<a id="sym-1091538"></a>

## FSequencer::FocusPlaybackTime

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3452 · function

```
void FSequencer::FocusPlaybackTime()
```

AST · строки 3452–3464

```
3454 Объявляет — const double CurrentTime = GetLocalTime().AsSeconds();
3456 Объявляет — TRange<double> NewViewRange = GetViewRange();
3458 Объявляет — double MidRange = (NewViewRange.GetUpperBoundValue() - NewViewRange.GetLowerBoundValue()) / 2.0 + NewViewRange.GetLowerBoundValue();
3460 Вызывает NewViewRange.SetLowerBoundValue(NewViewRange.GetLowerBoundValue() - (MidRange - CurrentTime))
3461 Вызывает NewViewRange.SetUpperBoundValue(NewViewRange.GetUpperBoundValue() - (MidRange - CurrentTime))
3463 Вызывает SetViewRange(NewViewRange, EViewRangeInterpolation::Animated)
```

<a id="sym-1091539"></a>

## FSequencer::ResetViewRange

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3466 · function

```
void FSequencer::ResetViewRange()
```

AST · строки 3466–3479

```
3468 Объявляет — TRange<double> PlayRangeSeconds = GetPlaybackRange() / GetFocusedTickResolution();
3469 Объявляет — const double OutputViewSize = PlayRangeSeconds.Size<double>();
3470 Объявляет — const double OutputChange = OutputViewSize * 0.1f;
3472 Если (OutputChange > 0)
3474   Записывает в PlayRangeSeconds значение UE::MovieScene::ExpandRange(PlayRangeSeconds, OutputChange)
3476   Вызывает SetClampRange(PlayRangeSeconds)
3477   Вызывает SetViewRange(PlayRangeSeconds, EViewRangeInterpolation::Animated)
```

<a id="sym-1091540"></a>

## FSequencer::ZoomViewRange

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3482 · function

```
void FSequencer::ZoomViewRange(float InZoomDelta)
```

AST · строки 3482–3500

```
3484 Объявляет — float LocalViewRangeMax = TargetViewRange.GetUpperBoundValue();
3485 Объявляет — float LocalViewRangeMin = TargetViewRange.GetLowerBoundValue();
3487 Объявляет — const double CurrentTime = GetLocalTime().AsSeconds();
3488 Объявляет — const double OutputViewSize = LocalViewRangeMax - LocalViewRangeMin;
3489 Объявляет — const double OutputChange = OutputViewSize * InZoomDelta;
3491 Объявляет — float CurrentPositionFraction = (CurrentTime - LocalViewRangeMin) / OutputViewSize;
3493 Объявляет — double NewViewOutputMin = LocalViewRangeMin - (OutputChange * CurrentPositionFraction);
3494 Объявляет — double NewViewOutputMax = LocalViewRangeMax + (OutputChange * (1.f - CurrentPositionFraction));
3496 Если (NewViewOutputMin < NewViewOutputMax)
3498   Вызывает SetViewRange(TRange<double>(NewViewOutputMin, NewViewOutputMax), EViewRangeInterpolation::Animated)
```

<a id="sym-1091541"></a>

## FSequencer::ZoomInViewRange

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3503 · function

```
void FSequencer::ZoomInViewRange()
```

Передаёт управление ZoomViewRange с аргументами -0.1f. Сам вызов записан как отдельная инструкция.

AST · строки 3503–3506

```
3505 Вызывает ZoomViewRange(-0.1f)
```

<a id="sym-1091542"></a>

## FSequencer::ZoomOutViewRange

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3509 · function

```
void FSequencer::ZoomOutViewRange()
```

Передаёт управление ZoomViewRange с аргументами 0.1f. Сам вызов записан как отдельная инструкция.

AST · строки 3509–3512

```
3511 Вызывает ZoomViewRange(0.1f)
```

<a id="sym-1091543"></a>

## FSequencer::UpdatePlaybackRange

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3514 · function

```
void FSequencer::UpdatePlaybackRange()
```

AST · строки 3514–3549

```
3516 Если (!Settings->ShouldKeepPlayRangeInSectionBounds())
3518   Завершает вызов без значения
3521 Объявляет — UMovieScene* FocusedMovieScene = GetFocusedMovieSceneSequence()->GetMovieScene();
3522 Если (!FocusedMovieScene)
3524   Завершает вызов без значения
3527 Объявляет — TArray<UMovieSceneSection*> AllSections = FocusedMovieScene->GetAllSections();
3529 Если (AllSections.Num() > 0 && !IsPlaybackRangeLocked())
3531   Объявляет — TRange<FFrameNumber> NewBounds = TRange<FFrameNumber>::Empty();
3532   Перебор — for (UMovieSceneSection* Section : AllSections)
3534     Записывает в NewBounds значение TRange<FFrameNumber>::Hull(Section->ComputeEffectiveRange(), NewBounds)
3538   Если (!NewBounds.IsDegenerate() && !NewBounds.IsEmpty())
3541     Если (NewBounds.GetUpperBound().IsInclusive())
3543       Вызывает NewBounds.SetUpperBound(TRangeBound<FFrameNumber>::Exclusive(NewBounds.GetUpperBound().GetValue() + 1))
3545     Объявляет — const bool bAlwaysMarkDirty = false;
3546     Вызывает FocusedMovieScene->SetPlaybackRange(NewBounds, bAlwaysMarkDirty)
```

<a id="sym-1091544"></a>

## FSequencer::GetAutoChangeMode

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3552 · function

```
EAutoChangeMode FSequencer::GetAutoChangeMode() const
```

Возвращает результат Settings->GetAutoChangeMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3552–3555

```
3554 Возвращает Settings->GetAutoChangeMode()
```

<a id="sym-1091545"></a>

## FSequencer::SetAutoChangeMode

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3558 · function

```
void FSequencer::SetAutoChangeMode(EAutoChangeMode AutoChangeMode)
```

Передаёт управление Settings->SetAutoChangeMode с аргументами AutoChangeMode. Сам вызов записан как отдельная инструкция.

AST · строки 3558–3561

```
3560 Вызывает Settings->SetAutoChangeMode(AutoChangeMode)
```

<a id="sym-1091546"></a>

## FSequencer::GetAllowEditsMode

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3564 · function

```
EAllowEditsMode FSequencer::GetAllowEditsMode() const
```

Возвращает результат Settings->GetAllowEditsMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3564–3567

```
3566 Возвращает Settings->GetAllowEditsMode()
```

<a id="sym-1091547"></a>

## FSequencer::SetAllowEditsMode

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3570 · function

```
void FSequencer::SetAllowEditsMode(EAllowEditsMode AllowEditsMode)
```

Передаёт управление Settings->SetAllowEditsMode с аргументами AllowEditsMode. Сам вызов записан как отдельная инструкция.

AST · строки 3570–3573

```
3572 Вызывает Settings->SetAllowEditsMode(AllowEditsMode)
```

<a id="sym-1091548"></a>

## FSequencer::GetKeyGroupMode

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3576 · function

```
EKeyGroupMode FSequencer::GetKeyGroupMode() const
```

Возвращает результат Settings->GetKeyGroupMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3576–3579

```
3578 Возвращает Settings->GetKeyGroupMode()
```

<a id="sym-1091549"></a>

## FSequencer::SetKeyGroupMode

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3582 · function

```
void FSequencer::SetKeyGroupMode(EKeyGroupMode Mode)
```

Передаёт управление Settings->SetKeyGroupMode с аргументами Mode. Сам вызов записан как отдельная инструкция.

AST · строки 3582–3585

```
3584 Вызывает Settings->SetKeyGroupMode(Mode)
```

<a id="sym-1091550"></a>

## FSequencer::GetKeyInterpolation

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3588 · function

```
EMovieSceneKeyInterpolation FSequencer::GetKeyInterpolation() const
```

Возвращает результат Settings->GetKeyInterpolation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3588–3591

```
3590 Возвращает Settings->GetKeyInterpolation()
```

<a id="sym-1091551"></a>

## FSequencer::SetKeyInterpolation

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3594 · function

```
void FSequencer::SetKeyInterpolation(EMovieSceneKeyInterpolation InKeyInterpolation)
```

Передаёт управление Settings->SetKeyInterpolation с аргументами InKeyInterpolation. Сам вызов записан как отдельная инструкция.

AST · строки 3594–3597

```
3596 Вызывает Settings->SetKeyInterpolation(InKeyInterpolation)
```

<a id="sym-1091552"></a>

## FSequencer::GetInfiniteKeyAreas

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3600 · function

```
bool FSequencer::GetInfiniteKeyAreas() const
```

Возвращает результат Settings->GetInfiniteKeyAreas без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3600–3603

```
3602 Возвращает Settings->GetInfiniteKeyAreas()
```

<a id="sym-1091553"></a>

## FSequencer::SetInfiniteKeyAreas

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3606 · function

```
void FSequencer::SetInfiniteKeyAreas(bool bInfiniteKeyAreas)
```

Передаёт управление Settings->SetInfiniteKeyAreas с аргументами bInfiniteKeyAreas. Сам вызов записан как отдельная инструкция.

AST · строки 3606–3609

```
3608 Вызывает Settings->SetInfiniteKeyAreas(bInfiniteKeyAreas)
```

<a id="sym-1091554"></a>

## FSequencer::GetAutoSetTrackDefaults

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3612 · function

```
bool FSequencer::GetAutoSetTrackDefaults() const
```

Возвращает результат Settings->GetAutoSetTrackDefaults без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3612–3615

```
3614 Возвращает Settings->GetAutoSetTrackDefaults()
```

<a id="sym-1091555"></a>

## FSequencer::GetLocalTime

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3618 · function

```
FQualifiedFrameTime FSequencer::GetLocalTime() const
```

AST · строки 3618–3628

```
3620 Объявляет — using namespace UE::MovieScene;
3622 Объявляет — const FFrameRate FocusedResolution = GetFocusedTickResolution();
3623 Объявляет — FQualifiedFrameTime CurrentPosition = GetGlobalTime();
3625 Записывает в CurrentPosition.Time значение RootToWarpedLocalTransform.TransformTime(CurrentPosition.Time, FTransformTimeParams().IgnoreClamps())
3627 Возвращает CurrentPosition
```

<a id="sym-1091556"></a>

## FSequencer::GetLocalLoopIndex

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3631 · function

```
TOptional<int32> FSequencer::GetLocalLoopIndex() const
```

AST · строки 3631–3638

```
3633 Объявляет — using namespace UE::MovieScene;
3635 Объявляет — TOptional<int32> LoopIndex;
3636 Вызывает RootToUnwarpedLocalTransform.TransformTime(GetGlobalTime().Time, FTransformTimeParams().TrackCycleCounts(&LoopIndex))
3637 Возвращает LoopIndex
```

<a id="sym-1091557"></a>

## FSequencer::GetGlobalTime

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3641 · function

```
FQualifiedFrameTime FSequencer::GetGlobalTime() const
```

AST · строки 3641–3645

```
3643 Объявляет — FFrameTime RootTime = ConvertFrameTime(PlayPosition.GetCurrentPosition(), PlayPosition.GetInputRate(), PlayPosition.GetOutputRate());
3644 Возвращает FQualifiedFrameTime(RootTime, PlayPosition.GetOutputRate())
```

<a id="sym-1091558"></a>

## FSequencer::GetUnwarpedLocalTime

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3647 · function

```
FQualifiedFrameTime FSequencer::GetUnwarpedLocalTime() const
```

AST · строки 3647–3656

```
3649 Объявляет — using namespace UE::MovieScene;
3651 Объявляет — const FFrameRate FocusedResolution = GetFocusedTickResolution();
3652 Объявляет — FQualifiedFrameTime CurrentPosition = GetGlobalTime();
3654 Записывает в CurrentPosition.Time значение RootToUnwarpedLocalTransform.TransformTime(CurrentPosition.Time, FTransformTimeParams().IgnoreClamps())
3655 Возвращает CurrentPosition
```

<a id="sym-1091559"></a>

## FSequencer::GetScrubPosition

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3658 · function

```
FFrameTime FSequencer::GetScrubPosition() const
```

AST · строки 3658–3665

```
3660 Если (Settings->GetTimeWarpDisplayMode() == ESequencerTimeWarpDisplay::WarpedTime)
3662   Возвращает GetLocalTime().Time
3664 Возвращает GetUnwarpedLocalTime().Time
```

<a id="sym-1091560"></a>

## FSequencer::GetLastEvaluatedLocalTime

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3667 · function

```
FFrameTime FSequencer::GetLastEvaluatedLocalTime() const
```

AST · строки 3667–3670

```
3669 Возвращает LastEvaluatedLocalTime
```

<a id="sym-1091561"></a>

## FSequencer::OverrideTimeDomain

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3672 · function

```
UE::Sequencer::FTimeDomainOverride FSequencer::OverrideTimeDomain(UE::Sequencer::ETimeDomain NewDomain)
```

Возвращает результат UE::Sequencer::FTimeDomainOverride с аргументами &TimeOperationDomain, NewDomain. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3672–3675

```
3674 Возвращает UE::Sequencer::FTimeDomainOverride(&TimeOperationDomain, NewDomain)
```

<a id="sym-1091562"></a>

## FSequencer::SetLocalTime

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3677 · function

```
void FSequencer::SetLocalTime(FFrameTime NewTime,ESnapTimeMode SnapTimeMode,bool bEvaluate)
```

AST · строки 3677–3718

```
3679 Объявляет — FFrameRate LocalResolution = GetFocusedTickResolution();
3682 Если (IsAutoScrollEnabled())
3684   Вызывает ScrollIntoView(NewTime / LocalResolution)
3688 Если ((SnapTimeMode & ESnapTimeMode::STM_Interval) && Settings->GetForceWholeFrames())
3690   Объявляет — FFrameRate LocalDisplayRate = GetFocusedDisplayRate();
3692   Записывает в NewTime значение FFrameRate::TransformTime(FFrameRate::TransformTime(NewTime, LocalResolution, LocalDisplayRate).RoundToFrame(), LocalDisplayRate, LocalResolution)
3695 Если (SnapTimeMode & ESnapTimeMode::STM_Keys)
3697   Объявляет — ENearestKeyOption NearestKeyOption = ENearestKeyOption::NKO_None;
3699   Если (Settings->GetSnapPlayTimeToKeys() || FSlateApplication::Get().GetModifierKeys().IsShiftDown())
3701     Вызывает EnumAddFlags(NearestKeyOption, ENearestKeyOption::NKO_SearchKeys)
3704   Если (Settings->GetSnapPlayTimeToSections() || FSlateApplication::Get().GetModifierKeys().IsShiftDown())
3706     Вызывает EnumAddFlags(NearestKeyOption, ENearestKeyOption::NKO_SearchSections)
3709   Если (Settings->GetSnapPlayTimeToMarkers() || FSlateApplication::Get().GetModifierKeys().IsShiftDown())
3711     Вызывает EnumAddFlags(NearestKeyOption, ENearestKeyOption::NKO_SearchMarkers)
3714   Записывает в NewTime значение OnGetNearestKey(NewTime, NearestKeyOption)
3717 Вызывает SetLocalTimeDirectly(NewTime, bEvaluate)
```

<a id="sym-1091563"></a>

## FSequencer::SetLocalTimeDirectly

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3720 · function

```
void FSequencer::SetLocalTimeDirectly(FFrameTime NewTime,bool bEvaluate)
```

AST · строки 3720–3743

```
3722 Объявляет — using namespace UE::MovieScene;
3723 Объявляет — using namespace UE::Sequencer;
3725 Объявляет — const FMovieSceneTransformBreadcrumbs& Breadcrumbs = GetPlaybackStatus() == EMovieScenePlayerStatus::Scrubbing ? ScrubStartBreadcrumbs : CurrentTimeBreadcrumbs;
3729 Объявляет — FMovieSceneInverseSequenceTransform LocalToRootTransform = TimeOperationDomain == ETimeDomain::Warped ? RootToWarpedLocalTransform.Inverse() : RootToUnwarpedLocalTransform.Inverse();
3734 Объявляет — TOptional<FFrameTime> NewGlobalTime = LocalToRootTransform.TryTransformTime(NewTime + ScrubLinearOffset, Breadcrumbs, EInverseEvaluateFlags::AnyDirection | EInverseEvaluateFlags::Cycle | EInverseEvaluateFlags::IgnoreClamps);
3738 Если (NewGlobalTime.IsSet())
3740   Объявляет — FTimeDomainOverride DomainOverride = OverrideTimeDomain(ETimeDomain::Unwarped);
3741   Вызывает SetGlobalTime(NewGlobalTime.GetValue(), bEvaluate)
```

<a id="sym-1091564"></a>

## FSequencer::SetGlobalTime

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3746 · function

```
void FSequencer::SetGlobalTime(FFrameTime NewTime,bool bEvaluate)
```

AST · строки 3746–3776

```
3748 Объявляет — using namespace UE::MovieScene;
3749 Объявляет — using namespace UE::Sequencer;
3751 Записывает в NewTime значение ConvertFrameTime(NewTime, GetRootTickResolution(), PlayPosition.GetInputRate())
3752 Если (PlayPosition.GetEvaluationType() == EMovieSceneEvaluationType::FrameLocked)
3754   Записывает в NewTime значение NewTime.FloorToFrame()
3759 Если (PlayPosition.GetCurrentPosition() != NewTime)
3762   Вызывает RootToWarpedLocalTransform.TransformTime(PlayPosition.GetCurrentPosition(), FTransformTimeParams().HarvestBreadcrumbs(CurrentTimeBreadcrumbs).IgnoreClamps())
3764   Объявляет — FMovieSceneEvaluationRange EvalRange = PlayPosition.JumpTo(NewTime);
3765   Если (bEvaluate)
3767     Вызывает EvaluateInternal(EvalRange)
3771 Если (AutoScrubTarget.IsSet())
3773   Вызывает SetPlaybackStatus(EMovieScenePlayerStatus::Stopped)
3774   Вызывает AutoScrubTarget.Reset()
```

<a id="sym-1091565"></a>

## FSequencer::PlayTo

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3778 · function

```
void FSequencer::PlayTo(FMovieSceneSequencePlaybackParams PlaybackParams)
```

AST · строки 3778–3819

```
3780 Объявляет — FFrameTime PlayToTime = GetLocalTime().Time;
3782 Если (PlaybackParams.PositionType == EMovieScenePositionType::Frame)
3784   Записывает в PlayToTime значение PlaybackParams.Frame
3786 Иначе
3786   Если (PlaybackParams.PositionType == EMovieScenePositionType::Time)
3788     Записывает в PlayToTime значение PlaybackParams.Time * GetFocusedTickResolution()
3790   Иначе
3790     Если (PlaybackParams.PositionType == EMovieScenePositionType::MarkedFrame)
3792       Объявляет — UMovieSceneSequence* FocusedMovieSequence = GetFocusedMovieSceneSequence();
3793       Если (FocusedMovieSequence != nullptr)
3795         Объявляет — UMovieScene* FocusedMovieScene = FocusedMovieSequence->GetMovieScene();
3796         Если (FocusedMovieScene != nullptr)
3798           Объявляет — int32 MarkedIndex = FocusedMovieScene->FindMarkedFrameByLabel(PlaybackParams.MarkedFrame);
3800           Если (MarkedIndex != INDEX_NONE)
3802             Записывает в PlayToTime значение FocusedMovieScene->GetMarkedFrames()[MarkedIndex].FrameNumber
3808 Если (GetLocalTime().Time < PlayToTime)
3810   Записывает в PlaybackSpeed значение FMath::Abs(PlaybackSpeed)
3812 Иначе
3814   Записывает в PlaybackSpeed значение -FMath::Abs(PlaybackSpeed)
3817 Вызывает OnPlay(false)
3818 Записывает в PauseOnFrame значение PlayToTime
```

<a id="sym-1091566"></a>

## FSequencer::SnapSequencerTime

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3821 · function

```
void FSequencer::SnapSequencerTime(FFrameTime & ScrubTime)
```

AST · строки 3821–3857

```
3824 Объявляет — TRange<FFrameNumber> PlayheadScrubbingRange = GetSequencerSettings()->GetPlayheadScrubbingRange(TWeakPtr<ISequencer>(AsShared()));
3825 Если (!PlayheadScrubbingRange.IsEmpty())
3827   Записывает в ScrubTime значение UE::MovieScene::ClampToDiscreteRange(ScrubTime, PlayheadScrubbingRange)
3830 Если (GetSequencerSettings()->GetForceWholeFrames())
3832   Объявляет — FFrameRate TickResolution = GetFocusedTickResolution();
3833   Объявляет — FFrameRate DisplayRate = GetFocusedDisplayRate();
3836   Если (GetScrubStyle() == ESequencerScrubberStyle::FrameBlock)
3839     Записывает в ScrubTime значение ConvertFrameTime(ConvertFrameTime(ScrubTime, TickResolution, DisplayRate).FloorToFrame(), DisplayRate, TickResolution)
3841   Иначе
3844     Записывает в ScrubTime значение FFrameRate::Snap(ScrubTime, TickResolution, DisplayRate)
3848 Если (GetSequencerSettings()->GetIsSnapEnabled())
3850   Объявляет — using namespace UE::Sequencer;
3851   Объявляет — TViewModelPtr<IClockExtension> Clock = GetViewModel()->GetRootSequenceModel().ImplicitCast();
3852   Если (Clock.IsValid() && Clock->SupportsSnapping() && Clock->ShouldSnapFrameTime())
3854     Записывает в ScrubTime значение Clock->SnapFrameTime(ScrubTime)
```

<a id="sym-1091567"></a>

## FSequencer::ForceEvaluate

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3859 · function

```
void FSequencer::ForceEvaluate()
```

AST · строки 3859–3862

```
3861 Вызывает EvaluateInternal(PlayPosition.GetCurrentPositionAsRange())
```

<a id="sym-1091568"></a>

## FSequencer::EvaluateInternal

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3864 · function

```
void FSequencer::EvaluateInternal(FMovieSceneEvaluationRange InRange,bool bHasJumped)
```

AST · строки 3864–3919

```
3866 Объявляет — using namespace UE::MovieScene;
3869 Вызывает RootToUnwarpedLocalTransform.TransformTime(InRange.GetTime(), FTransformTimeParams().HarvestBreadcrumbs(CurrentTimeBreadcrumbs).IgnoreClamps())
3871 Если (!GlobalPlaybackWarpTransform.IsIdentity())
3873   Объявляет — TRange<FFrameTime> NewRange = GlobalPlaybackWarpTransform.ComputeTraversedHull(InRange.GetRange());
3874   Записывает в InRange значение FMovieSceneEvaluationRange(NewRange, InRange.GetFrameRate(), InRange.GetDirection())
3877 Записывает в LastEvaluatedLocalTime значение GetLocalTime().Time
3879 Если (Settings->ShouldCompileDirectorOnEvaluate())
3881   Вызывает RecompileDirtyDirectors()
3884 Записывает в bNeedsEvaluate значение false
3886 Вызывает UpdateCachedPlaybackContextAndClient()
3887 Если (EventContextsAttribute.IsBound())
3889   Вызывает CachedEventContexts.Reset()
3890   Перебор — for (UObject* Object : EventContextsAttribute.Get())
3892     Вызывает CachedEventContexts.Add(Object)
3896 Если (IMovieScenePlaybackClient* PlaybackClient = GetPlaybackClient())
3898   Вызывает PlaybackClient->WarpEvaluationRange(InRange)
3901 Объявляет — FMovieSceneContext Context = FMovieSceneContext(InRange, PlaybackState).SetIsSilent(SilentModeCount != 0);
3902 Вызывает Context.SetHasJumped(bHasJumped)
3905 Вызывает RootTemplateInstance.EvaluateSynchronousBlocking(Context)
3906 Вызывает SuppressAutoEvalSignature.Reset()
3908 Если (Settings->ShouldRerunConstructionScripts())
3910   Вызывает RerunConstructionScripts()
3913 Если (!IsInSilentMode())
3915   Вызывает OnGlobalTimeChangedDelegate.Broadcast()
3916   Вызывает GetRendererModule().InvalidatePathTracedOutput()
```

<a id="sym-1091569"></a>

## FSequencer::UpdateCachedPlaybackContextAndClient

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3921 · function

```
void FSequencer::UpdateCachedPlaybackContextAndClient()
```

AST с фрагментами · строки 3921–3948

```
3923 Объявляет — TWeakObjectPtr<UObject> NewPlaybackContext;
3924 Объявляет — TWeakInterfacePtr<IMovieScenePlaybackClient> NewPlaybackClient;
3926 Если (PlaybackContextAttribute.IsBound())
3928   Записывает в NewPlaybackContext значение PlaybackContextAttribute.Get()
3930 Если (PlaybackClientAttribute.IsBound())
3932   Записывает в NewPlaybackClient значение TWeakInterfacePtr<IMovieScenePlaybackClient>(PlaybackClientAttribute.Get())
3935 Если (CachedPlaybackContext != NewPlaybackContext || CachedPlaybackClient != NewPlaybackClient)
3937   Вызывает PrePossessionViewTargets.Reset()
3938   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS State.ClearObjectCaches(*this);
3940   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS RestorePreAnimatedState();
3943   Записывает в CachedPlaybackContext значение NewPlaybackContext
3944   Записывает в CachedPlaybackClient значение NewPlaybackClient
3946   Вызывает OnPlaybackContextChanged()
```

<a id="sym-1091570"></a>

## FSequencer::UpdateCachedCameraActors

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 3950 · function

```
void FSequencer::UpdateCachedCameraActors()
```

AST с фрагментами · строки 3950–4014

```
3952 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const uint32 CurrentStateSerial = State.GetSerialNumber();
3954 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (CurrentStateSerial == LastKnownStateSerial)
3957 Завершает вызов без значения
3960 Записывает в LastKnownStateSerial значение CurrentStateSerial
3961 Вызывает CachedCameraActors.Reset()
3963 Объявляет — TArray<FMovieSceneSequenceID> SequenceIDs;
3964 Вызывает SequenceIDs.Add(MovieSceneSequenceID::Root)
3965 Если (const FMovieSceneSequenceHierarchy* Hierarchy = RootTemplateInstance.GetHierarchy())
3967   Вызывает Hierarchy->AllSubSequenceIDs(SequenceIDs)
3970 Перебор — for (FMovieSceneSequenceID SequenceID : SequenceIDs)
3972   Если (UMovieSceneSequence* Sequence = RootTemplateInstance.GetSequence(SequenceID))
3974     Если (UMovieScene* MovieScene = Sequence->GetMovieScene())
3976       Объявляет — TArray<FGuid> BindingGuids;
3978       Цикл — for (uint32 SpawnableIndex = 0, SpawnableCount = MovieScene->GetSpawnableCount(); SpawnableIndex < SpawnableCount; ++SpawnableIndex)
3982         Объявляет — const FMovieSceneSpawnable& Spawnable = MovieScene->GetSpawnable(SpawnableIndex);
3983         Вызывает BindingGuids.Add(Spawnable.GetGuid())
3986       Цикл — for (uint32 PossessableIndex = 0, PossessableCount = MovieScene->GetPossessableCount(); PossessableIndex < PossessableCount; ++PossessableIndex)
3990         Объявляет — const FMovieScenePossessable& Possessable = MovieScene->GetPossessable(PossessableIndex);
3991         Вызывает BindingGuids.Add(Possessable.GetGuid())
3994       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const FMovieSceneObjectCache
3995       Записывает в & ObjectCache значение State.GetObjectCache(SequenceID)
3996       Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1091571"></a>

## FSequencer::ScrollIntoView

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4016 · function

```
void FSequencer::ScrollIntoView(float InLocalTime)
```

AST · строки 4016–4037

```
4018 Объявляет — float RangeOffset = CalculateAutoscrollEncroachment(InLocalTime).Get(0.f);
4021 Если (RangeOffset != 0.f)
4023   Объявляет — TRange<double> WorkingRange = GetClampRange();
4026   Если (TargetViewRange.GetLowerBoundValue() + RangeOffset < WorkingRange.GetLowerBoundValue())
4028     Записывает в RangeOffset значение WorkingRange.GetLowerBoundValue() - TargetViewRange.GetLowerBoundValue()
4030   Иначе
4030     Если (TargetViewRange.GetUpperBoundValue() + RangeOffset > WorkingRange.GetUpperBoundValue())
4032       Записывает в RangeOffset значение WorkingRange.GetUpperBoundValue() - TargetViewRange.GetUpperBoundValue()
4035   Вызывает SetViewRange(TRange<double>(TargetViewRange.GetLowerBoundValue() + RangeOffset, TargetViewRange.GetUpperBoundValue() + RangeOffset), EViewRangeInterpolation::Immediate)
```

<a id="sym-1091572"></a>

## FSequencer::UpdateAutoScroll

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4039 · function

```
void FSequencer::UpdateAutoScroll(double NewTime,float ThresholdPercentage)
```

AST · строки 4039–4085

```
4041 Если (!IsAutoScrollEnabled())
4043   Завершает вызов без значения
4046 Записывает в AutoscrollOffset значение CalculateAutoscrollEncroachment(NewTime, ThresholdPercentage)
4048 Если (!AutoscrollOffset.IsSet())
4050   Вызывает AutoscrubOffset.Reset()
4051   Завершает вызов без значения
4054 Объявляет — TRange<double> ViewRange = GetViewRange();
4055 Объявляет — const double Threshold = (ViewRange.GetUpperBoundValue() - ViewRange.GetLowerBoundValue()) * ThresholdPercentage;
4056 Объявляет — const bool bForwards = PlaybackSpeed > 0;
4058 Объявляет — const FQualifiedFrameTime LocalTime = GetLocalTime();
4061 Если (!AutoscrubOffset.IsSet())
4063   Если (AutoscrollOffset.GetValue() < 0 && LocalTime.AsSeconds() > ViewRange.GetLowerBoundValue() + Threshold)
4065     Вызывает SetLocalTimeLooped( (ViewRange.GetLowerBoundValue() + Threshold) * LocalTime.Rate, CurrentTimeBreadcrumbs, bForwards)
4067   Иначе
4067     Если (AutoscrollOffset.GetValue() > 0 && LocalTime.AsSeconds() < ViewRange.GetUpperBoundValue() - Threshold)
4069       Вызывает SetLocalTimeLooped( (ViewRange.GetUpperBoundValue() - Threshold) * LocalTime.Rate, CurrentTimeBreadcrumbs, bForwards)
4074 Объявляет — const FMovieSceneEditorData& EditorData = GetFocusedMovieSceneSequence()->GetMovieScene()->GetEditorData();
4075 Если (NewTime < EditorData.WorkStart + Threshold || NewTime > EditorData.WorkEnd - Threshold )
4079   Вызывает AutoscrubOffset.Reset()
4080   Завершает вызов без значения
4084 Записывает в AutoscrubOffset значение AutoscrollOffset
```

<a id="sym-1091573"></a>

## FSequencer::CalculateAutoscrollEncroachment

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4088 · function

```
TOptional<float> FSequencer::CalculateAutoscrollEncroachment(double NewTime,float ThresholdPercentage) const
```

AST · строки 4088–4110

```
4090 Операция — enum class EDirection { Positive, Negative }
4091 Объявляет — const EDirection Movement = NewTime - GetLocalTime().AsSeconds() >= 0 ? EDirection::Positive : EDirection::Negative;
4093 Объявляет — const TRange<double> CurrentRange = GetViewRange();
4094 Объявляет — const double RangeMin = CurrentRange.GetLowerBoundValue(), RangeMax = CurrentRange.GetUpperBoundValue();
4095 Объявляет — const double AutoScrollThreshold = (RangeMax - RangeMin) * ThresholdPercentage;
4097 Если (Movement == EDirection::Negative && NewTime < RangeMin + AutoScrollThreshold)
4100   Возвращает NewTime - (RangeMin + AutoScrollThreshold)
4103 Если (Movement == EDirection::Positive && NewTime > RangeMax - AutoScrollThreshold)
4106   Возвращает NewTime - (RangeMax - AutoScrollThreshold)
4109 Возвращает TOptional<float>()
```

<a id="sym-1091574"></a>

## FSequencer::AutoScrubToTime

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4113 · function

```
void FSequencer::AutoScrubToTime(FFrameTime DestinationTime)
```

AST · строки 4113–4116

```
4115 Записывает в AutoScrubTarget значение FAutoScrubTarget(DestinationTime, GetLocalTime().Time, FPlatformTime::Seconds())
```

<a id="sym-1091575"></a>

## FSequencer::SetPerspectiveViewportPossessionEnabled

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4118 · function

```
void FSequencer::SetPerspectiveViewportPossessionEnabled(bool bEnabled)
```

Выполняет присваивание bPerspectiveViewportPossessionEnabled из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4118–4121

```
4120 Записывает в bPerspectiveViewportPossessionEnabled значение bEnabled
```

<a id="sym-1091576"></a>

## FSequencer::SetPerspectiveViewportCameraCutEnabled

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4124 · function

```
void FSequencer::SetPerspectiveViewportCameraCutEnabled(bool bEnabled)
```

AST · строки 4124–4132

```
4126 Если (bPerspectiveViewportCameraCutEnabled == bEnabled)
4128   Завершает вызов без значения
4131 Записывает в bPerspectiveViewportCameraCutEnabled значение bEnabled
```

<a id="sym-1091577"></a>

## FSequencer::GetMovieRendererName

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4134 · function

```
FString FSequencer::GetMovieRendererName() const
```

AST · строки 4134–4147

```
4137 Объявляет — FString MovieRendererName = Settings->GetMovieRendererName();
4138 Объявляет — ISequencerModule& SequencerModule = FModuleManager::LoadModuleChecked<ISequencerModule>("Sequencer");
4139 Если (MovieRendererName.IsEmpty() && SequencerModule.GetMovieRendererNames().Num() > 0)
4141   Записывает в MovieRendererName значение SequencerModule.GetMovieRendererNames()[0]
4143   Вызывает Settings->SetMovieRendererName(MovieRendererName)
4146 Возвращает MovieRendererName
```

<a id="sym-1091578"></a>

## FSequencer::RenderMovie

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4149 · function

```
void FSequencer::RenderMovie(const TArray<UMovieSceneCinematicShotSection * > & InSections) const
```

AST · строки 4149–4162

```
4151 Объявляет — ISequencerModule& SequencerModule = FModuleManager::LoadModuleChecked<ISequencerModule>("Sequencer");
4152 Если (IMovieRendererInterface* MovieRenderer = SequencerModule.GetMovieRenderer(GetMovieRendererName()))
4154   Вызывает MovieRenderer->RenderMovie(GetRootMovieSceneSequence(), InSections)
4155   Завершает вызов без значения
4158 Если (InSections.Num() != 0)
4160   Вызывает RenderMovieInternal(InSections[0]->GetRange(), true)
```

<a id="sym-1091579"></a>

## FSequencer::RenderMovieInternal

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4164 · function

```
void FSequencer::RenderMovieInternal(TRange<FFrameNumber> Range,bool bSetFrameOverrides) const
```

AST · строки 4164–4285

```
4166 Объявляет — using namespace UE::MovieScene;
4168 Объявляет — ISequencerModule& SequencerModule = FModuleManager::LoadModuleChecked<ISequencerModule>("Sequencer");
4169 Если (IMovieRendererInterface* MovieRenderer = SequencerModule.GetMovieRenderer(GetMovieRendererName()))
4171   Объявляет — TArray<UMovieSceneCinematicShotSection*> ShotSections;
4172   Если (UMovieSceneCinematicShotSection* ShotSection = Cast<UMovieSceneCinematicShotSection>(FindSubSection(GetFocusedTemplateID())))
4174     Вызывает ShotSections.Add(ShotSection)
4177   Вызывает MovieRenderer->RenderMovie(GetRootMovieSceneSequence(), ShotSections)
4178   Завершает вызов без значения
4181 Если (Range.GetLowerBound().IsOpen() || Range.GetUpperBound().IsOpen())
4183   Записывает в Range значение TRange<FFrameNumber>::Hull(Range, GetPlaybackRange())
4187 Если (GetRootMovieSceneSequence() != GetFocusedMovieSceneSequence())
4189   Записывает в bSetFrameOverrides значение true
4191   Если (const FMovieSceneSubSequenceData* SubSequenceData = RootTemplateInstance.FindSubData(GetFocusedTemplateID()))
4193     Объявляет — auto Visit = [&Range](TRange<FFrameTime> RootRange) { Range = ConvertToDiscreteRange(RootRange); return false; };
4198     Вызывает SubSequenceData->RootToSequenceTransform.Inverse().TransformFiniteRangeWithinRange(ConvertToFrameTimeRange(Range), Visit, CurrentTimeBreadcrumbs, CurrentTimeBreadcrumbs)
4202 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
4205 Объявляет — UAutomatedLevelSequenceCapture* MovieSceneCapture = NewObject<UAutomatedLevelSequenceCapture>(GetTransientPackage(), UAutomatedLevelSequenceCapture::StaticClass(), UMovieSceneCapture::MovieSceneCaptureUIName, RF_Transient);
4206 Вызывает MovieSceneCapture->LoadFromConfig()
4209 Записывает в MovieSceneCapture->LevelSequenceAsset значение GetRootMovieSceneSequence()->GetMovieScene()->GetOuter()->GetPathName()
4211 Объявляет — FFrameRate DisplayRate = GetFocusedDisplayRate();
4212 Объявляет — FFrameRate TickResolution = GetFocusedTickResolution();
4214 Записывает в MovieSceneCapture->Settings.FrameRate значение DisplayRate
4215 Записывает в MovieSceneCapture->Settings.ZeroPadFrameNumbers значение Settings->GetZeroPadFrames()
4216 Записывает в MovieSceneCapture->Settings.bUseRelativeFrameNumbers значение false
4218 Объявляет — FFrameNumber StartFrame = UE::MovieScene::DiscreteInclusiveLower(Range);
4219 Объявляет — FFrameNumber EndFrame = UE::MovieScene::DiscreteExclusiveUpper(Range);
4221 Объявляет — FFrameNumber RoundedStartFrame = FFrameRate::TransformTime(StartFrame, TickResolution, DisplayRate).CeilToFrame();
4222 Объявляет — FFrameNumber RoundedEndFrame = FFrameRate::TransformTime(EndFrame, TickResolution, DisplayRate).CeilToFrame();
4224 Если (bSetFrameOverrides)
4226   Вызывает MovieSceneCapture->SetFrameOverrides(RoundedStartFrame, RoundedEndFrame)
4228 Иначе
4230   Если (!MovieSceneCapture->bUseCustomStartFrame)
4232     Записывает в MovieSceneCapture->CustomStartFrame значение RoundedStartFrame
4235   Если (!MovieSceneCapture->bUseCustomEndFrame)
4237     Записывает в MovieSceneCapture->CustomEndFrame значение RoundedEndFrame
4243 Объявляет — USequencerSettings* LocalSettings = Settings;
4245 Объявляет — TAttribute<EFrameNumberDisplayFormats> GetDisplayFormatAttr = MakeAttributeLambda( [LocalSettings] { if (LocalSettings) { return LocalSettings->GetTimeDisplayFormat(); } return EFrameNumberDisplayFormats::Frames; } );
4256 Объявляет — TAttribute<uint8> GetZeroPadFramesAttr = MakeAttributeLambda( [LocalSettings]()->uint8 { if (LocalSettings) { return LocalSettings->GetZeroPadFrames(); } return 0; } );
4270 Объявляет — TAttribute<FFrameRate> GetFrameRateAttr = MakeAttributeLambda( [MovieSceneCapture] { if (MovieSceneCapture) { return MovieSceneCapture->GetSettings().FrameRate; } return FFrameRate(30, 1); } );
4282 Объявляет — TSharedPtr<INumericTypeInterface<double>> MovieSceneCaptureNumericInterface = MakeShareable(new FFrameNumberInterface(GetDisplayFormatAttr, GetZeroPadFramesAttr, GetFrameRateAttr, GetFrameRateAttr));
4284 Вызывает IMovieSceneCaptureDialogModule::Get().OpenDialog(LevelEditorModule.GetLevelEditorTabManager().ToSharedRef(), MovieSceneCapture, MovieSceneCaptureNumericInterface)
```

<a id="sym-1091580"></a>

## FSequencer::RenderMovieInternal::__anon4dfadc5b0f02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4194 · function

```
FSequencer::RenderMovieInternal::__anon4dfadc5b0f02(TRange<FFrameTime> RootRange)
```

Лямбда AST · строки 4194–4197

```
4193 Захват лямбды — [&Range]
4195 Записывает в Range значение ConvertToDiscreteRange(RootRange)
4196 Возвращает false
```

<a id="sym-1091581"></a>

## FSequencer::RenderMovieInternal::__anon4dfadc5b1002

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4247 · function

```
FSequencer::RenderMovieInternal::__anon4dfadc5b1002
```

Лямбда AST · строки 4247–4253

```
4246 Захват лямбды — [LocalSettings]
4248 Если (LocalSettings)
4250   Возвращает LocalSettings->GetTimeDisplayFormat()
4252 Возвращает EFrameNumberDisplayFormats::Frames
```

<a id="sym-1091582"></a>

## FSequencer::RenderMovieInternal::__anon4dfadc5b1102

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4258 · function

```
uint8 FSequencer::RenderMovieInternal::__anon4dfadc5b1102()
```

Лямбда AST · строки 4258–4264

```
4257 Захват лямбды — [LocalSettings]
4259 Если (LocalSettings)
4261   Возвращает LocalSettings->GetZeroPadFrames()
4263 Возвращает 0
```

<a id="sym-1091583"></a>

## FSequencer::RenderMovieInternal::__anon4dfadc5b1202

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4272 · function

```
FSequencer::RenderMovieInternal::__anon4dfadc5b1202
```

Лямбда AST · строки 4272–4278

```
4271 Захват лямбды — [MovieSceneCapture]
4273 Если (MovieSceneCapture)
4275   Возвращает MovieSceneCapture->GetSettings().FrameRate
4277 Возвращает FFrameRate(30, 1)
```

<a id="sym-1091584"></a>

## FSequencer::EnterSilentMode

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4287 · function

```
void FSequencer::EnterSilentMode()
```

AST · строки 4287–4290

```
4289 Операция — ++SilentModeCount
```

<a id="sym-1091585"></a>

## FSequencer::ExitSilentMode

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4292 · function

```
void FSequencer::ExitSilentMode()
```

AST · строки 4292–4296

```
4294 Операция — --SilentModeCount
4295 Вызывает ensure(SilentModeCount >= 0)
```

<a id="sym-1091586"></a>

## FSequencer::OnActorAddedToSequencer

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4298 · function

```
ISequencer::FOnActorAddedToSequencer & FSequencer::OnActorAddedToSequencer()
```

Границы Ctags · строки 4298–4301

```
4300 Возвращает OnActorAddedToSequencerEvent
```

<a id="sym-1091587"></a>

## FSequencer::OnPreSave

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4303 · function

```
ISequencer::FOnPreSave & FSequencer::OnPreSave()
```

Границы Ctags · строки 4303–4306

```
4305 Возвращает OnPreSaveEvent
```

<a id="sym-1091588"></a>

## FSequencer::OnPostSave

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4308 · function

```
ISequencer::FOnPostSave & FSequencer::OnPostSave()
```

Границы Ctags · строки 4308–4311

```
4310 Возвращает OnPostSaveEvent
```

<a id="sym-1091589"></a>

## FSequencer::OnPreNavigateToSequence

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4313 · function

```
ISequencer::FOnPreNavigateToSequence & FSequencer::OnPreNavigateToSequence()
```

Границы Ctags · строки 4313–4316

```
4315 Возвращает OnPreNavigateToSequenceEvent
```

<a id="sym-1091590"></a>

## FSequencer::OnActivateSequence

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4318 · function

```
ISequencer::FOnActivateSequence & FSequencer::OnActivateSequence()
```

Границы Ctags · строки 4318–4321

```
4320 Возвращает OnActivateSequenceEvent
```

<a id="sym-1091591"></a>

## FSequencer::OnCameraCut

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4323 · function

```
ISequencer::FOnCameraCut & FSequencer::OnCameraCut()
```

Границы Ctags · строки 4323–4326

```
4325 Возвращает OnCameraCutEvent
```

<a id="sym-1091592"></a>

## FSequencer::AddNumericTypeInterface

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4328 · function

```
void FSequencer::AddNumericTypeInterface(TSharedRef<UE::Sequencer::FSequencerNumericTypeInterface> InNumericTypeInterface)
```

Передаёт управление NumericTypeInterfaces.AddUnique с аргументами InNumericTypeInterface. Сам вызов записан как отдельная инструкция.

AST · строки 4328–4331

```
4330 Вызывает NumericTypeInterfaces.AddUnique(InNumericTypeInterface)
```

<a id="sym-1091593"></a>

## FSequencer::RemoveNumericTypeInterface

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4333 · function

```
void FSequencer::RemoveNumericTypeInterface(TSharedRef<UE::Sequencer::FSequencerNumericTypeInterface> InNumericTypeInterface)
```

Передаёт управление NumericTypeInterfaces.Remove с аргументами InNumericTypeInterface. Сам вызов записан как отдельная инструкция.

AST · строки 4333–4336

```
4335 Вызывает NumericTypeInterfaces.Remove(InNumericTypeInterface)
```

<a id="sym-1091594"></a>

## FSequencer::GetNumericTypeInterfaces

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4338 · function

```
TArrayView<const TSharedRef<UE::Sequencer::FSequencerNumericTypeInterface>> FSequencer::GetNumericTypeInterfaces() const
```

AST · строки 4338–4341

```
4340 Возвращает NumericTypeInterfaces
```

<a id="sym-1091595"></a>

## FSequencer::GetNumericTypeInterface

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4343 · function

```
TSharedPtr<INumericTypeInterface<double>> FSequencer::GetNumericTypeInterface(UE::Sequencer::ENumericIntent Intent) const
```

AST · строки 4343–4364

```
4345 Объявляет — TSharedPtr<INumericTypeInterface<double>> Result;
4347 Объявляет — int32 Score = MIN_int32;
4348 Перебор — for (TSharedRef<UE::Sequencer::FSequencerNumericTypeInterface> Interface : NumericTypeInterfaces)
4350   Если (Interface->Intent != Intent)
4352     Переходит к следующей итерации — continue;
4354   Объявляет — const int32 ThisScore = Interface->GetRelevancyScore(*this, nullptr);
4355   Если (ThisScore > Score)
4357     Записывает в Result значение Interface->Interface
4358     Записывает в Score значение ThisScore
4362 Вызывает check(Result)
4363 Возвращает Result.ToSharedRef()
```

<a id="sym-1091596"></a>

## FSequencer::MakeFrameNumberDetailsCustomization

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4366 · function

```
TSharedRef<IPropertyTypeCustomization> FSequencer::MakeFrameNumberDetailsCustomization()
```

AST · строки 4366–4369

```
4368 Возвращает MakeShared<FFrameNumberDetailsCustomization>(TWeakPtr<ISequencer>(AsShared()))
```

<a id="sym-1091597"></a>

## FSequencer::MakeTimeRange

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4371 · function

```
TSharedRef<SWidget> FSequencer::MakeTimeRange(const TSharedRef<SWidget> & InnerContent,bool bShowWorkingRange,bool bShowViewRange,bool bShowPlaybackRange)
```

Возвращает результат SequencerWidget->MakeTimeRange с аргументами InnerContent, bShowWorkingRange, bShowViewRange, bShowPlaybackRange. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4371–4374

```
4373 Возвращает SequencerWidget->MakeTimeRange(InnerContent, bShowWorkingRange, bShowViewRange, bShowPlaybackRange)
```

<a id="sym-1091598"></a>

## FSequencer::FindUnspawnedObjectGuid

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4377 · function

```
FGuid FSequencer::FindUnspawnedObjectGuid(UObject & InObject)
```

AST с фрагментами · строки 4377–4441

```
4379 Если (UMovieSceneSequence* FocusedMovieSceneSequence = GetFocusedMovieSceneSequence())
4381   Объявляет — UMovieScene* MovieScene = FocusedMovieSceneSequence->GetMovieScene();
4384   Объявляет — UObject* ParentObject = FocusedMovieSceneSequence->GetParentObject(&InObject);
4385   Если (ParentObject && FMovieSceneSpawnable::IsSpawnableTemplate(*ParentObject))
4387     Объявляет — FMovieSceneSpawnable* ParentSpawnable = MovieScene->FindSpawnable([&](FMovieSceneSpawnable& InSpawnable){ return InSpawnable.GetObjectTemplate() == ParentObject; });
4391     Если (ParentSpawnable)
4396       Перебор — for (const FGuid& ChildGuid : ParentSpawnable->GetChildPossessables())
4398         Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TArrayView<TWeakObjectPtr<>> BoundObjects = State.FindBoundObjects(ChildGuid, GetFocusedTemplateID(), GetSharedPlaybackState());
4400         Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS const bool bHasObject = BoundObjects.Contains(&InObject);
4402         Если (bHasObject)
4404           Возвращает ChildGuid
4409   Иначе
4409     Если (FMovieSceneSpawnable::IsSpawnableTemplate(InObject))
4411       Объявляет — FMovieSceneSpawnable* SpawnableByArchetype = MovieScene->FindSpawnable([&](FMovieSceneSpawnable& InSpawnable){ return InSpawnable.GetObjectTemplate() == &InObject; });
4415       Если (SpawnableByArchetype)
4417         Возвращает SpawnableByArchetype->GetGuid()
4421       Если (const FMovieSceneBindingReferences* BindingReferences = FocusedMovieSceneSequence->GetBindingReferences())
4423         Перебор — for (const FMovieSceneBindingReference& BindingReference : BindingReferences->GetAllReferences())
4425           Если (BindingReference.CustomBinding)
4427             Если (UMovieSceneSpawnableBindingBase* SpawnableBinding = BindingReference.CustomBinding->AsSpawnable(GetSharedPlaybackState()))
4429               Если (SpawnableBinding->SupportsObjectTemplates() && SpawnableBinding->GetObjectTemplate() == &InObject)
4431                 Возвращает BindingReference.ID
4440 Возвращает FGuid()
```

<a id="sym-1091599"></a>

## FSequencer::FindUnspawnedObjectGuid::__anon4dfadc5b1302

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4387 · function

```
FSequencer::FindUnspawnedObjectGuid::__anon4dfadc5b1302(FMovieSceneSpawnable& InSpawnable)
```

Лямбда AST · строки 4387–4389

```
4387 Захват лямбды — [&]
4388 Возвращает InSpawnable.GetObjectTemplate() == ParentObject
```

<a id="sym-1091600"></a>

## FSequencer::FindUnspawnedObjectGuid::__anon4dfadc5b1402

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4411 · function

```
FSequencer::FindUnspawnedObjectGuid::__anon4dfadc5b1402(FMovieSceneSpawnable& InSpawnable)
```

Лямбда AST · строки 4411–4413

```
4411 Захват лямбды — [&]
4412 Возвращает InSpawnable.GetObjectTemplate() == &InObject
```

<a id="sym-1091601"></a>

## FSequencer::DestroySequencerWidget

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4443 · function

```
void FSequencer::DestroySequencerWidget()
```

AST · строки 4443–4460

```
4445 Объявляет — const TWeakPtr<SSequencer> WeakSequencerWidget = SequencerWidget.ToWeakPtr();
4447 Если (SequencerWidget)
4449   Вызывает SequencerWidget.Reset()
4452 Если (SequencerWrapperWidget)
4454   Вызывает SequencerWrapperWidget->DestroySequencerWidget()
4455   Вызывает SequencerWrapperWidget.Reset()
4459 Вызывает ensure(!WeakSequencerWidget.IsValid())
```

<a id="sym-1091602"></a>

## FSequencer::CreateFoldersRecursively

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4462 · function

```
UMovieSceneFolder * FSequencer::CreateFoldersRecursively(const TArray<FName> & FolderPath,int32 FolderPathIndex,UMovieScene * OwningMovieScene,UMovieSceneFolder * ParentFolder,TArrayView<UMovieSceneFolder * const> FoldersToSearch)
```

AST · строки 4462–4512

```
4465 Если (FolderPath.Num() == 0)
4467   Возвращает ParentFolder
4470 Вызывает check(FolderPathIndex < FolderPath.Num())
4473 Объявляет — UMovieSceneFolder* FolderToUse = nullptr;
4474 Объявляет — FName DesiredFolderName = FolderPath[FolderPathIndex];
4476 Перебор — for (UMovieSceneFolder* Folder : FoldersToSearch)
4478   Если (Folder->GetFolderName() == DesiredFolderName)
4480     Записывает в FolderToUse значение Folder
4481     Выходит из ближайшего цикла или switch — break;
4486 Если (FolderToUse == nullptr)
4488   Записывает в FolderToUse значение NewObject<UMovieSceneFolder>(OwningMovieScene, NAME_None, RF_Transactional)
4489   Вызывает FolderToUse->SetFolderName(DesiredFolderName)
4490   Если (ParentFolder)
4493     Вызывает ParentFolder->AddChildFolder(FolderToUse)
4495   Иначе
4498     Вызывает OwningMovieScene->Modify()
4499     Вызывает OwningMovieScene->AddRootFolder(FolderToUse)
4504 Операция — FolderPathIndex++
4505 Если (FolderPathIndex < FolderPath.Num())
4507   Возвращает CreateFoldersRecursively(FolderPath, FolderPathIndex, OwningMovieScene, FolderToUse, FolderToUse->GetChildFolders())
4511 Возвращает FolderToUse
```

<a id="sym-1091603"></a>

## FSequencer::GetHandleToObject

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4514 · function

```
FGuid FSequencer::GetHandleToObject(UObject * Object,bool bCreateHandleIfMissing,const FName & CreatedFolderName)
```

AST · строки 4514–4603

```
4516 Объявляет — using namespace UE::Sequencer;
4518 Если (Object == nullptr)
4520   Возвращает FGuid()
4523 Объявляет — UMovieSceneSequence* FocusedMovieSceneSequence = GetFocusedMovieSceneSequence();
4524 Объявляет — UMovieScene* FocusedMovieScene = FocusedMovieSceneSequence ? FocusedMovieSceneSequence->GetMovieScene() : nullptr;
4526 Если (!FocusedMovieScene)
4528   Возвращает FGuid()
4531 Если (FocusedMovieScene->IsReadOnly())
4533   Возвращает FGuid()
4536 Объявляет — ISequencerModule& Module = FModuleManager::Get().LoadModuleChecked<ISequencerModule>("Sequencer");
4537 Если (TSharedPtr<IObjectSchema> Schema = Module.FindObjectSchema(Object))
4539   Записывает в Object значение Schema->GetRedirectedBoundObject(Object)
4540   Если (!Object)
4542     Возвращает FGuid()
4547 Объявляет — FGuid ObjectGuid = bCreateHandleIfMissing ? FindObjectId(*Object, ActiveTemplateIDs.Top()) : FindCachedObjectId(*Object, ActiveTemplateIDs.Top());
4551 Если (ObjectGuid.IsValid())
4554   Если (MovieSceneHelpers::IsBoundToAnySpawnable(FocusedMovieSceneSequence, ObjectGuid, GetSharedPlaybackState()))
4556     Возвращает ObjectGuid
4561   Объявляет — FMovieScenePossessable* Possessable = FocusedMovieScene->FindPossessable(ObjectGuid);
4562   Если (Possessable == nullptr)
4564     Вызывает FocusedMovieSceneSequence->UnbindPossessableObjects(ObjectGuid)
4565     Вызывает ObjectGuid.Invalidate()
4568 Иначе
4570   Записывает в ObjectGuid значение FindUnspawnedObjectGuid(*Object)
4573 Если (ObjectGuid.IsValid() || IsReadOnly())
4575   Возвращает ObjectGuid
4578 Если (bCreateHandleIfMissing)
4580   Объявляет — UObject* PlaybackContext = PlaybackContextAttribute.Get(nullptr);
4581   Если (FocusedMovieSceneSequence->CanPossessObject(*Object, PlaybackContext))
4583     Записывает в ObjectGuid значение FSequencerUtilities::CreateBinding(AsShared(), *Object)
4585     Если (CreatedFolderName != NAME_None)
4588       Объявляет — FMovieScenePossessable* Possessable = FocusedMovieScene->FindPossessable(ObjectGuid);
4589       Если (!Possessable || !Possessable->GetParent().IsValid())
4591         Объявляет — UMovieSceneFolder* Folder = FSequencer::CreateFoldersRecursively(TArray<FName>{ CreatedFolderName }, 0, FocusedMovieScene, nullptr, FocusedMovieScene->GetRootFolders());
4592         Если (Folder)
4594           Вызывает Folder->AddChildObjectBinding(ObjectGuid)
4599     Вызывает NotifyMovieSceneDataChanged( EMovieSceneDataChangeType::MovieSceneStructureItemAdded )
4602 Возвращает ObjectGuid
```

<a id="sym-1091604"></a>

## FSequencer::GetObjectChangeListener

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4606 · function

```
ISequencerObjectChangeListener & FSequencer::GetObjectChangeListener()
```

Границы Ctags · строки 4606–4609

```
4608 Возвращает *ObjectChangeListener
```

<a id="sym-1091605"></a>

## FSequencer::GetPropertyKeyedStatusHandler

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4611 · function

```
ISequencerPropertyKeyedStatusHandler & FSequencer::GetPropertyKeyedStatusHandler()
```

Границы Ctags · строки 4611–4614

```
4613 Возвращает *PropertyKeyedStatusHandler
```

<a id="sym-1091606"></a>

## FSequencer::GetTopTimeSliderWidget

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4616 · function

```
TSharedPtr<class ITimeSlider> FSequencer::GetTopTimeSliderWidget() const
```

Возвращает результат SequencerWidget->GetTopTimeSliderWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4616–4619

```
4618 Возвращает SequencerWidget->GetTopTimeSliderWidget()
```

<a id="sym-1091607"></a>

## FSequencer::UpdateLevelViewportClientsActorLocks

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4621 · function

```
void FSequencer::UpdateLevelViewportClientsActorLocks()
```

AST · строки 4621–4662

```
4625 Объявляет — const ALevelSequenceActor* LevelSequenceActor = Cast<ALevelSequenceActor>(GetPlaybackClient());
4626 Если (LevelSequenceActor == nullptr)
4628   Завершает вызов без значения
4631 Объявляет — TOptional<EAspectRatioAxisConstraint> AspectRatioAxisConstraint;
4632 Если (LevelSequenceActor->CameraSettings.bOverrideAspectRatioAxisConstraint)
4634   Записывает в AspectRatioAxisConstraint значение LevelSequenceActor->CameraSettings.AspectRatioAxisConstraint
4637 Перебор — for (FLevelEditorViewportClient* LevelVC : GEditor->GetLevelViewportClients())
4639   Если (LevelVC != nullptr)
4643     Объявляет — FLevelViewportActorLock& ActorLock = LevelVC->GetActorLock();
4644     Если (AActor* LockedActor = ActorLock.GetLockedActor())
4646       Если (CachedCameraActors.Find(LockedActor))
4648         Записывает в ActorLock.AspectRatioAxisConstraint значение AspectRatioAxisConstraint
4652     Если (IsPerspectiveViewportCameraCutEnabled())
4654       Объявляет — FLevelViewportActorLock& CinematicLock = LevelVC->GetCinematicActorLock();
4655       Если (AActor* LockedActor = CinematicLock.GetLockedActor())
4657         Записывает в CinematicLock.AspectRatioAxisConstraint значение AspectRatioAxisConstraint
```

<a id="sym-1091608"></a>

## FSequencer::GetCameraObjectBindings

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4664 · function

```
void FSequencer::GetCameraObjectBindings(TArray<FGuid> & OutBindingIDs)
```

Передаёт управление CachedCameraActors.GenerateValueArray с аргументами OutBindingIDs. Сам вызов записан как отдельная инструкция.

AST · строки 4664–4667

```
4666 Вызывает CachedCameraActors.GenerateValueArray(OutBindingIDs)
```

<a id="sym-1091609"></a>

## FSequencer::NotifyBindingsChanged

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4669 · function

```
void FSequencer::NotifyBindingsChanged()
```

AST · строки 4669–4674

```
4671 Вызывает ISequencer::NotifyBindingsChanged()
4673 Вызывает OnMovieSceneBindingsChangedDelegate.Broadcast()
```

<a id="sym-1091610"></a>

## FSequencer::SetViewportSettings

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4677 · function

```
void FSequencer::SetViewportSettings(const TMap<FViewportClient *,EMovieSceneViewportParams> & ViewportParamsMap)
```

AST · строки 4677–4717

```
4679 Если (!IsPerspectiveViewportPossessionEnabled())
4681   Завершает вызов без значения
4684 Перебор — for (FLevelEditorViewportClient* LevelVC : GEditor->GetLevelViewportClients())
4686   Если (LevelVC)
4688     Если (LevelVC->AllowsCinematicControl())
4690       Если (ViewportParamsMap.Contains(LevelVC))
4692         Объявляет — const EMovieSceneViewportParams* ViewportParams = ViewportParamsMap.Find(LevelVC);
4693         Если (ViewportParams->SetWhichViewportParam & EMovieSceneViewportParams::SVP_FadeAmount)
4695           Записывает в LevelVC->FadeAmount значение ViewportParams->FadeAmount
4696           Записывает в LevelVC->bEnableFading значение true
4698         Если (ViewportParams->SetWhichViewportParam & EMovieSceneViewportParams::SVP_FadeColor)
4700           Записывает в LevelVC->FadeColor значение ViewportParams->FadeColor
4701           Записывает в LevelVC->bEnableFading значение true
4703         Если (ViewportParams->SetWhichViewportParam & EMovieSceneViewportParams::SVP_ColorScaling)
4705           Записывает в LevelVC->bEnableColorScaling значение ViewportParams->bEnableColorScaling
4706           Записывает в LevelVC->ColorScale значение ViewportParams->ColorScale
4710     Иначе
4712       Записывает в LevelVC->bEnableFading значение false
4713       Записывает в LevelVC->bEnableColorScaling значение false
```

<a id="sym-1091611"></a>

## FSequencer::GetViewportSettings

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4720 · function

```
void FSequencer::GetViewportSettings(TMap<FViewportClient *,EMovieSceneViewportParams> & ViewportParamsMap) const
```

AST · строки 4720–4734

```
4722 Перебор — for (FLevelEditorViewportClient* LevelVC : GEditor->GetLevelViewportClients())
4724   Если (LevelVC && LevelVC->AllowsCinematicControl())
4726     Объявляет — EMovieSceneViewportParams ViewportParams;
4727     Записывает в ViewportParams.FadeAmount значение LevelVC->FadeAmount
4728     Записывает в ViewportParams.FadeColor значение FLinearColor(LevelVC->FadeColor)
4729     Записывает в ViewportParams.ColorScale значение LevelVC->ColorScale
4731     Вызывает ViewportParamsMap.Add(LevelVC, ViewportParams)
```

<a id="sym-1091612"></a>

## FSequencer::ConstructEntitySystemLinker

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4736 · function

```
UMovieSceneEntitySystemLinker * FSequencer::ConstructEntitySystemLinker()
```

AST · строки 4736–4748

```
4738 Объявляет — UObject* PlaybackContext = GetPlaybackContext();
4739 Объявляет — UWorld* World = PlaybackContext ? PlaybackContext->GetWorld() : nullptr;
4741 Объявляет — UObject* Outer = GetTransientPackage();
4742 Объявляет — FName EntitySystemLinkerName = MakeUniqueObjectName(Outer, UMovieSceneEntitySystemLinker::StaticClass(), TEXT("SequencerEntitySystemLinker"));
4743 Объявляет — UMovieSceneEntitySystemLinker* EntitySystemLinker = NewObject<UMovieSceneEntitySystemLinker>(Outer, EntitySystemLinkerName);
4745 Вызывает EntitySystemLinker->SetWorld(World)
4746 Вызывает EntitySystemLinker->SetLinkerRole(UE::MovieScene::EEntitySystemLinkerRole::Standalone)
4747 Возвращает EntitySystemLinker
```

<a id="sym-1091613"></a>

## FSequencer::GetPlaybackStatus

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4750 · function

```
EMovieScenePlayerStatus::Type FSequencer::GetPlaybackStatus() const
```

AST · строки 4750–4753

```
4752 Возвращает PlaybackState
```

<a id="sym-1091614"></a>

## FSequencer::SetPlaybackStatus

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4756 · function

```
void FSequencer::SetPlaybackStatus(EMovieScenePlayerStatus::Type InPlaybackStatus)
```

AST · строки 4756–4818

```
4758 Записывает в PlaybackState значение InPlaybackStatus
4759 Вызывает PauseOnFrame.Reset()
4762 Объявляет — ESequencerState SequencerState = ESS_None;
4763 Если (InPlaybackStatus == EMovieScenePlayerStatus::Playing)
4765   Записывает в SequencerState значение ESS_Playing
4767 Иначе
4767   Если (InPlaybackStatus == EMovieScenePlayerStatus::Stopped || InPlaybackStatus == EMovieScenePlayerStatus::Scrubbing || InPlaybackStatus == EMovieScenePlayerStatus::Stepping)
4772     Записывает в TimeControllerState значение ETimeControllerState::ReadyToPlay
4773     Записывает в SequencerState значение ESS_Paused
4776 Перебор — for (FLevelEditorViewportClient* LevelVC : GEditor->GetLevelViewportClients())
4778   Если (LevelVC && LevelVC->AllowsCinematicControl())
4780     Вызывает LevelVC->ViewState.GetReference()->SetSequencerState(SequencerState)
4784 Если (InPlaybackStatus == EMovieScenePlayerStatus::Playing)
4786   Если (Settings->GetCleanPlaybackMode())
4788     Вызывает CachedViewState.StoreViewState()
4792   Если (PlayPosition.GetEvaluationType() == EMovieSceneEvaluationType::FrameLocked)
4794     Если (!OldMaxTickRate.IsSet())
4796       Записывает в OldMaxTickRate значение GEngine->GetMaxFPS()
4799     Вызывает GEngine->SetMaxFPS(1.f / PlayPosition.GetInputRate().AsInterval())
4802 Иначе
4804   Вызывает CachedViewState.RestoreViewState()
4806   Вызывает StopAutoscroll()
4808   Если (OldMaxTickRate.IsSet())
4810     Вызывает GEngine->SetMaxFPS(OldMaxTickRate.GetValue())
4811     Вызывает OldMaxTickRate.Reset()
4814   Записывает в ShuttleMultiplier значение 0
4817 Вызывает TimeController->PlayerStatusChanged(PlaybackState, GetGlobalTime())
```

<a id="sym-1091615"></a>

## FSequencer::AddReferencedObjects

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4820 · function

```
void FSequencer::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 4820–4835

```
4822 Вызывает Collector.AddReferencedObject( CompiledDataManager )
4823 Вызывает Collector.AddReferencedObject( Settings )
4824 Вызывает Collector.AddReferencedObject( TracksSettings )
4825 Если (TimeUndoRedoHandler.UndoRedoProxy)
4827   Вызывает Collector.AddReferencedObject(TimeUndoRedoHandler.UndoRedoProxy)
4829 Если (RootSequence.Get())
4831   Вызывает Collector.AddReferencedObject( RootSequence )
4834 Вызывает Collector.AddPropertyReferences(FMovieSceneRootEvaluationTemplateInstance::StaticStruct(), &RootTemplateInstance, nullptr)
```

<a id="sym-1091616"></a>

## FSequencer::GetReferencerName

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4837 · function

```
FString FSequencer::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FSequencer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4837–4840

```
4839 Возвращает TEXT("FSequencer")
```

<a id="sym-1091617"></a>

## FSequencer::ResetPerMovieSceneData

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4842 · function

```
void FSequencer::ResetPerMovieSceneData()
```

AST · строки 4842–4870

```
4844 Объявляет — using namespace UE::Sequencer;
4847 Вызывает ViewModel->GetSelection()->Empty()
4850 Объявляет — UMovieSceneSequence* CurrentSequence = GetFocusedMovieSceneSequence();
4851 Объявляет — TSharedPtr<FSequenceModel> RootSequenceModel = ViewModel->GetRootModel().ImplicitCast();
4852 Вызывает RootSequenceModel->SetSequence(CurrentSequence, ActiveTemplateIDs.Top())
4854 Вызывает RefreshTree()
4856 Вызывает UpdateTimeBoundsToFocusedMovieScene()
4858 Вызывает SuppressAutoEvalSignature.Reset()
4860 Перебор — for (TSharedRef<UE::Sequencer::FSequencerNumericTypeInterface> Interface : GetNumericTypeInterfaces())
4862   Если (Interface->Interface->GetOnSettingChanged() != nullptr)
4864     Вызывает Interface->Interface->GetOnSettingChanged()->Broadcast()
```

<a id="sym-1091618"></a>

## FSequencer::RefreshUI

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4872 · function

```
void FSequencer::RefreshUI()
```

AST · строки 4872–4886

```
4874 Объявляет — using namespace UE::Sequencer;
4876 Вызывает ViewModel->GetSelection()->Empty()
4878 Объявляет — UMovieSceneSequence* FocusedSequence = GetFocusedMovieSceneSequence();
4879 Объявляет — FMovieSceneSequenceID SequenceID = GetFocusedTemplateID();
4881 Объявляет — TSharedPtr<FSequenceModel> RootSequenceModel = ViewModel->GetRootModel().ImplicitCast();
4882 Вызывает RootSequenceModel->SetSequence(nullptr, MovieSceneSequenceID::Root)
4883 Вызывает RootSequenceModel->SetSequence(FocusedSequence, SequenceID)
4885 Вызывает RefreshTree()
```

<a id="sym-1091619"></a>

## FSequencer::MakeTransportControls

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4888 · function

```
TSharedRef<SWidget> FSequencer::MakeTransportControls(bool bExtended)
```

AST · строки 4888–4931

```
4890 Объявляет — FEditorWidgetsModule& EditorWidgetsModule = FModuleManager::Get().LoadModuleChecked<FEditorWidgetsModule>( "EditorWidgets" );
4892 Объявляет — FTransportControlArgs TransportControlArgs;
4894 Вызывает TransportControlArgs.WidgetsToCreate.Add(FTransportControlWidget(FOnMakeTransportWidget::CreateSP(this, &FSequencer::OnCreateTransportRecord)))
4896 Вызывает TransportControlArgs.OnBackwardEnd.BindSP( this, &FSequencer::OnJumpToStart )
4897 Вызывает TransportControlArgs.OnBackwardStep.BindSP( this, &FSequencer::OnStepBackward, FFrameNumber(1) )
4898 Вызывает TransportControlArgs.OnForwardPlay.BindSP( this, &FSequencer::OnPlayForward, true )
4899 Вызывает TransportControlArgs.OnBackwardPlay.BindSP( this, &FSequencer::OnPlayBackward, true )
4900 Вызывает TransportControlArgs.OnForwardStep.BindSP( this, &FSequencer::OnStepForward, FFrameNumber(1) )
4901 Вызывает TransportControlArgs.OnForwardEnd.BindSP( this, &FSequencer::OnJumpToEnd )
4902 Вызывает TransportControlArgs.OnGetPlaybackMode.BindSP( this, &FSequencer::GetPlaybackMode )
4904 Если (bExtended)
4906   Вызывает TransportControlArgs.WidgetsToCreate.Add(FTransportControlWidget(FOnMakeTransportWidget::CreateSP(this, &FSequencer::OnCreateTransportSetPlaybackStart)))
4908 Вызывает TransportControlArgs.WidgetsToCreate.Add(FTransportControlWidget(ETransportControlWidgetType::BackwardEnd))
4909 Если (bExtended)
4911   Вызывает TransportControlArgs.WidgetsToCreate.Add(FTransportControlWidget(FOnMakeTransportWidget::CreateSP(this, &FSequencer::OnCreateTransportJumpToPreviousKey)))
4913 Вызывает TransportControlArgs.WidgetsToCreate.Add(FTransportControlWidget(ETransportControlWidgetType::BackwardStep))
4914 Вызывает TransportControlArgs.WidgetsToCreate.Add(FTransportControlWidget(ETransportControlWidgetType::BackwardPlay))
4915 Вызывает TransportControlArgs.WidgetsToCreate.Add(FTransportControlWidget(ETransportControlWidgetType::ForwardPlay))
4916 Вызывает TransportControlArgs.WidgetsToCreate.Add(FTransportControlWidget(ETransportControlWidgetType::ForwardStep))
4917 Если (bExtended)
4919   Вызывает TransportControlArgs.WidgetsToCreate.Add(FTransportControlWidget(FOnMakeTransportWidget::CreateSP(this, &FSequencer::OnCreateTransportJumpToNextKey)))
4921 Вызывает TransportControlArgs.WidgetsToCreate.Add(FTransportControlWidget(ETransportControlWidgetType::ForwardEnd))
4922 Если (bExtended)
4924   Вызывает TransportControlArgs.WidgetsToCreate.Add(FTransportControlWidget(FOnMakeTransportWidget::CreateSP(this, &FSequencer::OnCreateTransportSetPlaybackEnd)))
4926 Вызывает TransportControlArgs.WidgetsToCreate.Add(FTransportControlWidget(FOnMakeTransportWidget::CreateSP(this, &FSequencer::OnCreateTransportLoopMode)))
4927 Записывает в TransportControlArgs.bAreButtonsFocusable значение false
4930 Возвращает EditorWidgetsModule.CreateTransportControl( TransportControlArgs )
```

<a id="sym-1091620"></a>

## FSequencer::MakePlayTimeDisplay

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4933 · function

```
TSharedRef<STemporarilyFocusedSpinBox<double>> FSequencer::MakePlayTimeDisplay()
```

AST · строки 4933–5005

```
4935 Возвращает SNew(STemporarilyFocusedSpinBox<double>) .Style(&FAppStyle::GetWidgetStyle<FSpinBoxStyle>("Sequencer.PlayTimeSpinBox")) .PreventThrottling(true) .Value_Lambda([this]() -> double { return GetLocalTime().Time.GetFrame().Value; }) .OnValueChanged_Lambda([this](double InFrame) { double CurrentTime = GetLocalTime().Time.AsDecimal(); if (CurrentTime != InFrame) { SequencerWidget->SetPlayTimeClampedByWorkingRange(InFrame); } }) .OnValueCommitted_Lambda([this](double InFrame, ETextCommit::Type) { double CurrentTime = GetLocalTime().Time.AsDecimal(); if (CurrentTime != InFrame) { SequencerWidget->SetPlayTime(InFrame); } }) .MinValue(TOptional<double>()) .MaxValue(TOptional<double>()) .ToolTipText_Lambda([this] { FFrameRate TickResolution = GetFocusedTickResolution(); FFrameRate DisplayRate = GetFocusedDisplayRate(); FFrameNumber CurrentFrame = GetLocalTime().Time.GetFrame(); TRange<FFrameNumber> CurrentRange = GetSubSequenceRange().IsSet() ? GetSubSequenceRange().GetValue() : GetPlaybackRange(); FFrameNumber FrameCount = FFrameRate::TransformTime((CurrentFrame - CurrentRange.GetLowerBoundValue() + 1).Value, TickResolution, DisplayRate).CeilToFrame(); FFrameNumber FrameDuration = FFrameRate::TransformTime(CurrentRange.Size<FFrameNumber>().Value, TickResolution, DisplayRate).CeilToFrame(); return FText::Format(LOCTEXT("FrameCountTooltip", "{0} of {1}"), FrameCount.Value, FrameDuration.Value); }) .TypeInterface(this, &FSequencer::GetNumericTypeInterface, UE::Sequencer::ENumericIntent::Position) .Delta(this, &FSequencer::GetDisplayRateDeltaFrameCount) .LinearDeltaSensitivity(25) .MinDesiredWidth_Lambda([this] { TRange<double> ViewRange = GetViewRange(); FString LowerBoundStr = GetNumericTypeInterface()->ToString(ViewRange.GetLowerBoundValue()); FString UpperBoundStr = GetNumericTypeInterface()->ToString(ViewRange.GetUpperBoundValue()); // Always measure with the negative and subframe indicator so that the size doesn't change when there is and isn't a subframe if (!LowerBoundStr.Contains(TEXT("*"))) { LowerBoundStr += TEXT("*"); } if (!LowerBoundStr.Contains(TEXT("-"))) { LowerBoundStr += TEXT("-"); } if (!UpperBoundStr.Contains(TEXT("*"))) { UpperBoundStr += TEXT("*"); } if (!UpperBoundStr.Contains(TEXT("-"))) { UpperBoundStr += TEXT("-"); } const FSlateFontInfo NormalFont = FCoreStyle::Get().GetFontStyle(TEXT("NormalFont")); const TSharedRef< FSlateFontMeasure > FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService(); FVector2D LowerTextSize = FontMeasureService->Measure(LowerBoundStr, NormalFont); FVector2D UpperTextSize = FontMeasureService->Measure(UpperBoundStr, NormalFont); return FMath::Max(LowerTextSize.X, UpperTextSize.X); })
```

<a id="sym-1091621"></a>

## FSequencer::MakePlayTimeDisplay::__anon4dfadc5b1502

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4938 · function

```
double FSequencer::MakePlayTimeDisplay::__anon4dfadc5b1502()
```

Лямбда AST · строки 4938–4940

```
4938 Захват лямбды — [this]
4939 Возвращает GetLocalTime().Time.GetFrame().Value
```

<a id="sym-1091622"></a>

## FSequencer::MakePlayTimeDisplay::__anon4dfadc5b1602

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4941 · function

```
FSequencer::MakePlayTimeDisplay::__anon4dfadc5b1602(double InFrame)
```

Лямбда AST · строки 4941–4947

```
4941 Захват лямбды — [this]
4942 Объявляет — double CurrentTime = GetLocalTime().Time.AsDecimal();
4943 Если (CurrentTime != InFrame)
4945   Вызывает SequencerWidget->SetPlayTimeClampedByWorkingRange(InFrame)
```

<a id="sym-1091623"></a>

## FSequencer::MakePlayTimeDisplay::__anon4dfadc5b1702

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4948 · function

```
FSequencer::MakePlayTimeDisplay::__anon4dfadc5b1702(double InFrame, ETextCommit::Type)
```

Лямбда AST · строки 4948–4954

```
4948 Захват лямбды — [this]
4949 Объявляет — double CurrentTime = GetLocalTime().Time.AsDecimal();
4950 Если (CurrentTime != InFrame)
4952   Вызывает SequencerWidget->SetPlayTime(InFrame)
```

<a id="sym-1091624"></a>

## FSequencer::MakePlayTimeDisplay::__anon4dfadc5b1802

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4957 · function

```
FSequencer::MakePlayTimeDisplay::__anon4dfadc5b1802
```

Лямбда AST · строки 4957–4968

```
4957 Захват лямбды — [this]
4958 Объявляет — FFrameRate TickResolution = GetFocusedTickResolution();
4959 Объявляет — FFrameRate DisplayRate = GetFocusedDisplayRate();
4961 Объявляет — FFrameNumber CurrentFrame = GetLocalTime().Time.GetFrame();
4962 Объявляет — TRange<FFrameNumber> CurrentRange = GetSubSequenceRange().IsSet() ? GetSubSequenceRange().GetValue() : GetPlaybackRange();
4964 Объявляет — FFrameNumber FrameCount = FFrameRate::TransformTime((CurrentFrame - CurrentRange.GetLowerBoundValue() + 1).Value, TickResolution, DisplayRate).CeilToFrame();
4965 Объявляет — FFrameNumber FrameDuration = FFrameRate::TransformTime(CurrentRange.Size<FFrameNumber>().Value, TickResolution, DisplayRate).CeilToFrame();
4967 Возвращает FText::Format(LOCTEXT("FrameCountTooltip", "{0} of {1}"), FrameCount.Value, FrameDuration.Value)
```

<a id="sym-1091625"></a>

## FSequencer::MakePlayTimeDisplay::__anon4dfadc5b1902

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 4972 · function

```
FSequencer::MakePlayTimeDisplay::__anon4dfadc5b1902
```

Лямбда AST · строки 4972–5004

```
4972 Захват лямбды — [this]
4973 Объявляет — TRange<double> ViewRange = GetViewRange();
4975 Объявляет — FString LowerBoundStr = GetNumericTypeInterface()->ToString(ViewRange.GetLowerBoundValue());
4976 Объявляет — FString UpperBoundStr = GetNumericTypeInterface()->ToString(ViewRange.GetUpperBoundValue());
4979 Если (!LowerBoundStr.Contains(TEXT("*")))
4981   Обновляет LowerBoundStr операцией += с TEXT("*")
4983 Если (!LowerBoundStr.Contains(TEXT("-")))
4985   Обновляет LowerBoundStr операцией += с TEXT("-")
4987 Если (!UpperBoundStr.Contains(TEXT("*")))
4989   Обновляет UpperBoundStr операцией += с TEXT("*")
4991 Если (!UpperBoundStr.Contains(TEXT("-")))
4993   Обновляет UpperBoundStr операцией += с TEXT("-")
4996 Объявляет — const FSlateFontInfo NormalFont = FCoreStyle::Get().GetFontStyle(TEXT("NormalFont"));
4998 Объявляет — const TSharedRef< FSlateFontMeasure > FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
5000 Объявляет — FVector2D LowerTextSize = FontMeasureService->Measure(LowerBoundStr, NormalFont);
5001 Объявляет — FVector2D UpperTextSize = FontMeasureService->Measure(UpperBoundStr, NormalFont);
5003 Возвращает FMath::Max(LowerTextSize.X, UpperTextSize.X)
```

<a id="sym-1091626"></a>

## FSequencer::OnCreateTransportSetPlaybackStart

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 5007 · function

```
TSharedRef<SWidget> FSequencer::OnCreateTransportSetPlaybackStart()
```

AST · строки 5007–5022

```
5009 Объявляет — FText SetPlaybackStartToolTip = FText::Format(LOCTEXT("SetPlayStart_Tooltip", "Set playback start to the current position ({0})"), FSequencerCommands::Get().SetStartPlaybackRange->GetInputText());
5011 Возвращает SNew(SButton) .OnClicked(this, &FSequencer::SetPlaybackStart) .ToolTipText(SetPlaybackStartToolTip) .ButtonStyle(FAppStyle::Get(), "Animation.PlayControlsButton") .ContentPadding(0.0f) .IsFocusable(false) [ SNew(SImage) .ColorAndOpacity_Lambda([this]() { return Settings->GetPlaybackRangeStartColor(); }) .Image(FAppStyle::Get().GetBrush("Sequencer.Transport.SetPlayStart")) ]
```

<a id="sym-1091627"></a>

## FSequencer::OnCreateTransportSetPlaybackStart::__anon4dfadc5b1a02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 5019 · function

```
FSequencer::OnCreateTransportSetPlaybackStart::__anon4dfadc5b1a02()
```

Лямбда AST · строки 5019–5019

```
5019 Захват лямбды — [this]
5019 Возвращает Settings->GetPlaybackRangeStartColor()
```

<a id="sym-1091628"></a>

## FSequencer::OnCreateTransportJumpToPreviousKey

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 5024 · function

```
TSharedRef<SWidget> FSequencer::OnCreateTransportJumpToPreviousKey()
```

AST · строки 5024–5039

```
5026 Объявляет — FText JumpToPreviousKeyToolTip = FText::Format(LOCTEXT("JumpToPreviousKey_Tooltip", "Jump to the previous key in the selected track(s) ({0})"), FSequencerCommands::Get().StepToPreviousKey->GetInputText());
5028 Возвращает SNew(SButton) .OnClicked(this, &FSequencer::JumpToPreviousKey) .ToolTipText(JumpToPreviousKeyToolTip) .ButtonStyle(FAppStyle::Get(), "Animation.PlayControlsButton") .ContentPadding(0.0f) .IsFocusable(false) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Image(FAppStyle::Get().GetBrush("Sequencer.Transport.JumpToPreviousKey")) ]
```

<a id="sym-1091629"></a>

## FSequencer::OnCreateTransportJumpToNextKey

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 5041 · function

```
TSharedRef<SWidget> FSequencer::OnCreateTransportJumpToNextKey()
```

AST · строки 5041–5056

```
5043 Объявляет — FText JumpToNextKeyToolTip = FText::Format(LOCTEXT("JumpToNextKey_Tooltip", "Jump to the next key in the selected track(s) ({0})"), FSequencerCommands::Get().StepToNextKey->GetInputText());
5045 Возвращает SNew(SButton) .OnClicked(this, &FSequencer::JumpToNextKey) .ToolTipText(JumpToNextKeyToolTip) .ButtonStyle(FAppStyle::Get(), "Animation.PlayControlsButton") .ContentPadding(0.0f) .IsFocusable(false) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Image(FAppStyle::Get().GetBrush("Sequencer.Transport.JumpToNextKey")) ]
```

<a id="sym-1091630"></a>

## FSequencer::OnCreateTransportSetPlaybackEnd

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 5058 · function

```
TSharedRef<SWidget> FSequencer::OnCreateTransportSetPlaybackEnd()
```

AST · строки 5058–5073

```
5060 Объявляет — FText SetPlaybackEndToolTip = FText::Format(LOCTEXT("SetPlayEnd_Tooltip", "Set playback end to the current position ({0})"), FSequencerCommands::Get().SetEndPlaybackRange->GetInputText());
5062 Возвращает SNew(SButton) .OnClicked(this, &FSequencer::SetPlaybackEnd) .ToolTipText(SetPlaybackEndToolTip) .ButtonStyle(FAppStyle::Get(), "Animation.PlayControlsButton") .ContentPadding(0.0f) .IsFocusable(false) [ SNew(SImage) .ColorAndOpacity_Lambda([this]() { return Settings->GetPlaybackRangeEndColor(); }) .Image(FAppStyle::Get().GetBrush("Sequencer.Transport.SetPlayEnd")) ]
```

<a id="sym-1091631"></a>

## FSequencer::OnCreateTransportSetPlaybackEnd::__anon4dfadc5b1b02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 5070 · function

```
FSequencer::OnCreateTransportSetPlaybackEnd::__anon4dfadc5b1b02()
```

Лямбда AST · строки 5070–5070

```
5070 Захват лямбды — [this]
5070 Возвращает Settings->GetPlaybackRangeEndColor()
```

<a id="sym-1091632"></a>

## FSequencer::OnCreateTransportLoopMode

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 5075 · function

```
TSharedRef<SWidget> FSequencer::OnCreateTransportLoopMode()
```

AST · строки 5075–5120

```
5077 Объявляет — TSharedRef<SButton> LoopButton = SNew(SButton) .OnClicked(this, &FSequencer::OnCycleLoopMode) .ButtonStyle( FAppStyle::Get(), "Animation.PlayControlsButton" ) .IsFocusable(false) .ToolTipText_Lambda([&]() { if (GetLoopMode() == ESequencerLoopMode::SLM_NoLoop) { return LOCTEXT("LoopModeNoLoop_Tooltip", "No looping"); } else if (GetLoopMode() == ESequencerLoopMode::SLM_Loop) { return LOCTEXT("LoopModeLoop_Tooltip", "Loop playback range"); } else { return LOCTEXT("LoopModeLoopSelectionRange_Tooltip", "Loop selection range"); } }) .ContentPadding(0.0f);
5098 Объявляет — TWeakPtr<SButton> WeakButton = LoopButton;
5100 Вызывает LoopButton->SetContent(SNew(SImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Image_Lambda([&, WeakButton]() { if (GetLoopMode() == ESequencerLoopMode::SLM_NoLoop) { return FAppStyle::Get().GetBrush("Animation.Loop.Disabled"); } else if (GetLoopMode() == ESequencerLoopMode::SLM_Loop) { return FAppStyle::Get().GetBrush("Animation.Loop.Enabled"); } else { return FAppStyle::Get().GetBrush("Animation.Loop.SelectionRange"); } }) )
5119 Возвращает LoopButton
```

<a id="sym-1091633"></a>

## FSequencer::OnCreateTransportLoopMode::__anon4dfadc5b1c02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 5082 · function

```
FSequencer::OnCreateTransportLoopMode::__anon4dfadc5b1c02()
```

Лямбда AST · строки 5082–5095

```
5081 Захват лямбды — [&]
5083 Если (GetLoopMode() == ESequencerLoopMode::SLM_NoLoop)
5085   Возвращает LOCTEXT("LoopModeNoLoop_Tooltip", "No looping")
5087 Иначе
5087   Если (GetLoopMode() == ESequencerLoopMode::SLM_Loop)
5089     Возвращает LOCTEXT("LoopModeLoop_Tooltip", "Loop playback range")
5091   Иначе
5093     Возвращает LOCTEXT("LoopModeLoopSelectionRange_Tooltip", "Loop selection range")
```

<a id="sym-1091634"></a>

## FSequencer::OnCreateTransportLoopMode::__anon4dfadc5b1d02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 5103 · function

```
FSequencer::OnCreateTransportLoopMode::__anon4dfadc5b1d02()
```

Лямбда AST · строки 5103–5116

```
5102 Захват лямбды — [&, WeakButton]
5104 Если (GetLoopMode() == ESequencerLoopMode::SLM_NoLoop)
5106   Возвращает FAppStyle::Get().GetBrush("Animation.Loop.Disabled")
5108 Иначе
5108   Если (GetLoopMode() == ESequencerLoopMode::SLM_Loop)
5110     Возвращает FAppStyle::Get().GetBrush("Animation.Loop.Enabled")
5112   Иначе
5114     Возвращает FAppStyle::Get().GetBrush("Animation.Loop.SelectionRange")
```

<a id="sym-1091635"></a>

## FSequencer::OnCreateTransportRecord

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 5122 · function

```
TSharedRef<SWidget> FSequencer::OnCreateTransportRecord()
```

AST · строки 5122–5186

```
5124 Объявляет — TSharedRef<SButton> RecordButton = SNew(SButton) .OnClicked(this, &FSequencer::OnRecord) .ButtonStyle( FAppStyle::Get(), "Animation.PlayControlsButton" ) .IsFocusable(false) .ToolTipText_Lambda([&]() { FText OutTooltipText; if (OnGetCanRecord().IsBound()) { OnGetCanRecord().Execute(OutTooltipText); } if (!OutTooltipText.IsEmpty()) { return OutTooltipText; } else { return OnGetIsRecording().IsBound() && OnGetIsRecording().Execute() ? LOCTEXT("StopRecord_Tooltip", "Stop recording") : LOCTEXT("Record_Tooltip", "Start recording"); } }) .Visibility_Lambda([&] { return HostCapabilities.bSupportsRecording && OnGetCanRecord().IsBound() ? EVisibility::Visible : EVisibility::Collapsed; }) .IsEnabled_Lambda([&] { FText OutErrorText; return OnGetCanRecord().IsBound() && OnGetCanRecord().Execute(OutErrorText); }) .ContentPadding(0.0f);
5149 Объявляет — TWeakPtr<SButton> WeakButton = RecordButton;
5151 Вызывает RecordButton->SetContent(SNew(SImage) .Image(FAppStyle::Get().GetBrush("Animation.Record")) .ColorAndOpacity_Lambda([this]() { if (OnGetIsRecording().IsBound() && OnGetIsRecording().Execute()) { if (!RecordingAnimation.IsPlaying()) { RecordingAnimation.Play(SequencerWidget.ToSharedRef(), true); } FLinearColor Color = FLinearColor::White; return FSlateColor(Color.CopyWithNewOpacity(0.2f + 0.8f * RecordingAnimation.GetLerp())); } RecordingAnimation.Pause(); return FSlateColor::UseSubduedForeground(); }) )
5172 Объявляет — TSharedRef<SHorizontalBox> RecordBox = SNew(SHorizontalBox);
5173 Операция — RecordBox->AddSlot() .AutoWidth() [ RecordButton ]
5178 Операция — RecordBox->AddSlot() [ // Intentionally add some space to separate the record button so it's not easily pressed SNew(SSpacer) .Size(FVector2D(10.0f, 0.0f)) ]
5185 Возвращает RecordBox
```

<a id="sym-1091636"></a>

## FSequencer::OnCreateTransportRecord::__anon4dfadc5b1e02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 5129 · function

```
FSequencer::OnCreateTransportRecord::__anon4dfadc5b1e02()
```

Лямбда AST · строки 5129–5144

```
5128 Захват лямбды — [&]
5130 Объявляет — FText OutTooltipText;
5131 Если (OnGetCanRecord().IsBound())
5133   Вызывает OnGetCanRecord().Execute(OutTooltipText)
5136 Если (!OutTooltipText.IsEmpty())
5138   Возвращает OutTooltipText
5140 Иначе
5142   Возвращает OnGetIsRecording().IsBound() && OnGetIsRecording().Execute() ? LOCTEXT("StopRecord_Tooltip", "Stop recording") : LOCTEXT("Record_Tooltip", "Start recording")
```

<a id="sym-1091637"></a>

## FSequencer::OnCreateTransportRecord::__anon4dfadc5b1f02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 5145 · function

```
FSequencer::OnCreateTransportRecord::__anon4dfadc5b1f02
```

Лямбда AST · строки 5145–5145

```
5145 Захват лямбды — [&]
5145 Возвращает HostCapabilities.bSupportsRecording && OnGetCanRecord().IsBound() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1091638"></a>

## FSequencer::OnCreateTransportRecord::__anon4dfadc5b2002

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 5146 · function

```
FSequencer::OnCreateTransportRecord::__anon4dfadc5b2002
```

Лямбда AST · строки 5146–5146

```
5146 Захват лямбды — [&]
5146 Объявляет — FText OutErrorText;
5146 Возвращает OnGetCanRecord().IsBound() && OnGetCanRecord().Execute(OutErrorText)
```

<a id="sym-1091639"></a>

## FSequencer::OnCreateTransportRecord::__anon4dfadc5b2102

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 5154 · function

```
FSequencer::OnCreateTransportRecord::__anon4dfadc5b2102()
```

Лямбда AST · строки 5154–5168

```
5153 Захват лямбды — [this]
5155 Если (OnGetIsRecording().IsBound() && OnGetIsRecording().Execute())
5157   Если (!RecordingAnimation.IsPlaying())
5159     Вызывает RecordingAnimation.Play(SequencerWidget.ToSharedRef(), true)
5162   Объявляет — FLinearColor Color = FLinearColor::White;
5163   Возвращает FSlateColor(Color.CopyWithNewOpacity(0.2f + 0.8f * RecordingAnimation.GetLerp()))
5166 Вызывает RecordingAnimation.Pause()
5167 Возвращает FSlateColor::UseSubduedForeground()
```

<a id="sym-1091640"></a>

## FSequencer::FindSpawnedObjectOrTemplate

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 5188 · function

```
UObject * FSequencer::FindSpawnedObjectOrTemplate(const FGuid & BindingId)
```

AST с фрагментами · строки 5188–5255

```
5190 Объявляет — TArrayView<TWeakObjectPtr<>> Objects = FindObjectsInCurrentSequence(BindingId);
5191 Если (Objects.Num())
5193   Возвращает Objects[0].Get()
5196 Объявляет — UMovieSceneSequence* Sequence = GetFocusedMovieSceneSequence();
5197 Если (!Sequence)
5199   Возвращает nullptr
5202 Объявляет — UMovieScene* FocusedMovieScene = Sequence->GetMovieScene();
5203 Если (!FocusedMovieScene)
5205   Возвращает nullptr
5208 Объявляет — FMovieScenePossessable* Possessable = FocusedMovieScene->FindPossessable(BindingId);
5210 Если (Possessable && Possessable->GetParent().IsValid())
5213   Объявляет — UObject* ParentObject = MovieSceneHelpers::GetObjectTemplate(Sequence, Possessable->GetParent(), GetSharedPlaybackState());
5215   Если (ParentObject)
5217     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TArrayView<TWeakObjectPtr<>> BoundObjects = State.FindBoundObjects(BindingId, GetFocusedTemplateID(), GetSharedPlaybackState());
5219     Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
5232 Иначе
5232   Если (Possessable && Possessable->GetSpawnableObjectBindingID().IsValid())
5234     Объявляет — const FMovieSceneObjectBindingID& SpawnableBindingID = Possessable->GetSpawnableObjectBindingID();
5235     Объявляет — FMovieSceneSequenceID ResolvedSequenceID = SpawnableBindingID.ResolveSequenceID(GetFocusedTemplateID(), GetSharedPlaybackState());
5236     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS UMovieSceneSequence* ResolvedSequence = State.FindSequence(ResolvedSequenceID);
5238     Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
5249   Иначе
5249     Если (UObject* Template = MovieSceneHelpers::GetObjectTemplate(Sequence, BindingId, GetSharedPlaybackState()))
5251       Возвращает Template
5254 Возвращает nullptr
```

<a id="sym-1091641"></a>

## FSequencer::FCachedViewState::StoreViewState

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 5259 · function

```
void FSequencer::FCachedViewState::StoreViewState()
```

Границы Ctags · строки 5259–5278

```
5261 Если (bValid)
5263   Завершает вызов без значения
5266 Записывает в bValid значение true
5268 Вызывает GameViewStates.Empty()
5269 Цикл — for (int32 ViewIndex = 0; ViewIndex < GEditor->GetLevelViewportClients().Num(); ++ViewIndex)
5271   Объявляет — FLevelEditorViewportClient* LevelVC = GEditor->GetLevelViewportClients()[ViewIndex];
5272   Если (LevelVC && LevelVC->AllowsCinematicControl())
5274     Вызывает GameViewStates.Add(TPair<int32, bool>(ViewIndex, LevelVC->IsInGameView()))
5275     Вызывает LevelVC->SetGameView(true)
```

<a id="sym-1091642"></a>

## FSequencer::FCachedViewState::RestoreViewState

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 5281 · function

```
void FSequencer::FCachedViewState::RestoreViewState()
```

Границы Ctags · строки 5281–5308

```
5283 Если (!bValid)
5285   Завершает вызов без значения
5288 Записывает в bValid значение false
5290 Цикл — for (int32 Index = 0; Index < GameViewStates.Num(); ++Index)
5292   Объявляет — int32 ViewIndex = GameViewStates[Index].Key;
5293   Если (GEditor->GetLevelViewportClients().IsValidIndex(ViewIndex))
5295     Объявляет — FLevelEditorViewportClient* LevelVC = GEditor->GetLevelViewportClients()[ViewIndex];
5296     Если (LevelVC && LevelVC->AllowsCinematicControl())
5298       Вызывает LevelVC->SetGameView(GameViewStates[Index].Value)
5300       Если (GameViewStates[Index].Value == false)
5302         Вызывает LevelVC->ShowWidget(true)
5307 Вызывает GameViewStates.Empty()
```

<a id="sym-1091643"></a>

## FSequencer::OnPlay

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 5310 · function

```
FReply FSequencer::OnPlay(bool bTogglePlay)
```

AST · строки 5310–5377

```
5312 Если ( PlaybackState == EMovieScenePlayerStatus::Playing && bTogglePlay )
5314   Вызывает Pause()
5316 Иначе
5318   Объявляет — TRange<FFrameNumber> LocalTimeBounds = GetTimeBounds();
5320   Объявляет — FMovieSceneInverseSequenceTransform LocalToRootTransform = RootToUnwarpedLocalTransform.Inverse();
5322   Объявляет — TOptional<FFrameTime> MinInclusiveTime = LocalToRootTransform.TryTransformTime(UE::MovieScene::DiscreteInclusiveLower(LocalTimeBounds));
5323   Объявляет — TOptional<FFrameTime> MaxInclusiveTime = LocalToRootTransform.TryTransformTime(UE::MovieScene::DiscreteExclusiveUpper(LocalTimeBounds) - 1);
5325   Объявляет — FFrameTime GlobalTime = GlobalPlaybackWarpTransform.TransformTime(GetGlobalTime().Time);
5327   Если (PlaybackSpeed > 0)
5329     Если (MinInclusiveTime.IsSet())
5331       Если (GlobalTime <= MinInclusiveTime.GetValue())
5333         Вызывает SetGlobalTime(MinInclusiveTime.GetValue())
5335       Иначе
5335         Если (MaxInclusiveTime.IsSet() && GlobalTime >= MaxInclusiveTime.GetValue())
5337           Вызывает SetGlobalTime(MinInclusiveTime.GetValue())
5341   Иначе
5343     Если (MaxInclusiveTime.IsSet())
5345       Если (GlobalTime >= MaxInclusiveTime.GetValue())
5347         Вызывает SetGlobalTime(MaxInclusiveTime.GetValue())
5349       Иначе
5349         Если (MinInclusiveTime.IsSet() && GlobalTime <= MinInclusiveTime.GetValue())
5351           Вызывает SetGlobalTime(MaxInclusiveTime.GetValue())
5356   Записывает в SpeedIndexBeforePlay значение CurrentSpeedIndex
5357   Записывает в PlaybackSpeedBeforePlay значение PlaybackSpeed
5359   Вызывает TimeController->PrepareToPlay(GetGlobalTime())
5360   Если (TimeController->IsReadyToPlay())
5362     Вызывает SetPlaybackStatus(EMovieScenePlayerStatus::Playing)
5363     Записывает в TimeControllerState значение ETimeControllerState::ReadyToPlay
5365   Иначе
5367     Записывает в TimeControllerState значение ETimeControllerState::PreparingToPlay
5371   Вызывает SequencerWidget->RegisterActiveTimerForPlayback()
5373   Вызывает OnPlayDelegate.Broadcast()
5376 Возвращает FReply::Handled()
```

<a id="sym-1091644"></a>

## FSequencer::OnRecord

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 5379 · function

```
FReply FSequencer::OnRecord()
```

AST · строки 5379–5383

```
5381 Вызывает OnRecordDelegate.Broadcast()
5382 Возвращает FReply::Handled()
```

<a id="sym-1091645"></a>

## FSequencer::OnPlayForward

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 5385 · function

```
FReply FSequencer::OnPlayForward(bool bTogglePlay)
```

AST · строки 5385–5400

```
5387 Если (PlaybackSpeed < 0)
5389   Записывает в PlaybackSpeed значение -PlaybackSpeed
5390   Если (PlaybackState != EMovieScenePlayerStatus::Playing)
5392     Вызывает OnPlay(false)
5395 Иначе
5397   Вызывает OnPlay(bTogglePlay)
5399 Возвращает FReply::Handled()
```

<a id="sym-1091646"></a>

## FSequencer::OnPlayBackward

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 5402 · function

```
FReply FSequencer::OnPlayBackward(bool bTogglePlay)
```

AST · строки 5402–5417

```
5404 Если (PlaybackSpeed > 0)
5406   Записывает в PlaybackSpeed значение -PlaybackSpeed
5407   Если (PlaybackState != EMovieScenePlayerStatus::Playing)
5409     Вызывает OnPlay(false)
5412 Иначе
5414   Вызывает OnPlay(bTogglePlay)
5416 Возвращает FReply::Handled()
```

<a id="sym-1091647"></a>

## FSequencer::OnStepForward

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 5419 · function

```
FReply FSequencer::OnStepForward(FFrameNumber Increment)
```

AST · строки 5419–5441

```
5421 Объявляет — using namespace UE::Sequencer;
5423 Вызывает SetPlaybackStatus(EMovieScenePlayerStatus::Stepping)
5425 Объявляет — FFrameRate DisplayRate = GetFocusedDisplayRate();
5426 Объявляет — FQualifiedFrameTime CurrentTime = GetUnwarpedLocalTime();
5428 Объявляет — FFrameTime NewPosition = FFrameRate::TransformTime((CurrentTime.ConvertTo(DisplayRate) + Increment).FloorToFrame(), DisplayRate, CurrentTime.Rate);
5430 Объявляет — FTimeDomainOverride TimeDomain = OverrideTimeDomain(ETimeDomain::Unwarped);
5431 Если (GetLoopMode() == ESequencerLoopMode::SLM_Loop || GetLoopMode() == ESequencerLoopMode::SLM_LoopSelectionRange)
5433   Объявляет — const bool bForwards = true;
5434   Вызывает SetLocalTimeLooped(NewPosition, CurrentTimeBreadcrumbs, bForwards)
5436 Иначе
5438   Вызывает SetLocalTime(NewPosition, ESnapTimeMode::STM_Interval)
5440 Возвращает FReply::Handled()
```

<a id="sym-1091648"></a>

## FSequencer::OnStepBackward

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 5444 · function

```
FReply FSequencer::OnStepBackward(FFrameNumber Increment)
```

AST · строки 5444–5466

```
5446 Объявляет — using namespace UE::Sequencer;
5448 Вызывает SetPlaybackStatus(EMovieScenePlayerStatus::Stepping)
5450 Объявляет — FFrameRate DisplayRate = GetFocusedDisplayRate();
5451 Объявляет — FQualifiedFrameTime CurrentTime = GetUnwarpedLocalTime();
5453 Объявляет — FFrameTime NewPosition = FFrameRate::TransformTime((CurrentTime.ConvertTo(DisplayRate) - Increment).FloorToFrame(), DisplayRate, CurrentTime.Rate);
5455 Объявляет — FTimeDomainOverride TimeDomain = OverrideTimeDomain(ETimeDomain::Unwarped);
5456 Если (GetLoopMode() == ESequencerLoopMode::SLM_Loop || GetLoopMode() == ESequencerLoopMode::SLM_LoopSelectionRange)
5458   Объявляет — const bool bForwards = false;
5459   Вызывает SetLocalTimeLooped(NewPosition, CurrentTimeBreadcrumbs, bForwards)
5461 Иначе
5463   Вызывает SetLocalTime(NewPosition, ESnapTimeMode::STM_Interval)
5465 Возвращает FReply::Handled()
```

<a id="sym-1091649"></a>

## FSequencer::OnJumpToStart

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 5469 · function

```
FReply FSequencer::OnJumpToStart()
```

AST · строки 5469–5482

```
5472 Объявляет — const bool bWasPlaying = Settings->GetStopPlayingWhenJumpingToStartOrEnd() == false && (GetPlaybackStatus() == EMovieScenePlayerStatus::Playing);
5474 Вызывает SetPlaybackStatus(EMovieScenePlayerStatus::Stepping)
5475 Вызывает SetLocalTime(UE::MovieScene::DiscreteInclusiveLower(GetTimeBounds()), ESnapTimeMode::STM_None)
5477 Если (bWasPlaying)
5479   Вызывает SetPlaybackStatus(EMovieScenePlayerStatus::Playing)
5481 Возвращает FReply::Handled()
```

<a id="sym-1091650"></a>

## FSequencer::OnJumpToEnd

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 5485 · function

```
FReply FSequencer::OnJumpToEnd()
```

AST · строки 5485–5507

```
5487 Объявляет — const bool bWasPlaying = Settings->GetStopPlayingWhenJumpingToStartOrEnd() == false && (GetPlaybackStatus() == EMovieScenePlayerStatus::Playing);
5489 Вызывает SetPlaybackStatus(EMovieScenePlayerStatus::Stepping)
5490 Объявляет — const bool bInsetDisplayFrame = ScrubStyle == ESequencerScrubberStyle::FrameBlock && Settings->GetForceWholeFrames();
5492 Объявляет — FFrameRate LocalResolution = GetFocusedTickResolution();
5493 Объявляет — FFrameRate DisplayRate = GetFocusedDisplayRate();
5497 Объявляет — FFrameTime OneFrame = bInsetDisplayFrame ? FFrameRate::TransformTime(FFrameTime(1), DisplayRate, LocalResolution) : FFrameTime(1);
5498 Объявляет — FFrameTime NewTime = UE::MovieScene::DiscreteExclusiveUpper(GetTimeBounds()) - OneFrame;
5500 Вызывает SetLocalTime(NewTime, ESnapTimeMode::STM_None)
5502 Если (bWasPlaying)
5504   Вызывает SetPlaybackStatus(EMovieScenePlayerStatus::Playing)
5506 Возвращает FReply::Handled()
```

<a id="sym-1091651"></a>

## FSequencer::OnCycleLoopMode

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 5510 · function

```
FReply FSequencer::OnCycleLoopMode()
```

AST · строки 5510–5526

```
5512 Объявляет — ESequencerLoopMode LoopMode = Settings->GetLoopMode();
5513 Если (LoopMode == ESequencerLoopMode::SLM_NoLoop)
5515   Вызывает Settings->SetLoopMode(ESequencerLoopMode::SLM_Loop)
5517 Иначе
5517   Если (LoopMode == ESequencerLoopMode::SLM_Loop && !GetSelectionRange().IsEmpty())
5519     Вызывает Settings->SetLoopMode(ESequencerLoopMode::SLM_LoopSelectionRange)
5521   Иначе
5521     Если (LoopMode == ESequencerLoopMode::SLM_LoopSelectionRange || GetSelectionRange().IsEmpty())
5523       Вызывает Settings->SetLoopMode(ESequencerLoopMode::SLM_NoLoop)
5525 Возвращает FReply::Handled()
```

<a id="sym-1091652"></a>

## FSequencer::SetPlaybackEnd

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 5529 · function

```
FReply FSequencer::SetPlaybackEnd()
```

AST · строки 5529–5543

```
5531 Объявляет — const UMovieSceneSequence* FocusedSequence = GetFocusedMovieSceneSequence();
5532 Если (FocusedSequence)
5534   Объявляет — FFrameNumber CurrentFrame = GetLocalTime().Time.FloorToFrame();
5535   Объявляет — TRange<FFrameNumber> CurrentRange = FocusedSequence->GetMovieScene()->GetPlaybackRange();
5536   Если (CurrentFrame >= UE::MovieScene::DiscreteInclusiveLower(CurrentRange))
5538     Вызывает CurrentRange.SetUpperBoundValue(CurrentFrame)
5539     Вызывает SetPlaybackRange(CurrentRange)
5542 Возвращает FReply::Handled()
```

<a id="sym-1091653"></a>

## FSequencer::SetPlaybackStart

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 5545 · function

```
FReply FSequencer::SetPlaybackStart()
```

AST · строки 5545–5559

```
5547 Объявляет — const UMovieSceneSequence* FocusedSequence = GetFocusedMovieSceneSequence();
5548 Если (FocusedSequence)
5550   Объявляет — FFrameNumber CurrentFrame = GetLocalTime().Time.FloorToFrame();
5551   Объявляет — TRange<FFrameNumber> CurrentRange = FocusedSequence->GetMovieScene()->GetPlaybackRange();
5552   Если (CurrentFrame < UE::MovieScene::DiscreteExclusiveUpper(CurrentRange))
5554     Вызывает CurrentRange.SetLowerBound(CurrentFrame)
5555     Вызывает SetPlaybackRange(CurrentRange)
5558 Возвращает FReply::Handled()
```

<a id="sym-1091654"></a>

## FSequencer::JumpToPreviousKey

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 5561 · function

```
FReply FSequencer::JumpToPreviousKey()
```

AST · строки 5561–5590

```
5563 Если (ViewModel->GetSelection()->Outliner.Num())
5565   Вызывает GetKeysFromSelection(SelectedKeyCollection, SMALL_NUMBER)
5567 Иначе
5569   Вызывает GetAllKeys(SelectedKeyCollection, SMALL_NUMBER)
5572 Если (SelectedKeyCollection.IsValid())
5574   Объявляет — TRange<FFrameNumber> Range = GetTimeBounds();
5575   Объявляет — FFrameNumber FrameNumber = GetLocalTime().Time.FloorToFrame();
5576   Объявляет — const bool bAllowLoop = GetLoopMode() != SLM_NoLoop;
5577   Объявляет — TOptional<FFrameNumber> NewTime = SelectedKeyCollection->GetNextKey(FrameNumber, EFindKeyDirection::Backwards, Range, EFindKeyType::FKT_All, bAllowLoop);
5578   Если (NewTime.IsSet())
5580     Вызывает SetPlaybackStatus(EMovieScenePlayerStatus::Stepping)
5583     Объявляет — FFrameRate LocalResolution = GetFocusedTickResolution();
5584     Вызывает ScrollIntoView(NewTime.GetValue() / LocalResolution)
5586     Вызывает SetLocalTimeDirectly(NewTime.GetValue())
5589 Возвращает FReply::Handled()
```

<a id="sym-1091655"></a>

## FSequencer::JumpToNextKey

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 5592 · function

```
FReply FSequencer::JumpToNextKey()
```

AST · строки 5592–5622

```
5594 Если (ViewModel->GetSelection()->Outliner.Num())
5596   Вызывает GetKeysFromSelection(SelectedKeyCollection, SMALL_NUMBER)
5598 Иначе
5600   Вызывает GetAllKeys(SelectedKeyCollection, SMALL_NUMBER)
5603 Если (SelectedKeyCollection.IsValid())
5605   Объявляет — TRange<FFrameNumber> Range = GetTimeBounds();
5606   Объявляет — FFrameNumber FrameNumber = GetLocalTime().Time.FloorToFrame();
5607   Объявляет — const bool bAllowLoop = GetLoopMode() != SLM_NoLoop;
5608   Объявляет — TOptional<FFrameNumber> NewTime = SelectedKeyCollection->GetNextKey(FrameNumber, EFindKeyDirection::Forwards, Range, EFindKeyType::FKT_All, bAllowLoop);
5609   Если (NewTime.IsSet())
5611     Вызывает SetPlaybackStatus(EMovieScenePlayerStatus::Stepping)
5614     Объявляет — FFrameRate LocalResolution = GetFocusedTickResolution();
5615     Вызывает ScrollIntoView(NewTime.GetValue() / LocalResolution)
5617     Вызывает SetLocalTimeDirectly(NewTime.GetValue())
5621 Возвращает FReply::Handled()
```

<a id="sym-1091656"></a>

## FSequencer::GetLoopMode

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 5624 · function

```
ESequencerLoopMode FSequencer::GetLoopMode() const
```

Возвращает результат Settings->GetLoopMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5624–5627

```
5626 Возвращает Settings->GetLoopMode()
```

<a id="sym-1091657"></a>

## FSequencer::SetLocalTimeLooped

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 5629 · function

```
void FSequencer::SetLocalTimeLooped(FFrameTime NewLocalTime,const FMovieSceneTransformBreadcrumbs & Breadcrumbs,bool bForwards)
```

AST · строки 5629–5779

```
5631 Объявляет — using namespace UE::MovieScene;
5632 Объявляет — using namespace UE::Sequencer;
5634 Объявляет — TOptional<EMovieScenePlayerStatus::Type> NewPlaybackStatus;
5636 Объявляет — FMovieSceneInverseSequenceTransform LocalToRootTransform = TimeOperationDomain == ETimeDomain::Unwarped ? RootToUnwarpedLocalTransform.Inverse() : RootToWarpedLocalTransform.Inverse();
5641 Объявляет — const FMovieSceneTransformBreadcrumbs& BreadcrumbsToUse = Breadcrumbs.Num() == 0 ? CurrentTimeBreadcrumbs : Breadcrumbs;
5643 Объявляет — TOptional<FFrameTime> NewGlobalTime;
5645 Объявляет — bool bResetPosition = false;
5647 Объявляет — bool bHasJumped = false;
5648 Объявляет — bool bRestarted = false;
5650 Если (PauseOnFrame.IsSet() && ((bForwards && NewLocalTime > PauseOnFrame.GetValue()) || (!bForwards && NewLocalTime < PauseOnFrame.GetValue())))
5652   Записывает в NewGlobalTime значение LocalToRootTransform.TryTransformTime(PauseOnFrame.GetValue(), BreadcrumbsToUse)
5654   Если (NewGlobalTime)
5656     Вызывает PauseOnFrame.Reset()
5657     Записывает в bResetPosition значение true
5658     Записывает в NewPlaybackStatus значение EMovieScenePlayerStatus::Stopped
5661 Иначе
5661   Если (GetLoopMode() == ESequencerLoopMode::SLM_Loop || GetLoopMode() == ESequencerLoopMode::SLM_LoopSelectionRange)
5663     Объявляет — TRange<FFrameNumber> TimeBounds = GetTimeBounds();
5664     Объявляет — FFrameNumber MinInclusiveTime = UE::MovieScene::DiscreteInclusiveLower(TimeBounds);
5665     Объявляет — FFrameNumber MaxInclusiveTime = UE::MovieScene::DiscreteExclusiveUpper(TimeBounds) - 1;
5667     Объявляет — FFrameTime LoopTime = NewLocalTime;
5668     Если (TimeOperationDomain == ETimeDomain::Unwarped && LocalToWarpedLocalTransform.FindFirstWarpDomain() == ETimeWarpChannelDomain::PlayRate)
5670       Записывает в LoopTime значение LocalToWarpedLocalTransform.TransformTime(LoopTime)
5673     Если (LoopTime < MinInclusiveTime || LoopTime > MaxInclusiveTime)
5675       Записывает в NewGlobalTime значение LocalToRootTransform.TryTransformTime((bForwards ? MinInclusiveTime : MaxInclusiveTime), BreadcrumbsToUse)
5676       Если (NewGlobalTime)
5678         Записывает в bResetPosition значение true
5679         Записывает в bHasJumped значение true
5682     Иначе
5684       Записывает в NewGlobalTime значение LocalToRootTransform.TryTransformTime(NewLocalTime, BreadcrumbsToUse)
5687   Иначе
5689     Записывает в NewGlobalTime значение LocalToRootTransform.TryTransformTime(NewLocalTime, BreadcrumbsToUse)
5691     Если (NewGlobalTime)
5693       Объявляет — FFrameTime NewWarpedGlobalTime = GlobalPlaybackWarpTransform.TransformTime(NewGlobalTime.GetValue());
5694       Объявляет — FFrameTime OldWarpedGlobalTime = GlobalPlaybackWarpTransform.TransformTime(GetGlobalTime().Time);
5696       Объявляет — TRange<FFrameNumber> RootTimeBounds = GetRootTimeBounds();
5697       Объявляет — FFrameNumber MinInclusiveTime = UE::MovieScene::DiscreteInclusiveLower(RootTimeBounds);
5698       Объявляет — FFrameNumber MaxInclusiveTime = UE::MovieScene::DiscreteExclusiveUpper(RootTimeBounds) - 1;
5699       Объявляет — bool bReachedEnd = false;
5700       Если (bForwards)
5702         Записывает в bReachedEnd значение OldWarpedGlobalTime <= MaxInclusiveTime && NewWarpedGlobalTime >= MaxInclusiveTime
5704       Иначе
5706         Записывает в bReachedEnd значение OldWarpedGlobalTime >= MinInclusiveTime && NewWarpedGlobalTime <= MinInclusiveTime
5710       Если (bReachedEnd)
5712         Записывает в NewGlobalTime значение GlobalPlaybackWarpTransform.Inverse().TryTransformTime(bForwards ? MaxInclusiveTime : MinInclusiveTime)
5713         Записывает в NewPlaybackStatus значение EMovieScenePlayerStatus::Stopped
5718 Если (!NewGlobalTime)
5720   Записывает в NewGlobalTime значение LocalToRootTransform.TryTransformTime(NewLocalTime, BreadcrumbsToUse)
5723 Если (!NewGlobalTime && RootToUnwarpedLocalTransform.NestedTransforms.Num() > 0)
5727   Объявляет — FMovieSceneTransformBreadcrumbs DenseBreadcrumbs;
5728   Объявляет — FFrameTime CurrentLocalTime = RootToUnwarpedLocalTransform.TransformTime(GetGlobalTime().Time, FTransformTimeParams().HarvestBreadcrumbs(DenseBreadcrumbs));
5730   Объявляет — FFrameTime LocalDeltaGuess = NewLocalTime - CurrentLocalTime;
5731   Объявляет — FFrameTime NewLocalTimeGuess = RootToUnwarpedLocalTransform.NestedTransforms.Last().TransformTime(LocalDeltaGuess);
5733   Записывает в NewGlobalTime значение LocalToRootTransform.TryTransformTime(NewLocalTimeGuess, DenseBreadcrumbs)
5736 Если (!NewGlobalTime)
5738   Завершает вызов без значения
5741 Объявляет — FFrameRate RootTickResolution = GetRootTickResolution();
5743 Объявляет — UMovieScene* MovieScene = GetFocusedMovieSceneSequence()->GetMovieScene();
5744 Если (IsAutoScrollEnabled())
5746   Вызывает ScrollIntoView((NewGlobalTime.GetValue() * RootToUnwarpedLocalTransform) / RootTickResolution)
5749 Объявляет — FFrameTime NewPlayPosition = ConvertFrameTime(NewGlobalTime.GetValue(), RootTickResolution, PlayPosition.GetInputRate());
5752 Если (bResetPosition)
5754   Вызывает PlayPosition.Reset(NewPlayPosition)
5755   Вызывает TimeController->Reset(FQualifiedFrameTime(NewGlobalTime.GetValue(), RootTickResolution))
5759 Вызывает RootToUnwarpedLocalTransform.TransformTime(NewGlobalTime.GetValue(), FTransformTimeParams().HarvestBreadcrumbs(CurrentTimeBreadcrumbs).IgnoreClamps())
5762 Объявляет — FMovieSceneEvaluationRange EvalRange = PlayPosition.PlayTo(NewPlayPosition);
5763 Вызывает EvaluateInternal(EvalRange, bHasJumped)
5766 Если (NewPlaybackStatus.IsSet())
5768   Вызывает SetPlaybackStatus(NewPlaybackStatus.GetValue())
5770   Вызывает EvaluateInternal(PlayPosition.GetCurrentPositionAsRange())
5772   Если (NewPlaybackStatus.GetValue() == EMovieScenePlayerStatus::Stopped)
5774     Вызывает RestorePlaybackSpeedAfterPlay()
5776     Вызывает OnStopDelegate.Broadcast()
```

<a id="sym-1091658"></a>

## FSequencer::SetPlaybackSpeed

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 5781 · function

```
void FSequencer::SetPlaybackSpeed(float InPlaybackSpeed)
```

AST · строки 5781–5787

```
5783 Записывает в PlaybackSpeed значение InPlaybackSpeed
5785 Объявляет — const bool bExactOnly = true;
5786 Записывает в CurrentSpeedIndex значение FindClosestPlaybackSpeed(InPlaybackSpeed, bExactOnly)
```

<a id="sym-1091659"></a>

## FSequencer::RestorePlaybackSpeedAfterPlay

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 5789 · function

```
void FSequencer::RestorePlaybackSpeedAfterPlay()
```

AST · строки 5789–5795

```
5793 Записывает в CurrentSpeedIndex значение SpeedIndexBeforePlay
5794 Записывает в PlaybackSpeed значение PlaybackSpeedBeforePlay
```

<a id="sym-1091660"></a>

## FSequencer::GetPlaybackMode

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 5797 · function

```
EPlaybackMode::Type FSequencer::GetPlaybackMode() const
```

AST · строки 5797–5812

```
5799 Если (PlaybackState == EMovieScenePlayerStatus::Playing)
5801   Если (PlaybackSpeed > 0)
5803     Возвращает EPlaybackMode::PlayingForward
5805   Иначе
5807     Возвращает EPlaybackMode::PlayingReverse
5811 Возвращает EPlaybackMode::Stopped
```

<a id="sym-1091661"></a>

## FSequencer::UpdateTimeBoundsToFocusedMovieScene

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 5814 · function

```
void FSequencer::UpdateTimeBoundsToFocusedMovieScene()
```

AST · строки 5814–5844

```
5816 Объявляет — UMovieScene* FocusedMovieScene = GetFocusedMovieSceneSequence()->GetMovieScene();
5817 Если (!FocusedMovieScene)
5819   Завершает вызов без значения
5823 Вызывает UpdateSubSequenceData()
5825 Объявляет — FQualifiedFrameTime CurrentTime = GetLocalTime();
5831 Объявляет — TRange<double> NewRange = FocusedMovieScene->GetEditorData().GetViewRange();
5833 Если (NewRange.IsEmpty() || NewRange.IsDegenerate())
5835   Записывает в NewRange значение FocusedMovieScene->GetPlaybackRange() / CurrentTime.Rate
5837 Если (NewRange.IsEmpty() || NewRange.IsDegenerate())
5839   Записывает в NewRange значение TRange<double>(0.0, 5.0)
5843 Вызывает SetViewRange(NewRange, EViewRangeInterpolation::Immediate)
```

<a id="sym-1091662"></a>

## FSequencer::GetTimeBounds

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 5847 · function

```
TRange<FFrameNumber> FSequencer::GetTimeBounds() const
```

AST · строки 5847–5875

```
5849 Объявляет — const UMovieSceneSequence* FocusedSequence = GetFocusedMovieSceneSequence();
5851 Если (!FocusedSequence)
5853   Возвращает TRange<FFrameNumber>( -100000, 100000 )
5856 Если (GetLoopMode() == ESequencerLoopMode::SLM_LoopSelectionRange)
5858   Если (!GetSelectionRange().IsEmpty())
5860     Возвращает GetSelectionRange()
5864 Если (ActiveTemplateIDs.Num() == 1)
5866   Возвращает GetRootTimeBounds()
5869 Если (Settings->ShouldEvaluateSubSequencesInIsolation())
5871   Возвращает FocusedSequence->GetMovieScene()->GetPlaybackRange()
5874 Возвращает SubSequenceRange
```

<a id="sym-1091663"></a>

## FSequencer::GetRootTimeBounds

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 5877 · function

```
TRange<FFrameNumber> FSequencer::GetRootTimeBounds() const
```

AST · строки 5877–5886

```
5879 Объявляет — const UMovieSceneSequence* RootMovieSceneSequence = GetRootMovieSceneSequence();
5880 Если (!RootMovieSceneSequence)
5882   Возвращает TRange<FFrameNumber>(-100000, 100000)
5885 Возвращает RootMovieSceneSequence->GetMovieScene()->GetPlaybackRange()
```

<a id="sym-1091664"></a>

## FSequencer::RefreshSupportedCustomBindingTypes

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 5888 · function

```
void FSequencer::RefreshSupportedCustomBindingTypes()
```

Передаёт управление MovieSceneHelpers::GetPrioritySortedCustomBindingTypes с аргументами SupportedCustomBindingTypes. Сам вызов записан как отдельная инструкция.

AST · строки 5888–5891

```
5890 Вызывает MovieSceneHelpers::GetPrioritySortedCustomBindingTypes(SupportedCustomBindingTypes)
```

<a id="sym-1091665"></a>

## FSequencer::SetViewRange

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 5893 · function

```
void FSequencer::SetViewRange(TRange<double> NewViewRange,EViewRangeInterpolation Interpolation)
```

AST · строки 5893–5938

```
5895 Если (!ensure(NewViewRange.HasUpperBound() && NewViewRange.HasLowerBound() && !NewViewRange.IsDegenerate()))
5897   Завершает вызов без значения
5900 Объявляет — const float AnimationLengthSeconds = Interpolation == EViewRangeInterpolation::Immediate ? 0.f : 0.1f;
5901 Если (AnimationLengthSeconds != 0.f)
5903   Если (ZoomAnimation.GetCurve(0).DurationSeconds != AnimationLengthSeconds)
5905     Записывает в ZoomAnimation значение FCurveSequence()
5906     Записывает в ZoomCurve значение ZoomAnimation.AddCurve(0.f, AnimationLengthSeconds, ECurveEaseFunction::QuadIn)
5909   Если (!ZoomAnimation.IsPlaying())
5911     Записывает в LastViewRange значение TargetViewRange
5912     Вызывает ZoomAnimation.Play( SequencerWidget.ToSharedRef() )
5914   Записывает в TargetViewRange значение NewViewRange
5916 Иначе
5918   Записывает в TargetViewRange значение LastViewRange = NewViewRange
5919   Вызывает ZoomAnimation.JumpToEnd()
5923 Объявляет — UMovieSceneSequence* FocusedMovieSequence = GetFocusedMovieSceneSequence();
5924 Если (FocusedMovieSequence != nullptr)
5926   Объявляет — UMovieScene* FocusedMovieScene = FocusedMovieSequence->GetMovieScene();
5927   Если (FocusedMovieScene != nullptr)
5929     Объявляет — FMovieSceneEditorData& EditorData = FocusedMovieScene->GetEditorData();
5930     Записывает в EditorData.ViewStart значение TargetViewRange.GetLowerBoundValue()
5931     Записывает в EditorData.ViewEnd значение TargetViewRange.GetUpperBoundValue()
5934     Записывает в EditorData.WorkStart значение FMath::Min(TargetViewRange.GetLowerBoundValue(), EditorData.WorkStart)
5935     Записывает в EditorData.WorkEnd значение FMath::Max(TargetViewRange.GetUpperBoundValue(), EditorData.WorkEnd)
```

<a id="sym-1091666"></a>

## FSequencer::OnClampRangeChanged

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 5941 · function

```
void FSequencer::OnClampRangeChanged(TRange<double> NewClampRange)
```

AST · строки 5941–5950

```
5943 Если (!NewClampRange.IsEmpty())
5945   Объявляет — FMovieSceneEditorData& EditorData = GetFocusedMovieSceneSequence()->GetMovieScene()->GetEditorData();
5947   Записывает в EditorData.WorkStart значение NewClampRange.GetLowerBoundValue()
5948   Записывает в EditorData.WorkEnd значение NewClampRange.GetUpperBoundValue()
```

<a id="sym-1091667"></a>

## FSequencer::OnGetNearestKey

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 5952 · function

```
FFrameNumber FSequencer::OnGetNearestKey(FFrameTime InTime,ENearestKeyOption NearestKeyOption)
```

AST · строки 5952–6102

```
5954 Объявляет — const FFrameNumber CurrentTime = InTime.FloorToFrame();
5956 Объявляет — const bool bComputeNearest = EnumHasAnyFlags(NearestKeyOption, ENearestKeyOption::NKO_SearchKeys | ENearestKeyOption::NKO_SearchSections | ENearestKeyOption::NKO_SearchMarkers);
5957 Если (!bComputeNearest)
5959   Возвращает CurrentTime
5962 Если (ViewModel->GetSelection()->Outliner.Num() == 0)
5964   Вызывает GetAllKeys(SelectedKeyCollection, SMALL_NUMBER)
5966 Иначе
5968   Вызывает GetKeysFromSelection(SelectedKeyCollection, SMALL_NUMBER)
5971 Объявляет — TOptional<FFrameNumber> NearestTime;
5973 Если (EnumHasAnyFlags(NearestKeyOption, ENearestKeyOption::NKO_SearchKeys) && SelectedKeyCollection.IsValid())
5975   Объявляет — TOptional<FFrameNumber> NearestKeyTime;
5977   Объявляет — TRange<FFrameNumber> FindRangeBackwards(TRangeBound<FFrameNumber>::Open(), CurrentTime);
5978   Объявляет — TOptional<FFrameNumber> NewTimeBackwards = SelectedKeyCollection->FindFirstKeyInRange(FindRangeBackwards, EFindKeyDirection::Backwards, EFindKeyType::FKT_Keys);
5980   Объявляет — TRange<FFrameNumber> FindRangeForwards(CurrentTime, TRangeBound<FFrameNumber>::Open());
5981   Объявляет — TOptional<FFrameNumber> NewTimeForwards = SelectedKeyCollection->FindFirstKeyInRange(FindRangeForwards, EFindKeyDirection::Forwards, EFindKeyType::FKT_Keys);
5982   Если (NewTimeForwards.IsSet())
5984     Если (NewTimeBackwards.IsSet())
5986       Если (FMath::Abs(NewTimeForwards.GetValue() - CurrentTime) < FMath::Abs(NewTimeBackwards.GetValue() - CurrentTime))
5988         Записывает в NearestKeyTime значение NewTimeForwards.GetValue()
5990       Иначе
5992         Записывает в NearestKeyTime значение NewTimeBackwards.GetValue()
5995     Иначе
5997       Записывает в NearestKeyTime значение NewTimeForwards.GetValue()
6000   Иначе
6000     Если (NewTimeBackwards.IsSet())
6002       Записывает в NearestKeyTime значение NewTimeBackwards.GetValue()
6005   Если (NearestKeyTime.IsSet())
6007     Записывает в NearestTime значение NearestKeyTime.GetValue()
6011 Если (EnumHasAnyFlags(NearestKeyOption, ENearestKeyOption::NKO_SearchSections) && SelectedKeyCollection.IsValid())
6013   Объявляет — TOptional<FFrameNumber> NearestSectionTime;
6015   Объявляет — TRange<FFrameNumber> FindRangeBackwards(TRangeBound<FFrameNumber>::Open(), CurrentTime);
6016   Объявляет — TOptional<FFrameNumber> NewTimeBackwards = SelectedKeyCollection->FindFirstKeyInRange(FindRangeBackwards, EFindKeyDirection::Backwards, EFindKeyType::FKT_Sections);
6018   Объявляет — TRange<FFrameNumber> FindRangeForwards(CurrentTime, TRangeBound<FFrameNumber>::Open());
6019   Объявляет — TOptional<FFrameNumber> NewTimeForwards = SelectedKeyCollection->FindFirstKeyInRange(FindRangeForwards, EFindKeyDirection::Forwards, EFindKeyType::FKT_Sections);
6020   Если (NewTimeForwards.IsSet())
6022     Если (NewTimeBackwards.IsSet())
6024       Если (FMath::Abs(NewTimeForwards.GetValue() - CurrentTime) < FMath::Abs(NewTimeBackwards.GetValue() - CurrentTime))
6026         Записывает в NearestSectionTime значение NewTimeForwards.GetValue()
6028       Иначе
6030         Записывает в NearestSectionTime значение NewTimeBackwards.GetValue()
6033     Иначе
6035       Записывает в NearestSectionTime значение NewTimeForwards.GetValue()
6038   Иначе
6038     Если (NewTimeBackwards.IsSet())
6040       Записывает в NearestSectionTime значение NewTimeBackwards.GetValue()
6043   Если (NearestSectionTime.IsSet())
6045     Если (!NearestTime.IsSet())
6047       Записывает в NearestTime значение NearestSectionTime.GetValue()
6049     Иначе
6049       Если (FMath::Abs(NearestSectionTime.GetValue() - CurrentTime) < FMath::Abs(NearestTime.GetValue() - CurrentTime))
6051         Записывает в NearestTime значение NearestSectionTime.GetValue()
6056 Если (EnumHasAnyFlags(NearestKeyOption, ENearestKeyOption::NKO_SearchMarkers))
6058   Объявляет — TArray<FFrameNumber> Markers;
6060   Объявляет — TArray<FMovieSceneMarkedFrame> MarkedFrames = GetMarkedFrames();
6061   Перебор — for (const FMovieSceneMarkedFrame& MarkedFrame : MarkedFrames)
6063     Вызывает Markers.Add(MarkedFrame.FrameNumber)
6066   Объявляет — TArray<FMovieSceneMarkedFrame> GlobalMarkedFrames = GetGlobalMarkedFrames();
6067   Перебор — for (const FMovieSceneMarkedFrame& GlobalMarkedFrame : GlobalMarkedFrames)
6069     Вызывает Markers.Add(GlobalMarkedFrame.FrameNumber)
6072   Если (UMovieSceneSequence* Sequence = GetFocusedMovieSceneSequence())
6074     Объявляет — const bool bInsetDisplayFrame = ScrubStyle == ESequencerScrubberStyle::FrameBlock && Settings->GetForceWholeFrames();
6075     Объявляет — FFrameRate LocalResolution = GetFocusedTickResolution();
6076     Объявляет — FFrameRate DisplayRate = GetFocusedDisplayRate();
6077     Объявляет — FFrameTime OneFrame = bInsetDisplayFrame ? FFrameRate::TransformTime(FFrameTime(1), DisplayRate, LocalResolution) : FFrameTime(1);
6079     Объявляет — TRange<FFrameNumber> PlaybackRange = Sequence->GetMovieScene()->GetPlaybackRange();
6080     Вызывает Markers.Add(UE::MovieScene::DiscreteInclusiveLower(PlaybackRange))
6081     Вызывает Markers.Add(UE::MovieScene::DiscreteExclusiveUpper(PlaybackRange) - OneFrame.FrameNumber)
6083     Объявляет — TRange<FFrameNumber> SelectionRange = Sequence->GetMovieScene()->GetSelectionRange();
6084     Вызывает Markers.Add(UE::MovieScene::DiscreteInclusiveLower(SelectionRange))
6085     Вызывает Markers.Add(UE::MovieScene::DiscreteExclusiveUpper(SelectionRange) - OneFrame.FrameNumber)
6088   Перебор — for (const FFrameNumber& FrameNumber : Markers)
6090     Если (!NearestTime.IsSet())
6092       Записывает в NearestTime значение FrameNumber
6094     Иначе
6094       Если (FMath::Abs(FrameNumber - CurrentTime) < FMath::Abs(NearestTime.GetValue() - CurrentTime))
6096         Записывает в NearestTime значение FrameNumber
6101 Возвращает NearestTime.IsSet() ? NearestTime.GetValue() : CurrentTime
```

<a id="sym-1091668"></a>

## FSequencer::OnScrubPositionChanged

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 6104 · function

```
void FSequencer::OnScrubPositionChanged(FFrameTime NewScrubPosition,bool bScrubbing,bool bEvaluate)
```

AST · строки 6104–6139

```
6106 Если (PlaybackState == EMovieScenePlayerStatus::Scrubbing)
6108   Если (!bScrubbing)
6110     Обновляет NewScrubPosition операцией += с ScrubLinearOffset
6111     Вызывает OnEndScrubbing()
6113   Иначе
6115     Вызывает UpdateAutoScroll(NewScrubPosition / GetFocusedTickResolution())
6118     Если (AutoscrubOffset.IsSet())
6120       Завершает вызов без значения
6125 Если (!bScrubbing && CVarAutoScrub->GetBool() && FSlateApplication::Get().GetModifierKeys().IsShiftDown())
6127   Вызывает AutoScrubToTime(NewScrubPosition)
6129 Иначе
6129   Если (bEvaluate)
6133     Записывает в PendingScrubPosition значение MakeTuple(NewScrubPosition, TimeOperationDomain)
6135   Иначе
6137     Вызывает SetLocalTimeDirectly(NewScrubPosition, bEvaluate)
```

<a id="sym-1091669"></a>

## FSequencer::OnBeginScrubbing

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 6142 · function

```
void FSequencer::OnBeginScrubbing()
```

AST · строки 6142–6151

```
6144 Вызывает SetPlaybackStatus(EMovieScenePlayerStatus::Scrubbing)
6145 Вызывает SequencerWidget->RegisterActiveTimerForPlayback()
6147 Записывает в ScrubLinearOffset значение FFrameTime(0)
6148 Записывает в ScrubStartBreadcrumbs значение CurrentTimeBreadcrumbs
6150 Вызывает OnBeginScrubbingDelegate.Broadcast()
```

<a id="sym-1091670"></a>

## FSequencer::OnEndScrubbing

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 6154 · function

```
void FSequencer::OnEndScrubbing()
```

AST · строки 6154–6164

```
6156 Вызывает SetPlaybackStatus(EMovieScenePlayerStatus::Stopped)
6157 Вызывает AutoscrubOffset.Reset()
6158 Вызывает StopAutoscroll()
6160 Записывает в ScrubStartBreadcrumbs значение FMovieSceneTransformBreadcrumbs()
6161 Записывает в ScrubLinearOffset значение FFrameTime(0)
6163 Вызывает OnEndScrubbingDelegate.Broadcast()
```

<a id="sym-1091671"></a>

## FSequencer::OnPlaybackRangeBeginDrag

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 6167 · function

```
void FSequencer::OnPlaybackRangeBeginDrag()
```

AST · строки 6167–6173

```
6169 Записывает в bIsDraggingPlaybackRange значение true
6170 Записывает в bPlaybackRangeChangedDuringDrag значение false
6172 Вызывает GEditor->BeginTransaction(LOCTEXT("SetPlaybackRange_Transaction", "Set Playback Range"))
```

<a id="sym-1091672"></a>

## FSequencer::OnPlaybackRangeEndDrag

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 6176 · function

```
void FSequencer::OnPlaybackRangeEndDrag()
```

AST · строки 6176–6188

```
6178 Вызывает GEditor->EndTransaction()
6180 Записывает в bIsDraggingPlaybackRange значение false
6182 Если (bPlaybackRangeChangedDuringDrag)
6184   Записывает в bPlaybackRangeChangedDuringDrag значение false
6186   Вызывает NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
```

<a id="sym-1091673"></a>

## FSequencer::OnSelectionRangeBeginDrag

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 6191 · function

```
void FSequencer::OnSelectionRangeBeginDrag()
```

AST · строки 6191–6194

```
6193 Вызывает GEditor->BeginTransaction(LOCTEXT("SetSelectionRange_Transaction", "Set Selection Range"))
```

<a id="sym-1091674"></a>

## FSequencer::OnSelectionRangeEndDrag

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 6197 · function

```
void FSequencer::OnSelectionRangeEndDrag()
```

Передаёт управление GEditor->EndTransaction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 6197–6200

```
6199 Вызывает GEditor->EndTransaction()
```

<a id="sym-1091675"></a>

## FSequencer::OnMarkBeginDrag

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 6203 · function

```
void FSequencer::OnMarkBeginDrag()
```

AST · строки 6203–6207

```
6205 Записывает в bDraggingMarks значение true
6206 Вызывает GEditor->BeginTransaction(LOCTEXT("SetMark_Transaction", "Set Mark"))
```

<a id="sym-1091676"></a>

## FSequencer::OnMarkEndDrag

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 6210 · function

```
void FSequencer::OnMarkEndDrag()
```

AST · строки 6210–6220

```
6212 Записывает в bDraggingMarks значение false
6213 Объявляет — UMovieSceneSequence* Sequence = GetFocusedMovieSceneSequence();
6214 Объявляет — UMovieScene* OwnerMovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
6215 Если (OwnerMovieScene)
6217   Вызывает OwnerMovieScene->SortMarkedFrames()
6219 Вызывает GEditor->EndTransaction()
```

<a id="sym-1091677"></a>

## FSequencer::GetFrameTimeText

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 6224 · function

```
FString FSequencer::GetFrameTimeText() const
```

AST · строки 6224–6255

```
6226 Объявляет — using namespace UE::MovieScene;
6228 Объявляет — const bool bWarpedTime = Settings->GetTimeWarpDisplayMode() == ESequencerTimeWarpDisplay::WarpedTime;
6230 Объявляет — const FMovieSceneSequenceTransform* RootToParentChainTransform = bWarpedTime ? &RootToWarpedLocalTransform : &RootToUnwarpedLocalTransform;
6234 Объявляет — FFrameTime LocalTime = bWarpedTime ? GlobalPlaybackWarpTransform.TransformTime(GetGlobalTime().Time) : GetGlobalTime().Time;
6236 Если (ScrubPositionParent.IsSet() && ScrubPositionParent.GetValue() != MovieSceneSequenceID::Root)
6238   Если (const FMovieSceneSequenceHierarchy* Hierarchy = CompiledDataManager->FindHierarchy(RootTemplateInstance.GetCompiledDataID()))
6240     Перебор — for (const TTuple<FMovieSceneSequenceID, FMovieSceneSubSequenceData>& Pair : Hierarchy->AllSubSequenceData())
6242       Если (Pair.Key == ScrubPositionParent.GetValue())
6244         Записывает в RootToParentChainTransform значение bWarpedTime ? &Pair.Value.RootToSequenceTransform : &Pair.Value.RootToUnwarpedLocalTransform
6247         Выходит из ближайшего цикла или switch — break;
6251   Записывает в LocalTime значение RootToParentChainTransform->TransformTime(GetGlobalTime().Time, FTransformTimeParams().IgnoreClamps())
6254 Возвращает GetNumericTypeInterface()->ToString(LocalTime.GetFrame().Value)
```

<a id="sym-1091678"></a>

## FSequencer::GetScrubPositionParent

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 6257 · function

```
FMovieSceneSequenceID FSequencer::GetScrubPositionParent() const
```

AST · строки 6257–6264

```
6259 Если (ScrubPositionParent.IsSet())
6261   Возвращает ScrubPositionParent.GetValue()
6263 Возвращает MovieSceneSequenceID::Invalid
```

<a id="sym-1091679"></a>

## FSequencer::GetScrubPositionParentChain

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 6267 · function

```
TArray<FMovieSceneSequenceID> FSequencer::GetScrubPositionParentChain() const
```

AST · строки 6267–6275

```
6269 Объявляет — TArray<FMovieSceneSequenceID> ParentChain;
6270 Перебор — for (FMovieSceneSequenceID SequenceID : ActiveTemplateIDs)
6272   Вызывает ParentChain.Add(SequenceID)
6274 Возвращает ParentChain
```

<a id="sym-1091680"></a>

## FSequencer::OnScrubPositionParentChanged

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 6277 · function

```
void FSequencer::OnScrubPositionParentChanged(FMovieSceneSequenceID InScrubPositionParent)
```

AST · строки 6277–6287

```
6279 Если (InScrubPositionParent == GetFocusedTemplateID())
6281   Вызывает ScrubPositionParent.Reset()
6283 Иначе
6285   Записывает в ScrubPositionParent значение InScrubPositionParent
```

<a id="sym-1091681"></a>

## FSequencer::StartAutoscroll

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 6289 · function

```
void FSequencer::StartAutoscroll(float UnitsPerS)
```

Выполняет присваивание AutoscrollOffset из UnitsPerS. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 6289–6292

```
6291 Записывает в AutoscrollOffset значение UnitsPerS
```

<a id="sym-1091682"></a>

## FSequencer::StopAutoscroll

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 6295 · function

```
void FSequencer::StopAutoscroll()
```

AST · строки 6295–6299

```
6297 Вызывает AutoscrollOffset.Reset()
6298 Вызывает AutoscrubOffset.Reset()
```

<a id="sym-1091683"></a>

## FSequencer::OnToggleAutoScroll

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 6302 · function

```
void FSequencer::OnToggleAutoScroll()
```

AST · строки 6302–6305

```
6304 Вызывает Settings->SetAutoScrollEnabled(!Settings->GetAutoScrollEnabled())
```

<a id="sym-1091684"></a>

## FSequencer::IsAutoScrollEnabled

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 6308 · function

```
bool FSequencer::IsAutoScrollEnabled() const
```

Возвращает результат Settings->GetAutoScrollEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6308–6311

```
6310 Возвращает Settings->GetAutoScrollEnabled()
```

<a id="sym-1091685"></a>

## FSequencer::FindInContentBrowser

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 6314 · function

```
void FSequencer::FindInContentBrowser()
```

AST · строки 6314–6323

```
6316 Если (GetFocusedMovieSceneSequence())
6318   Объявляет — TArray<UObject*> ObjectsToFocus;
6319   Вызывает ObjectsToFocus.Add(GetCurrentAsset())
6321   Вызывает GEditor->SyncBrowserToObjects(ObjectsToFocus)
```

<a id="sym-1091686"></a>

## FSequencer::BrowseToObject

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 6325 · function

```
void FSequencer::BrowseToObject()
```

AST · строки 6325–6346

```
6327 Объявляет — using namespace UE::Sequencer;
6329 Объявляет — TArray<UObject*> ObjectsToFocus;
6331 Перебор — for (TViewModelPtr<FSectionModel> SectionModel : ViewModel->GetSelection()->TrackArea.Filter<FSectionModel>())
6333   Если (UMovieSceneSection* Section = SectionModel->GetSection())
6335     Если (UObject* ObjectToFocus = Section->GetSourceObject())
6337       Вызывает ObjectsToFocus.Add(ObjectToFocus)
6342 Если (ObjectsToFocus.Num() > 0)
6344   Вызывает GEditor->SyncBrowserToObjects(ObjectsToFocus)
```

<a id="sym-1091687"></a>

## FSequencer::GetCurrentAsset

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 6348 · function

```
UObject * FSequencer::GetCurrentAsset() const
```

AST · строки 6348–6353

```
6352 Возвращает GetFocusedMovieSceneSequence()->GetMovieScene()->GetOuter()
```

<a id="sym-1091688"></a>

## FSequencer::IsReadOnly

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 6355 · function

```
bool FSequencer::IsReadOnly() const
```

AST · строки 6355–6358

```
6357 Возвращает bReadOnly || (GetFocusedMovieSceneSequence() && GetFocusedMovieSceneSequence()->GetMovieScene() && GetFocusedMovieSceneSequence()->GetMovieScene()->IsReadOnly())
```

<a id="sym-1091689"></a>

## FSequencer::ExternalSelectionHasChanged

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 6360 · function

```
void FSequencer::ExternalSelectionHasChanged()
```

Передаёт управление SynchronizeSequencerSelectionWithExternalSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 6360–6363

```
6362 Вызывает SynchronizeSequencerSelectionWithExternalSelection()
```

<a id="sym-1091690"></a>

## FSequencer::MakeNewSpawnable

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 6365 · function

```
FGuid FSequencer::MakeNewSpawnable(UObject & Object,UActorFactory * ActorFactory,bool bSetupDefaults)
```

AST · строки 6365–6381

```
6367 Объявляет — const FScopedTransaction Transaction(LOCTEXT("UndoAddingObject", "Add Object to MovieScene"));
6369 Объявляет — TArray<UMovieSceneFolder*> SelectedParentFolders;
6370 Объявляет — FString NewNodePath;
6371 Вызывает CalculateSelectedFolderAndPath(SelectedParentFolders, NewNodePath)
6373 Объявляет — FGuid NewGuid = FSequencerUtilities::MakeNewSpawnable(AsShared(), Object, ActorFactory, bSetupDefaults);
6375 Если (SelectedParentFolders.Num() > 0)
6377   Вызывает SelectedParentFolders[0]->AddChildObjectBinding(NewGuid)
6380 Возвращает NewGuid
```

<a id="sym-1091691"></a>

## FSequencer::AddSubSequence

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 6383 · function

```
void FSequencer::AddSubSequence(UMovieSceneSequence * Sequence)
```

AST · строки 6383–6408

```
6388 Объявляет — UMovieScene* OwnerMovieScene = GetFocusedMovieSceneSequence()->GetMovieScene();
6390 Если (OwnerMovieScene->IsReadOnly())
6392   Вызывает FSequencerUtilities::ShowReadOnlyError()
6393   Завершает вызов без значения
6397 Объявляет — const FScopedTransaction Transaction( LOCTEXT("UndoAddingObject", "Add Object to MovieScene") );
6398 Вызывает OwnerMovieScene->Modify()
6400 Объявляет — UMovieSceneSubTrack* SubTrack = OwnerMovieScene->AddTrack<UMovieSceneSubTrack>();
6402 Объявляет — FFrameNumber Duration = ConvertFrameTime( Sequence->GetMovieScene()->GetPlaybackRange().Size<FFrameNumber>(), Sequence->GetMovieScene()->GetTickResolution(), OwnerMovieScene->GetTickResolution()).FloorToFrame();
6407 Вызывает SubTrack->AddSequence(Sequence, GetLocalTime().Time.FloorToFrame(), Duration.Value)
```

<a id="sym-1091692"></a>

## FSequencer::OnHandleAssetDropped

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 6411 · function

```
bool FSequencer::OnHandleAssetDropped(UObject * DroppedAsset,const FGuid & TargetObjectGuid)
```

AST · строки 6411–6427

```
6413 Объявляет — bool bWasConsumed = false;
6414 Цикл — for (int32 i = 0; i < TrackEditors.Num(); ++i)
6416   Объявляет — bool bWasHandled = TrackEditors[i]->HandleAssetAdded(DroppedAsset, TargetObjectGuid);
6417   Если (bWasHandled)
6422     Вызывает check(!bWasConsumed)
6423     Записывает в bWasConsumed значение true
6426 Возвращает bWasConsumed
```

<a id="sym-1091693"></a>

## FSequencer::OnRequestNodeDeleted

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 6429 · function

```
bool FSequencer::OnRequestNodeDeleted(TSharedRef<FViewModel> NodeToBeDeleted,const bool bKeepState)
```

AST · строки 6429–6502

```
6431 Объявляет — using namespace UE::Sequencer;
6432 Объявляет — using namespace UE::MovieScene;
6435 Объявляет — TViewModelPtr<FSequenceModel> OwnerModel = NodeToBeDeleted->FindAncestorOfType<FSequenceModel>();
6436 Если (!OwnerModel)
6438   Возвращает false
6441 Объявляет — UMovieScene* OwnerMovieScene = OwnerModel->GetMovieScene();
6442 Если (OwnerMovieScene->IsReadOnly())
6444   Вызывает FSequencerUtilities::ShowReadOnlyError()
6445   Возвращает false
6448 Если (bKeepState)
6450   Объявляет — FMovieSceneSequenceID SequenceID = OwnerModel->GetSequenceID();
6452   Перебор — for (const TViewModelPtr<IObjectBindingExtension>& ObjectBinding : NodeToBeDeleted->GetDescendantsOfType<IObjectBindingExtension>(true, EViewModelListType::Outliner))
6455     Перебор — for (TWeakObjectPtr<> WeakObject : FindBoundObjects(ObjectBinding->GetObjectGuid(), SequenceID))
6457       Если (WeakObject.IsValid())
6459         Объявляет — TArray<UObject*> SubObjects;
6460         Вызывает GetObjectsWithOuter(WeakObject.Get(), SubObjects)
6462         Вызывает PreAnimatedState.DiscardAndRemoveEntityTokensForObject(*WeakObject.Get())
6464         Перебор — for (UObject* SubObject : SubObjects)
6466           Если (SubObject)
6468             Вызывает PreAnimatedState.DiscardAndRemoveEntityTokensForObject(*SubObject)
6476 Если (IDeletableExtension* Deletable = NodeToBeDeleted->CastThis<IDeletableExtension>())
6478   Если (!Deletable->CanDelete(nullptr))
6480     Возвращает false
6483   Вызывает Deletable->Delete()
6485   Объявляет — const TViewModelPtr<IOutlinerExtension> OutlinerItem = NodeToBeDeleted->CastThisShared<IOutlinerExtension>();
6487   Объявляет — const TSharedPtr<FSequencerFilterBar> FilterBar = GetFilterBar();
6488   Если (FilterBar->HasIsolatedTracks())
6490     Вызывает FilterBar->UnisolateTracks({ OutlinerItem })
6493   Если (FilterBar->HasHiddenTracks())
6495     Вызывает FilterBar->UnhideTracks({ OutlinerItem })
6498   Возвращает true
6501 Возвращает false
```

<a id="sym-1091694"></a>

## FSequencer::MatchesContext

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 6504 · function

```
bool FSequencer::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjects) const
```

AST · строки 6504–6525

```
6507 Перебор — for (const TPair<UObject*, FTransactionObjectEvent>& TransactionObjectPair : TransactionObjects)
6509   Если (TransactionObjectPair.Value.HasPendingKillChange())
6511     Возвращает true
6514   Объявляет — UObject* Object = TransactionObjectPair.Key;
6515   Цикл с условием — while (Object != nullptr)
6517     Если (Object->GetClass()->IsChildOf(UMovieSceneSignedObject::StaticClass()))
6519       Возвращает true
6521     Записывает в Object значение Object->GetOuter()
6524 Возвращает false
```

<a id="sym-1091695"></a>

## FSequencer::PostUndo

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 6527 · function

```
void FSequencer::PostUndo(bool bSuccess)
```

AST · строки 6527–6547

```
6529 Если (UE::Sequencer::bEvaluateOnUndo)
6531   Вызывает NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::Unknown)
6533 Вызывает SynchronizeSequencerSelectionWithExternalSelection()
6534 Вызывает OnNodeGroupsCollectionChanged()
6536 Объявляет — UMovieSceneSequence* Sequence = GetFocusedMovieSceneSequence();
6537 Объявляет — UMovieScene* OwnerMovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
6538 Если (OwnerMovieScene)
6540   Вызывает OwnerMovieScene->SortMarkedFrames()
6543 Вызывает NodeTree->SortAllNodesAndDescendants()
6544 Вызывает NodeTree->RequestFilterUpdate()
6546 Вызывает OnActivateSequenceEvent.Broadcast(ActiveTemplateIDs.Top())
```

<a id="sym-1091696"></a>

## FSequencer::OnNewActorsDropped

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 6549 · function

```
void FSequencer::OnNewActorsDropped(const TArray<UObject * > & DroppedObjects,const TArray<AActor * > & DroppedActors)
```

AST · строки 6549–6659

```
6551 Объявляет — UMovieSceneSequence* Sequence = GetFocusedMovieSceneSequence();
6552 Объявляет — UMovieScene* OwnerMovieScene = Sequence->GetMovieScene();
6554 Объявляет — bool bAddSpawnable = FSlateApplication::Get().GetModifierKeys().IsShiftDown() && Sequence->AllowsSpawnableObjects();
6555 Объявляет — bool bAddPossessable = FSlateApplication::Get().GetModifierKeys().IsControlDown();
6556 Объявляет — bool bAddReplaceable = FSlateApplication::Get().GetModifierKeys().IsAltDown();
6558 Если (bAddSpawnable || bAddPossessable || bAddReplaceable)
6560   Объявляет — TArray<AActor*> SpawnedActors;
6562   Объявляет — const FScopedTransaction Transaction(LOCTEXT("UndoAddActors", "Add Actors to Sequencer"));
6564   Если (OwnerMovieScene->IsReadOnly())
6566     Вызывает FSequencerUtilities::ShowReadOnlyError()
6567     Завершает вызов без значения
6570   Вызывает Sequence->Modify()
6572   Объявляет — TArray<UMovieSceneFolder*> SelectedParentFolders;
6573   Объявляет — FString NewNodePath;
6574   Вызывает CalculateSelectedFolderAndPath(SelectedParentFolders, NewNodePath)
6575   Объявляет — UMovieSceneFolder* ParentFolder = SelectedParentFolders.Num() > 0 ? SelectedParentFolders[0] : nullptr;
6577   Перебор — for ( AActor* Actor : DroppedActors )
6579     Если (AActor* NewActor = Actor)
6581       Объявляет — FGuid PossessableGuid = FSequencerUtilities::CreateBinding(AsShared(), *NewActor);
6582       Объявляет — FGuid NewGuid = PossessableGuid;
6584       Если (bAddSpawnable || bAddReplaceable)
6586         Объявляет — TSubclassOf<UMovieSceneCustomBinding> CustomBindingClass = bAddSpawnable ? UMovieSceneSpawnableActorBinding::StaticClass() : UMovieSceneReplaceableActorBinding::StaticClass();
6588         Объявляет — const FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences();
6590         Если (BindingReferences)
6592           Перебор — for (const FMovieSceneBindingReference& Reference : BindingReferences->GetReferences(PossessableGuid))
6594             Перебор — for (const TSubclassOf<UMovieSceneCustomBinding>& SupportedCustomBindingType : SupportedCustomBindingTypes)
6596               Если (SupportedCustomBindingType && SupportedCustomBindingType->IsChildOf(CustomBindingClass) && SupportedCustomBindingType->GetDefaultObject<UMovieSceneCustomBinding>()->SupportsConversionFromBinding(Reference, Actor))
6599                 Объявляет — FMovieScenePossessable* NewPossessable = FSequencerUtilities::ConvertToCustomBinding(AsShared(), NewGuid, CustomBindingClass);
6601                 Если (NewPossessable)
6603                   Перебор — for (TWeakObjectPtr<> WeakObject : FindBoundObjects(NewPossessable->GetGuid(), ActiveTemplateIDs.Top()))
6605                     Объявляет — AActor* SpawnedActor = Cast<AActor>(WeakObject.Get());
6606                     Если (SpawnedActor)
6608                       Вызывает SpawnedActors.Add(SpawnedActor)
6609                       Записывает в NewActor значение SpawnedActor
6613                   Записывает в NewGuid значение NewPossessable->GetGuid()
6615                 Выходит из ближайшего цикла или switch — break;
6622       Вызывает OnActorAddedToSequencerEvent.Broadcast(NewActor, NewGuid)
6624       Если (NewActor && (NewActor->GetClass() == ACameraRig_Rail::StaticClass() || NewActor->GetClass() == ACameraRig_Crane::StaticClass()))
6626         Объявляет — ACineCameraActor* OutActor;
6627         Вызывает FSequencerUtilities::CreateCameraWithRig(AsShared(), NewActor, bAddSpawnable, OutActor)
6630       Если (ParentFolder)
6632         Вызывает ParentFolder->AddChildObjectBinding(NewGuid)
6637   Если (SpawnedActors.Num())
6639     Объявляет — const bool bNotifySelectionChanged = true;
6640     Объявляет — const bool bDeselectBSP = true;
6641     Объявляет — const bool bWarnAboutTooManyActors = false;
6642     Объявляет — const bool bSelectEvenIfHidden = false;
6644     Вызывает GEditor->GetSelectedActors()->Modify()
6645     Вызывает GEditor->GetSelectedActors()->BeginBatchSelectOperation()
6646     Вызывает GEditor->SelectNone( bNotifySelectionChanged, bDeselectBSP, bWarnAboutTooManyActors )
6647     Перебор — for (auto SpawnedActor : SpawnedActors)
6649       Вызывает GEditor->SelectActor( SpawnedActor, true, bNotifySelectionChanged, bSelectEvenIfHidden )
6651     Вызывает GEditor->GetSelectedActors()->EndBatchSelectOperation()
6652     Вызывает GEditor->NoteSelectionChange()
6655   Вызывает NotifyMovieSceneDataChanged( EMovieSceneDataChangeType::MovieSceneStructureItemsChanged )
6657   Вызывает SynchronizeSequencerSelectionWithExternalSelection()
```

<a id="sym-1091697"></a>

## FSequencer::SetShowCurveEditor

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 6661 · function

```
void FSequencer::SetShowCurveEditor(bool bInShowCurveEditor)
```

AST · строки 6661–6666

```
6663 Вызывает SequencerWidget->OnCurveEditorVisibilityChanged(bInShowCurveEditor)
6665 Вызывает GetSequencerSettings()->SetCurveEditorVisible(bInShowCurveEditor)
```

<a id="sym-1091698"></a>

## FSequencer::GetCurveEditorIsVisible

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 6668 · function

```
bool FSequencer::GetCurveEditorIsVisible() const
```

AST · строки 6668–6687

```
6670 Объявляет — using namespace UE::Sequencer;
6673 Если (!GetHostCapabilities().bSupportsCurveEditor)
6675   Возвращает false
6680 Объявляет — FCurveEditorExtension* CurveEditorExtension = ViewModel->CastDynamic<FCurveEditorExtension>();
6681 Если (ensure(CurveEditorExtension))
6683   Возвращает CurveEditorExtension->IsCurveEditorOpen()
6686 Возвращает false
```

<a id="sym-1091699"></a>

## FSequencer::SaveCurrentMovieScene

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 6689 · function

```
void FSequencer::SaveCurrentMovieScene()
```

AST · строки 6689–6720

```
6691 Вызывает UE::Sequencer::CaptureThumbnailForAssetBlocking( *GetCurrentAsset(), *this, Settings->GetThumbnailCaptureSettings() )
6697 Вызывает OnPreSaveEvent.Broadcast(*this)
6699 Объявляет — TArray<UPackage*> PackagesToSave;
6700 Объявляет — TArray<UMovieScene*> MovieScenesToSave;
6701 Вызывает MovieSceneHelpers::GetDescendantMovieScenes(GetRootMovieSceneSequence(), MovieScenesToSave)
6702 Перебор — for (UMovieScene* MovieSceneToSave : MovieScenesToSave)
6704   Объявляет — UPackage* MovieScenePackageToSave = MovieSceneToSave->GetOuter()->GetOutermost();
6705   Если (MovieScenePackageToSave->IsDirty())
6707     Вызывает PackagesToSave.AddUnique(MovieScenePackageToSave)
6712 Объявляет — const bool bCheckDirty = PackagesToSave.Num() > 1;
6713 Объявляет — const bool bPromptToSave = PackagesToSave.Num() > 1;
6715 Вызывает FEditorFileUtils::PromptForCheckoutAndSave( PackagesToSave, bCheckDirty, bPromptToSave )
6717 Вызывает ForceEvaluate()
6719 Вызывает OnPostSaveEvent.Broadcast(*this)
```

<a id="sym-1091700"></a>

## FSequencer::SaveCurrentMovieSceneAs

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 6722 · function

```
void FSequencer::SaveCurrentMovieSceneAs()
```

AST · строки 6722–6749

```
6724 Если (!GetHostCapabilities().bSupportsSaveMovieSceneAsset)
6726   Завершает вызов без значения
6729 Объявляет — TSharedPtr<IToolkitHost> MyToolkitHost = GetToolkitHost();
6730 Вызывает check(MyToolkitHost)
6732 Объявляет — TArray<UObject*> AssetsToSave;
6733 Вызывает AssetsToSave.Add(GetCurrentAsset())
6735 Объявляет — TArray<UObject*> SavedAssets;
6736 Вызывает FEditorFileUtils::SaveAssetsAs(AssetsToSave, SavedAssets)
6738 Если (SavedAssets.Num() == 0)
6740   Завершает вызов без значения
6743 Если ((SavedAssets[0] != AssetsToSave[0]) && (SavedAssets[0] != nullptr))
6745   Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
6746   Вызывает AssetEditorSubsystem->CloseAllEditorsForAsset(AssetsToSave[0])
6747   Вызывает AssetEditorSubsystem->OpenEditorForAssets_Advanced(SavedAssets, EToolkitMode::Standalone, MyToolkitHost.ToSharedRef())
```

<a id="sym-1091701"></a>

## FSequencer::AddActors

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 6751 · function

```
TArray<FGuid> FSequencer::AddActors(const TArray<TWeakObjectPtr<AActor>> & InActors,bool bSelectActors)
```

AST · строки 6751–6834

```
6753 Объявляет — using namespace UE::Sequencer;
6755 Объявляет — const FScopedTransaction Transaction(LOCTEXT("UndoPossessingObject", "Possess Object in Sequencer"));
6757 Объявляет — TArray<FGuid> PossessableGuids = FSequencerUtilities::AddActors(AsShared(), InActors);
6759 Если (PossessableGuids.Num())
6762   Объявляет — TArray<UMovieSceneFolder*> SelectedParentFolders;
6763   Объявляет — FString NewNodePath;
6764   Если (ViewModel->GetSelection()->Outliner.Num() > 0)
6766     Перебор — for (FViewModelPtr CurrentItem : ViewModel->GetSelection()->Outliner)
6768       Если (TSharedPtr<FFolderModel> Folder = CurrentItem->FindAncestorOfType<FFolderModel>(true))
6770         Вызывает SelectedParentFolders.Add(Folder->GetFolder())
6774         Если (NewNodePath.Len() == 0)
6777           Записывает в NewNodePath значение FString::Printf(TEXT("%s."), *IOutlinerExtension::GetPathName(*Folder))
6780           Вызывает Folder->SetExpansion(true)
6786   Если (bSelectActors)
6791     Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
6792     Вызывает SelectedActors->BeginBatchSelectOperation()
6793     Вызывает SelectedActors->Modify()
6794     Вызывает GEditor->SelectNone(false, true)
6795     Перебор — for (TWeakObjectPtr<AActor> WeakActor : InActors)
6797       Если (AActor* Actor = WeakActor.Get())
6799         Вызывает GEditor->SelectActor(Actor, true, false)
6802     Вызывает SelectedActors->EndBatchSelectOperation()
6803     Вызывает GEditor->NoteSelectionChange()
6807   Если (SelectedParentFolders.Num() > 0)
6809     Перебор — for (const FGuid& Possessable : PossessableGuids)
6811       Вызывает SelectedParentFolders[0]->Modify()
6812       Вызывает SelectedParentFolders[0]->AddChildObjectBinding(Possessable)
6817   Если (bSelectActors)
6819     Перебор — for (const FGuid& Possessable : PossessableGuids)
6821       Объявляет — FString PossessablePath = NewNodePath + Possessable.ToString();
6824       Вызывает SequencerWidget->AddAdditionalPathToSelectionSet(PossessablePath)
6829 Вызывает RefreshTree()
6831 Вызывает SynchronizeSequencerSelectionWithExternalSelection()
6833 Возвращает PossessableGuids
```

<a id="sym-1091702"></a>

## FSequencer::AddEmptyBinding

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 6836 · function

```
FGuid FSequencer::AddEmptyBinding()
```

AST · строки 6836–6882

```
6838 Объявляет — using namespace UE::Sequencer;
6840 Объявляет — const FScopedTransaction Transaction(LOCTEXT("UndoAddEmptyBinding", "Add Empty Binding to Sequencer"));
6842 Объявляет — FGuid PossessableGuid;
6844 Объявляет — UMovieSceneSequence* Sequence = GetFocusedMovieSceneSequence();
6845 Если (!Sequence)
6847   Возвращает PossessableGuid
6850 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
6851 Если (!MovieScene)
6853   Возвращает PossessableGuid
6856 Если (MovieScene->IsReadOnly())
6858   Вызывает FSequencerUtilities::ShowReadOnlyError()
6859   Возвращает PossessableGuid
6862 Вызывает Sequence->Modify()
6864 Объявляет — UObject* Context = GetPlaybackContext();
6867 Объявляет — TArray<FName> PossessableNames;
6868 Цикл — for (int32 i = 0; i < MovieScene->GetPossessableCount(); ++i)
6870   Вызывает PossessableNames.Add(*MovieScene->GetPossessable(i).GetName())
6872 Объявляет — FName PossessableName = FSequencerUtilities::GetUniqueName(TEXT("EmptyBinding"), PossessableNames);
6874 Объявляет — UE::Sequencer::FCreateBindingParams CreateBindingParams;
6875 Записывает в CreateBindingParams.bAllowCustomBinding значение false
6876 Записывает в CreateBindingParams.BindingNameOverride значение PossessableName.ToString()
6877 Записывает в CreateBindingParams.bAllowEmptyBinding значение true
6878 Записывает в PossessableGuid значение FSequencerUtilities::CreateOrReplaceBinding(SharedThis(this), nullptr, CreateBindingParams)
6879 Вызывает RefreshTree()
6881 Возвращает PossessableGuid
```

<a id="sym-1091703"></a>

## FSequencer::OnSelectionChanged

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 6884 · function

```
void FSequencer::OnSelectionChanged()
```

Передаёт управление HandleSelectedOutlinerNodesChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 6884–6887

```
6886 Вызывает HandleSelectedOutlinerNodesChanged()
```

<a id="sym-1091704"></a>

## FSequencer::HandleSelectedOutlinerNodesChanged

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 6889 · function

```
void FSequencer::HandleSelectedOutlinerNodesChanged()
```

AST · строки 6889–6924

```
6891 Объявляет — using namespace UE::Sequencer;
6893 Вызывает SynchronizeExternalSelectionWithSequencerSelection()
6895 Объявляет — TSet<UMovieSceneTrack*> SelectedTracks;
6896 Перебор — for (TViewModelPtr<ITrackExtension> TrackModel : ViewModel->GetSelection()->Outliner.Filter<ITrackExtension>())
6898   Если (UMovieSceneTrack* Track = TrackModel->GetTrack())
6900     Вызывает SelectedTracks.Add(Track)
6904 Перебор — for (TViewModelPtr<ITrackRowExtension> TrackRowModel : ViewModel->GetSelection()->Outliner.Filter<ITrackRowExtension>())
6906   Если (UMovieSceneTrack* Track = TrackRowModel->GetParentTrack())
6908     Вызывает SelectedTracks.Add(Track)
6912 Объявляет — TArray<UMovieSceneSection*> SelectedSections;
6913 Перебор — for (TViewModelPtr<FSectionModel> SectionModel : ViewModel->GetSelection()->TrackArea.Filter<FSectionModel>())
6915   Если (UMovieSceneSection* Section = SectionModel->GetSection())
6917     Вызывает SelectedSections.Add(Section)
6921 Вызывает OnSelectionChangedObjectGuidsDelegate.Broadcast(ViewModel->GetSelection()->GetBoundObjectsGuids().Array())
6922 Вызывает OnSelectionChangedTracksDelegate.Broadcast(SelectedTracks.Array())
6923 Вызывает OnSelectionChangedSectionsDelegate.Broadcast(SelectedSections)
```

<a id="sym-1091705"></a>

## FSequencer::AddNodeGroupsCollectionChangedDelegate

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 6926 · function

```
void FSequencer::AddNodeGroupsCollectionChangedDelegate()
```

AST · строки 6926–6937

```
6928 Объявляет — UMovieSceneSequence* MovieSceneSequence = GetFocusedMovieSceneSequence();
6929 Объявляет — UMovieScene* MovieScene = MovieSceneSequence ? MovieSceneSequence->GetMovieScene() : nullptr;
6930 Если (ensure(MovieScene))
6932   Если (!MovieScene->GetNodeGroups().OnNodeGroupCollectionChanged().IsBoundToObject(this))
6934     Вызывает MovieScene->GetNodeGroups().OnNodeGroupCollectionChanged().AddSP(this, &FSequencer::OnNodeGroupsCollectionChanged)
```

<a id="sym-1091706"></a>

## FSequencer::RemoveNodeGroupsCollectionChangedDelegate

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 6939 · function

```
void FSequencer::RemoveNodeGroupsCollectionChangedDelegate()
```

AST · строки 6939–6947

```
6941 Объявляет — UMovieSceneSequence* MovieSceneSequence = GetFocusedMovieSceneSequence();
6942 Объявляет — UMovieScene* MovieScene = MovieSceneSequence ? MovieSceneSequence->GetMovieScene() : nullptr;
6943 Если (MovieScene)
6945   Вызывает MovieScene->GetNodeGroups().OnNodeGroupCollectionChanged().RemoveAll(this)
```

<a id="sym-1091707"></a>

## FSequencer::OnNodeGroupsCollectionChanged

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 6949 · function

```
void FSequencer::OnNodeGroupsCollectionChanged()
```

AST · строки 6949–6958

```
6951 Объявляет — TSharedPtr<SSequencerGroupManager> NodeGroupManager = SequencerWidget->GetNodeGroupsManager();
6952 Если (NodeGroupManager)
6954   Вызывает NodeGroupManager->RefreshNodeGroups()
6957 Вызывает NodeTree->NodeGroupsCollectionChanged()
```

<a id="sym-1091708"></a>

## FSequencer::AddSelectedNodesToNewNodeGroup

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 6960 · function

```
void FSequencer::AddSelectedNodesToNewNodeGroup()
```

AST · строки 6960–7011

```
6962 Объявляет — using namespace UE::Sequencer;
6964 Объявляет — UMovieScene* MovieScene = GetFocusedMovieSceneSequence()->GetMovieScene();
6966 Если (MovieScene->IsReadOnly())
6968   Завершает вызов без значения
6971 Если (ViewModel->GetSelection()->Outliner.Num() == 0)
6973   Завершает вызов без значения
6976 Объявляет — TSet<FString> NodesToAdd;
6977 Перебор — for (FViewModelPtr Item : ViewModel->GetSelection()->Outliner)
6979   Объявляет — TSharedPtr<IGroupableExtension> Groupable = Item->FindAncestorOfType<IGroupableExtension>(true);
6980   Если (Groupable)
6982     Вызывает NodesToAdd.Add(IOutlinerExtension::GetPathName(Item))
6986 Если (NodesToAdd.Num() == 0)
6988   Завершает вызов без значения
6991 Объявляет — TArray<FName> ExistingGroupNames;
6992 Перебор — for (const UMovieSceneNodeGroup* NodeGroup : MovieScene->GetNodeGroups())
6994   Вызывает ExistingGroupNames.Add(NodeGroup->GetName())
6997 Объявляет — const FScopedTransaction Transaction(LOCTEXT("CreateNewGroupTransaction", "Create New Group"));
6999 Объявляет — UMovieSceneNodeGroup* NewNodeGroup = NewObject<UMovieSceneNodeGroup>(&MovieScene->GetNodeGroups(), NAME_None, RF_Transactional);
7000 Вызывает NewNodeGroup->SetName(FSequencerUtilities::GetUniqueName(FName("Group"), ExistingGroupNames))
7002 Перебор — for (const FString& NodeToAdd : NodesToAdd)
7004   Вызывает NewNodeGroup->AddNode(NodeToAdd)
7007 Вызывает MovieScene->GetNodeGroups().AddNodeGroup(NewNodeGroup)
7009 Вызывает SequencerWidget->OpenNodeGroupsManager()
7010 Вызывает SequencerWidget->GetNodeGroupsManager()->RequestRenameNodeGroup(NewNodeGroup)
```

<a id="sym-1091709"></a>

## FSequencer::AddSelectedNodesToExistingNodeGroup

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 7013 · function

```
void FSequencer::AddSelectedNodesToExistingNodeGroup(UMovieSceneNodeGroup * NodeGroup)
```

AST · строки 7013–7016

```
7015 Вызывает AddNodesToExistingNodeGroup(ViewModel->GetSelection()->Outliner.GetSelected().Array(), NodeGroup)
```

<a id="sym-1091710"></a>

## FSequencer::AddNodesToExistingNodeGroup

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 7018 · function

```
void FSequencer::AddNodesToExistingNodeGroup(TArrayView<const UE::Sequencer::TWeakViewModelPtr<UE::Sequencer::IOutlinerExtension>> InItems,UMovieSceneNodeGroup * InNodeGroup)
```

AST · строки 7018–7066

```
7020 Объявляет — using namespace UE::Sequencer;
7022 Объявляет — UMovieScene* MovieScene = GetFocusedMovieSceneSequence()->GetMovieScene();
7024 Если (MovieScene->IsReadOnly())
7026   Завершает вызов без значения
7029 Если (!MovieScene->GetNodeGroups().Contains(InNodeGroup))
7031   Завершает вызов без значения
7034 Объявляет — TSet<FString> NodesToAdd;
7035 Перебор — for (const TWeakViewModelPtr<IOutlinerExtension>& WeakItem : InItems)
7037   Объявляет — FViewModelPtr Item = WeakItem.Pin();
7038   Объявляет — TSharedPtr<IGroupableExtension> Groupable = Item ? Item->FindAncestorOfType<IGroupableExtension>(true) : nullptr;
7040   Если (Groupable)
7042     Вызывает NodesToAdd.Add(IOutlinerExtension::GetPathName(Item))
7046 Если (NodesToAdd.Num() == 0)
7048   Завершает вызов без значения
7051 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddNodesToGroupTransaction", "Add Nodes to Group"));
7053 Перебор — for (const FString& NodeToAdd : NodesToAdd)
7055   Если (!InNodeGroup->ContainsNode(NodeToAdd))
7057     Вызывает InNodeGroup->AddNode(NodeToAdd)
7061 Объявляет — TSharedPtr<SSequencerGroupManager> NodeGroupManager = SequencerWidget->GetNodeGroupsManager();
7062 Если (NodeGroupManager)
7064   Вызывает NodeGroupManager->RefreshNodeGroups()
```

<a id="sym-1091711"></a>

## FSequencer::ClearFilters

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 7068 · function

```
void FSequencer::ClearFilters()
```

AST · строки 7068–7085

```
7070 Вызывает GetFilterBar()->SetTextFilterString(FString())
7071 Вызывает GetFilterBar()->EnableFilters(false)
7072 Вызывает GetSequencerSettings()->SetShowSelectedNodesOnly(false)
7074 Объявляет — UMovieSceneSequence* FocusedMovieSequence = GetFocusedMovieSceneSequence();
7075 Объявляет — UMovieScene* FocusedMovieScene = FocusedMovieSequence ? FocusedMovieSequence->GetMovieScene() : nullptr;
7076 Если (FocusedMovieScene)
7078   Перебор — for (UMovieSceneNodeGroup* NodeGroup : FocusedMovieScene->GetNodeGroups())
7080     Вызывает NodeGroup->SetEnableFilter(false)
7084 Вызывает NodeTree->RequestFilterUpdate()
```

<a id="sym-1091712"></a>

## FSequencer::SynchronizeExternalSelectionWithSequencerSelection

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 7087 · function

```
void FSequencer::SynchronizeExternalSelectionWithSequencerSelection()
```

AST · строки 7087–7277

```
7089 Объявляет — using namespace UE::Sequencer;
7091 Если (!ViewModel)
7093   Завершает вызов без значения
7096 Если ( bUpdatingSequencerSelection || !IsLevelEditorSequencer() )
7098   Завершает вызов без значения
7101 Объявляет — TGuardValue<bool> Guard(bUpdatingExternalSelection, true);
7103 Объявляет — TSet<AActor*> SelectedSequencerActors;
7104 Объявляет — TSet<UActorComponent*> SelectedSequencerComponents;
7106 Объявляет — const FName ControlRigEditModeModeName("EditMode.ControlRig");
7107 Объявляет — const bool bHACK_ControlRigEditMode = GLevelEditorModeTools().GetActiveMode(ControlRigEditModeModeName) != nullptr;
7109 Перебор — for (TWeakViewModelPtr<IOutlinerExtension> WeakOutlinerItem : ViewModel->GetSelection()->Outliner.GetSelected())
7111   Объявляет — FViewModelPtr OutlinerItem = WeakOutlinerItem.Pin();
7112   Если (!OutlinerItem)
7114     Переходит к следующей итерации — continue;
7119   Объявляет — TViewModelPtr<IObjectBindingExtension> ObjectBinding = bHACK_ControlRigEditMode ? CastViewModel<IObjectBindingExtension>(OutlinerItem) : OutlinerItem->FindAncestorOfType<IObjectBindingExtension>(true);
7124   Если (ObjectBinding)
7126     Перебор — for (auto RuntimeObject : FindBoundObjects(ObjectBinding->GetObjectGuid(), ActiveTemplateIDs.Top()) )
7128       Объявляет — AActor* Actor = Cast<AActor>(RuntimeObject.Get());
7129       Если ( Actor != nullptr )
7131         Объявляет — ULevel* ActorLevel = Actor->GetLevel();
7132         Если (ActorLevel != nullptr && !FLevelUtils::IsLevelLocked(ActorLevel))
7134           Вызывает SelectedSequencerActors.Add(Actor)
7138       Объявляет — UActorComponent* ActorComponent = Cast<UActorComponent>(RuntimeObject.Get());
7139       Если ( ActorComponent != nullptr )
7141         Объявляет — AActor* ComponentOwner = ActorComponent->GetOwner();
7142         Объявляет — ULevel* ComponentLevel = ComponentOwner ? ComponentOwner->GetLevel() : nullptr;
7143         Если (ComponentLevel != nullptr && !FLevelUtils::IsLevelLocked(ComponentLevel))
7145           Вызывает SelectedSequencerComponents.Add(ActorComponent)
7146           Вызывает SelectedSequencerActors.Add(ComponentOwner)
7153 Объявляет — const bool bNotifySelectionChanged = false;
7154 Объявляет — const bool bDeselectBSP = true;
7155 Объявляет — const bool bWarnAboutTooManyActors = false;
7156 Объявляет — const bool bSelectEvenIfHidden = true;
7158 Если (SelectedSequencerComponents.Num() + SelectedSequencerActors.Num() == 0)
7160   Если (GEditor->GetSelectedActorCount())
7162     Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("Sequencer", "UpdatingActorComponentSelectionNone", "Select None"), !GIsTransacting);
7163     Вызывает GEditor->SelectNone( bNotifySelectionChanged, bDeselectBSP, bWarnAboutTooManyActors )
7164     Вызывает GEditor->NoteSelectionChange()
7166   Завершает вызов без значения
7170 Объявляет — bool bIsSelectionChanged = false;
7173 Перебор — for (AActor* SelectedSequencerActor : SelectedSequencerActors)
7175   Если (!GEditor->GetSelectedActors()->IsSelected(SelectedSequencerActor))
7177     Записывает в bIsSelectionChanged значение true
7178     Выходит из ближайшего цикла или switch — break;
7183 Если (!bIsSelectionChanged)
7185   Цикл — for (FSelectionIterator It(GEditor->GetSelectedActorIterator()); It; ++It)
7187     Если (AActor* CurrentlySelectedActor = Cast<AActor>(*It))
7189       Если (!SelectedSequencerActors.Contains(CurrentlySelectedActor))
7191         Записывает в bIsSelectionChanged значение true
7192         Выходит из ближайшего цикла или switch — break;
7199 Если (!bIsSelectionChanged)
7201   Перебор — for (UActorComponent* SelectedSequencerComponent : SelectedSequencerComponents)
7203     Если (!GEditor->GetSelectedComponents()->IsSelected(SelectedSequencerComponent))
7205       Записывает в bIsSelectionChanged значение true
7206       Выходит из ближайшего цикла или switch — break;
7212 Если (!bIsSelectionChanged)
7214   Цикл — for (FSelectionIterator It(GEditor->GetSelectedComponentIterator()); It; ++It)
7216     Если (UActorComponent* CurrentlySelectedComponent = Cast<UActorComponent>(*It))
7218       Если (!SelectedSequencerComponents.Contains(CurrentlySelectedComponent))
7220         Записывает в bIsSelectionChanged значение true
7221         Выходит из ближайшего цикла или switch — break;
7227 Если (!bIsSelectionChanged)
7229   Завершает вызов без значения
7232 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("Sequencer", "UpdatingActorComponentSelection", "Select Actors/Components"), !GIsTransacting);
7235 Вызывает GEditor->GetSelectedActors()->Modify()
7236 Вызывает GEditor->GetSelectedActors()->BeginBatchSelectOperation()
7238 Вызывает GEditor->SelectNone( bNotifySelectionChanged, bDeselectBSP, bWarnAboutTooManyActors )
7240 Перебор — for (AActor* SelectedSequencerActor : SelectedSequencerActors)
7242   Вызывает GEditor->SelectActor(SelectedSequencerActor, true, bNotifySelectionChanged, bSelectEvenIfHidden)
7245 Вызывает GEditor->GetSelectedActors()->EndBatchSelectOperation()
7247 Вызывает GEditor->NoteSelectionChange()
7251 Если (UTypedElementSelectionSet* TypedElements = GEditor->GetSelectedActors()->GetElementSelectionSet())
7253   Вызывает TypedElements->NotifyPendingChanges()
7256 Если (SelectedSequencerComponents.Num())
7258   Вызывает GEditor->GetSelectedComponents()->Modify()
7259   Вызывает GEditor->GetSelectedComponents()->BeginBatchSelectOperation()
7261   Перебор — for (UActorComponent* SelectedSequencerComponent : SelectedSequencerComponents)
7263     Вызывает GEditor->SelectComponent(SelectedSequencerComponent, true, bNotifySelectionChanged, bSelectEvenIfHidden)
7266   Вызывает GEditor->GetSelectedComponents()->EndBatchSelectOperation()
7268   Вызывает GEditor->NoteSelectionChange()
7272   Если (UTypedElementSelectionSet* TypedElements = GEditor->GetSelectedComponents()->GetElementSelectionSet())
7274     Вызывает TypedElements->NotifyPendingChanges()
```

<a id="sym-1091713"></a>

## FSequencer::SynchronizeSequencerSelectionWithExternalSelection

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 7280 · function

```
void FSequencer::SynchronizeSequencerSelectionWithExternalSelection()
```

AST · строки 7280–7398

```
7282 Объявляет — using namespace UE::Sequencer;
7284 Если ( bUpdatingExternalSelection )
7286   Завершает вызов без значения
7289 Объявляет — UMovieSceneSequence* Sequence = GetFocusedMovieSceneSequence();
7290 Если ( !IsLevelEditorSequencer() )
7293   Вызывает NodeTree->RequestFilterUpdate()
7294   Завершает вызов без значения
7297 Объявляет — const UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
7298 Если (!MovieScene)
7300   Завершает вызов без значения
7303 Объявляет — TGuardValue<bool> Guard(bUpdatingSequencerSelection, true);
7308 Объявляет — bool bAllAlreadySelected = true;
7310 Объявляет — USelection* ActorSelection = GEditor->GetSelectedActors();
7313 Объявляет — TSharedPtr<FSequencerSelection> Selection = ViewModel->GetSelection();
7315 Объявляет — FObjectBindingModelStorageExtension* ObjectModelStorage = ViewModel->GetRootModel()->CastDynamic<FObjectBindingModelStorageExtension>();
7316 Вызывает check(ObjectModelStorage)
7318 Объявляет — TSet<TSharedPtr<FObjectBindingModel>> NodesToSelect;
7319 Перебор — for (const FMovieSceneBinding& Binding : MovieScene->GetBindings())
7321   Объявляет — TSharedPtr<FObjectBindingModel> ObjectModel = ObjectModelStorage->FindModelForObjectBinding(Binding.GetObjectGuid());
7322   Если (!ObjectModel)
7324     Переходит к следующей итерации — continue;
7327   Перебор — for ( TWeakObjectPtr<> WeakObject : FindBoundObjects(Binding.GetObjectGuid(), ActiveTemplateIDs.Top()) )
7329     Объявляет — UObject* RuntimeObject = WeakObject.Get();
7330     Если (RuntimeObject == nullptr)
7332       Переходит к следующей итерации — continue;
7335     Объявляет — AActor* Actor = Cast<AActor>(RuntimeObject);
7336     Объявляет — const bool bActorSelected = Actor ? ActorSelection->IsSelected(Actor) : false;
7338     Объявляет — UActorComponent* ActorComponent = Cast<UActorComponent>(RuntimeObject);
7339     Объявляет — const bool bComponentSelected = ActorComponent ? GEditor->GetSelectedComponents()->IsSelected(ActorComponent) : false;
7341     Если (bActorSelected || bComponentSelected)
7343       Вызывает NodesToSelect.Add( ObjectModel )
7345       Если (bAllAlreadySelected && !Selection->Outliner.IsSelected(ObjectModel))
7347         Объявляет — bool bAnyChildrenSelected = false;
7348         Перебор — for (TViewModelPtr<IOutlinerExtension> Child : ObjectModel->GetDescendantsOfType<IOutlinerExtension>())
7350           Если (Selection->Outliner.IsSelected(Child) || Selection->NodeHasSelectedKeysOrSections(Child))
7352             Записывает в bAnyChildrenSelected значение true
7353             Выходит из ближайшего цикла или switch — break;
7357         Если (!bAnyChildrenSelected)
7359           Записывает в bAllAlreadySelected значение false
7363     Иначе
7363       Если (Selection->Outliner.IsSelected(ObjectModel))
7365         Записывает в bAllAlreadySelected значение false
7371 Если (!bAllAlreadySelected || (!GIsTransacting && (NodesToSelect.Num() == 0 && Selection->Outliner.Num())))
7373   Объявляет — FSelectionEventSuppressor EventSuppressor = Selection->SuppressEvents();
7375   Вызывает Selection->Outliner.Empty()
7376   Перебор — for (TSharedPtr<FObjectBindingModel> NodeToSelect : NodesToSelect)
7378     Вызывает Selection->Outliner.Select(NodeToSelect)
7381   Объявляет — TSharedPtr<SOutlinerView> TreeView = SequencerWidget->GetTreeView();
7382   Объявляет — bool bScrolledIntoView = false;
7383   Перебор — for (TViewModelPtr<IOutlinerExtension> Node : Selection->Outliner)
7385     Перебор — for (TViewModelPtr<IOutlinerExtension> Parent : Node.AsModel()->GetAncestorsOfType<IOutlinerExtension>())
7387       Вызывает TreeView->SetItemExpansion(Parent, true)
7388       Записывает в Parent значение Parent.AsModel()->FindAncestorOfType<IOutlinerExtension>()
7391     Если (!bScrolledIntoView)
7393       Записывает в bScrolledIntoView значение true
7394       Вызывает TreeView->RequestScrollIntoView(Node)
```

<a id="sym-1091714"></a>

## FSequencer::SelectNodesByPath

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 7400 · function

```
void FSequencer::SelectNodesByPath(const TSet<FString> & NodePaths)
```

AST · строки 7400–7459

```
7402 Объявляет — using namespace UE::Sequencer;
7404 Если (bUpdatingExternalSelection)
7406   Завершает вызов без значения
7409 Объявляет — UMovieSceneSequence* Sequence = GetFocusedMovieSceneSequence();
7410 Если (!Sequence->GetMovieScene())
7412   Завершает вызов без значения
7418 Объявляет — bool bAllAlreadySelected = true;
7419 Объявляет — const FOutlinerSelection& CurrentSelection = ViewModel->GetSelection()->Outliner;
7421 Объявляет — TSet<TViewModelPtr<IOutlinerExtension>> NodesToSelect;
7422 Перебор — for (TViewModelPtr<IOutlinerExtension> DisplayNode : ViewModel->GetRootModel()->GetDescendantsOfType<IOutlinerExtension>())
7424   Если (NodePaths.Contains(IOutlinerExtension::GetPathName(DisplayNode)))
7426     Вызывает NodesToSelect.Add(DisplayNode)
7427     Если (bAllAlreadySelected && !CurrentSelection.IsSelected(DisplayNode))
7429       Записывает в bAllAlreadySelected значение false
7434 Если (!bAllAlreadySelected || (NodesToSelect.Num() != CurrentSelection.Num()))
7436   Объявляет — TSharedPtr<FSequencerSelection> Selection = ViewModel->GetSelection();
7438   Объявляет — FSelectionEventSuppressor EventSuppressor = Selection->SuppressEvents();
7440   Вызывает Selection->Outliner.Empty()
7441   Перебор — for (TViewModelPtr<IOutlinerExtension> NodeToSelect : NodesToSelect)
7443     Вызывает Selection->Outliner.Select( NodeToSelect )
7446   Объявляет — TSharedPtr<SOutlinerView> TreeView = SequencerWidget->GetTreeView();
7447   Если (const TWeakViewModelPtr<IOutlinerExtension>* Node = Selection->Outliner.GetSelected().FindArbitraryElement())
7449     Перебор — for (TViewModelPtr<IOutlinerExtension> Parent : Node->Pin().AsModel()->GetAncestorsOfType<IOutlinerExtension>())
7451       Вызывает TreeView->SetItemExpansion(Parent, true)
7452       Вызывает TreeView->SetItemExpansion(Parent, true)
7453       Записывает в Parent значение Parent.AsModel()->FindAncestorOfType<IOutlinerExtension>()
7456     Вызывает TreeView->RequestScrollIntoView(*Node)
```

<a id="sym-1091715"></a>

## FSequencer::IsBindingVisible

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 7461 · function

```
bool FSequencer::IsBindingVisible(const FMovieSceneBinding & InBinding)
```

AST · строки 7461–7469

```
7463 Если (Settings->GetShowSelectedNodesOnly() && OnGetIsBindingVisible().IsBound())
7465   Возвращает OnGetIsBindingVisible().Execute(InBinding)
7468 Возвращает true
```

<a id="sym-1091716"></a>

## FSequencer::IsTrackVisible

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 7471 · function

```
bool FSequencer::IsTrackVisible(const UMovieSceneTrack * InTrack)
```

AST · строки 7471–7479

```
7473 Если (Settings->GetShowSelectedNodesOnly() && OnGetIsTrackVisible().IsBound())
7475   Возвращает OnGetIsTrackVisible().Execute(InTrack)
7478 Возвращает true
```

<a id="sym-1091717"></a>

## FSequencer::OnSelectedNodesOnlyChanged

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 7481 · function

```
void FSequencer::OnSelectedNodesOnlyChanged()
```

AST · строки 7481–7486

```
7483 Вызывает RefreshTree()
7485 Вызывает SynchronizeSequencerSelectionWithExternalSelection()
```

<a id="sym-1091718"></a>

## FSequencer::OnTimeDisplayFormatChanged

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 7488 · function

```
void FSequencer::OnTimeDisplayFormatChanged()
```

AST · строки 7488–7499

```
7490 Объявляет — using namespace UE::Sequencer;
7492 Перебор — for (TSharedRef<FSequencerNumericTypeInterface> Interface : GetNumericTypeInterfaces())
7494   Если (Interface->Interface->GetOnSettingChanged() != nullptr)
7496     Вызывает Interface->Interface->GetOnSettingChanged()->Broadcast()
```

<a id="sym-1091719"></a>

## FSequencer::ZoomToFit

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 7501 · function

```
void FSequencer::ZoomToFit()
```

AST · строки 7501–7575

```
7503 Объявляет — using namespace UE::Sequencer;
7505 Объявляет — FFrameRate TickResolution = GetFocusedTickResolution();
7507 Объявляет — TRange<FFrameNumber> BoundsHull = TRange<FFrameNumber>::All();
7509 Объявляет — TSharedPtr<FSequencerSelection> Selection = ViewModel->GetSelection();
7511 Перебор — for (FKeyHandle Key : Selection->KeySelection)
7513   Объявляет — TSharedPtr<FChannelModel> Channel = Selection->KeySelection.GetModelForKey(Key);
7514   Если (Channel)
7516     Объявляет — FFrameNumber KeyTime = Channel->GetKeyArea()->GetKeyTime(Key);
7517     Если (!BoundsHull.HasLowerBound() || BoundsHull.GetLowerBoundValue() > KeyTime)
7519       Вызывает BoundsHull.SetLowerBound(TRange<FFrameNumber>::BoundsType::Inclusive(KeyTime))
7521     Если (!BoundsHull.HasUpperBound() || BoundsHull.GetUpperBoundValue() < KeyTime)
7523       Вызывает BoundsHull.SetUpperBound(TRange<FFrameNumber>::BoundsType::Inclusive(KeyTime))
7528 Перебор — for (TWeakObjectPtr<UMovieSceneSection> SelectedSection : Selection->GetSelectedSections())
7530   Если (SelectedSection->GetRange().HasUpperBound() && SelectedSection->GetRange().HasLowerBound())
7532     Если (BoundsHull == TRange<FFrameNumber>::All())
7534       Записывает в BoundsHull значение SelectedSection->GetRange()
7536     Иначе
7538       Записывает в BoundsHull значение TRange<FFrameNumber>::Hull(SelectedSection->GetRange(), BoundsHull)
7543 Если (BoundsHull.IsEmpty() || BoundsHull == TRange<FFrameNumber>::All())
7545   Записывает в BoundsHull значение GetTimeBounds()
7548 Если (!BoundsHull.IsEmpty() && !BoundsHull.IsDegenerate())
7550   Объявляет — const double Tolerance = KINDA_SMALL_NUMBER;
7553   Если (!ViewRangeBeforeZoom.IsEmpty() && FMath::IsNearlyEqual(BoundsHull.GetLowerBoundValue() / TickResolution, GetViewRange().GetLowerBoundValue(), Tolerance) && FMath::IsNearlyEqual(BoundsHull.GetUpperBoundValue() / TickResolution, GetViewRange().GetUpperBoundValue(), Tolerance))
7557     Вызывает SetViewRange(ViewRangeBeforeZoom, EViewRangeInterpolation::Animated)
7559   Иначе
7561     Записывает в ViewRangeBeforeZoom значение GetViewRange()
7563     Объявляет — TRange<double> BoundsHullSeconds = BoundsHull / TickResolution;
7564     Объявляет — const double OutputViewSize = BoundsHullSeconds.Size<double>();
7565     Объявляет — const double OutputChange = OutputViewSize * 0.1f;
7567     Если (OutputChange > 0)
7569       Записывает в BoundsHullSeconds значение UE::MovieScene::ExpandRange(BoundsHullSeconds, OutputChange)
7571       Вызывает SetViewRange(BoundsHullSeconds, EViewRangeInterpolation::Animated)
```

<a id="sym-1091720"></a>

## FSequencer::ZoomToFitSelectionRange

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 7577 · function

```
void FSequencer::ZoomToFitSelectionRange()
```

AST · строки 7577–7622

```
7579 Объявляет — FFrameRate TickResolution = GetFocusedTickResolution();
7582 Объявляет — TRange<FFrameNumber> BoundsHull = TRange<FFrameNumber>::Empty();
7583 Если (const UMovieSceneSequence* FocusedSequence = GetFocusedMovieSceneSequence())
7585   Если (const UMovieScene* MovieScene = FocusedSequence->GetMovieScene())
7587     Записывает в BoundsHull значение MovieScene->GetSelectionRange()
7590 Если (BoundsHull.IsEmpty())
7592   Записывает в BoundsHull значение GetTimeBounds()
7595 Если (!BoundsHull.IsEmpty() && !BoundsHull.IsDegenerate())
7597   Объявляет — const double Tolerance = KINDA_SMALL_NUMBER;
7599   Если (!ViewRangeBeforeZoom.IsEmpty() && FMath::IsNearlyEqual(BoundsHull.GetLowerBoundValue() / TickResolution, GetViewRange().GetLowerBoundValue(), Tolerance) && FMath::IsNearlyEqual(BoundsHull.GetUpperBoundValue() / TickResolution, GetViewRange().GetUpperBoundValue(), Tolerance))
7605     Вызывает SetViewRange(ViewRangeBeforeZoom, EViewRangeInterpolation::Animated)
7607   Иначе
7609     Записывает в ViewRangeBeforeZoom значение GetViewRange()
7611     Объявляет — TRange<double> BoundsHullSeconds = BoundsHull / TickResolution;
7612     Объявляет — const double OutputViewSize = BoundsHullSeconds.Size<double>();
7613     Объявляет — const double OutputChange = OutputViewSize * 0.1f;
7615     Если (OutputChange > 0)
7617       Записывает в BoundsHullSeconds значение UE::MovieScene::ExpandRange(BoundsHullSeconds, OutputChange)
7618       Вызывает SetViewRange(BoundsHullSeconds, EViewRangeInterpolation::Animated)
```

<a id="sym-1091721"></a>

## FSequencer::CanKeyProperty

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 7624 · function

```
bool FSequencer::CanKeyProperty(FCanKeyPropertyParams CanKeyPropertyParams) const
```

AST · строки 7624–7628

```
7626 Объявляет — FPropertyPath PropertyPath;
7627 Возвращает ObjectChangeListener->CanKeyProperty(CanKeyPropertyParams, PropertyPath)
```

<a id="sym-1091722"></a>

## FSequencer::KeyProperty

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 7631 · function

```
void FSequencer::KeyProperty(FKeyPropertyParams KeyPropertyParams)
```

Передаёт управление ObjectChangeListener->KeyProperty с аргументами KeyPropertyParams. Сам вызов записан как отдельная инструкция.

AST · строки 7631–7634

```
7633 Вызывает ObjectChangeListener->KeyProperty(KeyPropertyParams)
```

<a id="sym-1091723"></a>

## FSequencer::GetPropertyKeyedStatus

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 7636 · function

```
EPropertyKeyedStatus FSequencer::GetPropertyKeyedStatus(const IPropertyHandle & PropertyHandle) const
```

Возвращает результат PropertyKeyedStatusHandler->GetPropertyKeyedStatus с аргументами PropertyHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7636–7639

```
7638 Возвращает PropertyKeyedStatusHandler->GetPropertyKeyedStatus(PropertyHandle)
```

<a id="sym-1091724"></a>

## FSequencer::GetSelectionPreview

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 7641 · function

```
FSequencerSelectionPreview & FSequencer::GetSelectionPreview()
```

Границы Ctags · строки 7641–7644

```
7643 Возвращает SelectionPreview
```

<a id="sym-1091725"></a>

## FSequencer::GetSelectedTracks

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 7646 · function

```
void FSequencer::GetSelectedTracks(TArray<UMovieSceneTrack * > & OutSelectedTracks)
```

AST · строки 7646–7649

```
7648 Вызывает OutSelectedTracks.Append(ViewModel->GetSelection()->GetSelectedTracks().Array())
```

<a id="sym-1091726"></a>

## FSequencer::GetSelectedTrackRows

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 7651 · function

```
void FSequencer::GetSelectedTrackRows(TArray<TPair<UMovieSceneTrack *,int32>> & OutSelectedTrackRows)
```

AST · строки 7651–7654

```
7653 Вызывает OutSelectedTrackRows.Append(ViewModel->GetSelection()->GetSelectedTrackRows().Array())
```

<a id="sym-1091727"></a>

## FSequencer::GetSelectedSections

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 7656 · function

```
void FSequencer::GetSelectedSections(TArray<UMovieSceneSection * > & OutSelectedSections)
```

AST · строки 7656–7665

```
7658 Перебор — for (TWeakObjectPtr<UMovieSceneSection> WeakSection : ViewModel->GetSelection()->GetSelectedSections())
7660   Если (UMovieSceneSection* Section = WeakSection.Get())
7662     Вызывает OutSelectedSections.Add(Section)
```

<a id="sym-1091728"></a>

## FSequencer::GetSelectedFolders

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 7667 · function

```
void FSequencer::GetSelectedFolders(TArray<UMovieSceneFolder * > & OutSelectedFolders)
```

AST · строки 7667–7671

```
7669 Объявляет — FString OutNewNodePath;
7670 Вызывает CalculateSelectedFolderAndPath(OutSelectedFolders, OutNewNodePath)
```

<a id="sym-1091729"></a>

## FSequencer::GetSelectedObjects

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 7673 · function

```
void FSequencer::GetSelectedObjects(TArray<FGuid> & Objects)
```

AST · строки 7673–7676

```
7675 Записывает в Objects значение GetSelection().GetBoundObjectsGuids().Array()
```

<a id="sym-1091730"></a>

## FSequencer::GetSelectedKeyAreas

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 7678 · function

```
void FSequencer::GetSelectedKeyAreas(TArray<const IKeyArea * > & OutSelectedKeyAreas,bool bIncludeSelectedKeys)
```

AST · строки 7678–7733

```
7680 Объявляет — using namespace UE::Sequencer;
7682 Объявляет — TArray<TSharedRef<FViewModel>> NodesToKey;
7684 Объявляет — TSet<TSharedRef<FViewModel>> ChildNodes;
7685 Перебор — for (FViewModelPtr Node : ViewModel->GetSelection()->Outliner)
7687   Вызывает NodesToKey.Add(Node.AsModel().ToSharedRef())
7690   Если (Node->IsA<IObjectBindingExtension>() || Node->IsA<ITrackExtension>() || Node->IsA<ITrackRowExtension>() || Node->IsA<FFolderModel>())
7692     Переходит к следующей итерации — continue;
7695   Вызывает ChildNodes.Reset()
7696   Вызывает SequencerHelpers::GetDescendantNodes(Node.AsModel().ToSharedRef(), ChildNodes)
7698   Перебор — for (TSharedRef<FViewModel> ChildNode : ChildNodes)
7700     Вызывает NodesToKey.Remove(ChildNode)
7705 Объявляет — TSet<TSharedPtr<IKeyArea>> KeyAreas;
7706 Объявляет — TSet<UMovieSceneSection*> ModifiedSections;
7708 Перебор — for (TSharedRef<FViewModel> Node : NodesToKey)
7711   Если (!Node->IsA<ITrackExtension>() && !Node->IsA<ITrackRowExtension>() && !Node->IsA<IObjectBindingExtension>() && !Node->IsA<FFolderModel>())
7713     Вызывает SequencerHelpers::GetAllKeyAreas(Node, KeyAreas)
7717 Если (bIncludeSelectedKeys)
7719   Перебор — for (FKeyHandle Key : ViewModel->GetSelection()->KeySelection)
7721     Объявляет — TSharedPtr<FChannelModel> Channel = ViewModel->GetSelection()->KeySelection.GetModelForKey(Key);
7722     Если (Channel)
7724       Вызывает KeyAreas.Add(Channel->GetKeyArea())
7728 Перебор — for (TSharedPtr<IKeyArea> KeyArea : KeyAreas)
7730   Объявляет — const IKeyArea* KeyAreaPtr = KeyArea.Get();
7731   Вызывает OutSelectedKeyAreas.Add(KeyAreaPtr)
```

<a id="sym-1091731"></a>

## FSequencer::SelectByNthCategoryNode

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 7735 · function

```
void FSequencer::SelectByNthCategoryNode(UMovieSceneSection * Section,int Index,bool bSelect)
```

AST · строки 7735–7810

```
7737 Объявляет — using namespace UE::Sequencer;
7739 Объявляет — TSet<TSharedRef<FViewModel>> Nodes;
7740 Объявляет — TArray<TViewModelPtr<IOutlinerExtension>> NodesToSelect;
7742 Объявляет — TSharedPtr<FSequencerSelection> Selection = ViewModel->GetSelection();
7743 Объявляет — FSelectionEventSuppressor EventSuppressor = Selection->SuppressEvents();
7745 Объявляет — TSharedPtr<FSectionModel> SectionHandle = NodeTree->GetSectionModel(Section);
7746 Объявляет — int32 Count = 0;
7747 Если (SectionHandle)
7749   Объявляет — TSharedPtr<FViewModel> TrackNode = SectionHandle->GetParentSectionOwnerModel();
7750   Перебор — for (TViewModelPtr<FCategoryGroupModel> Node : TrackNode->GetChildrenOfType<FCategoryGroupModel>())
7752     Если (Count++ == Index)
7754       Объявляет — bool bAlreadySelected = false;
7755       Если (bSelect == true)
7757         Записывает в bAlreadySelected значение Selection->Outliner.IsSelected(Node)
7759       Если (bAlreadySelected == false)
7761         Вызывает NodesToSelect.Add(Node)
7762         Если (bSelect == false)
7764           Перебор — for (TViewModelPtr<IOutlinerExtension> ChildNode : Node->GetChildrenOfType<IOutlinerExtension>())
7766             Вызывает NodesToSelect.Add(ChildNode)
7773 Если (bSelect)
7775   Если (Settings->GetAutoExpandNodesOnSelection())
7777     Перебор — for (FViewModelPtr DisplayNode : NodesToSelect)
7779       Объявляет — FViewModelPtr Parent = DisplayNode->GetParent();
7780       Объявляет — TViewModelPtr<ITrackExtension> ParentTrack = Parent.ImplicitCast();
7781       Объявляет — TViewModelPtr<ITrackRowExtension> ParentTrackRow = Parent.ImplicitCast();
7782       Если (ParentTrack || ParentTrackRow)
7784         Если (TViewModelPtr<IOutlinerExtension> ParentOutliner = Parent.ImplicitCast())
7786           Если (!ParentOutliner->IsExpanded())
7788             Вызывает ParentOutliner->SetExpansion(true)
7791         Выходит из ближайшего цикла или switch — break;
7796   Если (NodesToSelect.Num() > 0)
7798     Вызывает SequencerWidget->GetTreeView()->RequestScrollIntoView(CastViewModel<IOutlinerExtension>(NodesToSelect[0]))
7800     Вызывает Selection->Outliner.SelectRange(NodesToSelect)
7803 Иначе
7803   Если (NodesToSelect.Num() > 0)
7805     Перебор — for (const TViewModelPtr<IOutlinerExtension>& DisplayNode : NodesToSelect)
7807       Вызывает Selection->Outliner.Deselect(DisplayNode)
```

<a id="sym-1091732"></a>

## FSequencer::SelectByChannels

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 7812 · function

```
void FSequencer::SelectByChannels(UMovieSceneSection * Section,TArrayView<const FMovieSceneChannelHandle> InChannels,bool bSelectParentInstead,bool bSelect)
```

AST · строки 7812–7919

```
7814 Объявляет — using namespace UE::Sequencer;
7816 Объявляет — TSharedPtr<FSectionModel> SectionHandle = NodeTree->GetSectionModel(Section);
7817 Если (!SectionHandle)
7819   Завершает вызов без значения
7822 Объявляет — const TSharedPtr<FViewModel>& TrackNode = SectionHandle->GetParentSectionOwnerModel();
7823 Объявляет — auto FindChannelGroupModel = [TrackNode](const FMovieSceneChannelHandle& Handle) -> TSharedPtr<FChannelGroupModel> { for (TSharedPtr<FChannelGroupModel> KeyAreaNode : TrackNode->GetDescendantsOfType<FChannelGroupModel>()) { const TArrayView<const TWeakViewModelPtr<FChannelModel>>& Channels = KeyAreaNode->GetChannels(); const bool bContainsHandle = Channels.ContainsByPredicate([&Handle](const TWeakViewModelPtr<FChannelModel>& WeakChannel) { if (const TSharedPtr<FChannelModel>& Channel = WeakChannel.Pin()) { const TSharedPtr<IKeyArea>& KeyArea = Channel->GetKeyArea(); return KeyArea && KeyArea->GetChannel() == Handle; } return false; }); if (bContainsHandle) { return KeyAreaNode; } } return nullptr; };
7846 Объявляет — TSet<TViewModelPtr<IOutlinerExtension>> NodesToUnselect, NodesToSelect;
7847 Объявляет — TViewModelPtr<IOutlinerExtension> FirstSelectedNode = nullptr;
7849 Перебор — for (const FMovieSceneChannelHandle& Channel: InChannels)
7851   Если (const TSharedPtr<FChannelGroupModel>& ChannelGroupModel = FindChannelGroupModel(Channel))
7853     Если (bSelectParentInstead || !bSelect)
7855       Если (TViewModelPtr<IOutlinerExtension> OutlinerNode = ChannelGroupModel->FindAncestorOfType<IOutlinerExtension>())
7857         Если (bSelect)
7859           Вызывает NodesToSelect.Add(OutlinerNode)
7860           Если (!FirstSelectedNode)
7862             Записывает в FirstSelectedNode значение OutlinerNode
7865         Иначе
7867           Вызывает NodesToUnselect.Add(OutlinerNode)
7872     Если (!bSelectParentInstead || !bSelect)
7875       Объявляет — TViewModelPtr<IOutlinerExtension> OutlinerNode = CastViewModel<IOutlinerExtension>(ChannelGroupModel);
7876       Если (!OutlinerNode)
7878         Записывает в OutlinerNode значение ChannelGroupModel->FindAncestorOfType<IOutlinerExtension>()
7881       Если (OutlinerNode)
7883         Если (bSelect)
7885           Вызывает NodesToSelect.Add(OutlinerNode)
7886           Если (!FirstSelectedNode)
7888             Записывает в FirstSelectedNode значение OutlinerNode
7891         Иначе
7893           Вызывает NodesToUnselect.Add(OutlinerNode)
7900 Объявляет — TSharedPtr<FSequencerSelection> Selection = ViewModel->GetSelection();
7901 Объявляет — FSelectionEventSuppressor EventSuppressor = Selection->SuppressEvents();
7903 Если (bSelect)
7905   Если (NodesToSelect.Num() > 0)
7908     Вызывает SequencerWidget->GetTreeView()->RequestScrollIntoView(CastViewModel<IOutlinerExtension>(FirstSelectedNode))
7909     Вызывает Selection->Outliner.SelectRange(NodesToSelect)
7912 Иначе
7912   Если (NodesToUnselect.Num() > 0)
7914     Перебор — for (const TViewModelPtr<IOutlinerExtension>& DisplayNode : NodesToUnselect)
7916       Вызывает Selection->Outliner.Deselect(DisplayNode)
```

<a id="sym-1091733"></a>

## FSequencer::SelectByChannels::__anon4dfadc5b2202

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 7824 · function

```
TSharedPtr<FChannelGroupModel> FSequencer::SelectByChannels::__anon4dfadc5b2202(const FMovieSceneChannelHandle& Handle)
```

Лямбда AST · строки 7824–7844

```
7823 Захват лямбды — [TrackNode]
7825 Перебор — for (TSharedPtr<FChannelGroupModel> KeyAreaNode : TrackNode->GetDescendantsOfType<FChannelGroupModel>())
7827   Объявляет — const TArrayView<const TWeakViewModelPtr<FChannelModel>>& Channels = KeyAreaNode->GetChannels();
7828   Объявляет — const bool bContainsHandle = Channels.ContainsByPredicate([&Handle](const TWeakViewModelPtr<FChannelModel>& WeakChannel) { if (const TSharedPtr<FChannelModel>& Channel = WeakChannel.Pin()) { const TSharedPtr<IKeyArea>& KeyArea = Channel->GetKeyArea(); return KeyArea && KeyArea->GetChannel() == Handle; } return false; });
7838   Если (bContainsHandle)
7840     Возвращает KeyAreaNode
7843 Возвращает nullptr
```

<a id="sym-1091734"></a>

## FSequencer::SelectByChannels::__anon4dfadc5b2202::__anon4dfadc5b2302

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 7829 · function

```
FSequencer::SelectByChannels::__anon4dfadc5b2202::__anon4dfadc5b2302(const TWeakViewModelPtr<FChannelModel>& WeakChannel)
```

Лямбда AST · строки 7829–7836

```
7828 Захват лямбды — [&Handle]
7830 Если (const TSharedPtr<FChannelModel>& Channel = WeakChannel.Pin())
7832   Объявляет — const TSharedPtr<IKeyArea>& KeyArea = Channel->GetKeyArea();
7833   Возвращает KeyArea && KeyArea->GetChannel() == Handle
7835 Возвращает false
```

<a id="sym-1091735"></a>

## FSequencer::SelectByChannels

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 7921 · function

```
void FSequencer::SelectByChannels(UMovieSceneSection * Section,const TArray<FName> & InChannelNames,bool bSelectParentInstead,bool bSelect)
```

AST · строки 7921–7993

```
7923 Объявляет — using namespace UE::Sequencer;
7925 Объявляет — TSet<TViewModelPtr<IOutlinerExtension>> Nodes;
7926 Объявляет — TArray<TViewModelPtr<IOutlinerExtension>> NodesToSelect;
7928 Объявляет — TSharedPtr<FSectionModel> SectionHandle = NodeTree->GetSectionModel(Section);
7929 Если (SectionHandle)
7931   Объявляет — TSharedPtr<FViewModel> TrackNode = SectionHandle->GetParentSectionOwnerModel();
7932   Перебор — for (TSharedPtr<FChannelGroupOutlinerModel> KeyAreaNode : TrackNode->GetDescendantsOfType<FChannelGroupOutlinerModel>())
7934     Объявляет — TViewModelPtr<IOutlinerExtension> Parent = KeyAreaNode->FindAncestorOfType<IOutlinerExtension>();
7935     Если (Parent && InChannelNames.Contains(*Parent->GetLabel().ToString()))
7937       Вызывает Nodes.Add(Parent)
7940     Перебор — for (TSharedPtr<IKeyArea> KeyArea : KeyAreaNode->GetAllKeyAreas())
7942       Объявляет — FMovieSceneChannelHandle ThisChannel = KeyArea->GetChannel();
7944       Объявляет — const FMovieSceneChannelMetaData* MetaData = ThisChannel.GetMetaData();
7946       Если (MetaData && InChannelNames.Contains(MetaData->Name))
7948         Если (bSelectParentInstead || bSelect == false)
7950           Вызывает Nodes.Add(Parent)
7952         Если (!bSelectParentInstead || bSelect == false)
7954           Вызывает Nodes.Add(KeyAreaNode)
7961 Объявляет — TSharedPtr<FSequencerSelection> Selection = ViewModel->GetSelection();
7962 Объявляет — FSelectionEventSuppressor EventSuppressor = Selection->SuppressEvents();
7964 Если (bSelect)
7966   Перебор — for (const TViewModelPtr<IOutlinerExtension>& DisplayNode : Nodes)
7968     Если (Settings->GetAutoExpandNodesOnSelection())
7970       Объявляет — TViewModelPtr<IOutlinerExtension> Parent = DisplayNode.AsModel()->FindAncestorOfType<IOutlinerExtension>();
7971       Если (Parent && (Parent.AsModel()->IsA<ITrackExtension>() || Parent.AsModel()->IsA<ITrackRowExtension>()) && !Parent->IsExpanded())
7973         Вызывает Parent->SetExpansion(true)
7976     Вызывает NodesToSelect.Add(DisplayNode)
7979   Если (NodesToSelect.Num() > 0)
7981     Вызывает SequencerWidget->GetTreeView()->RequestScrollIntoView(CastViewModel<IOutlinerExtension>(NodesToSelect[0]))
7983     Вызывает Selection->Outliner.SelectRange(NodesToSelect)
7986 Иначе
7986   Если (Nodes.Num() > 0)
7988     Перебор — for (const TViewModelPtr<IOutlinerExtension>& DisplayNode : Nodes)
7990       Вызывает Selection->Outliner.Deselect(DisplayNode)
```

<a id="sym-1091736"></a>

## FSequencer::SelectObject

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 7995 · function

```
void FSequencer::SelectObject(FGuid ObjectBinding)
```

AST · строки 7995–8006

```
7997 Объявляет — using namespace UE::Sequencer;
7999 Объявляет — FObjectBindingModelStorageExtension* ObjectStorage = ViewModel->GetRootModel()->CastDynamic<FObjectBindingModelStorageExtension>();
8000 Вызывает check(ObjectStorage)
8002 Если (TSharedPtr<FObjectBindingModel> Model = ObjectStorage->FindModelForObjectBinding(ObjectBinding))
8004   Вызывает ViewModel->GetSelection()->Outliner.Select(Model)
```

<a id="sym-1091737"></a>

## FSequencer::DeselectObject

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 8008 · function

```
void FSequencer::DeselectObject(FGuid ObjectBinding)
```

AST · строки 8008–8019

```
8010 Объявляет — using namespace UE::Sequencer;
8012 Объявляет — FObjectBindingModelStorageExtension* ObjectStorage = ViewModel->GetRootModel()->CastDynamic<FObjectBindingModelStorageExtension>();
8013 Вызывает check(ObjectStorage)
8015 Если (TSharedPtr<FObjectBindingModel> Model = ObjectStorage->FindModelForObjectBinding(ObjectBinding))
8017   Вызывает ViewModel->GetSelection()->Outliner.Deselect(Model)
```

<a id="sym-1091738"></a>

## FSequencer::SelectTrack

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 8021 · function

```
void FSequencer::SelectTrack(UMovieSceneTrack * Track)
```

AST · строки 8021–8033

```
8023 Объявляет — using namespace UE::Sequencer;
8025 Объявляет — FTrackModelStorageExtension* TrackStorage = ViewModel->GetRootModel()->CastDynamic<FTrackModelStorageExtension>();
8026 Вызывает check(TrackStorage)
8028 Объявляет — TViewModelPtr<ITrackExtension> TrackExtension = TrackStorage->FindTrackExtensionForTrack(Track);
8029 Если (TrackExtension)
8031   Вызывает ViewModel->GetSelection()->Outliner.Select(TrackExtension.ImplicitCast())
```

<a id="sym-1091739"></a>

## FSequencer::SelectSection

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 8035 · function

```
void FSequencer::SelectSection(UMovieSceneSection * Section)
```

AST · строки 8035–8047

```
8037 Объявляет — using namespace UE::Sequencer;
8039 Объявляет — FSectionModelStorageExtension* SectionModelStorage = ViewModel->GetRootModel()->CastDynamic<FSectionModelStorageExtension>();
8040 Вызывает check(SectionModelStorage)
8042 Объявляет — TSharedPtr<FSectionModel> SectionModel = SectionModelStorage->FindModelForSection(Section);
8043 Если (SectionModel)
8045   Вызывает ViewModel->GetSelection()->TrackArea.Select(SectionModel)
```

<a id="sym-1091740"></a>

## FSequencer::SelectKey

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 8049 · function

```
void FSequencer::SelectKey(UMovieSceneSection * InSection,TSharedPtr<UE::Sequencer::FChannelModel> InChannel,FKeyHandle KeyHandle,bool bToggle)
```

AST · строки 8049–8059

```
8051 Если (bToggle && ViewModel->GetSelection()->KeySelection.IsSelected(KeyHandle))
8053   Вызывает ViewModel->GetSelection()->KeySelection.Deselect(KeyHandle)
8055 Иначе
8057   Вызывает ViewModel->GetSelection()->KeySelection.Select(InChannel, KeyHandle)
```

<a id="sym-1091741"></a>

## FSequencer::SelectByPropertyPaths

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 8061 · function

```
void FSequencer::SelectByPropertyPaths(const TArray<FString> & InPropertyPaths)
```

AST · строки 8061–8085

```
8063 Объявляет — using namespace UE::Sequencer;
8065 Объявляет — TSharedPtr<FSequencerSelection> Selection = ViewModel->GetSelection();
8066 Объявляет — FSelectionEventSuppressor EventSuppressor = Selection->SuppressEvents();
8068 Вызывает Selection->Empty()
8070 Перебор — for (TViewModelPtr<ITrackExtension> Track : ViewModel->GetRootModel()->GetDescendantsOfType<ITrackExtension>())
8072   Если (UMovieScenePropertyTrack* PropertyTrack = Cast<UMovieScenePropertyTrack>(Track->GetTrack()))
8074     Объявляет — FString Path = PropertyTrack->GetPropertyPath().ToString();
8075     Перебор — for (const FString& PropertyPath : InPropertyPaths)
8077       Если (Path == PropertyPath)
8079         Вызывает Selection->Outliner.Select(CastViewModelChecked<IOutlinerExtension>(Track))
8080         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1091742"></a>

## FSequencer::SelectFolder

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 8088 · function

```
void FSequencer::SelectFolder(UMovieSceneFolder * Folder)
```

AST · строки 8088–8100

```
8090 Объявляет — using namespace UE::Sequencer;
8092 Объявляет — FFolderModelStorageExtension* FolderModelStorage = ViewModel->GetRootModel()->CastDynamic<FFolderModelStorageExtension>();
8093 Вызывает check(FolderModelStorage)
8095 Объявляет — TSharedPtr<FFolderModel> FolderModel = FolderModelStorage->FindModelForFolder(Folder);
8096 Если (FolderModel)
8098   Вызывает ViewModel->GetSelection()->TrackArea.Select(FolderModel)
```

<a id="sym-1091743"></a>

## FSequencer::EmptySelection

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 8103 · function

```
void FSequencer::EmptySelection()
```

AST · строки 8103–8106

```
8105 Вызывает ViewModel->GetSelection()->Empty()
```

<a id="sym-1091744"></a>

## FSequencer::ThrobKeySelection

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 8108 · function

```
void FSequencer::ThrobKeySelection()
```

AST · строки 8108–8113

```
8110 Объявляет — using namespace UE::Sequencer;
8112 Вызывает SSequencerSection::ThrobKeySelection()
```

<a id="sym-1091745"></a>

## FSequencer::ThrobSectionSelection

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 8115 · function

```
void FSequencer::ThrobSectionSelection()
```

AST · строки 8115–8150

```
8117 Объявляет — using namespace UE::Sequencer;
8120 Объявляет — TOptional<FFrameNumber> ScrubFrame;
8121 Перебор — for (UMovieSceneSection* SelectedSectionPtr : ViewModel->GetSelection()->GetSelectedSections())
8123   Если (SelectedSectionPtr && SelectedSectionPtr->HasStartFrame())
8125     Если (!ScrubFrame.IsSet() || (ScrubFrame.GetValue() > SelectedSectionPtr->GetInclusiveStartFrame()))
8127       Записывает в ScrubFrame значение SelectedSectionPtr->GetInclusiveStartFrame()
8132 Если (ScrubFrame.IsSet())
8134   Объявляет — float ScrubTime = GetFocusedDisplayRate().AsSeconds(FFrameRate::TransformTime(ScrubFrame.GetValue(), GetFocusedTickResolution(), GetFocusedDisplayRate()));
8136   Объявляет — TRange<double> NewViewRange = GetViewRange();
8138   Если (!NewViewRange.Contains(ScrubTime))
8140     Объявляет — double MidRange = (NewViewRange.GetUpperBoundValue() - NewViewRange.GetLowerBoundValue()) / 2.0 + NewViewRange.GetLowerBoundValue();
8142     Вызывает NewViewRange.SetLowerBoundValue(NewViewRange.GetLowerBoundValue() - (MidRange - ScrubTime))
8143     Вызывает NewViewRange.SetUpperBoundValue(NewViewRange.GetUpperBoundValue() - (MidRange - ScrubTime))
8145     Вызывает SetViewRange(NewViewRange, EViewRangeInterpolation::Animated)
8149 Вызывает SSequencerSection::ThrobSectionSelection()
```

<a id="sym-1091746"></a>

## FSequencer::GetOverlayFadeCurve

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 8152 · function

```
float FSequencer::GetOverlayFadeCurve() const
```

Возвращает результат OverlayCurve.GetLerp без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8152–8155

```
8154 Возвращает OverlayCurve.GetLerp()
```

<a id="sym-1091747"></a>

## FSequencer::DeleteSelectedItems

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 8158 · function

```
void FSequencer::DeleteSelectedItems()
```

AST · строки 8158–8176

```
8160 Если (ViewModel->GetSelection()->KeySelection.Num())
8162   Объявляет — FScopedTransaction DeleteKeysTransaction( NSLOCTEXT("Sequencer", "DeleteKeys_Transaction", "Delete Keys") );
8164   Вызывает DeleteSelectedKeys()
8166 Иначе
8166   Если (ViewModel->GetSelection()->GetSelectedSections().Num())
8168     Объявляет — FScopedTransaction DeleteSectionsTransaction( NSLOCTEXT("Sequencer", "DeleteSections_Transaction", "Delete Sections") );
8170     Вызывает DeleteSections(ViewModel->GetSelection()->GetSelectedSections())
8172   Иначе
8172     Если (ViewModel->GetSelection()->Outliner.Num())
8174       Вызывает DeleteSelectedNodes(false)
```

<a id="sym-1091748"></a>

## FSequencer::DeleteNode

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 8179 · function

```
void FSequencer::DeleteNode(TSharedRef<FViewModel> NodeToBeDeleted,const bool bKeepState)
```

AST · строки 8179–8197

```
8181 Объявляет — using namespace UE::Sequencer;
8184 Если (GetSelection().Outliner.IsSelected(CastViewModelChecked<IOutlinerExtension>(NodeToBeDeleted)))
8186   Вызывает DeleteSelectedNodes(bKeepState)
8188 Иначе
8190   Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("Sequencer", "UndoDeletingObject", "Delete Node") );
8191   Объявляет — bool bAnythingDeleted = OnRequestNodeDeleted(NodeToBeDeleted, bKeepState);
8192   Если ( bAnythingDeleted )
8194     Вызывает NotifyMovieSceneDataChanged( EMovieSceneDataChangeType::MovieSceneStructureItemRemoved )
```

<a id="sym-1091749"></a>

## FSequencer::DeleteSelectedNodes

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 8200 · function

```
void FSequencer::DeleteSelectedNodes(const bool bKeepState)
```

AST · строки 8200–8237

```
8202 Объявляет — using namespace UE::Sequencer;
8204 Если (ViewModel->GetSelection()->Outliner.Num() == 0)
8206   Завершает вызов без значения
8209 Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("Sequencer", "UndoDeletingObject", "Delete Node") );
8211 Объявляет — TArray<TSharedPtr<FViewModel>> SelectedNodesCopy;
8212 Вызывает SelectedNodesCopy.Reserve(ViewModel->GetSelection()->Outliner.Num())
8213 Перебор — for (FViewModelPtr OutlinerNode : ViewModel->GetSelection()->Outliner)
8215   Вызывает SelectedNodesCopy.Emplace(MoveTemp(OutlinerNode))
8217 Вызывает ViewModel->GetSelection()->Outliner.Empty()
8219 Объявляет — bool bAnythingDeleted = false;
8221 Перебор — for (TSharedPtr<FViewModel>& SelectedNode : SelectedNodesCopy)
8223   Если (!SelectedNode->CastThisChecked<IOutlinerExtension>()->IsFilteredOut())
8226     Обновляет bAnythingDeleted операцией |= с OnRequestNodeDeleted( SelectedNode.ToSharedRef(), bKeepState )
8230   Записывает в SelectedNode значение nullptr
8233 Если ( bAnythingDeleted )
8235   Вызывает NotifyMovieSceneDataChanged( EMovieSceneDataChangeType::MovieSceneStructureItemRemoved )
```

<a id="sym-1091750"></a>

## FSequencer::MoveNodeToFolder

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 8239 · function

```
void FSequencer::MoveNodeToFolder(TSharedRef<FViewModel> NodeToMove,UMovieSceneFolder * DestinationFolder)
```

AST · строки 8239–8294

```
8241 Объявляет — using namespace UE::Sequencer;
8243 Объявляет — TSharedPtr<FViewModel> ParentNode = NodeToMove->GetParent();
8245 Если (DestinationFolder == nullptr)
8247   Завершает вызов без значения
8250 Вызывает DestinationFolder->Modify()
8252 Если (FFolderModel* FolderNode = NodeToMove->CastThis<FFolderModel>())
8254   Если (ParentNode.IsValid() && ParentNode->IsA<FFolderModel>())
8256     Объявляет — FFolderModel* NodeParentFolder = ParentNode->CastThisChecked<FFolderModel>();
8257     Вызывает NodeParentFolder->GetFolder()->Modify()
8258     Вызывает NodeParentFolder->GetFolder()->RemoveChildFolder(FolderNode->GetFolder())
8260   Иначе
8262     Объявляет — UMovieScene* FocusedMovieScene = GetFocusedMovieSceneSequence()->GetMovieScene();
8263     Если (FocusedMovieScene)
8265       Вызывает FocusedMovieScene->Modify()
8266       Вызывает FocusedMovieScene->RemoveRootFolder(FolderNode->GetFolder())
8270   Вызывает DestinationFolder->AddChildFolder(FolderNode->GetFolder())
8272 Иначе
8272   Если (ITrackExtension* TrackNode = NodeToMove->CastThis<ITrackExtension>())
8274     Если (ParentNode.IsValid() && ParentNode->IsA<FFolderModel>())
8276       Объявляет — FFolderModel* NodeParentFolder = ParentNode->CastThisChecked<FFolderModel>();
8277       Вызывает NodeParentFolder->GetFolder()->Modify()
8278       Вызывает NodeParentFolder->GetFolder()->RemoveChildTrack(TrackNode->GetTrack())
8281     Вызывает DestinationFolder->AddChildTrack(TrackNode->GetTrack())
8283   Иначе
8283     Если (IObjectBindingExtension* ObjectBindingNode = NodeToMove->CastThis<IObjectBindingExtension>())
8285       Если (ParentNode.IsValid() && ParentNode->IsA<FFolderModel>())
8287         Объявляет — FFolderModel* NodeParentFolder = ParentNode->CastThisChecked<FFolderModel>();
8288         Вызывает NodeParentFolder->GetFolder()->Modify()
8289         Вызывает NodeParentFolder->GetFolder()->RemoveChildObjectBinding(ObjectBindingNode->GetObjectGuid())
8292       Вызывает DestinationFolder->AddChildObjectBinding(ObjectBindingNode->GetObjectGuid())
```

<a id="sym-1091751"></a>

## FSequencer::GetSelectedNodesToMove

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 8296 · function

```
TArray<TSharedRef<UE::Sequencer::FViewModel>> FSequencer::GetSelectedNodesToMove()
```

AST · строки 8296–8350

```
8298 Объявляет — using namespace UE::Sequencer;
8300 Объявляет — TArray<TSharedRef<FViewModel>> NodesToMove;
8303 Перебор — for (TViewModelPtr<IDraggableOutlinerExtension> DraggableModel : GetSelection().Outliner.Filter<IDraggableOutlinerExtension>())
8306   Если (DraggableModel->CanDrag())
8308     Вызывает NodesToMove.Add(DraggableModel.AsModel().ToSharedRef())
8312 Если (!NodesToMove.Num())
8314   Возвращает NodesToMove
8317 Объявляет — TArray<int32> NodesToRemove;
8320 Цикл — for (int32 NodeIndex = 0; NodeIndex < NodesToMove.Num(); ++NodeIndex)
8322   Объявляет — TSharedPtr<FViewModel> Node = NodesToMove[NodeIndex];
8324   Перебор — for (TSharedRef<FViewModel> ParentNode : NodesToMove)
8326     Если (ParentNode == Node)
8328       Переходит к следующей итерации — continue;
8331     Перебор — for (TSharedPtr<FViewModel> Child : ParentNode->GetDescendants(true))
8333       Если (Child == Node)
8335         Вызывает NodesToRemove.AddUnique(NodeIndex)
8336         Выходит из ближайшего цикла или switch — break;
8343 Цикл с условием — while (NodesToRemove.Num() > 0)
8345   Объявляет — int32 NodeIndex = NodesToRemove.Pop();
8346   Вызывает NodesToMove.RemoveAt(NodeIndex)
8349 Возвращает NodesToMove
```

<a id="sym-1091752"></a>

## FSequencer::GetSelectedNodesInFolders

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 8352 · function

```
TArray<TSharedRef<UE::Sequencer::FViewModel>> FSequencer::GetSelectedNodesInFolders()
```

AST · строки 8352–8393

```
8354 Объявляет — using namespace UE::Sequencer;
8356 Объявляет — TArray<TSharedRef<FViewModel> > NodesToFolders;
8357 Перебор — for (FViewModelPtr SelectedNode : GetSelection().Outliner)
8359   Объявляет — TSharedPtr<FFolderModel> Folder = SelectedNode->FindAncestorOfType<FFolderModel>();
8360   Если (Folder.IsValid())
8362     Если (IObjectBindingExtension* ObjectBindingNode = SelectedNode->CastThis<IObjectBindingExtension>())
8364       Если (Folder->GetFolder()->GetChildObjectBindings().Contains(ObjectBindingNode->GetObjectGuid()))
8366         Вызывает NodesToFolders.Add(SelectedNode.AsModel().ToSharedRef())
8369     Иначе
8369       Если (ITrackExtension* TrackNode = SelectedNode->CastThis<ITrackExtension>())
8371         Если (TrackNode->GetTrack())
8373           Если (Folder->GetFolder()->GetChildTracks().Contains(TrackNode->GetTrack()))
8375             Вызывает NodesToFolders.Add(SelectedNode.AsModel().ToSharedRef())
8379       Иначе
8379         Если (ITrackRowExtension* TrackRowNode = SelectedNode->CastThis<ITrackRowExtension>())
8381           Если (TrackRowNode->GetParentTrack())
8383             Если (Folder->GetFolder()->GetChildTracks().Contains(TrackRowNode->GetParentTrack()))
8385               Вызывает NodesToFolders.Add(SelectedNode.AsModel().ToSharedRef())
8392 Возвращает NodesToFolders
```

<a id="sym-1091753"></a>

## FSequencer::MoveSelectedNodesToFolder

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 8395 · function

```
void FSequencer::MoveSelectedNodesToFolder(UMovieSceneFolder * DestinationFolder)
```

AST · строки 8395–8573

```
8397 Объявляет — using namespace UE::Sequencer;
8399 Если (!DestinationFolder)
8401   Завершает вызов без значения
8404 Объявляет — UMovieScene* FocusedMovieScene = GetFocusedMovieSceneSequence()->GetMovieScene();
8406 Если (!FocusedMovieScene)
8408   Завершает вызов без значения
8411 Если (FocusedMovieScene->IsReadOnly())
8413   Вызывает FSequencerUtilities::ShowReadOnlyError()
8414   Завершает вызов без значения
8417 Объявляет — TArray<TSharedRef<FViewModel> > NodesToMove = GetSelectedNodesToMove();
8419 Перебор — for (TSharedRef<FViewModel> Node : NodesToMove)
8422   Если (FFolderModel* FolderNode = Node->CastThis<FFolderModel>())
8424     Если (FolderNode->GetFolder() == DestinationFolder)
8426       Вызывает NodesToMove.Remove(Node)
8427       Выходит из ближайшего цикла или switch — break;
8432 Если (!NodesToMove.Num())
8434   Завершает вызов без значения
8437 Объявляет — TArray<TArray<FString> > NodePathSplits;
8438 Объявляет — int32 SharedPathLength = TNumericLimits<int32>::Max();
8441 Перебор — for (TSharedRef<FViewModel> Node : NodesToMove)
8444   Объявляет — TArray<FString>& NodePath = NodePathSplits.AddDefaulted_GetRef();
8445   Вызывает IOutlinerExtension::GetPathName(*Node).ParseIntoArray(NodePath, TEXT("."))
8448   Записывает в SharedPathLength значение FMath::Min(SharedPathLength, NodePath.Num() - 1)
8452 Если (NodePathSplits.Num() > 1)
8455   Объявляет — TArray<FString>& ShareNodePathSplit = NodePathSplits[0];
8456   Цикл — for (int NodeIndex = 1; NodeIndex < NodePathSplits.Num(); ++NodeIndex)
8458     Если (SharedPathLength == 0)
8460       Выходит из ближайшего цикла или switch — break;
8464     Цикл — for (int PathSplitIndex = 0; PathSplitIndex < SharedPathLength; ++PathSplitIndex)
8466       Если (NodePathSplits[NodeIndex][PathSplitIndex].Compare(ShareNodePathSplit[PathSplitIndex]))
8468         Записывает в SharedPathLength значение PathSplitIndex
8469         Выходит из ближайшего цикла или switch — break;
8475 Объявляет — UMovieSceneFolder* ParentFolder = nullptr;
8477 Объявляет — TArray<FName> FolderPath;
8480 Цикл — for (int32 FolderPathIndex = 0; FolderPathIndex < SharedPathLength; ++FolderPathIndex)
8482   Вызывает FolderPath.Add(FName(*NodePathSplits[0][FolderPathIndex]))
8483   Объявляет — FName DesiredFolderName = FolderPath[FolderPathIndex];
8485   Объявляет — TArray<UMovieSceneFolder*> FoldersToSearch;
8486   Если (!ParentFolder)
8488     Записывает в FoldersToSearch значение FocusedMovieScene->GetRootFolders()
8490   Иначе
8492     Записывает в FoldersToSearch значение ParentFolder->GetChildFolders()
8495   Перебор — for (UMovieSceneFolder* Folder : FoldersToSearch)
8497     Если (Folder->GetFolderName() == DesiredFolderName)
8499       Записывает в ParentFolder значение Folder
8500       Выходит из ближайшего цикла или switch — break;
8505 Объявляет — FScopedTransaction Transaction(LOCTEXT("MoveTracksToFolder", "Move to Folder"));
8507 Вызывает ViewModel->GetSelection()->Empty()
8510 Объявляет — FString DestinationFolderPath;
8511 Если (DestinationFolder)
8513   Объявляет — TArray<TSharedRef<FViewModel>> AllNodes;
8514   Вызывает NodeTree->GetAllNodes(AllNodes)
8515   Перебор — for (TSharedRef<FViewModel> Node : AllNodes)
8518     Если (FFolderModel* FolderNode = Node->CastThis<FFolderModel>())
8520       Если (FolderNode->GetFolder() == DestinationFolder)
8522         Записывает в DestinationFolderPath значение IOutlinerExtension::GetPathName(*Node)
8525         Объявляет — TSharedPtr<FViewModel> ParentNode = Node;
8526         Цикл с условием — while (ParentNode)
8528           Если (ParentNode->IsA<IOutlinerExtension>())
8530             Вызывает ParentNode->CastThisChecked<IOutlinerExtension>()->SetExpansion(true)
8533           Записывает в ParentNode значение ParentNode->GetParent()
8535         Выходит из ближайшего цикла или switch — break;
8541 Цикл — for (int32 NodeIndex = 0; NodeIndex < NodesToMove.Num(); ++NodeIndex)
8543   Объявляет — TSharedRef<FViewModel> Node = NodesToMove[NodeIndex];
8544   Объявляет — TArray<FString>& NodePathSplit = NodePathSplits[NodeIndex];
8547   Вызывает FolderPath.Reset(NodePathSplit.Num())
8549   Объявляет — FString NewPath = DestinationFolderPath;
8551   Если (!NewPath.IsEmpty())
8553     Обновляет NewPath операцией += с TEXT(".")
8557   Цикл — for (int32 FolderPathIndex = SharedPathLength; FolderPathIndex < NodePathSplit.Num() - 1; ++FolderPathIndex)
8559     Вызывает FolderPath.Add(FName(*NodePathSplit[FolderPathIndex]))
8560     Обновляет NewPath операцией += с NodePathSplit[FolderPathIndex] + TEXT(".")
8563   Обновляет NewPath операцией += с Node->CastThis<IOutlinerExtension>()->GetIdentifier().ToString()
8565   Объявляет — UMovieSceneFolder* NodeDestinationFolder = CreateFoldersRecursively(FolderPath, 0, FocusedMovieScene, DestinationFolder, DestinationFolder->GetChildFolders());
8566   Вызывает MoveNodeToFolder(Node, NodeDestinationFolder)
8568   Вызывает SequencerWidget->AddAdditionalPathToSelectionSet(NewPath)
8571 Вызывает NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
```

<a id="sym-1091754"></a>

## FSequencer::MoveSelectedNodesToNewFolder

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 8575 · function

```
void FSequencer::MoveSelectedNodesToNewFolder()
```

AST · строки 8575–8737

```
8577 Объявляет — using namespace UE::Sequencer;
8579 Объявляет — UMovieScene* FocusedMovieScene = GetFocusedMovieSceneSequence()->GetMovieScene();
8581 Если (!FocusedMovieScene)
8583   Завершает вызов без значения
8586 Если (FocusedMovieScene->IsReadOnly())
8588   Вызывает FSequencerUtilities::ShowReadOnlyError()
8589   Завершает вызов без значения
8592 Объявляет — TArray<TSharedRef<FViewModel> > NodesToMove = GetSelectedNodesToMove();
8594 Если (!NodesToMove.Num())
8596   Завершает вызов без значения
8599 Объявляет — TArray<TArray<FString> > NodePathSplits;
8600 Объявляет — int32 SharedPathLength = TNumericLimits<int32>::Max();
8603 Перебор — for (TSharedRef<FViewModel> Node : NodesToMove)
8606   Объявляет — TArray<FString>& NodePath = NodePathSplits.AddDefaulted_GetRef();
8607   Вызывает IOutlinerExtension::GetPathName(*Node).ParseIntoArray(NodePath, TEXT("."))
8610   Записывает в SharedPathLength значение FMath::Min(SharedPathLength, NodePath.Num() - 1)
8614 Если (NodePathSplits.Num() > 1)
8617   Объявляет — TArray<FString>& ShareNodePathSplit = NodePathSplits[0];
8618   Цикл — for (int NodeIndex = 1; NodeIndex < NodePathSplits.Num(); ++NodeIndex)
8620     Если (SharedPathLength == 0)
8622       Выходит из ближайшего цикла или switch — break;
8626     Цикл — for (int PathSplitIndex = 0; PathSplitIndex < SharedPathLength; ++PathSplitIndex)
8628       Если (NodePathSplits[NodeIndex][PathSplitIndex].Compare(ShareNodePathSplit[PathSplitIndex]))
8630         Записывает в SharedPathLength значение PathSplitIndex
8631         Выходит из ближайшего цикла или switch — break;
8637 Объявляет — UMovieSceneFolder* ParentFolder = nullptr;
8639 Объявляет — TArray<FName> FolderPath;
8642 Цикл — for (int32 FolderPathIndex = 0; FolderPathIndex < SharedPathLength; ++FolderPathIndex)
8644   Вызывает FolderPath.Add(FName(*NodePathSplits[0][FolderPathIndex]))
8645   Объявляет — FName DesiredFolderName = FolderPath[FolderPathIndex];
8647   Объявляет — TArray<UMovieSceneFolder*> FoldersToSearch;
8648   Если (!ParentFolder)
8650     Записывает в FoldersToSearch значение FocusedMovieScene->GetRootFolders()
8652   Иначе
8654     Записывает в FoldersToSearch значение ParentFolder->GetChildFolders()
8657   Перебор — for (UMovieSceneFolder* Folder : FoldersToSearch)
8659     Если (Folder->GetFolderName() == DesiredFolderName)
8661       Записывает в ParentFolder значение Folder
8662       Выходит из ближайшего цикла или switch — break;
8667 Объявляет — TArray<FName> ExistingFolderNames;
8668 Если (!ParentFolder)
8670   Перебор — for (UMovieSceneFolder* SiblingFolder : FocusedMovieScene->GetRootFolders())
8672     Вызывает ExistingFolderNames.Add(SiblingFolder->GetFolderName())
8675 Иначе
8677   Перебор — for (UMovieSceneFolder* SiblingFolder : ParentFolder->GetChildFolders())
8679     Вызывает ExistingFolderNames.Add(SiblingFolder->GetFolderName())
8683 Объявляет — FString NewFolderPath;
8684 Перебор — for (FName PathSection : FolderPath)
8686   Вызывает NewFolderPath.Append(PathSection.ToString())
8687   Вызывает NewFolderPath.AppendChar('.')
8690 Объявляет — FScopedTransaction Transaction(LOCTEXT("MoveTracksToNewFolder", "Move to New Folder"));
8693 Объявляет — FName UniqueName = FSequencerUtilities::GetUniqueName(FName("New Folder"), ExistingFolderNames);
8694 Объявляет — UMovieSceneFolder* SharedFolder = NewObject<UMovieSceneFolder>( FocusedMovieScene, NAME_None, RF_Transactional );
8695 Вызывает SharedFolder->SetFolderName(UniqueName)
8696 Вызывает NewFolderPath.Append(UniqueName.ToString())
8698 Вызывает FolderPath.Add(UniqueName)
8699 Объявляет — int SharedFolderPathLen = FolderPath.Num();
8701 Если (!ParentFolder)
8703   Вызывает FocusedMovieScene->Modify()
8704   Вызывает FocusedMovieScene->AddRootFolder(SharedFolder)
8706 Иначе
8708   Вызывает ParentFolder->Modify()
8709   Вызывает ParentFolder->AddChildFolder(SharedFolder)
8712 Цикл — for (int32 NodeIndex = 0; NodeIndex < NodesToMove.Num() ; ++NodeIndex)
8714   Объявляет — TSharedRef<FViewModel> Node = NodesToMove[NodeIndex];
8715   Объявляет — TArray<FString>& NodePathSplit = NodePathSplits[NodeIndex];
8718   Вызывает FolderPath.SetNum(SharedFolderPathLen)
8721   Цикл — for (int32 FolderPathIndex = SharedPathLength; FolderPathIndex < NodePathSplit.Num() - 1; ++FolderPathIndex)
8723     Вызывает FolderPath.Add(FName(*NodePathSplit[FolderPathIndex]))
8726   Объявляет — UMovieSceneFolder* DestinationFolder = CreateFoldersRecursively(FolderPath, 0, FocusedMovieScene, nullptr, FocusedMovieScene->GetRootFolders());
8728   Вызывает MoveNodeToFolder(Node, DestinationFolder)
8732 Вызывает ViewModel->GetSelection()->Empty()
8733 Вызывает SequencerWidget->AddAdditionalPathToSelectionSet(NewFolderPath)
8736 Вызывает NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
```

<a id="sym-1091755"></a>

## FSequencer::RemoveSelectedNodesFromFolders

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 8740 · function

```
void FSequencer::RemoveSelectedNodesFromFolders()
```

AST · строки 8740–8794

```
8742 Объявляет — using namespace UE::Sequencer;
8744 Объявляет — UMovieScene* FocusedMovieScene = GetFocusedMovieSceneSequence()->GetMovieScene();
8746 Если (!FocusedMovieScene)
8748   Завершает вызов без значения
8751 Если (FocusedMovieScene->IsReadOnly())
8753   Вызывает FSequencerUtilities::ShowReadOnlyError()
8754   Завершает вызов без значения
8757 Объявляет — TArray<TSharedRef<FViewModel> > NodesToFolders = GetSelectedNodesInFolders();
8758 Если (!NodesToFolders.Num())
8760   Завершает вызов без значения
8763 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveNodeFromFolder", "Remove from Folder"));
8765 Вызывает FocusedMovieScene->Modify()
8767 Перебор — for (TSharedRef<FViewModel> NodeInFolder : NodesToFolders)
8769   Объявляет — TSharedPtr<FFolderModel> Folder = NodeInFolder->FindAncestorOfType<FFolderModel>();
8770   Если (Folder.IsValid())
8772     Если (IObjectBindingExtension* ObjectBindingNode = NodeInFolder->CastThis<IObjectBindingExtension>())
8774       Вызывает Folder->GetFolder()->RemoveChildObjectBinding(ObjectBindingNode->GetObjectGuid())
8776     Иначе
8776       Если (ITrackExtension* TrackNode = NodeInFolder->CastThis<ITrackExtension>())
8778         Если (TrackNode->GetTrack())
8780           Вызывает Folder->GetFolder()->RemoveChildTrack(TrackNode->GetTrack())
8783       Иначе
8783         Если (ITrackRowExtension* TrackRowNode = NodeInFolder->CastThis<ITrackRowExtension>())
8785           Если (TrackRowNode->GetParentTrack())
8787             Вызывает Folder->GetFolder()->RemoveChildTrack(TrackRowNode->GetParentTrack())
8793 Вызывает NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
```

<a id="sym-1091756"></a>

## FSequencer::CopySelectedObjects

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 8798 · function

```
void FSequencer::CopySelectedObjects(TArray<TSharedPtr<UE::Sequencer::FObjectBindingModel>> & ObjectNodes,const TArray<UMovieSceneFolder * > & Folders,FString & ExportedText)
```

AST · строки 8798–8826

```
8800 Объявляет — using namespace UE::Sequencer;
8803 Объявляет — TSet<FMovieSceneBindingProxy> Bindings;
8804 Перебор — for (TSharedPtr<FObjectBindingModel> ObjectNode : ObjectNodes)
8806   Вызывает Bindings.Add(FMovieSceneBindingProxy(ObjectNode->GetObjectGuid(), GetFocusedMovieSceneSequence()))
8808   Объявляет — TSet<TSharedRef<FViewModel> > DescendantNodes;
8810   Вызывает SequencerHelpers::GetDescendantNodes(ObjectNode.ToSharedRef(), DescendantNodes)
8812   Перебор — for (auto DescendantNode : DescendantNodes)
8814     Если (FObjectBindingModel* DescendantObjectNode = DescendantNode->CastThis<FObjectBindingModel>())
8816       Вызывает Bindings.Add(FMovieSceneBindingProxy(DescendantObjectNode->GetObjectGuid(), GetFocusedMovieSceneSequence()))
8821 Объявляет — TArray<FMovieSceneBindingProxy> BindingsArray = Bindings.Array();
8822 Вызывает FSequencerUtilities::CopyBindings(AsShared(), BindingsArray, Folders, ExportedText)
8825 Вызывает GClipboardStack.Empty()
```

<a id="sym-1091757"></a>

## FSequencer::CopySelectedTracks

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 8828 · function

```
void FSequencer::CopySelectedTracks(TArray<TSharedPtr<FViewModel>> & TrackNodes,const TArray<UMovieSceneFolder * > & Folders,FString & ExportedText)
```

AST · строки 8828–8881

```
8830 Объявляет — using namespace UE::Sequencer;
8832 Объявляет — TArray<UMovieSceneTrack*> CopyableTracks;
8833 Объявляет — TArray<UMovieSceneSection*> CopyableSections;
8834 Перебор — for (TSharedPtr<FViewModel> TrackNode : TrackNodes)
8836   Объявляет — bool bIsParentSelected = false;
8837   Объявляет — TSharedPtr<FViewModel> ParentNode = TrackNode->GetParent();
8838   Цикл с условием — while (ParentNode.IsValid())
8840     Если (ViewModel->GetSelection()->Outliner.IsSelected(CastViewModel<IOutlinerExtension>(ParentNode)))
8842       Записывает в bIsParentSelected значение true
8843       Выходит из ближайшего цикла или switch — break;
8845     Записывает в ParentNode значение ParentNode->GetParent()
8848   Если (!bIsParentSelected)
8851     Если (ITrackRowExtension* TrackRowExtension = TrackNode->CastThis<ITrackRowExtension>())
8853       Если (ISectionOwnerExtension* SectionOwner = TrackNode->CastThis<ISectionOwnerExtension>())
8855         Объявляет — TArray<UMovieSceneSection*> Sections = SectionOwner->GetSections();
8856         Вызывает CopyableSections.Append(Sections)
8859     Иначе
8859       Если (UMovieSceneTrack* Track = TrackNode->CastThisChecked<ITrackExtension>()->GetTrack())
8861         Вызывает CopyableTracks.Add(Track)
8866 Если (CopyableSections.Num() + CopyableTracks.Num() > 0)
8868   Объявляет — FString SectionsExportedText;
8869   Вызывает FSequencerUtilities::CopySections(CopyableSections, SectionsExportedText)
8871   Объявляет — FString TracksExportedText;
8872   Вызывает FSequencerUtilities::CopyTracks(CopyableTracks, Folders, TracksExportedText)
8874   Вызывает ExportedText.Empty()
8875   Обновляет ExportedText операцией += с SectionsExportedText
8876   Обновляет ExportedText операцией += с TracksExportedText
8879   Вызывает GClipboardStack.Empty()
```

<a id="sym-1091758"></a>

## FSequencer::CopySelectedFolders

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 8883 · function

```
void FSequencer::CopySelectedFolders(const TArray<UMovieSceneFolder * > & Folders,FString & FoldersExportedText,FString & TracksExportedText,FString & ObjectExportedText)
```

AST · строки 8883–8889

```
8885 Вызывает FSequencerUtilities::CopyFolders(AsShared(), Folders, FoldersExportedText, TracksExportedText, ObjectExportedText)
8888 Вызывает GClipboardStack.Empty()
```

<a id="sym-1091759"></a>

## FSequencer::DoPaste

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 8891 · function

```
bool FSequencer::DoPaste(bool bClearSelection)
```

AST · строки 8891–8992

```
8893 Если (IsReadOnly())
8895   Вызывает FSequencerUtilities::ShowReadOnlyError()
8897   Возвращает true
8901 Объявляет — ESequencerPasteSupport PasteSupport = ESequencerPasteSupport::All;
8902 Перебор — for (const FOnSequencerPaste& Callback : OnPaste)
8904   Объявляет — const ESequencerPasteSupport CurSupport = Callback.Execute();
8905   Записывает в PasteSupport значение (PasteSupport & CurSupport)
8907 Если (PasteSupport == ESequencerPasteSupport::None)
8910   Возвращает true
8914 Объявляет — FString TextToImport;
8915 Вызывает FPlatformApplicationMisc::ClipboardPaste(TextToImport)
8917 Объявляет — FScopedTransaction Transaction(FGenericCommands::Get().Paste->GetDescription());
8919 Объявляет — TArray<UMovieSceneFolder*> SelectedParentFolders;
8920 Объявляет — FString NewNodePath;
8921 Вызывает CalculateSelectedFolderAndPath(SelectedParentFolders, NewNodePath)
8922 Объявляет — UMovieSceneFolder* ParentFolder = SelectedParentFolders.Num() > 0 ? SelectedParentFolders[0] : nullptr;
8924 Объявляет — TArray<FNotificationInfo> PasteErrors;
8925 Объявляет — bool bAnythingPasted = false;
8926 Объявляет — TArray<UMovieSceneFolder*> PastedFolders;
8927 Если (EnumHasAnyFlags(PasteSupport, ESequencerPasteSupport::Folders))
8929   Обновляет bAnythingPasted операцией |= с FSequencerUtilities::PasteFolders(TextToImport, FMovieScenePasteFoldersParams(GetFocusedMovieSceneSequence(), ParentFolder), PastedFolders, PasteErrors)
8931 Если (EnumHasAnyFlags(PasteSupport, ESequencerPasteSupport::ObjectBindings))
8933   Объявляет — EPasteResult PasteObjectBindingsResult = PasteObjectBindings(TextToImport, ParentFolder, PastedFolders, PasteErrors, bClearSelection);
8934   Если (PasteObjectBindingsResult == EPasteResult::Cancelled)
8936     Возвращает false
8939   Обновляет bAnythingPasted операцией |= с PasteObjectBindingsResult == EPasteResult::Success
8941 Если (EnumHasAnyFlags(PasteSupport, ESequencerPasteSupport::Tracks))
8943   Объявляет — EPasteResult PasteTracksResult = PasteTracks(TextToImport, ParentFolder, PastedFolders, PasteErrors, bClearSelection);
8944   Если (PasteTracksResult == EPasteResult::Cancelled)
8946     Возвращает false
8949   Обновляет bAnythingPasted операцией |= с PasteTracksResult == EPasteResult::Success
8954 Если (EnumHasAnyFlags(PasteSupport, ESequencerPasteSupport::Decorations))
8956   Объявляет — EPasteResult PasteDecorationsResult = PasteDecorations(TextToImport, PasteErrors);
8957   Если (PasteDecorationsResult == EPasteResult::Cancelled)
8959     Возвращает false
8962   Обновляет bAnythingPasted операцией |= с PasteDecorationsResult == EPasteResult::Success
8968 Если (!bAnythingPasted)
8970   Если (EnumHasAnyFlags(PasteSupport, ESequencerPasteSupport::Sections))
8972     Объявляет — EPasteResult PasteSectionsResult = PasteSections(TextToImport, PasteErrors);
8973     Если (PasteSectionsResult == EPasteResult::Cancelled)
8975       Возвращает false
8978     Обновляет bAnythingPasted операцией |= с PasteSectionsResult == EPasteResult::Success
8982 Если (!bAnythingPasted)
8984   Перебор — for (auto NotificationInfo : PasteErrors)
8986     Записывает в NotificationInfo.bUseLargeFont значение false
8987     Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
8991 Возвращает bAnythingPasted
```

<a id="sym-1091760"></a>

## FSequencer::PasteObjectBindings

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 8994 · function

```
FSequencer::EPasteResult FSequencer::PasteObjectBindings(const FString & TextToImport,UMovieSceneFolder * InParentFolder,const TArray<UMovieSceneFolder * > & InFolders,TArray<FNotificationInfo> & PasteErrors,bool bClearSelection)
```

AST · строки 8994–9061

```
8996 Объявляет — using namespace UE::Sequencer;
8998 Объявляет — TArray<FMovieSceneBindingProxy> TargetBindings;
8999 Если (!bClearSelection)
9001   Перебор — for (TViewModelPtr<FObjectBindingModel> ObjectNode : ViewModel->GetSelection()->Outliner.Filter<FObjectBindingModel>())
9003     Вызывает TargetBindings.Add(FMovieSceneBindingProxy(ObjectNode->GetObjectGuid(), GetFocusedMovieSceneSequence()))
9007 Объявляет — UObject* PlaybackContext = GetPlaybackContext();
9008 Объявляет — UWorld* World = PlaybackContext ? PlaybackContext->GetWorld() : nullptr;
9010 Объявляет — bool bDuplicateExistingActors = false;
9011 Объявляет — TArray<FString> ObjectNames = FSequencerUtilities::GetPasteBindingsObjectNames(AsShared(), TextToImport);
9014 Объявляет — UMovieScene* MovieScene = GetFocusedMovieSceneSequence()->GetMovieScene();
9015 Объявляет — bool bWasPrompted = false;
9017 Цикл — for (int32 Index = 0; Index < MovieScene->GetPossessableCount() && !bWasPrompted; ++Index)
9019   Объявляет — FMovieScenePossessable& Possessable = MovieScene->GetPossessable(Index);
9021   Объявляет — FGuid ThisGuid = Possessable.GetGuid();
9023   Перебор — for (TWeakObjectPtr<> WeakObject : FindBoundObjects(ThisGuid, GetFocusedTemplateID()))
9025     Если (WeakObject.IsValid())
9027       Объявляет — AActor* Actor = Cast<AActor>(WeakObject.Get());
9029       Если (Actor && ObjectNames.Contains(Actor->GetPathName(World)))
9031         Объявляет — FText DuplicateActorsMsg = FText::Format(LOCTEXT("DuplicateActorsForPastedBinding", "Attempting to paste a binding that is already bound to {0}.\nShould the existing actor be duplicated for the pasted binding?"), FText::FromString(Actor->GetActorLabel()));
9033         Объявляет — EAppReturnType::Type YesNoCancelReply = FMessageDialog::Open(EAppMsgType::YesNoCancel, DuplicateActorsMsg);
9035         Выбор ветви — switch (YesNoCancelReply)
9037           Ветка EAppReturnType::Yes
9038             Записывает в bDuplicateExistingActors значение true
9039             Выходит из ближайшего цикла или switch — break;
9041           Ветка EAppReturnType::No
9042             Записывает в bDuplicateExistingActors значение false
9043             Выходит из ближайшего цикла или switch — break;
9045           Ветка EAppReturnType::Cancel
9046             Возвращает EPasteResult::Cancelled
9048         Записывает в bWasPrompted значение true
9049         Выходит из ближайшего цикла или switch — break;
9055 Объявляет — TArray<FMovieSceneBindingProxy> OutBindings;
9056 Если (FSequencerUtilities::PasteBindings(TextToImport, AsShared(), FMovieScenePasteBindingsParams(TargetBindings, InParentFolder, InFolders, bDuplicateExistingActors), OutBindings, PasteErrors))
9058   Возвращает EPasteResult::Success
9060 Возвращает EPasteResult::Failure
```

<a id="sym-1091761"></a>

## FSequencer::PasteTracks

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 9063 · function

```
FSequencer::EPasteResult FSequencer::PasteTracks(const FString & TextToImport,UMovieSceneFolder * InParentFolder,const TArray<UMovieSceneFolder * > & InFolders,TArray<FNotificationInfo> & PasteErrors,bool bClearSelection)
```

AST · строки 9063–9086

```
9065 Объявляет — using namespace UE::Sequencer;
9067 Объявляет — TArray<FMovieSceneBindingProxy> TargetBindings;
9068 Если (!bClearSelection)
9070   Перебор — for (TViewModelPtr<FObjectBindingModel> ObjectNode : ViewModel->GetSelection()->Outliner.Filter<FObjectBindingModel>())
9072     Вызывает TargetBindings.Add(FMovieSceneBindingProxy(ObjectNode->GetObjectGuid(), GetFocusedMovieSceneSequence()))
9076 Объявляет — TArray<UMovieSceneTrack*> OutTracks;
9077 Объявляет — bool bSuccess = FSequencerUtilities::PasteTracks(TextToImport, FMovieScenePasteTracksParams(GetFocusedMovieSceneSequence(), TargetBindings, InParentFolder, InFolders), OutTracks, PasteErrors);
9079 Если (bSuccess)
9081   Вызывает NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
9082   Возвращает EPasteResult::Success
9085 Возвращает EPasteResult::Failure
```

<a id="sym-1091762"></a>

## FSequencer::PasteSections

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 9088 · function

```
FSequencer::EPasteResult FSequencer::PasteSections(const FString & TextToImport,TArray<FNotificationInfo> & PasteErrors)
```

AST · строки 9088–9238

```
9090 Объявляет — using namespace UE::Sequencer;
9092 Объявляет — FScopedTransaction Transaction(FGenericCommands::Get().Paste->GetDescription());
9094 Объявляет — TSharedPtr<FSequencerSelection> Selection = ViewModel->GetSelection();
9095 Объявляет — FSelectionEventSuppressor EventSuppressor = Selection->SuppressEvents();
9097 Объявляет — TArray<TSharedRef<FViewModel>> SelectedNodes;
9098 Вызывает SelectedNodes.Reserve(Selection->Outliner.Num())
9099 Перебор — for (FViewModelPtr SelectedNode : Selection->Outliner)
9101   Вызывает SelectedNodes.Add(SelectedNode.AsModel().ToSharedRef())
9104 Объявляет — TSet<UMovieSceneSection*> SelectedSections = Selection->GetSelectedSections();
9105 Если (SelectedNodes.Num() == 0)
9107   Если (Selection->GetNodesWithSelectedKeysOrSections().Num() != 0)
9109     Вызывает SelectedNodes.Reserve(Selection->GetNodesWithSelectedKeysOrSections().Num())
9110     Перебор — for (TViewModelPtr<IOutlinerExtension> Item : Selection->IterateIndirectOutlinerSelection())
9112       Вызывает SelectedNodes.Add(Item.AsModel().ToSharedRef())
9117 Если (SelectedNodes.Num() == 0)
9119   Перебор — for (const TViewModelPtr<IOutlinerExtension>& RootNode : NodeTree->GetRootNodes())
9121     Объявляет — TSet<TWeakObjectPtr<UMovieSceneSection>> Sections;
9122     Вызывает SequencerHelpers::GetAllSections(RootNode.AsModel(), Sections)
9123     Перебор — for (TWeakObjectPtr<UMovieSceneSection> Section : Sections)
9125       Если (SelectedSections.Contains(Section.Get()))
9127         Вызывает SelectedNodes.Add(RootNode.AsModel().ToSharedRef())
9128         Выходит из ближайшего цикла или switch — break;
9134 Если (SelectedNodes.Num() == 0)
9136   Объявляет — FNotificationInfo Info(LOCTEXT("PasteSections_NoSelectedTracks", "Can't paste section. No selected tracks to paste sections onto"));
9137   Вызывает PasteErrors.Add(Info)
9138   Возвращает EPasteResult::Failure
9141 Объявляет — FMovieScenePasteSectionsParams PasteParams;
9142 Записывает в PasteParams.Time значение GetLocalTime().Time
9143 Перебор — for (TSharedRef<FViewModel> Node : SelectedNodes)
9145   Если (FDecorationOutlinerModel* DecoNode = Node->CastThis<FDecorationOutlinerModel>())
9147     Объявляет — UMovieSceneDecorationContainerObject* Container = DecoNode->GetDecorationContainer().Get();
9148     Объявляет — UObject* Decoration = DecoNode->GetDecoration();
9149     Если (Container || Decoration)
9151       Вызывает PasteParams.AddTarget(/*Track*/ nullptr, INDEX_NONE, Container, Decoration)
9153     Переходит к следующей итерации — continue;
9158   Если (ITrackRowExtension* TrackRowNode = Node->CastThis<ITrackRowExtension>())
9160     Объявляет — UMovieSceneTrack* TrackForNode = TrackRowNode->GetParentTrack();
9161     Если (TrackForNode)
9163       Объявляет — const int32 RowIndex = TrackRowNode->GetRowIndex();
9164       Объявляет — UMovieSceneDecorationContainerObject* Container = TrackForNode->GetDecorationContainerForRow(RowIndex);
9165       Вызывает PasteParams.AddTarget(TrackForNode, RowIndex, Container)
9168   Иначе
9168     Если (ITrackExtension* TrackNode = Node->CastThis<ITrackExtension>())
9170       Объявляет — UMovieSceneTrack* TrackForNode = TrackNode->GetTrack();
9171       Если (TrackForNode)
9173         Объявляет — UMovieSceneDecorationContainerObject* Container = TrackForNode->GetDecorationContainerForRow(INDEX_NONE);
9174         Вызывает PasteParams.AddTarget(TrackForNode, INDEX_NONE, Container)
9180 Если (PasteParams.Tracks.Num() == 0 && PasteParams.DecorationTargets.Num() == 0)
9182   Перебор — for (TSharedRef<FViewModel> Node : SelectedNodes)
9184     Объявляет — TSet<TSharedRef<FViewModel> > DescendantNodes;
9185     Вызывает SequencerHelpers::GetDescendantNodes(Node, DescendantNodes)
9187     Перебор — for (TSharedRef<FViewModel> DescendantNode : DescendantNodes)
9190       Если (ITrackRowExtension* DescendantTrackRowNode = DescendantNode->CastThis<ITrackRowExtension>())
9192         Переходит к следующей итерации — continue;
9195       Если (ITrackExtension* TrackNode = DescendantNode->CastThis<ITrackExtension>())
9197         Объявляет — UMovieSceneTrack* TrackForNode = TrackNode->GetTrack();
9198         Если (TrackForNode)
9202           Объявляет — UMovieSceneDecorationContainerObject* Container = TrackForNode->GetDecorationContainerForRow(INDEX_NONE);
9203           Вызывает PasteParams.AddTarget(TrackForNode, INDEX_NONE, Container)
9210 Объявляет — TArray<UMovieSceneSection*> NewSections;
9211 Если (!FSequencerUtilities::PasteSections(TextToImport, PasteParams, NewSections, PasteErrors))
9213   Возвращает EPasteResult::Failure
9216 Объявляет — FSectionModelStorageExtension* SectionModelStorage = ViewModel->GetRootModel()->CastDynamic<FSectionModelStorageExtension>();
9218 Объявляет — UE::MovieScene::FScopedSignedObjectModifyDefer ForceFlush(true);
9219 Вызывает check(SectionModelStorage)
9222 Вызывает EmptySelection()
9224 Перебор — for (UMovieSceneSection* NewSection : NewSections)
9226   Объявляет — TSharedPtr<FSectionModel> SectionModel = SectionModelStorage->FindModelForSection(NewSection);
9227   Если (ensure(SectionModel))
9229     Вызывает Selection->TrackArea.Select(SectionModel)
9233 Вызывает ThrobSectionSelection()
9235 Вызывает NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
9237 Возвращает EPasteResult::Success
```

<a id="sym-1091763"></a>

## FSequencer::PasteDecorations

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 9240 · function

```
FSequencer::EPasteResult FSequencer::PasteDecorations(const FString & TextToImport,TArray<FNotificationInfo> & PasteErrors)
```

AST · строки 9240–9318

```
9242 Объявляет — using namespace UE::Sequencer;
9244 Объявляет — FScopedTransaction Transaction(FGenericCommands::Get().Paste->GetDescription());
9246 Объявляет — TSharedPtr<FSequencerSelection> Selection = ViewModel->GetSelection();
9247 Объявляет — FSelectionEventSuppressor EventSuppressor = Selection->SuppressEvents();
9249 Объявляет — TArray<UMovieSceneDecorationContainerObject*> Containers;
9251 Объявляет — auto AddContainerUnique = [&Containers](UMovieSceneDecorationContainerObject* Container) { if (Container) { Containers.AddUnique(Container); } };
9259 Перебор — for (FViewModelPtr SelectedNode : Selection->Outliner)
9261   Объявляет — TSharedPtr<FViewModel> Node = SelectedNode.AsModel();
9262   Если (!Node)
9264     Переходит к следующей итерации — continue;
9267   Если (FDecorationOutlinerModel* DecoNode = Node->CastThis<FDecorationOutlinerModel>())
9269     Вызывает AddContainerUnique(DecoNode->GetDecorationContainer().Get())
9270     Переходит к следующей итерации — continue;
9273   Если (FSectionOutlinerModel* SectionOutliner = Node->CastThis<FSectionOutlinerModel>())
9275     Вызывает AddContainerUnique(SectionOutliner->GetSection())
9276     Переходит к следующей итерации — continue;
9280   Если (ITrackRowExtension* TrackRowNode = Node->CastThis<ITrackRowExtension>())
9282     Если (UMovieSceneTrack* TrackForNode = TrackRowNode->GetParentTrack())
9284       Если (UMovieSceneDecorationContainerObject* RowContainer = TrackForNode->GetDecorationContainerForRow(TrackRowNode->GetRowIndex()))
9286         Вызывает AddContainerUnique(RowContainer)
9288       Иначе
9290         Вызывает AddContainerUnique(TrackForNode)
9293     Переходит к следующей итерации — continue;
9296   Если (ITrackExtension* TrackNode = Node->CastThis<ITrackExtension>())
9298     Вызывает AddContainerUnique(TrackNode->GetTrack())
9302 Если (Containers.Num() == 0)
9304   Объявляет — FNotificationInfo Info(LOCTEXT("PasteDecorations_NoTargets", "Can't paste decoration. No selected target to paste onto."));
9305   Вызывает PasteErrors.Add(Info)
9306   Возвращает EPasteResult::Failure
9309 Объявляет — TArray<UObject*> NewDecorations;
9310 Если (!FSequencerUtilities::PasteDecorations(TextToImport, FMovieScenePasteDecorationsParams(Containers), NewDecorations, PasteErrors))
9312   Возвращает EPasteResult::Failure
9315 Вызывает NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
9317 Возвращает EPasteResult::Success
```

<a id="sym-1091764"></a>

## FSequencer::PasteDecorations::__anon4dfadc5b2402

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 9252 · function

```
FSequencer::PasteDecorations::__anon4dfadc5b2402(UMovieSceneDecorationContainerObject* Container)
```

Лямбда AST · строки 9252–9257

```
9251 Захват лямбды — [&Containers]
9253 Если (Container)
9255   Вызывает Containers.AddUnique(Container)
```

<a id="sym-1091765"></a>

## FSequencer::CanPaste

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 9320 · function

```
bool FSequencer::CanPaste(const FString & TextToImport)
```

AST · строки 9320–9327

```
9322 Возвращает (FSequencerUtilities::CanPasteBindings(AsShared(), TextToImport) || FSequencerUtilities::CanPasteTracks(TextToImport) || FSequencerUtilities::CanPasteSections(TextToImport) || FSequencerUtilities::CanPasteDecorations(TextToImport) || FSequencerUtilities::CanPasteFolders(TextToImport))
```

<a id="sym-1091766"></a>

## FSequencer::ObjectImplicitlyAdded

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 9329 · function

```
void FSequencer::ObjectImplicitlyAdded(UObject * InObject) const
```

AST · строки 9329–9335

```
9331 Цикл — for (int32 i = 0; i < TrackEditors.Num(); ++i)
9333   Вызывает TrackEditors[i]->ObjectImplicitlyAdded(InObject)
```

<a id="sym-1091767"></a>

## FSequencer::ObjectImplicitlyRemoved

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 9337 · function

```
void FSequencer::ObjectImplicitlyRemoved(UObject * InObject) const
```

AST · строки 9337–9343

```
9339 Цикл — for (int32 i = 0; i < TrackEditors.Num(); ++i)
9341   Вызывает TrackEditors[i]->ObjectImplicitlyRemoved(InObject)
```

<a id="sym-1091768"></a>

## FSequencer::SetTrackFilterEnabled

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 9345 · function

```
void FSequencer::SetTrackFilterEnabled(const FText & InFilterName,bool bInEnabled)
```

AST · строки 9345–9352

```
9347 Объявляет — const TSharedPtr<FSequencerFilterBar> FilterBar = GetFilterBar();
9348 Если (const TSharedPtr<FSequencerTrackFilter> Filter = FilterBar->FindFilterByDisplayName(InFilterName.ToString()))
9350   Вызывает FilterBar->SetFilterEnabled(Filter.ToSharedRef(), bInEnabled, true)
```

<a id="sym-1091769"></a>

## FSequencer::IsTrackFilterEnabled

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 9354 · function

```
bool FSequencer::IsTrackFilterEnabled(const FText & InFilterName) const
```

AST · строки 9354–9362

```
9356 Объявляет — const TSharedPtr<FSequencerFilterBar> FilterBar = GetFilterBar();
9357 Если (const TSharedPtr<FSequencerTrackFilter> Filter = FilterBar->FindFilterByDisplayName(InFilterName.ToString()))
9359   Возвращает FilterBar->IsFilterEnabled(Filter.ToSharedRef())
9361 Возвращает false
```

<a id="sym-1091770"></a>

## FSequencer::GetTrackFilterNames

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 9364 · function

```
TArray<FText> FSequencer::GetTrackFilterNames() const
```

AST · строки 9364–9368

```
9366 Объявляет — const TSharedPtr<FSequencerFilterBar> FilterBar = GetFilterBar();
9367 Возвращает FilterBar->GetFilterDisplayNames()
```

<a id="sym-1091771"></a>

## FSequencer::TrackSupportsConditions

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 9370 · function

```
bool FSequencer::TrackSupportsConditions(const UMovieSceneTrack * Track) const
```

AST · строки 9370–9394

```
9372 Если (Track)
9374   Если (!Track->SupportsConditions())
9376     Возвращает false
9380   Если (CompiledDataManager)
9382     Если (const FMovieSceneEvaluationTemplate* Template = CompiledDataManager->FindTrackTemplate(CompiledDataManager->FindDataID(Track->GetTypedOuter<UMovieSceneSequence>())))
9384       Если (Template->FindTrack(Track->GetSignature()))
9386         Возвращает false
9391   Возвращает true
9393 Возвращает false
```

<a id="sym-1091772"></a>

## FSequencer::ToggleNodeLocked

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 9396 · function

```
void FSequencer::ToggleNodeLocked()
```

AST · строки 9396–9415

```
9398 Объявляет — using namespace UE::Sequencer;
9400 Объявляет — bool bIsLocked = !IsNodeLocked();
9402 Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("Sequencer", "ToggleNodeLocked", "Toggle Node Locked") );
9404 Перебор — for (FViewModelPtr OutlinerNode : ViewModel->GetSelection()->Outliner)
9406   Объявляет — TSet<TWeakObjectPtr<UMovieSceneSection> > Sections;
9407   Вызывает SequencerHelpers::GetAllSections(OutlinerNode, Sections)
9409   Перебор — for (auto Section : Sections)
9411     Вызывает Section->Modify()
9412     Вызывает Section->SetIsLocked(bIsLocked)
```

<a id="sym-1091773"></a>

## FSequencer::IsNodeLocked

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 9418 · function

```
bool FSequencer::IsNodeLocked() const
```

AST · строки 9418–9439

```
9420 Объявляет — using namespace UE::Sequencer;
9423 Объявляет — int NumSections = 0;
9424 Перебор — for (FViewModelPtr OutlinerNode : ViewModel->GetSelection()->Outliner)
9426   Объявляет — TSet<TWeakObjectPtr<UMovieSceneSection> > Sections;
9427   Вызывает SequencerHelpers::GetAllSections(OutlinerNode, Sections)
9429   Перебор — for (auto Section : Sections)
9431     Если (!Section->IsLocked())
9433       Возвращает false
9435     Операция — ++NumSections
9438 Возвращает NumSections > 0
```

<a id="sym-1091774"></a>

## FSequencer::GroupSelectedSections

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 9441 · function

```
void FSequencer::GroupSelectedSections()
```

AST · строки 9441–9463

```
9443 Объявляет — UMovieScene* MovieScene = GetFocusedMovieSceneSequence()->GetMovieScene();
9444 Если (MovieScene->IsReadOnly())
9446   Вызывает FSequencerUtilities::ShowReadOnlyError()
9447   Завершает вызов без значения
9450 Объявляет — const FScopedTransaction Transaction(LOCTEXT("GroupSelectedSections", "Group Selected Sections"));
9452 Объявляет — TArray<UMovieSceneSection*> Sections;
9453 Перебор — for (UMovieSceneSection* Section : ViewModel->GetSelection()->GetSelectedSections())
9456   Если (Section && (Section->HasStartFrame() || Section->HasEndFrame()))
9458     Вызывает Sections.Add(Section)
9462 Вызывает MovieScene->GroupSections(Sections)
```

<a id="sym-1091775"></a>

## FSequencer::CanGroupSelectedSections

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 9465 · function

```
bool FSequencer::CanGroupSelectedSections() const
```

AST · строки 9465–9480

```
9467 Объявляет — int32 GroupableSections = 0;
9468 Перебор — for (UMovieSceneSection* Section : ViewModel->GetSelection()->GetSelectedSections())
9471   Если (Section->HasStartFrame() || Section->HasEndFrame())
9473     Если (++GroupableSections >= 2)
9475       Возвращает true
9479 Возвращает false
```

<a id="sym-1091776"></a>

## FSequencer::UngroupSelectedSections

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 9482 · function

```
void FSequencer::UngroupSelectedSections()
```

AST · строки 9482–9497

```
9484 Объявляет — UMovieScene* MovieScene = GetFocusedMovieSceneSequence()->GetMovieScene();
9485 Если (MovieScene->IsReadOnly())
9487   Вызывает FSequencerUtilities::ShowReadOnlyError()
9488   Завершает вызов без значения
9491 Объявляет — const FScopedTransaction Transaction(LOCTEXT("UngroupSelectedSections", "Ungroup Selected Sections"));
9493 Перебор — for (UMovieSceneSection* Section : ViewModel->GetSelection()->GetSelectedSections())
9495   Вызывает MovieScene->UngroupSection(*Section)
```

<a id="sym-1091777"></a>

## FSequencer::CanUngroupSelectedSections

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 9499 · function

```
bool FSequencer::CanUngroupSelectedSections() const
```

AST · строки 9499–9511

```
9501 Объявляет — UMovieScene* MovieScene = GetFocusedMovieSceneSequence()->GetMovieScene();
9503 Перебор — for (UMovieSceneSection* Section : ViewModel->GetSelection()->GetSelectedSections())
9505   Если (MovieScene->IsSectionInGroup(*Section))
9507     Возвращает true
9510 Возвращает false
```

<a id="sym-1091778"></a>

## FSequencer::SaveSelectedNodesSpawnableState

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 9513 · function

```
void FSequencer::SaveSelectedNodesSpawnableState()
```

AST · строки 9513–9561

```
9515 Объявляет — using namespace UE::Sequencer;
9517 Объявляет — UMovieSceneSequence* Sequence = GetFocusedMovieSceneSequence();
9518 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
9520 Если (MovieScene->IsReadOnly())
9522   Вызывает FSequencerUtilities::ShowReadOnlyError()
9523   Завершает вызов без значения
9526 Объявляет — const FScopedTransaction Transaction( LOCTEXT("SaveSpawnableState", "Save spawnable state") );
9528 Вызывает MovieScene->Modify()
9530 Объявляет — FScopedSlowTask SlowTask(ViewModel->GetSelection()->Outliner.Num(), LOCTEXT("SaveSpawnableStateProgress", "Saving selected spawnables"));
9531 Вызывает SlowTask.MakeDialog(true)
9533 Перебор — for (TViewModelPtr<IOutlinerExtension> OutlinerSelectionNode : ViewModel->GetSelection()->Outliner)
9535   Вызывает SlowTask.EnterProgressFrame()
9536   Если (TViewModelPtr<IObjectBindingExtension> ObjectBindingNode = OutlinerSelectionNode.ImplicitCast())
9538     Если (const FMovieSceneSpawnable* Spawnable = MovieScene->FindSpawnable(ObjectBindingNode->GetObjectGuid()))
9540       Вызывает SpawnRegister->SaveDefaultSpawnableState(ObjectBindingNode->GetObjectGuid(), 0, ActiveTemplateIDs.Top(), GetSharedPlaybackState())
9542     Иначе
9542       Если (const FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences())
9544         Объявляет — TArrayView<const FMovieSceneBindingReference> AllReferences = BindingReferences->GetReferences(ObjectBindingNode->GetObjectGuid());
9545         Цикл — for (int32 Index = 0; Index < AllReferences.Num(); ++Index)
9547           Если (AllReferences[Index].CustomBinding && AllReferences[Index].CustomBinding->WillSpawnObject(GetSharedPlaybackState()))
9549             Вызывает SpawnRegister->SaveDefaultSpawnableState(ObjectBindingNode->GetObjectGuid(), Index, ActiveTemplateIDs.Top(), GetSharedPlaybackState())
9554     Если (GWarn->ReceivedUserCancel())
9556       Выходит из ближайшего цикла или switch — break;
9560 Вызывает NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
```

<a id="sym-1091779"></a>

## FSequencer::ConvertToSpawnable

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 9563 · function

```
void FSequencer::ConvertToSpawnable(TSharedRef<UE::Sequencer::FObjectBindingModel> NodeToBeConverted)
```

AST · строки 9563–9585

```
9565 Объявляет — using namespace UE::Sequencer;
9567 Если (GetFocusedMovieSceneSequence()->GetMovieScene()->IsReadOnly())
9569   Вызывает FSequencerUtilities::ShowReadOnlyError()
9570   Завершает вызов без значения
9573 Объявляет — const FScopedTransaction Transaction( LOCTEXT("ConvertSelectedNodeSpawnable", "Convert Node to Spawnables") );
9576 Объявляет — TGuardValue<bool> Guard(bUpdatingExternalSelection, true);
9577 Вызывает RestorePreAnimatedState()
9578 Вызывает GetFocusedMovieSceneSequence()->GetMovieScene()->Modify()
9579 Объявляет — FMovieScenePossessable* Possessable = GetFocusedMovieSceneSequence()->GetMovieScene()->FindPossessable(NodeToBeConverted->GetObjectGuid());
9580 Если (Possessable)
9582   Вызывает FSequencerUtilities::ConvertToSpawnable(AsShared(), Possessable->GetGuid())
9583   Вызывает NotifyMovieSceneDataChanged( EMovieSceneDataChangeType::MovieSceneStructureItemsChanged )
```

<a id="sym-1091780"></a>

## FSequencer::ConvertToSpawnable

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 9586 · function

```
TArray<FGuid> FSequencer::ConvertToSpawnable(FGuid Guid)
```

AST · строки 9586–9600

```
9588 Объявляет — TArray< FMovieSceneSpawnable*> Spawnables = FSequencerUtilities::ConvertToSpawnable(AsShared(), Guid);
9589 Объявляет — TArray<FGuid> SpawnableGuids;
9590 Если (Spawnables.Num() > 0)
9592   Перебор — for (FMovieSceneSpawnable* Spawnable: Spawnables)
9594     Объявляет — FGuid NewGuid = Spawnable->GetGuid();
9595     Вызывает SpawnableGuids.Add(NewGuid)
9598 Вызывает NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
9599 Возвращает SpawnableGuids
```

<a id="sym-1091781"></a>

## FSequencer::ConvertSelectedNodesToSpawnables

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 9602 · function

```
void FSequencer::ConvertSelectedNodesToSpawnables()
```

AST · строки 9602–9700

```
9604 Объявляет — using namespace UE::Sequencer;
9606 Объявляет — UMovieScene* MovieScene = GetFocusedMovieSceneSequence()->GetMovieScene();
9608 Если (MovieScene->IsReadOnly())
9610   Вызывает FSequencerUtilities::ShowReadOnlyError()
9611   Завершает вызов без значения
9615 Объявляет — const FScopedTransaction Transaction( LOCTEXT("ConvertSelectedNodesSpawnable", "Convert Selected Nodes to Spawnables") );
9618 Объявляет — TGuardValue<bool> Guard(bUpdatingExternalSelection, true);
9619 Вызывает RestorePreAnimatedState()
9620 Вызывает MovieScene->Modify()
9622 Объявляет — TArray<IObjectBindingExtension*> ObjectBindingNodes;
9624 Перебор — for (TViewModelPtr<IObjectBindingExtension> ObjectBindingNode : ViewModel->GetSelection()->Outliner.Filter<IObjectBindingExtension>())
9627   Объявляет — FMovieScenePossessable* Possessable = MovieScene->FindPossessable(ObjectBindingNode->GetObjectGuid());
9628   Если (Possessable && !Possessable->GetParent().IsValid())
9630     Вызывает ObjectBindingNodes.Add(ObjectBindingNode.Get())
9634 Объявляет — FScopedSlowTask SlowTask(ObjectBindingNodes.Num(), LOCTEXT("ConvertSpawnableProgress", "Converting Selected Possessable Nodes to Spawnables"));
9635 Вызывает SlowTask.MakeDialog(true)
9637 Объявляет — TArray<AActor*> SpawnedActors;
9638 Перебор — for (IObjectBindingExtension* ObjectBindingNode : ObjectBindingNodes)
9640   Вызывает SlowTask.EnterProgressFrame()
9642   Объявляет — FMovieScenePossessable* Possessable = MovieScene->FindPossessable(ObjectBindingNode->GetObjectGuid());
9643   Если (Possessable)
9645     Объявляет — TArray<FGuid> ConvertedGuids;
9647     Если (IsLevelEditorSequencer())
9649       Если (FMovieScenePossessable* Spawnable = FSequencerUtilities::ConvertToCustomBinding(AsShared(), Possessable->GetGuid(), UMovieSceneSpawnableActorBinding::StaticClass()))
9651         Вызывает ConvertedGuids.Add(Spawnable->GetGuid())
9654     Иначе
9656       Объявляет — TArray<FMovieSceneSpawnable*> Spawnables = FSequencerUtilities::ConvertToSpawnable(AsShared(), Possessable->GetGuid());
9657       Перебор — for (FMovieSceneSpawnable* Spawnable : Spawnables)
9659         Вызывает ConvertedGuids.Add(Spawnable->GetGuid())
9663     Перебор — for (FGuid Guid : ConvertedGuids)
9665       Перебор — for (TWeakObjectPtr<> WeakObject : FindBoundObjects(Guid, GetFocusedTemplateID()))
9667         Если (AActor* SpawnedActor = Cast<AActor>(WeakObject.Get()))
9669           Вызывает SpawnedActors.Add(SpawnedActor)
9675   Если (GWarn->ReceivedUserCancel())
9677     Выходит из ближайшего цикла или switch — break;
9681 Если (SpawnedActors.Num())
9683   Объявляет — const bool bNotifySelectionChanged = true;
9684   Объявляет — const bool bDeselectBSP = true;
9685   Объявляет — const bool bWarnAboutTooManyActors = false;
9686   Объявляет — const bool bSelectEvenIfHidden = false;
9688   Вызывает GEditor->GetSelectedActors()->Modify()
9689   Вызывает GEditor->GetSelectedActors()->BeginBatchSelectOperation()
9690   Вызывает GEditor->SelectNone(bNotifySelectionChanged, bDeselectBSP, bWarnAboutTooManyActors)
9691   Перебор — for (auto SpawnedActor : SpawnedActors)
9693     Вызывает GEditor->SelectActor(SpawnedActor, true, bNotifySelectionChanged, bSelectEvenIfHidden)
9695   Вызывает GEditor->GetSelectedActors()->EndBatchSelectOperation()
9696   Вызывает GEditor->NoteSelectionChange()
9699 Вызывает NotifyMovieSceneDataChanged( EMovieSceneDataChangeType::MovieSceneStructureItemsChanged )
```

<a id="sym-1091782"></a>

## FSequencer::ConvertToPossessable

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 9702 · function

```
void FSequencer::ConvertToPossessable(TSharedRef<UE::Sequencer::FObjectBindingModel> NodeToBeConverted)
```

AST · строки 9702–9724

```
9704 Объявляет — using namespace UE::Sequencer;
9706 Если (GetFocusedMovieSceneSequence()->GetMovieScene()->IsReadOnly())
9708   Вызывает FSequencerUtilities::ShowReadOnlyError()
9709   Завершает вызов без значения
9712 Объявляет — const FScopedTransaction Transaction( LOCTEXT("ConvertSelectedNodePossessable", "Convert Node to Possessables") );
9715 Объявляет — TGuardValue<bool> Guard(bUpdatingExternalSelection, true);
9716 Вызывает RestorePreAnimatedState()
9717 Вызывает GetFocusedMovieSceneSequence()->GetMovieScene()->Modify()
9718 Объявляет — FMovieSceneSpawnable* Spawnable = GetFocusedMovieSceneSequence()->GetMovieScene()->FindSpawnable(NodeToBeConverted->GetObjectGuid());
9719 Если (Spawnable)
9721   Вызывает FSequencerUtilities::ConvertToPossessable(AsShared(), Spawnable->GetGuid())
9722   Вызывает NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
```

<a id="sym-1091783"></a>

## FSequencer::ConvertSelectedNodesToPossessables

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 9726 · function

```
void FSequencer::ConvertSelectedNodesToPossessables()
```

AST · строки 9726–9799

```
9728 Объявляет — using namespace UE::Sequencer;
9730 Объявляет — UMovieScene* MovieScene = GetFocusedMovieSceneSequence()->GetMovieScene();
9732 Если (MovieScene->IsReadOnly())
9734   Вызывает FSequencerUtilities::ShowReadOnlyError()
9735   Завершает вызов без значения
9738 Объявляет — TArray<IObjectBindingExtension*> ObjectBindingNodes;
9740 Перебор — for (TViewModelPtr<IObjectBindingExtension> ObjectBindingNode : ViewModel->GetSelection()->Outliner.Filter<IObjectBindingExtension>())
9742   Если (SpawnRegister->CanConvertToPossessable(ObjectBindingNode->GetObjectGuid(), GetFocusedTemplateID(), GetSharedPlaybackState()))
9744     Вызывает ObjectBindingNodes.Add(ObjectBindingNode.Get())
9748 Если (ObjectBindingNodes.Num() > 0)
9750   Объявляет — const FScopedTransaction Transaction(LOCTEXT("ConvertSelectedNodesPossessable", "Convert Selected Nodes to Possessables"));
9751   Вызывает MovieScene->Modify()
9753   Объявляет — FScopedSlowTask SlowTask(ObjectBindingNodes.Num(), LOCTEXT("ConvertPossessablesProgress", "Converting Selected Spawnable Nodes to Possessables"));
9754   Вызывает SlowTask.MakeDialog(true)
9756   Объявляет — TArray<AActor*> PossessedActors;
9757   Перебор — for (IObjectBindingExtension* ObjectBindingNode : ObjectBindingNodes)
9759     Вызывает SlowTask.EnterProgressFrame()
9761     Объявляет — FMovieScenePossessable* Possessable = FSequencerUtilities::ConvertToPossessable(AsShared(), ObjectBindingNode->GetObjectGuid());
9763     Вызывает ForceEvaluate()
9765     Перебор — for (TWeakObjectPtr<> WeakObject : FindBoundObjects(Possessable->GetGuid(), ActiveTemplateIDs.Top()))
9767       Если (AActor* PossessedActor = Cast<AActor>(WeakObject.Get()))
9769         Вызывает PossessedActors.Add(PossessedActor)
9773     Если (GWarn->ReceivedUserCancel())
9775       Выходит из ближайшего цикла или switch — break;
9779   Если (PossessedActors.Num())
9781     Объявляет — const bool bNotifySelectionChanged = true;
9782     Объявляет — const bool bDeselectBSP = true;
9783     Объявляет — const bool bWarnAboutTooManyActors = false;
9784     Объявляет — const bool bSelectEvenIfHidden = false;
9786     Вызывает GEditor->GetSelectedActors()->Modify()
9787     Вызывает GEditor->GetSelectedActors()->BeginBatchSelectOperation()
9788     Вызывает GEditor->SelectNone(bNotifySelectionChanged, bDeselectBSP, bWarnAboutTooManyActors)
9789     Перебор — for (auto PossessedActor : PossessedActors)
9791       Вызывает GEditor->SelectActor(PossessedActor, true, bNotifySelectionChanged, bSelectEvenIfHidden)
9793     Вызывает GEditor->GetSelectedActors()->EndBatchSelectOperation()
9794     Вызывает GEditor->NoteSelectionChange()
9796     Вызывает NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
```

<a id="sym-1091784"></a>

## FSequencer::OnLoadRecordedData

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 9802 · function

```
void FSequencer::OnLoadRecordedData()
```

AST · строки 9802–9863

```
9804 Объявляет — UMovieSceneSequence* FocusedMovieSceneSequence = GetFocusedMovieSceneSequence();
9805 Если (!FocusedMovieSceneSequence)
9807   Завершает вызов без значения
9809 Объявляет — UMovieScene* FocusedMovieScene = FocusedMovieSceneSequence->GetMovieScene();
9810 Если (!FocusedMovieScene)
9812   Завершает вызов без значения
9814 Если (FocusedMovieScene->IsReadOnly())
9816   Завершает вызов без значения
9818 Объявляет — TArray<FString> OpenFilenames;
9819 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
9820 Объявляет — bool bOpen = false;
9821 Если (DesktopPlatform)
9823   Объявляет — FString FileTypeDescription = TEXT("");
9824   Объявляет — FString DialogTitle = TEXT("Open Recorded Sequencer Data");
9825   Объявляет — FString InOpenDirectory = FPaths::ProjectSavedDir();
9826   Записывает в bOpen значение DesktopPlatform->OpenFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), DialogTitle, InOpenDirectory, TEXT(""), FileTypeDescription, EFileDialogFlags::None, OpenFilenames )
9837 Если (!bOpen || !OpenFilenames.Num())
9839   Завершает вызов без значения
9841 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
9843 Если (ModularFeatures.IsModularFeatureAvailable(ISerializedRecorder::ModularFeatureName))
9845   Объявляет — ISerializedRecorder* Recorder = &IModularFeatures::Get().GetModularFeature<ISerializedRecorder>(ISerializedRecorder::ModularFeatureName);
9846   Если (Recorder)
9848     Объявляет — FScopedTransaction AddFolderTransaction(NSLOCTEXT("Sequencer", "LoadRecordedData_Transaction", "Load Recorded Data"));
9849     Объявляет — auto OnReadComplete = [this]() { NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded); };
9854     Объявляет — UObject* PlaybackContext = GetPlaybackContext();
9855     Объявляет — UWorld* World = PlaybackContext ? PlaybackContext->GetWorld() : nullptr;
9856     Перебор — for (const FString& FileName : OpenFilenames)
9858       Вызывает Recorder->LoadRecordedSequencerFile(FocusedMovieSceneSequence, World, FileName, OnReadComplete)
```

<a id="sym-1091785"></a>

## FSequencer::OnLoadRecordedData::__anon4dfadc5b2502

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 9850 · function

```
FSequencer::OnLoadRecordedData::__anon4dfadc5b2502()
```

Лямбда AST · строки 9850–9853

```
9849 Захват лямбды — [this]
9851 Вызывает NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
```

<a id="sym-1091786"></a>

## FSequencer::AddFolder

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 9865 · function

```
void FSequencer::AddFolder()
```

AST · строки 9865–9934

```
9867 Объявляет — using namespace UE::Sequencer;
9869 Объявляет — UMovieScene* FocusedMovieScene = GetFocusedMovieSceneSequence()->GetMovieScene();
9870 Если (!FocusedMovieScene)
9872   Завершает вызов без значения
9875 Если (FocusedMovieScene->IsReadOnly())
9877   Вызывает FSequencerUtilities::ShowReadOnlyError()
9878   Завершает вызов без значения
9881 Объявляет — FScopedTransaction AddFolderTransaction( NSLOCTEXT("Sequencer", "AddFolder_Transaction", "Add Folder") );
9884 Объявляет — TArray<UMovieSceneFolder*> SelectedParentFolders;
9885 Объявляет — FString NewNodePath;
9886 Вызывает CalculateSelectedFolderAndPath(SelectedParentFolders, NewNodePath)
9888 Объявляет — TArray<FName> ExistingFolderNames;
9891 Если ( SelectedParentFolders.Num() == 1 )
9893   Перебор — for ( UMovieSceneFolder* SiblingFolder : SelectedParentFolders[0]->GetChildFolders() )
9895     Вызывает ExistingFolderNames.Add( SiblingFolder->GetFolderName() )
9899 Иначе
9901   Перебор — for ( UMovieSceneFolder* MovieSceneFolder : FocusedMovieScene->GetRootFolders() )
9903     Вызывает ExistingFolderNames.Add( MovieSceneFolder->GetFolderName() )
9907 Объявляет — FName UniqueName = FSequencerUtilities::GetUniqueName(FName("New Folder"), ExistingFolderNames);
9908 Объявляет — UMovieSceneFolder* NewFolder = NewObject<UMovieSceneFolder>( FocusedMovieScene, NAME_None, RF_Transactional );
9909 Вызывает NewFolder->SetFolderName( UniqueName )
9912 Обновляет NewNodePath операцией += с UniqueName.ToString()
9914 Если ( SelectedParentFolders.Num() == 1 )
9916   Вызывает SelectedParentFolders[0]->AddChildFolder( NewFolder )
9918 Иначе
9920   Вызывает FocusedMovieScene->Modify()
9921   Вызывает FocusedMovieScene->AddRootFolder( NewFolder )
9924 Вызывает ViewModel->GetSelection()->Empty()
9929 Вызывает SequencerWidget->AddAdditionalPathToSelectionSet(NewNodePath)
9931 Вызывает SequencerWidget->RequestRenameNode(NewNodePath)
9933 Вызывает NotifyMovieSceneDataChanged( EMovieSceneDataChangeType::MovieSceneStructureItemAdded )
```

<a id="sym-1091787"></a>

## FixSortingOrders

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 9936 · function

```
void FixSortingOrders(UMovieSceneTrack * InTrack,const TArray<UMovieSceneTrack * > & Tracks)
```

AST · строки 9936–9960

```
9939 Объявляет — TOptional<int32> MaxSortingOrder;
9940 Перебор — for (UMovieSceneTrack* Track : Tracks)
9942   Если (Track != InTrack && Track->GetClass() == InTrack->GetClass() && Track->GetDisplayName().EqualTo(InTrack->GetDisplayName()))
9944     Если (MaxSortingOrder.IsSet())
9946       Записывает в MaxSortingOrder значение FMath::Max(MaxSortingOrder.GetValue(), Track->GetSortingOrder())
9948     Иначе
9950       Записывает в MaxSortingOrder значение Track->GetSortingOrder()
9955 Если (MaxSortingOrder.IsSet())
9957   Вызывает InTrack->Modify()
9958   Вызывает InTrack->SetSortingOrder(MaxSortingOrder.GetValue() + 1)
```

<a id="sym-1091788"></a>

## FixSortingOrders

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 9962 · function

```
void FixSortingOrders(FMovieSceneBinding * InBinding,const UMovieScene * MovieScene)
```

AST · строки 9962–9986

```
9965 Объявляет — TOptional<int32> MaxSortingOrder;
9966 Объявляет — FText InBindingName = MovieScene->GetObjectDisplayName(InBinding->GetObjectGuid());
9967 Перебор — for (const FMovieSceneBinding& Binding : MovieScene->GetBindings())
9969   Если (&Binding != InBinding && MovieScene->GetObjectDisplayName(Binding.GetObjectGuid()).EqualTo(InBindingName))
9971     Если (MaxSortingOrder.IsSet())
9973       Записывает в MaxSortingOrder значение FMath::Max(MaxSortingOrder.GetValue(), Binding.GetSortingOrder())
9975     Иначе
9977       Записывает в MaxSortingOrder значение Binding.GetSortingOrder()
9982 Если (MaxSortingOrder.IsSet())
9984   Вызывает InBinding->SetSortingOrder(MaxSortingOrder.GetValue() + 1)
```

<a id="sym-1091789"></a>

## FSequencer::OnAddBinding

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 9988 · function

```
void FSequencer::OnAddBinding(const FGuid & ObjectBinding,UMovieScene * MovieScene)
```

AST · строки 9988–10013

```
9990 Объявляет — using namespace UE::Sequencer;
9992 Объявляет — FMovieSceneBinding* Binding = MovieScene->FindBinding(ObjectBinding);
9993 Если (Binding)
9995   Вызывает FixSortingOrders(Binding, MovieScene)
9998 Вызывает NodeTree->SortAllNodesAndDescendants()
10000 Объявляет — const TSharedPtr<FSequencerFilterBar> FilterBar = GetFilterBar();
10001 Если (FilterBar->HasIsolatedTracks())
10003   Перебор — for (const TViewModelPtr<IObjectBindingExtension>& ObjectBindingItem : NodeTree->GetRootNode()->GetDescendantsOfType<IObjectBindingExtension>())
10005     Если (ObjectBinding == ObjectBindingItem->GetObjectGuid())
10007       Объявляет — const FString NewNodePath = IOutlinerExtension::GetPathName(ObjectBindingItem);
10008       Вызывает SequencerWidget->AddNewNodePathsToIsolate({ NewNodePath })
10009       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1091790"></a>

## FSequencer::OnAddTrack

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10015 · function

```
void FSequencer::OnAddTrack(const TWeakObjectPtr<UMovieSceneTrack> & InTrack,const FGuid & ObjectBinding)
```

AST · строки 10015–10072

```
10017 Если (!ensureAlwaysMsgf(InTrack.IsValid(), TEXT("Attempted to add a null UMovieSceneTrack to Sequencer. This should never happen.")))
10019   Завершает вызов без значения
10022 Объявляет — UMovieSceneSequence* Sequence = GetFocusedMovieSceneSequence();
10023 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
10025 Объявляет — FMovieSceneBinding* Binding = MovieScene->FindBinding(ObjectBinding);
10026 Если (Binding)
10028   Вызывает FixSortingOrders(InTrack.Get(), Binding->GetTracks())
10030 Иначе
10030   Если (MovieScene->ContainsTrack(*InTrack))
10032     Вызывает FixSortingOrders(InTrack.Get(), MovieScene->GetTracks())
10035 Объявляет — FString NewNodePath;
10039 Если (!Binding)
10041   Объявляет — TArray<UMovieSceneFolder*> SelectedParentFolders;
10042   Вызывает CalculateSelectedFolderAndPath(SelectedParentFolders, NewNodePath)
10044   Если (SelectedParentFolders.Num() == 1)
10046     Вызывает SelectedParentFolders[0]->Modify()
10047     Вызывает SelectedParentFolders[0]->AddChildTrack(InTrack.Get())
10054 Обновляет NewNodePath операцией += с InTrack->GetFName().ToString()
10055 Вызывает SequencerWidget->AddAdditionalPathToSelectionSet(NewNodePath)
10057 Вызывает NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
10058 Вызывает EmptySelection()
10059 Если (InTrack->GetAllSections().Num() > 0)
10061   Вызывает SelectSection(InTrack->GetAllSections()[0])
10063 Вызывает ThrobSectionSelection()
10065 Вызывает NodeTree->SortAllNodesAndDescendants()
10067 Объявляет — const TSharedPtr<FSequencerFilterBar> FilterBar = GetFilterBar();
10068 Если (FilterBar->HasIsolatedTracks())
10070   Вызывает SequencerWidget->AddNewNodePathsToIsolate({ NewNodePath })
```

<a id="sym-1091791"></a>

## FSequencer::CalculateSelectedFolderAndPath

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10075 · function

```
void FSequencer::CalculateSelectedFolderAndPath(TArray<UMovieSceneFolder * > & OutSelectedParentFolders,FString & OutNewNodePath)
```

AST · строки 10075–10106

```
10077 Объявляет — using namespace UE::Sequencer;
10080 Перебор — for (FViewModelPtr CurrentNode : ViewModel->GetSelection()->Outliner)
10082   Цикл с условием — while (CurrentNode && !CurrentNode->IsA<FFolderModel>())
10084     Записывает в CurrentNode значение CurrentNode->GetParent()
10086   Если (CurrentNode)
10088     Объявляет — UMovieSceneFolder* Folder = CurrentNode->CastThisChecked<FFolderModel>()->GetFolder();
10089     Если (Folder && !OutSelectedParentFolders.Contains(Folder))
10091       Вызывает OutSelectedParentFolders.Add(Folder)
10096     Если (OutNewNodePath.Len() == 0)
10099       Записывает в OutNewNodePath значение FString::Printf(TEXT("%s."), *IOutlinerExtension::GetPathName(CurrentNode))
10102       Вызывает CurrentNode->CastThisChecked<IOutlinerExtension>()->SetExpansion(true)
```

<a id="sym-1091792"></a>

## FSequencer::TogglePlay

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10108 · function

```
void FSequencer::TogglePlay()
```

Передаёт управление OnPlay с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 10108–10111

```
10110 Вызывает OnPlay(true)
```

<a id="sym-1091793"></a>

## FSequencer::JumpToStart

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10113 · function

```
void FSequencer::JumpToStart()
```

Передаёт управление OnJumpToStart без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 10113–10116

```
10115 Вызывает OnJumpToStart()
```

<a id="sym-1091794"></a>

## FSequencer::JumpToEnd

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10118 · function

```
void FSequencer::JumpToEnd()
```

Передаёт управление OnJumpToEnd без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 10118–10121

```
10120 Вызывает OnJumpToEnd()
```

<a id="sym-1091795"></a>

## FSequencer::RestorePlaybackSpeed

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10123 · function

```
void FSequencer::RestorePlaybackSpeed()
```

AST · строки 10123–10135

```
10125 Объявляет — TArray<float> PlaybackSpeeds = GetPlaybackSpeeds.Execute();
10127 Записывает в CurrentSpeedIndex значение PlaybackSpeeds.Find(1.f)
10128 Вызывает check(CurrentSpeedIndex != INDEX_NONE)
10130 Записывает в PlaybackSpeed значение PlaybackSpeeds[CurrentSpeedIndex]
10131 Если (PlaybackState != EMovieScenePlayerStatus::Playing)
10133   Вызывает OnPlayForward(false)
```

<a id="sym-1091796"></a>

## FSequencer::ShuttleForward

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10137 · function

```
void FSequencer::ShuttleForward()
```

AST · строки 10137–10179

```
10139 Объявляет — TArray<float> PlaybackSpeeds = GetPlaybackSpeeds.Execute();
10141 Объявляет — float CurrentSpeed = GetPlaybackSpeed();
10143 Объявляет — int32 Sign = 0;
10144 Если (PlaybackState == EMovieScenePlayerStatus::Playing)
10147   Если (CurrentSpeed > 0)
10149     Записывает в CurrentSpeedIndex значение FMath::Min(PlaybackSpeeds.Num() - 1, ++CurrentSpeedIndex)
10150     Записывает в Sign значение 1
10152   Иначе
10152     Если (CurrentSpeed < 0)
10155       Если (CurrentSpeedIndex == 0)
10157         Записывает в Sign значение 1
10160       Иначе
10162         Записывает в CurrentSpeedIndex значение FMath::Max(0, --CurrentSpeedIndex)
10163         Записывает в Sign значение -1
10167 Иначе
10169   Записывает в Sign значение 1
10170   Записывает в CurrentSpeedIndex значение PlaybackSpeeds.Find(1)
10173 Записывает в PlaybackSpeed значение PlaybackSpeeds[CurrentSpeedIndex] * Sign
10175 Если (PlaybackState != EMovieScenePlayerStatus::Playing)
10177   Вызывает OnPlayForward(false)
```

<a id="sym-1091797"></a>

## FSequencer::ShuttleBackward

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10181 · function

```
void FSequencer::ShuttleBackward()
```

AST · строки 10181–10223

```
10183 Объявляет — TArray<float> PlaybackSpeeds = GetPlaybackSpeeds.Execute();
10185 Объявляет — float CurrentSpeed = GetPlaybackSpeed();
10187 Объявляет — int32 Sign = 0;
10188 Если (PlaybackState == EMovieScenePlayerStatus::Playing)
10190   Если (CurrentSpeed > 0)
10193     Если (CurrentSpeedIndex == 0)
10195       Записывает в Sign значение -1
10198     Иначе
10200       Записывает в CurrentSpeedIndex значение FMath::Max(0, --CurrentSpeedIndex)
10201       Записывает в Sign значение 1
10205   Иначе
10205     Если (CurrentSpeed < 0)
10207       Записывает в CurrentSpeedIndex значение FMath::Min(PlaybackSpeeds.Num() - 1, ++CurrentSpeedIndex)
10208       Записывает в Sign значение -1
10211 Иначе
10213   Записывает в Sign значение -1
10214   Записывает в CurrentSpeedIndex значение PlaybackSpeeds.Find(1)
10217 Записывает в PlaybackSpeed значение PlaybackSpeeds[CurrentSpeedIndex] * Sign
10219 Если (PlaybackState != EMovieScenePlayerStatus::Playing)
10221   Вызывает OnPlayBackward(false)
```

<a id="sym-1091798"></a>

## FSequencer::FindClosestPlaybackSpeed

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10225 · function

```
int32 FSequencer::FindClosestPlaybackSpeed(float InPlaybackSpeed,bool bExactOnly) const
```

AST · строки 10225–10248

```
10227 Объявляет — TArray<float> PlaybackSpeeds = GetPlaybackSpeeds.Execute();
10229 Объявляет — int32 NewSpeedIndex = INDEX_NONE;
10230 Объявляет — float Delta = TNumericLimits<float>::Max();
10232 Цикл — for (int32 Idx = 0; Idx < PlaybackSpeeds.Num(); Idx++)
10234   Объявляет — float NewDelta = FMath::Abs(InPlaybackSpeed - PlaybackSpeeds[Idx]);
10235   Если (NewDelta < Delta)
10237     Записывает в Delta значение NewDelta
10238     Записывает в NewSpeedIndex значение Idx
10242 Если (bExactOnly && Delta > UE_KINDA_SMALL_NUMBER)
10244   Возвращает INDEX_NONE
10247 Возвращает NewSpeedIndex
```

<a id="sym-1091799"></a>

## FSequencer::SnapToClosestPlaybackSpeed

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10250 · function

```
void FSequencer::SnapToClosestPlaybackSpeed()
```

AST · строки 10250–10262

```
10252 Объявляет — float CurrentSpeed = GetPlaybackSpeed();
10253 Объявляет — int32 NewSpeedIndex = FindClosestPlaybackSpeed(CurrentSpeed);
10255 Если (NewSpeedIndex != INDEX_NONE)
10257   Объявляет — TArray<float> PlaybackSpeeds = GetPlaybackSpeeds.Execute();
10259   Записывает в CurrentSpeedIndex значение NewSpeedIndex
10260   Записывает в PlaybackSpeed значение PlaybackSpeeds[NewSpeedIndex]
```

<a id="sym-1091800"></a>

## FSequencer::Pause

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10264 · function

```
void FSequencer::Pause()
```

AST · строки 10264–10295

```
10266 Вызывает SetPlaybackStatus(EMovieScenePlayerStatus::Stopped)
10269 Если (Settings->GetForceWholeFrames())
10271   Объявляет — FQualifiedFrameTime LocalTime = GetUnwarpedLocalTime();
10272   Объявляет — FFrameRate FocusedDisplayRate = GetFocusedDisplayRate();
10275   Объявляет — TOptional<FFrameTime> RootPosition = RootToUnwarpedLocalTransform.Inverse().TryTransformTime( FFrameRate::Snap(LocalTime.Time, LocalTime.Rate, FocusedDisplayRate), CurrentTimeBreadcrumbs);
10278   Если (RootPosition)
10281     Объявляет — FFrameTime InputPosition = ConvertFrameTime(RootPosition.GetValue(), PlayPosition.GetOutputRate(), PlayPosition.GetInputRate());
10282     Вызывает EvaluateInternal(PlayPosition.PlayTo(InputPosition))
10285 Иначе
10288   Объявляет — FMovieSceneEvaluationRange Range = PlayPosition.GetLastRange().Get(PlayPosition.GetCurrentPositionAsRange());
10289   Вызывает EvaluateInternal(Range)
10292 Вызывает RestorePlaybackSpeedAfterPlay()
10294 Вызывает OnStopDelegate.Broadcast()
```

<a id="sym-1091801"></a>

## FSequencer::StepForward

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10297 · function

```
void FSequencer::StepForward()
```

Передаёт управление OnStepForward без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 10297–10300

```
10299 Вызывает OnStepForward()
```

<a id="sym-1091802"></a>

## FSequencer::StepBackward

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10303 · function

```
void FSequencer::StepBackward()
```

Передаёт управление OnStepBackward без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 10303–10306

```
10305 Вызывает OnStepBackward()
```

<a id="sym-1091803"></a>

## FSequencer::JumpForward

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10308 · function

```
void FSequencer::JumpForward()
```

AST · строки 10308–10311

```
10310 Вызывает OnStepForward(Settings->GetJumpFrameIncrement())
```

<a id="sym-1091804"></a>

## FSequencer::JumpBackward

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10313 · function

```
void FSequencer::JumpBackward()
```

AST · строки 10313–10316

```
10315 Вызывает OnStepBackward(Settings->GetJumpFrameIncrement())
```

<a id="sym-1091805"></a>

## FSequencer::StepToNextShot

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10318 · function

```
void FSequencer::StepToNextShot()
```

AST · строки 10318–10378

```
10320 Если (ActiveTemplateIDs.Num() < 2)
10322   Объявляет — UMovieSceneSequence* Sequence = GetFocusedMovieSceneSequence();
10323   Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
10325   Объявляет — UMovieSceneTrack* CinematicShotTrack = MovieScene->FindTrack(UMovieSceneCinematicShotTrack::StaticClass());
10326   Если (!CinematicShotTrack)
10328     Завершает вызов без значения
10331   Объявляет — UMovieSceneSection* TargetShotSection = MovieSceneHelpers::FindNextSection(CinematicShotTrack->GetAllSections(), GetLocalTime().Time.FloorToFrame());
10333   Если (TargetShotSection)
10335     Вызывает SetLocalTime(TargetShotSection->GetRange().GetLowerBoundValue(), ESnapTimeMode::STM_None)
10337   Завершает вызов без значения
10340 Объявляет — FMovieSceneSequenceID OuterSequenceID = ActiveTemplateIDs[ActiveTemplateIDs.Num() - 2];
10341 Объявляет — UMovieSceneSequence* Sequence = RootTemplateInstance.GetSequence(OuterSequenceID);
10343 Объявляет — FMovieSceneCompiledDataID DataID = CompiledDataManager->Compile(RootSequence.Get());
10344 Объявляет — const FMovieSceneSequenceHierarchy& Hierarchy = CompiledDataManager->GetHierarchyChecked(DataID);
10346 Объявляет — const FMovieSceneSubSequenceData* SubData = Hierarchy.FindSubData(GetFocusedTemplateID());
10347 Если (!SubData)
10349   Завершает вызов без значения
10352 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
10354 Объявляет — UMovieSceneTrack* CinematicShotTrack = MovieScene->FindTrack(UMovieSceneCinematicShotTrack::StaticClass());
10355 Если (!CinematicShotTrack)
10357   Завершает вызов без значения
10360 Объявляет — TOptional<FFrameTime> CurrentTime = SubData->OuterToInnerTransform.Inverse().TryTransformTime(SubSequenceRange.GetLowerBoundValue(), CurrentTimeBreadcrumbs);
10361 Если (!CurrentTime)
10363   Завершает вызов без значения
10366 Объявляет — UMovieSceneSubSection* NextShot = Cast<UMovieSceneSubSection>(MovieSceneHelpers::FindNextSection(CinematicShotTrack->GetAllSections(), CurrentTime->FloorToFrame()));
10367 Если (!NextShot)
10369   Завершает вызов без значения
10372 Вызывает SequencerWidget->PopBreadcrumb()
10374 Вызывает PopToSequenceInstance(ActiveTemplateIDs[ActiveTemplateIDs.Num()-2])
10375 Вызывает FocusSequenceInstance(*NextShot)
10377 Вызывает SetLocalTime(SubSequenceRange.GetLowerBoundValue(), ESnapTimeMode::STM_None)
```

<a id="sym-1091806"></a>

## FSequencer::StepToPreviousShot

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10381 · function

```
void FSequencer::StepToPreviousShot()
```

AST · строки 10381–10441

```
10383 Если (ActiveTemplateIDs.Num() < 2)
10385   Объявляет — UMovieSceneSequence* Sequence = GetFocusedMovieSceneSequence();
10386   Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
10388   Объявляет — UMovieSceneTrack* CinematicShotTrack = MovieScene->FindTrack(UMovieSceneCinematicShotTrack::StaticClass());
10389   Если (!CinematicShotTrack)
10391     Завершает вызов без значения
10394   Объявляет — UMovieSceneSection* TargetShotSection = MovieSceneHelpers::FindPreviousSection(CinematicShotTrack->GetAllSections(), GetLocalTime().Time.FloorToFrame());
10396   Если (TargetShotSection)
10398     Вызывает SetLocalTime(TargetShotSection->GetRange().GetLowerBoundValue(), ESnapTimeMode::STM_None)
10400   Завершает вызов без значения
10403 Объявляет — FMovieSceneSequenceID OuterSequenceID = ActiveTemplateIDs[ActiveTemplateIDs.Num() - 2];
10404 Объявляет — UMovieSceneSequence* Sequence = RootTemplateInstance.GetSequence(OuterSequenceID);
10406 Объявляет — FMovieSceneCompiledDataID DataID = CompiledDataManager->Compile(RootSequence.Get());
10407 Объявляет — const FMovieSceneSequenceHierarchy& Hierarchy = CompiledDataManager->GetHierarchyChecked(DataID);
10409 Объявляет — const FMovieSceneSubSequenceData* SubData = Hierarchy.FindSubData(GetFocusedTemplateID());
10410 Если (!SubData)
10412   Завершает вызов без значения
10415 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
10417 Объявляет — UMovieSceneTrack* CinematicShotTrack = MovieScene->FindTrack(UMovieSceneCinematicShotTrack::StaticClass());
10418 Если (!CinematicShotTrack)
10420   Завершает вызов без значения
10423 Объявляет — TOptional<FFrameTime> CurrentTime = SubData->OuterToInnerTransform.Inverse().TryTransformTime(SubSequenceRange.GetLowerBoundValue(), CurrentTimeBreadcrumbs);
10424 Если (!CurrentTime)
10426   Завершает вызов без значения
10429 Объявляет — UMovieSceneSubSection* PreviousShot = Cast<UMovieSceneSubSection>(MovieSceneHelpers::FindPreviousSection(CinematicShotTrack->GetAllSections(), CurrentTime->FloorToFrame()));
10430 Если (!PreviousShot)
10432   Завершает вызов без значения
10435 Вызывает SequencerWidget->PopBreadcrumb()
10437 Вызывает PopToSequenceInstance(ActiveTemplateIDs[ActiveTemplateIDs.Num()-2])
10438 Вызывает FocusSequenceInstance(*PreviousShot)
10440 Вызывает SetLocalTime(SubSequenceRange.GetLowerBoundValue(), ESnapTimeMode::STM_None)
```

<a id="sym-1091807"></a>

## FSequencer::NavigateForward

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10443 · function

```
FReply FSequencer::NavigateForward()
```

AST · строки 10443–10466

```
10445 Объявляет — TArray<FMovieSceneSequenceID> TemplateIDForwardStackCopy = TemplateIDForwardStack;
10446 Объявляет — TArray<FMovieSceneSequenceID> TemplateIDBackwardStackCopy = TemplateIDBackwardStack;
10448 Вызывает TemplateIDBackwardStackCopy.Push(ActiveTemplateIDs.Top())
10450 Объявляет — FMovieSceneSequenceID SequenceID = TemplateIDForwardStackCopy.Pop();
10451 Если (SequenceID == MovieSceneSequenceID::Root)
10453   Вызывает PopToSequenceInstance(SequenceID)
10455 Иначе
10455   Если (UMovieSceneSubSection* SubSection = FindSubSection(SequenceID))
10457     Вызывает FocusSequenceInstance(*SubSection)
10460 Записывает в TemplateIDForwardStack значение TemplateIDForwardStackCopy
10461 Записывает в TemplateIDBackwardStack значение TemplateIDBackwardStackCopy
10463 Вызывает SequencerWidget->UpdateBreadcrumbs()
10465 Возвращает FReply::Handled()
```

<a id="sym-1091808"></a>

## FSequencer::NavigateBackward

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10468 · function

```
FReply FSequencer::NavigateBackward()
```

AST · строки 10468–10490

```
10470 Объявляет — TArray<FMovieSceneSequenceID> TemplateIDForwardStackCopy = TemplateIDForwardStack;
10471 Объявляет — TArray<FMovieSceneSequenceID> TemplateIDBackwardStackCopy = TemplateIDBackwardStack;
10473 Вызывает TemplateIDForwardStackCopy.Push(ActiveTemplateIDs.Top())
10475 Объявляет — FMovieSceneSequenceID SequenceID = TemplateIDBackwardStackCopy.Pop();
10476 Если (SequenceID == MovieSceneSequenceID::Root)
10478   Вызывает PopToSequenceInstance(SequenceID)
10480 Иначе
10480   Если (UMovieSceneSubSection* SubSection = FindSubSection(SequenceID))
10482     Вызывает FocusSequenceInstance(*SubSection)
10485 Записывает в TemplateIDForwardStack значение TemplateIDForwardStackCopy
10486 Записывает в TemplateIDBackwardStack значение TemplateIDBackwardStackCopy
10488 Вызывает SequencerWidget->UpdateBreadcrumbs()
10489 Возвращает FReply::Handled()
```

<a id="sym-1091809"></a>

## FSequencer::CanNavigateForward

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10492 · function

```
bool FSequencer::CanNavigateForward() const
```

AST · строки 10492–10495

```
10494 Возвращает TemplateIDForwardStack.Num() > 0
```

<a id="sym-1091810"></a>

## FSequencer::CanNavigateBackward

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10497 · function

```
bool FSequencer::CanNavigateBackward() const
```

AST · строки 10497–10500

```
10499 Возвращает TemplateIDBackwardStack.Num() > 0
```

<a id="sym-1091811"></a>

## FSequencer::GetNavigateForwardTooltip

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10502 · function

```
FText FSequencer::GetNavigateForwardTooltip() const
```

AST · строки 10502–10524

```
10504 Если (TemplateIDForwardStack.Num() > 0)
10506   Объявляет — FMovieSceneSequenceID SequenceID = TemplateIDForwardStack.Last();
10508   Если (SequenceID == MovieSceneSequenceID::Root)
10510     Если (GetRootMovieSceneSequence())
10512       Возвращает FText::Format(LOCTEXT("NavigateForwardTooltipFmt", "Forward to {0}"), GetRootMovieSceneSequence()->GetDisplayName())
10515   Иначе
10515     Если (UMovieSceneSubSection* SubSection = FindSubSection(SequenceID))
10517       Если (SubSection->GetSequence())
10519         Возвращает FText::Format(LOCTEXT("NavigateForwardTooltipFmt", "Forward to {0}"), SubSection->GetSequence()->GetDisplayName())
10523 Возвращает FText::GetEmpty()
```

<a id="sym-1091812"></a>

## FSequencer::GetNavigateBackwardTooltip

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10526 · function

```
FText FSequencer::GetNavigateBackwardTooltip() const
```

AST · строки 10526–10548

```
10528 Если (TemplateIDBackwardStack.Num() > 0)
10530   Объявляет — FMovieSceneSequenceID SequenceID = TemplateIDBackwardStack.Last();
10532   Если (SequenceID == MovieSceneSequenceID::Root)
10534     Если (GetRootMovieSceneSequence())
10536       Возвращает FText::Format( LOCTEXT("NavigateBackwardTooltipFmt", "Back to {0}"), GetRootMovieSceneSequence()->GetDisplayName())
10539   Иначе
10539     Если (UMovieSceneSubSection* SubSection = FindSubSection(SequenceID))
10541       Если (SubSection->GetSequence())
10543         Возвращает FText::Format(LOCTEXT("NavigateBackwardTooltipFmt", "Back to {0}"), SubSection->GetSequence()->GetDisplayName())
10547 Возвращает FText::GetEmpty()
```

<a id="sym-1091813"></a>

## FSequencer::SortAllNodesAndDescendants

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10550 · function

```
void FSequencer::SortAllNodesAndDescendants()
```

AST · строки 10550–10555

```
10552 Объявляет — FScopedTransaction SortAllNodesTransaction(NSLOCTEXT("Sequencer", "SortAllNodes_Transaction", "Sort Tracks"));
10553 Вызывает NodeTree->ClearCustomSortOrders()
10554 Вызывает NodeTree->SortAllNodesAndDescendants()
```

<a id="sym-1091814"></a>

## FSequencer::ToggleExpandCollapseNodes

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10557 · function

```
void FSequencer::ToggleExpandCollapseNodes()
```

AST · строки 10557–10561

```
10559 Объявляет — using namespace UE::Sequencer;
10560 Вызывает SequencerWidget->GetTreeView()->ToggleExpandCollapseNodes(ETreeRecursion::NonRecursive)
```

<a id="sym-1091815"></a>

## FSequencer::ToggleExpandCollapseNodesAndDescendants

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10564 · function

```
void FSequencer::ToggleExpandCollapseNodesAndDescendants()
```

AST · строки 10564–10568

```
10566 Объявляет — using namespace UE::Sequencer;
10567 Вызывает SequencerWidget->GetTreeView()->ToggleExpandCollapseNodes(ETreeRecursion::Recursive)
```

<a id="sym-1091816"></a>

## FSequencer::ExpandAllNodes

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10570 · function

```
void FSequencer::ExpandAllNodes()
```

AST · строки 10570–10576

```
10572 Объявляет — using namespace UE::Sequencer;
10573 Объявляет — const bool bExpandAll = true;
10574 Объявляет — const bool bCollapseAll = false;
10575 Вызывает SequencerWidget->GetTreeView()->ToggleExpandCollapseNodes(ETreeRecursion::Recursive, bExpandAll, bCollapseAll)
```

<a id="sym-1091817"></a>

## FSequencer::CollapseAllNodes

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10578 · function

```
void FSequencer::CollapseAllNodes()
```

AST · строки 10578–10584

```
10580 Объявляет — using namespace UE::Sequencer;
10581 Объявляет — const bool bExpandAll = false;
10582 Объявляет — const bool bCollapseAll = true;
10583 Вызывает SequencerWidget->GetTreeView()->ToggleExpandCollapseNodes(ETreeRecursion::Recursive, bExpandAll, bCollapseAll)
```

<a id="sym-1091818"></a>

## FSequencer::AddSelectedActors

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10586 · function

```
void FSequencer::AddSelectedActors()
```

AST · строки 10586–10600

```
10588 Объявляет — USelection* ActorSelection = GEditor->GetSelectedActors();
10589 Объявляет — TArray<TWeakObjectPtr<AActor> > SelectedActors;
10590 Цикл — for (FSelectionIterator Iter(*ActorSelection); Iter; ++Iter)
10592   Объявляет — AActor* Actor = Cast<AActor>(*Iter);
10593   Если (Actor)
10595     Вызывает SelectedActors.Add(Actor)
10599 Вызывает AddActors(SelectedActors)
```

<a id="sym-1091819"></a>

## FSequencer::SetKey

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10602 · function

```
void FSequencer::SetKey()
```

AST · строки 10602–10621

```
10604 Объявляет — const TSharedPtr<UE::Sequencer::SimpleView::FSimpleViewTimeline> Timeline = GetSimpleViewTimeline();
10605 Если (Timeline.IsValid() && Timeline->IsInSimpleView())
10607   Вызывает Timeline->ExecuteSetKeyCommand()
10608   Завершает вызов без значения
10611 Если (ViewModel->GetSelection()->Outliner.Num() > 0)
10613   Объявляет — using namespace UE::Sequencer;
10615   Объявляет — FScopedTransaction SetKeyTransaction( NSLOCTEXT("Sequencer", "SetKey_Transaction", "Set Key") );
10617   Объявляет — const FFrameNumber KeyTime = GetLocalTime().Time.FrameNumber;
10619   Вызывает FAddKeyOperation::FromNodes(ViewModel->GetSelection()->Outliner.GetSelected()).Commit(KeyTime, *this)
```

<a id="sym-1091820"></a>

## FSequencer::CanSetKeyTime

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10624 · function

```
bool FSequencer::CanSetKeyTime() const
```

AST · строки 10624–10627

```
10626 Возвращает ViewModel->GetSelection()->KeySelection.Num() > 0
```

<a id="sym-1091821"></a>

## FSequencer::SetKeyTime

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10630 · function

```
void FSequencer::SetKeyTime()
```

AST · строки 10630–10651

```
10632 Объявляет — using namespace UE::Sequencer;
10634 Объявляет — FFrameNumber KeyTime = 0;
10636 Объявляет — const FKeySelection& KeySelection = ViewModel->GetSelection()->KeySelection;
10637 Перебор — for (FKeyHandle Key : KeySelection)
10639   Объявляет — TSharedPtr<FChannelModel> Channel = KeySelection.GetModelForKey(Key);
10640   Если (Channel)
10642     Записывает в KeyTime значение Channel->GetKeyArea()->GetKeyTime(Key)
10643     Выходит из ближайшего цикла или switch — break;
10648 Вызывает GenericTextEntryModeless(NSLOCTEXT("Sequencer.Popups", "SetKeyTimePopup", "New Time"), FText::FromString(GetNumericTypeInterface()->ToString(KeyTime.Value)), FOnTextCommitted::CreateSP(this, &FSequencer::OnSetKeyTimeTextCommitted) )
```

<a id="sym-1091822"></a>

## FSequencer::OnSetKeyTimeTextCommitted

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10654 · function

```
void FSequencer::OnSetKeyTimeTextCommitted(const FText & InText,ETextCommit::Type CommitInfo)
```

AST · строки 10654–10692

```
10656 Объявляет — using namespace UE::Sequencer;
10658 Объявляет — bool bAnythingChanged = false;
10660 Вызывает CloseEntryPopupMenu()
10661 Если (CommitInfo == ETextCommit::OnEnter)
10663   Объявляет — TOptional<double> NewFrameTime = GetNumericTypeInterface()->FromString(InText.ToString(), 0);
10664   Если (!NewFrameTime.IsSet())
10665     Завершает вызов без значения
10667   Объявляет — FFrameNumber NewFrame = FFrameNumber((int32)NewFrameTime.GetValue());
10669   Объявляет — FScopedTransaction SetKeyTimeTransaction(NSLOCTEXT("Sequencer", "SetKeyTime_Transaction", "Set Key Time"));
10670   Объявляет — const FKeySelection& KeySelection = ViewModel->GetSelection()->KeySelection;
10671   Перебор — for (FKeyHandle Key : KeySelection)
10673     Объявляет — TSharedPtr<FChannelModel> Channel = KeySelection.GetModelForKey(Key);
10674     Объявляет — UMovieSceneSection* Section = Channel ? Channel->GetSection() : nullptr;
10675     Если (Channel && Section)
10677       Если (Section->TryModify())
10679         Вызывает Channel->GetKeyArea()->SetKeyTime(Key, NewFrame)
10680         Записывает в bAnythingChanged значение true
10682         Вызывает Section->ExpandToFrame(NewFrame)
10688 Если (bAnythingChanged)
10690   Вызывает NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
```

<a id="sym-1091823"></a>

## FSequencer::CanRekey

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10695 · function

```
bool FSequencer::CanRekey() const
```

AST · строки 10695–10698

```
10697 Возвращает ViewModel->GetSelection()->KeySelection.Num() > 0
```

<a id="sym-1091824"></a>

## FSequencer::Rekey

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10701 · function

```
void FSequencer::Rekey()
```

AST · строки 10701–10733

```
10703 Объявляет — using namespace UE::Sequencer;
10705 Объявляет — bool bAnythingChanged = false;
10707 Объявляет — FQualifiedFrameTime CurrentTime = GetLocalTime();
10709 Объявляет — FScopedTransaction RekeyTransaction(NSLOCTEXT("Sequencer", "Rekey_Transaction", "Rekey"));
10710 Объявляет — const FKeySelection& KeySelection = ViewModel->GetSelection()->KeySelection;
10712 Перебор — for (FKeyHandle Key : KeySelection)
10714   Объявляет — TSharedPtr<FChannelModel> Channel = KeySelection.GetModelForKey(Key);
10715   Объявляет — UMovieSceneSection* Section = Channel ? Channel->GetSection() : nullptr;
10717   Если (Channel && Section)
10719     Если (Section->TryModify())
10721       Вызывает Channel->GetKeyArea()->SetKeyTime(Key, CurrentTime.Time.FrameNumber)
10722       Записывает в bAnythingChanged значение true
10724       Вызывает Section->ExpandToFrame(CurrentTime.Time.FrameNumber)
10729 Если (bAnythingChanged)
10731   Вызывает NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
```

<a id="sym-1091825"></a>

## FSequencer::GetVerticalFrames

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10735 · function

```
TSet<FFrameNumber> FSequencer::GetVerticalFrames() const
```

AST · строки 10735–10780

```
10737 Объявляет — TSet<FFrameNumber> VerticalFrames;
10739 Объявляет — auto AddVerticalFrames = [](auto &InVerticalFrames, auto InTrack) { for (UMovieSceneSection* Section : InTrack->GetAllSections()) { if (Section->GetRange().HasLowerBound()) { InVerticalFrames.Add(Section->GetRange().GetLowerBoundValue()); } if (Section->GetRange().HasUpperBound()) { InVerticalFrames.Add(Section->GetRange().GetUpperBoundValue()); } } };
10755 Объявляет — UMovieSceneSequence* FocusedMovieSequence = GetFocusedMovieSceneSequence();
10756 Если (FocusedMovieSequence != nullptr)
10758   Объявляет — UMovieScene* FocusedMovieScene = FocusedMovieSequence->GetMovieScene();
10759   Если (FocusedMovieScene != nullptr)
10761     Перебор — for (UMovieSceneTrack* Track : FocusedMovieScene->GetTracks())
10763       Если (Track && Track->DisplayOptions.bShowVerticalFrames)
10765         Вызывает AddVerticalFrames(VerticalFrames, Track)
10769     Если (UMovieSceneTrack* CameraCutTrack = FocusedMovieScene->GetCameraCutTrack())
10771       Если (CameraCutTrack->DisplayOptions.bShowVerticalFrames)
10773         Вызывает AddVerticalFrames(VerticalFrames, CameraCutTrack)
10779 Возвращает VerticalFrames
```

<a id="sym-1091826"></a>

## FSequencer::GetVerticalFrames::__anon4dfadc5b2602

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10740 · function

```
FSequencer::GetVerticalFrames::__anon4dfadc5b2602(auto &InVerticalFrames, auto InTrack)
```

Лямбда AST · строки 10740–10753

```
10739 Захват лямбды — []
10741 Перебор — for (UMovieSceneSection* Section : InTrack->GetAllSections())
10743   Если (Section->GetRange().HasLowerBound())
10745     Вызывает InVerticalFrames.Add(Section->GetRange().GetLowerBoundValue())
10748   Если (Section->GetRange().HasUpperBound())
10750     Вызывает InVerticalFrames.Add(Section->GetRange().GetUpperBoundValue())
```

<a id="sym-1091827"></a>

## FSequencer::GetMarkedFrames

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10782 · function

```
TArray<FMovieSceneMarkedFrame> FSequencer::GetMarkedFrames() const
```

AST · строки 10782–10795

```
10784 Объявляет — UMovieSceneSequence* FocusedMovieSequence = GetFocusedMovieSceneSequence();
10785 Если (FocusedMovieSequence != nullptr)
10787   Объявляет — UMovieScene* FocusedMovieScene = FocusedMovieSequence->GetMovieScene();
10788   Если (FocusedMovieScene != nullptr)
10790     Возвращает FocusedMovieScene->GetMarkedFrames()
10794 Возвращает TArray<FMovieSceneMarkedFrame>()
```

<a id="sym-1091828"></a>

## FSequencer::GetGlobalMarkedFrames

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10797 · function

```
TArray<FMovieSceneMarkedFrame> FSequencer::GetGlobalMarkedFrames() const
```

AST · строки 10797–10800

```
10799 Возвращает GlobalMarkedFramesCache
```

<a id="sym-1091829"></a>

## FSequencer::UpdateGlobalMarkedFramesCache

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10802 · function

```
void FSequencer::UpdateGlobalMarkedFramesCache()
```

AST · строки 10802–10807

```
10804 Вызывает GlobalMarkedFramesCache.Empty()
10805 Вызывает FSequencerMarkedFrameHelper::FindGlobalMarkedFrames(*this, GlobalMarkedFramesCache)
10806 Записывает в bGlobalMarkedFramesCached значение true
```

<a id="sym-1091830"></a>

## FSequencer::ToggleShowMarkedFramesGlobally

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10809 · function

```
void FSequencer::ToggleShowMarkedFramesGlobally()
```

AST · строки 10809–10833

```
10811 Объявляет — UMovieSceneSequence* FocusedMovieSequence = GetFocusedMovieSceneSequence();
10812 Если (!FocusedMovieSequence)
10814   Завершает вызов без значения
10817 Объявляет — UMovieScene* FocusedMovieScene = FocusedMovieSequence->GetMovieScene();
10818 Если (!FocusedMovieScene)
10820   Завершает вызов без значения
10823 Если (FocusedMovieScene->IsReadOnly())
10825   Вызывает FSequencerUtilities::ShowReadOnlyError()
10826   Завершает вызов без значения
10829 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ToggleShowMarkedFramesGlobally", "Toggle Show Marked Frames Globally"));
10830 Вызывает FocusedMovieScene->Modify()
10831 Вызывает FocusedMovieScene->ToggleGloballyShowMarkedFrames()
10832 Вызывает InvalidateGlobalMarkedFramesCache()
```

<a id="sym-1091831"></a>

## FSequencer::ClearGlobalMarkedFrames

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10835 · function

```
void FSequencer::ClearGlobalMarkedFrames()
```

AST · строки 10835–10840

```
10837 Вызывает FSequencerMarkedFrameHelper::ClearGlobalMarkedFrames(*this)
10839 Записывает в bGlobalMarkedFramesCached значение false
```

<a id="sym-1091832"></a>

## FSequencer::ToggleMarkAtPlayPosition

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10842 · function

```
void FSequencer::ToggleMarkAtPlayPosition()
```

AST · строки 10842–10884

```
10844 Объявляет — UMovieSceneSequence* FocusedMovieSequence = GetFocusedMovieSceneSequence();
10845 Если (!FocusedMovieSequence)
10847   Завершает вызов без значения
10850 Объявляет — UMovieScene* FocusedMovieScene = FocusedMovieSequence->GetMovieScene();
10851 Если (!FocusedMovieScene)
10853   Завершает вызов без значения
10856 Если (FocusedMovieScene->IsReadOnly())
10858   Вызывает FSequencerUtilities::ShowReadOnlyError()
10859   Завершает вызов без значения
10862 Объявляет — FFrameNumber TickFrameNumber = GetLocalTime().Time.FloorToFrame();
10863 Объявляет — int32 MarkedFrameIndex = FocusedMovieScene->FindMarkedFrameByFrameNumber(TickFrameNumber);
10864 Если (MarkedFrameIndex != INDEX_NONE)
10866   Объявляет — FScopedTransaction DeleteMarkedFrameTransaction(LOCTEXT("DeleteMarkedFrames_Transaction", "Delete Marked Frame"));
10868   Вызывает FocusedMovieScene->Modify()
10869   Вызывает FocusedMovieScene->DeleteMarkedFrame(MarkedFrameIndex)
10871   Вызывает NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
10873 Иначе
10875   Объявляет — FScopedTransaction AddMarkedFrameTransaction(LOCTEXT("AddMarkedFrame_Transaction", "Add Marked Frame"));
10877   Вызывает FocusedMovieScene->Modify()
10878   Вызывает FocusedMovieScene->AddMarkedFrame(FMovieSceneMarkedFrame(TickFrameNumber))
10880   Вызывает NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
10883 Вызывает ViewModel->GetSelection()->MarkedFrames.Empty()
```

<a id="sym-1091833"></a>

## FSequencer::SetMarkedFrame

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10886 · function

```
void FSequencer::SetMarkedFrame(int32 InMarkIndex,FFrameNumber InFrameNumber)
```

AST · строки 10886–10908

```
10888 Объявляет — UMovieSceneSequence* FocusedMovieSequence = GetFocusedMovieSceneSequence();
10889 Если (!FocusedMovieSequence)
10891   Завершает вызов без значения
10894 Объявляет — UMovieScene* FocusedMovieScene = FocusedMovieSequence->GetMovieScene();
10895 Если (!FocusedMovieScene)
10897   Завершает вызов без значения
10900 Если (FocusedMovieScene->IsReadOnly())
10902   Вызывает FSequencerUtilities::ShowReadOnlyError()
10903   Завершает вызов без значения
10906 Вызывает FocusedMovieScene->Modify()
10907 Вызывает FocusedMovieScene->SetMarkedFrame(InMarkIndex, InFrameNumber)
```

<a id="sym-1091834"></a>

## FSequencer::AddMarkedFrame

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10910 · function

```
void FSequencer::AddMarkedFrame(FFrameNumber FrameNumber)
```

AST · строки 10910–10936

```
10912 Объявляет — UMovieSceneSequence* FocusedMovieSequence = GetFocusedMovieSceneSequence();
10913 Если (!FocusedMovieSequence)
10915   Завершает вызов без значения
10918 Объявляет — UMovieScene* FocusedMovieScene = FocusedMovieSequence->GetMovieScene();
10919 Если (!FocusedMovieScene)
10921   Завершает вызов без значения
10924 Если (FocusedMovieScene->IsReadOnly())
10926   Вызывает FSequencerUtilities::ShowReadOnlyError()
10927   Завершает вызов без значения
10930 Объявляет — FScopedTransaction AddMarkedFrameTransaction(LOCTEXT("AddMarkedFrame_Transaction", "Add Marked Frame"));
10932 Вызывает FocusedMovieScene->Modify()
10933 Вызывает FocusedMovieScene->AddMarkedFrame(FMovieSceneMarkedFrame(FrameNumber))
10935 Вызывает NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
```

<a id="sym-1091835"></a>

## FSequencer::DeleteAllMarkedFrames

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10938 · function

```
void FSequencer::DeleteAllMarkedFrames()
```

AST · строки 10938–10966

```
10940 Объявляет — UMovieSceneSequence* FocusedMovieSequence = GetFocusedMovieSceneSequence();
10941 Если (!FocusedMovieSequence)
10943   Завершает вызов без значения
10946 Объявляет — UMovieScene* FocusedMovieScene = FocusedMovieSequence->GetMovieScene();
10947 Если (!FocusedMovieScene)
10949   Завершает вызов без значения
10952 Если (FocusedMovieScene->IsReadOnly())
10954   Вызывает FSequencerUtilities::ShowReadOnlyError()
10955   Завершает вызов без значения
10958 Объявляет — FScopedTransaction DeleteAllMarkedFramesTransaction(LOCTEXT("DeleteAllMarkedFrames_Transaction", "Delete All Marked Frames"));
10960 Вызывает FocusedMovieScene->Modify()
10961 Вызывает FocusedMovieScene->DeleteMarkedFrames()
10963 Вызывает ViewModel->GetSelection()->MarkedFrames.Empty()
10965 Вызывает NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
```

<a id="sym-1091836"></a>

## FSequencer::StepToNextMark

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 10968 · function

```
void FSequencer::StepToNextMark()
```

AST · строки 10968–11012

```
10970 Объявляет — UMovieSceneSequence* FocusedMovieSequence = GetFocusedMovieSceneSequence();
10971 Если (!FocusedMovieSequence)
10973   Завершает вызов без значения
10976 Объявляет — UMovieScene* FocusedMovieScene = FocusedMovieSequence->GetMovieScene();
10977 Если (!FocusedMovieScene)
10979   Завершает вызов без значения
10982 Объявляет — FFrameNumber CurrentTime = GetLocalTime().Time.RoundToFrame();
10983 Объявляет — TOptional<FFrameNumber> NearestTime;
10985 Объявляет — const bool bForwards = true;
10986 Объявляет — int32 MarkedIndex = FocusedMovieScene->FindNextMarkedFrame(CurrentTime, bForwards);
10987 Если (MarkedIndex != INDEX_NONE)
10989   Записывает в NearestTime значение FocusedMovieScene->GetMarkedFrames()[MarkedIndex].FrameNumber.Value
10992 Объявляет — TArray<FMovieSceneMarkedFrame> GlobalMarkedFrames = GetGlobalMarkedFrames();
10993 Перебор — for (const FMovieSceneMarkedFrame& GlobalMarkedFrame : GlobalMarkedFrames)
10995   Если (GlobalMarkedFrame.FrameNumber > CurrentTime)
10997     Если (!NearestTime.IsSet())
10999       Записывает в NearestTime значение GlobalMarkedFrame.FrameNumber
11001     Иначе
11001       Если (FMath::Abs(GlobalMarkedFrame.FrameNumber - CurrentTime) < FMath::Abs(NearestTime.GetValue() - CurrentTime))
11003         Записывает в NearestTime значение GlobalMarkedFrame.FrameNumber
11008 Если (NearestTime.IsSet())
11010   Вызывает SetLocalTimeDirectly(NearestTime.GetValue())
```

<a id="sym-1091837"></a>

## FSequencer::StepToPreviousMark

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11014 · function

```
void FSequencer::StepToPreviousMark()
```

AST · строки 11014–11058

```
11016 Объявляет — UMovieSceneSequence* FocusedMovieSequence = GetFocusedMovieSceneSequence();
11017 Если (!FocusedMovieSequence)
11019   Завершает вызов без значения
11022 Объявляет — UMovieScene* FocusedMovieScene = FocusedMovieSequence->GetMovieScene();
11023 Если (!FocusedMovieScene)
11025   Завершает вызов без значения
11028 Объявляет — FFrameNumber CurrentTime = GetLocalTime().Time.FloorToFrame();
11029 Объявляет — TOptional<FFrameNumber> NearestTime;
11031 Объявляет — const bool bForwards = false;
11032 Объявляет — int32 MarkedIndex = FocusedMovieScene->FindNextMarkedFrame(CurrentTime, bForwards);
11033 Если (MarkedIndex != INDEX_NONE)
11035   Записывает в NearestTime значение FocusedMovieScene->GetMarkedFrames()[MarkedIndex].FrameNumber.Value
11038 Объявляет — TArray<FMovieSceneMarkedFrame> GlobalMarkedFrames = GetGlobalMarkedFrames();
11039 Перебор — for (const FMovieSceneMarkedFrame& GlobalMarkedFrame : GlobalMarkedFrames)
11041   Если (GlobalMarkedFrame.FrameNumber < CurrentTime)
11043     Если (!NearestTime.IsSet())
11045       Записывает в NearestTime значение GlobalMarkedFrame.FrameNumber
11047     Иначе
11047       Если (FMath::Abs(GlobalMarkedFrame.FrameNumber - CurrentTime) < FMath::Abs(NearestTime.GetValue() - CurrentTime))
11049         Записывает в NearestTime значение GlobalMarkedFrame.FrameNumber
11054 Если (NearestTime.IsSet())
11056   Вызывает SetLocalTimeDirectly(NearestTime.GetValue())
```

<a id="sym-1091838"></a>

## FSequencer::AreMarkedFramesLocked

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11060 · function

```
bool FSequencer::AreMarkedFramesLocked() const
```

AST · строки 11060–11081

```
11062 Если (IsReadOnly())
11064   Возвращает true
11067 Объявляет — UMovieSceneSequence* FocusedMovieSceneSequence = GetFocusedMovieSceneSequence();
11068 Если (FocusedMovieSceneSequence != nullptr)
11070   Объявляет — UMovieScene* MovieScene = FocusedMovieSceneSequence->GetMovieScene();
11072   Если (MovieScene->IsReadOnly())
11074     Возвращает true
11077   Возвращает MovieScene->AreMarkedFramesLocked()
11080 Возвращает false
```

<a id="sym-1091839"></a>

## FSequencer::ToggleMarkedFramesLocked

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11083 · function

```
void FSequencer::ToggleMarkedFramesLocked()
```

AST · строки 11083–11100

```
11085 Объявляет — UMovieSceneSequence* FocusedMovieSceneSequence = GetFocusedMovieSceneSequence();
11086 Если ( FocusedMovieSceneSequence != nullptr )
11088   Объявляет — UMovieScene* MovieScene = FocusedMovieSceneSequence->GetMovieScene();
11090   Если (MovieScene->IsReadOnly())
11092     Вызывает FSequencerUtilities::ShowReadOnlyError()
11093     Завершает вызов без значения
11096   Объявляет — FScopedTransaction ToggleMarkedFramesLockTransaction( NSLOCTEXT( "Sequencer", "ToggleMarkedFramesLocked", "Toggle marked frames lock" ) );
11097   Вызывает MovieScene->Modify()
11098   Вызывает MovieScene->SetMarkedFramesLocked( !MovieScene->AreMarkedFramesLocked() )
```

<a id="sym-1091840"></a>

## GatherTracksAndObjectsToCopy

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11102 · function

```
void GatherTracksAndObjectsToCopy(TSharedRef<UE::Sequencer::FViewModel> Node,TArray<TSharedPtr<UE::Sequencer::FViewModel>> & TracksToCopy,TArray<TSharedPtr<UE::Sequencer::FObjectBindingModel>> & ObjectsToCopy,TArray<UMovieSceneFolder * > & FoldersToCopy,TArray<UObject * > & DecorationsToCopy)
```

AST · строки 11102–11139

```
11104 Объявляет — using namespace UE::Sequencer;
11107 Если (FDecorationOutlinerModel* DecoNode = Node->CastThis<FDecorationOutlinerModel>())
11109   Если (UObject* Decoration = DecoNode->GetDecoration())
11111     Вызывает DecorationsToCopy.AddUnique(Decoration)
11114 Иначе
11114   Если (ITrackExtension* TrackNode = Node->CastThis<ITrackExtension>())
11116     Если (!TracksToCopy.Contains(Node))
11118       Вызывает TracksToCopy.Add(Node)
11121   Иначе
11121     Если (ITrackRowExtension* TrackRowNode = Node->CastThis<ITrackRowExtension>())
11123       Если (!TracksToCopy.Contains(Node))
11125         Вызывает TracksToCopy.Add(Node)
11128     Иначе
11128       Если (TSharedPtr<FObjectBindingModel> ObjectNode = Node->CastThisShared<FObjectBindingModel>())
11130         Если (!ObjectsToCopy.Contains(ObjectNode))
11132           Вызывает ObjectsToCopy.Add(ObjectNode)
11135       Иначе
11135         Если (FFolderModel* FolderNode = Node->CastThis<FFolderModel>())
11137           Вызывает FoldersToCopy.Add(FolderNode->GetFolder())
```

<a id="sym-1091841"></a>

## FSequencer::CopySelection

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11141 · function

```
void FSequencer::CopySelection()
```

AST · строки 11141–11208

```
11143 Объявляет — using namespace UE::Sequencer;
11145 Если (ViewModel->GetSelection()->KeySelection.Num() != 0)
11147   Вызывает CopySelectedKeys()
11149 Иначе
11149   Если (ViewModel->GetSelection()->GetSelectedSections().Num() != 0)
11151     Вызывает CopySelectedSections()
11153   Иначе
11155     Объявляет — TArray<TSharedPtr<FViewModel>> TracksToCopy;
11156     Объявляет — TArray<TSharedPtr<FObjectBindingModel>> ObjectsToCopy;
11157     Объявляет — TArray<UMovieSceneFolder*> FoldersToCopy;
11158     Объявляет — TArray<UObject*> DecorationsToCopy;
11160     Перебор — for (FViewModelPtr Node : ViewModel->GetSelection()->Outliner)
11162       Вызывает GatherTracksAndObjectsToCopy(Node.AsModel().ToSharedRef(), TracksToCopy, ObjectsToCopy, FoldersToCopy, DecorationsToCopy)
11166     Если (GClipboardStack.Num() == 0)
11168       Объявляет — TSharedRef<FMovieSceneClipboard> NullClipboard = MakeShareable(new FMovieSceneClipboard());
11169       Вызывает GClipboardStack.Push(NullClipboard)
11172     Объявляет — FString ObjectsExportedText;
11173     Объявляет — FString TracksExportedText;
11174     Объявляет — FString TracksInFoldersExportedText;
11175     Объявляет — FString FoldersExportedText;
11176     Объявляет — FString DecorationsExportedText;
11178     Если (ObjectsToCopy.Num())
11180       Вызывает CopySelectedObjects(ObjectsToCopy, FoldersToCopy, ObjectsExportedText)
11183     Если (TracksToCopy.Num())
11185       Вызывает CopySelectedTracks(TracksToCopy, FoldersToCopy, TracksExportedText)
11188     Если (FoldersToCopy.Num())
11190       Вызывает CopySelectedFolders(FoldersToCopy, FoldersExportedText, ObjectsExportedText, TracksInFoldersExportedText)
11193     Если (DecorationsToCopy.Num())
11195       Вызывает FSequencerUtilities::CopyDecorations(DecorationsToCopy, DecorationsExportedText)
11196       Вызывает GClipboardStack.Empty()
11199     Объявляет — FString ExportedText;
11200     Обновляет ExportedText операцией += с ObjectsExportedText
11201     Обновляет ExportedText операцией += с TracksExportedText
11202     Обновляет ExportedText операцией += с FoldersExportedText
11203     Обновляет ExportedText операцией += с TracksInFoldersExportedText
11204     Обновляет ExportedText операцией += с DecorationsExportedText
11206     Вызывает FPlatformApplicationMisc::ClipboardCopy(*ExportedText)
```

<a id="sym-1091842"></a>

## FSequencer::CutSelection

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11210 · function

```
void FSequencer::CutSelection()
```

AST · строки 11210–11226

```
11212 Если (ViewModel->GetSelection()->KeySelection.Num() != 0)
11214   Вызывает CutSelectedKeys()
11216 Иначе
11216   Если (ViewModel->GetSelection()->GetSelectedSections().Num() != 0)
11218     Вызывает CutSelectedSections()
11220   Иначе
11222     Объявляет — FScopedTransaction CutSelectionTransaction(LOCTEXT("CutSelection_Transaction", "Cut Selection"));
11223     Вызывает CopySelection()
11224     Вызывает DeleteSelectedItems()
```

<a id="sym-1091843"></a>

## FSequencer::DuplicateSelection

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11228 · function

```
void FSequencer::DuplicateSelection()
```

AST · строки 11228–11290

```
11230 Объявляет — using namespace UE::Sequencer;
11232 Объявляет — FScopedTransaction DuplicateSelectionTransaction(LOCTEXT("DuplicateSelection_Transaction", "Duplicate Selection"));
11234 Объявляет — const bool bClearSelection = true;
11236 Объявляет — const FKeySelection& KeySelection = ViewModel->GetSelection()->KeySelection;
11238 Если (KeySelection.Num() != 0)
11240   Вызывает CopySelection()
11241   Вызывает DoPaste(bClearSelection)
11246   Объявляет — FFrameNumber FrameOffset = FFrameNumber((int32)GetDisplayRateDeltaFrameCount());
11247   Объявляет — TSet<UMovieSceneSection*> ModifiedSections;
11248   Объявляет — FKeySelection NewSelection;
11249   Перебор — for (FKeyHandle KeyHandle : ViewModel->GetSelection()->KeySelection)
11251     Объявляет — TSharedPtr<FChannelModel> Channel = KeySelection.GetModelForKey(KeyHandle);
11252     Если (Channel)
11254       Объявляет — TSharedPtr<IKeyArea> KeyArea = Channel->GetKeyArea();
11255       Объявляет — UMovieSceneSection* Section = KeyArea->GetOwningSection();
11257       Объявляет — bool bModified = ModifiedSections.Contains(Section);
11258       Если (!bModified)
11260         Записывает в bModified значение Section->TryModify()
11263       Если (bModified)
11265         Вызывает ModifiedSections.Add(Section)
11267         Объявляет — FKeyHandle NewKeyHandle = KeyArea->DuplicateKey(KeyHandle);
11268         Вызывает KeyArea->SetKeyTime(NewKeyHandle, KeyArea->GetKeyTime(KeyHandle) + FrameOffset)
11270         Вызывает NewSelection.Select(Channel, NewKeyHandle)
11275   Вызывает ViewModel->GetSelection()->KeySelection.ReplaceWith(MoveTemp(NewSelection))
11276   Вызывает NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
11278 Иначе
11278   Если (ViewModel->GetSelection()->GetSelectedSections().Num() != 0)
11280     Вызывает CopySelection()
11281     Вызывает DoPaste(bClearSelection)
11283   Иначе
11285     Вызывает CopySelection()
11286     Вызывает DoPaste(bClearSelection)
11288     Вызывает SynchronizeSequencerSelectionWithExternalSelection()
```

<a id="sym-1091844"></a>

## FSequencer::CopySelectedKeys

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11292 · function

```
void FSequencer::CopySelectedKeys()
```

AST · строки 11292–11332

```
11294 Объявляет — using namespace UE::Sequencer;
11296 Объявляет — FMovieSceneClipboardBuilder Builder;
11299 Объявляет — TMap<TSharedPtr<FChannelModel>, TArray<FKeyHandle>> KeyAreaMap;
11300 Перебор — for (FKeyHandle Key : ViewModel->GetSelection()->KeySelection)
11302   Объявляет — TSharedPtr<FChannelModel> Channel = ViewModel->GetSelection()->KeySelection.GetModelForKey(Key);
11303   Если (Channel)
11305     Вызывает KeyAreaMap.FindOrAdd(Channel).Add(Key)
11310 Перебор — for (const TPair<TSharedPtr<FChannelModel>, TArray<FKeyHandle>>& Pair : KeyAreaMap)
11312   Вызывает Pair.Key->GetKeyArea()->CopyKeys(Builder, Pair.Value)
11315 Объявляет — TSharedRef<FMovieSceneClipboard> Clipboard = MakeShareable( new FMovieSceneClipboard(Builder.Commit(TOptional<FFrameNumber>())) );
11317 Записывает в Clipboard->GetEnvironment().TickResolution значение GetFocusedTickResolution()
11318 Записывает в Clipboard->GetEnvironment().TimeTransform значение GetFocusedMovieSceneSequenceTransform().LinearTransform
11320 Если (Clipboard->GetKeyTrackGroups().Num())
11322   Вызывает GClipboardStack.Push(Clipboard)
11324   Если (GClipboardStack.Num() > 10)
11326     Вызывает GClipboardStack.RemoveAt(0, 1)
11331 Вызывает FPlatformApplicationMisc::ClipboardCopy(TEXT(""))
```

<a id="sym-1091845"></a>

## FSequencer::CutSelectedKeys

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11334 · function

```
void FSequencer::CutSelectedKeys()
```

AST · строки 11334–11339

```
11336 Объявляет — FScopedTransaction CutSelectedKeysTransaction(LOCTEXT("CutSelectedKeys_Transaction", "Cut Selected keys"));
11337 Вызывает CopySelectedKeys()
11338 Вызывает DeleteSelectedKeys()
```

<a id="sym-1091846"></a>

## FSequencer::CopySelectedSections

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11342 · function

```
void FSequencer::CopySelectedSections()
```

AST · строки 11342–11360

```
11344 Объявляет — TArray<UMovieSceneSection*> SelectedSections;
11345 Перебор — for (TWeakObjectPtr<UMovieSceneSection> SelectedSectionPtr : ViewModel->GetSelection()->GetSelectedSections())
11347   Если (SelectedSectionPtr.IsValid())
11349     Вызывает SelectedSections.Add(SelectedSectionPtr.Get())
11353 Объявляет — FString ExportedText;
11354 Вызывает FSequencerUtilities::CopySections(SelectedSections, ExportedText)
11356 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ExportedText)
11359 Вызывает GClipboardStack.Empty()
```

<a id="sym-1091847"></a>

## FSequencer::CutSelectedSections

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11362 · function

```
void FSequencer::CutSelectedSections()
```

AST · строки 11362–11367

```
11364 Объявляет — FScopedTransaction CutSelectedSectionsTransaction(LOCTEXT("CutSelectedSections_Transaction", "Cut Selected sections"));
11365 Вызывает CopySelectedSections()
11366 Вызывает DeleteSections(ViewModel->GetSelection()->GetSelectedSections())
```

<a id="sym-1091848"></a>

## FSequencer::GetClipboardStack

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11370 · function

```
const TArray<TSharedPtr<FMovieSceneClipboard>> & FSequencer::GetClipboardStack() const
```

Границы Ctags · строки 11370–11373

```
11372 Возвращает GClipboardStack
```

<a id="sym-1091849"></a>

## FSequencer::OnClipboardUsed

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11376 · function

```
void FSequencer::OnClipboardUsed(TSharedPtr<FMovieSceneClipboard> Clipboard)
```

AST · строки 11376–11384

```
11378 Записывает в Clipboard->GetEnvironment().DateTime значение FDateTime::UtcNow()
11381 Вызывает GClipboardStack.Sort([](const TSharedPtr<FMovieSceneClipboard>& A, const TSharedPtr<FMovieSceneClipboard>& B){ return A->GetEnvironment().DateTime < B->GetEnvironment().DateTime; })
```

<a id="sym-1091850"></a>

## FSequencer::OnClipboardUsed::__anon4dfadc5b2702

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11381 · function

```
FSequencer::OnClipboardUsed::__anon4dfadc5b2702(const TSharedPtr<FMovieSceneClipboard>& A, const TSharedPtr<FMovieSceneClipboard>& B)
```

Лямбда AST · строки 11381–11383

```
11381 Захват лямбды — []
11382 Возвращает A->GetEnvironment().DateTime < B->GetEnvironment().DateTime
```

<a id="sym-1091851"></a>

## FSequencer::FixPossessableObjectClassInternal

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11386 · function

```
void FSequencer::FixPossessableObjectClassInternal(UMovieSceneSequence * Sequence,FMovieSceneSequenceIDRef SequenceID)
```

AST · строки 11386–11419

```
11388 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
11390 Вызывает MovieScene->Modify()
11392 Цикл — for (int32 Index = 0; Index < MovieScene->GetPossessableCount(); ++Index)
11394   Объявляет — FMovieScenePossessable& Possessable = MovieScene->GetPossessable(Index);
11396   Объявляет — TOptional<UClass*> CommonBaseClass;
11398   Перебор — for (TWeakObjectPtr<> WeakObject : FindBoundObjects(Possessable.GetGuid(), SequenceID))
11400     Если (WeakObject.IsValid())
11402       Если (!CommonBaseClass.IsSet())
11404         Записывает в CommonBaseClass значение WeakObject->GetClass()
11406       Иначе
11408         Записывает в CommonBaseClass значение UClass::FindCommonBase(WeakObject->GetClass(), CommonBaseClass.GetValue())
11413   Если (CommonBaseClass.IsSet() && CommonBaseClass.GetValue() != Possessable.GetPossessedObjectClass())
11415     Вызывает UE_LOGF(LogSequencer, Display, "Updated possessed object class in: %ls for: %ls, from: %ls, to: %ls", *GetNameSafe(Sequence), *Possessable.GetName(), *GetNameSafe(Possessable.GetPossessedObjectClass()), *GetNameSafe(CommonBaseClass.GetValue()))
11416     Вызывает Possessable.SetPossessedObjectClass(CommonBaseClass.GetValue())
```

<a id="sym-1091852"></a>

## FSequencer::FixPossessableObjectClass

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11421 · function

```
void FSequencer::FixPossessableObjectClass()
```

AST · строки 11421–11445

```
11423 Объявляет — FScopedTransaction FixPossessableObjectClassTransaction( NSLOCTEXT( "Sequencer", "FixPossessableObjectClass", "Fix Possessable Object Class" ) );
11425 Объявляет — FMovieSceneRootEvaluationTemplateInstance& RootTemplate = GetEvaluationTemplate();
11427 Объявляет — UMovieSceneSequence* Sequence = RootTemplate.GetSequence(MovieSceneSequenceID::Root);
11429 Вызывает FixPossessableObjectClassInternal(Sequence, MovieSceneSequenceID::Root)
11431 Объявляет — const FMovieSceneSequenceHierarchy* Hierarchy = CompiledDataManager->FindHierarchy(RootTemplateInstance.GetCompiledDataID());
11432 Если (Hierarchy)
11434   Объявляет — FMovieSceneEvaluationTreeRangeIterator Iter = Hierarchy->GetTree().IterateFromTime(PlayPosition.GetCurrentPosition().FrameNumber);
11436   Перебор — for (const FMovieSceneSubSequenceTreeEntry& Entry : Hierarchy->GetTree().GetAllData(Iter.Node()))
11438     Объявляет — UMovieSceneSequence* SubSequence = Hierarchy->FindSubSequence(Entry.SequenceID);
11439     Если (SubSequence)
11441       Вызывает FixPossessableObjectClassInternal(SubSequence, Entry.SequenceID)
```

<a id="sym-1091853"></a>

## FSequencer::RebindPossessableReferences

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11447 · function

```
void FSequencer::RebindPossessableReferences()
```

AST с фрагментами · строки 11447–11515

```
11449 Объявляет — UMovieSceneSequence* FocusedSequence = GetFocusedMovieSceneSequence();
11450 Объявляет — UMovieScene* FocusedMovieScene = FocusedSequence->GetMovieScene();
11451 Если (!FocusedMovieScene)
11453   Завершает вызов без значения
11456 Если (FocusedMovieScene->IsReadOnly())
11458   Вызывает FSequencerUtilities::ShowReadOnlyError()
11459   Завершает вызов без значения
11462 Объявляет — FScopedTransaction Transaction(LOCTEXT("RebindAllPossessables", "Rebind Possessable References"));
11464 Вызывает FocusedSequence->Modify()
11466 Объявляет — TMap<FGuid, TArray<UObject*, TInlineAllocator<1>>> AllObjects;
11468 Объявляет — UObject* PlaybackContext = PlaybackContextAttribute.Get(nullptr);
11469 Объявляет — const FMovieSceneBindingReferences* Refs = FocusedSequence->GetBindingReferences();
11471 Цикл — for (int32 Index = 0; Index < FocusedMovieScene->GetPossessableCount(); Index++)
11473   Объявляет — const FMovieScenePossessable& Possessable = FocusedMovieScene->GetPossessable(Index);
11476   Если (Refs && Refs->GetCustomBinding(Possessable.GetGuid(), 0))
11478     Переходит к следующей итерации — continue;
11481   Объявляет — TArray<UObject*, TInlineAllocator<1>>& References = AllObjects.FindOrAdd(Possessable.GetGuid());
11482   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TArrayView<TWeakObjectPtr<>> BoundObjects = State.FindBoundObjects(Possessable.GetGuid(), GetFocusedTemplateID(), GetSharedPlaybackState());
11484   Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
11494 Перебор — for (auto& Pair : AllObjects)
11497   Если (Pair.Value.Num() > 0)
11499     Вызывает FocusedSequence->UnbindPossessableObjects(Pair.Key)
11500     Перебор — for (UObject* Object : Pair.Value)
11502       Объявляет — UObject* BindingContext = PlaybackContext;
11505       Объявляет — UObject* ParentObject = FocusedSequence->GetParentObject(Object);
11506       Если (ParentObject)
11508         Записывает в BindingContext значение ParentObject
11511       Вызывает FocusedSequence->BindPossessableObject(Pair.Key, *Object, BindingContext)
```

<a id="sym-1091854"></a>

## FSequencer::GenericTextEntryModeless

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11517 · function

```
void FSequencer::GenericTextEntryModeless(const FText & DialogText,const FText & DefaultText,FOnTextCommitted OnTextComitted)
```

AST · строки 11517–11535

```
11519 Объявляет — TSharedRef<STextEntryPopup> TextEntryPopup = SNew(STextEntryPopup) .Label(DialogText) .DefaultText(DefaultText) .OnTextCommitted(OnTextComitted) .ClearKeyboardFocusOnCommit(false) .SelectAllTextWhenFocused(true) .MaxWidth(1024.0f);
11528 Записывает в EntryPopupMenu значение FSlateApplication::Get().PushMenu( ToolkitHost.Pin()->GetParentWidget(), FWidgetPath(), TextEntryPopup, FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::TypeInPopup) )
```

<a id="sym-1091855"></a>

## FSequencer::CloseEntryPopupMenu

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11538 · function

```
void FSequencer::CloseEntryPopupMenu()
```

AST · строки 11538–11544

```
11540 Если (EntryPopupMenu.IsValid())
11542   Вызывает EntryPopupMenu.Pin()->Dismiss()
```

<a id="sym-1091856"></a>

## FSequencer::TrimSection

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11547 · function

```
void FSequencer::TrimSection(bool bTrimLeft)
```

AST · строки 11547–11552

```
11549 Объявляет — FScopedTransaction TrimSectionTransaction( NSLOCTEXT("Sequencer", "TrimSection_Transaction", "Trim Section") );
11550 Вызывает MovieSceneToolHelpers::TrimSection(ViewModel->GetSelection()->GetSelectedSections(), GetLocalTime(), bTrimLeft, Settings->GetDeleteKeysWhenTrimming())
11551 Вызывает NotifyMovieSceneDataChanged( EMovieSceneDataChangeType::TrackValueChanged )
```

<a id="sym-1091857"></a>

## FSequencer::TrimOrExtendSection

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11555 · function

```
void FSequencer::TrimOrExtendSection(bool bTrimOrExtendLeft)
```

AST · строки 11555–11617

```
11557 Объявляет — using namespace UE::Sequencer;
11559 Объявляет — UMovieSceneSequence* FocusedMovieSceneSequence = GetFocusedMovieSceneSequence();
11560 Объявляет — UMovieScene* MovieScene = FocusedMovieSceneSequence ? FocusedMovieSceneSequence->GetMovieScene() : nullptr;
11561 Если (!MovieScene)
11563   Завершает вызов без значения
11566 Объявляет — FScopedTransaction TrimOrExtendSectionTransaction( NSLOCTEXT("Sequencer", "TrimOrExtendSection_Transaction", "Trim or Extend Section") );
11568 Если (ViewModel->GetSelection()->Outliner.Num() > 0)
11570   Перебор — for (FViewModelPtr Node : ViewModel->GetSelection()->Outliner)
11572     Если (ITrackExtension* TrackNode = Node->CastThis<ITrackExtension>())
11574       Объявляет — UMovieSceneTrack* Track = TrackNode->GetTrack();
11575       Если (Track)
11577         Вызывает MovieSceneToolHelpers::TrimOrExtendSection(Track, TOptional<int32>(), GetLocalTime(), bTrimOrExtendLeft, Settings->GetDeleteKeysWhenTrimming())
11580     Иначе
11580       Если (ITrackRowExtension* TrackRowNode = Node->CastThis<ITrackRowExtension>())
11582         Объявляет — UMovieSceneTrack* Track = TrackRowNode->GetParentTrack();
11583         Если (Track)
11585           Вызывает MovieSceneToolHelpers::TrimOrExtendSection(Track, TrackRowNode->GetRowIndex(), GetLocalTime(), bTrimOrExtendLeft, Settings->GetDeleteKeysWhenTrimming())
11588       Иначе
11588         Если (IObjectBindingExtension* ObjectBindingNode = Node->CastThis<IObjectBindingExtension>())
11590           Объявляет — const FMovieSceneBinding* Binding = MovieScene->FindBinding(ObjectBindingNode->GetObjectGuid());
11591           Если (Binding)
11593             Перебор — for (UMovieSceneTrack* Track : Binding->GetTracks())
11595               Вызывает MovieSceneToolHelpers::TrimOrExtendSection(Track, TOptional<int32>(), GetLocalTime(), bTrimOrExtendLeft, Settings->GetDeleteKeysWhenTrimming())
11601 Иначе
11603   Перебор — for (UMovieSceneTrack* Track : MovieScene->GetTracks())
11605     Вызывает MovieSceneToolHelpers::TrimOrExtendSection(Track, TOptional<int32>(), GetLocalTime(), bTrimOrExtendLeft, Settings->GetDeleteKeysWhenTrimming())
11607   Перебор — for (const FMovieSceneBinding& Binding : ((const UMovieScene*)MovieScene)->GetBindings())
11609     Перебор — for (UMovieSceneTrack* Track : Binding.GetTracks())
11611       Вызывает MovieSceneToolHelpers::TrimOrExtendSection(Track, TOptional<int32>(), GetLocalTime(), bTrimOrExtendLeft, Settings->GetDeleteKeysWhenTrimming())
11616 Вызывает NotifyMovieSceneDataChanged( EMovieSceneDataChangeType::TrackValueChanged )
```

<a id="sym-1091858"></a>

## FSequencer::SplitSection

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11620 · function

```
void FSequencer::SplitSection()
```

AST · строки 11620–11625

```
11622 Объявляет — FScopedTransaction SplitSectionTransaction( NSLOCTEXT("Sequencer", "SplitSection_Transaction", "Split Section") );
11623 Вызывает MovieSceneToolHelpers::SplitSection(ViewModel->GetSelection()->GetSelectedSections(), GetLocalTime(), Settings->GetDeleteKeysWhenTrimming())
11624 Вызывает NotifyMovieSceneDataChanged( EMovieSceneDataChangeType::RefreshAllImmediately )
```

<a id="sym-1091859"></a>

## FSequencer::BindCommands

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11627 · function

```
void FSequencer::BindCommands()
```

AST · строки 11627–12698

```
11629 Объявляет — using namespace UE::Sequencer;
11631 Объявляет — const FSequencerCommands& Commands = FSequencerCommands::Get();
11633 Вызывает SequencerCommandBindings->MapAction( Commands.TogglePlayViewport, FExecuteAction::CreateSP(this, &FSequencer::TogglePlay))
11637 Вызывает SequencerCommandBindings->MapAction( Commands.JumpToStartViewport, FExecuteAction::CreateSP(this, &FSequencer::JumpToStart))
11641 Вызывает SequencerCommandBindings->MapAction( Commands.JumpToEndViewport, FExecuteAction::CreateSP(this, &FSequencer::JumpToEnd))
11645 Вызывает SequencerCommandBindings->MapAction( Commands.StepToNextKey, FExecuteAction::CreateLambda([this] { JumpToNextKey(); }))
11649 Вызывает SequencerCommandBindings->MapAction( Commands.StepToPreviousKey, FExecuteAction::CreateLambda([this] { JumpToPreviousKey(); }))
11653 Вызывает SequencerCommandBindings->MapAction( Commands.StepForwardViewport, FExecuteAction::CreateSP(this, &FSequencer::StepForward), EUIActionRepeatMode::RepeatEnabled)
11658 Вызывает SequencerCommandBindings->MapAction( Commands.StepBackwardViewport, FExecuteAction::CreateSP(this, &FSequencer::StepBackward), EUIActionRepeatMode::RepeatEnabled)
11663 Вызывает SequencerCommandBindings->MapAction( Commands.SortAllNodesAndDescendants, FExecuteAction::CreateSP(this, &FSequencer::SortAllNodesAndDescendants))
11667 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleShowMarkedFrames, FExecuteAction::CreateLambda([this] { Settings->SetShowMarkedFrames(!Settings->GetShowMarkedFrames()); }), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([this] { return Settings->GetShowMarkedFrames(); }))
11673 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleShowMarkedFramesGlobally, FExecuteAction::CreateSP(this, &FSequencer::ToggleShowMarkedFramesGlobally), FCanExecuteAction::CreateLambda([this] { return GetFocusedMovieSceneSequence() != nullptr; }), FIsActionChecked::CreateLambda([this] { return GetFocusedMovieSceneSequence()->GetMovieScene()->GetGloballyShowMarkedFrames(); }) )
11679 Вызывает SequencerCommandBindings->MapAction( Commands.ClearGlobalMarkedFrames, FExecuteAction::CreateSP(this, &FSequencer::ClearGlobalMarkedFrames))
11683 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleAutoExpandNodesOnSelection, FExecuteAction::CreateLambda([this] { Settings->SetAutoExpandNodesOnSelection(!Settings->GetAutoExpandNodesOnSelection()); }), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([this] { return Settings->GetAutoExpandNodesOnSelection(); }) )
11689 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleAutoExpandCurveEditorOnSelection, FExecuteAction::CreateLambda([this] { Settings->SetAutoExpandCurveEditorOnSelection(!Settings->GetAutoExpandCurveEditorOnSelection()); }), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([this] { return Settings->GetAutoExpandCurveEditorOnSelection(); }) )
11695 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleRestoreOriginalViewportOnCameraCutUnlock, FExecuteAction::CreateLambda([this] { Settings->SetRestoreOriginalViewportOnCameraCutUnlock(!Settings->GetRestoreOriginalViewportOnCameraCutUnlock()); }), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([this] { return Settings->GetRestoreOriginalViewportOnCameraCutUnlock(); }) )
11701 Вызывает SequencerCommandBindings->MapAction( Commands.TogglePreviewCameraCutsInSimulate, FExecuteAction::CreateLambda([this] { TracksSettings->SetPreviewCameraCutsInSimulate(!TracksSettings->GetPreviewCameraCutsInSimulate()); }), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([this] { return TracksSettings->GetPreviewCameraCutsInSimulate(); }) )
11707 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleExpandCollapseNodes, FExecuteAction::CreateSP(this, &FSequencer::ToggleExpandCollapseNodes))
11711 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleExpandCollapseNodesAndDescendants, FExecuteAction::CreateSP(this, &FSequencer::ToggleExpandCollapseNodesAndDescendants))
11715 Вызывает SequencerCommandBindings->MapAction( Commands.ExpandAllNodes, FExecuteAction::CreateSP(this, &FSequencer::ExpandAllNodes))
11719 Вызывает SequencerCommandBindings->MapAction( Commands.CollapseAllNodes, FExecuteAction::CreateSP(this, &FSequencer::CollapseAllNodes))
11723 Вызывает SequencerCommandBindings->MapAction( Commands.AddActorsToSequencer, FExecuteAction::CreateSP( this, &FSequencer::AddSelectedActors))
11727 Вызывает SequencerCommandBindings->MapAction( Commands.SetKey, FExecuteAction::CreateSP( this, &FSequencer::SetKey ) )
11731 Вызывает SequencerCommandBindings->MapAction( Commands.TranslateLeft, FExecuteAction::CreateSP( this, &FSequencer::TranslateSelection, true) )
11735 Вызывает SequencerCommandBindings->MapAction( Commands.TranslateRight, FExecuteAction::CreateSP( this, &FSequencer::TranslateSelection, false) )
11739 Вызывает SequencerCommandBindings->MapAction( Commands.TrimSectionLeft, FExecuteAction::CreateSP( this, &FSequencer::TrimSection, true ), FCanExecuteAction::CreateLambda([this] { return MovieSceneToolHelpers::CanTrimSectionLeft(this->ViewModel->GetSelection()->GetSelectedSections(), GetLocalTime()); }))
11744 Вызывает SequencerCommandBindings->MapAction( Commands.TrimSectionRight, FExecuteAction::CreateSP( this, &FSequencer::TrimSection, false ), FCanExecuteAction::CreateLambda([this] { return MovieSceneToolHelpers::CanTrimSectionRight(this->ViewModel->GetSelection()->GetSelectedSections(), GetLocalTime()); }))
11749 Вызывает SequencerCommandBindings->MapAction( Commands.TrimOrExtendSectionLeft, FExecuteAction::CreateSP( this, &FSequencer::TrimOrExtendSection, true ) )
11753 Вызывает SequencerCommandBindings->MapAction( Commands.TrimOrExtendSectionRight, FExecuteAction::CreateSP( this, &FSequencer::TrimOrExtendSection, false ) )
11757 Вызывает SequencerCommandBindings->MapAction( Commands.SplitSection, FExecuteAction::CreateSP( this, &FSequencer::SplitSection ), FCanExecuteAction::CreateLambda([this] { return MovieSceneToolHelpers::CanSplitSection(this->ViewModel->GetSelection()->GetSelectedSections(), GetLocalTime()); }))
11763 Объявляет — auto CanSelectedNodesBeConvertedToSpawnables = [this]{ UMovieSceneSequence* Sequence = GetFocusedMovieSceneSequence(); if (!Sequence || !Sequence->AllowsSpawnableObjects()) { return false; } UMovieScene* MovieScene = Sequence->GetMovieScene(); for (FViewModelPtr Possessable : ViewModel->GetSelection()->Outliner.Filter<FPossessableModel>()) { FViewModelPtr Parent = Possessable->GetParent(); if (!Parent || !Parent->IsA<IObjectBindingExtension>()) { return true; } } return false; };
11784 Объявляет — auto CanSelectedNodesBeConvertedToPossessables = [this] { UMovieScene* MovieScene = GetFocusedMovieSceneSequence()->GetMovieScene(); for (TViewModelPtr<IObjectBindingExtension> ObjectBindingNode : ViewModel->GetSelection()->Outliner.Filter<IObjectBindingExtension>()) { if (SpawnRegister->CanConvertToPossessable(ObjectBindingNode->GetObjectGuid(), GetFocusedTemplateID(), GetSharedPlaybackState())) { return true; } } return false; };
11797 Объявляет — auto CanBrowseToObject = [this] { for (TViewModelPtr<FSectionModel> SectionModel : ViewModel->GetSelection()->TrackArea.Filter<FSectionModel>()) { if (UMovieSceneSection* Section = SectionModel->GetSection()) { if (UObject* ObjectToFocus = Section->GetSourceObject()) { return true; } } } return false; };
11811 Вызывает SequencerCommandBindings->MapAction( FSequencerCommands::Get().ConvertToSpawnable, FExecuteAction::CreateSP(this, &FSequencer::ConvertSelectedNodesToSpawnables), FCanExecuteAction::CreateLambda(CanSelectedNodesBeConvertedToSpawnables) )
11817 Вызывает SequencerCommandBindings->MapAction( FSequencerCommands::Get().ConvertToPossessable, FExecuteAction::CreateSP(this, &FSequencer::ConvertSelectedNodesToPossessables), FCanExecuteAction::CreateLambda(CanSelectedNodesBeConvertedToPossessables) )
11823 Объявляет — auto AreSpawnablesSelected = [this] { UMovieSceneSequence* MovieSceneSequence = GetFocusedMovieSceneSequence(); for (TViewModelPtr<IObjectBindingExtension> ObjectBindingNode : ViewModel->GetSelection()->Outliner.Filter<IObjectBindingExtension>()) { if (MovieSceneHelpers::IsBoundToAnySpawnable(MovieSceneSequence, ObjectBindingNode->GetObjectGuid(), GetSharedPlaybackState())) { return true; } } return false; };
11836 Вызывает SequencerCommandBindings->MapAction( FSequencerCommands::Get().SaveCurrentSpawnableState, FExecuteAction::CreateSP(this, &FSequencer::SaveSelectedNodesSpawnableState), FCanExecuteAction::CreateLambda(AreSpawnablesSelected) )
11842 Вызывает SequencerCommandBindings->MapAction( FSequencerCommands::Get().RestoreAnimatedState, FExecuteAction::CreateSP(this, &FSequencer::RestorePreAnimatedState) )
11847 Вызывает SequencerCommandBindings->MapAction( Commands.SetAutoKey, FExecuteAction::CreateLambda( [this]{ Settings->SetAutoChangeMode( EAutoChangeMode::AutoKey ); } ), FCanExecuteAction::CreateLambda( [this]{ return Settings->GetAllowEditsMode() != EAllowEditsMode::AllowLevelEditsOnly; } ), FIsActionChecked::CreateLambda( [this]{ return Settings->GetAutoChangeMode() == EAutoChangeMode::AutoKey; } ) )
11853 Вызывает SequencerCommandBindings->MapAction( Commands.SetAutoTrack, FExecuteAction::CreateLambda([this] { Settings->SetAutoChangeMode(EAutoChangeMode::AutoTrack); } ), FCanExecuteAction::CreateLambda([this] { return Settings->GetAllowEditsMode() != EAllowEditsMode::AllowLevelEditsOnly; }), FIsActionChecked::CreateLambda([this] { return Settings->GetAutoChangeMode() == EAutoChangeMode::AutoTrack; } ) )
11859 Вызывает SequencerCommandBindings->MapAction( Commands.SetAutoChangeAll, FExecuteAction::CreateLambda([this] { Settings->SetAutoChangeMode(EAutoChangeMode::All); } ), FCanExecuteAction::CreateLambda([this] { return Settings->GetAllowEditsMode() != EAllowEditsMode::AllowLevelEditsOnly; }), FIsActionChecked::CreateLambda([this] { return Settings->GetAutoChangeMode() == EAutoChangeMode::All; } ) )
11865 Вызывает SequencerCommandBindings->MapAction( Commands.SetAutoChangeNone, FExecuteAction::CreateLambda([this] { Settings->SetAutoChangeMode(EAutoChangeMode::None); } ), FCanExecuteAction::CreateLambda([this] { return Settings->GetAllowEditsMode() != EAllowEditsMode::AllowLevelEditsOnly; }), FIsActionChecked::CreateLambda([this] { return Settings->GetAutoChangeMode() == EAutoChangeMode::None; } ) )
11871 Вызывает SequencerCommandBindings->MapAction( Commands.AllowAllEdits, FExecuteAction::CreateLambda( [this]{ Settings->SetAllowEditsMode( EAllowEditsMode::AllEdits ); } ), FCanExecuteAction::CreateLambda( []{ return true; } ), FIsActionChecked::CreateLambda( [this]{ return Settings->GetAllowEditsMode() == EAllowEditsMode::AllEdits; } ) )
11877 Вызывает SequencerCommandBindings->MapAction( Commands.AllowSequencerEditsOnly, FExecuteAction::CreateLambda([this] { Settings->SetAllowEditsMode(EAllowEditsMode::AllowSequencerEditsOnly); }), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([this] { return Settings->GetAllowEditsMode() == EAllowEditsMode::AllowSequencerEditsOnly; }))
11883 Вызывает SequencerCommandBindings->MapAction( Commands.AllowLevelEditsOnly, FExecuteAction::CreateLambda([this] { Settings->SetAllowEditsMode(EAllowEditsMode::AllowLevelEditsOnly); }), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([this] { return Settings->GetAllowEditsMode() == EAllowEditsMode::AllowLevelEditsOnly; }))
11889 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleAutoKeyEnabled, FExecuteAction::CreateLambda( [this]{ Settings->SetAutoChangeMode(Settings->GetAutoChangeMode() == EAutoChangeMode::None ? EAutoChangeMode::AutoKey : EAutoChangeMode::None); } ), FCanExecuteAction::CreateLambda( [this]{ return Settings->GetAllowEditsMode() != EAllowEditsMode::AllowLevelEditsOnly; } ), FIsActionChecked::CreateLambda( [this]{ return Settings->GetAutoChangeMode() == EAutoChangeMode::AutoKey; } ) )
11895 Вызывает SequencerCommandBindings->MapAction( Commands.SetKeyChanged, FExecuteAction::CreateLambda([this] { Settings->SetKeyGroupMode(EKeyGroupMode::KeyChanged); }), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([this] { return Settings->GetKeyGroupMode() == EKeyGroupMode::KeyChanged; }))
11901 Вызывает SequencerCommandBindings->MapAction( Commands.SetKeyGroup, FExecuteAction::CreateLambda([this] { Settings->SetKeyGroupMode(EKeyGroupMode::KeyGroup); }), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([this] { return Settings->GetKeyGroupMode() == EKeyGroupMode::KeyGroup; }))
11907 Вызывает SequencerCommandBindings->MapAction( Commands.SetKeyAll, FExecuteAction::CreateLambda([this] { Settings->SetKeyGroupMode(EKeyGroupMode::KeyAll); }), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([this] { return Settings->GetKeyGroupMode() == EKeyGroupMode::KeyAll; }))
11913 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleMarkAtPlayPosition, FExecuteAction::CreateSP( this, &FSequencer::ToggleMarkAtPlayPosition))
11917 Вызывает SequencerCommandBindings->MapAction( Commands.StepToNextMark, FExecuteAction::CreateSP( this, &FSequencer::StepToNextMark))
11921 Вызывает SequencerCommandBindings->MapAction( Commands.StepToPreviousMark, FExecuteAction::CreateSP( this, &FSequencer::StepToPreviousMark))
11925 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleMarksLocked, FExecuteAction::CreateSP(this, &FSequencer::ToggleMarkedFramesLocked), FCanExecuteAction::CreateLambda( [this] { return GetFocusedMovieSceneSequence() != nullptr; } ), FIsActionChecked::CreateSP(this, &FSequencer::AreMarkedFramesLocked))
11931 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleAutoScroll, FExecuteAction::CreateLambda( [this]{ Settings->SetAutoScrollEnabled( !Settings->GetAutoScrollEnabled() ); } ), FCanExecuteAction::CreateLambda( []{ return true; } ), FIsActionChecked::CreateLambda( [this]{ return Settings->GetAutoScrollEnabled(); } ) )
11937 Вызывает SequencerCommandBindings->MapAction( Commands.FindInContentBrowser, FExecuteAction::CreateSP( this, &FSequencer::FindInContentBrowser ) )
11941 Вызывает SequencerCommandBindings->MapAction( Commands.BrowseToObject, FExecuteAction::CreateSP( this, &FSequencer::BrowseToObject), FCanExecuteAction::CreateLambda(CanBrowseToObject))
11946 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleLayerBars, FExecuteAction::CreateLambda( [this]{ Settings->SetShowLayerBars( !Settings->GetShowLayerBars() ); RefreshUI(); } ), FCanExecuteAction::CreateLambda( []{ return true; } ), FIsActionChecked::CreateLambda( [this]{ return Settings->GetShowLayerBars(); } ) )
11955 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleKeyBars, FExecuteAction::CreateLambda( [this]{ Settings->SetShowKeyBars( !Settings->GetShowKeyBars() ); RefreshUI(); } ), FCanExecuteAction::CreateLambda( []{ return true; } ), FIsActionChecked::CreateLambda( [this]{ return Settings->GetShowKeyBars(); } ) )
11964 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleChannelColors, FExecuteAction::CreateLambda( [this]{ Settings->SetShowChannelColors( !Settings->GetShowChannelColors() ); } ), FCanExecuteAction::CreateLambda( []{ return true; } ), FIsActionChecked::CreateLambda( [this]{ return Settings->GetShowChannelColors(); } ) )
11972 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleShowInfoButton, FExecuteAction::CreateLambda([this] { Settings->SetShowInfoButton(!Settings->GetShowInfoButton()); }), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([this] { return Settings->GetShowInfoButton(); }))
11980 Вызывает SequencerCommandBindings->MapAction( Commands.ChangeTimeDisplayFormat, FExecuteAction::CreateLambda( [this]{ const UEnum* FrameNumberDisplayEnum = StaticEnum<EFrameNumberDisplayFormats>(); check(FrameNumberDisplayEnum); uint8 NextIndex = (uint8)Settings->GetTimeDisplayFormat() + 1; if (NextIndex >= FrameNumberDisplayEnum->NumEnums() - 1) { NextIndex = 0; } while (FrameNumberDisplayEnum->HasMetaData(TEXT("Hidden"), NextIndex)) { NextIndex++; if (NextIndex >= FrameNumberDisplayEnum->NumEnums() - 1) { NextIndex = 0; } } EFrameNumberDisplayFormats NextFormat = (EFrameNumberDisplayFormats)(NextIndex); // If the next framerate in the list is drop format timecode and we're not in a play rate that supports drop format timecode, // then we will skip over it. bool bCanShowDropFrameTimecode = FTimecode::UseDropFormatTimecode(GetFocusedDisplayRate()); if (bCanShowDropFrameTimecode && NextFormat == EFrameNumberDisplayFormats::NonDropFrameTimecode) { NextFormat = EFrameNumberDisplayFormats::DropFrameTimecode; } else if (!bCanShowDropFrameTimecode && NextFormat == EFrameNumberDisplayFormats::DropFrameTimecode) { NextFormat = EFrameNumberDisplayFormats::Seconds; } Settings->SetTimeDisplayFormat( NextFormat ); } ), FCanExecuteAction::CreateLambda([] { return true; }))
12020 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleShowTransportControl, FExecuteAction::CreateLambda( [this]{ SequencerWidget->ToggleTransportControlsVisible(); } ), FCanExecuteAction(), FIsActionChecked::CreateLambda( [this]{ return SequencerWidget->IsTransportControlsVisible(); } ) )
12026 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleTransportControlsPoppedOut, FExecuteAction::CreateLambda( [this]{ SequencerWidget->ToggleTransportControlsPoppedOut(); } ), FCanExecuteAction::CreateLambda( [this]{ return Settings->ShouldShowTransportControls(); } ), FIsActionChecked::CreateLambda( [this]{ return Settings->ShouldRestoreTransportControlsPoppedOut(); } ) )
12032 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleShowRangeSlider, FExecuteAction::CreateLambda( [this]{ Settings->SetShowRangeSlider( !Settings->GetShowRangeSlider() ); } ), FCanExecuteAction::CreateLambda( []{ return true; } ), FIsActionChecked::CreateLambda( [this]{ return Settings->GetShowRangeSlider(); } ) )
12038 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleShowBottomTimeSlider, FExecuteAction::CreateLambda( [this]{ Settings->SetShowBottomTimeSlider( !Settings->GetShowBottomTimeSlider() ); } ), FCanExecuteAction::CreateLambda( []{ return true; } ), FIsActionChecked::CreateLambda( [this]{ return Settings->GetShowBottomTimeSlider(); } ) )
12044 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleIsSnapEnabled, FExecuteAction::CreateLambda( [this]{ Settings->SetIsSnapEnabled( !Settings->GetIsSnapEnabled() ); } ), FCanExecuteAction::CreateLambda( []{ return true; } ), FIsActionChecked::CreateLambda( [this]{ return Settings->GetIsSnapEnabled(); } ) )
12050 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleSnapKeyTimesToElements, FExecuteAction::CreateLambda( [this]{ Settings->SetSnapKeyTimesToElements( !Settings->GetSnapKeyTimesToElements() ); } ), FCanExecuteAction::CreateLambda( []{ return true; } ), FIsActionChecked::CreateLambda( [this]{ return Settings->GetSnapKeyTimesToElements(); } ) )
12056 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleSnapSectionTimesToElements, FExecuteAction::CreateLambda( [this]{ Settings->SetSnapSectionTimesToElements( !Settings->GetSnapSectionTimesToElements() ); } ), FCanExecuteAction::CreateLambda( []{ return true; } ), FIsActionChecked::CreateLambda( [this]{ return Settings->GetSnapSectionTimesToElements(); } ) )
12062 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleSnapPlayTimeToKeys, FExecuteAction::CreateLambda( [this]{ Settings->SetSnapPlayTimeToKeys( !Settings->GetSnapPlayTimeToKeys() ); } ), FCanExecuteAction::CreateLambda( []{ return true; } ), FIsActionChecked::CreateLambda( [this]{ return Settings->GetSnapPlayTimeToKeys(); } ) )
12068 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleSnapPlayTimeToSections, FExecuteAction::CreateLambda( [this]{ Settings->SetSnapPlayTimeToSections( !Settings->GetSnapPlayTimeToSections() ); } ), FCanExecuteAction::CreateLambda( []{ return true; } ), FIsActionChecked::CreateLambda( [this]{ return Settings->GetSnapPlayTimeToSections(); } ) )
12074 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleSnapPlayTimeToMarkers, FExecuteAction::CreateLambda( [this]{ Settings->SetSnapPlayTimeToMarkers( !Settings->GetSnapPlayTimeToMarkers() ); } ), FCanExecuteAction::CreateLambda( []{ return true; } ), FIsActionChecked::CreateLambda( [this]{ return Settings->GetSnapPlayTimeToMarkers(); } ) )
12080 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleSnapPlayTimeToPressedKey, FExecuteAction::CreateLambda( [this]{ Settings->SetSnapPlayTimeToPressedKey( !Settings->GetSnapPlayTimeToPressedKey() ); } ), FCanExecuteAction::CreateLambda( []{ return true; } ), FIsActionChecked::CreateLambda( [this]{ return Settings->GetSnapPlayTimeToPressedKey(); } ) )
12086 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleSnapPlayTimeToDraggedKey, FExecuteAction::CreateLambda( [this]{ Settings->SetSnapPlayTimeToDraggedKey( !Settings->GetSnapPlayTimeToDraggedKey() ); } ), FCanExecuteAction::CreateLambda( []{ return true; } ), FIsActionChecked::CreateLambda( [this]{ return Settings->GetSnapPlayTimeToDraggedKey(); } ) )
12092 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleSnapCurveValueToInterval, FExecuteAction::CreateLambda( [this]{ Settings->SetSnapCurveValueToInterval( !Settings->GetSnapCurveValueToInterval() ); } ), FCanExecuteAction::CreateLambda( []{ return true; } ), FIsActionChecked::CreateLambda( [this]{ return Settings->GetSnapCurveValueToInterval(); } ) )
12098 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleForceWholeFrames, FExecuteAction::CreateLambda([this] { Settings->SetForceWholeFrames(!Settings->GetForceWholeFrames()); }), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([this] { return Settings->GetForceWholeFrames(); }))
12104 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleShowCurveEditor, FExecuteAction::CreateLambda( [this]{ SetShowCurveEditor(!GetCurveEditorIsVisible()); } ), FCanExecuteAction::CreateLambda( [this]{ return true; } ), FIsActionChecked::CreateLambda( [this]{ return GetCurveEditorIsVisible(); } ) )
12110 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleLinkCurveEditorTimeRange, FExecuteAction::CreateLambda( [this]{ Settings->SetLinkCurveEditorTimeRange(!Settings->GetLinkCurveEditorTimeRange()); } ), FCanExecuteAction::CreateLambda( []{ return true; } ), FIsActionChecked::CreateLambda( [this]{ return Settings->GetLinkCurveEditorTimeRange(); } ) )
12116 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleShowPreAndPostRoll, FExecuteAction::CreateLambda( [this]{ Settings->SetShouldShowPrePostRoll(!Settings->ShouldShowPrePostRoll()); } ), FCanExecuteAction::CreateLambda( []{ return true; } ), FIsActionChecked::CreateLambda( [this]{ return Settings->ShouldShowPrePostRoll(); } ) )
12122 Объявляет — auto CanCutOrCopy = [this]{ // For copy tracks TSet<TWeakViewModelPtr<IOutlinerExtension>> SelectedNodes = ViewModel->GetSelection()->GetNodesWithSelectedKeysOrSections(); // If this is empty then we are selecting display nodes if (SelectedNodes.Num() == 0) { SelectedNodes = ViewModel->GetSelection()->Outliner.GetSelected(); for (TWeakViewModelPtr<IOutlinerExtension> WeakNode : SelectedNodes) { FViewModelPtr Node = WeakNode.Pin(); if (Node->IsA<ITrackExtension>() || Node->IsA<ITrackRowExtension>() || Node->IsA<IObjectBindingExtension>() || Node->IsA<FFolderModel>()) { // if contains one node that can be copied we allow the action // later on we will filter out the invalid nodes in CopySelection() or CutSelection() return true; } else if (Node->IsA<FDecorationOutlinerModel>()) { return true; } else if (Node->GetParent().IsValid() && (Node->GetParent()->IsA<ITrackExtension>() || Node->GetParent()->IsA<ITrackRowExtension>()) && !Node->IsA<FCategoryGroupModel>()) { return true; } } return false; } UMovieSceneTrack* Track = nullptr; for (FKeyHandle Key : ViewModel->GetSelection()->KeySelection) { TSharedPtr<FChannelModel> Channel = ViewModel->GetSelection()->KeySelection.GetModelForKey(Key); if (!Channel) { continue; } if (!Track) { Track = Channel->GetSection()->GetTypedOuter<UMovieSceneTrack>(); } if (!Track || Track != Channel->GetSection()->GetTypedOuter<UMovieSceneTrack>()) { return false; } } return true; };
12171 Объявляет — auto CanDelete = [this]{ TSharedPtr<FSequencerSelection> Selection = this->ViewModel->GetSelection(); return Selection->KeySelection.Num() || Selection->GetSelectedSections().Num() || Selection->Outliner.Num(); };
12176 Объявляет — auto CanDuplicate = [this]{ TSharedPtr<FSequencerSelection> Selection = this->ViewModel->GetSelection(); if (Selection->KeySelection.Num() || Selection->GetSelectedSections().Num() || Selection->GetSelectedTracks().Num()) { return true; } // For duplicate object tracks if (Selection->GetNodesWithSelectedKeysOrSections().Num() == 0) { // if contains one node that can be copied we allow the action return Selection->Outliner.Filter<IObjectBindingExtension>().SelectionSet->Num() > 0; } return false; };
12192 Объявляет — auto IsSelectionRangeNonEmpty = [this]{ UMovieSceneSequence* EditedSequence = GetFocusedMovieSceneSequence(); if (!EditedSequence || !EditedSequence->GetMovieScene()) { return false; } return !EditedSequence->GetMovieScene()->GetSelectionRange().IsEmpty(); };
12202 Вызывает SequencerCommandBindings->MapAction( FGenericCommands::Get().Rename, FExecuteAction::CreateLambda([this] { TSharedPtr<FSequencerSelection> Selection = this->ViewModel->GetSelection(); for (TViewModelPtr<IRenameableExtension> Renamable : Selection->Outliner.Filter<IRenameableExtension>()) { if (Renamable->CanRename()) { Renamable->OnRenameRequested().Broadcast(); } } }), FCanExecuteAction::CreateLambda([this] { TSharedPtr<FSequencerSelection> Selection = this->ViewModel->GetSelection(); for (TViewModelPtr<IRenameableExtension> Renamable : Selection->Outliner.Filter<IRenameableExtension>()) { if (Renamable->CanRename()) { return true; } } return false; }) )
12231 Вызывает SequencerCommandBindings->MapAction( Commands.TogglePlaybackRangeLocked, FExecuteAction::CreateSP( this, &FSequencer::TogglePlaybackRangeLocked ), FCanExecuteAction::CreateLambda( [this] { return GetFocusedMovieSceneSequence() != nullptr; } ), FIsActionChecked::CreateSP( this, &FSequencer::IsPlaybackRangeLocked ))
12237 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleCleanPlaybackMode, FExecuteAction::CreateLambda( [this]{ Settings->SetCleanPlaybackMode( !Settings->GetCleanPlaybackMode() ); } ), FCanExecuteAction::CreateLambda( []{ return true; } ), FIsActionChecked::CreateLambda( [this]{ return Settings->GetCleanPlaybackMode(); } ) )
12243 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleRerunConstructionScripts, FExecuteAction::CreateLambda( [this]{ Settings->SetRerunConstructionScripts( !Settings->ShouldRerunConstructionScripts() ); } ), FCanExecuteAction::CreateLambda( []{ return true; } ), FIsActionChecked::CreateLambda( [this]{ return Settings->ShouldRerunConstructionScripts(); } ) )
12249 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleAsyncEvaluation, FExecuteAction::CreateLambda( [this]{ this->ToggleAsyncEvaluation(); } ), FCanExecuteAction::CreateLambda( []{ return true; } ), FIsActionChecked::CreateLambda( [this]{ return this->UsesAsyncEvaluation(); } ) )
12255 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleDynamicWeighting, FExecuteAction::CreateLambda( [this]{ this->ToggleDynamicWeighting(); } ), FCanExecuteAction::CreateLambda( []{ return true; } ), FIsActionChecked::CreateLambda( [this]{ return this->UsesDynamicWeighting(); } ) )
12261 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleLoopCuts, FExecuteAction::CreateLambda( [this]{ this->ToggleLoopCuts(); } ), FCanExecuteAction::CreateLambda( []{ return true; } ), FIsActionChecked::CreateLambda( [this]{ return this->UsesLoopCuts(); } ) )
12267 Вызывает SequencerCommandBindings->MapAction( Commands.SetPlayheadScrubbingLimitNone, FExecuteAction::CreateLambda([this] { Settings->SetPlayheadScrubbingLimit(ESequencerPlayheadScrubbingLimit::SPSL_None); }), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([this] { return Settings->GetPlayheadScrubbingLimit() == ESequencerPlayheadScrubbingLimit::SPSL_None; }))
12273 Вызывает SequencerCommandBindings->MapAction( Commands.SetPlayheadScrubbingLimitPlaybackRange, FExecuteAction::CreateLambda([this] { Settings->SetPlayheadScrubbingLimit(ESequencerPlayheadScrubbingLimit::SPSL_PlaybackRange); }), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([this] { return Settings->GetPlayheadScrubbingLimit() == ESequencerPlayheadScrubbingLimit::SPSL_PlaybackRange; }))
12279 Вызывает SequencerCommandBindings->MapAction( Commands.SetPlayheadScrubbingLimitSelectionRange, FExecuteAction::CreateLambda([this] { Settings->SetPlayheadScrubbingLimit(ESequencerPlayheadScrubbingLimit::SPSL_SelectionRange); }), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([this] { return Settings->GetPlayheadScrubbingLimit() == ESequencerPlayheadScrubbingLimit::SPSL_SelectionRange; }))
12285 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleResetPlayheadWhenNavigating, FExecuteAction::CreateLambda([this] { Settings->SetResetPlayheadWhenNavigating(!Settings->ShouldResetPlayheadWhenNavigating()); }), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([this] { return Settings->ShouldResetPlayheadWhenNavigating(); }))
12291 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleKeepPlaybackRangeInSectionBounds, FExecuteAction::CreateLambda([this] { Settings->SetKeepPlayRangeInSectionBounds(!Settings->ShouldKeepPlayRangeInSectionBounds()); NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged); }), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([this] { return Settings->ShouldKeepPlayRangeInSectionBounds(); }))
12297 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleEvaluateSubSequencesInIsolation, FExecuteAction::CreateLambda( [this]{ const bool bNewValue = !Settings->ShouldEvaluateSubSequencesInIsolation(); Settings->SetEvaluateSubSequencesInIsolation( bNewValue ); } ), FCanExecuteAction::CreateLambda( [this]{ return true; } ), FIsActionChecked::CreateLambda( [this]{ return Settings->ShouldEvaluateSubSequencesInIsolation(); } ) )
12306 Вызывает SequencerCommandBindings->MapAction( Commands.RenderMovie, FExecuteAction::CreateLambda([this]{ RenderMovieInternal(GetPlaybackRange()); }) )
12311 Вызывает SequencerCommandBindings->MapAction( Commands.CreateCamera, FExecuteAction::CreateLambda([this]{ const bool bSpawnable = Settings->GetCreateSpawnableCameras() && GetFocusedMovieSceneSequence()->AllowsSpawnableObjects(); ACineCameraActor* OutActor; FSequencerUtilities::CreateCamera(AsShared(), bSpawnable, OutActor); } ), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateLambda([this] { return Cast<ULevelSequence>(GetFocusedMovieSceneSequence()) != nullptr; }) )
12323 Вызывает SequencerCommandBindings->MapAction( Commands.FixPossessableObjectClass, FExecuteAction::CreateSP( this, &FSequencer::FixPossessableObjectClass ), FCanExecuteAction::CreateLambda( []{ return true; } ) )
12328 Вызывает SequencerCommandBindings->MapAction( Commands.RebindPossessableReferences, FExecuteAction::CreateSP( this, &FSequencer::RebindPossessableReferences ), FCanExecuteAction::CreateLambda( []{ return true; } ) )
12333 Вызывает SequencerCommandBindings->MapAction( Commands.MoveToNewFolder, FExecuteAction::CreateSP( this, &FSequencer::MoveSelectedNodesToNewFolder ), FCanExecuteAction::CreateLambda( [this]{ return (GetSelectedNodesToMove().Num() > 0); } ) )
12338 Вызывает SequencerCommandBindings->MapAction( Commands.RemoveFromFolder, FExecuteAction::CreateSP( this, &FSequencer::RemoveSelectedNodesFromFolders ), FCanExecuteAction::CreateLambda( [this]{ return (GetSelectedNodesInFolders().Num() > 0); } ) )
12343 Цикл — for (int32 i = 0; i < TrackEditors.Num(); ++i)
12345   Вызывает TrackEditors[i]->BindCommands(SequencerCommandBindings)
12349 Вызывает SequencerCommandBindings->MapAction( Commands.AddTransformKey, FExecuteAction::CreateSP(this, &FSequencer::OnAddTransformKeysForSelectedObjects, EMovieSceneTransformChannel::All), FCanExecuteAction::CreateSP(this, &FSequencer::CanAddTransformKeysForSelectedObjects, EMovieSceneTransformChannel::All))
12353 Вызывает SequencerCommandBindings->MapAction( Commands.AddTranslationKey, FExecuteAction::CreateSP(this, &FSequencer::OnAddTransformKeysForSelectedObjects, EMovieSceneTransformChannel::Translation), FCanExecuteAction::CreateSP(this, &FSequencer::CanAddTransformKeysForSelectedObjects, EMovieSceneTransformChannel::Translation))
12357 Вызывает SequencerCommandBindings->MapAction( Commands.AddRotationKey, FExecuteAction::CreateSP(this, &FSequencer::OnAddTransformKeysForSelectedObjects, EMovieSceneTransformChannel::Rotation), FCanExecuteAction::CreateSP(this, &FSequencer::CanAddTransformKeysForSelectedObjects, EMovieSceneTransformChannel::Rotation))
12361 Вызывает SequencerCommandBindings->MapAction( Commands.AddScaleKey, FExecuteAction::CreateSP(this, &FSequencer::OnAddTransformKeysForSelectedObjects, EMovieSceneTransformChannel::Scale), FCanExecuteAction::CreateSP(this, &FSequencer::CanAddTransformKeysForSelectedObjects, EMovieSceneTransformChannel::Scale))
12365 Вызывает SequencerCommandBindings->MapAction( Commands.DeleteTransformKey, FExecuteAction::CreateSP(this, &FSequencer::OnDeleteTransformKeysForSelectedObjects, EMovieSceneTransformChannel::All), FCanExecuteAction::CreateSP(this, &FSequencer::CanDeleteTransformKeysForSelectedObjects, EMovieSceneTransformChannel::All))
12369 Вызывает SequencerCommandBindings->MapAction( Commands.DeleteTranslationKey, FExecuteAction::CreateSP(this, &FSequencer::OnDeleteTransformKeysForSelectedObjects, EMovieSceneTransformChannel::Translation), FCanExecuteAction::CreateSP(this, &FSequencer::CanDeleteTransformKeysForSelectedObjects, EMovieSceneTransformChannel::Translation))
12373 Вызывает SequencerCommandBindings->MapAction( Commands.DeleteRotationKey, FExecuteAction::CreateSP(this, &FSequencer::OnDeleteTransformKeysForSelectedObjects, EMovieSceneTransformChannel::Rotation), FCanExecuteAction::CreateSP(this, &FSequencer::CanDeleteTransformKeysForSelectedObjects, EMovieSceneTransformChannel::Rotation))
12377 Вызывает SequencerCommandBindings->MapAction( Commands.DeleteScaleKey, FExecuteAction::CreateSP(this, &FSequencer::OnDeleteTransformKeysForSelectedObjects, EMovieSceneTransformChannel::Scale), FCanExecuteAction::CreateSP(this, &FSequencer::CanDeleteTransformKeysForSelectedObjects, EMovieSceneTransformChannel::Scale))
12382 Вызывает SequencerCommandBindings->MapAction( Commands.SetKeyTime, FExecuteAction::CreateSP(this, &FSequencer::SetKeyTime), FCanExecuteAction::CreateSP(this, &FSequencer::CanSetKeyTime))
12386 Вызывает SequencerCommandBindings->MapAction( Commands.Rekey, FExecuteAction::CreateSP(this, &FSequencer::Rekey), FCanExecuteAction::CreateSP(this, &FSequencer::CanRekey))
12390 Вызывает SequencerCommandBindings->MapAction( Commands.SnapToFrame, FExecuteAction::CreateSP(this, &FSequencer::SnapToFrame), FCanExecuteAction::CreateSP(this, &FSequencer::CanSnapToFrame))
12395 Вызывает SequencerCommandBindings->MapAction( Commands.TogglePilotCamera, FExecuteAction::CreateSP(this, &FSequencer::OnTogglePilotCamera), FCanExecuteAction::CreateLambda( [] { return true; } ), FIsActionChecked::CreateSP(this, &FSequencer::IsPilotCamera))
12401 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleSimpleView, FExecuteAction::CreateSP(this, &FSequencer::ToggleSimpleView))
12406 Записывает в *SequencerSharedBindings значение *SequencerCommandBindings
12409 Вызывает SequencerCommandBindings->MapAction( FGenericCommands::Get().Cut, FExecuteAction::CreateSP(this, &FSequencer::CutSelection), FCanExecuteAction::CreateLambda(CanCutOrCopy) )
12415 Вызывает SequencerCommandBindings->MapAction( FGenericCommands::Get().Copy, FExecuteAction::CreateSP(this, &FSequencer::CopySelection), FCanExecuteAction::CreateLambda(CanCutOrCopy) )
12421 Вызывает SequencerCommandBindings->MapAction( FGenericCommands::Get().Duplicate, FExecuteAction::CreateSP(this, &FSequencer::DuplicateSelection), FCanExecuteAction::CreateLambda(CanDuplicate) )
12427 Вызывает SequencerCommandBindings->MapAction( FGenericCommands::Get().Delete, FExecuteAction::CreateSP( this, &FSequencer::DeleteSelectedItems ), FCanExecuteAction::CreateLambda(CanDelete))
12432 Вызывает SequencerCommandBindings->MapAction( Commands.TogglePlay, FExecuteAction::CreateSP(this, &FSequencer::TogglePlay))
12436 Вызывает SequencerCommandBindings->MapAction( Commands.PlayForward, FExecuteAction::CreateLambda([this] { OnPlayForward(false); }))
12440 Вызывает SequencerCommandBindings->MapAction( Commands.JumpToStart, FExecuteAction::CreateSP(this, &FSequencer::JumpToStart))
12444 Вызывает SequencerCommandBindings->MapAction( Commands.JumpToEnd, FExecuteAction::CreateSP(this, &FSequencer::JumpToEnd))
12448 Вызывает SequencerCommandBindings->MapAction( Commands.StepForward, FExecuteAction::CreateSP(this, &FSequencer::StepForward), EUIActionRepeatMode::RepeatEnabled)
12453 Вызывает SequencerCommandBindings->MapAction( Commands.StepBackward, FExecuteAction::CreateSP(this, &FSequencer::StepBackward), EUIActionRepeatMode::RepeatEnabled)
12458 Вызывает SequencerCommandBindings->MapAction( Commands.JumpForward, FExecuteAction::CreateSP(this, &FSequencer::JumpForward), EUIActionRepeatMode::RepeatEnabled)
12463 Вызывает SequencerCommandBindings->MapAction( Commands.JumpBackward, FExecuteAction::CreateSP(this, &FSequencer::JumpBackward), EUIActionRepeatMode::RepeatEnabled)
12468 Вызывает SequencerCommandBindings->MapAction( Commands.SetInterpolationCubicSmartAuto, FExecuteAction::CreateSP(this, &FSequencer::SetInterpTangentMode, ERichCurveInterpMode::RCIM_Cubic, ERichCurveTangentMode::RCTM_SmartAuto))
12472 Вызывает SequencerCommandBindings->MapAction( Commands.SetInterpolationCubicAuto, FExecuteAction::CreateSP(this, &FSequencer::SetInterpTangentMode, ERichCurveInterpMode::RCIM_Cubic, ERichCurveTangentMode::RCTM_Auto))
12476 Вызывает SequencerCommandBindings->MapAction( Commands.SetInterpolationCubicUser, FExecuteAction::CreateSP(this, &FSequencer::SetInterpTangentMode, ERichCurveInterpMode::RCIM_Cubic, ERichCurveTangentMode::RCTM_User))
12480 Вызывает SequencerCommandBindings->MapAction( Commands.SetInterpolationCubicBreak, FExecuteAction::CreateSP(this, &FSequencer::SetInterpTangentMode, ERichCurveInterpMode::RCIM_Cubic, ERichCurveTangentMode::RCTM_Break))
12484 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleWeightedTangents, FExecuteAction::CreateSP(this, &FSequencer::ToggleInterpTangentWeightMode))
12488 Вызывает SequencerCommandBindings->MapAction( Commands.SetInterpolationLinear, FExecuteAction::CreateSP(this, &FSequencer::SetInterpTangentMode, ERichCurveInterpMode::RCIM_Linear, ERichCurveTangentMode::RCTM_Auto))
12492 Вызывает SequencerCommandBindings->MapAction( Commands.SetInterpolationConstant, FExecuteAction::CreateSP(this, &FSequencer::SetInterpTangentMode, ERichCurveInterpMode::RCIM_Constant, ERichCurveTangentMode::RCTM_Auto))
12496 Вызывает SequencerCommandBindings->MapAction( Commands.ShuttleForward, FExecuteAction::CreateSP( this, &FSequencer::ShuttleForward ))
12500 Вызывает SequencerCommandBindings->MapAction( Commands.RestorePlaybackSpeed, FExecuteAction::CreateSP(this, &FSequencer::RestorePlaybackSpeed))
12504 Вызывает SequencerCommandBindings->MapAction( Commands.ShuttleBackward, FExecuteAction::CreateSP( this, &FSequencer::ShuttleBackward ))
12508 Вызывает SequencerCommandBindings->MapAction( Commands.Pause, FExecuteAction::CreateSP( this, &FSequencer::Pause ))
12512 Вызывает SequencerCommandBindings->MapAction( Commands.SetSelectionRangeEnd, FExecuteAction::CreateLambda([this]{ SetSelectionRangeEnd(GetLocalTime().Time); }))
12516 Вызывает SequencerCommandBindings->MapAction( Commands.SetSelectionRangeStart, FExecuteAction::CreateLambda([this]{ SetSelectionRangeStart(GetLocalTime().Time); }))
12520 Вызывает SequencerCommandBindings->MapAction( Commands.ClearSelectionRange, FExecuteAction::CreateLambda([this]{ ClearSelectionRange(); }), FCanExecuteAction::CreateLambda(IsSelectionRangeNonEmpty))
12525 Вызывает SequencerCommandBindings->MapAction( Commands.SelectKeysInSelectionRange, FExecuteAction::CreateSP(this, &FSequencer::SelectInSelectionRange, true, false, false), FCanExecuteAction::CreateLambda(IsSelectionRangeNonEmpty))
12530 Вызывает SequencerCommandBindings->MapAction( Commands.SelectSectionsInSelectionRange, FExecuteAction::CreateSP(this, &FSequencer::SelectInSelectionRange, false, true, false), FCanExecuteAction::CreateLambda(IsSelectionRangeNonEmpty))
12535 Вызывает SequencerCommandBindings->MapAction( Commands.SelectMarkersInSelectionRange, FExecuteAction::CreateSP(this, &FSequencer::SelectInSelectionRange, false, false, true), FCanExecuteAction::CreateLambda(IsSelectionRangeNonEmpty))
12540 Вызывает SequencerCommandBindings->MapAction( Commands.SelectAllInSelectionRange, FExecuteAction::CreateSP(this, &FSequencer::SelectInSelectionRange, true, true, true), FCanExecuteAction::CreateLambda(IsSelectionRangeNonEmpty))
12545 Вызывает SequencerCommandBindings->MapAction( Commands.SelectForward, FExecuteAction::CreateSP(this, &FSequencer::SelectForward))
12549 Вызывает SequencerCommandBindings->MapAction( Commands.SelectBackward, FExecuteAction::CreateSP(this, &FSequencer::SelectBackward))
12553 Вызывает SequencerCommandBindings->MapAction( Commands.SelectNone, FExecuteAction::CreateSP(this, &FSequencer::EmptySelection))
12557 Вызывает SequencerCommandBindings->MapAction( Commands.StepToNextShot, FExecuteAction::CreateSP( this, &FSequencer::StepToNextShot ) )
12561 Вызывает SequencerCommandBindings->MapAction( Commands.StepToPreviousShot, FExecuteAction::CreateSP( this, &FSequencer::StepToPreviousShot ) )
12565 Вызывает SequencerCommandBindings->MapAction( Commands.NavigateForward, FExecuteAction::CreateLambda([this] { NavigateForward(); }), FCanExecuteAction::CreateLambda([this] { return CanNavigateForward(); }))
12570 Вызывает SequencerCommandBindings->MapAction( Commands.NavigateBackward, FExecuteAction::CreateLambda([this] { NavigateBackward(); }), FCanExecuteAction::CreateLambda([this] { return CanNavigateBackward(); }))
12575 Вызывает SequencerCommandBindings->MapAction( Commands.SetStartPlaybackRange, FExecuteAction::CreateLambda([this] { SetPlaybackStart(); }) )
12579 Вызывает SequencerCommandBindings->MapAction( Commands.FocusPlaybackTime, FExecuteAction::CreateSP(this, &FSequencer::FocusPlaybackTime))
12583 Вызывает SequencerCommandBindings->MapAction( Commands.ResetViewRange, FExecuteAction::CreateSP( this, &FSequencer::ResetViewRange ) )
12587 Вызывает SequencerCommandBindings->MapAction( Commands.ZoomToFit, FExecuteAction::CreateSP( this, &FSequencer::ZoomToFit ) )
12591 Вызывает SequencerCommandBindings->MapAction( Commands.ZoomToFitSelectionRange, FExecuteAction::CreateSP( this, &FSequencer::ZoomToFitSelectionRange) )
12595 Вызывает SequencerCommandBindings->MapAction( Commands.ZoomInViewRange, FExecuteAction::CreateSP( this, &FSequencer::ZoomInViewRange ), FCanExecuteAction(), EUIActionRepeatMode::RepeatEnabled )
12601 Вызывает SequencerCommandBindings->MapAction( Commands.ZoomOutViewRange, FExecuteAction::CreateSP( this, &FSequencer::ZoomOutViewRange ), FCanExecuteAction(), EUIActionRepeatMode::RepeatEnabled )
12607 Вызывает SequencerCommandBindings->MapAction( Commands.SetEndPlaybackRange, FExecuteAction::CreateLambda([this] { SetPlaybackEnd(); }) )
12611 Вызывает SequencerCommandBindings->MapAction( Commands.SetSelectionRangeToNextShot, FExecuteAction::CreateSP( this, &FSequencer::SetSelectionRangeToShot, true ), FCanExecuteAction::CreateSP( this, &FSequencer::IsViewingRootSequence ) )
12616 Вызывает SequencerCommandBindings->MapAction( Commands.SetSelectionRangeToPreviousShot, FExecuteAction::CreateSP( this, &FSequencer::SetSelectionRangeToShot, false ), FCanExecuteAction::CreateSP( this, &FSequencer::IsViewingRootSequence ) )
12621 Вызывает SequencerCommandBindings->MapAction( Commands.SetPlaybackRangeToAllShots, FExecuteAction::CreateSP( this, &FSequencer::SetPlaybackRangeToAllShots ), FCanExecuteAction::CreateSP( this, &FSequencer::IsViewingRootSequence ) )
12626 Вызывает SequencerCommandBindings->MapAction( Commands.RefreshUI, FExecuteAction::CreateSP( this, &FSequencer::RefreshUI))
12630 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleLimitViewportSelection, FExecuteAction::CreateSP(this, &FSequencer::ToggleLimitViewportSelection), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FSequencer::IsViewportSelectionLimited))
12636 Если (HostCapabilities.bSupportsSidebar)
12638   Вызывает SequencerCommandBindings->MapAction( Commands.ToggleSidebarVisible, FExecuteAction::CreateSP(this, &FSequencer::ToggleSidebar), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FSequencer::IsSidebarVisible))
12644   Вызывает SequencerCommandBindings->MapAction( Commands.ToggleSelectionDetailsPoppedOut, FExecuteAction::CreateSP(this, &FSequencer::ToggleSelectionDetailsPoppedOut), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FSequencer::IsSelectionDetailsPoppedOut))
12651 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleSidebarSelectionDrawerOpen, FExecuteAction::CreateSP(this, &FSequencer::ToggleSidebarSelectionDrawer))
12655 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleSidebarDrawerDock, FExecuteAction::CreateSP(this, &FSequencer::ToggleSidebarDrawerDocked))
12659 Вызывает SequencerCommandBindings->MapAction( Commands.AlignSelectionToPlayhead, FExecuteAction::CreateSP(this, &FSequencer::AlignSelectionToPlayhead), FCanExecuteAction::CreateSP(this, &FSequencer::CanAlignSelectionToPlayhead))
12664 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleTrackSelectionPin, FExecuteAction::CreateSP(this, &FSequencer::ToggleTrackSelectionPin))
12668 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleTrackSelectionLock, FExecuteAction::CreateSP(this, &FSequencer::ToggleTrackSelectionLock))
12672 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleTrackSelectionDeactive, FExecuteAction::CreateSP(this, &FSequencer::ToggleTrackSelectionDeactive))
12676 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleTrackSelectionMute, FExecuteAction::CreateSP(this, &FSequencer::ToggleTrackSelectionMute))
12680 Вызывает SequencerCommandBindings->MapAction( Commands.ToggleTrackSelectionSolo, FExecuteAction::CreateSP(this, &FSequencer::ToggleTrackSelectionSolo))
12685 Вызывает SequencerWidget->BindCommands(SequencerCommandBindings)
12687 Вызывает ViewModel->GetOutlinerFilterArea()->BindCommands(SequencerCommandBindings)
12691 Если (FSequencerCurveEditorApp* CurveEditorIntegration = FSequencerCurveEditorApp::Get(*this))
12696   Вызывает CurveEditorIntegration->BindCommands()
```

<a id="sym-1091860"></a>

## FSequencer::BindCommands::__anon4dfadc5b2802

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11647 · function

```
FSequencer::BindCommands::__anon4dfadc5b2802
```

Лямбда AST · строки 11647–11647

```
11647 Захват лямбды — [this]
11647 Вызывает JumpToNextKey()
```

<a id="sym-1091861"></a>

## FSequencer::BindCommands::__anon4dfadc5b2902

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11651 · function

```
FSequencer::BindCommands::__anon4dfadc5b2902
```

Лямбда AST · строки 11651–11651

```
11651 Захват лямбды — [this]
11651 Вызывает JumpToPreviousKey()
```

<a id="sym-1091862"></a>

## FSequencer::BindCommands::__anon4dfadc5b2a02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11669 · function

```
FSequencer::BindCommands::__anon4dfadc5b2a02
```

Лямбда AST · строки 11669–11669

```
11669 Захват лямбды — [this]
11669 Вызывает Settings->SetShowMarkedFrames(!Settings->GetShowMarkedFrames())
```

<a id="sym-1091863"></a>

## FSequencer::BindCommands::__anon4dfadc5b2b02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11670 · function

```
FSequencer::BindCommands::__anon4dfadc5b2b02
```

Лямбда AST · строки 11670–11670

```
11670 Захват лямбды — []
11670 Возвращает true
```

<a id="sym-1091864"></a>

## FSequencer::BindCommands::__anon4dfadc5b2c02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11671 · function

```
FSequencer::BindCommands::__anon4dfadc5b2c02
```

Лямбда AST · строки 11671–11671

```
11671 Захват лямбды — [this]
11671 Возвращает Settings->GetShowMarkedFrames()
```

<a id="sym-1091865"></a>

## FSequencer::BindCommands::__anon4dfadc5b2d02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11676 · function

```
FSequencer::BindCommands::__anon4dfadc5b2d02
```

Лямбда AST · строки 11676–11676

```
11676 Захват лямбды — [this]
11676 Возвращает GetFocusedMovieSceneSequence() != nullptr
```

<a id="sym-1091866"></a>

## FSequencer::BindCommands::__anon4dfadc5b2e02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11677 · function

```
FSequencer::BindCommands::__anon4dfadc5b2e02
```

Лямбда AST · строки 11677–11677

```
11677 Захват лямбды — [this]
11677 Возвращает GetFocusedMovieSceneSequence()->GetMovieScene()->GetGloballyShowMarkedFrames()
```

<a id="sym-1091867"></a>

## FSequencer::BindCommands::__anon4dfadc5b2f02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11685 · function

```
FSequencer::BindCommands::__anon4dfadc5b2f02
```

Лямбда AST · строки 11685–11685

```
11685 Захват лямбды — [this]
11685 Вызывает Settings->SetAutoExpandNodesOnSelection(!Settings->GetAutoExpandNodesOnSelection())
```

<a id="sym-1091868"></a>

## FSequencer::BindCommands::__anon4dfadc5b3002

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11686 · function

```
FSequencer::BindCommands::__anon4dfadc5b3002
```

Лямбда AST · строки 11686–11686

```
11686 Захват лямбды — []
11686 Возвращает true
```

<a id="sym-1091869"></a>

## FSequencer::BindCommands::__anon4dfadc5b3102

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11687 · function

```
FSequencer::BindCommands::__anon4dfadc5b3102
```

Лямбда AST · строки 11687–11687

```
11687 Захват лямбды — [this]
11687 Возвращает Settings->GetAutoExpandNodesOnSelection()
```

<a id="sym-1091870"></a>

## FSequencer::BindCommands::__anon4dfadc5b3202

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11691 · function

```
FSequencer::BindCommands::__anon4dfadc5b3202
```

Лямбда AST · строки 11691–11691

```
11691 Захват лямбды — [this]
11691 Вызывает Settings->SetAutoExpandCurveEditorOnSelection(!Settings->GetAutoExpandCurveEditorOnSelection())
```

<a id="sym-1091871"></a>

## FSequencer::BindCommands::__anon4dfadc5b3302

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11692 · function

```
FSequencer::BindCommands::__anon4dfadc5b3302
```

Лямбда AST · строки 11692–11692

```
11692 Захват лямбды — []
11692 Возвращает true
```

<a id="sym-1091872"></a>

## FSequencer::BindCommands::__anon4dfadc5b3402

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11693 · function

```
FSequencer::BindCommands::__anon4dfadc5b3402
```

Лямбда AST · строки 11693–11693

```
11693 Захват лямбды — [this]
11693 Возвращает Settings->GetAutoExpandCurveEditorOnSelection()
```

<a id="sym-1091873"></a>

## FSequencer::BindCommands::__anon4dfadc5b3502

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11697 · function

```
FSequencer::BindCommands::__anon4dfadc5b3502
```

Лямбда AST · строки 11697–11697

```
11697 Захват лямбды — [this]
11697 Вызывает Settings->SetRestoreOriginalViewportOnCameraCutUnlock(!Settings->GetRestoreOriginalViewportOnCameraCutUnlock())
```

<a id="sym-1091874"></a>

## FSequencer::BindCommands::__anon4dfadc5b3602

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11698 · function

```
FSequencer::BindCommands::__anon4dfadc5b3602
```

Лямбда AST · строки 11698–11698

```
11698 Захват лямбды — []
11698 Возвращает true
```

<a id="sym-1091875"></a>

## FSequencer::BindCommands::__anon4dfadc5b3702

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11699 · function

```
FSequencer::BindCommands::__anon4dfadc5b3702
```

Лямбда AST · строки 11699–11699

```
11699 Захват лямбды — [this]
11699 Возвращает Settings->GetRestoreOriginalViewportOnCameraCutUnlock()
```

<a id="sym-1091876"></a>

## FSequencer::BindCommands::__anon4dfadc5b3802

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11703 · function

```
FSequencer::BindCommands::__anon4dfadc5b3802
```

Лямбда AST · строки 11703–11703

```
11703 Захват лямбды — [this]
11703 Вызывает TracksSettings->SetPreviewCameraCutsInSimulate(!TracksSettings->GetPreviewCameraCutsInSimulate())
```

<a id="sym-1091877"></a>

## FSequencer::BindCommands::__anon4dfadc5b3902

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11704 · function

```
FSequencer::BindCommands::__anon4dfadc5b3902
```

Лямбда AST · строки 11704–11704

```
11704 Захват лямбды — []
11704 Возвращает true
```

<a id="sym-1091878"></a>

## FSequencer::BindCommands::__anon4dfadc5b3a02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11705 · function

```
FSequencer::BindCommands::__anon4dfadc5b3a02
```

Лямбда AST · строки 11705–11705

```
11705 Захват лямбды — [this]
11705 Возвращает TracksSettings->GetPreviewCameraCutsInSimulate()
```

<a id="sym-1091879"></a>

## FSequencer::BindCommands::__anon4dfadc5b3b02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11742 · function

```
FSequencer::BindCommands::__anon4dfadc5b3b02
```

Лямбда AST · строки 11742–11742

```
11742 Захват лямбды — [this]
11742 Возвращает MovieSceneToolHelpers::CanTrimSectionLeft(this->ViewModel->GetSelection()->GetSelectedSections(), GetLocalTime())
```

<a id="sym-1091880"></a>

## FSequencer::BindCommands::__anon4dfadc5b3c02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11747 · function

```
FSequencer::BindCommands::__anon4dfadc5b3c02
```

Лямбда AST · строки 11747–11747

```
11747 Захват лямбды — [this]
11747 Возвращает MovieSceneToolHelpers::CanTrimSectionRight(this->ViewModel->GetSelection()->GetSelectedSections(), GetLocalTime())
```

<a id="sym-1091881"></a>

## FSequencer::BindCommands::__anon4dfadc5b3d02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11760 · function

```
FSequencer::BindCommands::__anon4dfadc5b3d02
```

Лямбда AST · строки 11760–11760

```
11760 Захват лямбды — [this]
11760 Возвращает MovieSceneToolHelpers::CanSplitSection(this->ViewModel->GetSelection()->GetSelectedSections(), GetLocalTime())
```

<a id="sym-1091882"></a>

## FSequencer::BindCommands::__anon4dfadc5b3e02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11763 · function

```
FSequencer::BindCommands::__anon4dfadc5b3e02
```

Лямбда AST · строки 11763–11781

```
11763 Захват лямбды — [this]
11764 Объявляет — UMovieSceneSequence* Sequence = GetFocusedMovieSceneSequence();
11765 Если (!Sequence || !Sequence->AllowsSpawnableObjects())
11767   Возвращает false
11770 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
11772 Перебор — for (FViewModelPtr Possessable : ViewModel->GetSelection()->Outliner.Filter<FPossessableModel>())
11774   Объявляет — FViewModelPtr Parent = Possessable->GetParent();
11775   Если (!Parent || !Parent->IsA<IObjectBindingExtension>())
11777     Возвращает true
11780 Возвращает false
```

<a id="sym-1091883"></a>

## FSequencer::BindCommands::__anon4dfadc5b3f02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11784 · function

```
FSequencer::BindCommands::__anon4dfadc5b3f02
```

Лямбда AST · строки 11784–11795

```
11784 Захват лямбды — [this]
11785 Объявляет — UMovieScene* MovieScene = GetFocusedMovieSceneSequence()->GetMovieScene();
11787 Перебор — for (TViewModelPtr<IObjectBindingExtension> ObjectBindingNode : ViewModel->GetSelection()->Outliner.Filter<IObjectBindingExtension>())
11789   Если (SpawnRegister->CanConvertToPossessable(ObjectBindingNode->GetObjectGuid(), GetFocusedTemplateID(), GetSharedPlaybackState()))
11791     Возвращает true
11794 Возвращает false
```

<a id="sym-1091884"></a>

## FSequencer::BindCommands::__anon4dfadc5b4002

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11797 · function

```
FSequencer::BindCommands::__anon4dfadc5b4002
```

Лямбда AST · строки 11797–11809

```
11797 Захват лямбды — [this]
11798 Перебор — for (TViewModelPtr<FSectionModel> SectionModel : ViewModel->GetSelection()->TrackArea.Filter<FSectionModel>())
11800   Если (UMovieSceneSection* Section = SectionModel->GetSection())
11802     Если (UObject* ObjectToFocus = Section->GetSourceObject())
11804       Возвращает true
11808 Возвращает false
```

<a id="sym-1091885"></a>

## FSequencer::BindCommands::__anon4dfadc5b4102

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11823 · function

```
FSequencer::BindCommands::__anon4dfadc5b4102
```

Лямбда AST · строки 11823–11834

```
11823 Захват лямбды — [this]
11824 Объявляет — UMovieSceneSequence* MovieSceneSequence = GetFocusedMovieSceneSequence();
11826 Перебор — for (TViewModelPtr<IObjectBindingExtension> ObjectBindingNode : ViewModel->GetSelection()->Outliner.Filter<IObjectBindingExtension>())
11828   Если (MovieSceneHelpers::IsBoundToAnySpawnable(MovieSceneSequence, ObjectBindingNode->GetObjectGuid(), GetSharedPlaybackState()))
11830     Возвращает true
11833 Возвращает false
```

<a id="sym-1091886"></a>

## FSequencer::BindCommands::__anon4dfadc5b4202

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11849 · function

```
FSequencer::BindCommands::__anon4dfadc5b4202
```

Лямбда AST · строки 11849–11849

```
11849 Захват лямбды — [this]
11849 Вызывает Settings->SetAutoChangeMode( EAutoChangeMode::AutoKey )
```

<a id="sym-1091887"></a>

## FSequencer::BindCommands::__anon4dfadc5b4302

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11850 · function

```
FSequencer::BindCommands::__anon4dfadc5b4302
```

Лямбда AST · строки 11850–11850

```
11850 Захват лямбды — [this]
11850 Возвращает Settings->GetAllowEditsMode() != EAllowEditsMode::AllowLevelEditsOnly
```

<a id="sym-1091888"></a>

## FSequencer::BindCommands::__anon4dfadc5b4402

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11851 · function

```
FSequencer::BindCommands::__anon4dfadc5b4402
```

Лямбда AST · строки 11851–11851

```
11851 Захват лямбды — [this]
11851 Возвращает Settings->GetAutoChangeMode() == EAutoChangeMode::AutoKey
```

<a id="sym-1091889"></a>

## FSequencer::BindCommands::__anon4dfadc5b4502

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11855 · function

```
FSequencer::BindCommands::__anon4dfadc5b4502
```

Лямбда AST · строки 11855–11855

```
11855 Захват лямбды — [this]
11855 Вызывает Settings->SetAutoChangeMode(EAutoChangeMode::AutoTrack)
```

<a id="sym-1091890"></a>

## FSequencer::BindCommands::__anon4dfadc5b4602

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11856 · function

```
FSequencer::BindCommands::__anon4dfadc5b4602
```

Лямбда AST · строки 11856–11856

```
11856 Захват лямбды — [this]
11856 Возвращает Settings->GetAllowEditsMode() != EAllowEditsMode::AllowLevelEditsOnly
```

<a id="sym-1091891"></a>

## FSequencer::BindCommands::__anon4dfadc5b4702

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11857 · function

```
FSequencer::BindCommands::__anon4dfadc5b4702
```

Лямбда AST · строки 11857–11857

```
11857 Захват лямбды — [this]
11857 Возвращает Settings->GetAutoChangeMode() == EAutoChangeMode::AutoTrack
```

<a id="sym-1091892"></a>

## FSequencer::BindCommands::__anon4dfadc5b4802

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11861 · function

```
FSequencer::BindCommands::__anon4dfadc5b4802
```

Лямбда AST · строки 11861–11861

```
11861 Захват лямбды — [this]
11861 Вызывает Settings->SetAutoChangeMode(EAutoChangeMode::All)
```

<a id="sym-1091893"></a>

## FSequencer::BindCommands::__anon4dfadc5b4902

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11862 · function

```
FSequencer::BindCommands::__anon4dfadc5b4902
```

Лямбда AST · строки 11862–11862

```
11862 Захват лямбды — [this]
11862 Возвращает Settings->GetAllowEditsMode() != EAllowEditsMode::AllowLevelEditsOnly
```

<a id="sym-1091894"></a>

## FSequencer::BindCommands::__anon4dfadc5b4a02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11863 · function

```
FSequencer::BindCommands::__anon4dfadc5b4a02
```

Лямбда AST · строки 11863–11863

```
11863 Захват лямбды — [this]
11863 Возвращает Settings->GetAutoChangeMode() == EAutoChangeMode::All
```

<a id="sym-1091895"></a>

## FSequencer::BindCommands::__anon4dfadc5b4b02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11867 · function

```
FSequencer::BindCommands::__anon4dfadc5b4b02
```

Лямбда AST · строки 11867–11867

```
11867 Захват лямбды — [this]
11867 Вызывает Settings->SetAutoChangeMode(EAutoChangeMode::None)
```

<a id="sym-1091896"></a>

## FSequencer::BindCommands::__anon4dfadc5b4c02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11868 · function

```
FSequencer::BindCommands::__anon4dfadc5b4c02
```

Лямбда AST · строки 11868–11868

```
11868 Захват лямбды — [this]
11868 Возвращает Settings->GetAllowEditsMode() != EAllowEditsMode::AllowLevelEditsOnly
```

<a id="sym-1091897"></a>

## FSequencer::BindCommands::__anon4dfadc5b4d02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11869 · function

```
FSequencer::BindCommands::__anon4dfadc5b4d02
```

Лямбда AST · строки 11869–11869

```
11869 Захват лямбды — [this]
11869 Возвращает Settings->GetAutoChangeMode() == EAutoChangeMode::None
```

<a id="sym-1091898"></a>

## FSequencer::BindCommands::__anon4dfadc5b4e02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11873 · function

```
FSequencer::BindCommands::__anon4dfadc5b4e02
```

Лямбда AST · строки 11873–11873

```
11873 Захват лямбды — [this]
11873 Вызывает Settings->SetAllowEditsMode( EAllowEditsMode::AllEdits )
```

<a id="sym-1091899"></a>

## FSequencer::BindCommands::__anon4dfadc5b4f02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11874 · function

```
FSequencer::BindCommands::__anon4dfadc5b4f02
```

Лямбда AST · строки 11874–11874

```
11874 Захват лямбды — []
11874 Возвращает true
```

<a id="sym-1091900"></a>

## FSequencer::BindCommands::__anon4dfadc5b5002

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11875 · function

```
FSequencer::BindCommands::__anon4dfadc5b5002
```

Лямбда AST · строки 11875–11875

```
11875 Захват лямбды — [this]
11875 Возвращает Settings->GetAllowEditsMode() == EAllowEditsMode::AllEdits
```

<a id="sym-1091901"></a>

## FSequencer::BindCommands::__anon4dfadc5b5102

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11879 · function

```
FSequencer::BindCommands::__anon4dfadc5b5102
```

Лямбда AST · строки 11879–11879

```
11879 Захват лямбды — [this]
11879 Вызывает Settings->SetAllowEditsMode(EAllowEditsMode::AllowSequencerEditsOnly)
```

<a id="sym-1091902"></a>

## FSequencer::BindCommands::__anon4dfadc5b5202

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11880 · function

```
FSequencer::BindCommands::__anon4dfadc5b5202
```

Лямбда AST · строки 11880–11880

```
11880 Захват лямбды — []
11880 Возвращает true
```

<a id="sym-1091903"></a>

## FSequencer::BindCommands::__anon4dfadc5b5302

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11881 · function

```
FSequencer::BindCommands::__anon4dfadc5b5302
```

Лямбда AST · строки 11881–11881

```
11881 Захват лямбды — [this]
11881 Возвращает Settings->GetAllowEditsMode() == EAllowEditsMode::AllowSequencerEditsOnly
```

<a id="sym-1091904"></a>

## FSequencer::BindCommands::__anon4dfadc5b5402

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11885 · function

```
FSequencer::BindCommands::__anon4dfadc5b5402
```

Лямбда AST · строки 11885–11885

```
11885 Захват лямбды — [this]
11885 Вызывает Settings->SetAllowEditsMode(EAllowEditsMode::AllowLevelEditsOnly)
```

<a id="sym-1091905"></a>

## FSequencer::BindCommands::__anon4dfadc5b5502

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11886 · function

```
FSequencer::BindCommands::__anon4dfadc5b5502
```

Лямбда AST · строки 11886–11886

```
11886 Захват лямбды — []
11886 Возвращает true
```

<a id="sym-1091906"></a>

## FSequencer::BindCommands::__anon4dfadc5b5602

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11887 · function

```
FSequencer::BindCommands::__anon4dfadc5b5602
```

Лямбда AST · строки 11887–11887

```
11887 Захват лямбды — [this]
11887 Возвращает Settings->GetAllowEditsMode() == EAllowEditsMode::AllowLevelEditsOnly
```

<a id="sym-1091907"></a>

## FSequencer::BindCommands::__anon4dfadc5b5702

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11891 · function

```
FSequencer::BindCommands::__anon4dfadc5b5702
```

Лямбда AST · строки 11891–11891

```
11891 Захват лямбды — [this]
11891 Вызывает Settings->SetAutoChangeMode(Settings->GetAutoChangeMode() == EAutoChangeMode::None ? EAutoChangeMode::AutoKey : EAutoChangeMode::None)
```

<a id="sym-1091908"></a>

## FSequencer::BindCommands::__anon4dfadc5b5802

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11892 · function

```
FSequencer::BindCommands::__anon4dfadc5b5802
```

Лямбда AST · строки 11892–11892

```
11892 Захват лямбды — [this]
11892 Возвращает Settings->GetAllowEditsMode() != EAllowEditsMode::AllowLevelEditsOnly
```

<a id="sym-1091909"></a>

## FSequencer::BindCommands::__anon4dfadc5b5902

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11893 · function

```
FSequencer::BindCommands::__anon4dfadc5b5902
```

Лямбда AST · строки 11893–11893

```
11893 Захват лямбды — [this]
11893 Возвращает Settings->GetAutoChangeMode() == EAutoChangeMode::AutoKey
```

<a id="sym-1091910"></a>

## FSequencer::BindCommands::__anon4dfadc5b5a02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11897 · function

```
FSequencer::BindCommands::__anon4dfadc5b5a02
```

Лямбда AST · строки 11897–11897

```
11897 Захват лямбды — [this]
11897 Вызывает Settings->SetKeyGroupMode(EKeyGroupMode::KeyChanged)
```

<a id="sym-1091911"></a>

## FSequencer::BindCommands::__anon4dfadc5b5b02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11898 · function

```
FSequencer::BindCommands::__anon4dfadc5b5b02
```

Лямбда AST · строки 11898–11898

```
11898 Захват лямбды — []
11898 Возвращает true
```

<a id="sym-1091912"></a>

## FSequencer::BindCommands::__anon4dfadc5b5c02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11899 · function

```
FSequencer::BindCommands::__anon4dfadc5b5c02
```

Лямбда AST · строки 11899–11899

```
11899 Захват лямбды — [this]
11899 Возвращает Settings->GetKeyGroupMode() == EKeyGroupMode::KeyChanged
```

<a id="sym-1091913"></a>

## FSequencer::BindCommands::__anon4dfadc5b5d02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11903 · function

```
FSequencer::BindCommands::__anon4dfadc5b5d02
```

Лямбда AST · строки 11903–11903

```
11903 Захват лямбды — [this]
11903 Вызывает Settings->SetKeyGroupMode(EKeyGroupMode::KeyGroup)
```

<a id="sym-1091914"></a>

## FSequencer::BindCommands::__anon4dfadc5b5e02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11904 · function

```
FSequencer::BindCommands::__anon4dfadc5b5e02
```

Лямбда AST · строки 11904–11904

```
11904 Захват лямбды — []
11904 Возвращает true
```

<a id="sym-1091915"></a>

## FSequencer::BindCommands::__anon4dfadc5b5f02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11905 · function

```
FSequencer::BindCommands::__anon4dfadc5b5f02
```

Лямбда AST · строки 11905–11905

```
11905 Захват лямбды — [this]
11905 Возвращает Settings->GetKeyGroupMode() == EKeyGroupMode::KeyGroup
```

<a id="sym-1091916"></a>

## FSequencer::BindCommands::__anon4dfadc5b6002

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11909 · function

```
FSequencer::BindCommands::__anon4dfadc5b6002
```

Лямбда AST · строки 11909–11909

```
11909 Захват лямбды — [this]
11909 Вызывает Settings->SetKeyGroupMode(EKeyGroupMode::KeyAll)
```

<a id="sym-1091917"></a>

## FSequencer::BindCommands::__anon4dfadc5b6102

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11910 · function

```
FSequencer::BindCommands::__anon4dfadc5b6102
```

Лямбда AST · строки 11910–11910

```
11910 Захват лямбды — []
11910 Возвращает true
```

<a id="sym-1091918"></a>

## FSequencer::BindCommands::__anon4dfadc5b6202

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11911 · function

```
FSequencer::BindCommands::__anon4dfadc5b6202
```

Лямбда AST · строки 11911–11911

```
11911 Захват лямбды — [this]
11911 Возвращает Settings->GetKeyGroupMode() == EKeyGroupMode::KeyAll
```

<a id="sym-1091919"></a>

## FSequencer::BindCommands::__anon4dfadc5b6302

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11928 · function

```
FSequencer::BindCommands::__anon4dfadc5b6302
```

Лямбда AST · строки 11928–11928

```
11928 Захват лямбды — [this]
11928 Возвращает GetFocusedMovieSceneSequence() != nullptr
```

<a id="sym-1091920"></a>

## FSequencer::BindCommands::__anon4dfadc5b6402

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11933 · function

```
FSequencer::BindCommands::__anon4dfadc5b6402
```

Лямбда AST · строки 11933–11933

```
11933 Захват лямбды — [this]
11933 Вызывает Settings->SetAutoScrollEnabled( !Settings->GetAutoScrollEnabled() )
```

<a id="sym-1091921"></a>

## FSequencer::BindCommands::__anon4dfadc5b6502

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11934 · function

```
FSequencer::BindCommands::__anon4dfadc5b6502
```

Лямбда AST · строки 11934–11934

```
11934 Захват лямбды — []
11934 Возвращает true
```

<a id="sym-1091922"></a>

## FSequencer::BindCommands::__anon4dfadc5b6602

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11935 · function

```
FSequencer::BindCommands::__anon4dfadc5b6602
```

Лямбда AST · строки 11935–11935

```
11935 Захват лямбды — [this]
11935 Возвращает Settings->GetAutoScrollEnabled()
```

<a id="sym-1091923"></a>

## FSequencer::BindCommands::__anon4dfadc5b6702

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11948 · function

```
FSequencer::BindCommands::__anon4dfadc5b6702
```

Лямбда AST · строки 11948–11951

```
11948 Захват лямбды — [this]
11949 Вызывает Settings->SetShowLayerBars( !Settings->GetShowLayerBars() )
11950 Вызывает RefreshUI()
```

<a id="sym-1091924"></a>

## FSequencer::BindCommands::__anon4dfadc5b6802

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11952 · function

```
FSequencer::BindCommands::__anon4dfadc5b6802
```

Лямбда AST · строки 11952–11952

```
11952 Захват лямбды — []
11952 Возвращает true
```

<a id="sym-1091925"></a>

## FSequencer::BindCommands::__anon4dfadc5b6902

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11953 · function

```
FSequencer::BindCommands::__anon4dfadc5b6902
```

Лямбда AST · строки 11953–11953

```
11953 Захват лямбды — [this]
11953 Возвращает Settings->GetShowLayerBars()
```

<a id="sym-1091926"></a>

## FSequencer::BindCommands::__anon4dfadc5b6a02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11957 · function

```
FSequencer::BindCommands::__anon4dfadc5b6a02
```

Лямбда AST · строки 11957–11960

```
11957 Захват лямбды — [this]
11958 Вызывает Settings->SetShowKeyBars( !Settings->GetShowKeyBars() )
11959 Вызывает RefreshUI()
```

<a id="sym-1091927"></a>

## FSequencer::BindCommands::__anon4dfadc5b6b02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11961 · function

```
FSequencer::BindCommands::__anon4dfadc5b6b02
```

Лямбда AST · строки 11961–11961

```
11961 Захват лямбды — []
11961 Возвращает true
```

<a id="sym-1091928"></a>

## FSequencer::BindCommands::__anon4dfadc5b6c02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11962 · function

```
FSequencer::BindCommands::__anon4dfadc5b6c02
```

Лямбда AST · строки 11962–11962

```
11962 Захват лямбды — [this]
11962 Возвращает Settings->GetShowKeyBars()
```

<a id="sym-1091929"></a>

## FSequencer::BindCommands::__anon4dfadc5b6d02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11966 · function

```
FSequencer::BindCommands::__anon4dfadc5b6d02
```

Лямбда AST · строки 11966–11968

```
11966 Захват лямбды — [this]
11967 Вызывает Settings->SetShowChannelColors( !Settings->GetShowChannelColors() )
```

<a id="sym-1091930"></a>

## FSequencer::BindCommands::__anon4dfadc5b6e02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11969 · function

```
FSequencer::BindCommands::__anon4dfadc5b6e02
```

Лямбда AST · строки 11969–11969

```
11969 Захват лямбды — []
11969 Возвращает true
```

<a id="sym-1091931"></a>

## FSequencer::BindCommands::__anon4dfadc5b6f02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11970 · function

```
FSequencer::BindCommands::__anon4dfadc5b6f02
```

Лямбда AST · строки 11970–11970

```
11970 Захват лямбды — [this]
11970 Возвращает Settings->GetShowChannelColors()
```

<a id="sym-1091932"></a>

## FSequencer::BindCommands::__anon4dfadc5b7002

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11974 · function

```
FSequencer::BindCommands::__anon4dfadc5b7002
```

Лямбда AST · строки 11974–11976

```
11974 Захват лямбды — [this]
11975 Вызывает Settings->SetShowInfoButton(!Settings->GetShowInfoButton())
```

<a id="sym-1091933"></a>

## FSequencer::BindCommands::__anon4dfadc5b7102

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11977 · function

```
FSequencer::BindCommands::__anon4dfadc5b7102
```

Лямбда AST · строки 11977–11977

```
11977 Захват лямбды — []
11977 Возвращает true
```

<a id="sym-1091934"></a>

## FSequencer::BindCommands::__anon4dfadc5b7202

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11978 · function

```
FSequencer::BindCommands::__anon4dfadc5b7202
```

Лямбда AST · строки 11978–11978

```
11978 Захват лямбды — [this]
11978 Возвращает Settings->GetShowInfoButton()
```

<a id="sym-1091935"></a>

## FSequencer::BindCommands::__anon4dfadc5b7302

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 11982 · function

```
FSequencer::BindCommands::__anon4dfadc5b7302
```

Лямбда AST · строки 11982–12017

```
11982 Захват лямбды — [this]
11984 Объявляет — const UEnum* FrameNumberDisplayEnum = StaticEnum<EFrameNumberDisplayFormats>();
11985 Вызывает check(FrameNumberDisplayEnum)
11987 Объявляет — uint8 NextIndex = (uint8)Settings->GetTimeDisplayFormat() + 1;
11988 Если (NextIndex >= FrameNumberDisplayEnum->NumEnums() - 1)
11990   Записывает в NextIndex значение 0
11993 Цикл с условием — while (FrameNumberDisplayEnum->HasMetaData(TEXT("Hidden"), NextIndex))
11995   Операция — NextIndex++
11997   Если (NextIndex >= FrameNumberDisplayEnum->NumEnums() - 1)
11999     Записывает в NextIndex значение 0
12003 Объявляет — EFrameNumberDisplayFormats NextFormat = (EFrameNumberDisplayFormats)(NextIndex);
12007 Объявляет — bool bCanShowDropFrameTimecode = FTimecode::UseDropFormatTimecode(GetFocusedDisplayRate());
12008 Если (bCanShowDropFrameTimecode && NextFormat == EFrameNumberDisplayFormats::NonDropFrameTimecode)
12010   Записывает в NextFormat значение EFrameNumberDisplayFormats::DropFrameTimecode
12012 Иначе
12012   Если (!bCanShowDropFrameTimecode && NextFormat == EFrameNumberDisplayFormats::DropFrameTimecode)
12014     Записывает в NextFormat значение EFrameNumberDisplayFormats::Seconds
12016 Вызывает Settings->SetTimeDisplayFormat( NextFormat )
```

<a id="sym-1091936"></a>

## FSequencer::BindCommands::__anon4dfadc5b7402

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12018 · function

```
FSequencer::BindCommands::__anon4dfadc5b7402
```

Лямбда AST · строки 12018–12018

```
12018 Захват лямбды — []
12018 Возвращает true
```

<a id="sym-1091937"></a>

## FSequencer::BindCommands::__anon4dfadc5b7502

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12022 · function

```
FSequencer::BindCommands::__anon4dfadc5b7502
```

Лямбда AST · строки 12022–12022

```
12022 Захват лямбды — [this]
12022 Вызывает SequencerWidget->ToggleTransportControlsVisible()
```

<a id="sym-1091938"></a>

## FSequencer::BindCommands::__anon4dfadc5b7602

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12024 · function

```
FSequencer::BindCommands::__anon4dfadc5b7602
```

Лямбда AST · строки 12024–12024

```
12024 Захват лямбды — [this]
12024 Возвращает SequencerWidget->IsTransportControlsVisible()
```

<a id="sym-1091939"></a>

## FSequencer::BindCommands::__anon4dfadc5b7702

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12028 · function

```
FSequencer::BindCommands::__anon4dfadc5b7702
```

Лямбда AST · строки 12028–12028

```
12028 Захват лямбды — [this]
12028 Вызывает SequencerWidget->ToggleTransportControlsPoppedOut()
```

<a id="sym-1091940"></a>

## FSequencer::BindCommands::__anon4dfadc5b7802

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12029 · function

```
FSequencer::BindCommands::__anon4dfadc5b7802
```

Лямбда AST · строки 12029–12029

```
12029 Захват лямбды — [this]
12029 Возвращает Settings->ShouldShowTransportControls()
```

<a id="sym-1091941"></a>

## FSequencer::BindCommands::__anon4dfadc5b7902

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12030 · function

```
FSequencer::BindCommands::__anon4dfadc5b7902
```

Лямбда AST · строки 12030–12030

```
12030 Захват лямбды — [this]
12030 Возвращает Settings->ShouldRestoreTransportControlsPoppedOut()
```

<a id="sym-1091942"></a>

## FSequencer::BindCommands::__anon4dfadc5b7a02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12034 · function

```
FSequencer::BindCommands::__anon4dfadc5b7a02
```

Лямбда AST · строки 12034–12034

```
12034 Захват лямбды — [this]
12034 Вызывает Settings->SetShowRangeSlider( !Settings->GetShowRangeSlider() )
```

<a id="sym-1091943"></a>

## FSequencer::BindCommands::__anon4dfadc5b7b02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12035 · function

```
FSequencer::BindCommands::__anon4dfadc5b7b02
```

Лямбда AST · строки 12035–12035

```
12035 Захват лямбды — []
12035 Возвращает true
```

<a id="sym-1091944"></a>

## FSequencer::BindCommands::__anon4dfadc5b7c02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12036 · function

```
FSequencer::BindCommands::__anon4dfadc5b7c02
```

Лямбда AST · строки 12036–12036

```
12036 Захват лямбды — [this]
12036 Возвращает Settings->GetShowRangeSlider()
```

<a id="sym-1091945"></a>

## FSequencer::BindCommands::__anon4dfadc5b7d02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12040 · function

```
FSequencer::BindCommands::__anon4dfadc5b7d02
```

Лямбда AST · строки 12040–12040

```
12040 Захват лямбды — [this]
12040 Вызывает Settings->SetShowBottomTimeSlider( !Settings->GetShowBottomTimeSlider() )
```

<a id="sym-1091946"></a>

## FSequencer::BindCommands::__anon4dfadc5b7e02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12041 · function

```
FSequencer::BindCommands::__anon4dfadc5b7e02
```

Лямбда AST · строки 12041–12041

```
12041 Захват лямбды — []
12041 Возвращает true
```

<a id="sym-1091947"></a>

## FSequencer::BindCommands::__anon4dfadc5b7f02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12042 · function

```
FSequencer::BindCommands::__anon4dfadc5b7f02
```

Лямбда AST · строки 12042–12042

```
12042 Захват лямбды — [this]
12042 Возвращает Settings->GetShowBottomTimeSlider()
```

<a id="sym-1091948"></a>

## FSequencer::BindCommands::__anon4dfadc5b8002

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12046 · function

```
FSequencer::BindCommands::__anon4dfadc5b8002
```

Лямбда AST · строки 12046–12046

```
12046 Захват лямбды — [this]
12046 Вызывает Settings->SetIsSnapEnabled( !Settings->GetIsSnapEnabled() )
```

<a id="sym-1091949"></a>

## FSequencer::BindCommands::__anon4dfadc5b8102

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12047 · function

```
FSequencer::BindCommands::__anon4dfadc5b8102
```

Лямбда AST · строки 12047–12047

```
12047 Захват лямбды — []
12047 Возвращает true
```

<a id="sym-1091950"></a>

## FSequencer::BindCommands::__anon4dfadc5b8202

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12048 · function

```
FSequencer::BindCommands::__anon4dfadc5b8202
```

Лямбда AST · строки 12048–12048

```
12048 Захват лямбды — [this]
12048 Возвращает Settings->GetIsSnapEnabled()
```

<a id="sym-1091951"></a>

## FSequencer::BindCommands::__anon4dfadc5b8302

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12052 · function

```
FSequencer::BindCommands::__anon4dfadc5b8302
```

Лямбда AST · строки 12052–12052

```
12052 Захват лямбды — [this]
12052 Вызывает Settings->SetSnapKeyTimesToElements( !Settings->GetSnapKeyTimesToElements() )
```

<a id="sym-1091952"></a>

## FSequencer::BindCommands::__anon4dfadc5b8402

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12053 · function

```
FSequencer::BindCommands::__anon4dfadc5b8402
```

Лямбда AST · строки 12053–12053

```
12053 Захват лямбды — []
12053 Возвращает true
```

<a id="sym-1091953"></a>

## FSequencer::BindCommands::__anon4dfadc5b8502

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12054 · function

```
FSequencer::BindCommands::__anon4dfadc5b8502
```

Лямбда AST · строки 12054–12054

```
12054 Захват лямбды — [this]
12054 Возвращает Settings->GetSnapKeyTimesToElements()
```

<a id="sym-1091954"></a>

## FSequencer::BindCommands::__anon4dfadc5b8602

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12058 · function

```
FSequencer::BindCommands::__anon4dfadc5b8602
```

Лямбда AST · строки 12058–12058

```
12058 Захват лямбды — [this]
12058 Вызывает Settings->SetSnapSectionTimesToElements( !Settings->GetSnapSectionTimesToElements() )
```

<a id="sym-1091955"></a>

## FSequencer::BindCommands::__anon4dfadc5b8702

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12059 · function

```
FSequencer::BindCommands::__anon4dfadc5b8702
```

Лямбда AST · строки 12059–12059

```
12059 Захват лямбды — []
12059 Возвращает true
```

<a id="sym-1091956"></a>

## FSequencer::BindCommands::__anon4dfadc5b8802

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12060 · function

```
FSequencer::BindCommands::__anon4dfadc5b8802
```

Лямбда AST · строки 12060–12060

```
12060 Захват лямбды — [this]
12060 Возвращает Settings->GetSnapSectionTimesToElements()
```

<a id="sym-1091957"></a>

## FSequencer::BindCommands::__anon4dfadc5b8902

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12064 · function

```
FSequencer::BindCommands::__anon4dfadc5b8902
```

Лямбда AST · строки 12064–12064

```
12064 Захват лямбды — [this]
12064 Вызывает Settings->SetSnapPlayTimeToKeys( !Settings->GetSnapPlayTimeToKeys() )
```

<a id="sym-1091958"></a>

## FSequencer::BindCommands::__anon4dfadc5b8a02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12065 · function

```
FSequencer::BindCommands::__anon4dfadc5b8a02
```

Лямбда AST · строки 12065–12065

```
12065 Захват лямбды — []
12065 Возвращает true
```

<a id="sym-1091959"></a>

## FSequencer::BindCommands::__anon4dfadc5b8b02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12066 · function

```
FSequencer::BindCommands::__anon4dfadc5b8b02
```

Лямбда AST · строки 12066–12066

```
12066 Захват лямбды — [this]
12066 Возвращает Settings->GetSnapPlayTimeToKeys()
```

<a id="sym-1091960"></a>

## FSequencer::BindCommands::__anon4dfadc5b8c02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12070 · function

```
FSequencer::BindCommands::__anon4dfadc5b8c02
```

Лямбда AST · строки 12070–12070

```
12070 Захват лямбды — [this]
12070 Вызывает Settings->SetSnapPlayTimeToSections( !Settings->GetSnapPlayTimeToSections() )
```

<a id="sym-1091961"></a>

## FSequencer::BindCommands::__anon4dfadc5b8d02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12071 · function

```
FSequencer::BindCommands::__anon4dfadc5b8d02
```

Лямбда AST · строки 12071–12071

```
12071 Захват лямбды — []
12071 Возвращает true
```

<a id="sym-1091962"></a>

## FSequencer::BindCommands::__anon4dfadc5b8e02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12072 · function

```
FSequencer::BindCommands::__anon4dfadc5b8e02
```

Лямбда AST · строки 12072–12072

```
12072 Захват лямбды — [this]
12072 Возвращает Settings->GetSnapPlayTimeToSections()
```

<a id="sym-1091963"></a>

## FSequencer::BindCommands::__anon4dfadc5b8f02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12076 · function

```
FSequencer::BindCommands::__anon4dfadc5b8f02
```

Лямбда AST · строки 12076–12076

```
12076 Захват лямбды — [this]
12076 Вызывает Settings->SetSnapPlayTimeToMarkers( !Settings->GetSnapPlayTimeToMarkers() )
```

<a id="sym-1091964"></a>

## FSequencer::BindCommands::__anon4dfadc5b9002

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12077 · function

```
FSequencer::BindCommands::__anon4dfadc5b9002
```

Лямбда AST · строки 12077–12077

```
12077 Захват лямбды — []
12077 Возвращает true
```

<a id="sym-1091965"></a>

## FSequencer::BindCommands::__anon4dfadc5b9102

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12078 · function

```
FSequencer::BindCommands::__anon4dfadc5b9102
```

Лямбда AST · строки 12078–12078

```
12078 Захват лямбды — [this]
12078 Возвращает Settings->GetSnapPlayTimeToMarkers()
```

<a id="sym-1091966"></a>

## FSequencer::BindCommands::__anon4dfadc5b9202

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12082 · function

```
FSequencer::BindCommands::__anon4dfadc5b9202
```

Лямбда AST · строки 12082–12082

```
12082 Захват лямбды — [this]
12082 Вызывает Settings->SetSnapPlayTimeToPressedKey( !Settings->GetSnapPlayTimeToPressedKey() )
```

<a id="sym-1091967"></a>

## FSequencer::BindCommands::__anon4dfadc5b9302

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12083 · function

```
FSequencer::BindCommands::__anon4dfadc5b9302
```

Лямбда AST · строки 12083–12083

```
12083 Захват лямбды — []
12083 Возвращает true
```

<a id="sym-1091968"></a>

## FSequencer::BindCommands::__anon4dfadc5b9402

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12084 · function

```
FSequencer::BindCommands::__anon4dfadc5b9402
```

Лямбда AST · строки 12084–12084

```
12084 Захват лямбды — [this]
12084 Возвращает Settings->GetSnapPlayTimeToPressedKey()
```

<a id="sym-1091969"></a>

## FSequencer::BindCommands::__anon4dfadc5b9502

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12088 · function

```
FSequencer::BindCommands::__anon4dfadc5b9502
```

Лямбда AST · строки 12088–12088

```
12088 Захват лямбды — [this]
12088 Вызывает Settings->SetSnapPlayTimeToDraggedKey( !Settings->GetSnapPlayTimeToDraggedKey() )
```

<a id="sym-1091970"></a>

## FSequencer::BindCommands::__anon4dfadc5b9602

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12089 · function

```
FSequencer::BindCommands::__anon4dfadc5b9602
```

Лямбда AST · строки 12089–12089

```
12089 Захват лямбды — []
12089 Возвращает true
```

<a id="sym-1091971"></a>

## FSequencer::BindCommands::__anon4dfadc5b9702

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12090 · function

```
FSequencer::BindCommands::__anon4dfadc5b9702
```

Лямбда AST · строки 12090–12090

```
12090 Захват лямбды — [this]
12090 Возвращает Settings->GetSnapPlayTimeToDraggedKey()
```

<a id="sym-1091972"></a>

## FSequencer::BindCommands::__anon4dfadc5b9802

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12094 · function

```
FSequencer::BindCommands::__anon4dfadc5b9802
```

Лямбда AST · строки 12094–12094

```
12094 Захват лямбды — [this]
12094 Вызывает Settings->SetSnapCurveValueToInterval( !Settings->GetSnapCurveValueToInterval() )
```

<a id="sym-1091973"></a>

## FSequencer::BindCommands::__anon4dfadc5b9902

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12095 · function

```
FSequencer::BindCommands::__anon4dfadc5b9902
```

Лямбда AST · строки 12095–12095

```
12095 Захват лямбды — []
12095 Возвращает true
```

<a id="sym-1091974"></a>

## FSequencer::BindCommands::__anon4dfadc5b9a02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12096 · function

```
FSequencer::BindCommands::__anon4dfadc5b9a02
```

Лямбда AST · строки 12096–12096

```
12096 Захват лямбды — [this]
12096 Возвращает Settings->GetSnapCurveValueToInterval()
```

<a id="sym-1091975"></a>

## FSequencer::BindCommands::__anon4dfadc5b9b02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12100 · function

```
FSequencer::BindCommands::__anon4dfadc5b9b02
```

Лямбда AST · строки 12100–12100

```
12100 Захват лямбды — [this]
12100 Вызывает Settings->SetForceWholeFrames(!Settings->GetForceWholeFrames())
```

<a id="sym-1091976"></a>

## FSequencer::BindCommands::__anon4dfadc5b9c02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12101 · function

```
FSequencer::BindCommands::__anon4dfadc5b9c02
```

Лямбда AST · строки 12101–12101

```
12101 Захват лямбды — []
12101 Возвращает true
```

<a id="sym-1091977"></a>

## FSequencer::BindCommands::__anon4dfadc5b9d02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12102 · function

```
FSequencer::BindCommands::__anon4dfadc5b9d02
```

Лямбда AST · строки 12102–12102

```
12102 Захват лямбды — [this]
12102 Возвращает Settings->GetForceWholeFrames()
```

<a id="sym-1091978"></a>

## FSequencer::BindCommands::__anon4dfadc5b9e02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12106 · function

```
FSequencer::BindCommands::__anon4dfadc5b9e02
```

Лямбда AST · строки 12106–12106

```
12106 Захват лямбды — [this]
12106 Вызывает SetShowCurveEditor(!GetCurveEditorIsVisible())
```

<a id="sym-1091979"></a>

## FSequencer::BindCommands::__anon4dfadc5b9f02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12107 · function

```
FSequencer::BindCommands::__anon4dfadc5b9f02
```

Лямбда AST · строки 12107–12107

```
12107 Захват лямбды — [this]
12107 Возвращает true
```

<a id="sym-1091980"></a>

## FSequencer::BindCommands::__anon4dfadc5ba002

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12108 · function

```
FSequencer::BindCommands::__anon4dfadc5ba002
```

Лямбда AST · строки 12108–12108

```
12108 Захват лямбды — [this]
12108 Возвращает GetCurveEditorIsVisible()
```

<a id="sym-1091981"></a>

## FSequencer::BindCommands::__anon4dfadc5ba102

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12112 · function

```
FSequencer::BindCommands::__anon4dfadc5ba102
```

Лямбда AST · строки 12112–12112

```
12112 Захват лямбды — [this]
12112 Вызывает Settings->SetLinkCurveEditorTimeRange(!Settings->GetLinkCurveEditorTimeRange())
```

<a id="sym-1091982"></a>

## FSequencer::BindCommands::__anon4dfadc5ba202

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12113 · function

```
FSequencer::BindCommands::__anon4dfadc5ba202
```

Лямбда AST · строки 12113–12113

```
12113 Захват лямбды — []
12113 Возвращает true
```

<a id="sym-1091983"></a>

## FSequencer::BindCommands::__anon4dfadc5ba302

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12114 · function

```
FSequencer::BindCommands::__anon4dfadc5ba302
```

Лямбда AST · строки 12114–12114

```
12114 Захват лямбды — [this]
12114 Возвращает Settings->GetLinkCurveEditorTimeRange()
```

<a id="sym-1091984"></a>

## FSequencer::BindCommands::__anon4dfadc5ba402

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12118 · function

```
FSequencer::BindCommands::__anon4dfadc5ba402
```

Лямбда AST · строки 12118–12118

```
12118 Захват лямбды — [this]
12118 Вызывает Settings->SetShouldShowPrePostRoll(!Settings->ShouldShowPrePostRoll())
```

<a id="sym-1091985"></a>

## FSequencer::BindCommands::__anon4dfadc5ba502

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12119 · function

```
FSequencer::BindCommands::__anon4dfadc5ba502
```

Лямбда AST · строки 12119–12119

```
12119 Захват лямбды — []
12119 Возвращает true
```

<a id="sym-1091986"></a>

## FSequencer::BindCommands::__anon4dfadc5ba602

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12120 · function

```
FSequencer::BindCommands::__anon4dfadc5ba602
```

Лямбда AST · строки 12120–12120

```
12120 Захват лямбды — [this]
12120 Возвращает Settings->ShouldShowPrePostRoll()
```

<a id="sym-1091987"></a>

## FSequencer::BindCommands::__anon4dfadc5ba702

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12122 · function

```
FSequencer::BindCommands::__anon4dfadc5ba702
```

Лямбда AST · строки 12122–12169

```
12122 Захват лямбды — [this]
12124 Объявляет — TSet<TWeakViewModelPtr<IOutlinerExtension>> SelectedNodes = ViewModel->GetSelection()->GetNodesWithSelectedKeysOrSections();
12126 Если (SelectedNodes.Num() == 0)
12128   Записывает в SelectedNodes значение ViewModel->GetSelection()->Outliner.GetSelected()
12129   Перебор — for (TWeakViewModelPtr<IOutlinerExtension> WeakNode : SelectedNodes)
12131     Объявляет — FViewModelPtr Node = WeakNode.Pin();
12132     Если (Node->IsA<ITrackExtension>() || Node->IsA<ITrackRowExtension>() || Node->IsA<IObjectBindingExtension>() || Node->IsA<FFolderModel>())
12136       Возвращает true
12138     Иначе
12138       Если (Node->IsA<FDecorationOutlinerModel>())
12140         Возвращает true
12142       Иначе
12142         Если (Node->GetParent().IsValid() && (Node->GetParent()->IsA<ITrackExtension>() || Node->GetParent()->IsA<ITrackRowExtension>()) && !Node->IsA<FCategoryGroupModel>())
12144           Возвращает true
12147   Возвращает false
12150 Объявляет — UMovieSceneTrack* Track = nullptr;
12151 Перебор — for (FKeyHandle Key : ViewModel->GetSelection()->KeySelection)
12153   Объявляет — TSharedPtr<FChannelModel> Channel = ViewModel->GetSelection()->KeySelection.GetModelForKey(Key);
12154   Если (!Channel)
12156     Переходит к следующей итерации — continue;
12159   Если (!Track)
12161     Записывает в Track значение Channel->GetSection()->GetTypedOuter<UMovieSceneTrack>()
12163   Если (!Track || Track != Channel->GetSection()->GetTypedOuter<UMovieSceneTrack>())
12165     Возвращает false
12168 Возвращает true
```

<a id="sym-1091988"></a>

## FSequencer::BindCommands::__anon4dfadc5ba802

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12171 · function

```
FSequencer::BindCommands::__anon4dfadc5ba802
```

Лямбда AST · строки 12171–12174

```
12171 Захват лямбды — [this]
12172 Объявляет — TSharedPtr<FSequencerSelection> Selection = this->ViewModel->GetSelection();
12173 Возвращает Selection->KeySelection.Num() || Selection->GetSelectedSections().Num() || Selection->Outliner.Num()
```

<a id="sym-1091989"></a>

## FSequencer::BindCommands::__anon4dfadc5ba902

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12176 · function

```
FSequencer::BindCommands::__anon4dfadc5ba902
```

Лямбда AST · строки 12176–12190

```
12176 Захват лямбды — [this]
12177 Объявляет — TSharedPtr<FSequencerSelection> Selection = this->ViewModel->GetSelection();
12178 Если (Selection->KeySelection.Num() || Selection->GetSelectedSections().Num() || Selection->GetSelectedTracks().Num())
12180   Возвращает true
12184 Если (Selection->GetNodesWithSelectedKeysOrSections().Num() == 0)
12187   Возвращает Selection->Outliner.Filter<IObjectBindingExtension>().SelectionSet->Num() > 0
12189 Возвращает false
```

<a id="sym-1091990"></a>

## FSequencer::BindCommands::__anon4dfadc5baa02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12192 · function

```
FSequencer::BindCommands::__anon4dfadc5baa02
```

Лямбда AST · строки 12192–12200

```
12192 Захват лямбды — [this]
12193 Объявляет — UMovieSceneSequence* EditedSequence = GetFocusedMovieSceneSequence();
12194 Если (!EditedSequence || !EditedSequence->GetMovieScene())
12196   Возвращает false
12199 Возвращает !EditedSequence->GetMovieScene()->GetSelectionRange().IsEmpty()
```

<a id="sym-1091991"></a>

## FSequencer::BindCommands::__anon4dfadc5bab02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12205 · function

```
FSequencer::BindCommands::__anon4dfadc5bab02
```

Лямбда AST · строки 12205–12215

```
12204 Захват лямбды — [this]
12206 Объявляет — TSharedPtr<FSequencerSelection> Selection = this->ViewModel->GetSelection();
12208 Перебор — for (TViewModelPtr<IRenameableExtension> Renamable : Selection->Outliner.Filter<IRenameableExtension>())
12210   Если (Renamable->CanRename())
12212     Вызывает Renamable->OnRenameRequested().Broadcast()
```

<a id="sym-1091992"></a>

## FSequencer::BindCommands::__anon4dfadc5bac02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12217 · function

```
FSequencer::BindCommands::__anon4dfadc5bac02
```

Лямбда AST · строки 12217–12228

```
12216 Захват лямбды — [this]
12218 Объявляет — TSharedPtr<FSequencerSelection> Selection = this->ViewModel->GetSelection();
12220 Перебор — for (TViewModelPtr<IRenameableExtension> Renamable : Selection->Outliner.Filter<IRenameableExtension>())
12222   Если (Renamable->CanRename())
12224     Возвращает true
12227 Возвращает false
```

<a id="sym-1091993"></a>

## FSequencer::BindCommands::__anon4dfadc5bad02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12234 · function

```
FSequencer::BindCommands::__anon4dfadc5bad02
```

Лямбда AST · строки 12234–12234

```
12234 Захват лямбды — [this]
12234 Возвращает GetFocusedMovieSceneSequence() != nullptr
```

<a id="sym-1091994"></a>

## FSequencer::BindCommands::__anon4dfadc5bae02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12239 · function

```
FSequencer::BindCommands::__anon4dfadc5bae02
```

Лямбда AST · строки 12239–12239

```
12239 Захват лямбды — [this]
12239 Вызывает Settings->SetCleanPlaybackMode( !Settings->GetCleanPlaybackMode() )
```

<a id="sym-1091995"></a>

## FSequencer::BindCommands::__anon4dfadc5baf02

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12240 · function

```
FSequencer::BindCommands::__anon4dfadc5baf02
```

Лямбда AST · строки 12240–12240

```
12240 Захват лямбды — []
12240 Возвращает true
```

<a id="sym-1091996"></a>

## FSequencer::BindCommands::__anon4dfadc5bb002

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12241 · function

```
FSequencer::BindCommands::__anon4dfadc5bb002
```

Лямбда AST · строки 12241–12241

```
12241 Захват лямбды — [this]
12241 Возвращает Settings->GetCleanPlaybackMode()
```

<a id="sym-1091997"></a>

## FSequencer::BindCommands::__anon4dfadc5bb102

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12245 · function

```
FSequencer::BindCommands::__anon4dfadc5bb102
```

Лямбда AST · строки 12245–12245

```
12245 Захват лямбды — [this]
12245 Вызывает Settings->SetRerunConstructionScripts( !Settings->ShouldRerunConstructionScripts() )
```

<a id="sym-1091998"></a>

## FSequencer::BindCommands::__anon4dfadc5bb202

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12246 · function

```
FSequencer::BindCommands::__anon4dfadc5bb202
```

Лямбда AST · строки 12246–12246

```
12246 Захват лямбды — []
12246 Возвращает true
```

<a id="sym-1091999"></a>

## FSequencer::BindCommands::__anon4dfadc5bb302

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12247 · function

```
FSequencer::BindCommands::__anon4dfadc5bb302
```

Лямбда AST · строки 12247–12247

```
12247 Захват лямбды — [this]
12247 Возвращает Settings->ShouldRerunConstructionScripts()
```

<a id="sym-1092000"></a>

## FSequencer::BindCommands::__anon4dfadc5bb402

Source/Editor/Sequencer/Private/Sequencer.cpp, строка 12251 · function

```
FSequencer::BindCommands::__anon4dfadc5bb402
```

Лямбда AST · строки 12251–12251

```
12251 Захват лямбды — [this]
12251 Вызывает this->ToggleAsyncEvaluation()
```

